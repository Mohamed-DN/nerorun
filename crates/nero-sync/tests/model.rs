//! State-machine model of four devices that work apart, sync at random moments, and are revoked by
//! the run's creator. After every transition: each device's history is valid, and nothing a device
//! already sent is missing from the mailbox. At the end, once everyone has synced: all devices hold
//! the same history, nothing was applied twice, and nothing a device signed after its revocation
//! was accepted.

mod common;

use std::collections::HashSet;

use common::*;
use nero_core::RunId;
use nero_runbook::{Command, Run, RunEvent};
use nero_sync::Mailbox;
use proptest::prelude::*;
use proptest_state_machine::{ReferenceStateMachine, StateMachineTest, prop_state_machine};

const DEVICES: usize = 4;
const STEPS: [&str; 6] = [
    "freeze",
    "backup",
    "go-migrate",
    "migrate",
    "verify",
    "unfreeze",
];

#[derive(Clone, Debug)]
enum Transition {
    /// A device records something while offline (the rules may refuse it).
    Act { who: usize, op: u8, step: usize },
    /// A device sends what it has and adopts the merged history.
    Sync { who: usize },
    /// The creator (device 0) revokes another device, offline.
    Revoke { who: usize },
}

/// What the model needs to choose sensible transitions: who is revoked already.
#[derive(Clone, Debug, Default)]
struct Model {
    revoked: [bool; DEVICES],
}

impl ReferenceStateMachine for Model {
    type State = Model;
    type Transition = Transition;

    fn init_state() -> BoxedStrategy<Model> {
        Just(Model::default()).boxed()
    }

    fn transitions(_: &Model) -> BoxedStrategy<Transition> {
        prop_oneof![
            6 => (0..DEVICES, 0u8..6, 0..STEPS.len())
                .prop_map(|(who, op, step)| Transition::Act { who, op, step }),
            4 => (0..DEVICES).prop_map(|who| Transition::Sync { who }),
            1 => (1..DEVICES).prop_map(|who| Transition::Revoke { who }),
        ]
        .boxed()
    }

    fn apply(mut state: Model, transition: &Transition) -> Model {
        if let Transition::Revoke { who } = transition {
            state.revoked[*who] = true;
        }
        state
    }

    fn preconditions(state: &Model, transition: &Transition) -> bool {
        match transition {
            Transition::Revoke { who } => !state.revoked[*who],
            _ => true,
        }
    }
}

struct World {
    devices: Vec<Device>,
    run: RunId,
    mailbox: Mailbox,
    /// Events each device had in its own history right after it last sent: they must stay in the
    /// mailbox forever.
    sent: Vec<HashSet<String>>,
    _dir: tempfile::TempDir,
    n: usize,
}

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

fn in_mailbox(world: &World) -> HashSet<String> {
    let fetched = world.mailbox.fetch(world.run).unwrap();
    fetched.events.into_iter().map(|e| e.hash).collect()
}

struct Sync;

impl StateMachineTest for Sync {
    type SystemUnderTest = World;
    type Reference = Model;

    fn init_test(_: &Model) -> World {
        let dir = tempfile::tempdir().unwrap();
        let mailbox = Mailbox::open(dir.path().join("box")).unwrap();
        let mut devices: Vec<Device> = (0..DEVICES).map(|_| Device::new()).collect();
        let (creator, others) = devices.split_first_mut().unwrap();
        let invited: Vec<&Device> = others.iter().collect();
        let run = creator.create(&invited);
        for device in &mut devices {
            device.sync(&mailbox, run);
        }
        World {
            devices,
            run,
            mailbox,
            sent: vec![HashSet::new(); DEVICES],
            _dir: dir,
            n: 0,
        }
    }

    fn apply(mut world: World, _: &Model, transition: Transition) -> World {
        world.n += 1;
        match transition {
            Transition::Act { who, op, step } => {
                world.devices[who].act(command(op, STEPS[step], world.n));
            }
            Transition::Sync { who } => {
                let (mailbox, run) = (&world.mailbox, world.run);
                let device = &mut world.devices[who];
                device.sync(mailbox, run);
                world.sent[who].extend(device.chain.iter().map(|e| e.hash.clone()));
            }
            Transition::Revoke { who } => {
                let device = world.devices[who].id();
                world.devices[0].act(Command::RevokeParticipant {
                    device,
                    reason: format!("revoked in step {}", world.n),
                });
            }
        }
        world
    }

    fn check_invariants(world: &World, _: &Model) {
        for device in &world.devices {
            assert!(
                Run::open(device.chain.clone()).is_ok(),
                "an invalid history"
            );
        }
        let held = in_mailbox(world);
        for sent in &world.sent {
            assert!(
                sent.is_subset(&held),
                "something already sent left the mailbox"
            );
        }
    }

    fn teardown(mut world: World, _: Model) {
        let (mailbox, run) = (&world.mailbox, world.run);
        let mut refs: Vec<&mut Device> = world.devices.iter_mut().collect();
        settle(&mut refs, mailbox, run);

        let first = &world.devices[0].chain;
        for device in &world.devices[1..] {
            assert_eq!(&device.chain, first, "devices did not converge");
        }

        let mut once = HashSet::new();
        for e in first {
            let action = (e.author, e.at, serde_json::to_string(&e.payload).unwrap());
            assert!(once.insert(action), "applied twice: {:?}", e.payload);
        }

        // Nothing a device signed after the revocation that names it is in the history.
        let mut revoked = HashSet::new();
        for e in first {
            assert!(
                !revoked.contains(&e.author),
                "accepted an event of a revoked device: {:?}",
                e.payload
            );
            if let RunEvent::ParticipantRevoked { device, .. } = &e.payload {
                revoked.insert(*device);
            }
        }
    }
}

prop_state_machine! {
    #![proptest_config(ProptestConfig { cases: 64, ..ProptestConfig::default() })]

    #[test]
    fn devices_that_work_apart_and_get_revoked_stay_consistent(sequential 1..48 => Sync);
}
