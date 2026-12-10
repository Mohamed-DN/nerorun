//! Revoking a device: a stolen laptop or a leaked agent key stops counting, from the revocation on.

mod common;

use common::*;
use nero_log::DeviceKey;
use nero_runbook::{Command, Role, Run, RunError, RunEvent};

fn revoke(device: &DeviceKey, reason: &str) -> Command {
    Command::RevokeParticipant {
        device: device.device_id(),
        reason: reason.into(),
    }
}

fn team() -> (Run, DeviceKey, DeviceKey) {
    let (owner, laptop) = (DeviceKey::generate(), DeviceKey::generate());
    let mut run = Run::create(&owner, fixture(), at(0));
    invite(&mut run, &owner, &laptop);
    (run, owner, laptop)
}

#[test]
fn a_revoked_device_can_no_longer_record() {
    let (mut run, owner, laptop) = team();
    run.execute(&laptop, start("freeze"), at(10)).unwrap();
    run.execute(&owner, revoke(&laptop, "laptop stolen"), at(20))
        .unwrap();

    let refused = run.execute(&laptop, pass("freeze"), at(30)).unwrap_err();
    assert!(
        matches!(refused, RunError::Revoked(d) if d == laptop.device_id()),
        "{refused:?}"
    );
    // Its work before the revocation stays: the history is still valid and replays.
    let reopened = Run::open(run.events().to_vec()).unwrap();
    let state = reopened.state();
    assert_eq!(state.revoked.len(), 1);
    assert_eq!(state.revoked[0].device, laptop.device_id());
    assert_eq!(state.revoked[0].reason, "laptop stolen");
    assert_eq!(state.revoked[0].by, owner.device_id());
    // The owner continues the work.
    run.execute(&owner, pass("freeze"), at(40)).unwrap();
}

#[test]
fn only_the_creator_revokes_and_never_itself() {
    let (mut run, owner, laptop) = team();
    let other = DeviceKey::generate();
    invite(&mut run, &owner, &other);
    assert!(matches!(
        run.execute(&laptop, revoke(&other, "x"), at(10))
            .unwrap_err(),
        RunError::OnlyCreatorRevokes
    ));
    assert!(run.execute(&owner, revoke(&owner, "x"), at(11)).is_err());
    let stranger = DeviceKey::generate();
    assert!(run.execute(&owner, revoke(&stranger, "x"), at(12)).is_err());
    run.execute(&owner, revoke(&laptop, "x"), at(13)).unwrap();
    assert!(
        run.execute(&owner, revoke(&laptop, "again"), at(14))
            .is_err(),
        "revoked twice"
    );
}

#[test]
fn a_revoked_device_cannot_be_invited_again() {
    let (mut run, owner, laptop) = team();
    run.execute(&owner, revoke(&laptop, "key leaked"), at(10))
        .unwrap();
    let again = Command::AddParticipant {
        recipient: None,
        device: laptop.device_id(),
        role: Role::Operator,
    };
    assert!(matches!(
        run.execute(&owner, again, at(11)).unwrap_err(),
        RunError::Revoked(_)
    ));
}

/// A history in which the revoked device still signed something after its revocation is refused
/// on replay: that is exactly what a thief with the key would try.
#[test]
fn replay_refuses_events_a_revoked_device_signed_after_its_revocation() {
    let (mut run, owner, laptop) = team();
    run.execute(&owner, revoke(&laptop, "laptop stolen"), at(10))
        .unwrap();
    let mut events = run.events().to_vec();
    let mut log = nero_log::EventLog::from_events(events.clone()).unwrap();
    let forged = log
        .append(
            &laptop,
            RunEvent::NoteAdded {
                step: None,
                text: "all fine".into(),
            },
            at(20),
        )
        .clone();
    events.push(forged);
    assert!(Run::open(events).is_err());
}

#[test]
fn the_timeline_says_who_was_revoked_and_why() {
    let (mut run, owner, laptop) = team();
    run.execute(&owner, revoke(&laptop, "laptop stolen"), at(10))
        .unwrap();
    let md = nero_runbook::report::timeline(&run);
    assert!(
        md.contains(&format!(
            "revoked {} (laptop stolen)",
            laptop.device_id().short()
        )),
        "{md}"
    );
}
