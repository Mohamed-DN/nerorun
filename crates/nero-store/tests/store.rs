use jiff::Timestamp;
use nero_core::RunId;
use nero_log::{DeviceKey, EventLog, SignedEvent};
use nero_store::{MemoryStore, Store, StoreError, TursoStore};

fn events(n: usize) -> Vec<SignedEvent<String>> {
    let key = DeviceKey::generate();
    let mut log = EventLog::new();
    for i in 0..n {
        log.append(
            &key,
            format!("e{i}"),
            Timestamp::from_second(1_765_000_000 + i as i64).unwrap(),
        );
    }
    log.into_events()
}

async fn roundtrip(store: &impl Store) {
    let run = RunId::new();
    let other = RunId::new();
    let evs = events(3);
    for e in &evs {
        store.append(run, e).await.unwrap();
    }
    store.append(other, &evs[0]).await.unwrap();

    let loaded: Vec<SignedEvent<String>> = store.load(run).await.unwrap();
    assert_eq!(loaded, evs);
    let mut runs = store.runs().await.unwrap();
    runs.sort();
    let mut expected = vec![run, other];
    expected.sort();
    assert_eq!(runs, expected);
}

async fn append_only(store: &impl Store) {
    let run = RunId::new();
    let evs = events(3);
    store.append(run, &evs[0]).await.unwrap();
    // Same seq twice.
    assert!(matches!(
        store.append(run, &evs[0]).await,
        Err(StoreError::OutOfSequence {
            expected: 2,
            found: 1
        })
    ));
    // Skipping a seq.
    assert!(matches!(
        store.append(run, &evs[2]).await,
        Err(StoreError::OutOfSequence {
            expected: 2,
            found: 3
        })
    ));
    let loaded: Vec<SignedEvent<String>> = store.load(run).await.unwrap();
    assert_eq!(loaded.len(), 1);
}

async fn unknown_run_is_empty(store: &impl Store) {
    let loaded: Vec<SignedEvent<String>> = store.load(RunId::new()).await.unwrap();
    assert!(loaded.is_empty());
}

async fn replace_tail(store: &impl Store) {
    let run = RunId::new();
    let old = events(4);
    for e in &old {
        store.append(run, e).await.unwrap();
    }
    let new = events(5);
    // A hole or a mis-numbered replacement is refused and changes nothing.
    assert!(
        store
            .replace_from(run, 6, &old[3].hash, &new[5..])
            .await
            .is_err()
    );
    assert!(
        store
            .replace_from(run, 3, &old[3].hash, &new[3..])
            .await
            .is_err()
    );
    let loaded: Vec<SignedEvent<String>> = store.load(run).await.unwrap();
    assert_eq!(loaded, old);
    store
        .replace_from(run, 3, &old[3].hash, &new[2..])
        .await
        .unwrap();
    let loaded: Vec<SignedEvent<String>> = store.load(run).await.unwrap();
    assert_eq!(&loaded[..2], &old[..2]);
    assert_eq!(&loaded[2..], &new[2..]);
    // Appending continues after the replacement.
    assert!(store.append(run, &old[3]).await.is_err());
}

/// A replacement computed from a history that has grown since (another process recorded an event
/// in between) is refused and drops nothing.
async fn replace_refuses_a_moved_head(store: &impl Store) {
    let run = RunId::new();
    let old = events(5);
    for e in &old[..4] {
        store.append(run, e).await.unwrap();
    }
    let seen = old[3].hash.clone();
    // Written by someone else after `seen` was read.
    store.append(run, &old[4]).await.unwrap();
    let new = events(5);
    assert!(matches!(
        store.replace_from(run, 3, &seen, &new[2..4]).await,
        Err(StoreError::Moved { .. })
    ));
    let loaded: Vec<SignedEvent<String>> = store.load(run).await.unwrap();
    assert_eq!(loaded, old);
}

#[tokio::test]
async fn memory_store_contract() {
    let s = MemoryStore::default();
    roundtrip(&s).await;
    append_only(&s).await;
    unknown_run_is_empty(&s).await;
    replace_tail(&s).await;
    replace_refuses_a_moved_head(&s).await;
}

#[tokio::test]
async fn turso_store_contract() {
    let dir = tempfile::tempdir().unwrap();
    let s = TursoStore::open(dir.path().join("nero.db")).await.unwrap();
    roundtrip(&s).await;
    append_only(&s).await;
    unknown_run_is_empty(&s).await;
    replace_tail(&s).await;
    replace_refuses_a_moved_head(&s).await;
}

#[tokio::test]
async fn turso_store_survives_reopen() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("nero.db");
    let run = RunId::new();
    let evs = events(4);
    {
        let s = TursoStore::open(&path).await.unwrap();
        for e in &evs {
            s.append(run, e).await.unwrap();
        }
    }
    let s = TursoStore::open(&path).await.unwrap();
    let loaded: Vec<SignedEvent<String>> = s.load(run).await.unwrap();
    assert_eq!(loaded, evs);
    assert_eq!(nero_log::verify(&loaded), Ok(()));
}
