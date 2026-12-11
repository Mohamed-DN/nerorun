use std::collections::HashMap;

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
    /// Values of the step's fields given with the outcome.
    #[serde(skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub values: std::collections::BTreeMap<String, String>,
    /// For a `kind: runbook` step: the run started in this attempt.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub child_run: Option<nero_core::RunId>,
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
            values: std::collections::BTreeMap::new(),
            child_run: None,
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

/// A withdrawn right to record: who, why, by whom and when.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Revocation {
    pub device: DeviceId,
    pub reason: String,
    pub by: DeviceId,
    pub at: Timestamp,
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
    /// What was done differently from the runbook, as declared, in order.
    pub deviations: Vec<Deviation>,
    /// Output attached to the step (what its command printed), in order.
    pub outputs: Vec<Output>,
    /// Files attached to the step as evidence, in order.
    pub files: Vec<Attached>,
}

/// A file attached to a step: what the signed history knows of it. The bytes are kept by the
/// workspace under the hash.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Attached {
    pub attempt: u32,
    pub name: String,
    pub size: u64,
    /// BLAKE3 of the bytes, lowercase hex.
    pub hash: String,
    pub by: DeviceId,
    pub at: Timestamp,
}

/// Output attached to a step: text pasted by whoever ran its command.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Output {
    /// The attempt it belongs to.
    pub attempt: u32,
    pub text: String,
    pub by: DeviceId,
    pub at: Timestamp,
}

/// A declared deviation: the step was done differently from the runbook.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Deviation {
    /// The attempt it was declared during.
    pub attempt: u32,
    pub instead: String,
    pub why: String,
    pub by: DeviceId,
    pub at: Timestamp,
}

/// Who closed a finished run, and when.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Closure {
    pub by: DeviceId,
    pub at: Timestamp,
    pub note: Option<String>,
}

impl StepView {
    /// Whether the step was ever started or ended: output and files belong to a step that ran.
    fn has_run(&self) -> bool {
        self.attempts
            .iter()
            .any(|a| a.started_at.is_some() || a.ended_at.is_some())
    }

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

/// What a recorded outcome rests on (ADR 0011). Every level is signed: who recorded it and when is
/// proven, and that the record was not changed since. None of these proves the work happened in
/// the real world; attached files and recorded commands will add levels that come closer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Proof {
    /// Declared only by an AI agent.
    AgentDeclared,
    /// Declared by one person.
    Declared,
    /// Started by one person and ended by another: two people stand behind it.
    Confirmed,
}

/// One line of [`RunState::outline`].
#[derive(Clone, Debug)]
pub struct OutlineEntry<'a> {
    pub step: &'a StepView,
    /// Outline number, for example "2.1".
    pub label: String,
    pub depth: usize,
}

/// A variable's value in a run, with who set it and when.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct VariableValue {
    pub value: String,
    pub by: DeviceId,
    pub at: Timestamp,
}

/// A question or loose end to settle before or during the change.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct OpenPoint {
    /// 1, 2, 3... in the order raised: the runbook's points first.
    pub number: u32,
    pub text: String,
    /// The step it is about, if any.
    pub step: Option<StepId>,
    /// Who raised it during the run, and when; `None` for the runbook's own points.
    pub opened_by: Option<DeviceId>,
    pub opened_at: Option<Timestamp>,
    pub closed: Option<PointClosure>,
}

