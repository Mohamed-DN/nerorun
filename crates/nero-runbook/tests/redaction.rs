//! A signed event is kept and synced for ever: secrets typed during a run are removed before the
//! event is signed, and a runbook holding a secret cannot be submitted or published. Every secret
//! here is synthetic and assembled at run time.

mod common;

use std::collections::BTreeMap;

use common::*;
use nero_log::DeviceKey;
use nero_runbook::{Command, Lifecycle, LifecycleCommand, LifecycleError, Run, RunEvent};

fn token() -> String {
    ["gh", "p_", &"A".repeat(36)].concat()
}

#[test]
fn notes_and_values_are_cleaned_before_they_are_signed() {
    let key = DeviceKey::generate();
    let mut run = Run::create(
        &key,
        runbook(
            "  - id: login\n    title: Log in\n    kind: manual\n    fields:\n      - {id: remark, label: Remark, kind: text}\n",
        ),
        at(0),
    );
    run.execute(&key, start("login"), at(1)).unwrap();
    let mut values = BTreeMap::new();
    values.insert("remark".to_owned(), format!("used {}", token()));
    let event = run
        .execute(
            &key,
            Command::Pass {
                step: "login".into(),
                note: Some(format!(
                    "logged in with password=demo-pass-7 and {}",
                    token()
                )),
                values,
            },
            at(2),
        )
        .unwrap()
        .clone();
    let RunEvent::StepPassed { note, values, .. } = &event.payload else {
        panic!("{event:?}")
    };
    let note = note.as_deref().unwrap();
    assert_eq!(
        note,
        "logged in with password=[secret removed: password] and [secret removed: GitHub token]"
    );
    assert_eq!(values["remark"], "used [secret removed: GitHub token]");
    let signed = serde_json::to_string(run.events()).unwrap();
    assert!(!signed.contains(&token()) && !signed.contains("demo-pass-7"));

    // A free note too; and the history still replays under the same rules.
    run.execute(
        &key,
        Command::Note {
            step: None,
            text: format!("token={}", "abc123demo"),
        },
        at(3),
    )
    .unwrap();
    let reopened = Run::open(run.events().to_vec()).unwrap();
    assert_eq!(reopened.events().len(), run.events().len());
}

#[test]
fn a_runbook_holding_a_secret_cannot_be_submitted_or_published() {
    let author = DeviceKey::generate();
    let mut rb = fixture();
    rb.steps[1].command = Some(format!(
        "curl -H 'Authorization: Bearer x' https://demo:{}@api.example.invalid/",
        "pw-demo-9"
    ));
    let mut lc = Lifecycle::create(
        &author,
        rb.id,
        rb.title.clone(),
        "runbooks/m.yaml".into(),
        at(0),
    );
    let refused = lc.execute(
        &author,
        LifecycleCommand::SubmitForReview {
            runbook: rb.clone(),
            approvers: vec![DeviceKey::generate().device_id()],
        },
        at(1),
    );
    match refused {
        Err(LifecycleError::SecretInRunbook { step, part, kind }) => {
            assert_eq!(step.as_deref(), Some(rb.steps[1].id.as_str()));
            assert_eq!((part, kind), ("command", "password in URL"));
        }
        other => panic!("{other:?}"),
    }
    let refused = lc.execute(
        &author,
        LifecycleCommand::Publish {
            runbook: rb,
            parts: vec![],
        },
        at(2),
    );
    assert!(
        matches!(refused, Err(LifecycleError::SecretInRunbook { .. })),
        "{refused:?}"
    );
}
