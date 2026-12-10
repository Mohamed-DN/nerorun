//! Create-only writes: a file is created complete or not at all, and an existing file is never
//! replaced, with or without hard links (FAT and exFAT sticks, some cloud folders have none).

mod common;

use common::*;
use nero_sync::files::{Created, Links, create_only_with};

#[test]
fn creates_once_and_never_replaces_with_or_without_hard_links() {
    for links in [Links::Use, Links::Avoid] {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("f.json");
        assert_eq!(
            create_only_with(&path, b"first", links).unwrap(),
            Created::New
        );
        assert_eq!(
            create_only_with(&path, b"second", links).unwrap(),
            Created::Existed
        );
        assert_eq!(std::fs::read(&path).unwrap(), b"first");
        let left: Vec<_> = std::fs::read_dir(dir.path()).unwrap().collect();
        assert_eq!(left.len(), 1, "no temporary files left behind ({links:?})");
    }
}

#[test]
fn concurrent_creators_produce_exactly_one_file() {
    for links in [Links::Use, Links::Avoid] {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("f.json");
        let results: Vec<Created> = std::thread::scope(|s| {
            let handles: Vec<_> = (0..8u8)
                .map(|i| {
                    let path = &path;
                    s.spawn(move || create_only_with(path, &[i; 64], links).unwrap())
                })
                .collect();
            handles.into_iter().map(|h| h.join().unwrap()).collect()
        });
        assert_eq!(results.iter().filter(|c| **c == Created::New).count(), 1);
        let body = std::fs::read(&path).unwrap();
        assert_eq!(body.len(), 64);
        assert!(
            body.iter().all(|b| *b == body[0]),
            "one writer's content, whole"
        );
    }
}

#[test]
fn a_half_written_file_under_the_final_name_does_not_block_publishing() {
    let (a, _b, run, mailbox, _dir) = pair();
    // A crash while writing without hard links leaves the final name half written.
    let path = mailbox.publish(run, a.id(), &a.chain).unwrap().unwrap();
    std::fs::remove_file(&path).unwrap();
    std::fs::write(&path, b"[{\"seq\":0,").unwrap();
    let again = mailbox.publish(run, a.id(), &a.chain).unwrap().unwrap();
    assert_ne!(
        again, path,
        "written under another name, the damaged file kept"
    );
    let fetched = mailbox.fetch(run).unwrap();
    assert_eq!(fetched.events.len(), a.chain.len());
    assert_eq!(fetched.unreadable, [path]);
}

#[test]
fn an_oversized_mailbox_file_is_skipped_unread() {
    let (a, _b, run, mailbox, _dir) = pair();
    let path = mailbox.publish(run, a.id(), &a.chain).unwrap().unwrap();
    let big = path.with_file_name("00000009-00000010-eeee.json");
    let file = std::fs::File::create(&big).unwrap();
    file.set_len(nero_sync::MAX_MAILBOX_FILE + 1).unwrap();
    let fetched = mailbox.fetch(run).unwrap();
    assert_eq!(fetched.unreadable, [big]);
    assert_eq!(fetched.events.len(), a.chain.len());
}