/// How and by whom an open point was settled.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct PointClosure {
    pub note: String,
    pub by: DeviceId,
    pub at: Timestamp,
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
    /// Participants whose right to record was withdrawn, in order.
    pub revoked: Vec<Revocation>,
    /// Each participant's mailbox encryption key, where one was given.
    pub recipients: std::collections::BTreeMap<DeviceId, String>,
    /// The part files the runbook was joined from, with their BLAKE3 (empty for one file).
    pub parts: Vec<nero_core::parts::PartFile>,
    /// Steps in dependency order.
    pub steps: Vec<StepView>,
    pub cancelled: Option<String>,
    /// How the runbook looks (cover, layout...), for records and views. Changes no rule.
    pub design: Option<nero_core::design::Design>,
    /// Set once the run was closed after its last step (and its final checks) passed.
    pub closed: Option<Closure>,
    /// The runbook's variables, as declared.
    pub variables: Vec<nero_core::VariableDef>,
    /// Values given during the run, by variable name (an empty value was removed: the default
    /// applies again).
    pub variable_values: std::collections::BTreeMap<String, VariableValue>,
    /// The runbook's open points, then those raised during the run.
    pub open_points: Vec<OpenPoint>,
    /// Position of each step in `steps`, and the positions of each group's direct sub-steps.
    /// Built once from the runbook; `steps` never changes order.
    #[serde(skip)]
    index: HashMap<StepId, usize>,
    #[serde(skip)]
    children: HashMap<StepId, Vec<usize>>,
}

impl RunState {
    pub(crate) fn from_created(event: &SignedEvent<RunEvent>) -> Result<Self, RunError> {
        let RunEvent::RunCreated {
            run,
            runbook_hash,
            runbook,
            participants,
            recipient,
            parts,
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
        state.parts.clone_from(parts);
        if let Some(recipient) = recipient {
            check_recipient(recipient).map_err(|e| RunError::Corrupt(e.to_string()))?;
            state.recipients.insert(event.author, recipient.clone());
        }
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
                deviations: Vec::new(),
                outputs: Vec::new(),
                files: Vec::new(),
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
            revoked: Vec::new(),
            recipients: std::collections::BTreeMap::new(),
            parts: Vec::new(),
            steps,
            cancelled: None,
            design: runbook.design.clone(),
            closed: None,
            variables: runbook.variables.clone(),
            variable_values: std::collections::BTreeMap::new(),
            open_points: runbook
                .open_points
                .iter()
                .zip(1..)
                .map(|(text, number)| OpenPoint {
                    number,
                    text: text.trim().to_owned(),
                    step: None,
                    opened_by: None,
                    opened_at: None,
                    closed: None,
                })
                .collect(),
            index: HashMap::new(),
            children: HashMap::new(),
        }
        .indexed()
    }

    fn indexed(mut self) -> Self {
        for (i, s) in self.steps.iter().enumerate() {
            self.index.insert(s.def.id.clone(), i);
            if let Some(p) = &s.def.parent {
                self.children.entry(p.clone()).or_default().push(i);
            }
        }
        self
    }

    pub fn step(&self, id: &StepId) -> Option<&StepView> {
        self.index.get(id).map(|&i| &self.steps[i])
    }

