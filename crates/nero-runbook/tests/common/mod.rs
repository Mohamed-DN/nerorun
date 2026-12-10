#![allow(dead_code)]

use jiff::Timestamp;
use nero_core::Runbook;
use nero_log::DeviceKey;
use nero_runbook::{Command, Run};

pub const FIXTURE: &str = include_str!("../../../../fixtures/synthetic/db-migration.yaml");

pub fn at(secs: i64) -> Timestamp {
    Timestamp::from_second(1_765_000_000 + secs).unwrap()
}

pub fn fixture() -> Runbook {
    Runbook::from_yaml(FIXTURE).unwrap()
}

pub fn runbook(yaml_steps: &str) -> Runbook {
    Runbook::from_yaml(&format!(
        "id: 0193a5f0-0000-7000-8000-0000000000bb\ntitle: t\nrevision: 1\nsteps:\n{yaml_steps}"
    ))
    .unwrap()
}

pub fn start(step: &str) -> Command {
    Command::Start { step: step.into() }
}

pub fn pass(step: &str) -> Command {
    Command::Pass {
        step: step.into(),
        note: None,
        values: Default::default(),
    }
}

pub fn fail(step: &str, note: &str) -> Command {
    Command::Fail {
        step: step.into(),
        note: Some(note.into()),
        values: Default::default(),
    }
}

/// Runs start + pass for each step with the given key.
pub fn complete(run: &mut Run, key: &DeviceKey, steps: &[&str], t: &mut i64) {
    for s in steps {
        *t += 60;
        run.execute(key, start(s), at(*t)).unwrap();
        *t += 60;
        run.execute(key, pass(s), at(*t)).unwrap();
    }
}

pub fn go(step: &str) -> Command {
    Command::Gate {
        step: step.into(),
        decision: nero_runbook::Decision::Go,
        rationale: "ok".into(),
    }
}

/// The run's creator admits another device.
pub fn invite(run: &mut Run, owner: &DeviceKey, guest: &DeviceKey) {
    let t = 1 + run.events().len() as i64;
    run.execute(
        owner,
        Command::AddParticipant {
            recipient: None,
            device: guest.device_id(),
            role: nero_runbook::Role::Operator,
        },
        at(t),
    )
    .unwrap();
}
