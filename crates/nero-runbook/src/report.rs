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
