//! The Writer_Task: one thread that owns the only read-write connection and applies every
//! write in the order it was submitted (Requirement 3.2).

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::PathBuf;
use std::thread::JoinHandle;
use std::time::Duration;

use rusqlite::{Connection, Transaction, TransactionBehavior};
use tokio::sync::{mpsc, oneshot};

use crate::connection::open_writer;
use crate::error::{StoreError, panic_message};

/// One queued write. It owns its result channel and always answers on it.
type Job = Box<dyn FnOnce(&mut Connection) + Send>;

/// Handle to the writer thread.
pub(crate) struct Writer {
    queue: Option<mpsc::Sender<Job>>,
    thread: Option<JoinHandle<()>>,
}

impl Writer {
    /// Starts the writer thread and waits until its connection is open and configured.
    pub(crate) async fn start(
        path: PathBuf,
        busy_timeout: Duration,
        queue_capacity: usize,
    ) -> Result<Self, StoreError> {
        let (queue, mut jobs) = mpsc::channel::<Job>(queue_capacity);
        let (ready, opened) = oneshot::channel::<Result<(), StoreError>>();
        let thread = std::thread::Builder::new()
            .name("hexward-store-writer".to_string())
            .spawn(move || {
                let mut connection = match open_writer(&path, busy_timeout) {
                    Ok(connection) => connection,
                    Err(error) => {
                        deliver(ready, Err(error));
                        return;
                    }
                };
                if ready.send(Ok(())).is_err() {
                    // Whoever started the store stopped waiting, so nobody can submit work.
                    return;
                }
                // The queue preserves send order, so jobs run in submission order.
                while let Some(job) = jobs.blocking_recv() {
                    job(&mut connection);
                }
            })
            .map_err(|source| StoreError::SpawnWriter { source })?;

        let writer = Self {
            queue: Some(queue),
            thread: Some(thread),
        };
        match opened.await {
            Ok(Ok(())) => Ok(writer),
            Ok(Err(error)) => Err(error),
            Err(_) => Err(writer
                .close()
                .await
                .err()
                .unwrap_or(StoreError::WriterStopped)),
        }
    }

    /// Runs `operation` in one transaction on the writer thread. The transaction commits if
    /// `operation` returns `Ok`, and rolls back if it returns `Err` or panics.
    pub(crate) async fn write<T, E, F>(&self, operation: F) -> Result<T, E>
    where
        F: FnOnce(&Transaction<'_>) -> Result<T, E> + Send + 'static,
        T: Send + 'static,
        E: From<StoreError> + Send + 'static,
    {
        let queue = self.queue.as_ref().ok_or(StoreError::WriterStopped)?;
        let (answer, outcome) = oneshot::channel();
        let job: Job = Box::new(move |connection: &mut Connection| {
            deliver(answer, run_in_transaction(connection, operation));
        });
        queue
            .send(job)
            .await
            .map_err(|_| E::from(StoreError::WriterStopped))?;
        // The job always answers unless the writer thread died before running it.
        outcome
            .await
            .map_err(|_| E::from(StoreError::WriterStopped))?
    }

    /// Stops accepting writes, lets queued writes finish, and joins the thread.
    pub(crate) async fn close(mut self) -> Result<(), StoreError> {
        self.queue = None;
        let Some(thread) = self.thread.take() else {
            return Ok(());
        };
        let joined = tokio::task::spawn_blocking(move || thread.join())
            .await
            .map_err(|_| StoreError::WriterStopped)?;
        joined.map_err(|payload| StoreError::WriterPanicked {
            message: panic_message(payload.as_ref()),
        })
    }
}

fn run_in_transaction<T, E, F>(connection: &mut Connection, operation: F) -> Result<T, E>
where
    F: FnOnce(&Transaction<'_>) -> Result<T, E>,
    E: From<StoreError>,
{
    // IMMEDIATE takes the write lock up front, so a transaction never fails half way
    // because it could not upgrade from a read lock.
    let transaction = connection
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .map_err(|source| E::from(StoreError::Begin { source }))?;
    match catch_unwind(AssertUnwindSafe(|| operation(&transaction))) {
        Ok(Ok(value)) => {
            transaction
                .commit()
                .map_err(|source| E::from(StoreError::Commit { source }))?;
            Ok(value)
        }
        Ok(Err(error)) => {
            transaction
                .rollback()
                .map_err(|source| E::from(StoreError::Rollback { source }))?;
            Err(error)
        }
        Err(payload) => {
            transaction
                .rollback()
                .map_err(|source| E::from(StoreError::Rollback { source }))?;
            Err(E::from(StoreError::WritePanicked {
                message: panic_message(payload.as_ref()),
            }))
        }
    }
}

/// Sends a result to a caller who may have stopped waiting. A caller that cancelled its
/// future has nobody to report to; the work's outcome in the store stands either way.
fn deliver<T>(answer: oneshot::Sender<T>, value: T) {
    if answer.send(value).is_err() {
        // The receiver was dropped: the caller cancelled and will never read the result.
    }
}
