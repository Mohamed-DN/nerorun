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
pub mod note;

use jiff::Timestamp;
use nero_core::DeviceId;
use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use keys::DeviceKey;

/// Event formats this version can read. 1: ed25519 only (every history before format 2).
/// 2: names its format in the signed hash and may carry cosignatures by other algorithms.
pub const FORMATS: [u8; 2] = [1, 2];

/// The format new logs are written in.
pub const CURRENT_FORMAT: u8 = 2;

fn format_one() -> u8 {
    1
}

fn is_format_one(format: &u8) -> bool {
    *format == 1
}

/// A signature algorithm an event can be cosigned with. More come with post-quantum support
/// (ADR 0010); a verifier refuses an algorithm it does not know.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum Alg {
    Ed25519,
}

impl Alg {
    fn verify(self, key_hex: &str, message: &str, sig_hex: &str) -> bool {
        match self {
            Alg::Ed25519 => DeviceId::from_hex(key_hex)
                .is_some_and(|key| keys::verify_signature(&key, message, sig_hex)),
        }
    }
}

/// A signature of the event's hash by another key and algorithm. The algorithm and key are
/// part of the hashed header, so a cosignature cannot be swapped or removed unnoticed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Cosignature {
    pub alg: Alg,
    /// Hex public key.
    pub key: String,
    /// Hex signature of `hash`.
    pub sig: String,
}

/// A key that cosigns events (for example a post-quantum key of the same device).
pub trait Cosigner {
    fn alg(&self) -> Alg;
    fn public_key_hex(&self) -> String;
    fn sign_hex(&self, hash: &str) -> String;
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SignedEvent<P> {
    /// Event format (see [`FORMATS`]). Left out of the JSON when 1, so older events keep their
    /// exact bytes.
    #[serde(default = "format_one", skip_serializing_if = "is_format_one")]
    pub format: u8,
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
    /// Format 2 only: signatures of `hash` by other algorithms, all of which must hold.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cosignatures: Vec<Cosignature>,
}

#[derive(Serialize)]
struct Header<'a, P> {
    seq: u64,
    prev: &'a Option<String>,
    at: &'a Timestamp,
    author: &'a DeviceId,
    payload: &'a P,
}

#[derive(Serialize)]
struct HeaderV2<'a, P> {
    format: u8,
    seq: u64,
    prev: &'a Option<String>,
    at: &'a Timestamp,
    author: &'a DeviceId,
    payload: &'a P,
    cosigners: Vec<(Alg, &'a str)>,
}

