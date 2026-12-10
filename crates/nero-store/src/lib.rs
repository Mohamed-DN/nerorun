//! Persistence for signed event logs.
//!
//! The store is append-only and enforces contiguity: event `n + 1` is the only one that can follow
//! event `n`. It does not verify signatures — that is `nero-log`'s job when a run is opened — but
//! it refuses anything that would leave a hole or overwrite history.

mod memory;
mod turso_store;

use std::future::Future;

use nero_core::RunId;
use nero_log::SignedEvent;
use serde::{Serialize, de::DeserializeOwned};
use thiserror::Error;

pub use memory::MemoryStore;
pub use turso_store::TursoStore;

#[derive(Debug, Error)]
pub enum StoreError {
    #[error("event out of sequence: expected {expected}, got {found}")]
    OutOfSequence { expected: u64, found: u64 },
    #[error("database error: {0}")]
    Db(String),
    #[error("stored event cannot be decoded: {0}")]
    Codec(#[from] serde_json::Error),
}

/// Checks that `events` start at `from` and are contiguous, and that `from` does not leave a hole.
fn check_replacement<P>(last: u64, from: u64, events: &[SignedEvent<P>]) -> Result<()> {
    if from == 0 || from > last + 1 {
        return Err(StoreError::OutOfSequence {
            expected: last + 1,
            found: from,
        });
    }
    for (i, event) in events.iter().enumerate() {
        let expected = from + i as u64;
        if event.seq != expected {
            return Err(StoreError::OutOfSequence {
                expected,
                found: event.seq,
            });
        }
    }
    Ok(())
}

pub type Result<T> = std::result::Result<T, StoreError>;

/// Append-only storage of signed events, grouped by run.
pub trait Store {
    fn append<P: Serialize + Sync>(
        &self,
        run: RunId,
        event: &SignedEvent<P>,
    ) -> impl Future<Output = Result<()>> + Send;

    fn load<P: DeserializeOwned + Send>(
        &self,
        run: RunId,
    ) -> impl Future<Output = Result<Vec<SignedEvent<P>>>> + Send;

    /// Replaces the events from position `from` onwards with `events` (which must start at `from`
    /// and be contiguous), in one transaction. Used only by sync, after every replaced event is
    /// safely in the mailbox: a run's history may be re-based, never lost.
    fn replace_from<P: Serialize + Sync>(
        &self,
        run: RunId,
        from: u64,
        events: &[SignedEvent<P>],
    ) -> impl Future<Output = Result<()>> + Send;

    fn runs(&self) -> impl Future<Output = Result<Vec<RunId>>> + Send;
}
