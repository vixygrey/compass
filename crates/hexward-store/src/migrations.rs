//! Versioned schema migrations, embedded in the binary and applied through the Writer_Task,
//! each in one transaction (Requirements 3.5–3.7).
//!
//! Migration files live in `crates/hexward-store/migrations/` as `NNNN_name.sql`. Each task
//! that introduces tables adds the next file and the matching entry in [`MIGRATIONS`].

use rusqlite::{Connection, OptionalExtension, Transaction};

use crate::error::StoreError;

/// One embedded migration.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Migration {
    /// The schema version the store is at after this migration.
    pub version: u32,
    /// The file name without `.sql`, for example `0001_schema_meta`.
    pub name: &'static str,
    pub sql: &'static str,
}

/// Every migration, in order. Versions start at 1 and have no gaps.
pub(crate) const MIGRATIONS: &[Migration] = &[Migration {
    version: 1,
    name: "0001_schema_meta",
    sql: include_str!("../migrations/0001_schema_meta.sql"),
}];

/// The schema version this binary creates and understands.
pub const SCHEMA_VERSION: u32 = latest_version(MIGRATIONS);

const fn latest_version(migrations: &[Migration]) -> u32 {
    match migrations.last() {
        Some(migration) => migration.version,
        None => 0,
    }
}

/// The highest version in `migrations`, or 0 when there are none.
pub(crate) fn supported_version(migrations: &[Migration]) -> u32 {
    latest_version(migrations)
}

/// Reads the schema version: 0 when `schema_meta` does not exist yet.
pub(crate) fn read_version(connection: &Connection) -> Result<u32, StoreError> {
    let exists: bool = connection.query_row(
        "SELECT EXISTS (SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'schema_meta')",
        [],
        |row| row.get(0),
    )?;
    if !exists {
        return Ok(0);
    }
    let value: Option<String> = connection
        .query_row(
            "SELECT value FROM schema_meta WHERE key = 'version'",
            [],
            |row| row.get(0),
        )
        .optional()?;
    match value {
        None => Err(StoreError::SchemaCorrupt {
            detail: "schema_meta has no version row".to_string(),
        }),
        Some(text) => text.parse().map_err(|_| StoreError::SchemaCorrupt {
            detail: format!("the recorded version {text:?} is not a whole number"),
        }),
    }
}

/// Applies one migration inside the caller's transaction: checks that the store is at the
/// version just before it, runs its SQL, and records the new version.
pub(crate) fn apply(transaction: &Transaction<'_>, migration: Migration) -> Result<(), StoreError> {
    let expected = migration.version.saturating_sub(1);
    let found = read_version(transaction)?;
    if found != expected {
        return Err(StoreError::MigrationOutOfOrder {
            version: migration.version,
            expected,
            found,
        });
    }
    let failed = |source| StoreError::Migration {
        version: migration.version,
        name: migration.name,
        source,
    };
    transaction.execute_batch(migration.sql).map_err(failed)?;
    transaction
        .execute(
            "INSERT INTO schema_meta (key, value) VALUES ('version', ?1) \
             ON CONFLICT (key) DO UPDATE SET value = excluded.value",
            [migration.version.to_string()],
        )
        .map_err(failed)?;
    Ok(())
}
