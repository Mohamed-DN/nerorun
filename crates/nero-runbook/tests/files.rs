//! Files attached to a step as evidence (phase 9): the signed event holds the file's name, size
//! and BLAKE3 hash; the bytes live outside the history, in the workspace.

mod common;

use common::*;
use nero_log::DeviceKey;
use nero_runbook::{Command, Run, RunError};

fn rb() -> nero_core::Runbook {
    runbook("  - {id: dump, title: Dump the schema, kind: shell, command: pg_dump -s demo}\n")
}

fn file(name: &str, hash: &str) -> Command {
    Command::AttachFile {
        step: "dump".into(),
        name: name.into(),
        size: 120,
        hash: hash.into(),
    }
}

const HASH: &str = "af1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262";

#[test]
fn a_file_is_signed_by_name_size_and_hash_and_replayed() {
    let me = DeviceKey::generate();
    let mut run = Run::create(&me, rb(), at(0));
    assert!(matches!(
        run.execute(&me, file("schema.sql", HASH), at(5)),
        Err(RunError::OutputBeforeStart(_))
    ));
    run.execute(&me, start("dump"), at(10)).unwrap();
    run.execute(&me, file("schema.sql", HASH), at(20)).unwrap();
    let dump = run.state().step(&"dump".into()).unwrap().clone();
    assert_eq!(dump.files.len(), 1);
    let f = &dump.files[0];
    assert_eq!(
        (f.name.as_str(), f.size, f.hash.as_str(), f.attempt),
        ("schema.sql", 120, HASH, 1)
    );
    assert_eq!(f.by, me.device_id());
    let replayed = Run::open(run.events().to_vec()).unwrap();
    assert_eq!(
        replayed.state().step(&"dump".into()).unwrap().files,
        dump.files
    );

    let pack = nero_runbook::report::evidence_pack(&run);
    assert_eq!(pack["steps"][0]["files"][0]["hash"], HASH);
    let md = nero_runbook::report::execution_record(&run);
    assert!(md.contains("## Files attached"), "{md}");
    assert!(
        md.contains("schema.sql") && md.contains(&HASH[..16]),
        "{md}"
    );
}

#[test]
fn a_bad_hash_or_name_is_refused() {
    let me = DeviceKey::generate();
    let mut run = Run::create(&me, rb(), at(0));
    run.execute(&me, start("dump"), at(10)).unwrap();
    for (name, hash) in [
        ("schema.sql", "abc"),
        ("schema.sql", &"G".repeat(64)[..]),
        (" ", HASH),
        ("../../etc/passwd", HASH),
        ("a/b.txt", HASH),
    ] {
        assert!(
            matches!(
                run.execute(&me, file(name, hash), at(20)),
                Err(RunError::BadFile(_))
            ),
            "{name} {hash}"
        );
    }
}
