//! Typed step fields: declared in the runbook, filled when a step passes or fails, signed in that
//! event, checked by the same rules live and on replay.

mod common;

use std::collections::BTreeMap;

use common::*;
use nero_core::DefinitionError;
use nero_log::DeviceKey;
use nero_runbook::{Command, Run, RunError};

const STEPS: &str = "  - id: backup
    title: Take a backup
    kind: shell
    fields:
      - {id: size_gb, label: Backup size (GB), kind: number, required: true}
      - {id: finished, label: Finished at, kind: datetime}
      - {id: target, label: Target, kind: choice, choices: [disk, tape]}
      - {id: checksum_ok, label: Checksum verified, kind: checkbox, required: true}
      - {id: operator_note, label: Remark, kind: text}
";

fn values(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
    pairs
        .iter()
        .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
        .collect()
}

fn pass_with(pairs: &[(&str, &str)]) -> Command {
    Command::Pass {
        step: "backup".into(),
        note: None,
        values: values(pairs),
    }
}

fn started() -> (Run, DeviceKey) {
    let key = DeviceKey::generate();
    let mut run = Run::create(&key, runbook(STEPS), at(0));
    run.execute(&key, start("backup"), at(1)).unwrap();
    (run, key)
}

#[test]
fn a_step_passes_only_with_its_required_fields_and_keeps_the_signed_values() {
    let (mut run, key) = started();
    let missing = run.execute(&key, pass_with(&[("size_gb", "42")]), at(2));
    assert!(
        matches!(missing, Err(RunError::FieldMissing { .. })),
        "{missing:?}"
    );

    let good = [
        ("size_gb", "42.5"),
        ("finished", "2026-12-10T10:00:00Z"),
        ("target", "tape"),
        ("checksum_ok", "true"),
        ("operator_note", "slow but fine"),
    ];
    run.execute(&key, pass_with(&good), at(3)).unwrap();
    let attempt = run.state().steps[0].attempts.last().unwrap().clone();
    assert_eq!(attempt.values, values(&good));

    let reopened = Run::open(run.events().to_vec()).unwrap();
    assert_eq!(
        reopened.state().steps[0].attempts.last().unwrap().values,
        values(&good)
    );
}

#[test]
fn wrong_values_are_refused_with_the_field_named() {
    let cases = [
        ("size_gb", "lots"),
        ("finished", "yesterday"),
        ("target", "cloud"),
        ("checksum_ok", "yes"),
        ("colour", "red"),
        ("size_gb", "NaN"),
    ];
    for (field, value) in cases {
        let (mut run, key) = started();
        let refused = run.execute(
            &key,
            pass_with(&[("size_gb", "1"), ("checksum_ok", "true"), (field, value)]),
            at(2),
        );
        match refused {
            Err(RunError::BadField { field: f, .. }) => assert_eq!(f, field),
            other => panic!("{field}={value}: {other:?}"),
        }
    }
}

#[test]
fn a_failed_attempt_may_leave_required_fields_empty() {
    let (mut run, key) = started();
    run.execute(
        &key,
        Command::Fail {
            step: "backup".into(),
            note: Some("disk full".into()),
            values: values(&[("target", "disk")]),
        },
        at(2),
    )
    .unwrap();
}

#[test]
fn field_definitions_are_checked() {
    let bad = [
        (
            "{id: a, label: A, kind: text}, {id: a, label: B, kind: text}",
            "more than once",
        ),
        ("{id: a, label: A, kind: choice}", "choices"),
        ("{id: a, label: A, kind: text, choices: [x]}", "choices"),
        ("{id: 'a b', label: A, kind: text}", "a b"),
    ];
    for (fields, expected) in bad {
        let yaml = format!(
            "id: 0193a5f0-0000-7000-8000-0000000000bb\ntitle: t\nrevision: 1\nsteps:\n  - {{id: s, title: s, kind: manual, fields: [{fields}]}}\n"
        );
        let err = nero_core::Runbook::from_yaml(&yaml).unwrap_err();
        assert!(
            matches!(err, DefinitionError::BadField { .. }),
            "{fields}: {err:?}"
        );
        assert!(err.to_string().contains(expected), "{fields}: {err}");
    }
    let gate = "id: 0193a5f0-0000-7000-8000-0000000000bb\ntitle: t\nrevision: 1\nsteps:\n  - {id: g, title: g, kind: gate, fields: [{id: a, label: A, kind: text}]}\n";
    assert!(
        nero_core::Runbook::from_yaml(gate).is_err(),
        "gates decide, they hold no fields"
    );
}

#[test]
fn a_required_checklist_item_must_be_ticked_to_pass() {
    let steps = "  - id: freeze
    title: Freeze checklist
    kind: manual
    fields:
      - {id: apps-stopped, label: Applications stopped, kind: task, required: true}
      - {id: batch-stopped, label: Batch stopped, kind: task}
";
    let pass = |pairs: &[(&str, &str)]| Command::Pass {
        step: "freeze".into(),
        note: None,
        values: values(pairs),
    };
    let key = DeviceKey::generate();
    let mut run = Run::create(&key, runbook(steps), at(0));
    run.execute(&key, start("freeze"), at(1)).unwrap();

    let unticked = run.execute(&key, pass(&[("apps-stopped", "false")]), at(2));
    match unticked {
        Err(RunError::BadField { field, reason, .. }) => {
            assert_eq!(field, "apps-stopped");
            assert!(reason.contains("ticked"), "{reason}");
        }
        other => panic!("{other:?}"),
    }
    let bad = run.execute(&key, pass(&[("apps-stopped", "yes")]), at(2));
    assert!(matches!(bad, Err(RunError::BadField { .. })), "{bad:?}");

    run.execute(
        &key,
        pass(&[("apps-stopped", "true"), ("batch-stopped", "false")]),
        at(3),
    )
    .unwrap();
    Run::open(run.events().to_vec()).unwrap();
}
