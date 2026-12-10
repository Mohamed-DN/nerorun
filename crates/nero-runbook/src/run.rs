use jiff::Timestamp;
use nero_core::{RunId, Runbook};
use nero_log::{DeviceKey, EventLog, SignedEvent};

use crate::error::RunError;
use crate::event::{Command, RunEvent};
use crate::state::RunState;

/// One execution of a runbook revision: its signed log and the state derived from it.
#[derive(Debug)]
pub struct Run {
    log: EventLog<RunEvent>,
    state: RunState,
}

impl Run {
    /// Starts a new run. The full runbook and its hash are recorded in the first event, so the run
    /// proves which revision it executed even if the file changes later.
    pub fn create(key: &DeviceKey, runbook: Runbook, at: Timestamp) -> Self {
        let mut log = EventLog::new();
        let event = log.append(
            key,
            RunEvent::RunCreated {
                run: RunId::new(),
                runbook_hash: runbook.content_hash().to_hex().to_string(),
                runbook,
                participants: vec![key.device_id()],
            },
            at,
        );
        let state = RunState::from_created(event).expect("a freshly created run is valid");
        Self { log, state }
    }

    /// Reopens a run from stored events: verifies the chain, then replays it.
    pub fn open(events: Vec<SignedEvent<RunEvent>>) -> Result<Self, RunError> {
        let log = EventLog::from_events(events)?;
        let (first, rest) = log.events().split_first().ok_or(RunError::NotARun)?;
        let mut state = RunState::from_created(first)?;
        for event in rest {
            // The signatures only prove who wrote each event. Re-deciding it from the state before
            // it proves the event also follows the rules: forged approvals, gates passed without
            // a decision, writes after cancellation or by strangers do not open.
            let invalid = |reason: String| RunError::InvalidHistory {
                seq: event.seq,
                reason,
            };
            let command = event
                .payload
                .as_command()
                .ok_or_else(|| invalid("the run is created twice".into()))?;
            let expected = state
                .decide(event.author, command)
                .map_err(|e| invalid(e.to_string()))?;
            if expected != event.payload {
                return Err(invalid(format!(
                    "recorded {:?}, the rules give {expected:?}",
                    event.payload
                )));
            }
            state.apply(event)?;
        }
        state.mark_unverified_running();
        Ok(Self { log, state })
    }

    /// Validates `command`; if accepted, signs and appends the event and updates the state.
    /// A rejected command leaves the run untouched.
    pub fn execute(
        &mut self,
        key: &DeviceKey,
        command: Command,
        at: Timestamp,
    ) -> Result<&SignedEvent<RunEvent>, RunError> {
        let payload = self.state.decide(key.device_id(), command)?;
        // Sign the event, apply it to a copy of the state, and only then commit both, so that the
        // log and the state can never disagree. The log itself is never copied.
        let event = self.log.seal(key, payload, at);
        let mut state = self.state.clone();
        state.apply(&event)?;
        let event = self.log.push(event)?;
        self.state = state;
        Ok(event)
    }

    pub fn state(&self) -> &RunState {
        &self.state
    }

    pub fn events(&self) -> &[SignedEvent<RunEvent>] {
        self.log.events()
    }

    pub fn id(&self) -> RunId {
        self.state.run
    }
}
