//! The step state machine (masterplan §7). Every change of state goes through [`StepState::apply`],
//! so an invalid transition can never be recorded.

use std::fmt;

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum StepState {
    Pending,
    Ready,
    Running,
    Blocked,
    Passed,
    Failed,
    Skipped,
    Cancelled,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Transition {
    /// Dependencies are satisfied.
    MakeReady,
    Start,
    Block,
    Unblock,
    Pass,
    Fail,
    Skip,
    Cancel,
    /// A failed step gets a new attempt. The failed attempt is kept, never overwritten.
    Retry,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Error)]
#[error("cannot {transition:?} a step that is {from}")]
pub struct InvalidTransition {
    pub from: StepState,
    pub transition: Transition,
}

impl StepState {
    pub fn apply(self, transition: Transition) -> Result<StepState, InvalidTransition> {
        use StepState::*;
        use Transition as T;
        let next = match (self, transition) {
            (Pending, T::MakeReady) => Ready,
            (Pending | Ready, T::Skip) => Skipped,
            (Pending | Ready | Running | Blocked, T::Cancel) => Cancelled,
            (Ready, T::Start) => Running,
            (Ready | Running, T::Block) => Blocked,
            (Blocked, T::Unblock) => Ready,
            (Running, T::Pass) => Passed,
            (Running, T::Fail) => Failed,
            (Failed, T::Retry) => Ready,
            _ => {
                return Err(InvalidTransition {
                    from: self,
                    transition,
                });
            }
        };
        Ok(next)
    }

    /// Passed, Skipped and Cancelled are final. Failed is not: it can be retried.
    pub fn is_terminal(self) -> bool {
        matches!(
            self,
            StepState::Passed | StepState::Skipped | StepState::Cancelled
        )
    }
}

impl fmt::Display for StepState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            StepState::Pending => "PENDING",
            StepState::Ready => "READY",
            StepState::Running => "RUNNING",
            StepState::Blocked => "BLOCKED",
            StepState::Passed => "PASSED",
            StepState::Failed => "FAILED",
            StepState::Skipped => "SKIPPED",
            StepState::Cancelled => "CANCELLED",
        };
        f.write_str(s)
    }
}
