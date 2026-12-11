//! Behavior of embedded migrations and schema version checks (Requirements 3.5–3.7).

use std::collections::BTreeSet;

use rusqlite::Connection;

use super::*;

const TWO_GOOD: &[Migration] = &[
    MIGRATIONS[0],
    Migration {
        version: 2,
        name: "0002_first_table",
        sql: "CREATE TABLE first (x INTEGER);",
    },
];

/// Version 3 creates a table, then fails, so the table must not survive.
const THIRD_FAILS: &[Migration] = &[
    TWO_GOOD[0],
    TWO_GOOD[1],
    Migration {
        version: 3,
        name: "0003_fails_part_way",
        sql: "CREATE TABLE second (x INTEGER); INSERT INTO no_such_table VALUES (1);",
    },
];

fn db_path(dir: &tempfile::TempDir) -> PathBuf {
    dir.path().join(STATE_DB_FILE)
}

fn table_exists(path: &Path, table: &str) -> bool {
    let connection = Connection::open(path).unwrap();
    connection
        .query_row(
            "SELECT EXISTS (SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = ?1)",
            [table],
            |row| row.get(0),
        )
        .unwrap()
}

fn recorded_version(path: &Path) -> String {
    let connection = Connection::open(path).unwrap();
    connection
        .query_row(
            "SELECT value FROM schema_meta WHERE key = 'version'",
            [],
            |row| row.get(0),
        )
        .unwrap()
}

#[test]
fn migrations_are_numbered_from_one_without_gaps_and_match_their_files() {
    for (index, migration) in MIGRATIONS.iter().enumerate() {
        let expected = u32::try_from(index + 1).unwrap();
        assert_eq!(
            migration.version, expected,
            "{} is out of sequence",
            migration.name
        );
        assert!(
            migration.name.starts_with(&format!("{expected:04}_")),
            "{} should start with {expected:04}_",
            migration.name
        );
    }
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("migrations");
    let on_disk: BTreeSet<String> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .filter(|name| name.ends_with(".sql"))
        .collect();
    let listed: BTreeSet<String> = MIGRATIONS
        .iter()
        .map(|m| format!("{}.sql", m.name))
        .collect();
    assert_eq!(
        on_disk, listed,
        "every migration file must be listed, and only those"
    );
    assert_eq!(SCHEMA_VERSION, u32::try_from(MIGRATIONS.len()).unwrap());
}

#[tokio::test]
async fn a_new_store_migrates_to_the_latest_version() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(db_path(&dir), StoreConfig::default())
        .await
        .unwrap();
    assert_eq!(store.schema_version().await.unwrap(), SCHEMA_VERSION);
    store.close().await.unwrap();
    assert_eq!(recorded_version(&db_path(&dir)), SCHEMA_VERSION.to_string());
}

#[tokio::test]
async fn reopening_applies_nothing_new() {
    let dir = tempfile::tempdir().unwrap();
    let path = db_path(&dir);
    Store::open_with(path.clone(), StoreConfig::default(), TWO_GOOD)
        .await
        .unwrap()
        .close()
        .await
        .unwrap();
    // A second open would fail with "table first already exists" if it re-ran migration 2.
    let store = Store::open_with(path, StoreConfig::default(), TWO_GOOD)
        .await
        .unwrap();
    assert_eq!(store.schema_version().await.unwrap(), 2);
    store.close().await.unwrap();
}

#[tokio::test]
async fn a_failing_migration_rolls_back_and_the_store_stays_at_the_previous_version() {
    let dir = tempfile::tempdir().unwrap();
    let path = db_path(&dir);
    let result = Store::open_with(path.clone(), StoreConfig::default(), THIRD_FAILS).await;
    match result {
        Err(StoreError::Migration { version, name, .. }) => {
            assert_eq!(version, 3);
            assert_eq!(name, "0003_fails_part_way");
        }
        Err(other) => panic!("expected a Migration error, got {other:?}"),
        Ok(_) => panic!("a failing migration was reported as success"),
    }
    assert_eq!(recorded_version(&path), "2");
    assert!(
        table_exists(&path, "first"),
        "migration 2 should have applied"
    );
    assert!(
        !table_exists(&path, "second"),
        "migration 3's first statement should have been rolled back"
    );

    // The store still opens at version 2 with the migrations that work.
    let store = Store::open_with(path, StoreConfig::default(), TWO_GOOD)
        .await
        .unwrap();
    assert_eq!(store.schema_version().await.unwrap(), 2);
    store.close().await.unwrap();
}

#[tokio::test]
async fn a_newer_store_is_refused_and_left_unchanged() {
    let dir = tempfile::tempdir().unwrap();
    let path = db_path(&dir);
    Store::open_with(path.clone(), StoreConfig::default(), TWO_GOOD)
        .await
        .unwrap()
        .close()
        .await
        .unwrap();

    let result = Store::open_with(path.clone(), StoreConfig::default(), &MIGRATIONS[..1]).await;
    match result {
        Err(StoreError::SchemaTooNew {
            path: reported,
            found,
            supported,
        }) => {
            assert_eq!(reported, path);
            assert_eq!(found, 2);
            assert_eq!(supported, 1);
        }
        Err(other) => panic!("expected SchemaTooNew, got {other:?}"),
        Ok(_) => panic!("a newer store was opened"),
    }
    assert_eq!(recorded_version(&path), "2");
    assert!(table_exists(&path, "first"));
}

#[tokio::test]
async fn an_unreadable_version_is_reported_as_corrupt() {
    let dir = tempfile::tempdir().unwrap();
    let path = db_path(&dir);
    Store::open(path.clone(), StoreConfig::default())
        .await
        .unwrap()
        .close()
        .await
        .unwrap();
    Connection::open(&path)
        .unwrap()
        .execute(
            "UPDATE schema_meta SET value = 'seven' WHERE key = 'version'",
            [],
        )
        .unwrap();

    let result = Store::open(path, StoreConfig::default()).await;
    assert!(
        matches!(result, Err(StoreError::SchemaCorrupt { .. })),
        "expected SchemaCorrupt"
    );
}

#[tokio::test]
async fn a_migration_applied_at_the_wrong_version_changes_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let path = db_path(&dir);
    let store = Store::open_with(path.clone(), StoreConfig::default(), &[])
        .await
        .unwrap();
    let skipped = TWO_GOOD[1];
    let result = store
        .write(move |transaction| migrations::apply(transaction, skipped))
        .await;
    assert!(
        matches!(
            result,
            Err(StoreError::MigrationOutOfOrder {
                version: 2,
                expected: 1,
                found: 0
            })
        ),
        "{result:?}"
    );
    assert_eq!(store.schema_version().await.unwrap(), 0);
    store.close().await.unwrap();
    assert!(!table_exists(&path, "first"));
}
