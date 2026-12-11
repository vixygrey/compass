//! Opening connections with the store's settings.

use std::path::Path;
use std::time::Duration;

use rusqlite::{Connection, OpenFlags};

use crate::error::StoreError;

/// Opens the single read-write connection and applies the store's settings:
/// write-ahead logging (verified), `synchronous = FULL`, foreign keys, and a busy timeout.
pub(crate) fn open_writer(path: &Path, busy_timeout: Duration) -> Result<Connection, StoreError> {
    let connection = Connection::open_with_flags(
        path,
        OpenFlags::SQLITE_OPEN_READ_WRITE
            | OpenFlags::SQLITE_OPEN_CREATE
            | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )
    .map_err(|source| StoreError::Open {
        path: path.to_path_buf(),
        source,
    })?;
    set_busy_timeout(&connection, path, busy_timeout)?;

    let mode: String = connection
        .pragma_update_and_check(None, "journal_mode", "WAL", |row| row.get(0))
        .map_err(|source| configure_error(path, "journal_mode", source))?;
    if !mode.eq_ignore_ascii_case("wal") {
        return Err(StoreError::NotWal {
            path: path.to_path_buf(),
            mode,
        });
    }
    // FULL makes every commit durable before it returns; the apply journal's commit mark
    // relies on that (ADR-0026).
    connection
        .pragma_update(None, "synchronous", "FULL")
        .map_err(|source| configure_error(path, "synchronous", source))?;
    connection
        .pragma_update(None, "foreign_keys", "ON")
        .map_err(|source| configure_error(path, "foreign_keys", source))?;
    Ok(connection)
}

/// Opens one read-only connection for the Read_Pool.
pub(crate) fn open_reader(path: &Path, busy_timeout: Duration) -> Result<Connection, StoreError> {
    let connection = Connection::open_with_flags(
        path,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )
    .map_err(|source| StoreError::Open {
        path: path.to_path_buf(),
        source,
    })?;
    set_busy_timeout(&connection, path, busy_timeout)?;
    Ok(connection)
}

fn set_busy_timeout(
    connection: &Connection,
    path: &Path,
    busy_timeout: Duration,
) -> Result<(), StoreError> {
    connection
        .busy_timeout(busy_timeout)
        .map_err(|source| configure_error(path, "busy_timeout", source))
}

fn configure_error(path: &Path, setting: &'static str, source: rusqlite::Error) -> StoreError {
    StoreError::Configure {
        path: path.to_path_buf(),
        setting,
        source,
    }
}
