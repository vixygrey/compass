//! The Read_Pool: read-only connections that serve reads on blocking threads, alongside the
//! Writer_Task (Requirements 3.3 and 3.4).

use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use rusqlite::Connection;
use tokio::sync::Semaphore;

use crate::connection::open_reader;
use crate::error::{StoreError, panic_message};

/// A fixed set of read-only connections.
///
/// The semaphore has one permit per connection, so a reader that holds a permit always
/// finds a connection in the list.
pub(crate) struct ReadPool {
    connections: Arc<Mutex<Vec<Connection>>>,
    permits: Arc<Semaphore>,
}

impl ReadPool {
    /// Opens `size` read-only connections on a blocking thread.
    pub(crate) async fn open(
        path: &Path,
        size: usize,
        busy_timeout: Duration,
    ) -> Result<Self, StoreError> {
        let path = path.to_path_buf();
        let connections = tokio::task::spawn_blocking(move || {
            (0..size)
                .map(|_| open_reader(&path, busy_timeout))
                .collect::<Result<Vec<_>, _>>()
        })
        .await
        .map_err(|_| StoreError::ReadCancelled)??;
        Ok(Self {
            connections: Arc::new(Mutex::new(connections)),
            permits: Arc::new(Semaphore::new(size)),
        })
    }

    /// Runs `operation` on a pooled read-only connection, on a blocking thread.
    pub(crate) async fn read<T, E, F>(&self, operation: F) -> Result<T, E>
    where
        F: FnOnce(&Connection) -> Result<T, E> + Send + 'static,
        T: Send + 'static,
        E: From<StoreError> + Send + 'static,
    {
        // The pool's semaphore is never closed, so acquiring only fails if that changes.
        let permit = Arc::clone(&self.permits)
            .acquire_owned()
            .await
            .map_err(|_| E::from(StoreError::ReadCancelled))?;
        let connections = Arc::clone(&self.connections);
        let task = tokio::task::spawn_blocking(move || {
            // Declared after `permit`, so the connection goes back before the permit does.
            let lease = Lease::take(connections);
            let result = operation(lease.connection());
            drop(lease);
            drop(permit);
            result
        });
        match task.await {
            Ok(result) => result,
            Err(error) if error.is_panic() => Err(E::from(StoreError::ReadPanicked {
                message: panic_message(error.into_panic().as_ref()),
            })),
            Err(_) => Err(E::from(StoreError::ReadCancelled)),
        }
    }
}

/// A connection borrowed from the pool. Dropping the lease returns the connection, including
/// while a panic unwinds, so a panicking read never shrinks the pool.
struct Lease {
    connection: Option<Connection>,
    pool: Arc<Mutex<Vec<Connection>>>,
}

impl Lease {
    fn take(pool: Arc<Mutex<Vec<Connection>>>) -> Self {
        let connection = lock(&pool).pop();
        Self { connection, pool }
    }

    fn connection(&self) -> &Connection {
        match &self.connection {
            Some(connection) => connection,
            // Invariant: a lease is only taken while holding a semaphore permit, and the
            // semaphore has exactly as many permits as the pool has connections, so the
            // list is never empty here.
            None => unreachable!("read pool permit held with no connection available"),
        }
    }
}

impl Drop for Lease {
    fn drop(&mut self) {
        if let Some(connection) = self.connection.take() {
            lock(&self.pool).push(connection);
        }
    }
}

/// Locks the connection list. The list is only ever pushed to and popped from, so it is
/// consistent even if a thread panicked while holding the lock, and poisoning is ignored.
fn lock(pool: &Mutex<Vec<Connection>>) -> std::sync::MutexGuard<'_, Vec<Connection>> {
    pool.lock().unwrap_or_else(PoisonError::into_inner)
}
