//! Variables in a run: set by a signed event, with the runbook's default until then; a step that
//! needs a required variable without a value cannot start.

mod common;

use common::*;
use nero_log::DeviceKey;
use nero_runbook::{Command, Run, RunError};

fn rb() -> nero_core::Runbook {
    nero_core::Runbook::from_yaml(
        "id: 0193a5f0-0000-7000-8000-0000000000d2\ntitle: t\nrevision: 1\nvariables:\n  - {id: MIG_DIR, label: Migration folder, default: /u01/mig}\n  - {id: PATTERN, label: Dump pattern, required: true}\nsteps:\n  - {id: look, title: Look, kind: shell, command: 'ls {{MIG_DIR}}'}\n  - {id: dump, title: Dump, kind: shell, command: 'expdp DUMPFILE={{PATTERN}}', depends_on: [look]}\n",
    )
    .unwrap()
}

fn set(name: &str, value: &str) -> Command {
    Command::SetVariable {
        name: name.into(),
        value: value.into(),
    }
}

#[test]
fn a_variable_has_its_default_until_someone_sets_it() {
    let me = DeviceKey::generate();
    let mut run = Run::create(&me, rb(), at(0));
    assert_eq!(run.state().variable("MIG_DIR"), Some("/u01/mig"));
    assert_eq!(run.state().variable("PATTERN"), None);
    run.execute(&me, set("MIG_DIR", "/data/mig"), at(1))
        .unwrap();
    assert_eq!(run.state().variable("MIG_DIR"), Some("/data/mig"));
    let who = run.state().variable_set("MIG_DIR").unwrap();
    assert_eq!(who.by, me.device_id());
    // Replaying the history gives the same values.
    let again = Run::open(run.events().to_vec()).unwrap();
    assert_eq!(again.state().variable("MIG_DIR"), Some("/data/mig"));
}

#[test]
fn a_step_needing_a_required_variable_cannot_start_without_it() {
    let me = DeviceKey::generate();
    let mut run = Run::create(&me, rb(), at(0));
    let mut t = 0;
    complete(&mut run, &me, &["look"], &mut t);
    let refused = run.execute(&me, start("dump"), at(500));
    assert_eq!(
        refused.unwrap_err(),
        RunError::VariableMissing {
            step: "dump".into(),
            name: "PATTERN".into()
        }
    );
    run.execute(&me, set("PATTERN", "full_%U.dmp"), at(501))
        .unwrap();
    run.execute(&me, start("dump"), at(502)).unwrap();
}

#[test]
fn only_declared_variables_can_be_set_and_secrets_are_removed() {
    let me = DeviceKey::generate();
    let mut run = Run::create(&me, rb(), at(0));
    assert_eq!(
        run.execute(&me, set("NOPE", "x"), at(1)).unwrap_err(),
        RunError::UnknownVariable("NOPE".into())
    );
    run.execute(&me, set("MIG_DIR", "postgres://admin:hunter2@db/x"), at(2))
        .unwrap();
    assert!(!run.state().variable("MIG_DIR").unwrap().contains("hunter2"));
}

#[test]
fn an_agent_cannot_set_variables() {
    let me = DeviceKey::generate();
    let bot = DeviceKey::generate();
    let mut run = Run::create(&me, rb(), at(0));
    run.execute(
        &me,
        Command::AddParticipant {
            device: bot.device_id(),
            role: nero_runbook::Role::Agent,
            recipient: None,
        },
        at(1),
    )
    .unwrap();
    assert!(matches!(
        run.execute(&bot, set("MIG_DIR", "/x"), at(2)),
        Err(RunError::AgentNotAllowed { .. })
    ));
}

#[test]
fn the_execution_record_lists_the_variables() {
    let me = DeviceKey::generate();
    let mut run = Run::create(&me, rb(), at(0));
    run.execute(&me, set("PATTERN", "full_%U.dmp"), at(1))
        .unwrap();
    let r = nero_runbook::report::execution_record(&run);
    assert!(
        r.contains("| Migration folder (`MIG_DIR`) | /u01/mig | the runbook's default |"),
        "{r}"
    );
    assert!(
        r.contains("| Dump pattern (`PATTERN`) | full_%U.dmp | "),
        "{r}"
    );
}
