//! Signed, hash-chained, append-only event log.
//!
//! Every event carries the BLAKE3 hash of its predecessor and is signed with the ed25519 key of
//! the device that wrote it. Editing, reordering or removing an event in the middle, or forging a
//! signature, is detected by [`verify`]. Removing the newest events is not visible in the chain
//! itself: a [`Head`] kept by each reader detects it. This is tamper *evidence*, not tamper
//! *prevention*: whoever controls a participant's key can still write new, correctly signed
//! events, which is why authors are recorded.
//!
//! The log is sans-IO: callers pass the timestamp, and persistence lives in `nero-store`.

mod keys;

use jiff::Timestamp;
use nero_core::DeviceId;
use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use keys::DeviceKey;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SignedEvent<P> {
    /// 1-based position in the log.
    pub seq: u64,
    /// Hex BLAKE3 hash of the previous event; `None` only for the first.
    pub prev: Option<String>,
    /// Wall-clock time as reported by the author. Informational: order comes from `seq`.
    pub at: Timestamp,
    pub author: DeviceId,
    pub payload: P,
    /// Hex BLAKE3 hash over (seq, prev, at, author, payload).
    pub hash: String,
    /// Hex ed25519 signature of `hash` by `author`.
    pub signature: String,
}

#[derive(Serialize)]
struct Header<'a, P> {
    seq: u64,
    prev: &'a Option<String>,
    at: &'a Timestamp,
    author: &'a DeviceId,
    payload: &'a P,
}

impl<P: Serialize> SignedEvent<P> {
    /// Recomputes the hash from the event's content.
    pub fn compute_hash(&self) -> String {
        let header = Header {
            seq: self.seq,
            prev: &self.prev,
            at: &self.at,
            author: &self.author,
            payload: &self.payload,
        };
        let bytes = serde_json::to_vec(&header).expect("event serializes");
        blake3::hash(&bytes).to_hex().to_string()
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum ChainError {
    #[error("event {seq}: content does not match its hash (edited)")]
    BadHash { seq: u64 },
    #[error("event {seq}: signature is not valid for its author")]
    BadSignature { seq: u64 },
    #[error("event {seq}: does not link to the previous event")]
    BrokenLink { seq: u64 },
    #[error("expected event {expected}, found {found} (removed or reordered)")]
    Gap { expected: u64, found: u64 },
    #[error(
        "the history ends at event {found}, but this device saw event {expected} (tail removed)"
    )]
    Truncated { expected: u64, found: u64 },
    #[error("event {seq} differs from the one this device saw (history rewritten)")]
    Forked { seq: u64 },
}

/// Checks one event on its own: its content matches its hash and its author signed that hash.
/// Used for events that arrive loose from other devices, before their place in a chain is known.
pub fn check_event<P: Serialize>(event: &SignedEvent<P>) -> Result<(), ChainError> {
    if event.compute_hash() != event.hash {
        return Err(ChainError::BadHash { seq: event.seq });
    }
    if !keys::verify_signature(&event.author, &event.hash, &event.signature) {
        return Err(ChainError::BadSignature { seq: event.seq });
    }
    Ok(())
}

/// Checks the whole chain: sequence, links, hashes and signatures.
pub fn verify<P: Serialize>(events: &[SignedEvent<P>]) -> Result<(), ChainError> {
    let mut prev: Option<&str> = None;
    for (i, event) in events.iter().enumerate() {
        let expected = i as u64 + 1;
        if event.seq != expected {
            return Err(ChainError::Gap {
                expected,
                found: event.seq,
            });
        }
        if event.prev.as_deref() != prev {
            return Err(ChainError::BrokenLink { seq: event.seq });
        }
        check_event(event)?;
        prev = Some(&event.hash);
    }
    Ok(())
}

/// An in-memory append-only log. Events can only be added through [`EventLog::append`].
#[derive(Clone, Debug)]
pub struct EventLog<P> {
    events: Vec<SignedEvent<P>>,
}

impl<P> Default for EventLog<P> {
    fn default() -> Self {
        Self { events: Vec::new() }
    }
}

impl<P: Serialize> EventLog<P> {
    pub fn new() -> Self {
        Self::default()
    }

    /// Rebuilds a log from stored events, refusing it if the chain does not verify.
    pub fn from_events(events: Vec<SignedEvent<P>>) -> Result<Self, ChainError> {
        verify(&events)?;
        Ok(Self { events })
    }

    pub fn append(&mut self, key: &DeviceKey, payload: P, at: Timestamp) -> &SignedEvent<P> {
        let event = self.seal(key, payload, at);
        self.events.push(event);
        self.events.last().expect("just pushed")
    }

    /// Signs `payload` as the next event of this log without adding it, so a caller can check it
    /// (for example apply it to derived state) before committing it with [`EventLog::push`].
    pub fn seal(&self, key: &DeviceKey, payload: P, at: Timestamp) -> SignedEvent<P> {
        let mut event = SignedEvent {
            seq: self.events.len() as u64 + 1,
            prev: self.events.last().map(|e| e.hash.clone()),
            at,
            author: key.device_id(),
            payload,
            hash: String::new(),
            signature: String::new(),
        };
        event.hash = event.compute_hash();
        event.signature = key.sign_hex(&event.hash);
        event
    }

    /// Adds an event sealed for this position. Refuses one that does not continue the log.
    pub fn push(&mut self, event: SignedEvent<P>) -> Result<&SignedEvent<P>, ChainError> {
        let expected = self.events.len() as u64 + 1;
        if event.seq != expected {
            return Err(ChainError::Gap {
                expected,
                found: event.seq,
            });
        }
        if event.prev.as_deref() != self.events.last().map(|e| e.hash.as_str()) {
            return Err(ChainError::BrokenLink { seq: event.seq });
        }
        self.events.push(event);
        Ok(self.events.last().expect("just pushed"))
    }

    pub fn events(&self) -> &[SignedEvent<P>] {
        &self.events
    }

    pub fn into_events(self) -> Vec<SignedEvent<P>> {
        self.events
    }
}

/// The last event a device has seen of a log: its position and hash.
///
/// A chain alone cannot show that its newest events were removed. Each device therefore keeps the
/// head it last saw, outside the log's storage, and checks every later copy against it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Head {
    pub seq: u64,
    pub hash: String,
}

impl Head {
    /// The head of `events`, or `None` for an empty log.
    pub fn of<P>(events: &[SignedEvent<P>]) -> Option<Self> {
        events.last().map(|e| Self {
            seq: e.seq,
            hash: e.hash.clone(),
        })
    }

    /// Checks that `events` (already verified) still contain this head unchanged.
    pub fn check<P>(&self, events: &[SignedEvent<P>]) -> Result<(), ChainError> {
        let found = events.len() as u64;
        let Some(event) = usize::try_from(self.seq)
            .ok()
            .and_then(|i| i.checked_sub(1))
            .and_then(|i| events.get(i))
        else {
            return Err(ChainError::Truncated {
                expected: self.seq,
                found,
            });
        };
        if event.hash != self.hash {
            return Err(ChainError::Forked { seq: self.seq });
        }
        Ok(())
    }
}
