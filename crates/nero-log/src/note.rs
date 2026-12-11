//! Signed checkpoints of a run, in the C2SP formats: `signed-note` (the envelope),
//! `tlog-checkpoint` (origin, size, root hash) and `tlog-cosignature/v1` (a witness's timestamped
//! cosignature, signature type 0x04).
//!
//! A run's log is a hash chain, not a Merkle tree. Its checkpoint names the run as the origin,
//! the number of events as the size and the BLAKE3 hash of the head event as the root hash: the
//! head commits to every event before it, so "consistent with an earlier checkpoint" means the
//! later history holds the earlier head unchanged at the same position ([`crate::Head::check`]).
//! The formats are C2SP's; the root hash is not an RFC 6962 Merkle root, so generic tlog tools can
//! read and verify these notes but not prove inclusion in them.

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};
use nero_core::DeviceId;
use sha2::{Digest, Sha256};

use crate::DeviceKey;

/// Signature type of a plain Ed25519 note signature (the log's own).
pub const ED25519: u8 = 0x01;
/// Signature type of a timestamped Ed25519 checkpoint cosignature (a witness).
pub const COSIGNATURE: u8 = 0x04;

const DASH: &str = "\u{2014} ";
/// Signatures read from one note at most; the spec asks for at least 16.
const MAX_SIGNATURES: usize = 64;

/// What is wrong with a note.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum NoteError {
    #[error("not a signed note: {0}")]
    Malformed(String),
    #[error("not a checkpoint: {0}")]
    NotCheckpoint(String),
    #[error("the signature of {0} does not verify")]
    BadSignature(String),
}

/// The 4-byte key ID: the first bytes of SHA-256(name || 0x0A || type || public key).
pub fn key_id(name: &str, sig_type: u8, public: &[u8]) -> u32 {
    let mut h = Sha256::new();
    h.update(name.as_bytes());
    h.update([b'\n', sig_type]);
    h.update(public);
    let d = h.finalize();
    u32::from_be_bytes([d[0], d[1], d[2], d[3]])
}

/// A device's key name in notes: `nerorun.dev/device/<public key in hex>`. One per device.
pub fn key_name(device: DeviceId) -> String {
    format!("nerorun.dev/device/{}", device.to_hex())
}

/// The verifier key text, `<name>+<key id>+<base64(type || public key)>`.
pub fn vkey(name: &str, sig_type: u8, public: &[u8; 32]) -> String {
    let mut bytes = vec![sig_type];
    bytes.extend_from_slice(public);
    format!(
        "{name}+{:08x}+{}",
        key_id(name, sig_type, public),
        STANDARD.encode(bytes)
    )
}

/// One signature line of a note.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NoteSignature {
    pub name: String,
    pub key_id: u32,
    /// What follows the key ID: the signature, or for a cosignature the 8-byte timestamp and then
    /// the signature.
    pub value: Vec<u8>,
}

impl NoteSignature {
    fn line(&self) -> String {
        let mut bytes = self.key_id.to_be_bytes().to_vec();
        bytes.extend_from_slice(&self.value);
        format!("{DASH}{} {}\n", self.name, STANDARD.encode(bytes))
    }
}

/// A signed note: its text (ending in a newline) and its signature lines.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Note {
    pub text: String,
    pub signatures: Vec<NoteSignature>,
}

fn check_text(text: &str) -> Result<(), NoteError> {
    if !text.ends_with('\n') {
        return Err(NoteError::Malformed(
            "the text must end with a newline".into(),
        ));
    }
    if text.chars().any(|c| c < ' ' && c != '\n') {
        return Err(NoteError::Malformed(
            "control characters in the text".into(),
        ));
    }
    Ok(())
}

fn check_name(name: &str) -> Result<(), NoteError> {
    if name.is_empty()
        || name.len() > 255
        || name.contains('+')
        || name.chars().any(|c| c.is_whitespace() || c < ' ')
    {
        return Err(NoteError::Malformed(format!("`{name}` is not a key name")));
    }
    Ok(())
}

