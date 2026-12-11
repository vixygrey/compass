//! Behavior of the Writer_Task and Read_Pool (Requirements 3.1–3.4).

use std::num::NonZeroUsize;
use std::sync::mpsc as std_mpsc;
use std::time::{Duration, Instant};

use super::*;

/// A caller-defined error type, as real callers will use.
#[derive(Debug)]
enum TestError {
    Store(StoreError),
    Refused,
}

impl From<StoreError> for TestError {
    fn from(error: StoreError) -> Self {
        Self::Store(error)
    }
}

impl From<rusqlite::Error> for TestError {
    fn from(error: rusqlite::Error) -> Self {
        Self::Store(StoreError::from(error))
    }
}

async fn open_store(dir: &tempfile::TempDir, readers: usize) -> Store {
    let config = StoreConfig {
        readers: NonZeroUsize::new(readers).unwrap(),
        ..StoreConfig::default()
    };
    Store::open(dir.path().join(STATE_DB_FILE), config)
        .await
        .unwrap()
}

async fn create_table(store: &Store) {
    store
        .write(|tx| {
            tx.execute_batch(
                "CREATE TABLE items (id INTEGER PRIMARY KEY, writer INTEGER, seq INTEGER)",
            )?;
            Ok::<_, StoreError>(())
        })
        .await
        .unwrap();
}

async fn count(store: &Store) -> i64 {
    store
        .read(|conn| {
            Ok::<_, StoreError>(conn.query_row("SELECT COUNT(*) FROM items", [], |row| row.get(0))?)
        })
        .await
        .unwrap()
}

#[test]
fn state_db_lives_in_the_hexward_directory() {
    assert_eq!(
        state_db_path(Path::new("/repo")),
        Path::new("/repo/.hexward/state.db")
    );
}

