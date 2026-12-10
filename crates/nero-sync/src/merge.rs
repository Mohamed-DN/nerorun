use std::collections::{HashMap, HashSet};

use nero_core::RunId;
use nero_log::check_event;
use nero_runbook::{Replay, RunEvent};
use thiserror::Error;

use crate::Event;

#[derive(Debug, Error)]
pub enum MergeError {
    #[error("no event creates run {0}")]
    NoCreation(RunId),
    #[error(
        "run {0} has two different creation events; a person must decide which copy is genuine"
    )]
    TwoCreations(RunId),
    #[error("the creation event of run {run} is invalid: {reason}")]
    BadCreation { run: RunId, reason: String },
}

/// Every known copy of a run's history, merged.
#[derive(Debug, Default)]
pub struct Merged {
    /// The history every device converges on: from the creation event, at each fork the valid
    /// continuation with the lowest hash.
    pub canonical: Vec<Event>,
    /// Valid events that lost a fork, by position then hash. Their authors re-apply them.
    pub off_branch: Vec<Event>,
    /// Events that are never applied, with the reason: bad signature or hash, against the rules,
    /// or whose earlier events have not arrived yet (those are taken once they do).
    pub rejected: Vec<(Event, String)>,
}

/// Merges `events` (any order, duplicates allowed) of run `run`. Deterministic: the same set of
/// events gives the same result on every device, whatever order they arrived in.
pub fn merge(run: RunId, events: impl IntoIterator<Item = Event>) -> Result<Merged, MergeError> {
    let mut out = Merged::default();
    let mut seen = HashSet::new();
    let mut creations = Vec::new();
    let mut children: HashMap<String, Vec<Event>> = HashMap::new();
    for event in events {
        // Check before de-duplicating: a forged copy that reuses a genuine event's hash must not
        // push the genuine one out as a "duplicate".
        if let Err(e) = check_event(&event) {
            out.rejected.push((event, e.to_string()));
            continue;
        }
        if !seen.insert(event.hash.clone()) {
            continue;
        }
        match &event.prev {
            None => creations.push(event),
            Some(prev) => children.entry(prev.clone()).or_default().push(event),
        }
    }
    for kids in children.values_mut() {
        kids.sort_by(|a, b| a.hash.cmp(&b.hash));
    }

    creations.retain(|e| matches!(&e.payload, RunEvent::RunCreated { run: r, .. } if *r == run));
    let root = match creations.len() {
        0 => return Err(MergeError::NoCreation(run)),
        1 => creations.pop().expect("one creation"),
        _ => return Err(MergeError::TwoCreations(run)),
    };
    let mut replay = Replay::start(&root).map_err(|e| MergeError::BadCreation {
        run,
        reason: e.to_string(),
    })?;

    let mut head = root.hash.clone();
    out.canonical.push(root);
    while let Some(kids) = children.remove(&head) {
        let mut chosen = None;
        for kid in kids {
            if chosen.is_some() {
                walk_off_branch(&replay, kid, &mut children, &mut out);
                continue;
            }
            let mut next = replay.clone();
            match next.accept(&kid) {
                Ok(()) => chosen = Some((kid, next)),
                Err(e) => {
                    let hash = kid.hash.clone();
                    out.rejected.push((kid, e.to_string()));
                    reject_descendants(
                        &hash,
                        &mut children,
                        &mut out,
                        "an earlier event is invalid",
                    );
                }
            }
        }
        let Some((kid, next)) = chosen else { break };
        head = kid.hash.clone();
        replay = next;
        out.canonical.push(kid);
    }

    // Whatever is left does not descend from the creation event (yet).
    let mut orphans: Vec<Event> = children.into_values().flatten().collect();
    orphans.sort_by(|a, b| (a.seq, &a.hash).cmp(&(b.seq, &b.hash)));
    for event in orphans {
        out.rejected
            .push((event, "its earlier events have not arrived".into()));
    }
    out.off_branch
        .sort_by(|a, b| (a.seq, &a.hash).cmp(&(b.seq, &b.hash)));
    Ok(out)
}

/// Checks a branch that lost a fork, event by event, from the state where it forked.
fn walk_off_branch(
    from: &Replay,
    first: Event,
    children: &mut HashMap<String, Vec<Event>>,
    out: &mut Merged,
) {
    let mut stack = vec![(from.clone(), first)];
    while let Some((mut replay, event)) = stack.pop() {
        match replay.accept(&event) {
            Ok(()) => {
                for kid in children.remove(&event.hash).unwrap_or_default() {
                    stack.push((replay.clone(), kid));
                }
                out.off_branch.push(event);
            }
            Err(e) => {
                let hash = event.hash.clone();
                out.rejected.push((event, e.to_string()));
                reject_descendants(&hash, children, out, "an earlier event is invalid");
            }
        }
    }
}

fn reject_descendants(
    hash: &str,
    children: &mut HashMap<String, Vec<Event>>,
    out: &mut Merged,
    reason: &str,
) {
    let mut stack = vec![hash.to_owned()];
    while let Some(h) = stack.pop() {
        for kid in children.remove(&h).unwrap_or_default() {
            stack.push(kid.hash.clone());
            out.rejected.push((kid, reason.to_owned()));
        }
    }
}