impl Note {
    /// Reads a note: text, blank line, signature lines.
    pub fn parse(note: &str) -> Result<Self, NoteError> {
        let bad = |why: &str| NoteError::Malformed(why.to_owned());
        let split = note
            .rfind("\n\n")
            .ok_or_else(|| bad("no blank line before the signatures"))?;
        let (text, sigs) = (&note[..=split], &note[split + 2..]);
        check_text(text)?;
        if !sigs.ends_with('\n') {
            return Err(bad("the last signature line must end with a newline"));
        }
        let mut signatures = Vec::new();
        for line in sigs[..sigs.len() - 1].split('\n') {
            if signatures.len() == MAX_SIGNATURES {
                return Err(bad("too many signatures"));
            }
            let rest = line
                .strip_prefix(DASH)
                .ok_or_else(|| bad("a signature line must start with an em dash and a space"))?;
            let (name, b64) = rest
                .split_once(' ')
                .ok_or_else(|| bad("a signature line needs a key name and a signature"))?;
            check_name(name)?;
            let bytes = STANDARD
                .decode(b64)
                .map_err(|_| bad("a signature is not canonical base64"))?;
            if bytes.len() < 5 {
                return Err(bad("a signature is too short"));
            }
            signatures.push(NoteSignature {
                name: name.to_owned(),
                key_id: u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]),
                value: bytes[4..].to_vec(),
            });
        }
        if signatures.is_empty() {
            return Err(bad("no signatures"));
        }
        Ok(Self {
            text: text.to_owned(),
            signatures,
        })
    }

    /// The note as text: its text, a blank line and one line per signature.
    pub fn render(&self) -> String {
        let mut out = self.text.clone();
        out.push('\n');
        for s in &self.signatures {
            out.push_str(&s.line());
        }
        out
    }

    /// The text signed by `key` under `name` with a plain Ed25519 signature (type 0x01).
    pub fn sign(text: &str, name: &str, key: &DeviceKey) -> Result<Self, NoteError> {
        check_text(text)?;
        check_name(name)?;
        let signing = SigningKey::from_bytes(&key.to_bytes());
        let public = signing.verifying_key().to_bytes();
        Ok(Self {
            text: text.to_owned(),
            signatures: vec![NoteSignature {
                name: name.to_owned(),
                key_id: key_id(name, ED25519, &public),
                value: signing.sign(text.as_bytes()).to_bytes().to_vec(),
            }],
        })
    }

    /// Checks the plain Ed25519 signature of the key `name` with this public key, if the note
    /// carries one (matched by name and key ID, as the spec requires). `Ok(false)` when absent.
    pub fn verify(&self, name: &str, public: &[u8; 32]) -> Result<bool, NoteError> {
        let id = key_id(name, ED25519, public);
        let Some(sig) = self
            .signatures
            .iter()
            .find(|s| s.name == name && s.key_id == id)
        else {
            return Ok(false);
        };
        let key = VerifyingKey::from_bytes(public)
            .map_err(|_| NoteError::BadSignature(name.to_owned()))?;
        let signature = Signature::from_slice(&sig.value)
            .map_err(|_| NoteError::BadSignature(name.to_owned()))?;
        key.verify(self.text.as_bytes(), &signature)
            .map_err(|_| NoteError::BadSignature(name.to_owned()))?;
        Ok(true)
    }
}

/// A checkpoint of a run's log.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Checkpoint {
    /// `nerorun.dev/run/<run id>`.
    pub origin: String,
    /// Events in the log at the checkpoint.
    pub size: u64,
    /// BLAKE3 hash of the event at position `size`.
    pub hash: [u8; 32],
}

impl Checkpoint {
    /// The checkpoint of a run's log as it stands.
    pub fn of<P>(run: nero_core::RunId, events: &[crate::SignedEvent<P>]) -> Option<Self> {
        let head = events.last()?;
        let mut hash = [0u8; 32];
        hex::decode_to_slice(&head.hash, &mut hash).ok()?;
        Some(Self {
            origin: origin(run),
            size: head.seq,
            hash,
        })
    }

    /// The note text: origin, size and root hash, one per line.
    pub fn text(&self) -> String {
        format!(
            "{}\n{}\n{}\n",
            self.origin,
            self.size,
            STANDARD.encode(self.hash)
        )
    }

    /// Reads a checkpoint from a note's text. Extension lines are refused: NERORUN writes none.
    pub fn parse(text: &str) -> Result<Self, NoteError> {
        let bad = |why: &str| NoteError::NotCheckpoint(why.to_owned());
        let lines: Vec<&str> = text
            .strip_suffix('\n')
            .ok_or_else(|| bad("no final newline"))?
            .split('\n')
            .collect();
        let [origin, size, hash] = lines[..] else {
            return Err(bad("it needs exactly an origin, a size and a hash"));
        };
        check_name(origin).map_err(|_| bad("the origin is not valid"))?;
        if size.is_empty() || (size.len() > 1 && size.starts_with('0')) {
            return Err(bad("the size is not a plain decimal number"));
        }
        let size: u64 = size.parse().map_err(|_| bad("the size is not a number"))?;
        let bytes = STANDARD
            .decode(hash)
            .map_err(|_| bad("the hash is not canonical base64"))?;
        let hash: [u8; 32] = bytes
            .try_into()
            .map_err(|_| bad("the hash is not 32 bytes"))?;
        Ok(Self {
            origin: (*origin).to_owned(),
            size,
            hash,
        })
    }

    /// The run this checkpoint is of, from its origin.
    pub fn run(&self) -> Option<nero_core::RunId> {
        self.origin.strip_prefix("nerorun.dev/run/")?.parse().ok()
    }

    /// The head it names, to check a history against with [`crate::Head::check`].
    pub fn head(&self) -> crate::Head {
        crate::Head {
            seq: self.size,
            hash: hex::encode(self.hash),
        }
    }

    fn cosigned_message(&self, time: u64) -> String {
        format!("cosignature/v1\ntime {time}\n{}", self.text())
    }

    /// Signed by the device that wrote the history (plain Ed25519, type 0x01).
    pub fn sign(&self, key: &DeviceKey) -> Note {
        Note::sign(&self.text(), &key_name(key.device_id()), key)
            .expect("a checkpoint text is valid")
    }

