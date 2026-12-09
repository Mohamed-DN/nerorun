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
        // Apply to copies first so that the log and the state can never disagree.
        let mut log = self.log.clone();
        let mut state = self.state.clone();
        state.apply(log.append(key, payload, at))?;
        self.log = log;
        self.state = state;
        Ok(self.log.events().last().expect("just appended"))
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
