//! Seeded simulation: three devices act in random order while apart and sync at random moments.
//! Whatever happens, once everyone has synced: all devices hold the same history, every action
//! ever recorded is still in the mailbox, and no action was applied twice.

mod common;

use std::collections::HashSet;

use common::*;
use nero_runbook::Command;
use nero_sync::Mailbox;
use proptest::prelude::*;

const STEPS: [&str; 6] = [
    "freeze",
    "backup",
    "go-migrate",
    "migrate",
    "verify",
    "unfreeze",
];

fn command(op: u8, step: &str, n: usize) -> Command {
    match op {
        0 => start(step),
        1 => pass(step),
        2 => fail(step, &format!("failure {n}")),
        3 => Command::Retry { step: step.into() },
        4 => note(step, &format!("note {n}")),
        _ => go(step),
    }
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 48, ..ProptestConfig::default() })]

    #[test]
    fn devices_converge_and_nothing_is_lost(
        script in prop::collection::vec((0usize..3, 0u8..8, 0usize..6), 1..40)
    ) {
        let dir = tempfile::tempdir().unwrap();
        let mailbox = Mailbox::open(dir.path().join("box")).unwrap();
        let mut a = Device::new();
        let mut b = Device::new();
        let mut c = Device::new();
        let run = a.create(&[&b, &c]);
        a.sync(&mailbox, run);
        b.sync(&mailbox, run);
        c.sync(&mailbox, run);

        let mut ever = HashSet::new();
        for (n, (who, op, step)) in script.into_iter().enumerate() {
            let device = match who { 0 => &mut a, 1 => &mut b, _ => &mut c };
            if op >= 6 {
                device.sync(&mailbox, run);
            } else {
                device.act(command(op, STEPS[step], n));
            }
            ever.extend(device.chain.iter().map(|e| e.hash.clone()));
        }
        let reports = settle(&mut [&mut a, &mut b, &mut c], &mailbox, run);
        for device in [&a, &b, &c] {
            ever.extend(device.chain.iter().map(|e| e.hash.clone()));
        }

        prop_assert_eq!(&a.chain, &b.chain);
        prop_assert_eq!(&b.chain, &c.chain);
        let in_mailbox: HashSet<_> =
            mailbox.fetch(run).unwrap().events.into_iter().map(|e| e.hash).collect();
        prop_assert!(ever.is_subset(&in_mailbox), "a recorded action is missing from the mailbox");
        let mut once = HashSet::new();
        for e in &a.chain {
            let key = (e.author, e.at, serde_json::to_string(&e.payload).unwrap());
            prop_assert!(once.insert(key), "an action was applied twice: {:?}", e.payload);
        }
        prop_assert!(reports.iter().all(|r| r.rejected.is_empty()), "honest devices produce no invalid events");
    }
}
