//! Evidence pack: a self-contained JSON document an auditor can read, and that NERORUN can
//! re-verify and replay on any machine.

use nero_log::SignedEvent;
use serde_json::{Value, json};
use thiserror::Error;

use crate::error::RunError;
use crate::event::RunEvent;
use crate::run::Run;

pub const FORMAT: &str = "nerorun.evidence/1";

pub fn evidence_pack(run: &Run) -> Value {
    let s = run.state();
    let steps: Vec<Value> = s
        .steps
        .iter()
        .map(|v| {
            let attempts: Vec<Value> = v
                .attempts
                .iter()
                .map(|a| {
                    let mut attempt = json!({
                        "number": a.number,
                        "started_at": a.started_at,
                        "started_by": a.started_by,
                        "ended_at": a.ended_at,
                        "ended_by": a.ended_by,
                        "outcome": a.outcome,
                        "duration_seconds": a.duration_seconds(),
                        "note": a.note,
                        "gate": a.gate,
                    });
                    // Only on linked runbooks, so packs of runs without them stay as they were.
                    if let Some(child) = a.child_run {
                        attempt["child_run"] = json!(child);
                    }
                    attempt
                })
                .collect();
            let mut step = json!({
                "id": v.def.id,
                "title": v.def.title,
                "kind": v.def.kind,
                "parent": v.def.parent,
                "risk": v.def.risk,
                "state": v.state,
                "needs_verification": v.needs_verification,
                "attempts": attempts,
                "gate": v.gate,
                "skip_reason": v.skip_reason,
                "notes": v.notes,
            });
            // Only on steps with deviations, so other packs stay as they were.
            if !v.deviations.is_empty() {
                step["deviations"] = json!(v.deviations);
            }
            if !v.outputs.is_empty() {
                step["outputs"] = json!(v.outputs);
            }
            if !v.files.is_empty() {
                step["files"] = json!(v.files);
            }
            step
        })
        .collect();

    let mut pack = json!({
        "format": FORMAT,
        "run": s.run,
        "runbook": {
            "id": s.runbook_id,
            "title": s.title,
            "revision": s.revision,
            "hash": s.runbook_hash,
        },
        "created_at": s.created_at,
        "created_by": s.created_by,
        "participants": s.participants,
        "cancelled": s.cancelled,
        "verified": nero_log::verify(run.events()).is_ok(),
        "steps": steps,
        "events": run.events(),
    });
    if let Some(closed) = &s.closed {
        pack["closed"] = json!(closed);
    }
    // Only for a runbook put together from several files, so other packs stay as they were.
    if !s.parts.is_empty() {
        pack["parts"] = json!(s.parts);
    }
    pack
}

/// Extracts the signed events from an evidence pack, for re-verification with [`Run::open`].
pub fn events_from_pack(pack: &Value) -> Result<Vec<SignedEvent<RunEvent>>, serde_json::Error> {
    serde_json::from_value(pack["events"].clone())
}

