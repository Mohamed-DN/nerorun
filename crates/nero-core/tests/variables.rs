//! Runbook variables: declared once, written `{{NAME}}` in commands and instructions, filled
//! during the run.

use nero_core::variables::{Piece, pieces, substitute};
use nero_core::{DefinitionError, Runbook, RunbookDoc};

fn yaml(variables: &str, command: &str) -> String {
    format!(
        "id: 0193a5f0-0000-7000-8000-0000000000d1\ntitle: t\nrevision: 1\n{variables}steps:\n  - id: dump\n    title: Dump\n    kind: shell\n    command: \"{command}\"\n"
    )
}

const VARS: &str = "variables:\n  - {id: MIG_DIR, label: Migration folder, default: /u01/mig}\n  - {id: DUMP_PATTERN, label: Dump file pattern, required: true}\n";

#[test]
fn placeholders_are_found_and_replaced() {
    let text = "cd {{MIG_DIR}} && ls {{ DUMP_PATTERN }}*.dmp {{not a var}} {{MIG_DIR";
    assert_eq!(
        pieces(text),
        vec![
            Piece::Text("cd "),
            Piece::Var("MIG_DIR"),
            Piece::Text(" && ls "),
            Piece::Var("DUMP_PATTERN"),
            Piece::Text("*.dmp {{not a var}} {{MIG_DIR"),
        ]
    );
    let filled = substitute(text, |name| (name == "MIG_DIR").then_some("/data/mig"));
    assert_eq!(
        filled,
        "cd /data/mig && ls {{DUMP_PATTERN}}*.dmp {{not a var}} {{MIG_DIR"
    );
}

#[test]
fn a_runbook_declares_its_variables() {
    let rb = Runbook::from_yaml(&yaml(
        VARS,
        "expdp DIRECTORY={{MIG_DIR}} DUMPFILE={{DUMP_PATTERN}}",
    ))
    .unwrap();
    assert_eq!(rb.variables.len(), 2);
    assert_eq!(rb.variables[0].default.as_deref(), Some("/u01/mig"));
    assert!(rb.variables[1].required);
    // Variables used by the step, in order of first use.
    assert_eq!(
        rb.steps[0].variables_used(),
        vec!["MIG_DIR", "DUMP_PATTERN"]
    );
}

#[test]
fn a_placeholder_that_names_no_variable_is_refused() {
    let err = Runbook::from_yaml(&yaml(VARS, "ls {{MIG_DIRR}}")).unwrap_err();
    assert_eq!(
        err,
        DefinitionError::UnknownVariable {
            step: "dump".into(),
            name: "MIG_DIRR".into()
        }
    );
    assert!(err.to_string().contains("MIG_DIRR"));
}

#[test]
fn bad_or_repeated_variable_ids_are_refused() {
    let bad = Runbook::from_yaml(&yaml("variables:\n  - {id: 9X, label: x}\n", "ls")).unwrap_err();
    assert!(
        matches!(bad, DefinitionError::BadVariable { .. }),
        "{bad:?}"
    );
    let twice = Runbook::from_yaml(&yaml(
        "variables:\n  - {id: A, label: a}\n  - {id: A, label: b}\n",
        "ls",
    ))
    .unwrap_err();
    assert!(
        matches!(twice, DefinitionError::BadVariable { .. }),
        "{twice:?}"
    );
}

#[test]
fn a_runbook_without_variables_keeps_its_hash() {
    // Old runbooks serialize without a `variables` key, so recorded runs still verify.
    let rb = Runbook::from_yaml(&yaml("", "ls")).unwrap();
    let json = serde_json::to_string(&rb).unwrap();
    assert!(!json.contains("variables"), "{json}");
}

#[test]
fn markdown_front_matter_carries_the_variables() {
    let rb = Runbook::from_yaml(&yaml(VARS, "ls {{MIG_DIR}}")).unwrap();
    let back = RunbookDoc::from_runbook(&rb).runbook().unwrap();
    assert_eq!(back.variables, rb.variables);
    assert_eq!(back.content_hash(), rb.content_hash());
}
