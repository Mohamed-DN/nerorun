//! Runbook templates: a library of ready-made procedures to start from. Each one is a valid
//! Markdown runbook; a new runbook made from one gets its own id and the title the person gave.

use nero_core::RunbookDoc;
use nero_workspace::{Workspace, identity, templates};

#[test]
fn every_template_is_a_valid_runbook_with_a_summary() {
    let all = templates::all();
    assert!(all.len() >= 30, "only {} templates", all.len());
    for t in all {
        let doc = RunbookDoc::parse(t.text)
            .unwrap_or_else(|e| panic!("template `{}` does not parse: {e}", t.slug));
        let runbook = doc
            .runbook()
            .unwrap_or_else(|e| panic!("template `{}` is not valid: {e}", t.slug));
        assert_eq!(runbook.title, t.title, "template `{}`", t.slug);
        assert!(
            !t.summary.is_empty(),
            "template `{}` has no summary",
            t.slug
        );
        assert!(t.steps >= 4, "template `{}` has {} steps", t.slug, t.steps);
        assert!(!t.section.is_empty());
    }
}

#[test]
fn slugs_and_ids_are_unique() {
    let all = templates::all();
    let mut slugs: Vec<_> = all.iter().map(|t| t.slug).collect();
    slugs.sort_unstable();
    slugs.dedup();
    assert_eq!(slugs.len(), all.len());
    let mut ids: Vec<_> = all
        .iter()
        .map(|t| RunbookDoc::parse(t.text).unwrap().runbook().unwrap().id)
        .collect();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), all.len());
}

#[test]
fn every_template_is_in_a_known_job_and_section() {
    for t in templates::all() {
        let sections = templates::JOBS
            .iter()
            .find(|(job, _)| *job == t.job)
            .map(|(_, s)| *s)
            .unwrap_or_else(|| panic!("template `{}`: unknown job `{}`", t.slug, t.job));
        assert!(
            sections.contains(&t.section),
            "template `{}`: unknown section `{}`",
            t.slug,
            t.section
        );
    }
}

#[tokio::test]
async fn a_runbook_made_from_a_template_has_a_new_id_and_the_given_title() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("home");
    let key = identity::load_or_create(&home).unwrap();
    let ws = Workspace::init(&dir.path().join("ws"), &home)
        .await
        .unwrap();
    let template = templates::find("postgres-major-upgrade").unwrap();
    let file = dir.path().join("ws").join("upgrade.md");

    let entry = ws
        .library_new_from(
            &key,
            &file,
            "Upgrade the billing database",
            Some(template.slug),
        )
        .unwrap();

    let text = std::fs::read_to_string(&file).unwrap();
    let doc = RunbookDoc::parse(&text).unwrap();
    let made = doc.runbook().unwrap();
    let original = RunbookDoc::parse(template.text).unwrap().runbook().unwrap();
    assert_eq!(made.title, "Upgrade the billing database");
    assert_ne!(made.id, original.id, "a fresh id, not the template's");
    assert_eq!(entry.runbook_id(), made.id);
    assert_eq!(made.steps.len(), original.steps.len());
    assert!(text.contains("# Upgrade the billing database\n"));
    assert!(!text.contains("# PostgreSQL major version upgrade\n"));
}

#[tokio::test]
async fn an_unknown_template_is_refused_and_writes_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("home");
    let key = identity::load_or_create(&home).unwrap();
    let ws = Workspace::init(&dir.path().join("ws"), &home)
        .await
        .unwrap();
    let file = dir.path().join("ws").join("x.md");
    assert!(
        ws.library_new_from(&key, &file, "X", Some("no-such-template"))
            .is_err()
    );
    assert!(!file.exists());
}

#[test]
fn a_title_with_quotes_stays_valid() {
    let t = templates::find("disk-full-triage").unwrap();
    let text = templates::instantiate(t.text, nero_core::RunbookId::new(), "Disk \"data\" full");
    let doc = RunbookDoc::parse(&text).unwrap();
    assert_eq!(doc.runbook().unwrap().title, "Disk \"data\" full");
}