#[derive(Debug, Error)]
pub enum PackError {
    #[error("not an evidence pack: {0}")]
    Malformed(String),
    #[error("the pack's history does not open: {0}")]
    Run(#[from] RunError),
    #[error("unsupported evidence format (expected {FORMAT})")]
    WrongFormat,
    #[error("the pack's summary does not match its signed history")]
    StepsDisagree,
    #[error("a checkpoint in the pack does not hold: {0}")]
    Checkpoint(String),
}

/// Adds the run's signed checkpoints (C2SP notes) to a pack, when there are any.
pub fn with_checkpoints(pack: &mut Value, notes: &[String]) {
    if !notes.is_empty() {
        pack["checkpoints"] = json!(notes);
    }
}

/// Checks every checkpoint a pack carries against its history: each must be of this run, signed
/// by a participant, and name an event the history holds unchanged; a checkpoint the history
/// does not reach means the pack was cut short, and one that names another event, a fork.
/// Returns one sentence per checkpoint, naming the witnesses whose cosignatures verify.
pub fn check_checkpoints(pack: &Value, run: &Run) -> Result<Vec<String>, PackError> {
    use nero_log::note::{Checkpoint, Note, key_name};
    let Some(notes) = pack.get("checkpoints") else {
        return Ok(Vec::new());
    };
    let notes = notes
        .as_array()
        .ok_or_else(|| PackError::Malformed("checkpoints is not a list".into()))?;
    let s = run.state();
    let total = run.events().len();
    let mut lines = Vec::new();
    for n in notes {
        let bad = |why: String| PackError::Checkpoint(why);
        let text = n.as_str().ok_or_else(|| bad("not text".into()))?;
        let note = Note::parse(text).map_err(|e| bad(e.to_string()))?;
        let cp = Checkpoint::parse(&note.text).map_err(|e| bad(e.to_string()))?;
        if cp.run() != Some(s.run) {
            return Err(bad(format!("it is of another log ({})", cp.origin)));
        }
        let mut signers = Vec::new();
        for d in &s.participants {
            if note
                .verify(&key_name(*d), &d.0)
                .map_err(|e| bad(e.to_string()))?
            {
                signers.push(*d);
            }
        }
        if signers.is_empty() {
            return Err(bad("it is not signed by a participant of the run".into()));
        }
        match cp.head().check(run.events()) {
            Ok(()) => {}
            Err(nero_log::ChainError::Truncated { found, .. }) => {
                return Err(bad(format!(
                    "it names {} events, but the pack holds only {found}: the history was cut short",
                    cp.size
                )));
            }
            Err(_) => {
                return Err(bad(format!(
                    "event {} is not the one it names: the history is a fork",
                    cp.size
                )));
            }
        }
        let witnesses: Vec<String> = cp
            .cosigners(&note)
            .map_err(|e| bad(e.to_string()))?
            .into_iter()
            .filter(|(d, _)| !signers.contains(d))
            .map(|(d, _)| d.short())
            .collect();
        let span = if cp.size as usize == total {
            "the whole history".to_owned()
        } else {
            format!("the first {} of {total} events", cp.size)
        };
        lines.push(if witnesses.is_empty() {
            format!("Checkpoint of {span}, signed by the run's device but cosigned by no witness.")
        } else {
            format!(
                "Witnessed: {span} was cosigned by device {} at a checkpoint; a copy that stops earlier would not match it.",
                witnesses.join(", ")
            )
        });
    }
    Ok(lines)
}

/// Re-verifies an evidence pack on its own: the signed events must open (chain, signatures and
/// runbook rules), and everything the pack states in clear text must be what those events give.
pub fn verify_pack(pack: &Value) -> Result<Run, PackError> {
    let events = events_from_pack(pack).map_err(|e| PackError::Malformed(e.to_string()))?;
    let run = Run::open(events)?;
    if pack["format"] != FORMAT {
        return Err(PackError::WrongFormat);
    }
    // Whether a running step is flagged depends on where the pack was produced, so that one
    // field is left out of the comparison.
    let normalize = |v: &Value| {
        let mut v = v.clone();
        if let Some(o) = v.as_object_mut() {
            o.remove("checkpoints"); // checked on their own, by `check_checkpoints`
        }
        if let Some(steps) = v["steps"].as_array_mut() {
            for s in steps {
                s["needs_verification"] = Value::Null;
            }
        }
        v
    };
    // A checkpoint the history does not reach says the pack was cut short; checked before the
    // summary, so that is the error given.
    check_checkpoints(pack, &run)?;
    if normalize(pack) != normalize(&evidence_pack(&run)) {
        return Err(PackError::StepsDisagree);
    }
    Ok(run)
}

/// A table cell: one line, and a `|` that cannot end the cell.
fn cell(text: &str) -> String {
    text.replace(['\r', '\n'], " ").replace('|', "\\|")
}

fn elapsed(seconds: i64) -> String {
    let s = seconds.max(0);
    format!("+{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
}

/// The run as a Markdown timeline, for an incident review or an audit: every event of the signed
/// history in order, with its time, its author and its step, then the outcome.
pub fn timeline(run: &Run) -> String {
    use std::collections::BTreeSet;
    use std::fmt::Write;

    let s = run.state();
    let events = run.events();
    let started = events.first().map_or(0, |e| e.at.as_second());
    let authors: BTreeSet<_> = events.iter().map(|e| e.author).collect();
    let verified = if nero_log::verify(events).is_ok() {
        "yes"
    } else {
        "NO"
    };
    let step_name = |id: &nero_core::StepId| match (s.label_of(id), s.step(id)) {
        (Some(label), Some(view)) => format!("{label} {}", view.def.title),
        _ => id.to_string(),
    };
    let step_ref = |id: &nero_core::StepId| match s.label_of(id) {
        Some(label) => format!("{label} `{id}`"),
        None => format!("`{id}`"),
    };

    let mut out = String::new();
    let _ = writeln!(out, "# Timeline: {}, revision {}\n", s.title, s.revision);
    let _ = writeln!(
        out,
        "Run `{}`. Runbook hash `{}`.\nHistory verified: {verified}, {} events, signed by {} devices.\n",
        s.run,
        &s.runbook_hash[..s.runbook_hash.len().min(16)],
        events.len(),
        authors.len(),
    );
    if !s.parts.is_empty() {
        out.push_str("Put together from these files, as they were when the run started:\n\n");
        for p in &s.parts {
            let _ = writeln!(
                out,
                "- `{}` (BLAKE3 `{}`)",
                p.path,
                &p.hash[..p.hash.len().min(16)]
            );
        }
        out.push('\n');
    }
    out.push_str("| # | Time (UTC) | After start | Who | Step | What |\n");
    out.push_str("|---|---|---|---|---|---|\n");
    for e in events {
        let who = match s.role_of(e.author) {
            Some(crate::Role::Agent) => format!("{} (AI agent)", e.author.short()),
            _ => e.author.short(),
        };
        let step = e.payload.step().map(step_name).unwrap_or_default();
        let _ = writeln!(
            out,
            "| {} | {} | {} | {who} | {} | {} |",
            e.seq,
            e.at.strftime("%Y-%m-%d %H:%M:%S"),
            elapsed(e.at.as_second() - started),
            cell(&step),
            cell(&e.payload.describe()),
        );
    }

    out.push_str("\n## Outcome\n\n");
    let leaves: Vec<_> = s
        .outline()
        .into_iter()
        .map(|o| o.step)
        .filter(|v| v.def.kind != nero_core::StepKind::Group)
        .collect();
    let passed = leaves
        .iter()
        .filter(|v| v.state == nero_core::StepState::Passed)
        .count();
    let _ = writeln!(out, "- {passed} of {} steps passed.", leaves.len());

    let failed: Vec<String> = leaves
        .iter()
        .flat_map(|v| {
            v.attempts
                .iter()
                .filter(|a| a.outcome == Some(nero_core::StepState::Failed))
                .map(|a| match &a.note {
                    Some(note) => format!("{} ({note})", step_ref(&v.def.id)),
                    None => step_ref(&v.def.id),
                })
        })
        .collect();
    if !failed.is_empty() {
        let noun = if failed.len() == 1 {
            "failed attempt"
        } else {
            "failed attempts"
        };
        let _ = writeln!(out, "- {} {noun}: {}.", failed.len(), failed.join(", "));
    }
    for v in &leaves {
        if let Some(g) = &v.gate {
            let d = match g.decision {
                crate::Decision::Go => "GO",
                crate::Decision::NoGo => "NO-GO",
            };
            let _ = writeln!(
                out,
                "- Gate `{}`: {d} by {}: {}.",
                v.def.id,
                g.by.short(),
                g.rationale
            );
        }
    }
    for v in &leaves {
        if let Some(reason) = &v.skip_reason {
            let _ = writeln!(out, "- Skipped {}: {reason}.", step_ref(&v.def.id));
        }
    }
    let list = |pick: &dyn Fn(&crate::StepView) -> bool| {
        leaves
            .iter()
            .filter(|v| pick(v))
            .map(|v| step_ref(&v.def.id))
            .collect::<Vec<_>>()
            .join(", ")
    };
    let unknown = list(&|v| v.needs_verification);
    if !unknown.is_empty() {
        let _ = writeln!(out, "- Outcome unknown, a person must check: {unknown}.");
    }
    let open = list(&|v| {
        !v.needs_verification
            && !matches!(
                v.state,
                nero_core::StepState::Passed | nero_core::StepState::Skipped
            )
    });
    if !open.is_empty() {
        let _ = writeln!(out, "- Not finished: {open}.");
    }
    if let Some(reason) = &s.cancelled {
        let _ = writeln!(out, "- The run was cancelled: {reason}.");
    }
    closing_line(&mut out, s);
    deviations_section(&mut out, s, &|id| step_ref(id));

    out.push_str("\n## What this record proves\n\n");
    let mut lines = what_it_proves(s).into_iter();
    if let Some(first) = lines.next() {
        let _ = writeln!(out, "{first}\n");
    }
    for line in lines {
        let _ = writeln!(out, "- {line}");
    }
    out
}

fn time(t: jiff::Timestamp) -> String {
    t.strftime("%Y-%m-%d %H:%M:%S").to_string()
}

/// "Closed by ... at ...", when the run was closed.
fn closing_line(out: &mut String, s: &crate::RunState) {
    use std::fmt::Write;
    if let Some(c) = &s.closed {
        let _ = write!(out, "- Closed by {} at {} UTC", c.by.short(), time(c.at));
        match &c.note {
            Some(note) => {
                let _ = writeln!(out, ": {note}.");
            }
            None => out.push_str(".\n"),
        }
    }
}

/// A section listing every declared deviation, in step order: what was done instead and why.
fn deviations_section(
    out: &mut String,
    s: &crate::RunState,
    name: &dyn Fn(&nero_core::StepId) -> String,
) {
    use std::fmt::Write;
    let all: Vec<_> = s
        .outline()
        .into_iter()
        .flat_map(|o| o.step.deviations.iter().map(move |d| (o.step, d)))
        .collect();
    if all.is_empty() {
        return;
    }
    out.push_str(
        "\n## Deviations\n\n| Step | Done instead | Why | Declared by |\n|---|---|---|---|\n",
    );
    for (step, d) in all {
        let _ = writeln!(
            out,
            "| {} | {} | {} | {} at {} (attempt {}) |",
            cell(&name(&step.def.id)),
            cell(&d.instead),
            cell(&d.why),
            d.by.short(),
            time(d.at),
            d.attempt
        );
    }
}

/// A table of the files attached as evidence, in step order, with each file's hash.
fn files_section(
    out: &mut String,
    s: &crate::RunState,
    name: &dyn Fn(&nero_core::StepId) -> String,
) {
    use std::fmt::Write;
    let all: Vec<_> = s
        .outline()
        .into_iter()
        .flat_map(|o| o.step.files.iter().map(move |f| (o.step, f)))
        .collect();
    if all.is_empty() {
        return;
    }
    out.push_str("\n## Files attached\n\nEach file is kept in the workspace under its BLAKE3 hash; `nero run verify` checks it.\n\n| Step | File | Size | BLAKE3 | Attached by |\n|---|---|---|---|---|\n");
    for (step, f) in all {
        let _ = writeln!(
            out,
            "| {} | {} | {} bytes | `{}` | {} at {} (attempt {}) |",
            cell(&name(&step.def.id)),
            cell(&f.name),
            f.size,
            f.hash,
            f.by.short(),
            time(f.at),
            f.attempt
        );
    }
}

/// A section with the output attached to each step, in step order, each in a fenced block.
fn outputs_section(
    out: &mut String,
    s: &crate::RunState,
    name: &dyn Fn(&nero_core::StepId) -> String,
) {
    use std::fmt::Write;
    let all: Vec<_> = s
        .outline()
        .into_iter()
        .flat_map(|o| o.step.outputs.iter().map(move |x| (o.step, x)))
        .collect();
    if all.is_empty() {
        return;
    }
    out.push_str("\n## Output attached\n");
    for (step, x) in all {
        // A fence longer than any run of backticks in the output, so it cannot be closed early.
        let longest = x.text.split(|c| c != '`').map(str::len).max().unwrap_or(0);
        let fence = "`".repeat(longest.max(2) + 1);
        let _ = writeln!(
            out,
            "\n{}, attempt {}, by {} at {}:\n\n{fence}text\n{}\n{fence}",
            name(&step.def.id),
            x.attempt,
            x.by.short(),
            time(x.at),
            x.text
        );
    }
}

/// What a verified history proves and what it cannot, in sentences (ADR 0011): first a summary,
/// then one line per limit and per proof level found. Used by reports and by every verifier, so
/// nobody reads more into a green check than there is.
pub fn what_it_proves(s: &crate::RunState) -> Vec<String> {
    let mut out = vec![
        "The signatures prove who recorded each line and when, and that nothing was changed, \
         removed or reordered since. They prove what people declared, not that the work itself \
         happened."
            .to_owned(),
        "Checked: every signature, the hash chain, and that each event follows the rules of the \
         runbook (order, gates, roles)."
            .to_owned(),
        "Not proven: that two devices are two people. A device is a key; one person may hold \
         several."
            .to_owned(),
        "Not proven: that this is the whole history. Without a checkpoint signed by another \
         device, a copy that stops earlier verifies too."
            .to_owned(),
    ];
    let leaves: Vec<_> = s
        .outline()
        .into_iter()
        .map(|o| o.step)
        .filter(|v| v.def.kind != nero_core::StepKind::Group)
        .collect();
    let count = |level: crate::Proof| leaves.iter().filter(|v| s.proof(v) == Some(level)).count();
    let levels = [
        (
            crate::Proof::Confirmed,
            "confirmed by a second person (started by one, ended by another)",
        ),
        (crate::Proof::Declared, "declared by one person"),
        (crate::Proof::AgentDeclared, "declared only by an AI agent"),
    ];
    for (level, words) in levels {
        let n = count(level);
        if n > 0 {
            out.push(format!("{n} {words}."));
        }
    }
    out.push("No outcome is backed by an attached file or a recorded command.".to_owned());
    out
}

/// A step's state in words, as the cockpit says it.
fn state_words(state: nero_core::StepState) -> &'static str {
    use nero_core::StepState as S;
    match state {
        S::Pending => "Waiting",
        S::Ready => "Ready",
        S::Running => "Running",
        S::Blocked => "Blocked",
        S::Passed => "Passed",
        S::Failed => "Failed",
        S::Skipped => "Skipped",
        S::Cancelled => "Cancelled",
    }
}

/// A duration as people write it in a record: `45 s`, `12 min`, `1 h 4 min`.
fn duration(seconds: i64) -> String {
    let s = seconds.max(0);
    if s < 60 {
        format!("{s} s")
    } else if s < 3600 {
        format!("{} min", (s + 30) / 60)
    } else {
        let m = (s + 30) / 60;
        format!("{} h {} min", m / 60, m % 60)
    }
}

/// The run as an execution record: one row per step and group with start, end, duration, result,
/// who ended it and what was recorded, then a summary. Written from the signed history, so it
/// replaces the form operators used to fill in by hand.
pub fn execution_record(run: &Run) -> String {
    use nero_core::{StepKind, StepState};
    use std::fmt::Write;

    let s = run.state();
    let events = run.events();
    let outline = s.outline();
    let leaves: Vec<_> = outline
        .iter()
        .filter(|o| o.step.def.kind != StepKind::Group)
        .collect();

    let mut out = String::new();
    let _ = writeln!(
        out,
        "# Execution record: {}, revision {}\n",
        s.title, s.revision
    );
    let _ = writeln!(
        out,
        "Run `{}`. Runbook hash `{}`. Times are UTC.\n",
        s.run,
        &s.runbook_hash[..s.runbook_hash.len().min(16)],
    );
    // The runbook's cover, as its design gives it.
    if let Some(c) = s.design.as_ref().and_then(|d| d.cover.as_ref()) {
        // Relative to the runbook's folder: it shows when the record is kept next to it.
        if let Some(image) = &c.image {
            let _ = writeln!(out, "![Cover picture]({image})\n");
        }
        if let Some(summary) = &c.summary {
            let _ = writeln!(out, "{summary}\n");
        }
        let who: Vec<&str> = [c.owner.as_deref(), c.team.as_deref()]
            .into_iter()
            .flatten()
            .collect();
        if !who.is_empty() {
            let _ = writeln!(out, "Owner: {}.  ", who.join(", "));
        }
        if !c.tags.is_empty() {
            let _ = writeln!(out, "Tags: {}.", c.tags.join(", "));
        }
        out.push('\n');
    }
    out.push_str(
        "| Step | Title | Started (UTC) | Ended (UTC) | Duration | Result | By | Recorded |\n",
    );
    out.push_str("|---|---|---|---|---|---|---|---|\n");
    for o in &outline {
        let v = o.step;
        let (start, end, by, result, recorded) = if v.def.kind == StepKind::Group {
            let inside = format!("{}.", o.label);
            let parts: Vec<_> = leaves
                .iter()
                .filter(|l| l.label.starts_with(&inside))
                .flat_map(|l| l.step.attempts.iter())
                .collect();
            let start = parts.iter().filter_map(|a| a.started_at).min();
            let done = matches!(
                v.state,
                StepState::Passed | StepState::Failed | StepState::Skipped
            );
            let end = parts
                .iter()
                .filter_map(|a| a.ended_at)
                .max()
                .filter(|_| done);
            (
                start,
                end,
                String::new(),
                state_words(v.state).to_owned(),
                String::new(),
            )
        } else {
            let last = v.attempts.last();
            let start = last.and_then(|a| a.started_at);
            let end = last.and_then(|a| a.ended_at);
            let by = last
                .and_then(|a| a.ended_by.or(a.started_by))
                .map(|d| d.short())
                .unwrap_or_default();
            let mut result = state_words(v.state).to_owned();
            if let Some(g) = &v.gate {
                result = match g.decision {
                    crate::Decision::Go => "Go".to_owned(),
                    crate::Decision::NoGo => "No-go".to_owned(),
                };
            }
            if v.attempts.len() > 1 {
                let n = last.map_or(0, |a| a.number);
                let _ = write!(result, ", attempt {n} of {}", v.attempts.len());
            }
            let mut recorded: Vec<String> = Vec::new();
            if let Some(a) = last {
                for f in &v.def.fields {
                    if let Some(value) = a.values.get(&f.id) {
                        let value = match value.as_str() {
                            "true" => "yes",
                            "false" => "no",
                            other => other,
                        };
                        recorded.push(format!("{}: {value}", f.label));
                    }
                }
                if let Some(note) = &a.note {
                    recorded.push(note.clone());
                }
                if let Some(child) = a.child_run {
                    recorded.push(format!("linked run {child}"));
                }
            }
            if let Some(g) = &v.gate {
                recorded.push(g.rationale.clone());
            }
            if let Some(reason) = &v.skip_reason {
                recorded.push(reason.clone());
            }
            (start, end, by, result, recorded.join("; "))
        };
        let span = match (start, end) {
            (Some(a), Some(b)) => duration(b.as_second() - a.as_second()),
            _ => String::new(),
        };
        let (num, title) = if v.def.kind == StepKind::Group {
            (
                format!("**{}**", o.label),
                match v.def.planned {
                    Some(day) => format!("**{}** (planned for {day})", cell(&v.def.title)),
                    None => format!("**{}**", cell(&v.def.title)),
                },
            )
        } else {
            (o.label.clone(), cell(&v.def.title))
        };
        let _ = writeln!(
            out,
            "| {num} | {title} | {} | {} | {span} | {result} | {by} | {} |",
            start.map(time).unwrap_or_default(),
            end.map(time).unwrap_or_default(),
            cell(&recorded),
        );
    }

    out.push_str("\n## Summary\n\n");
    if let Some(first) = events.first() {
        let _ = writeln!(out, "- Started {} UTC.", time(first.at));
    }
    let finished = leaves
        .iter()
        .all(|l| matches!(l.step.state, StepState::Passed | StepState::Skipped));
    if finished && let (Some(first), Some(last)) = (events.first(), events.last()) {
        let _ = writeln!(
            out,
            "- Finished {} UTC, after {}.",
            time(last.at),
            duration(last.at.as_second() - first.at.as_second())
        );
    }
    let passed = leaves
        .iter()
        .filter(|l| l.step.state == StepState::Passed)
        .count();
    let failed: Vec<String> = leaves
        .iter()
        .flat_map(|l| {
            l.step
                .attempts
                .iter()
                .filter(|a| a.outcome == Some(StepState::Failed))
                .map(move |a| match &a.note {
                    Some(note) => format!("{} {}: {note}", l.label, l.step.def.title),
                    None => format!("{} {}", l.label, l.step.def.title),
                })
        })
        .collect();
    let _ = write!(out, "- {passed} of {} steps passed", leaves.len());
    match failed.len() {
        0 => out.push_str(".\n"),
        1 => {
            let _ = writeln!(out, "; 1 failed attempt ({}).", failed[0]);
        }
        n => {
            let _ = writeln!(out, "; {n} failed attempts ({}).", failed.join(", "));
        }
    }
    let open: Vec<String> = leaves
        .iter()
        .filter(|l| !matches!(l.step.state, StepState::Passed | StepState::Skipped))
        .map(|l| format!("{} {}", l.label, l.step.def.title))
        .collect();
    if !open.is_empty() {
        let _ = writeln!(out, "- Not finished: {}.", open.join(", "));
    }
    if let Some(reason) = &s.cancelled {
        let _ = writeln!(out, "- The run was cancelled: {reason}.");
    }
    closing_line(&mut out, s);
    let name = |id: &nero_core::StepId| match s.label_of(id) {
        Some(label) => format!(
            "{label} {}",
            s.step(id).map_or("", |v| v.def.title.as_str())
        ),
        None => format!("`{id}`"),
    };
    deviations_section(&mut out, s, &name);
    outputs_section(&mut out, s, &name);
    files_section(&mut out, s, &name);
    if !s.open_points.is_empty() {
        out.push_str("\n## Open points\n\n| # | Point | State |\n|---|---|---|\n");
        for p in &s.open_points {
            let state = match &p.closed {
                Some(c) => format!(
                    "Closed by {} at {}: {}",
                    c.by.short(),
                    time(c.at),
                    cell(&c.note)
                ),
                None => "Open".to_owned(),
            };
            let _ = writeln!(out, "| {} | {} | {state} |", p.number, cell(&p.text));
        }
    }
    if !s.variables.is_empty() {
        out.push_str("\n## Variables\n\n| Variable | Value | Set by |\n|---|---|---|\n");
        for v in &s.variables {
            let by = match s.variable_set(&v.id) {
                Some(set) => format!("{} at {}", set.by.short(), time(set.at)),
                None if v.default.is_some() => "the runbook's default".to_owned(),
                None => String::new(),
            };
            let _ = writeln!(
                out,
                "| {} (`{}`) | {} | {by} |",
                cell(&v.label),
                v.id,
                cell(s.variable(&v.id).unwrap_or("not set")),
            );
        }
    }
    out
}
