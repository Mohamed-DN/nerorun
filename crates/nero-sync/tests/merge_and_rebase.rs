mod common;

use common::*;
use nero_runbook::{RunEvent, StepView};
use nero_sync::{Mailbox, MailboxError, merge};

fn status(device: &Device, step: &str) -> String {
    let run = device.run();
    let view: &StepView = run.state().step(&step.into()).unwrap();
    format!("{:?}", view.state)
}

fn notes(device: &Device) -> Vec<String> {
    device
        .chain
        .iter()
        .filter_map(|e| match &e.payload {
            RunEvent::NoteAdded { text, .. } => Some(text.clone()),
            _ => None,
        })
        .collect()
}

/// A and B both hold the run, then work apart.
fn pair() -> (Device, Device, nero_core::RunId, Mailbox, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let mailbox = Mailbox::open(dir.path().join("box")).unwrap();
    let mut a = Device::new();
    let mut b = Device::new();
    let run = a.create(&[&b]);
    a.sync(&mailbox, run);
    b.sync(&mailbox, run);
    assert_eq!(a.chain, b.chain);
    (a, b, run, mailbox, dir)
}

#[test]
fn a_new_device_receives_the_whole_run() {
    let (a, b, _, _, _dir) = pair();
    assert_eq!(b.chain.len(), a.chain.len());
    assert!(b.run().state().participants.contains(&b.id()));
}

#[test]
fn work_done_apart_on_different_steps_merges_without_conflict() {
    let (mut a, mut b, run, mailbox, _dir) = pair();
    assert!(a.act(start("freeze")));
    assert!(b.act(note("freeze", "team notified by phone")));
    let reports = settle(&mut [&mut a, &mut b], &mailbox, run);
    assert!(reports.iter().all(|r| r.conflicts.is_empty()));
    assert_eq!(a.chain, b.chain);
    assert_eq!(status(&a, "freeze"), "Running");
    assert_eq!(notes(&a), ["team notified by phone"]);
}

#[test]
fn passed_on_one_side_and_failed_on_the_other_is_left_to_a_person() {
    let (mut a, mut b, run, mailbox, _dir) = pair();
    a.act(start("freeze"));
    a.sync(&mailbox, run);
    b.sync(&mailbox, run);
    // Apart: A passes the step, B fails it.
    assert!(a.act(pass("freeze")));
    assert!(b.act(fail("freeze", "no answer from the team")));
    let reports = settle(&mut [&mut a, &mut b], &mailbox, run);
    assert_eq!(a.chain, b.chain, "both devices converge");

    // Exactly one side won the fork; the other recorded its action as a conflict note.
    let conflicts: Vec<_> = reports.iter().flat_map(|r| r.conflicts.iter()).collect();
    assert_eq!(conflicts.len(), 1, "one conflict, raised once");
    assert!(conflicts[0].noted);
    let n = notes(&a);
    assert_eq!(n.len(), 1);
    assert!(n[0].starts_with("sync conflict:"), "{}", n[0]);
    assert!(n[0].contains("A person must decide"));
    let outcome = status(&a, "freeze");
    assert!(
        outcome == "Passed" || outcome.starts_with("Failed"),
        "{outcome}"
    );
    // The losing original event is still in the mailbox as evidence.
    let all = mailbox.fetch(run).unwrap().events;
    assert!(
        all.iter()
            .any(|e| matches!(e.payload, RunEvent::StepPassed { .. }))
    );
    assert!(
        all.iter()
            .any(|e| matches!(e.payload, RunEvent::StepFailed { .. }))
    );
}

#[test]
fn the_same_step_started_on_both_sides_is_recorded_once() {
    let (mut a, mut b, run, mailbox, _dir) = pair();
    assert!(a.act(start("freeze")));
    assert!(b.act(start("freeze")));
    let reports = settle(&mut [&mut a, &mut b], &mailbox, run);
    assert_eq!(a.chain, b.chain);
    let already: usize = reports.iter().map(|r| r.already.len()).sum();
    assert_eq!(already, 1);
    assert!(notes(&a).is_empty(), "agreeing devices raise no conflict");
    let starts = a
        .chain
        .iter()
        .filter(|e| matches!(e.payload, RunEvent::StepStarted { .. }))
        .count();
    assert_eq!(starts, 1);
}

#[test]
fn syncing_twice_changes_nothing() {
    let (mut a, mut b, run, mailbox, _dir) = pair();
    a.act(start("freeze"));
    b.act(note("freeze", "x"));
    settle(&mut [&mut a, &mut b], &mailbox, run);
    assert!(a.sync(&mailbox, run).is_noop());
    assert!(b.sync(&mailbox, run).is_noop());
}

