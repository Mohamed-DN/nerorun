//! Proof levels (ADR 0011): what a recorded outcome rests on. A signature proves who recorded it
//! and when; it does not prove the work happened. The report never claims more than the level.

mod common;

use common::*;
use nero_log::DeviceKey;
use nero_runbook::{Command, Proof, Role, Run, report};

fn step<'a>(run: &'a Run, id: &str) -> &'a nero_runbook::StepView {
    run.state()
        .steps
        .iter()
        .find(|s| s.def.id.as_str() == id)
        .unwrap()
}

#[test]
fn an_outcome_is_declared_confirmed_by_a_second_person_or_declared_by_an_agent() {
    let (a, b, agent) = (
        DeviceKey::generate(),
        DeviceKey::generate(),
        DeviceKey::generate(),
    );
    let yaml = "  - {id: one, title: One, kind: manual}
  - {id: two, title: Two, kind: manual, depends_on: [one]}
  - {id: three, title: Three, kind: manual, agent: true, depends_on: [two]}
  - {id: four, title: Four, kind: manual, depends_on: [three]}
";
    let mut run = Run::create(&a, runbook(yaml), at(0));
    invite(&mut run, &a, &b);
    run.execute(
        &a,
        Command::AddParticipant {
            device: agent.device_id(),
            role: Role::Agent,
            recipient: None,
        },
        at(1),
    )
    .unwrap();
    assert_eq!(
        run.state().proof(step(&run, "one")),
        None,
        "nothing recorded yet"
    );

    run.execute(&a, start("one"), at(2)).unwrap();
    assert_eq!(
        run.state().proof(step(&run, "one")),
        None,
        "running is not an outcome"
    );
    run.execute(&a, pass("one"), at(3)).unwrap();
    assert_eq!(run.state().proof(step(&run, "one")), Some(Proof::Declared));

    run.execute(&a, start("two"), at(4)).unwrap();
    run.execute(&b, pass("two"), at(5)).unwrap();
    assert_eq!(run.state().proof(step(&run, "two")), Some(Proof::Confirmed));

    run.execute(&agent, start("three"), at(6)).unwrap();
    run.execute(&agent, pass("three"), at(7)).unwrap();
    assert_eq!(
        run.state().proof(step(&run, "three")),
        Some(Proof::AgentDeclared)
    );

    // A person ending what an agent started is declared by that person, not confirmed.
    run.execute(&agent, start("four"), at(8)).unwrap_err(); // four is not an agent step
    run.execute(&a, start("four"), at(8)).unwrap();
    run.execute(&a, fail("four", "broken"), at(9)).unwrap();
    assert_eq!(run.state().proof(step(&run, "four")), Some(Proof::Declared));
}

#[test]
fn the_report_says_what_the_record_proves_and_what_it_does_not() {
    let (a, b) = (DeviceKey::generate(), DeviceKey::generate());
    let mut run = Run::create(&a, fixture(), at(0));
    invite(&mut run, &a, &b);
    run.execute(&a, start("freeze"), at(2)).unwrap();
    run.execute(&b, pass("freeze"), at(3)).unwrap();
    run.execute(&a, start("backup"), at(4)).unwrap();
    run.execute(&a, pass("backup"), at(5)).unwrap();
    let text = report::timeline(&run);
    assert!(text.contains("## What this record proves"), "{text}");
    assert!(text.contains("1 confirmed by a second person"), "{text}");
    assert!(text.contains("1 declared by one person"), "{text}");
    assert!(text.contains("not that the work itself happened"), "{text}");
}

#[test]
fn the_proof_statement_names_what_a_verifier_cannot_know() {
    let a = DeviceKey::generate();
    let mut run = Run::create(&a, fixture(), at(0));
    run.execute(&a, start("freeze"), at(2)).unwrap();
    run.execute(&a, pass("freeze"), at(3)).unwrap();
    let lines = report::what_it_proves(run.state()).join("\n");
    for needle in [
        "signature",
        "rules of the runbook",
        "not that the work itself happened",
        "two devices are two people",
        "whole history",
        "1 declared by one person",
    ] {
        assert!(lines.contains(needle), "missing `{needle}` in:\n{lines}");
    }
    assert!(report::timeline(&run).contains("two devices are two people"));
}
