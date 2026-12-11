//! Errors from the store. Each variant says what happened, why, and what to do next.
//!
//! The `Display` text is for logs and diagnostics; developer-facing messages are rendered
//! from these variants through the message catalogue (`hexward-voice`).

use std::path::PathBuf;

/// A failure in the store.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum StoreError {
    /// The database file could not be opened or created.
    #[error(
        "cannot open the store at {}: {source}; check that the directory exists and is writable, \
         or run `hexward cast` to create it",
        path.display()
    )]
    Open {
        path: PathBuf,
        source: rusqlite::Error,
    },

    /// A connection setting could not be applied.
    #[error(
        "cannot set `{setting}` on the store at {}: {source}; check that the file is a Hexward \
         store on a local disk",
        path.display()
    )]
    Configure {
        path: PathBuf,
        setting: &'static str,
        source: rusqlite::Error,
    },

    /// SQLite refused to switch the database to write-ahead logging.
    #[error(
        "the store at {} reports journal mode `{mode}` instead of `wal`; WAL needs a local \
         filesystem with shared memory, so move the repository off network or read-only storage",
        path.display()
    )]
    NotWal { path: PathBuf, mode: String },

    /// The operating system would not start the writer thread.
    #[error(
        "cannot start the store's writer thread: {source}; the system may be out of threads or memory"
    )]
    SpawnWriter { source: std::io::Error },

    /// A write transaction could not begin.
    #[error(
        "cannot begin a write transaction: {source}; the store may be locked by another process \
         or damaged; run `hexward commune`"
    )]
    Begin { source: rusqlite::Error },

    /// A write transaction could not commit; nothing it wrote is kept.
    #[error(
        "cannot commit a write transaction, so none of it was kept: {source}; check free disk \
         space, then run `hexward commune`"
    )]
    Commit { source: rusqlite::Error },

    /// A failed or panicking write could not be rolled back.
    #[error(
        "a write failed and its rollback also failed: {source}; the store connection may be \
         unusable, so restart the daemon and run `hexward commune`"
    )]
    Rollback { source: rusqlite::Error },

    /// A statement inside a read or write failed.
    #[error("a store query failed: {source}; this is usually a bug in the calling code")]
    Sqlite {
        #[from]
        source: rusqlite::Error,
    },

    /// The store's schema is newer than this binary understands; nothing was changed.
    #[error(
        "the store at {} has schema version {found}, but this hexward supports up to version \
         {supported}; upgrade hexward, or remove .hexward/state.db to rebuild the index (the \
         logbook is kept in its own file)",
        path.display()
    )]
    SchemaTooNew {
        path: PathBuf,
        found: u32,
        supported: u32,
    },

    /// The recorded schema version cannot be read.
    #[error(
        "the store's schema version is unreadable: {detail}; the file may be damaged, so run \
         `hexward commune`"
    )]
    SchemaCorrupt { detail: String },

    /// A migration failed and was rolled back; the store stays at the previous version.
    #[error(
        "migration {version} ({name}) failed and was rolled back, so the store stays at version \
         {previous}: {source}; this is a bug in Hexward, please report it",
        previous = version.saturating_sub(1)
    )]
    Migration {
        version: u32,
        name: &'static str,
        source: rusqlite::Error,
    },

    /// A migration found the store at an unexpected version; nothing was changed.
    #[error(
        "migration {version} expected the store at version {expected} but found {found}, so it \
         was not applied; another process may be migrating the same store, so stop it and retry"
    )]
    MigrationOutOfOrder {
        version: u32,
        expected: u32,
        found: u32,
    },

    /// Opening failed, and closing what had been opened also failed.
    #[error("{error}; closing the partly opened store then also failed: {close}")]
    CloseAfterFailure {
        error: Box<StoreError>,
        close: Box<StoreError>,
    },

    /// The writer thread is no longer running, so the write was not applied.
    #[error("the store's writer has stopped, so the write was not applied; restart the daemon")]
    WriterStopped,

    /// The writer thread panicked while shutting down.
    #[error(
        "the store's writer thread panicked: {message}; this is a bug in Hexward, please report it"
    )]
    WriterPanicked { message: String },

    /// The code inside a write panicked; its transaction was rolled back.
    #[error(
        "a write panicked and was rolled back: {message}; this is a bug in Hexward, please report it"
    )]
    WritePanicked { message: String },

    /// The code inside a read panicked; its connection went back to the pool.
    #[error("a read panicked: {message}; this is a bug in Hexward, please report it")]
    ReadPanicked { message: String },

    /// A read was cancelled before it finished, usually because the runtime is shutting down.
    #[error(
        "a read was cancelled before it finished; retry it, or check whether the daemon is stopping"
    )]
    ReadCancelled,
}

/// Extracts a readable message from a panic payload.
pub(crate) fn panic_message(payload: &(dyn std::any::Any + Send)) -> String {
    if let Some(message) = payload.downcast_ref::<&str>() {
        (*message).to_string()
    } else if let Some(message) = payload.downcast_ref::<String>() {
        message.clone()
    } else {
        "panic with a non-text payload".to_string()
    }
}
