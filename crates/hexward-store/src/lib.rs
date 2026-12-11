//! SQLite store, Writer_Task, Read_Pool, and migrations.
//!
//! First delivered in M0. Responsibilities and interfaces are specified in
//! `specs/design.md` ("Store") and Requirement 3.
//!
//! The [`Store`] keeps structured per-repository state in `.hexward/state.db`, an SQLite
//! database in write-ahead-logging mode. Every write goes through one writer thread, in the
//! order it was submitted; reads run on a pool of read-only connections at the same time.
//! The API is async and every SQLite call runs off the async runtime, so a slow query never
//! stalls other tasks.

mod connection;
mod error;
mod migrations;
mod read_pool;
mod writer;

use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};
use std::time::Duration;

pub use error::StoreError;
pub use migrations::SCHEMA_VERSION;
pub use rusqlite;

use migrations::{MIGRATIONS, Migration};
use read_pool::ReadPool;
use writer::Writer;

/// The store's file name inside the repository's `.hexward/` directory.
pub const STATE_DB_FILE: &str = "state.db";

/// The path of the store for the repository rooted at `repo_root`.
pub fn state_db_path(repo_root: &Path) -> PathBuf {
    repo_root.join(".hexward").join(STATE_DB_FILE)
}

/// Settings for opening a [`Store`].
#[derive(Debug, Clone)]
pub struct StoreConfig {
    /// Number of read-only connections in the Read_Pool.
    pub readers: NonZeroUsize,
    /// Writes that may wait in the queue before submitters wait for room.
    pub queue_capacity: NonZeroUsize,
    /// How long a connection waits for a lock held by another process before failing.
    pub busy_timeout: Duration,
}

impl Default for StoreConfig {
    fn default() -> Self {
        Self {
            readers: NonZeroUsize::MIN.saturating_add(3),
            queue_capacity: NonZeroUsize::MIN.saturating_add(1023),
            busy_timeout: Duration::from_secs(5),
        }
    }
}

/// The repository store: one Writer_Task and a Read_Pool over one SQLite database.
pub struct Store {
    path: PathBuf,
    writer: Writer,
    readers: ReadPool,
}

impl Store {
    /// Opens or creates the database at `path`, starts the Writer_Task, opens the Read_Pool,
    /// and brings the schema to [`SCHEMA_VERSION`] by applying each pending migration in its
    /// own transaction. The directory must already exist.
    ///
    /// A store whose schema is newer than [`SCHEMA_VERSION`] is refused with
    /// [`StoreError::SchemaTooNew`] and left unchanged. A migration that fails is rolled back,
    /// so the store stays at the last version that applied, and is reported as
    /// [`StoreError::Migration`].
    pub async fn open(path: impl Into<PathBuf>, config: StoreConfig) -> Result<Self, StoreError> {
        Self::open_with(path.into(), config, MIGRATIONS).await
    }

    /// [`Store::open`] with an explicit migration list, so tests can supply failing ones.
    pub(crate) async fn open_with(
        path: PathBuf,
        config: StoreConfig,
        migrations: &'static [Migration],
    ) -> Result<Self, StoreError> {
        let store = Self::connect(path, config).await?;
        match store.migrate(migrations).await {
            Ok(()) => Ok(store),
            Err(error) => Err(close_after(store.close().await, error)),
        }
    }

    async fn connect(path: PathBuf, config: StoreConfig) -> Result<Self, StoreError> {
        // The writer opens first: it switches the file to WAL mode, which the read-only
        // connections then use.
        let writer = Writer::start(
            path.clone(),
            config.busy_timeout,
            config.queue_capacity.get(),
        )
        .await?;
        let readers = match ReadPool::open(&path, config.readers.get(), config.busy_timeout).await {
            Ok(readers) => readers,
            Err(error) => return Err(close_after(writer.close().await, error)),
        };
        Ok(Self {
            path,
            writer,
            readers,
        })
    }

    /// Brings the schema up to the last version in `migrations`, one transaction each.
    async fn migrate(&self, migrations: &'static [Migration]) -> Result<(), StoreError> {
        let supported = migrations::supported_version(migrations);
        let found = self.schema_version().await?;
        if found > supported {
            return Err(StoreError::SchemaTooNew {
                path: self.path.clone(),
                found,
                supported,
            });
        }
        for &migration in migrations.iter().filter(|m| m.version > found) {
            self.write(move |transaction| migrations::apply(transaction, migration))
                .await?;
        }
        Ok(())
    }

    /// The schema version recorded in the store: 0 for a store with no schema yet.
    pub async fn schema_version(&self) -> Result<u32, StoreError> {
        self.read(migrations::read_version).await
    }

    /// The database file this store uses.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Runs `operation` in one transaction on the Writer_Task, after every write submitted
    /// before it. The transaction commits if `operation` returns `Ok`; it rolls back if
    /// `operation` returns `Err` or panics, and a panic is reported as
    /// [`StoreError::WritePanicked`].
    pub async fn write<T, E, F>(&self, operation: F) -> Result<T, E>
    where
        F: FnOnce(&rusqlite::Transaction<'_>) -> Result<T, E> + Send + 'static,
        T: Send + 'static,
        E: From<StoreError> + Send + 'static,
    {
        self.writer.write(operation).await
    }

    /// Runs `operation` on a read-only connection from the Read_Pool, on a blocking thread.
    /// It sees the last committed state, even while a write transaction is open.
    pub async fn read<T, E, F>(&self, operation: F) -> Result<T, E>
    where
        F: FnOnce(&rusqlite::Connection) -> Result<T, E> + Send + 'static,
        T: Send + 'static,
        E: From<StoreError> + Send + 'static,
    {
        self.readers.read(operation).await
    }

    /// Lets queued writes finish, stops the Writer_Task, and closes every connection.
    pub async fn close(self) -> Result<(), StoreError> {
        let Self {
            writer, readers, ..
        } = self;
        drop(readers);
        writer.close().await
    }
}

/// Returns `error`, or a combined error if closing what had been opened also failed.
fn close_after(closed: Result<(), StoreError>, error: StoreError) -> StoreError {
    match closed {
        Ok(()) => error,
        Err(close) => StoreError::CloseAfterFailure {
            error: Box::new(error),
            close: Box::new(close),
        },
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod migration_tests;
