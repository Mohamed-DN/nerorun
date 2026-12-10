use std::collections::HashSet;

use nero_core::RunId;
use nero_log::DeviceKey;
use nero_runbook::{Command, Run, RunError, RunEvent};
use thiserror::Error;

use crate::{Event, MergeError, merge};

#[derive(Debug, Error)]
pub enum SyncError {
    #[error(transparent)]
    Merge(#[from] MergeError),
    #[error("the merged history does not open: {0}")]
    Run(#[from] RunError),
}

/// An action recorded offline that the rules no longer allow on the canonical history.
#[derive(Debug)]
pub struct Conflict {
    /// The original signed event, kept in the mailbox as evidence.
    pub original: Event,
    /// Why the engine refused it now.
    pub reason: String,
    /// Whether the conflict was recorded as a note on the run, for everyone to see.
    pub noted: bool,
}

/// The canonical history with this device's off-branch actions decided again on top of it.
#[derive(Debug)]
pub struct Rebased {
    pub run: Run,
    /// Original events whose action was applied again (as new events, same time and author).
    pub reapplied: Vec<Event>,
    /// Original events whose exact outcome the canonical history already holds (for example two
    /// devices that started the same step).
    pub already: Vec<Event>,
    pub conflicts: Vec<Conflict>,
}

/// Decides each of `mine` (this device's events that lost a fork, oldest first) again on top of
/// `canonical`, signing the results with `key`. Nothing is resolved behind a person's back: an
/// action the rules now refuse becomes a note on its step and a [`Conflict`].
pub fn rebase(
    canonical: Vec<Event>,
    mine: Vec<Event>,
    key: &DeviceKey,
) -> Result<Rebased, RunError> {
    let mut run = Run::open(canonical)?;
    let mut reapplied = Vec::new();
    let mut already = Vec::new();
    let mut conflicts = Vec::new();
    for original in mine {
        let Some(command) = original.payload.as_command() else {
            continue;
        };
        // Re-applied before by a sync that stopped before remembering it: same action, same
        // author, same time. Recording it again would apply it twice.
        if run.events().iter().any(|e| {
            e.author == key.device_id() && e.at == original.at && e.payload == original.payload
        }) {
            already.push(original);
            continue;
        }
        match run.execute(key, command.clone(), original.at) {
            Ok(_) => reapplied.push(original),
            Err(refused) => {
                if run.events().iter().any(|e| e.payload == original.payload) {
                    already.push(original);
                    continue;
                }
                let reason = refused.to_string();
                let text = format!(
                    "sync conflict: {} recorded offline at {}: {}; not applied because {reason}. A person must decide.",
                    original.author.short(),
                    original.at,
                    original.payload.describe(),
                );
                let noted_before = run.events().iter().any(
                    |e| matches!(&e.payload, RunEvent::NoteAdded { text: t, .. } if *t == text),
                );
                let noted = noted_before
                    || run
                        .execute(
                            key,
                            Command::Note {
                                step: original.payload.step().cloned(),
                                text,
                            },
                            original.at,
                        )
                        .is_ok();
                conflicts.push(Conflict {
                    original,
                    reason,
                    noted,
                });
            }
        }
    }
    Ok(Rebased {
        run,
        reapplied,
        already,
        conflicts,
    })
}

/// The result of syncing one run on one device.
#[derive(Debug)]
pub struct Reconciled {
    /// The device's new history of the run: canonical, plus its own re-applied work.
    pub chain: Vec<Event>,
    /// How many of the device's previous events are still the start of `chain`. Events after
    /// them were replaced (they stay in `publish` or already in the mailbox, never lost).
    pub kept: usize,
    /// Events to put in the mailbox: everything this device holds that the mailbox lacks,
    /// including replaced events, so that no recorded action ever disappears.
    pub publish: Vec<Event>,
    /// Events of other devices this device did not have.
    pub received: usize,
    pub reapplied: Vec<Event>,
    pub already: Vec<Event>,
    pub conflicts: Vec<Conflict>,
    /// Hashes of this device's off-branch events dealt with now; remember them so they are not
    /// re-applied twice.
    pub handled: Vec<String>,
    pub rejected: Vec<(Event, String)>,
    /// Off-branch events of other devices that the history does not hold yet in re-applied
    /// form (same author, time and action); their authors re-apply them when they sync.
    pub others_off_branch: usize,
}

impl Reconciled {
    /// Whether the run changed on this device or anything must be sent.
    pub fn is_noop(&self) -> bool {
        self.kept == self.chain.len() && self.publish.is_empty()
    }
}

/// Syncs one run for the device holding `key`: merges its own events with the ones from other
/// devices, re-applies its own work that lost a fork (except events in `handled`), and says what
/// to store and what to send.
pub fn reconcile(
    run: RunId,
    local: Vec<Event>,
    remote: Vec<Event>,
    key: &DeviceKey,
    handled: &HashSet<String>,
) -> Result<Reconciled, SyncError> {
    let me = key.device_id();
    // Only an intact copy counts as "the mailbox has it": a forged copy reusing a genuine
    // event's hash must not stop that event being sent.
    let remote_hashes: HashSet<String> = remote
        .iter()
        .filter(|e| nero_log::check_event(e).is_ok())
        .map(|e| e.hash.clone())
        .collect();
    let local_hashes: HashSet<String> = local.iter().map(|e| e.hash.clone()).collect();
    // A device that holds the run knows its creation event: any other "creation" of the same run
    // id (planted by someone who can write to the mailbox) is refused, not a reason to stop.
    let mut foreign = Vec::new();
    let remote: Vec<Event> = match local.first() {
        Some(root) => remote
            .into_iter()
            .filter_map(|e| {
                if e.prev.is_none() && e.hash != root.hash {
                    foreign.push((
                        e,
                        "a second creation of a run this device already holds".into(),
                    ));
                    None
                } else {
                    Some(e)
                }
            })
            .collect(),
        None => remote,
    };
    let mut merged = merge(run, local.iter().cloned().chain(remote))?;
    merged.rejected.extend(foreign);

    let (mine, others): (Vec<Event>, Vec<Event>) =
        merged.off_branch.into_iter().partition(|e| e.author == me);
    let mine: Vec<Event> = mine
        .into_iter()
        .filter(|e| !handled.contains(&e.hash))
        .collect();
    let handled_now = mine.iter().map(|e| e.hash.clone()).collect();
    let received = merged
        .canonical
        .iter()
        .filter(|e| !local_hashes.contains(&e.hash))
        .count();

    let rebased = rebase(merged.canonical, mine, key)?;
    let chain = rebased.run.events().to_vec();
    let kept = local
        .iter()
        .zip(&chain)
        .take_while(|(a, b)| a.hash == b.hash)
        .count();

    let mut publish: Vec<Event> = Vec::new();
    let mut queued = HashSet::new();
    for event in local.iter().chain(&chain) {
        if !remote_hashes.contains(&event.hash) && queued.insert(event.hash.clone()) {
            publish.push(event.clone());
        }
    }
    publish.sort_by(|a, b| (a.seq, &a.hash).cmp(&(b.seq, &b.hash)));

    let others_off_branch = others
        .iter()
        .filter(|o| {
            !chain
                .iter()
                .any(|e| e.author == o.author && e.at == o.at && e.payload == o.payload)
        })
        .count();

    Ok(Reconciled {
        chain,
        kept,
        publish,
        received,
        reapplied: rebased.reapplied,
        already: rebased.already,
        conflicts: rebased.conflicts,
        handled: handled_now,
        rejected: merged.rejected,
        others_off_branch,
    })
}
