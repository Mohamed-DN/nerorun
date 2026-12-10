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
                    json!({
                        "number": a.number,
                        "started_at": a.started_at,
                        "started_by": a.started_by,
                        "ended_at": a.ended_at,
                        "ended_by": a.ended_by,
                        "outcome": a.outcome,
                        "duration_seconds": a.duration_seconds(),
                        "note": a.note,
                        "gate": a.gate,
                    })
                })
                .collect();
            json!({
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
            })
        })
        .collect();

    json!({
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
    })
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
        if let Some(steps) = v["steps"].as_array_mut() {
            for s in steps {
                s["needs_verification"] = Value::Null;
            }
        }
        v
    };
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

    out.push_str("\n## What this record proves\n\n");
    out.push_str(
        "The signatures prove who recorded each line and when, and that nothing was changed, \
         removed or reordered since. They prove what people declared, not that the work itself \
         happened.\n\n",
    );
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
            let _ = writeln!(out, "- {n} {words}.");
        }
    }
    out.push_str("- No outcome is backed by an attached file or a recorded command.\n");
    out
}
