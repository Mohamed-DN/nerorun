use jiff::Timestamp;
use nero_core::{DeviceId, RunId, Runbook, StepDef, StepId, StepKind, StepState, Transition};
use nero_log::SignedEvent;
use serde::Serialize;

use crate::error::RunError;
use crate::event::{Command, Decision, Role, RunEvent};

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Attempt {
    pub number: u32,
    pub started_at: Option<Timestamp>,
    pub started_by: Option<DeviceId>,
    pub ended_at: Option<Timestamp>,
    pub ended_by: Option<DeviceId>,
    pub outcome: Option<StepState>,
    pub note: Option<String>,
    /// Set on gate attempts: the decision taken in this attempt.
    pub gate: Option<GateRecord>,
}

impl Attempt {
    fn new(number: u32) -> Self {
        Self {
            number,
            started_at: None,
            started_by: None,
            ended_at: None,
            ended_by: None,
            outcome: None,
            note: None,
            gate: None,
        }
    }

    pub fn duration_seconds(&self) -> Option<i64> {
        Some(self.ended_at?.as_second() - self.started_at?.as_second())
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Note {
    pub at: Timestamp,
    pub author: DeviceId,
    pub text: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct GateRecord {
    pub decision: Decision,
    pub rationale: String,
    pub by: DeviceId,
    pub at: Timestamp,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct StepView {
    pub def: StepDef,
    pub state: StepState,
    pub attempts: Vec<Attempt>,
    /// The step was running when the history was reopened: its real outcome is unknown until a
    /// person checks and records it. Never resolved automatically.
    pub needs_verification: bool,
    pub notes: Vec<Note>,
    pub gate: Option<GateRecord>,
    pub skip_reason: Option<String>,
}

impl StepView {
    fn current_attempt(&self) -> u32 {
        self.attempts.last().map_or(1, |a| a.number)
    }

    fn executors(&self) -> impl Iterator<Item = DeviceId> + '_ {
        self.attempts
            .iter()
            .flat_map(|a| [a.started_by, a.ended_by])
            .flatten()
    }
}

/// The derived state of one run. Rebuilt from events; never stored.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct RunState {
    pub run: RunId,
    pub title: String,
    pub runbook_id: nero_core::RunbookId,
    pub revision: u32,
    pub runbook_hash: String,
    pub created_at: Timestamp,
    pub created_by: DeviceId,
    /// Devices allowed to write to this run; the creator first.
    pub participants: Vec<DeviceId>,
    /// The subset of participants that are AI agents.
    pub agents: Vec<DeviceId>,
    /// Steps in dependency order.
    pub steps: Vec<StepView>,
    pub cancelled: Option<String>,
}

impl RunState {
    pub(crate) fn from_created(event: &SignedEvent<RunEvent>) -> Result<Self, RunError> {
        let RunEvent::RunCreated {
            run,
            runbook_hash,
            runbook,
            participants,
        } = &event.payload
        else {
            return Err(RunError::NotARun);
        };
        runbook
            .validate()
            .map_err(|e| RunError::Corrupt(e.to_string()))?;
        if runbook.content_hash().to_hex().as_str() != runbook_hash {
            return Err(RunError::RunbookHashMismatch);
        }
        if participants.first() != Some(&event.author) {
            return Err(RunError::Corrupt(
                "the run creator must be its first participant".into(),
            ));
        }
        let mut state = Self::new(*run, runbook, runbook_hash.clone(), event.at, event.author);
        state.participants.clone_from(participants);
        state.promote();
        Ok(state)
    }

    fn new(
        run: RunId,
        runbook: &Runbook,
        runbook_hash: String,
        created_at: Timestamp,
        created_by: DeviceId,
    ) -> Self {
        let steps = runbook
            .topological_order()
            .into_iter()
            .map(|def| StepView {
                def: def.clone(),
                state: StepState::Pending,
                attempts: vec![Attempt::new(1)],
                needs_verification: false,
                notes: Vec::new(),
                gate: None,
                skip_reason: None,
            })
            .collect();
        Self {
            run,
            title: runbook.title.clone(),
            runbook_id: runbook.id,
            revision: runbook.revision,
            runbook_hash,
            created_at,
            created_by,
            participants: vec![created_by],
            agents: Vec::new(),
            steps,
            cancelled: None,
        }
    }

    pub fn step(&self, id: &StepId) -> Option<&StepView> {
        self.steps.iter().find(|s| &s.def.id == id)
    }

    fn step_mut(&mut self, id: &StepId) -> Result<&mut StepView, RunError> {
        self.steps
            .iter_mut()
            .find(|s| &s.def.id == id)
            .ok_or_else(|| RunError::UnknownStep(id.clone()))
    }

    /// Dependencies of `step` that have not passed. Skipped does not count as passed.
    fn waiting_on(&self, step: &StepView) -> Vec<StepId> {
        step.def
            .depends_on
            .iter()
            .filter(|d| self.step(d).is_none_or(|v| v.state != StepState::Passed))
            .cloned()
            .collect()
    }

    /// Moves every pending step whose dependencies all passed to READY.
    fn promote(&mut self) {
        let ready: Vec<StepId> = self
            .steps
            .iter()
            .filter(|s| s.state == StepState::Pending && self.waiting_on(s).is_empty())
            .map(|s| s.def.id.clone())
            .collect();
        for id in ready {
            if let Ok(step) = self.step_mut(&id) {
                step.state = StepState::Ready;
            }
        }
    }

    /// Validates a command and returns the event it would record. Writes nothing.
    pub fn decide(&self, actor: DeviceId, command: Command) -> Result<RunEvent, RunError> {
        if self.cancelled.is_some() {
            return Err(RunError::RunClosed);
        }
        if !self.participants.contains(&actor) {
            return Err(RunError::NotAParticipant(actor));
        }
        if self.agents.contains(&actor) {
            self.check_agent(&command)?;
        }
        let check = |id: &StepId, transition: Transition| -> Result<&StepView, RunError> {
            let step = self
                .step(id)
                .ok_or_else(|| RunError::UnknownStep(id.clone()))?;
            if step.state == StepState::Pending && matches!(transition, Transition::Start) {
                return Err(RunError::DependenciesNotMet {
                    step: id.clone(),
                    waiting_on: self.waiting_on(step),
                });
            }
            step.state
                .apply(transition)
                .map_err(|source| RunError::InvalidTransition {
                    step: id.clone(),
                    source,
                })?;
            Ok(step)
        };
        let not_gate = |step: &StepView| -> Result<(), RunError> {
            if step.def.kind == StepKind::Gate {
                return Err(RunError::WrongKind {
                    step: step.def.id.clone(),
                    kind: StepKind::Gate,
                });
            }
            Ok(())
        };

        Ok(match command {
            Command::Start { step } => {
                let view = self
                    .step(&step)
                    .ok_or_else(|| RunError::UnknownStep(step.clone()))?;
                not_gate(view)?;
                let view = check(&step, Transition::Start)?;
                RunEvent::StepStarted {
                    attempt: view.current_attempt(),
                    step,
                }
            }
            Command::Pass { step, note } => {
                let view = check(&step, Transition::Pass)?;
                RunEvent::StepPassed {
                    attempt: view.current_attempt(),
                    step,
                    note,
                }
            }
            Command::Fail { step, note } => {
                let view = check(&step, Transition::Fail)?;
                RunEvent::StepFailed {
                    attempt: view.current_attempt(),
                    step,
                    note,
                }
            }
            Command::Skip { step, reason } => {
                check(&step, Transition::Skip)?;
                RunEvent::StepSkipped { step, reason }
            }
            Command::Retry { step } => {
                let view = check(&step, Transition::Retry)?;
                RunEvent::StepRetried {
                    attempt: view.current_attempt() + 1,
                    step,
                }
            }
            Command::Note { step, text } => {
                if let Some(id) = &step {
                    self.step(id)
                        .ok_or_else(|| RunError::UnknownStep(id.clone()))?;
                }
                RunEvent::NoteAdded { step, text }
            }
            Command::Gate {
                step,
                decision,
                rationale,
            } => {
                let view = self
                    .step(&step)
                    .ok_or_else(|| RunError::UnknownStep(step.clone()))?;
                if view.def.kind != StepKind::Gate {
                    return Err(RunError::WrongKind {
                        step,
                        kind: view.def.kind,
                    });
                }
                if view.state == StepState::Pending {
                    return Err(RunError::DependenciesNotMet {
                        waiting_on: self.waiting_on(view),
                        step,
                    });
                }
                // A decision goes through RUNNING to its outcome; both moves must be legal.
                check(&step, Transition::Start)?;
                if view.def.distinct_approver {
                    // Every step upstream of the gate, not only its direct dependencies.
                    let executed_by_actor = self
                        .upstream_of(view)
                        .into_iter()
                        .filter_map(|d| self.step(&d))
                        .any(|dep| dep.executors().any(|e| e == actor));
                    if executed_by_actor {
                        return Err(RunError::ApproverIsExecutor { step });
                    }
                }
                RunEvent::GateDecided {
                    step,
                    decision,
                    rationale,
                }
            }
            Command::Cancel { reason } => RunEvent::RunCancelled { reason },
            Command::AddParticipant { device, role } => {
                if actor != self.created_by {
                    return Err(RunError::OnlyCreatorInvites);
                }
                RunEvent::ParticipantAdded { device, role }
            }
        })
    }

    /// The role of a device in this run, if it is a participant.
    pub fn role_of(&self, device: DeviceId) -> Option<Role> {
        if self.agents.contains(&device) {
            Some(Role::Agent)
        } else if self.participants.contains(&device) {
            Some(Role::Operator)
        } else {
            None
        }
    }

    /// What an AI agent may do: execute steps marked for agents, and add notes. Nothing else.
    fn check_agent(&self, command: &Command) -> Result<(), RunError> {
        let deny = |action: &str| {
            Err(RunError::AgentNotAllowed {
                action: action.to_owned(),
            })
        };
        match command {
            Command::Start { step }
            | Command::Pass { step, .. }
            | Command::Fail { step, .. }
            | Command::Retry { step } => match self.step(step) {
                Some(view) if view.def.agent => Ok(()),
                Some(_) => deny(&format!(
                    "execute step `{step}`: it is not marked for agents"
                )),
                None => Err(RunError::UnknownStep(step.clone())),
            },
            Command::Note { .. } => Ok(()),
            Command::Gate { .. } => deny("decide gates"),
            Command::Skip { .. } => deny("skip steps"),
            Command::Cancel { .. } => deny("cancel runs"),
            Command::AddParticipant { .. } => deny("add participants"),
        }
    }

    /// All steps `step` depends on, directly or transitively.
    fn upstream_of(&self, step: &StepView) -> Vec<StepId> {
        let mut seen: Vec<StepId> = Vec::new();
        let mut stack: Vec<StepId> = step.def.depends_on.clone();
        while let Some(id) = stack.pop() {
            if seen.contains(&id) {
                continue;
            }
            if let Some(dep) = self.step(&id) {
                stack.extend(dep.def.depends_on.iter().cloned());
            }
            seen.push(id);
        }
        seen
    }

    /// Applies a recorded event. Used both live and during replay.
    pub(crate) fn apply(&mut self, event: &SignedEvent<RunEvent>) -> Result<(), RunError> {
        let (at, by) = (event.at, event.author);
        let transition = |step: &mut StepView, t: Transition| -> Result<(), RunError> {
            step.state = step
                .state
                .apply(t)
                .map_err(|source| RunError::InvalidTransition {
                    step: step.def.id.clone(),
                    source,
                })?;
            Ok(())
        };
        match &event.payload {
            RunEvent::RunCreated { .. } => {
                return Err(RunError::Corrupt("run created twice".into()));
            }
            RunEvent::StepStarted { step, .. } => {
                let s = self.step_mut(step)?;
                transition(s, Transition::Start)?;
                s.needs_verification = false;
                if let Some(a) = s.attempts.last_mut() {
                    a.started_at = Some(at);
                    a.started_by = Some(by);
                }
            }
            RunEvent::StepPassed { step, note, .. } | RunEvent::StepFailed { step, note, .. } => {
                let passed = matches!(event.payload, RunEvent::StepPassed { .. });
                let s = self.step_mut(step)?;
                transition(
                    s,
                    if passed {
                        Transition::Pass
                    } else {
                        Transition::Fail
                    },
                )?;
                s.needs_verification = false;
                if let Some(a) = s.attempts.last_mut() {
                    a.ended_at = Some(at);
                    a.ended_by = Some(by);
                    a.outcome = Some(s.state);
                    a.note.clone_from(note);
                }
            }
            RunEvent::StepSkipped { step, reason } => {
                let s = self.step_mut(step)?;
                transition(s, Transition::Skip)?;
                s.skip_reason = Some(reason.clone());
            }
            RunEvent::StepRetried { step, attempt } => {
                let s = self.step_mut(step)?;
                transition(s, Transition::Retry)?;
                s.attempts.push(Attempt::new(*attempt));
            }
            RunEvent::NoteAdded { step, text } => {
                // Run-level notes (no step) live in the log and the evidence pack only.
                if let Some(id) = step {
                    let note = Note {
                        at,
                        author: by,
                        text: text.clone(),
                    };
                    self.step_mut(id)?.notes.push(note);
                }
            }
            RunEvent::GateDecided {
                step,
                decision,
                rationale,
            } => {
                let s = self.step_mut(step)?;
                transition(s, Transition::Start)?;
                let outcome = match decision {
                    Decision::Go => Transition::Pass,
                    Decision::NoGo => Transition::Fail,
                };
                transition(s, outcome)?;
                let record = GateRecord {
                    decision: *decision,
                    rationale: rationale.clone(),
                    by,
                    at,
                };
                s.gate = Some(record.clone());
                if let Some(a) = s.attempts.last_mut() {
                    a.started_at = Some(at);
                    a.started_by = Some(by);
                    a.ended_at = Some(at);
                    a.ended_by = Some(by);
                    a.outcome = Some(s.state);
                    a.note = Some(rationale.clone());
                    a.gate = Some(record);
                }
            }
            RunEvent::RunCancelled { reason } => {
                self.cancelled = Some(reason.clone());
                // Every step that could still move is closed. A step that was running keeps
                // its open attempt: what it did in the real world is in the notes, not guessed.
                for s in &mut self.steps {
                    if let Ok(next) = s.state.apply(Transition::Cancel) {
                        s.state = next;
                        s.needs_verification = false;
                    }
                }
                return Ok(());
            }
            RunEvent::ParticipantAdded { device, role } => {
                if !self.participants.contains(device) {
                    self.participants.push(*device);
                    if *role == Role::Agent {
                        self.agents.push(*device);
                    }
                }
            }
        }
        self.promote();
        Ok(())
    }

    /// Called after replaying a stored history: anything still running was in progress when the
    /// history was last written, so its outcome must be confirmed by a person.
    pub(crate) fn mark_unverified_running(&mut self) {
        for s in &mut self.steps {
            if s.state == StepState::Running {
                s.needs_verification = true;
            }
        }
    }
}
