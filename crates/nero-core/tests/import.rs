//! Importing a runbook written as plain text (parts between `====` lines, numbered sections between
//! `----` lines) into a Markdown runbook the editor and runs can use. The fixture is a synthetic
//! copy of a real migration runbook: same shape, invented names.

use nero_core::import::plain_text;
use nero_core::{Risk, RunbookDoc, RunbookId, StepKind};

const TEXT: &str = include_str!("../../../fixtures/synthetic/plain-migration.txt");

fn imported() -> (
    nero_core::import::Imported,
    nero_core::EditDoc,
    nero_core::Runbook,
) {
    let out = plain_text(TEXT, RunbookId::new()).unwrap();
    let doc = RunbookDoc::parse(&out.markdown).unwrap();
    let runbook = doc
        .runbook()
        .unwrap_or_else(|e| panic!("{e}\n{}", out.markdown));
    (out, doc.to_edit(), runbook)
}

fn step<'a>(edit: &'a nero_core::EditDoc, id: &str) -> &'a nero_core::EditStep {
    edit.steps
        .iter()
        .find(|s| s.def.id.as_str() == id)
        .unwrap_or_else(|| {
            panic!(
                "no step {id}: {:?}",
                edit.steps
                    .iter()
                    .map(|s| s.def.id.as_str())
                    .collect::<Vec<_>>()
            )
        })
}

#[test]
fn parts_become_groups_and_numbered_sections_their_steps() {
    let (out, edit, _) = imported();
    assert_eq!(
        edit.title,
        "DEMO LEDGER PRODUCTION MIGRATION — SOURCE DB 11g --> TARGET DB 19c"
    );
    let outline: Vec<(usize, &str)> = edit
        .steps
        .iter()
        .map(|s| (s.depth, s.def.id.as_str()))
        .collect();
    assert_eq!(
        outline,
        vec![
            (0, "part-00"),
            (1, "s-00-01"),
            (0, "part-a"),
            (1, "a01"),
            (1, "a02"),
            (2, "a02-01"),
            (2, "a02-02"),
            (1, "a03"),
            (0, "part-b"),
            (1, "b01"),
            (1, "b02"),
            (0, "part-h"),
            (1, "h01"),
            (0, "part-j"),
        ]
    );
    assert_eq!(
        step(&edit, "part-a").def.title,
        "PART A — PRE-MIGRATION — 15/01/2027"
    );
    assert_eq!(step(&edit, "a02-01").def.title, "BASELINE PROFILI");
    assert_eq!(step(&edit, "a02").def.kind, StepKind::Group);
    assert_eq!(out.report.parts, 5);
    assert_eq!(out.report.steps, 9);
    assert_eq!(out.report.checklists, 2);
}

#[test]
fn the_index_and_the_header_are_documentation_before_the_steps() {
    let (_, edit, _) = imported();
    assert!(edit.intro.contains("VERSION: 0.3"), "{}", edit.intro);
    assert!(
        edit.intro.contains("INDEX — INDICE GENERALE"),
        "{}",
        edit.intro
    );
    assert!(edit.intro.contains("A02 Profili"), "{}", edit.intro);
}

#[test]
fn commands_expected_results_and_checklists_are_recognised() {
    let (_, edit, rb) = imported();
    let a01 = step(&edit, "a01");
    assert_eq!(a01.def.kind, StepKind::Shell);
    assert_eq!(a01.command_lang, "sh");
    assert_eq!(
        a01.def.command.as_deref(),
        Some("cd \"$MIG_DIR\"\n\nsqlplus / as sysdba")
    );
    assert!(
        a01.notes
            .contains("```sql\nSELECT name,\n       open_mode,"),
        "{}",
        a01.notes
    );
    assert!(
        a01.notes.contains("SHOW PARAMETER job_queue_processes"),
        "{}",
        a01.notes
    );
    assert_eq!(a01.def.expected.as_deref(), Some("open_mode READ WRITE"));

    let profile = step(&edit, "a02-02");
    assert_eq!(profile.def.kind, StepKind::Sql);
    assert_eq!(profile.command_lang, "sql");
    assert!(
        profile.def.command.as_deref().unwrap().starts_with(
            "CREATE PROFILE DEMO_APP_PROFILE\nLIMIT\n    PASSWORD_LIFE_TIME UNLIMITED;"
        )
    );
    assert!(
        profile
            .notes
            .contains("Non modificare DEFAULT globalmente."),
        "{}",
        profile.notes
    );

    let export = step(&edit, "b02");
    assert_eq!(export.command_lang, "ini", "a parameter file comes first");
    assert!(
        export
            .def
            .command
            .as_deref()
            .unwrap()
            .contains("DUMPFILE=<MAIN_DUMP_PATTERN>")
    );
    assert!(
        export.notes.contains("```sh\nexpdp DEMO_MGR"),
        "{}",
        export.notes
    );
    assert_eq!(
        export.def.expected.as_deref(),
        Some("ALL EXPORTS COMPLETED")
    );

    // A checklist in a step becomes items to tick: the step passes only with all of them ticked.
    let a03 = step(&edit, "a03");
    let items: Vec<(&str, &str, bool)> = a03
        .def
        .fields
        .iter()
        .map(|f| {
            assert_eq!(f.kind, nero_core::FieldKind::Task);
            (f.id.as_str(), f.label.as_str(), f.required)
        })
        .collect();
    assert_eq!(
        items,
        [
            ("check-01", "Baseline acquisita.", true),
            ("check-02", "Profili verificati.", true)
        ]
    );
    assert!(!a03.notes.contains("[ ]"), "{}", a03.notes);
    // A gate decides and holds no fields: its checklist stays in the notes.
    assert!(
        step(&edit, "h01").notes.contains("- [ ] Export validato."),
        "{}",
        step(&edit, "h01").notes
    );
    assert_eq!(step(&edit, "a03").def.kind, StepKind::Manual);
    assert!(step(&edit, "part-j").notes.contains("FINAL STATUS:"));
    assert!(
        step(&edit, "part-j").notes.starts_with("```text note\n"),
        "{}",
        step(&edit, "part-j").notes
    );
    assert!(step(&edit, "part-j").def.command.is_none());
    assert!(rb.steps.len() >= 5);
}

#[test]
fn gates_risks_and_order_follow_the_text() {
    let (_, edit, _) = imported();
    assert_eq!(step(&edit, "h01").def.kind, StepKind::Gate);
    assert_eq!(
        step(&edit, "b01").def.risk,
        Risk::High,
        "a destructive step"
    );
    assert_eq!(step(&edit, "a01").def.risk, Risk::Low);
    let deps = |id: &str| {
        step(&edit, id)
            .def
            .depends_on
            .iter()
            .map(|d| d.as_str().to_owned())
            .collect::<Vec<_>>()
    };
    assert_eq!(deps("a02"), vec!["a01"]);
    assert_eq!(deps("a02-02"), vec!["a02-01"]);
    assert!(
        deps("a01").is_empty(),
        "the first step of a part waits for the part"
    );
    assert_eq!(deps("part-b"), vec!["part-a"]);
}

#[test]
fn the_result_reads_back_the_same() {
    let (out, edit, _) = imported();
    let again = RunbookDoc::parse(&out.markdown)
        .unwrap()
        .apply_edit(&edit)
        .unwrap();
    assert_eq!(again.render(), out.markdown);
}

#[test]
fn text_without_sections_is_refused() {
    assert!(plain_text("just some notes\nwith no structure\n", RunbookId::new()).is_err());
}
