//! The life of a runbook in the library: prepared as a draft, reviewed by named approvers,
//! published (runs start from the published revision only), changed in a new draft while the
//! published one stays in use, retired. Every step is a signed event.

mod common;

use common::*;
use nero_core::Runbook;
use nero_log::DeviceKey;
use nero_runbook::{Lifecycle, LifecycleCommand, LifecycleError, Stage};

fn revision(n: u32) -> Runbook {
    let mut rb = fixture();
    rb.revision = n;
    rb
}

fn new_library_entry(key: &DeviceKey) -> Lifecycle {
    let rb = fixture();
    Lifecycle::create(
        key,
        rb.id,
        rb.title.clone(),
        "runbooks/migration.yaml".into(),
        at(0),
    )
}

#[test]
fn a_draft_is_reviewed_published_changed_and_retired() {
    let author = DeviceKey::generate();
    let reviewer = DeviceKey::generate();
    let mut lc = new_library_entry(&author);
    assert_eq!(lc.stage(), Stage::Draft);
    assert!(lc.published().is_none(), "a draft cannot start runs");

    lc.execute(
        &author,
        LifecycleCommand::SubmitForReview {
            runbook: revision(1),
            approvers: vec![reviewer.device_id()],
        },
        at(1),
    )
    .unwrap();
    assert_eq!(lc.stage(), Stage::InReview);
    let hash = revision(1).content_hash().to_hex().to_string();

    let own = lc.execute(
        &author,
        LifecycleCommand::Approve { hash: hash.clone() },
        at(2),
    );
    assert!(matches!(own, Err(LifecycleError::NotAnApprover)), "{own:?}");
    let early = lc.execute(
        &author,
        LifecycleCommand::Publish {
            runbook: revision(1),
            parts: vec![],
        },
        at(2),
    );
    assert!(
        matches!(early, Err(LifecycleError::ReviewNotComplete)),
        "{early:?}"
    );

    lc.execute(&reviewer, LifecycleCommand::Approve { hash }, at(3))
        .unwrap();
    lc.execute(
        &author,
        LifecycleCommand::Publish {
            runbook: revision(1),
            parts: vec![],
        },
        at(4),
    )
    .unwrap();
    assert_eq!(lc.stage(), Stage::InUse);
    assert_eq!(lc.published().unwrap().revision, 1);
    assert_eq!(lc.approvers_of_published(), vec![reviewer.device_id()]);

    lc.execute(&author, LifecycleCommand::OpenDraft, at(5))
        .unwrap();
    assert_eq!(lc.stage(), Stage::BeingChanged);
    assert_eq!(
        lc.published().unwrap().revision,
        1,
        "the published revision stays in use"
    );

    let same = lc.execute(
        &author,
        LifecycleCommand::Publish {
            runbook: revision(1),
            parts: vec![],
        },
        at(6),
    );
    assert!(
        matches!(same, Err(LifecycleError::RevisionNotRaised { .. })),
        "{same:?}"
    );
    lc.execute(
        &author,
        LifecycleCommand::Publish {
            runbook: revision(2),
            parts: vec![],
        },
        at(7),
    )
    .unwrap();
    assert_eq!(lc.stage(), Stage::InUse);
    assert!(
        lc.approvers_of_published().is_empty(),
        "published without review, and it says so"
    );

    lc.execute(
        &author,
        LifecycleCommand::Retire {
            reason: "replaced by the new procedure".into(),
        },
        at(8),
    )
    .unwrap();
    assert_eq!(lc.stage(), Stage::Retired);
    assert!(lc.published().is_none(), "a retired runbook starts no runs");
    let after = lc.execute(&author, LifecycleCommand::OpenDraft, at(9));
    assert!(matches!(after, Err(LifecycleError::Retired)), "{after:?}");

    let reopened = Lifecycle::open(lc.events().to_vec()).unwrap();
    assert_eq!(reopened.stage(), Stage::Retired);
    assert_eq!(reopened.history().len(), lc.events().len());
}

#[test]
fn changes_requested_send_the_draft_back_and_approvals_bind_to_the_content() {
    let author = DeviceKey::generate();
    let reviewer = DeviceKey::generate();
    let mut lc = new_library_entry(&author);
    lc.execute(
        &author,
        LifecycleCommand::SubmitForReview {
            runbook: revision(1),
            approvers: vec![reviewer.device_id()],
        },
        at(1),
    )
    .unwrap();
    let stale = lc.execute(
        &reviewer,
        LifecycleCommand::Approve {
            hash: "00".repeat(32),
        },
        at(2),
    );
    assert!(
        matches!(stale, Err(LifecycleError::NotWhatWasSubmitted)),
        "{stale:?}"
    );
    lc.execute(
        &reviewer,
        LifecycleCommand::RequestChanges {
            reason: "add a rollback".into(),
        },
        at(3),
    )
    .unwrap();
    assert_eq!(lc.stage(), Stage::Draft);

    // Approved content and published content must be the same bytes.
    lc.execute(
        &author,
        LifecycleCommand::SubmitForReview {
            runbook: revision(1),
            approvers: vec![reviewer.device_id()],
        },
        at(4),
    )
    .unwrap();
    let hash = revision(1).content_hash().to_hex().to_string();
    lc.execute(&reviewer, LifecycleCommand::Approve { hash }, at(5))
        .unwrap();
    let mut other = revision(1);
    other.title = "something else".into();
    let swapped = lc.execute(
        &author,
        LifecycleCommand::Publish {
            runbook: other,
            parts: vec![],
        },
        at(6),
    );
    assert!(
        matches!(swapped, Err(LifecycleError::NotWhatWasSubmitted)),
        "{swapped:?}"
    );
}

#[test]
fn a_tampered_history_does_not_open() {
    let author = DeviceKey::generate();
    let mut lc = new_library_entry(&author);
    lc.execute(
        &author,
        LifecycleCommand::Publish {
            runbook: revision(1),
            parts: vec![],
        },
        at(1),
    )
    .unwrap();
    let mut events = lc.events().to_vec();
    // Claim a review that never happened.
    if let nero_runbook::LifecycleEvent::Published { approvers, .. } = &mut events[1].payload {
        approvers.push(DeviceKey::generate().device_id());
    }
    assert!(Lifecycle::open(events).is_err());
    // An event the rules refuse does not open either, even if signed.
    let mut other = new_library_entry(&author);
    other
        .execute(
            &author,
            LifecycleCommand::Retire { reason: "x".into() },
            at(1),
        )
        .unwrap();
    let mut events = other.events().to_vec();
    let forged = nero_log::EventLog::from_events(events.clone())
        .unwrap()
        .seal(&author, nero_runbook::LifecycleEvent::DraftOpened, at(2));
    events.push(forged);
    assert!(matches!(
        Lifecycle::open(events),
        Err(LifecycleError::Retired)
    ));
}