    /// Steps as a tree, in reading order: every group followed by its sub-steps, each with an
    /// outline number ("2", "2.1", "2.1.3") and its depth (0 for top-level steps).
    pub fn outline(&self) -> Vec<OutlineEntry<'_>> {
        fn walk<'a>(
            s: &'a RunState,
            parent: Option<&StepId>,
            prefix: &str,
            depth: usize,
            out: &mut Vec<OutlineEntry<'a>>,
        ) {
            let level = s.steps.iter().filter(|v| v.def.parent.as_ref() == parent);
            for (i, step) in level.enumerate() {
                let label = format!("{prefix}{}", i + 1);
                out.push(OutlineEntry {
                    step,
                    label: label.clone(),
                    depth,
                });
                if step.def.kind == StepKind::Group {
                    walk(s, Some(&step.def.id), &format!("{label}."), depth + 1, out);
                }
            }
        }
        let mut out = Vec::with_capacity(self.steps.len());
        walk(self, None, "", 0, &mut out);
        out
    }

    /// The outline number of one step ("2.1.3"), without building the whole outline.
    pub fn label_of(&self, id: &StepId) -> Option<String> {
        let mut parts = Vec::new();
        let mut current = self.step(id)?;
        loop {
            let parent = current.def.parent.as_ref();
            let index = self
                .steps
                .iter()
                .filter(|s| s.def.parent.as_ref() == parent)
                .position(|s| s.def.id == current.def.id)?;
            parts.push((index + 1).to_string());
            match parent {
                Some(p) => current = self.step(p)?,
                None => break,
            }
        }
        parts.reverse();
        Some(parts.join("."))
    }

    /// Steps that are actually executed (everything but groups).
    pub fn leaves(&self) -> impl Iterator<Item = &StepView> {
        self.steps.iter().filter(|s| s.def.kind != StepKind::Group)
    }

    fn step_mut(&mut self, id: &StepId) -> Result<&mut StepView, RunError> {
        match self.index.get(id) {
            Some(&i) => Ok(&mut self.steps[i]),
            None => Err(RunError::UnknownStep(id.clone())),
        }
    }

    /// Dependencies of `step` that have not passed. Skipped does not count as passed.
    /// Its own dependencies plus those of every group it sits in: a sub-step waits for whatever
    /// its groups wait for.
    pub fn effective_deps(&self, step: &StepView) -> Vec<StepId> {
        let mut deps = step.def.depends_on.clone();
        let mut parent = step.def.parent.clone();
        while let Some(group) = parent.and_then(|p| self.step(&p)) {
            deps.extend(group.def.depends_on.iter().cloned());
            parent = group.def.parent.clone();
        }
        deps
    }

    /// Dependencies of `step` (including inherited ones) that have not passed. Skipped does not
    /// count as passed; a group has passed only when all of its sub-steps have.
    pub fn waiting_on(&self, step: &StepView) -> Vec<StepId> {
        let mut waiting: Vec<StepId> = self
            .effective_deps(step)
            .into_iter()
            .filter(|d| self.step(d).is_none_or(|v| v.state != StepState::Passed))
            .collect();
        // A final check also waits for every other step to be over (passed or skipped).
        if step.def.is_final {
            waiting.extend(
                self.leaves()
                    .filter(|s| {
                        !s.def.is_final
                            && !matches!(s.state, StepState::Passed | StepState::Skipped)
                    })
                    .map(|s| s.def.id.clone()),
            );
        }
        waiting
    }

    /// The steps that keep the run from being closed: every step must have passed or been
    /// skipped, and a final check must have passed.
    pub fn unfinished(&self) -> Vec<StepId> {
        self.leaves()
            .filter(|s| match s.state {
                StepState::Passed => false,
                StepState::Skipped => s.def.is_final,
                _ => true,
            })
            .map(|s| s.def.id.clone())
            .collect()
    }

    fn children_of(&self, group: &StepId) -> impl Iterator<Item = &StepView> {
        self.children
            .get(group)
            .into_iter()
            .flatten()
            .map(|&i| &self.steps[i])
    }

    /// The state of a group, derived from its direct sub-steps (which are derived first).
    fn group_state(&self, group: &StepId) -> StepState {
        let states: Vec<StepState> = self.children_of(group).map(|c| c.state).collect();
        let any = |s: StepState| states.contains(&s);
        if states.iter().all(|s| *s == StepState::Passed) {
            StepState::Passed
        } else if self.cancelled.is_some() {
            StepState::Cancelled
        } else if any(StepState::Failed) {
            StepState::Failed
        } else if any(StepState::Running) {
            StepState::Running
        } else if any(StepState::Skipped) || any(StepState::Blocked) {
            // A skipped sub-step never counts as passed: the group cannot pass on its own.
            StepState::Blocked
        } else if any(StepState::Passed) {
            StepState::Running
        } else if any(StepState::Ready) {
            StepState::Ready
        } else {
            StepState::Pending
        }
    }

    /// Moves every pending step whose dependencies all passed to READY, and re-derives groups.
    /// Repeats until nothing changes, since a group passing can make other steps ready.
    fn promote(&mut self) {
        loop {
            let mut changed = false;
            // Children come after their group in `steps`, so walking backwards derives the
            // innermost groups first.
            for i in (0..self.steps.len()).rev() {
                if self.steps[i].def.kind == StepKind::Group {
                    let next = self.group_state(&self.steps[i].def.id);
                    if self.steps[i].state != next {
                        self.steps[i].state = next;
                        changed = true;
                    }
                }
            }
            if self.cancelled.is_some() {
                return;
            }
            let ready: Vec<StepId> = self
                .steps
                .iter()
                .filter(|s| {
                    s.def.kind != StepKind::Group
                        && s.state == StepState::Pending
                        && self.waiting_on(s).is_empty()
                })
                .map(|s| s.def.id.clone())
                .collect();
            for id in ready {
                if let Ok(step) = self.step_mut(&id) {
                    step.state = StepState::Ready;
                    changed = true;
                }
            }
            if !changed {
                return;
            }
        }
    }

    /// A variable's value now: the one set during the run, or else the runbook's default.
    pub fn variable(&self, name: &str) -> Option<&str> {
        self.variable_values
            .get(name)
            .map(|v| v.value.as_str())
            .or_else(|| {
                self.variables
                    .iter()
                    .find(|v| v.id == name)
                    .and_then(|v| v.default.as_deref())
            })
    }

    /// Who set a variable during the run and when, if anyone did.
    pub fn variable_set(&self, name: &str) -> Option<&VariableValue> {
        self.variable_values.get(name)
    }

    /// How many open points are not closed yet.
    pub fn points_open(&self) -> usize {
        self.open_points
            .iter()
            .filter(|p| p.closed.is_none())
            .count()
    }

    /// The first required variable `step` uses that has no value yet.
    fn missing_variable(&self, step: &StepView) -> Option<String> {
        step.def
            .variables_used()
            .into_iter()
            .find(|name| {
                self.variables.iter().any(|v| v.id == *name && v.required)
                    && self.variable(name).is_none_or(|v| v.trim().is_empty())
            })
            .map(str::to_owned)
    }

    /// Validates a command and returns the event it would record. Writes nothing.
    pub fn decide(&self, actor: DeviceId, command: Command) -> Result<RunEvent, RunError> {
        if self.cancelled.is_some() || self.closed.is_some() {
            return Err(RunError::RunClosed);
        }
        if !self.participants.contains(&actor) {
            return Err(RunError::NotAParticipant(actor));
        }
        if self.is_revoked(actor) {
            return Err(RunError::Revoked(actor));
        }
        if self.agents.contains(&actor) {
            self.check_agent(&command)?;
        }
        let check = |id: &StepId, transition: Transition| -> Result<&StepView, RunError> {
            let step = self
                .step(id)
                .ok_or_else(|| RunError::UnknownStep(id.clone()))?;
            if step.def.kind == StepKind::Group {
                // Groups are never executed; their state follows their sub-steps.
                return Err(RunError::WrongKind {
                    step: id.clone(),
                    kind: StepKind::Group,
                });
            }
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
        // Gates are decided and linked runbooks end with their child run: neither is started or
        // ended by hand.
        let by_hand = |id: &StepId| -> Result<(), RunError> {
            let step = self
                .step(id)
                .ok_or_else(|| RunError::UnknownStep(id.clone()))?;
            if matches!(step.def.kind, StepKind::Gate | StepKind::Runbook) {
                return Err(RunError::WrongKind {
                    step: id.clone(),
                    kind: step.def.kind,
                });
            }
            Ok(())
        };
        let linked = |id: &StepId| -> Result<&StepView, RunError> {
            let step = self
                .step(id)
                .ok_or_else(|| RunError::UnknownStep(id.clone()))?;
            if step.def.kind != StepKind::Runbook {
                return Err(RunError::NotALinkedRunbook(id.clone()));
            }
            Ok(step)
        };

        Ok(match command {
            Command::Start { step } => {
                by_hand(&step)?;
                let view = check(&step, Transition::Start)?;
                if let Some(name) = self.missing_variable(view) {
                    return Err(RunError::VariableMissing { step, name });
                }
                RunEvent::StepStarted {
                    attempt: view.current_attempt(),
                    step,
                }
            }
            Command::Pass { step, note, values } => {
                by_hand(&step)?;
                let view = check(&step, Transition::Pass)?;
                check_values(view, &values, true)?;
                RunEvent::StepPassed {
                    attempt: view.current_attempt(),
                    step,
                    note,
                    values,
                }
            }
            Command::Fail { step, note, values } => {
                by_hand(&step)?;
                let view = check(&step, Transition::Fail)?;
                check_values(view, &values, false)?;
                RunEvent::StepFailed {
                    attempt: view.current_attempt(),
                    step,
                    note,
                    values,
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
            Command::StartChild { step, run } => {
                linked(&step)?;
                let view = check(&step, Transition::Start)?;
                RunEvent::ChildStarted {
                    attempt: view.current_attempt(),
                    step,
                    run,
                }
            }
            Command::EndChild { step, run, passed } => {
                let view = linked(&step)?;
                if view.attempts.last().and_then(|a| a.child_run) != Some(run) {
                    return Err(RunError::NotTheChildRun { step, run });
                }
                let view = check(
                    &step,
                    if passed {
                        Transition::Pass
                    } else {
                        Transition::Fail
                    },
                )?;
                RunEvent::ChildEnded {
                    attempt: view.current_attempt(),
                    step,
                    run,
                    passed,
                }
            }
            Command::SetVariable { name, value } => {
                if !self.variables.iter().any(|v| v.id == name) {
                    return Err(RunError::UnknownVariable(name));
                }
                if value.len() > nero_core::runbook::MAX_FIELD_VALUE {
                    return Err(RunError::BadField {
                        step: StepId::from("-"),
                        field: name,
                        reason: format!(
                            "longer than {} bytes",
                            nero_core::runbook::MAX_FIELD_VALUE
                        ),
                    });
                }
                RunEvent::VariableSet {
                    name,
                    value: value.trim().to_owned(),
                }
            }
            Command::Note { step, text } => {
                if let Some(id) = &step {
                    self.step(id)
                        .ok_or_else(|| RunError::UnknownStep(id.clone()))?;
                }
                RunEvent::NoteAdded { step, text }
            }
            Command::OpenPoint { text, step } => {
                if let Some(id) = &step {
                    self.step(id)
                        .ok_or_else(|| RunError::UnknownStep(id.clone()))?;
                }
                let text = text.trim().to_owned();
                if text.is_empty() {
                    return Err(RunError::EmptyPoint);
                }
                let number = self.open_points.last().map_or(1, |p| p.number + 1);
                RunEvent::PointOpened { number, text, step }
            }
            Command::ClosePoint { number, note } => {
                let point = self
                    .open_points
                    .iter()
                    .find(|p| p.number == number)
                    .ok_or(RunError::UnknownPoint(number))?;
                if point.closed.is_some() {
                    return Err(RunError::PointAlreadyClosed(number));
                }
                RunEvent::PointClosed {
                    number,
                    note: note.trim().to_owned(),
                }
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
            Command::Deviate { step, instead, why } => {
                let view = self
                    .step(&step)
                    .ok_or_else(|| RunError::UnknownStep(step.clone()))?;
                let (instead, why) = (instead.trim().to_owned(), why.trim().to_owned());
                if instead.is_empty() || why.is_empty() {
                    return Err(RunError::EmptyDeviation);
                }
                RunEvent::DeviationDeclared {
                    attempt: view.current_attempt(),
                    step,
                    instead,
                    why,
                }
            }
            Command::AttachOutput { step, text } => {
                let view = self
                    .step(&step)
                    .ok_or_else(|| RunError::UnknownStep(step.clone()))?;
                if !view.has_run() {
                    return Err(RunError::OutputBeforeStart(step));
                }
                let text = text.trim_end().trim_start_matches(['\n', '\r']).to_owned();
                if text.trim().is_empty() {
                    return Err(RunError::EmptyOutput);
                }
                if text.len() > crate::MAX_OUTPUT {
                    return Err(RunError::OutputTooLarge {
                        max: crate::MAX_OUTPUT,
                    });
                }
                RunEvent::OutputAttached {
                    attempt: view.current_attempt(),
                    step,
                    text,
                }
            }
            Command::AttachFile {
                step,
                name,
                size,
                hash,
            } => {
                let view = self
                    .step(&step)
                    .ok_or_else(|| RunError::UnknownStep(step.clone()))?;
                if !view.has_run() {
                    return Err(RunError::OutputBeforeStart(step));
                }
                let name = name.trim().to_owned();
                if name.is_empty()
                    || name.contains(['/', '\\', '\0'])
                    || name == "."
                    || name == ".."
                {
                    return Err(RunError::BadFile(format!(
                        "`{name}` is not a file name (no folders)"
                    )));
                }
                if hash.len() != 64
                    || !hash
                        .bytes()
                        .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
                {
                    return Err(RunError::BadFile(
                        "the hash is not 64 lowercase hex digits".into(),
                    ));
                }
                RunEvent::FileAttached {
                    attempt: view.current_attempt(),
                    step,
                    name,
                    size,
                    hash,
                }
            }
            Command::Close { note } => {
                let waiting_on = self.unfinished();
                if !waiting_on.is_empty() {
                    return Err(RunError::NotFinished { waiting_on });
                }
                RunEvent::RunClosed {
                    note: note.map(|n| n.trim().to_owned()).filter(|n| !n.is_empty()),
                }
            }
            Command::AddParticipant {
                device,
                role,
                recipient,
            } => {
                if let Some(recipient) = &recipient {
                    check_recipient(recipient)?;
                }
                if actor != self.created_by {
                    return Err(RunError::OnlyCreatorInvites);
                }
                if self.is_revoked(device) {
                    return Err(RunError::Revoked(device));
                }
                RunEvent::ParticipantAdded {
                    device,
                    role,
                    recipient,
                }
            }
            Command::RevokeParticipant { device, reason } => {
                if actor != self.created_by {
                    return Err(RunError::OnlyCreatorRevokes);
                }
                let cannot = |why: &str| RunError::CannotRevoke {
                    device,
                    reason: why.to_owned(),
                };
                if device == self.created_by {
                    return Err(cannot("the creator cannot revoke itself"));
                }
                if !self.participants.contains(&device) {
                    return Err(cannot("it is not a participant"));
                }
                if self.is_revoked(device) {
                    return Err(cannot("it is already revoked"));
                }
                if reason.trim().is_empty() {
                    return Err(cannot("a reason is required"));
                }
                RunEvent::ParticipantRevoked { device, reason }
            }
        })
    }

    /// The encryption keys of every participant still allowed to record, or the participants that
    /// have none (the run is then sent unencrypted). A revoked device is never a recipient.
    pub fn mailbox_recipients(&self) -> Result<Vec<String>, Vec<DeviceId>> {
        let current = self.participants.iter().filter(|d| !self.is_revoked(**d));
        let (have, missing): (Vec<_>, Vec<_>) =
            current.partition(|d| self.recipients.contains_key(*d));
        if missing.is_empty() {
            Ok(have.iter().map(|d| self.recipients[*d].clone()).collect())
        } else {
            Err(missing.into_iter().copied().collect())
        }
    }

    /// What the outcome of `step` rests on, or `None` while it has no outcome (pending, ready,
    /// running, waiting for a check). A skipped step is declared by whoever skipped it.
    pub fn proof(&self, step: &StepView) -> Option<Proof> {
        let is_agent = |d: &DeviceId| self.agents.contains(d);
        match step.state {
            StepState::Passed | StepState::Failed => {
                let attempt = step.attempts.last()?;
                let ended = attempt.ended_by?;
                if is_agent(&ended) {
                    return Some(Proof::AgentDeclared);
                }
                match attempt.started_by {
                    Some(started) if started != ended && !is_agent(&started) => {
                        Some(Proof::Confirmed)
                    }
                    _ => Some(Proof::Declared),
                }
            }
            StepState::Skipped => Some(Proof::Declared),
            _ => None,
        }
    }

    /// Whether the device's right to record in this run was withdrawn.
    pub fn is_revoked(&self, device: DeviceId) -> bool {
        self.revoked.iter().any(|r| r.device == device)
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
            | Command::Deviate { step, .. }
            | Command::AttachOutput { step, .. }
            | Command::AttachFile { step, .. }
            | Command::Retry { step } => match self.step(step) {
                Some(view) if view.def.agent => Ok(()),
                Some(_) => deny(&format!(
                    "execute step `{step}`: it is not marked for agents"
                )),
                None => Err(RunError::UnknownStep(step.clone())),
            },
            Command::Note { .. } | Command::OpenPoint { .. } => Ok(()),
            Command::StartChild { .. } | Command::EndChild { .. } => deny("run linked runbooks"),
            Command::SetVariable { .. } => deny("set variables"),
            Command::ClosePoint { .. } => deny("close open points"),
            Command::Gate { .. } => deny("decide gates"),
            Command::Skip { .. } => deny("skip steps"),
            Command::Cancel { .. } => deny("cancel runs"),
            Command::Close { .. } => deny("close runs"),
            Command::AddParticipant { .. } => deny("add participants"),
            Command::RevokeParticipant { .. } => deny("revoke participants"),
        }
    }

    /// All steps `step` depends on, directly or transitively: inherited dependencies of its
    /// groups included, and for a group it depends on, every sub-step inside it.
    fn upstream_of(&self, step: &StepView) -> Vec<StepId> {
        let mut seen: Vec<StepId> = Vec::new();
        let mut stack: Vec<StepId> = self.effective_deps(step);
        while let Some(id) = stack.pop() {
            if seen.contains(&id) {
                continue;
            }
            if let Some(dep) = self.step(&id) {
                stack.extend(self.effective_deps(dep));
                stack.extend(self.children_of(&id).map(|c| c.def.id.clone()));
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
            RunEvent::StepPassed {
                step, note, values, ..
            }
            | RunEvent::StepFailed {
                step, note, values, ..
            } => {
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
                    a.values.clone_from(values);
                }
            }
            RunEvent::ChildStarted { step, run, .. } => {
                let s = self.step_mut(step)?;
                transition(s, Transition::Start)?;
                s.needs_verification = false;
                if let Some(a) = s.attempts.last_mut() {
                    a.started_at = Some(at);
                    a.started_by = Some(by);
                    a.child_run = Some(*run);
                }
            }
            RunEvent::ChildEnded { step, passed, .. } => {
                let s = self.step_mut(step)?;
                transition(
                    s,
                    if *passed {
                        Transition::Pass
                    } else {
                        Transition::Fail
                    },
                )?;
                if let Some(a) = s.attempts.last_mut() {
                    a.ended_at = Some(at);
                    a.ended_by = Some(by);
                    a.outcome = Some(s.state);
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
            RunEvent::PointOpened { number, text, step } => {
                self.open_points.push(OpenPoint {
                    number: *number,
                    text: text.clone(),
                    step: step.clone(),
                    opened_by: Some(by),
                    opened_at: Some(at),
                    closed: None,
                });
            }
            RunEvent::DeviationDeclared {
                step,
                attempt,
                instead,
                why,
            } => {
                let deviation = Deviation {
                    attempt: *attempt,
                    instead: instead.clone(),
                    why: why.clone(),
                    by,
                    at,
                };
                self.step_mut(step)?.deviations.push(deviation);
            }
            RunEvent::FileAttached {
                step,
                attempt,
                name,
                size,
                hash,
            } => {
                let file = Attached {
                    attempt: *attempt,
                    name: name.clone(),
                    size: *size,
                    hash: hash.clone(),
                    by,
                    at,
                };
                self.step_mut(step)?.files.push(file);
            }
            RunEvent::OutputAttached {
                step,
                attempt,
                text,
            } => {
                let output = Output {
                    attempt: *attempt,
                    text: text.clone(),
                    by,
                    at,
                };
                self.step_mut(step)?.outputs.push(output);
            }
            RunEvent::RunClosed { note } => {
                self.closed = Some(Closure {
                    by,
                    at,
                    note: note.clone(),
                });
            }
            RunEvent::PointClosed { number, note } => {
                let point = self
                    .open_points
                    .iter_mut()
                    .find(|p| p.number == *number)
                    .ok_or(RunError::UnknownPoint(*number))?;
                point.closed = Some(PointClosure {
                    note: note.clone(),
                    by,
                    at,
                });
            }
            RunEvent::VariableSet { name, value } => {
                if value.is_empty() {
                    self.variable_values.remove(name);
                } else {
                    self.variable_values.insert(
                        name.clone(),
                        VariableValue {
                            value: value.clone(),
                            by,
                            at,
                        },
                    );
                }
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
                self.promote(); // re-derives the groups
                return Ok(());
            }
            RunEvent::ParticipantAdded {
                device,
                role,
                recipient,
            } => {
                if let Some(recipient) = recipient {
                    self.recipients.insert(*device, recipient.clone());
                }
                if !self.participants.contains(device) {
                    self.participants.push(*device);
                    if *role == Role::Agent {
                        self.agents.push(*device);
                    }
                }
            }
            RunEvent::ParticipantRevoked { device, reason } => {
                self.revoked.push(Revocation {
                    device: *device,
                    reason: reason.clone(),
                    by: event.author,
                    at: event.at,
                });
            }
        }
        self.promote();
        Ok(())
    }

    /// Called after replaying a stored history: anything still running was in progress when the
    /// history was last written, so its outcome must be confirmed by a person.
    pub(crate) fn mark_unverified_running(&mut self) {
        for s in &mut self.steps {
            if s.state == StepState::Running && s.def.kind != StepKind::Group {
                s.needs_verification = true;
            }
        }
    }
}

/// The longest mailbox encryption key accepted. A hybrid ML-KEM-768 + X25519 key is about 2 KB.
const MAX_RECIPIENT: usize = 4096;

/// A mailbox encryption key: age's hybrid post-quantum recipient (`age1pq1...`, bech32).
/// Checked here by shape only; the mailbox parses it fully before encrypting.
fn check_recipient(recipient: &str) -> Result<(), RunError> {
    let bad = |why: &str| RunError::BadRecipient(why.to_owned());
    if !recipient.starts_with("age1pq1") {
        return Err(bad("it must start with age1pq1 (from `nero whoami`)"));
    }
    if recipient.len() > MAX_RECIPIENT {
        return Err(bad("it is too long"));
    }
    if !recipient
        .bytes()
        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
    {
        return Err(bad("it may hold only lowercase letters and digits"));
    }
    Ok(())
}

/// Checks the values given with an outcome against the step's field definitions.
fn check_values(
    view: &StepView,
    values: &std::collections::BTreeMap<String, String>,
    passing: bool,
) -> Result<(), RunError> {
    view.def
        .check_values(values, passing)
        .map_err(|(field, reason)| {
            if passing && !values.contains_key(&field) {
                RunError::FieldMissing {
                    step: view.def.id.clone(),
                    field,
                }
            } else {
                RunError::BadField {
                    step: view.def.id.clone(),
                    field,
                    reason,
                }
            }
        })
}
