use nero_core::{DeviceId, InvalidTransition, StepId, StepKind};
use nero_log::ChainError;
use thiserror::Error;

#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum RunError {
    #[error("the run's history does not verify: {0}")]
    Chain(#[from] ChainError),
    #[error("this log does not start with a run")]
    NotARun,
    #[error("the recorded runbook does not match its recorded hash")]
    RunbookHashMismatch,
    #[error("step `{0}` does not exist in this runbook")]
    UnknownStep(StepId),
    #[error(
        "step `{0}` does not run another runbook: only `kind: runbook` steps start a child run"
    )]
    NotALinkedRunbook(StepId),
    #[error("run {run} is not the run step `{step}` started")]
    NotTheChildRun { step: StepId, run: nero_core::RunId },
    #[error("there is no open point {0}")]
    UnknownPoint(u32),
    #[error("open point {0} is already closed")]
    PointAlreadyClosed(u32),
    #[error("an open point needs some text")]
    EmptyPoint,
    #[error("the runbook declares no variable `{0}`")]
    UnknownVariable(String),
    #[error("step `{step}` needs a value for `{name}` first")]
    VariableMissing { step: StepId, name: String },
    #[error("{}", wrong_kind(step, *kind))]
    WrongKind { step: StepId, kind: StepKind },
    #[error("step `{step}` is waiting on: {}", .waiting_on.iter().map(StepId::as_str).collect::<Vec<_>>().join(", "))]
    DependenciesNotMet {
        step: StepId,
        waiting_on: Vec<StepId>,
    },
    #[error("step `{step}`: {source}")]
    InvalidTransition {
        step: StepId,
        source: InvalidTransition,
    },
    #[error("gate `{step}` must be approved by someone who did not execute the steps it guards")]
    ApproverIsExecutor { step: StepId },
    #[error("the run is cancelled or closed; nothing more can be recorded")]
    RunClosed,
    #[error("a deviation needs what was done instead and why")]
    EmptyDeviation,
    #[error("the output is empty")]
    EmptyOutput,
    #[error("output is limited to {max} bytes: attach a file for more")]
    OutputTooLarge { max: usize },
    #[error("step `{0}` has not started: output is attached to a step that ran")]
    OutputBeforeStart(StepId),
    #[error("cannot attach the file: {0}")]
    BadFile(String),
    #[error("the run cannot be closed yet: {}", .waiting_on.iter().map(StepId::as_str).collect::<Vec<_>>().join(", "))]
    NotFinished { waiting_on: Vec<StepId> },
    #[error("inconsistent history: {0}")]
    Corrupt(String),
    #[error("event {seq} breaks the runbook rules: {reason}")]
    InvalidHistory { seq: u64, reason: String },
    #[error("device {} is not a participant of this run", .0.short())]
    NotAParticipant(DeviceId),
    #[error("only the device that created the run can add participants")]
    OnlyCreatorInvites,
    #[error("AI agents may not {action}")]
    AgentNotAllowed { action: String },
    #[error("device {} was revoked from this run", .0.short())]
    Revoked(DeviceId),
    #[error("only the device that created the run can revoke participants")]
    OnlyCreatorRevokes,
    #[error("step `{step}` needs a value for `{field}` to pass")]
    FieldMissing { step: StepId, field: String },
    #[error("step `{step}`, field `{field}`: {reason}")]
    BadField {
        step: StepId,
        field: String,
        reason: String,
    },
    #[error("not a mailbox encryption key: {0}")]
    BadRecipient(String),
    #[error("cannot revoke {}: {reason}", .device.short())]
    CannotRevoke { device: DeviceId, reason: String },
}

fn wrong_kind(step: &StepId, kind: StepKind) -> String {
    match kind {
        StepKind::Group => format!(
            "`{step}` is a group of sub-steps: it is never run itself and passes when all of its sub-steps pass"
        ),
        StepKind::Gate => {
            format!("step `{step}` is a go / no-go gate; decide it with `gate go` or `gate nogo`")
        }
        StepKind::Runbook => format!(
            "step `{step}` runs another runbook: it starts with that run and passes or fails with it"
        ),
        other => format!("step `{step}` is a {other:?} step; use the matching command"),
    }
}