#[test]
fn merging_is_independent_of_arrival_order() {
    let (mut a, mut b, run, _mailbox, _dir) = pair();
    a.act(start("freeze"));
    a.act(pass("freeze"));
    b.act(start("freeze"));
    b.act(note("freeze", "b"));
    let mut all: Vec<_> = a.chain.iter().chain(&b.chain).cloned().collect();
    let reference = merge(run, all.clone()).unwrap();
    for rotation in 0..all.len() {
        all.rotate_left(1);
        let mut reversed = all.clone();
        reversed.reverse();
        for order in [all.clone(), reversed] {
            let merged = merge(run, order).unwrap();
            assert_eq!(merged.canonical, reference.canonical, "rotation {rotation}");
            assert_eq!(merged.off_branch, reference.off_branch);
        }
    }
    assert_eq!(
        reference.off_branch.len(),
        2,
        "one branch of two events lost"
    );
}

#[test]
fn events_from_strangers_or_with_bad_signatures_are_rejected() {
    let (a, _b, run, _mailbox, _dir) = pair();
    // A device that was never invited writes on top of the run.
    let mut stranger = Device::new();
    stranger.chain = a.chain.clone();
    stranger.clock = 5;
    let mut log = nero_log::EventLog::from_events(a.chain.clone()).unwrap();
    let sneaky = log.append(
        &stranger.key,
        RunEvent::StepStarted {
            step: "freeze".into(),
            attempt: 1,
        },
        at(9),
    );
    let sneaky = sneaky.clone();
    // And one of A's events with its content edited after signing.
    let mut forged = sneaky.clone();
    forged.author = a.id();
    let merged = merge(run, a.chain.iter().cloned().chain([sneaky, forged])).unwrap();
    assert_eq!(merged.canonical, a.chain);
    assert_eq!(merged.rejected.len(), 2);
    assert!(merged.off_branch.is_empty());
}

#[test]
fn an_event_whose_predecessors_are_missing_waits() {
    let (mut a, _b, run, _mailbox, _dir) = pair();
    let base = a.chain.len();
    a.act(start("freeze"));
    a.act(pass("freeze"));
    // Only the newest event arrived so far.
    let partial: Vec<_> = a.chain[..base]
        .iter()
        .cloned()
        .chain([a.chain[base + 1].clone()])
        .collect();
    let merged = merge(run, partial).unwrap();
    assert_eq!(merged.canonical.len(), base);
    assert_eq!(merged.rejected.len(), 1);
    assert!(merged.rejected[0].1.contains("not arrived"));
}

#[test]
fn a_folder_with_other_files_is_not_taken_as_a_mailbox() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("thesis.docx"), b"mine").unwrap();
    assert!(matches!(
        Mailbox::open(dir.path()),
        Err(MailboxError::NotAMailbox(_))
    ));
}

#[test]
fn the_mailbox_never_overwrites_and_skips_files_it_cannot_read() {
    let (a, _b, run, mailbox, _dir) = pair();
    let first = mailbox.publish(run, a.id(), &a.chain).unwrap().unwrap();
    let again = mailbox.publish(run, a.id(), &a.chain).unwrap().unwrap();
    assert_eq!(first, again, "same events, same file");
    // A cloud drive still copying a file leaves it half written.
    let half = first.with_file_name("00000009-00000010-ffff.json");
    std::fs::write(&half, b"[{\"seq\":9,").unwrap();
    let fetched = mailbox.fetch(run).unwrap();
    assert_eq!(fetched.unreadable, [half]);
    assert!(!fetched.events.is_empty());
    assert_eq!(mailbox.runs().unwrap(), [run]);
}

