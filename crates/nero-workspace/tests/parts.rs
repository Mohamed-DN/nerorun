//! A runbook split into parts: read with its parts put back, and a run keeps the parts as they
//! were when it started.

use nero_workspace::{Error, Workspace, identity, read_runbook};

const MAIN: &str = "---\nid: 0193a5f0-0000-7000-8000-0000000000ae\ntitle: Parts\nrevision: 1\n---\n\n## Day before {#day1}\n\n```nero\nkind: group\ninclude: parts/day1.md\n```\n";
const PART: &str = "## Export the schema {#export}\n\nRun the export.\n";

#[tokio::test]
async fn editing_a_part_after_the_run_started_leaves_the_run_unchanged() {
    let dir = tempfile::tempdir().unwrap();
    let book = dir.path().join("book");
    std::fs::create_dir_all(book.join("parts")).unwrap();
    std::fs::write(book.join("rb.md"), MAIN).unwrap();
    std::fs::write(book.join("parts/day1.md"), PART).unwrap();
    let rb = read_runbook(&book.join("rb.md")).unwrap();
    assert_eq!(
        rb.step(&"export".into()).unwrap().title,
        "Export the schema"
    );

    let home = dir.path().join("home");
    let key = identity::load_or_create(&home).unwrap();
    let ws = Workspace::init(&dir.path().join("ws"), &home)
        .await
        .unwrap();
    let run = ws.start_run(&key, rb).await.unwrap();

    std::fs::write(
        book.join("parts/day1.md"),
        PART.replace("Export the schema", "Changed later"),
    )
    .unwrap();
    let again = ws.load_run(run.id()).await.unwrap();
    let step = again
        .state()
        .steps
        .iter()
        .find(|s| s.def.id.as_str() == "export")
        .unwrap();
    assert_eq!(step.def.title, "Export the schema");
    assert_eq!(
        read_runbook(&book.join("rb.md"))
            .unwrap()
            .step(&"export".into())
            .unwrap()
            .title,
        "Changed later"
    );
}

#[test]
fn a_missing_part_is_named() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("rb.md"), MAIN).unwrap();
    let err = read_runbook(&dir.path().join("rb.md")).unwrap_err();
    assert!(matches!(err, Error::Parts { .. }), "{err}");
}

#[tokio::test]
async fn a_run_records_the_parts_it_was_joined_from_also_from_the_library() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("home");
    let key = identity::load_or_create(&home).unwrap();
    let root = dir.path().join("ws");
    let ws = Workspace::init(&root, &home).await.unwrap();
    let book = root.join("book");
    std::fs::create_dir_all(book.join("parts")).unwrap();
    std::fs::write(book.join("rb.md"), MAIN).unwrap();
    std::fs::write(book.join("parts/day1.md"), PART).unwrap();
    let hash = blake3::hash(PART.as_bytes()).to_hex().to_string();

    let (rb, parts) = nero_workspace::read_runbook_with_parts(&book.join("rb.md")).unwrap();
    let run = ws.start_run_with_parts(&key, rb, parts).await.unwrap();
    let recorded = &ws.load_run(run.id()).await.unwrap().state().parts.clone();
    assert_eq!(recorded.len(), 1);
    assert_eq!(recorded[0].path, "parts/day1.md");
    assert_eq!(recorded[0].hash, hash);
    let pack = nero_runbook::report::evidence_pack(&run);
    assert_eq!(pack["parts"][0]["path"], "parts/day1.md");
    assert!(nero_runbook::report::timeline(&run).contains("parts/day1.md"));

    let id = ws
        .library_add(&key, &book.join("rb.md"))
        .unwrap()
        .runbook_id();
    ws.library_publish_draft(&key, id).unwrap();
    // A later edit of the part is not what was published.
    std::fs::write(book.join("parts/day1.md"), "## Changed {#changed}\n").unwrap();
    let from_library = ws.start_published(&key, id).await.unwrap();
    assert_eq!(from_library.state().parts[0].hash, hash);
    assert_eq!(
        from_library
            .state()
            .step(&"export".into())
            .unwrap()
            .def
            .title,
        "Export the schema"
    );
}
