//! Evidence files (phase 9): kept under `.nero/blobs/<blake3>`, named in the signed history by
//! name, size and hash, redacted when they are text, and checked again on verify.

use nero_runbook::Command;
use nero_workspace::{Error, FileProblem, Workspace, identity};

const RB: &str = "id: 0193a5f0-0000-7000-8000-0000000000e1\ntitle: t\nrevision: 1\nsteps:\n  - {id: dump, title: Dump, kind: shell, command: pg_dump}\n";

async fn setup() -> (
    tempfile::TempDir,
    Workspace,
    nero_log::DeviceKey,
    nero_core::RunId,
) {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("home");
    let key = identity::load_or_create(&home).unwrap();
    let ws = Workspace::init(&dir.path().join("ws"), &home)
        .await
        .unwrap();
    let run = ws
        .start_run(&key, nero_core::Runbook::from_yaml(RB).unwrap())
        .await
        .unwrap()
        .id();
    ws.record(
        &key,
        run,
        Command::Start {
            step: "dump".into(),
        },
    )
    .await
    .unwrap();
    (dir, ws, key, run)
}

#[tokio::test]
async fn a_file_is_kept_by_its_hash_signed_and_verified() {
    let (dir, ws, key, run) = setup().await;
    let src = dir.path().join("schema.bin");
    std::fs::write(&src, [0u8, 1, 2, 3, 255]).unwrap();
    let (r, kept) = ws
        .attach_file(&key, run, "dump".into(), &src)
        .await
        .unwrap();
    assert_eq!(
        kept.hash,
        blake3::hash(&[0u8, 1, 2, 3, 255]).to_hex().to_string()
    );
    assert!(kept.removed.is_empty(), "binary files are kept as they are");
    let f = &r.state().step(&"dump".into()).unwrap().files[0];
    assert_eq!((f.name.as_str(), f.size), ("schema.bin", 5));
    let blob = ws.blob_path(&kept.hash);
    assert_eq!(std::fs::read(&blob).unwrap(), [0u8, 1, 2, 3, 255]);

    let checks = ws.check_files(&r);
    assert_eq!(checks.len(), 1);
    assert_eq!(checks[0].problem, None);

    // A changed blob is caught, and so is a missing one.
    std::fs::write(&blob, b"swapped").unwrap();
    assert_eq!(ws.check_files(&r)[0].problem, Some(FileProblem::Changed));
    std::fs::remove_file(&blob).unwrap();
    assert_eq!(ws.check_files(&r)[0].problem, Some(FileProblem::Missing));
}

#[tokio::test]
async fn a_text_file_is_redacted_before_it_is_kept_and_hashed() {
    let (dir, ws, key, run) = setup().await;
    let src = dir.path().join("log.txt");
    std::fs::write(&src, "connected\npassword=hunter2hunter2\ndone\n").unwrap();
    let (_, kept) = ws
        .attach_file(&key, run, "dump".into(), &src)
        .await
        .unwrap();
    assert!(!kept.removed.is_empty());
    let stored = std::fs::read_to_string(ws.blob_path(&kept.hash)).unwrap();
    assert!(!stored.contains("hunter2"), "{stored}");
    assert!(stored.starts_with("connected\n"));
    assert_eq!(
        kept.hash,
        blake3::hash(stored.as_bytes()).to_hex().to_string()
    );
    assert_eq!(
        std::fs::read_to_string(&src).unwrap(),
        "connected\npassword=hunter2hunter2\ndone\n",
        "the original file is left alone"
    );
}

#[tokio::test]
async fn a_file_too_large_is_refused_and_nothing_is_kept() {
    let (dir, ws, key, run) = setup().await;
    let src = dir.path().join("huge.bin");
    std::fs::File::create(&src)
        .unwrap()
        .set_len(nero_workspace::MAX_FILE + 1)
        .unwrap();
    let refused = ws.attach_file(&key, run, "dump".into(), &src).await;
    assert!(
        matches!(refused, Err(Error::TooLarge { .. })),
        "{refused:?}"
    );
    assert!(
        !ws.root().join(".nero/blobs").exists()
            || std::fs::read_dir(ws.root().join(".nero/blobs"))
                .unwrap()
                .next()
                .is_none()
    );
}
