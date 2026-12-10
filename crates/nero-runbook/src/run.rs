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
        Self::create_with_recipient(key, runbook, None, at)
    }

    /// [`Run::create`], recording the creator's mailbox encryption key (see `nero_sync`).
    pub fn create_with_recipient(
        key: &DeviceKey,
        runbook: Runbook,
        recipient: Option<String>,
        at: Timestamp,
    ) -> Self {
        Self::create_with_parts(key, runbook, recipient, Vec::new(), at)
    }

    /// A new run that also records the part files its runbook was joined from.
    pub fn create_with_parts(
        key: &DeviceKey,
        runbook: Runbook,
        recipient: Option<String>,
        parts: Vec<nero_core::parts::PartFile>,
        at: Timestamp,
    ) -> Self {
        let mut log = EventLog::new();
        let event = log.append(
            key,
            RunEvent::RunCreated {
                run: RunId::new(),
                runbook_hash: runbook.content_hash().to_hex().to_string(),
                runbook,
                participants: vec![key.device_id()],
                recipient,
                parts,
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
        let mut replay = Replay::start(first)?;
        for event in rest {
            replay.accept(event)?;
        }
        let mut state = replay.into_state();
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
        // Nothing secret may reach a signature: the log is kept and synced for ever.
        let payload = self.state.decide(key.device_id(), command.redacted())?;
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
/// Rebuilds a run one event at a time, re-deciding each event from the state before it.
///
/// [`Run::open`] uses it for a whole stored history; sync uses it to walk branches of a forked
/// history and find out how far each one follows the rules. It checks links and rules; the
/// signatures and hashes are checked by the caller (`nero_log::verify` or `check_event`).
#[derive(Clone, Debug)]
pub struct Replay {
    state: RunState,
    last_seq: u64,
    last_hash: String,
    /// Every event of a history has the creation event's format.
    format: u8,
}

impl Replay {
    /// Starts from the `RunCreated` event.
    pub fn start(first: &SignedEvent<RunEvent>) -> Result<Self, RunError> {
        if first.seq != 1 || first.prev.is_some() {
            return Err(RunError::NotARun);
        }
        Ok(Self {
            state: RunState::from_created(first)?,
            last_seq: 1,
            last_hash: first.hash.clone(),
            format: first.format,
        })
    }

    /// Accepts `event` if it continues the history and is exactly what the rules give for its
    /// author's command at this point.
    pub fn accept(&mut self, event: &SignedEvent<RunEvent>) -> Result<(), RunError> {
        let invalid = |reason: String| RunError::InvalidHistory {
            seq: event.seq,
            reason,
        };
        if event.seq != self.last_seq + 1 || event.prev.as_deref() != Some(self.last_hash.as_str())
        {
            return Err(invalid("does not continue the history".into()));
        }
        if event.format != self.format {
            return Err(invalid(format!(
                "format {} in a history of format {}",
                event.format, self.format
            )));
        }
        // The signatures only prove who wrote each event. Re-deciding it from the state before
        // it proves the event also follows the rules: forged approvals, gates passed without
        // a decision, writes after cancellation or by strangers do not open.
        let command = event
            .payload
            .as_command()
            .ok_or_else(|| invalid("the run is created twice".into()))?;
        let expected = self
            .state
            .decide(event.author, command)
            .map_err(|e| invalid(e.to_string()))?;
        if expected != event.payload {
            return Err(invalid(format!(
                "recorded {:?}, the rules give {expected:?}",
                event.payload
            )));
        }
        self.state.apply(event)?;
        self.last_seq = event.seq;
        self.last_hash.clone_from(&event.hash);
        Ok(())
    }

    pub fn state(&self) -> &RunState {
        &self.state
    }

    pub fn into_state(self) -> RunState {
        self.state
    }
}
