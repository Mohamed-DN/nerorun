//! The runbook library of a workspace: drafts added from files, their stage, runs started only
//! from the published revision, the signed history stored under `.nero/library/`.

use nero_runbook::{LifecycleCommand, Stage};
use nero_workspace::{Error, Workspace, identity};

const FIXTURE: &str = include_str!("../../../fixtures/synthetic/db-migration.yaml");
const MARKDOWN: &str = include_str!("../../../fixtures/synthetic/db-migration.md");

#[tokio::test]
async fn a_draft_starts_no_runs_until_published_and_survives_a_reopen() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("home");
    let key = identity::load_or_create(&home).unwrap();
    let root = dir.path().join("ws");
    let ws = Workspace::init(&root, &home).await.unwrap();
    std::fs::create_dir_all(root.join("runbooks")).unwrap();
    std::fs::write(root.join("runbooks/migration.yaml"), FIXTURE).unwrap();

    let entry = ws
        .library_add(&key, &root.join("runbooks/migration.yaml"))
        .unwrap();
    assert_eq!(entry.stage(), Stage::Draft);
    assert_eq!(entry.path(), "runbooks/migration.yaml");
    let id = entry.runbook_id();
    let again = ws.library_add(&key, &root.join("runbooks/migration.yaml"));
    assert!(
        matches!(again, Err(Error::AlreadyInLibrary(_))),
        "{again:?}"
    );

    let refused = ws.start_published(&key, id).await;
    assert!(
        matches!(refused, Err(Error::NotPublished(_))),
        "{refused:?}"
    );

    ws.library_publish_draft(&key, id).unwrap();
    let run = ws.start_published(&key, id).await.unwrap();
    assert_eq!(run.state().revision, 1);

    // The draft file changes; runs keep starting from the published revision.
    std::fs::write(
        root.join("runbooks/migration.yaml"),
        FIXTURE
            .replace("revision: 1", "revision: 2")
            .replace("Announce change freeze", "Announce the freeze"),
    )
    .unwrap();
    ws.library_change(&key, id, LifecycleCommand::OpenDraft)
        .unwrap();
    let run = ws.start_published(&key, id).await.unwrap();
    assert_eq!(run.state().steps[0].def.title, "Announce change freeze");

    let reopened = Workspace::open(&root, &home).await.unwrap();
    let list = reopened.library().unwrap();
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].stage(), Stage::BeingChanged);
    reopened.library_publish_draft(&key, id).unwrap();
    assert_eq!(
        reopened
            .library_entry(id)
            .unwrap()
            .published()
            .unwrap()
            .steps[0]
            .title,
        "Announce the freeze"
    );
}

#[tokio::test]
async fn new_from_template_writes_a_markdown_draft_and_refuses_to_overwrite() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("home");
    let key = identity::load_or_create(&home).unwrap();
    let root = dir.path().join("ws");
    let ws = Workspace::init(&root, &home).await.unwrap();
    let path = root.join("new-procedure.md");
    let entry = ws
        .library_new(&key, &path, "Restart the demo service")
        .unwrap();
    assert_eq!(entry.stage(), Stage::Draft);
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.contains("Restart the demo service"), "{text}");
    nero_core::RunbookDoc::parse(&text)
        .unwrap()
        .runbook()
        .unwrap();
    assert!(
        ws.library_new(&key, &path, "again").is_err(),
        "never overwrites a file"
    );

    let md = root.join("migration.md");
    std::fs::write(&md, MARKDOWN).unwrap();
    ws.library_add(&key, &md).unwrap();
    assert_eq!(ws.library().unwrap().len(), 2);
}

#[tokio::test]
async fn drafts_are_saved_only_while_editable_and_never_over_outside_changes() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("home");
    let key = identity::load_or_create(&home).unwrap();
    let root = dir.path().join("ws");
    let ws = Workspace::init(&root, &home).await.unwrap();
    let file = root.join("restart.md");
    let id = ws
        .library_new(&key, &file, "Restart the demo service")
        .unwrap()
        .runbook_id();

    let draft = ws.library_draft(id).unwrap();
    assert!(draft.markdown);
    let edited = draft
        .text
        .replace("Check the starting point", "Look at the dashboard");
    let saved = ws.library_save_draft(id, &edited, &draft.hash).unwrap();
    assert_eq!(std::fs::read_to_string(&file).unwrap(), edited);
    assert_ne!(saved.hash, draft.hash);

    // Someone changed the file in another editor: the stale save is refused, nothing is lost.
    std::fs::write(&file, edited.replace("Do the change", "Do it")).unwrap();
    let stale = ws.library_save_draft(id, &edited, &saved.hash);
    assert!(
        matches!(stale, Err(Error::DraftChangedOutside(_))),
        "{stale:?}"
    );
    assert!(std::fs::read_to_string(&file).unwrap().contains("Do it"));

    let current = ws.library_draft(id).unwrap();
    ws.library_publish_draft(&key, id).unwrap();
    let locked = ws.library_save_draft(id, &current.text, &current.hash);
    assert!(
        matches!(locked, Err(Error::DraftNotEditable(_))),
        "an in-use revision is not edited in place: {locked:?}"
    );
}
