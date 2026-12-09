use nero_core::{DeviceId, RunId, Runbook, StepId};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Decision {
    Go,
    NoGo,
}

/// What a participant may do in a run.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    /// A person: may do everything the runbook rules allow.
    Operator,
    /// An AI agent with its own key: may only execute steps marked `agent: true` and add notes.
    Agent,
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
    /// Admits another device to the run. Only the run's creator may do this.
    AddParticipant {
        device: DeviceId,
        role: Role,
    },
    Cancel {
        reason: String,
    },
}

/// What was recorded. Payload of the signed log.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum RunEvent {
    RunCreated {
        run: RunId,
        runbook_hash: String,
        runbook: Runbook,
        /// Devices allowed to write to this run. The creator is always the first.
        participants: Vec<DeviceId>,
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
    ParticipantAdded {
        device: DeviceId,
        role: Role,
    },
}

impl RunEvent {
    /// The command that, validated against the state before this event, must produce exactly this
    /// event. Replay uses it to re-check every recorded event against the engine's rules.
    pub(crate) fn as_command(&self) -> Option<Command> {
        Some(match self.clone() {
            RunEvent::RunCreated { .. } => return None,
            RunEvent::StepStarted { step, .. } => Command::Start { step },
            RunEvent::StepPassed { step, note, .. } => Command::Pass { step, note },
            RunEvent::StepFailed { step, note, .. } => Command::Fail { step, note },
            RunEvent::StepSkipped { step, reason } => Command::Skip { step, reason },
            RunEvent::StepRetried { step, .. } => Command::Retry { step },
            RunEvent::NoteAdded { step, text } => Command::Note { step, text },
            RunEvent::GateDecided {
                step,
                decision,
                rationale,
            } => Command::Gate {
                step,
                decision,
                rationale,
            },
            RunEvent::RunCancelled { reason } => Command::Cancel { reason },
            RunEvent::ParticipantAdded { device, role } => Command::AddParticipant { device, role },
        })
    }
}
