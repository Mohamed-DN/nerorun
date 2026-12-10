//! Lessons back to the runbook: a run's deviations and step notes become a proposed change of
//! its runbook, as a draft revision whose changes name the run and step they came from.

use nero_runbook::{Command, Stage};
use nero_workspace::{Error, Workspace, identity};

const MARKDOWN: &str = include_str!("../../../fixtures/synthetic/db-migration.md");

#[tokio::test]
async fn a_runs_deviations_and_notes_open_as_a_draft_revision_with_their_links() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("home");
    let key = identity::load_or_create(&home).unwrap();
    let root = dir.path().join("ws");
    let ws = Workspace::init(&root, &home).await.unwrap();
    std::fs::write(root.join("migration.md"), MARKDOWN).unwrap();
    let id = ws
        .library_add(&key, &root.join("migration.md"))
        .unwrap()
        .runbook_id();
    ws.library_publish_draft(&key, id).unwrap();
    let run = ws.start_published(&key, id).await.unwrap().id();

    let nothing = ws.propose_lessons(&key, run).await;
    assert!(
        matches!(nothing, Err(Error::NothingToLearn(_))),
        "{nothing:?}"
    );

    ws.record(
        &key,
        run,
        Command::Deviate {
            step: "backup".into(),
            instead: "Took the backup with pg_basebackup".into(),
            why: "pg_dump was too slow for the window".into(),
        },
    )
    .await
    .unwrap();
    ws.record(
        &key,
        run,
        Command::Note {
            step: Some("freeze".into()),
            text: "Announce it in the ops channel too".into(),
        },
    )
    .await
    .unwrap();

    let proposal = ws.propose_lessons(&key, run).await.unwrap();
    assert_eq!(proposal.runbook, id);
    assert_eq!(proposal.lessons.len(), 2);
    assert_eq!(ws.library_entry(id).unwrap().stage(), Stage::BeingChanged);

    let draft = ws.library_draft(id).unwrap();
    let run_text = run.to_string();
    let backup = draft.text.find("{#backup}").unwrap();
    let lesson = draft.text.find("pg_basebackup").unwrap();
    let next = draft.text.find("{#go-migrate}").unwrap();
    assert!(
        backup < lesson && lesson < next,
        "the lesson sits in its step:\n{}",
        draft.text
    );
    assert!(draft.text.contains(&run_text), "it names the run");
    assert!(draft.text.contains("pg_dump was too slow"));
    assert!(draft.text.contains("Announce it in the ops channel too"));
    // The draft still reads as the same runbook, steps unchanged.
    let rb = nero_workspace::read_runbook(&draft.path).unwrap();
    assert_eq!(rb.steps.len(), 6);

    // Proposing again adds nothing twice.
    let again = ws.propose_lessons(&key, run).await.unwrap();
    assert!(again.lessons.is_empty());
    assert_eq!(ws.library_draft(id).unwrap().text, draft.text);
}