impl<P: Serialize> SignedEvent<P> {
    /// Recomputes the hash from the event's content.
    pub fn compute_hash(&self) -> String {
        let bytes = if self.format == 1 {
            serde_json::to_vec(&Header {
                seq: self.seq,
                prev: &self.prev,
                at: &self.at,
                author: &self.author,
                payload: &self.payload,
            })
        } else {
            serde_json::to_vec(&HeaderV2 {
                format: self.format,
                seq: self.seq,
                prev: &self.prev,
                at: &self.at,
                author: &self.author,
                payload: &self.payload,
                cosigners: self
                    .cosignatures
                    .iter()
                    .map(|c| (c.alg, c.key.as_str()))
                    .collect(),
            })
        }
        .expect("event serializes");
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
    #[error("event {seq}: format {format} is not supported by this version")]
    UnsupportedFormat { seq: u64, format: u8 },
    #[error("event {seq}: a cosignature is not valid")]
    BadCosignature { seq: u64 },
    #[error("event {seq}: its format differs from the rest of the history")]
    MixedFormat { seq: u64 },
}

/// Checks one event on its own: its content matches its hash and its author signed that hash.
/// Used for events that arrive loose from other devices, before their place in a chain is known.
pub fn check_event<P: Serialize>(event: &SignedEvent<P>) -> Result<(), ChainError> {
    if !FORMATS.contains(&event.format) {
        return Err(ChainError::UnsupportedFormat {
            seq: event.seq,
            format: event.format,
        });
    }
    if event.format == 1 && !event.cosignatures.is_empty() {
        return Err(ChainError::BadCosignature { seq: event.seq });
    }
    if event.compute_hash() != event.hash {
        return Err(ChainError::BadHash { seq: event.seq });
    }
    if !keys::verify_signature(&event.author, &event.hash, &event.signature) {
        return Err(ChainError::BadSignature { seq: event.seq });
    }
    for c in &event.cosignatures {
        if !c.alg.verify(&c.key, &event.hash, &c.sig) {
            return Err(ChainError::BadCosignature { seq: event.seq });
        }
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
        if event.format != events[0].format {
            return Err(ChainError::MixedFormat { seq: event.seq });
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
    /// Format of every event of this log: the first event's, or [`CURRENT_FORMAT`] for a new log.
    format: u8,
}

impl<P> Default for EventLog<P> {
    fn default() -> Self {
        Self {
            events: Vec::new(),
            format: CURRENT_FORMAT,
        }
    }
}

impl<P: Serialize> EventLog<P> {
    pub fn new() -> Self {
        Self::default()
    }

    /// An empty log written in `format` (1 only to continue or reproduce older histories).
    pub fn with_format(format: u8) -> Self {
        Self {
            events: Vec::new(),
            format,
        }
    }

    /// Rebuilds a log from stored events, refusing it if the chain does not verify.
    pub fn from_events(events: Vec<SignedEvent<P>>) -> Result<Self, ChainError> {
        verify(&events)?;
        let format = events.first().map_or(CURRENT_FORMAT, |e| e.format);
        Ok(Self { events, format })
    }

    pub fn append(&mut self, key: &DeviceKey, payload: P, at: Timestamp) -> &SignedEvent<P> {
        let event = self.seal(key, payload, at);
        self.events.push(event);
        self.events.last().expect("just pushed")
    }

    /// Signs `payload` as the next event of this log without adding it, so a caller can check it
    /// (for example apply it to derived state) before committing it with [`EventLog::push`].
    pub fn seal(&self, key: &DeviceKey, payload: P, at: Timestamp) -> SignedEvent<P> {
        self.seal_cosigned(key, &[], payload, at)
    }

    /// Like [`EventLog::append`], with cosignatures by `cosigners` (format 2 logs only).
    pub fn append_cosigned(
        &mut self,
        key: &DeviceKey,
        cosigners: &[&dyn Cosigner],
        payload: P,
        at: Timestamp,
    ) -> &SignedEvent<P> {
        let event = self.seal_cosigned(key, cosigners, payload, at);
        self.events.push(event);
        self.events.last().expect("just pushed")
    }

    /// Like [`EventLog::seal`], with cosignatures by `cosigners`.
    ///
    /// # Panics
    /// If cosigners are given to a format 1 log, which cannot carry them.
    pub fn seal_cosigned(
        &self,
        key: &DeviceKey,
        cosigners: &[&dyn Cosigner],
        payload: P,
        at: Timestamp,
    ) -> SignedEvent<P> {
        assert!(
            self.format != 1 || cosigners.is_empty(),
            "format 1 events cannot carry cosignatures"
        );
        let mut event = SignedEvent {
            format: self.format,
            seq: self.events.len() as u64 + 1,
            prev: self.events.last().map(|e| e.hash.clone()),
            at,
            author: key.device_id(),
            payload,
            hash: String::new(),
            signature: String::new(),
            cosignatures: cosigners
                .iter()
                .map(|c| Cosignature {
                    alg: c.alg(),
                    key: c.public_key_hex(),
                    sig: String::new(),
                })
                .collect(),
        };
        event.hash = event.compute_hash();
        event.signature = key.sign_hex(&event.hash);
        for (slot, c) in event.cosignatures.iter_mut().zip(cosigners) {
            slot.sig = c.sign_hex(&event.hash);
        }
        event
    }

    /// Adds an event sealed for this position. Refuses one that does not continue the log.
    pub fn push(&mut self, event: SignedEvent<P>) -> Result<&SignedEvent<P>, ChainError> {
        if event.format != self.format {
            return Err(ChainError::MixedFormat { seq: event.seq });
        }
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