    /// Adds `witness`'s timestamped cosignature (type 0x04) to `note`, which must hold this
    /// checkpoint. `time` is POSIX seconds.
    pub fn cosign(&self, note: &mut Note, witness: &DeviceKey, time: u64) {
        let signing = SigningKey::from_bytes(&witness.to_bytes());
        let public = signing.verifying_key().to_bytes();
        let name = key_name(witness.device_id());
        let mut value = time.to_be_bytes().to_vec();
        value.extend_from_slice(
            &signing
                .sign(self.cosigned_message(time).as_bytes())
                .to_bytes(),
        );
        let id = key_id(&name, COSIGNATURE, &public);
        note.signatures
            .retain(|s| !(s.name == name && s.key_id == id));
        note.signatures.push(NoteSignature {
            name,
            key_id: id,
            value,
        });
    }

    /// The devices whose cosignatures on `note` verify, with their timestamps. A cosignature that
    /// names a device but does not verify is an error, as the spec asks.
    pub fn cosigners(&self, note: &Note) -> Result<Vec<(DeviceId, u64)>, NoteError> {
        let mut out = Vec::new();
        for s in &note.signatures {
            let Some(hexkey) = s.name.strip_prefix("nerorun.dev/device/") else {
                continue;
            };
            let Some(device) = DeviceId::from_hex(hexkey) else {
                continue;
            };
            if s.key_id != key_id(&s.name, COSIGNATURE, &device.0) {
                continue; // not a cosignature (perhaps the author's own signature)
            }
            let bad = || NoteError::BadSignature(s.name.clone());
            if s.value.len() != 8 + 64 {
                return Err(bad());
            }
            let time = u64::from_be_bytes(s.value[..8].try_into().expect("8 bytes"));
            let key = VerifyingKey::from_bytes(&device.0).map_err(|_| bad())?;
            let sig = Signature::from_slice(&s.value[8..]).map_err(|_| bad())?;
            key.verify(self.cosigned_message(time).as_bytes(), &sig)
                .map_err(|_| bad())?;
            out.push((device, time));
        }
        Ok(out)
    }
}

/// The origin of a run's checkpoints.
pub fn origin(run: nero_core::RunId) -> String {
    format!("nerorun.dev/run/{run}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_specs_own_example_verifies() {
        // From C2SP signed-note: the vkey and note given there.
        let vkey = "example.com/foo+530d903a+AekyeRrm56hApGFkyQR4ZCbV54Id2LKaANYcrnKv3U2k";
        let note = "This is an example message.\n\n\u{2014} example.com/foo Uw2QOkn8srV1yJGh2VYRlL1Tnagv1YEq6TfXppzi2ONncAlTgK7Ztg1ERYNZXsYjOBH3mFXmRKuwHjG1Yu72IneyaQM=\n";
        let raw = STANDARD.decode(vkey.rsplit('+').next().unwrap()).unwrap();
        assert_eq!(raw[0], ED25519);
        let public: [u8; 32] = raw[1..].try_into().unwrap();
        assert_eq!(super::vkey("example.com/foo", ED25519, &public), vkey);
        let parsed = Note::parse(note).unwrap();
        assert_eq!(parsed.signatures[0].key_id, 0x530d903a);
        assert!(parsed.verify("example.com/foo", &public).unwrap());
        assert_eq!(parsed.render(), note, "rendering gives back the same bytes");
        let mut changed = parsed.clone();
        changed.text = "This is another message.\n".into();
        assert!(changed.verify("example.com/foo", &public).is_err());
    }

    #[test]
    fn malformed_notes_are_refused() {
        for bad in [
            "no blank line\n\u{2014} a AAAAAA==\n",
            "text\n\n- a AAAAAAAA\n",
            "text\n\n\u{2014} a+b AAAAAAAA\n",
            "text\n\n\u{2014} a AAAAAAAA",
            "te\u{7}xt\n\n\u{2014} a AAAAAAAA\n",
        ] {
            assert!(Note::parse(bad).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn a_checkpoint_round_trips_and_a_witness_cosigns_it() {
        let author = DeviceKey::generate();
        let witness = DeviceKey::generate();
        let run = nero_core::RunId::new();
        let cp = Checkpoint {
            origin: origin(run),
            size: 12,
            hash: [7; 32],
        };
        assert_eq!(Checkpoint::parse(&cp.text()).unwrap(), cp);
        assert_eq!(cp.run(), Some(run));
        let mut note = cp.sign(&author);
        cp.cosign(&mut note, &witness, 1_765_400_000);
        let read = Note::parse(&note.render()).unwrap();
        assert!(
            read.verify(&key_name(author.device_id()), &author.device_id().0)
                .unwrap()
        );
        assert_eq!(
            cp.cosigners(&read).unwrap(),
            vec![(witness.device_id(), 1_765_400_000)]
        );
        // A cosignature over another size does not verify.
        let other = Checkpoint {
            size: 13,
            ..cp.clone()
        };
        assert!(other.cosigners(&read).is_err());
        assert!(Checkpoint::parse("o\n012\nAAAA\n").is_err());
    }
}
