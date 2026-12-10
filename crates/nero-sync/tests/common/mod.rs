#![allow(dead_code)]

use std::collections::HashSet;

use jiff::Timestamp;
use nero_core::{RunId, Runbook};
use nero_log::DeviceKey;
use nero_runbook::{Command, Decision, Role, Run};
use nero_sync::{Event, Mailbox, Reconciled, reconcile};

pub const FIXTURE: &str = include_str!("../../../../fixtures/synthetic/db-migration.yaml");

pub fn at(secs: i64) -> Timestamp {
    Timestamp::from_second(1_765_000_000 + secs).unwrap()
}

pub fn fixture() -> Runbook {
    Runbook::from_yaml(FIXTURE).unwrap()
}

/// One device: its key, its own copy of the run, and the off-branch events it already handled.
pub struct Device {
    pub key: DeviceKey,
    pub chain: Vec<Event>,
    pub handled: HashSet<String>,
    pub clock: i64,
}

impl Device {
    pub fn new() -> Self {
        Self {
            key: DeviceKey::generate(),
            chain: Vec::new(),
            handled: HashSet::new(),
            clock: 0,
        }
    }

    pub fn id(&self) -> nero_core::DeviceId {
        self.key.device_id()
    }

    /// Creates the run and invites `others` as operators.
    pub fn create(&mut self, others: &[&Device]) -> RunId {
        let mut run = Run::create(&self.key, fixture(), at(0));
        for other in others {
            run.execute(
                &self.key,
                Command::AddParticipant {
                    recipient: None,
                    device: other.id(),
                    role: Role::Operator,
                },
                at(0),
            )
            .unwrap();
        }
        self.chain = run.events().to_vec();
        run.id()
    }

    pub fn run(&self) -> Run {
        Run::open(self.chain.clone()).unwrap()
    }

    /// Records `command` locally (offline). Returns whether the rules allowed it.
    pub fn act(&mut self, command: Command) -> bool {
        self.clock += 1;
        let mut run = self.run();
        let ok = run.execute(&self.key, command, at(self.clock)).is_ok();
        self.chain = run.events().to_vec();
        ok
    }

    /// Syncs with the mailbox: send first, then adopt the merged history.
    pub fn sync(&mut self, mailbox: &Mailbox, run: RunId) -> Reconciled {
        let fetched = mailbox.fetch(run).unwrap();
        let out = reconcile(
            run,
            self.chain.clone(),
            fetched.events,
            &self.key,
            &self.handled,
        )
        .unwrap();
        mailbox.publish(run, self.id(), &out.publish).unwrap();
        self.chain = out.chain.clone();
        self.handled.extend(out.handled.iter().cloned());
        out
    }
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

pub fn note(step: &str, text: &str) -> Command {
    Command::Note {
        step: Some(step.into()),
        text: text.into(),
    }
}

pub fn go(step: &str) -> Command {
    Command::Gate {
        step: step.into(),
        decision: Decision::Go,
        rationale: "ok".into(),
    }
}

/// Syncs every device in turn until a whole round changes nothing. Returns every report.
pub fn settle(devices: &mut [&mut Device], mailbox: &Mailbox, run: RunId) -> Vec<Reconciled> {
    let mut reports = Vec::new();
    for _ in 0..10 {
        let mut quiet = true;
        for device in devices.iter_mut() {
            let report = device.sync(mailbox, run);
            quiet &= report.is_noop();
            reports.push(report);
        }
        if quiet {
            return reports;
        }
    }
    panic!("devices did not converge in 10 rounds");
}

/// Two devices holding the same freshly created run, and the mailbox they synced it through.
pub fn pair() -> (Device, Device, RunId, Mailbox, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let mailbox = Mailbox::open(dir.path().join("box")).unwrap();
    let mut a = Device::new();
    let b = Device::new();
    let run = a.create(&[&b]);
    a.sync(&mailbox, run);
    let mut b = b;
    b.sync(&mailbox, run);
    assert_eq!(a.chain, b.chain);
    (a, b, run, mailbox, dir)
}