#[tokio::test]
async fn store_uses_wal_full_sync_and_foreign_keys() {
    let dir = tempfile::tempdir().unwrap();
    let store = open_store(&dir, 2).await;
    let mode: String = store
        .read(|conn| Ok::<_, StoreError>(conn.query_row("PRAGMA journal_mode", [], |r| r.get(0))?))
        .await
        .unwrap();
    assert_eq!(mode, "wal");
    let (synchronous, foreign_keys): (i64, i64) = store
        .write(|tx| {
            let synchronous = tx.query_row("PRAGMA synchronous", [], |r| r.get(0))?;
            let foreign_keys = tx.query_row("PRAGMA foreign_keys", [], |r| r.get(0))?;
            Ok::<_, StoreError>((synchronous, foreign_keys))
        })
        .await
        .unwrap();
    assert_eq!(synchronous, 2, "synchronous should be FULL");
    assert_eq!(foreign_keys, 1);
    store.close().await.unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn writes_apply_in_submission_order_for_every_submitter() {
    let dir = tempfile::tempdir().unwrap();
    let store = std::sync::Arc::new(open_store(&dir, 2).await);
    create_table(&store).await;

    let mut tasks = Vec::new();
    for writer in 0..8_i64 {
        let store = std::sync::Arc::clone(&store);
        tasks.push(tokio::spawn(async move {
            for seq in 0..50_i64 {
                store
                    .write(move |tx| {
                        tx.execute(
                            "INSERT INTO items (writer, seq) VALUES (?1, ?2)",
                            (writer, seq),
                        )?;
                        Ok::<_, StoreError>(())
                    })
                    .await
                    .unwrap();
            }
        }));
    }
    for task in tasks {
        task.await.unwrap();
    }

    let rows: Vec<(i64, i64)> = store
        .read(|conn| {
            let mut statement = conn.prepare("SELECT writer, seq FROM items ORDER BY id")?;
            let rows = statement
                .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
                .collect::<Result<Vec<_>, _>>()?;
            Ok::<_, StoreError>(rows)
        })
        .await
        .unwrap();
    assert_eq!(rows.len(), 400);
    for writer in 0..8 {
        let seqs: Vec<i64> = rows.iter().filter(|r| r.0 == writer).map(|r| r.1).collect();
        assert_eq!(
            seqs,
            (0..50).collect::<Vec<_>>(),
            "writer {writer} out of order"
        );
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn reads_see_committed_state_while_a_write_is_open() {
    let dir = tempfile::tempdir().unwrap();
    let store = std::sync::Arc::new(open_store(&dir, 2).await);
    create_table(&store).await;
    store
        .write(|tx| {
            tx.execute("INSERT INTO items (writer, seq) VALUES (0, 0)", [])?;
            Ok::<_, StoreError>(())
        })
        .await
        .unwrap();

    let (started_tx, started_rx) = std_mpsc::channel();
    let writing = {
        let store = std::sync::Arc::clone(&store);
        tokio::spawn(async move {
            store
                .write(move |tx| {
                    tx.execute("INSERT INTO items (writer, seq) VALUES (0, 1)", [])?;
                    started_tx.send(()).unwrap();
                    std::thread::sleep(Duration::from_millis(400));
                    Ok::<_, StoreError>(())
                })
                .await
        })
    };
    tokio::task::spawn_blocking(move || started_rx.recv().unwrap())
        .await
        .unwrap();

    let started = Instant::now();
    assert_eq!(
        count(&store).await,
        1,
        "a read must not see an uncommitted write"
    );
    assert!(
        started.elapsed() < Duration::from_millis(300),
        "the read waited for the writer: {:?}",
        started.elapsed()
    );

    writing.await.unwrap().unwrap();
    assert_eq!(count(&store).await, 2);
}

#[tokio::test(flavor = "current_thread")]
async fn slow_reads_and_writes_do_not_block_the_runtime() {
    let dir = tempfile::tempdir().unwrap();
    let store = open_store(&dir, 1).await;
    create_table(&store).await;

    let slow_read = store.read(|_conn| {
        std::thread::sleep(Duration::from_millis(300));
        Ok::<_, StoreError>(Instant::now())
    });
    let timer = async {
        tokio::time::sleep(Duration::from_millis(20)).await;
        Instant::now()
    };
    let (read_done, timer_done) = tokio::join!(slow_read, timer);
    assert!(
        timer_done < read_done.unwrap(),
        "a slow read blocked the runtime"
    );

    let slow_write = store.write(|_tx| {
        std::thread::sleep(Duration::from_millis(300));
        Ok::<_, StoreError>(Instant::now())
    });
    let timer = async {
        tokio::time::sleep(Duration::from_millis(20)).await;
        Instant::now()
    };
    let (write_done, timer_done) = tokio::join!(slow_write, timer);
    assert!(
        timer_done < write_done.unwrap(),
        "a slow write blocked the runtime"
    );
}

#[tokio::test]
async fn a_failed_write_rolls_back_and_the_writer_keeps_working() {
    let dir = tempfile::tempdir().unwrap();
    let store = open_store(&dir, 1).await;
    create_table(&store).await;

    let refused = store
        .write(|tx| {
            tx.execute("INSERT INTO items (writer, seq) VALUES (0, 0)", [])?;
            Err::<(), _>(TestError::Refused)
        })
        .await;
    assert!(matches!(refused, Err(TestError::Refused)));
    assert_eq!(count(&store).await, 0);

    store
        .write(|tx| {
            tx.execute("INSERT INTO items (writer, seq) VALUES (0, 1)", [])?;
            Ok::<_, TestError>(())
        })
        .await
        .unwrap();
    assert_eq!(count(&store).await, 1);
}

#[tokio::test]
async fn a_panicking_write_rolls_back_and_the_writer_keeps_working() {
    let dir = tempfile::tempdir().unwrap();
    let store = open_store(&dir, 1).await;
    create_table(&store).await;

    let panicked = store
        .write(|tx| {
            tx.execute("INSERT INTO items (writer, seq) VALUES (0, 0)", [])?;
            if tx.is_autocommit() {
                return Ok::<(), StoreError>(());
            }
            panic!("deliberate panic inside a write");
        })
        .await;
    match panicked {
        Err(StoreError::WritePanicked { message }) => {
            assert!(message.contains("deliberate panic"));
        }
        other => panic!("expected WritePanicked, got {other:?}"),
    }
    assert_eq!(count(&store).await, 0);

    store
        .write(|tx| {
            tx.execute("INSERT INTO items (writer, seq) VALUES (0, 1)", [])?;
            Ok::<_, StoreError>(())
        })
        .await
        .unwrap();
    assert_eq!(count(&store).await, 1);
}

#[tokio::test]
async fn a_panicking_read_returns_its_connection_to_the_pool() {
    let dir = tempfile::tempdir().unwrap();
    let store = open_store(&dir, 1).await;
    create_table(&store).await;

    let panicked = store
        .read(|conn| {
            if conn.is_autocommit() {
                panic!("deliberate panic inside a read");
            }
            Ok::<(), StoreError>(())
        })
        .await;
    assert!(matches!(panicked, Err(StoreError::ReadPanicked { .. })));

    // With one connection, this read would hang if the panic had lost it.
    let after = tokio::time::timeout(Duration::from_secs(5), count(&store)).await;
    assert_eq!(after.unwrap(), 0);
}

#[tokio::test]
async fn read_connections_reject_writes() {
    let dir = tempfile::tempdir().unwrap();
    let store = open_store(&dir, 1).await;
    create_table(&store).await;
    let attempt = store
        .read(|conn| {
            conn.execute("INSERT INTO items (writer, seq) VALUES (0, 0)", [])?;
            Ok::<_, StoreError>(())
        })
        .await;
    assert!(
        matches!(attempt, Err(StoreError::Sqlite { .. })),
        "{attempt:?}"
    );
    assert_eq!(count(&store).await, 0);
}

#[tokio::test]
async fn opening_in_a_missing_directory_is_a_typed_error() {
    let dir = tempfile::tempdir().unwrap();
    let missing = dir.path().join("no-such-dir").join(STATE_DB_FILE);
    let result = Store::open(&missing, StoreConfig::default()).await;
    match result {
        Err(StoreError::Open { path, .. }) => assert_eq!(path, missing),
        Err(other) => panic!("expected Open, got {other:?}"),
        Ok(_) => panic!("opened a store in a missing directory"),
    }
}

#[tokio::test]
async fn close_finishes_queued_writes_and_data_persists() {
    let dir = tempfile::tempdir().unwrap();
    let store = open_store(&dir, 1).await;
    create_table(&store).await;
    store
        .write(|tx| {
            tx.execute("INSERT INTO items (writer, seq) VALUES (0, 0)", [])?;
            Ok::<_, StoreError>(())
        })
        .await
        .unwrap();
    store.close().await.unwrap();

    let reopened = open_store(&dir, 1).await;
    assert_eq!(count(&reopened).await, 1);
    reopened.close().await.unwrap();
}

#[tokio::test]
async fn a_failing_statement_reaches_the_callers_error_type() {
    let dir = tempfile::tempdir().unwrap();
    let store = open_store(&dir, 1).await;
    let result = store
        .write(|tx| {
            tx.execute("INSERT INTO missing_table VALUES (1)", [])?;
            Ok::<_, TestError>(())
        })
        .await;
    match result {
        Err(TestError::Store(StoreError::Sqlite { .. })) => {}
        other => panic!("expected a SQLite error through TestError, got {other:?}"),
    }
}
