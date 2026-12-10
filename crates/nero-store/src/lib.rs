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
    /// The history grew or changed since the replacement was computed: nothing was replaced.
    #[error("the run's history changed while it was being synced; sync it again")]
    Moved {
        expected: String,
        found: Option<String>,
    },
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

/// The hash of a stored event body.
fn hash_of(body: &str) -> Result<String> {
    let value: serde_json::Value = serde_json::from_str(body)?;
    value["hash"]
        .as_str()
        .map(str::to_owned)
        .ok_or_else(|| StoreError::Db("stored event has no hash".into()))
}

/// Refuses unless the last stored body is the event named `based_on`.
fn check_base(last: Option<&str>, based_on: &str) -> Result<()> {
    let found = last.map(hash_of).transpose()?;
    if found.as_deref() != Some(based_on) {
        return Err(StoreError::Moved {
            expected: based_on.to_owned(),
            found,
        });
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
    ///
    /// `based_on` is the hash of the last event the replacement was computed from. Inside the
    /// transaction the last stored event must still be that one: if anything was recorded since,
    /// [`StoreError::Moved`] is returned and nothing changes, so a concurrent write is never
    /// dropped.
    fn replace_from<P: Serialize + Sync>(
        &self,
        run: RunId,
        from: u64,
        based_on: &str,
        events: &[SignedEvent<P>],
    ) -> impl Future<Output = Result<()>> + Send;

    fn runs(&self) -> impl Future<Output = Result<Vec<RunId>>> + Send;
}
