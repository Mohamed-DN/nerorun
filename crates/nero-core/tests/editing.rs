//! Editing a Markdown runbook as blocks (what the cockpit's editor does): the document turns into
//! an introduction and a list of steps, and back. Untouched steps keep their exact bytes; changed
//! ones are written in the canonical layout.

use nero_core::{EditDoc, RunbookDoc, StepId, StepKind};

const DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../fixtures/synthetic");

fn fixture() -> String {
    std::fs::read_to_string(format!("{DIR}/db-migration.md")).unwrap()
}

fn doc() -> RunbookDoc {
    RunbookDoc::parse(&fixture()).unwrap()
}

#[test]
fn an_unchanged_edit_gives_back_the_same_bytes() {
    for text in [fixture(), fixture().replace('\n', "\r\n")] {
        let doc = RunbookDoc::parse(&text).unwrap();
        let edit = doc.to_edit();
        assert_eq!(doc.apply_edit(&edit).unwrap().render(), text);
    }
}

#[test]
fn the_edit_form_carries_notes_command_and_depth() {
    let edit = doc().to_edit();
    assert!(edit.intro.contains("| Window | Owner |"), "{}", edit.intro);
    let backup = edit
        .steps
        .iter()
        .find(|s| s.def.id.as_str() == "backup")
        .unwrap();
    assert_eq!(backup.depth, 0);
    assert_eq!(
        backup.def.command.as_deref(),
        Some("pg_dump --format=custom --file=backup.dump demo_source")
    );
    assert_eq!(backup.command_lang, "sh");
    assert!(backup.notes.starts_with("<details>"), "{:?}", backup.notes);
    let gate = edit
        .steps
        .iter()
        .find(|s| s.def.id.as_str() == "go-migrate")
        .unwrap();
    assert!(
        gate.notes.contains("### Things to check"),
        "{:?}",
        gate.notes
    );
}

#[test]
fn changing_one_step_rewrites_only_that_step() {
    let original = fixture();
    let d = doc();
    let mut edit = d.to_edit();
    let verify = edit
        .steps
        .iter_mut()
        .find(|s| s.def.id.as_str() == "verify")
        .unwrap();
    verify.def.title = "Verify the row counts".into();
    verify.notes = "| Table | Rows |\n|---|---|\n| demo_orders | same as before |".into();
    let text = d.apply_edit(&edit).unwrap().render();

    let before_verify = original.split("## Verify row counts match").next().unwrap();
    assert!(
        text.starts_with(before_verify),
        "everything before the step is untouched"
    );
    assert!(
        text.contains("## Verify the row counts {#verify}"),
        "{text}"
    );
    assert!(text.contains("| demo_orders | same as before |"), "{text}");
    assert!(text.ends_with("## Lift change freeze {#unfreeze}\n\n```nero\nkind: manual\nrisk: low\ndepends_on: [verify]\n```\n"), "{text}");

    let rb = RunbookDoc::parse(&text).unwrap().runbook().unwrap();
    assert_eq!(
        rb.steps
            .iter()
            .find(|s| s.id.as_str() == "verify")
            .unwrap()
            .title,
        "Verify the row counts"
    );
    // And editing again from the new text is stable.
    let again = RunbookDoc::parse(&text).unwrap();
    assert_eq!(again.apply_edit(&again.to_edit()).unwrap().render(), text);
}

#[test]
fn steps_can_be_added_moved_and_nested_under_a_group() {
    let d = doc();
    let mut edit: EditDoc = d.to_edit();
    // A group with two sub-steps, before the last step.
    let mut group = edit.steps[0].clone();
    group.def.id = StepId::from("checks");
    group.def.title = "Checks".into();
    group.def.kind = StepKind::Group;
    group.def.command = None;
    group.def.depends_on = vec![StepId::from("verify")];
    group.notes.clear();
    let mut disk = edit.steps[0].clone();
    disk.def.id = StepId::from("disk");
    disk.def.title = "Disk space".into();
    disk.depth = 1;
    disk.def.depends_on.clear();
    disk.notes = "Look at the dashboard.".into();
    let mut logs = disk.clone();
    logs.def.id = StepId::from("logs");
    logs.def.title = "Logs are quiet".into();
    let last = edit.steps.len() - 1;
    edit.steps.splice(last..last, [group, disk, logs]);
    edit.steps[last + 3].def.depends_on = vec![StepId::from("checks")];
    // Move the freeze step's notes around too: a reorder of independent steps.
    let text = d.apply_edit(&edit).unwrap().render();
    let rb = RunbookDoc::parse(&text).unwrap().runbook().unwrap();
    let parent = |id: &str| {
        rb.steps
            .iter()
            .find(|s| s.id.as_str() == id)
            .unwrap()
            .parent
            .clone()
    };
    assert_eq!(parent("disk"), Some(StepId::from("checks")));
    assert_eq!(parent("logs"), Some(StepId::from("checks")));
    assert!(text.contains("### Disk space {#disk}"), "{text}");

    // A sub-step under something that is not a group is refused, with the step named.
    let mut bad = d.to_edit();
    bad.steps[1].depth = 1;
    let err = d.apply_edit(&bad).unwrap_err().to_string();
    assert!(err.contains("backup"), "{err}");
}

#[test]
fn changing_the_runbook_fields_rewrites_only_the_front_matter() {
    let d = doc();
    let mut edit = d.to_edit();
    edit.revision = 2;
    edit.title = "Synthetic database migration, second edition".into();
    let text = d.apply_edit(&edit).unwrap().render();
    let body = fixture();
    let after_front = &body[body[4..].find("---\n").unwrap() + 8..];
    assert!(text.ends_with(after_front));
    let rb = RunbookDoc::parse(&text).unwrap().runbook().unwrap();
    assert_eq!(
        (rb.revision, rb.title.as_str()),
        (2, "Synthetic database migration, second edition")
    );
}

#[test]
fn rewritten_steps_keep_the_files_line_endings() {
    let text = fixture().replace('\n', "\r\n");
    let d = RunbookDoc::parse(&text).unwrap();
    let mut edit = d.to_edit();
    edit.steps[0].def.title = "Announce the freeze".into();
    edit.revision = 2;
    let out = d.apply_edit(&edit).unwrap().render();
    assert!(
        !out.replace("\r\n", "").contains('\n'),
        "a bare \\n slipped in"
    );
}

#[test]
fn every_fixture_survives_an_unchanged_edit() {
    for entry in std::fs::read_dir(DIR).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|x| x != "yaml") {
            continue;
        }
        let rb = nero_core::Runbook::from_yaml(&std::fs::read_to_string(&path).unwrap()).unwrap();
        let md = RunbookDoc::from_runbook(&rb).render();
        let d = RunbookDoc::parse(&md).unwrap();
        assert_eq!(
            d.apply_edit(&d.to_edit()).unwrap().render(),
            md,
            "{}",
            path.display()
        );
        // Rewriting every step in the canonical layout keeps the meaning.
        let mut edit = d.to_edit();
        for s in &mut edit.steps {
            s.notes = "touched".into();
        }
        let back = RunbookDoc::parse(&d.apply_edit(&edit).unwrap().render())
            .unwrap()
            .runbook()
            .unwrap();
        // The notes are the steps' instructions.
        let mut rb = rb;
        for s in &mut rb.steps {
            s.instructions = Some("touched".into());
        }
        assert_eq!(back, rb, "{}", path.display());
    }
}
