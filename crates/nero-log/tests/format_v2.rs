//! Event format v2: crypto agility. Each event says its format; v2 events may carry extra
//! signatures by other algorithms (post-quantum ones later), bound into the signed hash.

use jiff::Timestamp;
use nero_log::{Alg, ChainError, Cosigner, DeviceKey, EventLog, SignedEvent, check_event, verify};

fn at(s: i64) -> Timestamp {
    Timestamp::from_second(1_765_000_000 + s).unwrap()
}

/// A second ed25519 key standing in for a future algorithm in tests.
struct TestCosigner(DeviceKey);

impl Cosigner for TestCosigner {
    fn alg(&self) -> Alg {
        Alg::Ed25519
    }
    fn public_key_hex(&self) -> String {
        self.0.device_id().to_string()
    }
    fn sign_hex(&self, hash: &str) -> String {
        self.0.sign_hex(hash)
    }
}

#[test]
fn a_new_log_writes_format_2_and_an_old_one_stays_format_1() {
    let key = DeviceKey::generate();
    let mut v2: EventLog<String> = EventLog::new();
    v2.append(&key, "a".into(), at(0));
    assert_eq!(v2.events()[0].format, 2);
    let mut v1: EventLog<String> = EventLog::with_format(1);
    v1.append(&key, "a".into(), at(0));
    assert_eq!(v1.events()[0].format, 1);
    let json = serde_json::to_string(&v1.events()[0]).unwrap();
    assert!(
        !json.contains("format"),
        "format 1 serializes as before: {json}"
    );
    verify(v1.events()).unwrap();
    verify(v2.events()).unwrap();
}

#[test]
fn a_cosignature_is_bound_to_the_event_and_checked() {
    let key = DeviceKey::generate();
    let cosigner = TestCosigner(DeviceKey::generate());
    let mut log: EventLog<String> = EventLog::new();
    log.append_cosigned(&key, &[&cosigner], "deploy".into(), at(0));
    let event = log.events()[0].clone();
    assert_eq!(event.cosignatures.len(), 1);
    assert_eq!(event.cosignatures[0].alg, Alg::Ed25519);
    check_event(&event).unwrap();

    // A bad cosignature is refused.
    let mut bad = event.clone();
    bad.cosignatures[0].sig = DeviceKey::generate().sign_hex(&event.hash);
    assert!(matches!(
        check_event(&bad),
        Err(ChainError::BadCosignature { .. })
    ));
    // Swapping in another key is refused: the keys are part of the hash.
    let mut swapped = event.clone();
    let other = TestCosigner(DeviceKey::generate());
    swapped.cosignatures[0].key = other.public_key_hex();
    swapped.cosignatures[0].sig = other.sign_hex(&event.hash);
    assert!(matches!(
        check_event(&swapped),
        Err(ChainError::BadHash { .. })
    ));
    // Dropping the cosignature is refused too.
    let mut dropped = event;
    dropped.cosignatures.clear();
    assert!(check_event(&dropped).is_err());
}

#[test]
fn a_chain_cannot_mix_formats() {
    let key = DeviceKey::generate();
    let mut v1: EventLog<String> = EventLog::with_format(1);
    v1.append(&key, "a".into(), at(0));
    let mut v2: EventLog<String> = EventLog::new();
    v2.append(&key, "a".into(), at(0));
    // Continue the v1 chain with a v2-sealed event at the right position.
    let mut mixed: Vec<SignedEvent<String>> = v1.events().to_vec();
    let mut log = EventLog::with_format(2);
    log.append(&key, "x".into(), at(0));
    let mut next = log.seal(&key, "b".into(), at(1));
    next.prev = Some(mixed[0].hash.clone());
    next.hash = next.compute_hash();
    next.signature = key.sign_hex(&next.hash);
    mixed.push(next);
    assert!(matches!(
        verify(&mixed),
        Err(ChainError::MixedFormat { seq: 2 })
    ));
    // A log rebuilt from v1 events keeps writing v1.
    let mut reopened = EventLog::from_events(v1.events().to_vec()).unwrap();
    reopened.append(&key, "c".into(), at(2));
    assert_eq!(reopened.events()[1].format, 1);
}

#[test]
fn an_unknown_format_is_refused() {
    let key = DeviceKey::generate();
    let mut log: EventLog<String> = EventLog::new();
    log.append(&key, "a".into(), at(0));
    let mut e = log.events()[0].clone();
    e.format = 9;
    assert!(matches!(
        check_event(&e),
        Err(ChainError::UnsupportedFormat { format: 9, .. })
    ));
}

#[test]
fn an_event_without_a_format_field_is_format_one_and_format_two_is_written_out() {
    let key = DeviceKey::from_bytes(&[3; 32]);
    let mut v1 = EventLog::with_format(1);
    let e1 = v1
        .append(&key, "x".to_owned(), jiff::Timestamp::UNIX_EPOCH)
        .clone();
    let text = serde_json::to_string(&e1).unwrap();
    assert!(!text.contains("\"format\""));
    let back: SignedEvent<String> = serde_json::from_str(&text).unwrap();
    assert_eq!(back.format, 1);
    assert!(check_event(&back).is_ok());

    let mut v2 = EventLog::new();
    let e2 = v2
        .append(&key, "x".to_owned(), jiff::Timestamp::UNIX_EPOCH)
        .clone();
    let text = serde_json::to_string(&e2).unwrap();
    assert!(text.contains("\"format\":2"), "{text}");
    let back: SignedEvent<String> = serde_json::from_str(&text).unwrap();
    assert!(check_event(&back).is_ok());
}

#[test]
fn a_device_key_shows_its_id_and_never_its_secret() {
    let key = DeviceKey::from_bytes(&[5; 32]);
    let shown = format!("{key:?}");
    assert!(shown.contains(&key.device_id().to_string()[..8]), "{shown}");
    assert!(!shown.contains(&hex::encode(key.to_bytes())), "{shown}");
}
