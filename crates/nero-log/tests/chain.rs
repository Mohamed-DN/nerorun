use jiff::Timestamp;
use nero_log::{ChainError, DeviceKey, EventLog, SignedEvent, verify};
use proptest::prelude::*;

fn at(secs: i64) -> Timestamp {
    Timestamp::from_second(1_765_000_000 + secs).unwrap()
}

fn log_of(n: usize, key: &DeviceKey) -> Vec<SignedEvent<String>> {
    let mut log = EventLog::new();
    for i in 0..n {
        log.append(key, format!("event {i}"), at(i as i64));
    }
    log.into_events()
}

#[test]
fn appended_events_verify() {
    let key = DeviceKey::generate();
    let events = log_of(3, &key);
    assert_eq!(
        events.iter().map(|e| e.seq).collect::<Vec<_>>(),
        vec![1, 2, 3]
    );
    assert_eq!(events[0].prev, None);
    assert_eq!(events[1].prev.as_deref(), Some(events[0].hash.as_str()));
    assert_eq!(verify(&events), Ok(()));
}

#[test]
fn edited_payload_is_detected() {
    let key = DeviceKey::generate();
    let mut events = log_of(3, &key);
    events[1].payload = "tampered".into();
    assert_eq!(verify(&events), Err(ChainError::BadHash { seq: 2 }));
}

#[test]
fn edited_timestamp_is_detected() {
    let key = DeviceKey::generate();
    let mut events = log_of(3, &key);
    events[2].at = at(999);
    assert_eq!(verify(&events), Err(ChainError::BadHash { seq: 3 }));
}

#[test]
fn removed_event_is_detected() {
    let key = DeviceKey::generate();
    let mut events = log_of(3, &key);
    events.remove(1);
    assert_eq!(
        verify(&events),
        Err(ChainError::Gap {
            expected: 2,
            found: 3
        })
    );
}

#[test]
fn reordered_events_are_detected() {
    let key = DeviceKey::generate();
    let mut events = log_of(3, &key);
    events.swap(1, 2);
    assert_eq!(
        verify(&events),
        Err(ChainError::Gap {
            expected: 2,
            found: 3
        })
    );
}

#[test]
fn rehashed_forgery_breaks_the_signature() {
    // An attacker edits the payload and recomputes the hash, but cannot sign.
    let key = DeviceKey::generate();
    let mut events = log_of(2, &key);
    events[1].payload = "forged".into();
    events[1].hash = events[1].compute_hash();
    assert_eq!(verify(&events), Err(ChainError::BadSignature { seq: 2 }));
}

#[test]
fn event_signed_by_another_device_is_attributed_to_its_author() {
    let alice = DeviceKey::generate();
    let bob = DeviceKey::generate();
    let mut log = EventLog::new();
    log.append(&alice, "a".to_string(), at(0));
    log.append(&bob, "b".to_string(), at(1));
    let events = log.into_events();
    assert_eq!(events[1].author, bob.device_id());
    assert_eq!(verify(&events), Ok(()));

    // Claiming Alice wrote Bob's event fails.
    let mut forged = events.clone();
    forged[1].author = alice.device_id();
    assert!(verify(&forged).is_err());
}

#[test]
fn key_roundtrip() {
    let key = DeviceKey::generate();
    let again = DeviceKey::from_bytes(&key.to_bytes());
    assert_eq!(key.device_id(), again.device_id());
}

#[test]
fn reopened_log_continues_the_chain() {
    let key = DeviceKey::generate();
    let events = log_of(2, &key);
    let mut log = EventLog::from_events(events).unwrap();
    log.append(&key, "after reopen".to_string(), at(10));
    assert_eq!(verify(log.events()), Ok(()));
    assert_eq!(log.events().len(), 3);
}

#[test]
fn reopening_a_tampered_log_fails() {
    let key = DeviceKey::generate();
    let mut events = log_of(2, &key);
    events[0].payload = "x".into();
    assert!(EventLog::from_events(events).is_err());
}

proptest! {
    #[test]
    fn any_single_payload_edit_is_detected(n in 1usize..12, idx in 0usize..12, junk in ".{0,8}") {
        let key = DeviceKey::generate();
        let mut events = log_of(n, &key);
        let idx = idx % n;
        prop_assume!(events[idx].payload != junk);
        events[idx].payload = junk;
        prop_assert!(verify(&events).is_err());
    }
}

#[test]
fn a_removed_tail_is_caught_by_the_head_a_device_saw() {
    use nero_log::Head;
    let key = DeviceKey::generate();
    let events = log_of(4, &key);
    let seen = Head::of(&events).unwrap();
    assert_eq!(seen.check(&events), Ok(()));

    // The shortened chain still verifies on its own…
    let shortened = &events[..3];
    assert_eq!(verify(shortened), Ok(()));
    // …but not against what this device saw.
    assert_eq!(
        seen.check(shortened),
        Err(ChainError::Truncated {
            expected: 4,
            found: 3
        })
    );

    // A rewritten tail of the same length is a fork.
    let mut rewritten = EventLog::from_events(events[..3].to_vec()).unwrap();
    rewritten.append(
        &key,
        "other".to_owned(),
        Timestamp::from_second(99).unwrap(),
    );
    assert_eq!(
        seen.check(rewritten.events()),
        Err(ChainError::Forked { seq: 4 })
    );
}

#[test]
fn uppercase_signatures_and_authors_are_refused() {
    let key = DeviceKey::generate();
    let mut events = log_of(1, &key);
    events[0].signature = events[0].signature.to_uppercase();
    assert_eq!(verify(&events), Err(ChainError::BadSignature { seq: 1 }));

    let value = serde_json::to_value(&log_of(1, &key)[0]).unwrap();
    let mut upper = value.clone();
    upper["author"] = value["author"].as_str().unwrap().to_uppercase().into();
    assert!(serde_json::from_value::<nero_log::SignedEvent<String>>(upper).is_err());
}

#[test]
fn a_sealed_event_is_added_only_at_its_own_position() {
    let key = DeviceKey::generate();
    let mut log: EventLog<String> = EventLog::new();
    let first = log.seal(&key, "a".into(), at(1));
    let stale = log.seal(&key, "stale".into(), at(1));
    log.push(first).unwrap();
    // Sealed for position 1, which is now taken.
    assert!(matches!(
        log.push(stale),
        Err(ChainError::Gap {
            expected: 2,
            found: 1
        })
    ));
    let mut forged = log.seal(&key, "b".into(), at(2));
    forged.prev = Some("0".repeat(64));
    assert!(matches!(
        log.push(forged),
        Err(ChainError::BrokenLink { seq: 2 })
    ));
    log.push(log.seal(&key, "b".into(), at(2))).unwrap();
    assert!(verify(log.events()).is_ok());
}
