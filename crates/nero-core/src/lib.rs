//! NERORUN domain core.
//!
//! Pure types with no I/O: identifiers, runbook definitions and the step state machine.
//! Everything that touches the network, the disk or the clock lives in other crates, so this
//! code can run unchanged inside deterministic simulations.

pub mod design;
pub mod flow;
pub mod ids;
pub mod import;
pub mod markdown;
pub mod parts;
pub mod redact;
pub mod runbook;
pub mod state;
pub mod variables;

pub use ids::{DeviceId, RunId, RunbookId, StepId};
pub use markdown::{EditDoc, EditStep, MarkdownError, RunbookDoc};
pub use runbook::{
    DefinitionError, FieldDef, FieldKind, LinkedRunbook, Risk, Runbook, StepDef, StepKind,
};
pub use state::{InvalidTransition, StepState, Transition};
pub use variables::VariableDef;
