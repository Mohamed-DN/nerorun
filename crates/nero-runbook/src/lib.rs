//! Runbook engine.
//!
//! Event sourcing: a [`Command`] is validated against the current [`RunState`] and, if accepted,
//! becomes a signed [`RunEvent`] in the run's hash-chained log. The state is never stored: it is
//! always derived by replaying the log, so reopening after a crash yields exactly what was
//! recorded — and a step that was running stays running until a person records its outcome.

mod error;
mod event;
mod lifecycle;
pub mod report;
mod run;
mod state;

pub use error::RunError;
pub use event::{Command, Decision, Role, RunEvent};
pub use lifecycle::{Lifecycle, LifecycleCommand, LifecycleError, LifecycleEvent, Stage};
pub use run::{Replay, Run};
pub use state::{
    Attached, Attempt, Closure, Deviation, GateRecord, Note, OpenPoint, OutlineEntry, Output,
    PointClosure, Proof, Revocation, RunState, StepView, VariableValue,
};

/// The most output, in bytes, attached to a step in one go. Larger output goes in a file.
pub const MAX_OUTPUT: usize = 64 * 1024;