/// A device that stopped after saving its new history but before remembering which of its
/// events it had re-applied: syncing again must not record them a second time.
#[test]
fn a_sync_interrupted_before_remembering_handled_events_applies_nothing_twice() {
    let (mut a, mut b, run, mailbox, _dir) = pair();
    // A and B both pass the same point offline: a fork. B loses it if its event hashes higher,
    // so try both devices' work until B has to re-apply.
    a.act(start("freeze"));
    a.act(pass("freeze"));
    a.sync(&mailbox, run);
    b.act(note("freeze", "team notified by phone"));
    b.act(pass("freeze")); // refused offline (not started on B): stays a note only
    b.act(start("freeze"));
    b.act(fail("freeze", "nobody answered"));

    a.act(note("freeze", "checklist done"));
    // Whichever device lost the fork re-applies its work; interrupt both, three times each.
    for _ in 0..3 {
        for d in [&mut a, &mut b] {
            // Interrupted sync: history saved, `handled` forgotten.
            let fetched = mailbox.fetch(run).unwrap();
            let out =
                nero_sync::reconcile(run, d.chain.clone(), fetched.events, &d.key, &d.handled)
                    .unwrap();
            mailbox.publish(run, d.id(), &out.publish).unwrap();
            d.chain = out.chain;
        }
    }
    settle(&mut [&mut a, &mut b], &mailbox, run);
    assert_eq!(a.chain, b.chain);
    let notes = notes(&a);
    let phone = notes
        .iter()
        .filter(|n| *n == "team notified by phone")
        .count();
    assert_eq!(phone, 1, "the note was recorded more than once: {notes:#?}");
    let checklist = notes.iter().filter(|n| *n == "checklist done").count();
    assert_eq!(
        checklist, 1,
        "the note was recorded more than once: {notes:#?}"
    );
    let mut conflicts: Vec<_> = notes
        .iter()
        .filter(|n| n.starts_with("sync conflict"))
        .collect();
    let all = conflicts.len();
    conflicts.dedup();
    assert_eq!(
        all,
        conflicts.len(),
        "a conflict was noted more than once: {notes:#?}"
    );
}

/// Someone plants a copy of a device's event with the same hash but altered content, before
/// that device publishes. The device must still send its genuine event, never drop it.
#[test]
fn a_forged_copy_in_the_mailbox_does_not_stop_the_genuine_event_being_sent() {
    let (mut a, mut b, run, mailbox, _dir) = pair();
    b.act(note("freeze", "team notified by phone"));
    let genuine = b.chain.last().unwrap().clone();
    let mut forged = genuine.clone();
    forged.payload = RunEvent::NoteAdded {
        step: Some("freeze".into()),
        text: "nobody was notified".into(),
    };
    mailbox.publish(run, a.id(), &[forged]).unwrap();

    b.sync(&mailbox, run);
    a.sync(&mailbox, run);
    assert_eq!(notes(&a), ["team notified by phone"]);
    assert_eq!(a.chain, b.chain);
}

/// Someone who can write to the mailbox plants a second, validly signed creation of the same run.
/// A device that already holds the run keeps syncing it and refuses the impostor.
#[test]
fn a_planted_second_creation_does_not_block_a_run_already_held() {
    let (mut a, mut b, run, mailbox, _dir) = pair();
    let stranger = nero_log::DeviceKey::generate();
    let mut fake = a.chain[0].clone();
    // Same run id, signed by the stranger: a valid event, but not this run's creation.
    let mut log = nero_log::EventLog::new();
    let RunEvent::RunCreated { .. } = &fake.payload else {
        panic!()
    };
    fake = log.append(&stranger, fake.payload.clone(), at(5)).clone();
    mailbox.publish(run, stranger.device_id(), &[fake]).unwrap();

    a.act(start("freeze"));
    let report = a.sync(&mailbox, run);
    assert_eq!(report.rejected.len(), 1);
    b.sync(&mailbox, run);
    assert_eq!(status(&b, "freeze"), "Running");
}

#[test]
fn once_re_applied_another_devices_lost_events_are_no_longer_reported() {
    let (mut a, mut b, run, mailbox, _dir) = pair();
    a.act(start("freeze"));
    b.act(note("freeze", "seen on B"));
    let reports = settle(&mut [&mut a, &mut b], &mailbox, run);
    let last = &reports[reports.len() - 2..];
    assert!(
        last.iter().all(|r| r.others_off_branch == 0),
        "{:?}",
        last.iter().map(|r| r.others_off_branch).collect::<Vec<_>>()
    );
}

/// B is revoked while offline and keeps working. Whatever B recorded after the revocation in the
/// shared history is refused for everyone; B's own device ends up with the same history.
#[test]
fn work_a_revoked_device_did_offline_after_its_revocation_is_refused() {
    let (mut a, mut b, run, mailbox, _dir) = pair();
    assert!(a.act(nero_runbook::Command::RevokeParticipant {
        device: b.id(),
        reason: "laptop stolen".into(),
    }));
    a.sync(&mailbox, run);
    b.act(start("freeze"));
    b.act(pass("freeze"));
    settle(&mut [&mut a, &mut b], &mailbox, run);
    assert_eq!(a.chain, b.chain);
    let state = a.run();
    let state = state.state();
    assert!(state.is_revoked(b.id()));
    let revoked_at = a
        .chain
        .iter()
        .position(|e| matches!(e.payload, RunEvent::ParticipantRevoked { .. }))
        .unwrap();
    assert!(
        a.chain[revoked_at..].iter().all(|e| e.author != b.id()),
        "B recorded after its revocation"
    );
}
