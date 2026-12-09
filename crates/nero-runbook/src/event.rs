use nero_core::{RunId, Runbook, StepId};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Decision {
    Go,
    NoGo,
}

/// What an operator asks for. Validated before anything is written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Command {
    Start {
        step: StepId,
    },
    Pass {
        step: StepId,
        note: Option<String>,
    },
    Fail {
        step: StepId,
        note: Option<String>,
    },
    Skip {
        step: StepId,
        reason: String,
    },
    /// Opens a new attempt on a failed step; earlier attempts are kept.
    Retry {
        step: StepId,
    },
    Note {
        step: Option<StepId>,
        text: String,
    },
    Gate {
        step: StepId,
        decision: Decision,
        rationale: String,
    },
    Cancel {
        reason: String,
    },
}

/// What was recorded. Payload of the signed log.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum RunEvent {
    RunCreated {
        run: RunId,
        runbook_hash: String,
        runbook: Runbook,
    },
    StepStarted {
        step: StepId,
        attempt: u32,
    },
    StepPassed {
        step: StepId,
        attempt: u32,
        note: Option<String>,
    },
    StepFailed {
        step: StepId,
        attempt: u32,
        note: Option<String>,
    },
    StepSkipped {
        step: StepId,
        reason: String,
    },
    StepRetried {
        step: StepId,
        attempt: u32,
    },
    NoteAdded {
        step: Option<StepId>,
        text: String,
    },
    GateDecided {
        step: StepId,
        decision: Decision,
        rationale: String,
    },
    RunCancelled {
        reason: String,
    },
}
