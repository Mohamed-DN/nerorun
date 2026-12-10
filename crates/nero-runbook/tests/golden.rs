//! Golden fixtures: a signed run and its evidence pack, committed to the repository.
//!
//! They pin the on-disk formats. If a change to the code makes these files stop opening, or
//! makes them serialize differently, every existing history and evidence pack would break the
//! same way, so the change needs a format version and a migration instead.
//!
//! The keys are fixed test keys, public in this file: never use them for anything real.
//! Regenerate only on purpose, when the format version changes:
//! `NERO_WRITE_GOLDEN=1 cargo test -p nero-runbook --test golden`

mod common;

use common::*;
use nero_core::Runbook;
use nero_log::{DeviceKey, SignedEvent};
use nero_runbook::{Command, Decision, Role, Run, RunEvent, report};

const DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../fixtures/golden");
const RUNBOOK: &str = include_str!("../../../fixtures/synthetic/release-with-substeps.yaml");

fn key(byte: u8) -> DeviceKey {
    DeviceKey::from_bytes(&[byte; 32])
}

/// A release run touching every kind of event: sub-steps, an agent, a failure and retry, a gate
/// decided by a second person, a note, a skip.
fn build() -> Run {
    let (op, approver, agent) = (key(7), key(9), key(11));
    let mut run = Run::create(&op, Runbook::from_yaml(RUNBOOK).unwrap(), at(0));
    let mut t = 0;
    let mut act = |run: &mut Run, who: &DeviceKey, command: Command| {
        t += 60;
        run.execute(who, command, at(t)).unwrap();
    };
    act(
        &mut run,
        &op,
        Command::AddParticipant {
            recipient: None,
            device: approver.device_id(),
            role: Role::Operator,
        },
    );
    act(
        &mut run,
        &op,
        Command::AddParticipant {
            recipient: None,
            device: agent.device_id(),
            role: Role::Agent,
        },
    );
    act(&mut run, &op, start("freeze"));
    act(&mut run, &op, pass("freeze"));
    act(&mut run, &op, start("build"));
    act(&mut run, &op, pass("build"));
    act(&mut run, &agent, start("disk"));
    act(
        &mut run,
        &agent,
        Command::Pass {
            step: "disk".into(),
            note: Some("12 GB free".into()),
            values: Default::default(),
        },
    );
    act(&mut run, &op, start("replicas"));
    act(&mut run, &op, fail("replicas", "lag 40 s"));
    act(
        &mut run,
        &op,
        Command::Retry {
            step: "replicas".into(),
        },
    );
    act(&mut run, &op, start("replicas"));
    act(&mut run, &op, pass("replicas"));
    act(
        &mut run,
        &approver,
        Command::Gate {
            step: "go-release".into(),
            decision: Decision::Go,
            rationale: "checks green".into(),
        },
    );
    act(
        &mut run,
        &op,
        Command::Note {
            step: Some("deploy".into()),
            text: "window 22:00-23:00".into(),
        },
    );
    act(
        &mut run,
        &op,
        Command::Skip {
            step: "deploy".into(),
            reason: "rehearsal only".into(),
        },
    );
    run
}

fn read(name: &str) -> String {
    let path = format!("{DIR}/{name}");
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn pretty<T: serde::Serialize>(value: &T) -> String {
    serde_json::to_string_pretty(value).unwrap() + "\n"
}

/// Every committed event format. Older ones are never regenerated: they prove old histories still
/// open with today's code.
const VERSIONS: [u8; 2] = [1, 2];

#[test]
fn write_golden_files_on_request() {
    if std::env::var_os("NERO_WRITE_GOLDEN").is_none() {
        return;
    }
    let run = build();
    let v = nero_log::CURRENT_FORMAT;
    std::fs::create_dir_all(DIR).unwrap();
    std::fs::write(format!("{DIR}/run-v{v}.events.json"), pretty(&run.events())).unwrap();
    std::fs::write(
        format!("{DIR}/run-v{v}.evidence.json"),
        pretty(&report::evidence_pack(&run)),
    )
    .unwrap();
    std::fs::write(
        format!("{DIR}/run-v{v}.timeline.md"),
        report::timeline(&run),
    )
    .unwrap();
}

#[test]
fn the_committed_histories_still_open_and_serialize_byte_for_byte() {
    for v in VERSIONS {
        let text = read(&format!("run-v{v}.events.json"));
        let events: Vec<SignedEvent<RunEvent>> = serde_json::from_str(&text).unwrap();
        assert!(
            events.iter().all(|e| e.format == v),
            "v{v} file holds format {v}"
        );
        assert_eq!(pretty(&events), text, "the event format v{v} changed");
        let run = Run::open(events).expect("the committed history must open with today's rules");
        assert_eq!(run.events().len(), 17);
        let state = run.state();
        assert_eq!(state.title, "Synthetic service release (demo)");
        assert_eq!(
            format!("{:?}", state.step(&"prepare".into()).unwrap().state),
            "Passed"
        );
        assert_eq!(
            format!("{:?}", state.step(&"deploy".into()).unwrap().state),
            "Skipped"
        );
        assert_eq!(state.step(&"replicas".into()).unwrap().attempts.len(), 2);
    }
}

#[test]
fn the_committed_evidence_packs_still_verify_and_are_rebuilt_identically() {
    for v in VERSIONS {
        let text = read(&format!("run-v{v}.evidence.json"));
        let pack: serde_json::Value = serde_json::from_str(&text).unwrap();
        let run = report::verify_pack(&pack).expect("the committed pack must verify");
        assert_eq!(
            pretty(&report::evidence_pack(&run)),
            text,
            "the evidence pack of format v{v} changed"
        );
    }
}

#[test]
fn the_committed_timelines_are_what_the_report_writes_today() {
    for v in VERSIONS {
        let events: Vec<SignedEvent<RunEvent>> =
            serde_json::from_str(&read(&format!("run-v{v}.events.json"))).unwrap();
        let run = Run::open(events).unwrap();
        assert_eq!(
            report::timeline(&run),
            read(&format!("run-v{v}.timeline.md")),
            "the timeline of format v{v} changed"
        );
    }
}

/// Timelines are a view, not a format: when the report's wording changes on purpose, rewrite the
/// timelines of every committed version from their unchanged events with
/// `NERO_WRITE_TIMELINES=1 cargo test -p nero-runbook --test golden`.
#[test]
fn rewrite_golden_timelines_on_request() {
    if std::env::var_os("NERO_WRITE_TIMELINES").is_none() {
        return;
    }
    for v in VERSIONS {
        let events: Vec<SignedEvent<RunEvent>> =
            serde_json::from_str(&read(&format!("run-v{v}.events.json"))).unwrap();
        let run = Run::open(events).unwrap();
        std::fs::write(
            format!("{DIR}/run-v{v}.timeline.md"),
            report::timeline(&run),
        )
        .unwrap();
    }
}
