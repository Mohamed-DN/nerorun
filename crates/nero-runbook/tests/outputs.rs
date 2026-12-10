//! Output attached to a step: what a command printed, pasted by the person who ran it (phase 7e).

mod common;

use common::*;
use nero_log::DeviceKey;
use nero_runbook::{Command, Proof, Run, RunError};

fn rb() -> nero_core::Runbook {
    runbook(
        "  - {id: dump, title: Dump the schema, kind: shell, command: pg_dump -s demo}\n  - {id: check, title: Check, kind: manual, depends_on: [dump]}\n",
    )
}

fn attach(step: &str, text: &str) -> Command {
    Command::AttachOutput {
        step: step.into(),
        text: text.into(),
    }
}

#[test]
fn output_is_signed_on_its_attempt_replayed_and_redacted() {
    let me = DeviceKey::generate();
    let mut run = Run::create(&me, rb(), at(0));
    assert!(matches!(
        run.execute(&me, attach("dump", "CREATE TABLE t"), at(5)),
        Err(RunError::OutputBeforeStart(_))
    ));
    run.execute(&me, start("dump"), at(10)).unwrap();
    run.execute(
        &me,
        attach("dump", "CREATE TABLE t ();\npassword=hunter2hunter2\n"),
        at(20),
    )
    .unwrap();
    let dump = run.state().step(&"dump".into()).unwrap().clone();
    assert_eq!(dump.outputs.len(), 1);
    assert_eq!(dump.outputs[0].attempt, 1);
    assert_eq!(dump.outputs[0].by, me.device_id());
    assert!(dump.outputs[0].text.starts_with("CREATE TABLE t ();"));
    assert!(
        !dump.outputs[0].text.contains("hunter2"),
        "secrets are removed before signing: {}",
        dump.outputs[0].text
    );

    let replayed = Run::open(run.events().to_vec()).unwrap();
    assert_eq!(
        replayed.state().step(&"dump".into()).unwrap().outputs,
        dump.outputs
    );
}

#[test]
fn empty_or_oversized_output_is_refused() {
    let me = DeviceKey::generate();
    let mut run = Run::create(&me, rb(), at(0));
    run.execute(&me, start("dump"), at(10)).unwrap();
    assert!(matches!(
        run.execute(&me, attach("dump", "  \n"), at(20)),
        Err(RunError::EmptyOutput)
    ));
    let big = "x".repeat(nero_runbook::MAX_OUTPUT + 1);
    assert!(matches!(
        run.execute(&me, attach("dump", &big), at(20)),
        Err(RunError::OutputTooLarge { .. })
    ));
}

#[test]
fn output_shows_in_the_execution_record_and_keeps_the_proof_level() {
    let me = DeviceKey::generate();
    let mut run = Run::create(&me, rb(), at(0));
    run.execute(&me, start("dump"), at(10)).unwrap();
    run.execute(&me, attach("dump", "CREATE TABLE t ();"), at(20))
        .unwrap();
    run.execute(&me, pass("dump"), at(30)).unwrap();
    let s = run.state();
    assert_eq!(
        s.proof(s.step(&"dump".into()).unwrap()),
        Some(Proof::Declared)
    );
    let md = nero_runbook::report::execution_record(&run);
    assert!(md.contains("## Output attached"), "{md}");
    assert!(md.contains("```text\nCREATE TABLE t ();\n```"), "{md}");
    let pack = nero_runbook::report::evidence_pack(&run);
    let steps = pack["steps"].as_array().unwrap();
    assert!(steps.iter().any(|st| st["outputs"].is_array()));
    assert!(
        steps
            .iter()
            .filter(|st| st.get("outputs").is_some())
            .count()
            == 1,
        "only steps with output carry the field"
    );
}
