//! Everything the run cockpit shows, as one plain data structure.
//!
//! [`cockpit_view`] is pure: it reads a [`Run`] and writes nothing. The interface renders what it
//! returns and holds no rules of its own; which buttons appear is answered by asking the engine
//! (`RunState::decide`) whether this device could do that thing right now.

use nero_core::{DeviceId, Risk, StepId, StepKind, StepState};
use nero_runbook::{Command, Decision, OutlineEntry, Role, Run, RunEvent, RunState, StepView};
use serde::Serialize;

#[derive(Clone, Debug, Serialize)]
pub struct CockpitView {
    pub run_id: String,
    pub title: String,
    pub revision: u32,
    /// The signed history checks out (chain, signatures).
    pub verified: bool,
    pub created_at: String,
    pub created_at_unix: i64,
    pub passed: usize,
    pub total: usize,
    /// For example "3 of 6 passed".
    pub counts: String,
    pub cancelled: Option<String>,
    /// Who closed the run and when, once it is closed.
    pub closed: Option<ClosedRow>,
    /// This device may close the run now: every step passed or was skipped, final checks passed.
    pub can_close: bool,
    /// The run has deviations or step notes that could go back into its runbook.
    pub has_lessons: bool,
    /// How the runbook looks (layout, sections, cover, colours); `None` is the plain look.
    pub design: Option<nero_core::design::Design>,
    /// Index into `steps` the interface should show first.
    pub focus: usize,
    pub steps: Vec<StepRow>,
    pub participants: Vec<ParticipantRow>,
    pub me: String,
    pub me_short: String,
    pub can_invite: bool,
    pub can_cancel: bool,
    /// For example "10 entries from 2 devices".
    pub history_summary: String,
    /// Newest first.
    pub history: Vec<HistoryRow>,
    /// The runbook's variables and their values in this run.
    pub variables: Vec<VariableRow>,
    /// This device may set variables now (an operator, the run not cancelled).
    pub can_set_variables: bool,
    /// The flow map: the top level, then each group's sub-steps.
    pub flows: Vec<nero_core::flow::FlowLevel>,
    /// Open points: the runbook's, then those raised during the run.
    pub points: Vec<PointRow>,
    /// This device may raise open points now.
    pub can_raise_points: bool,
    /// This device may close open points now (operators, not agents).
    pub can_close_points: bool,
}

#[derive(Clone, Debug, Serialize)]
pub struct PointRow {
    pub number: u32,
    pub text: String,
    /// Outline number and title of the step it is about.
    pub step: Option<String>,
    pub step_id: Option<String>,
    /// "the runbook" or who raised it.
    pub raised_by: String,
    pub raised_at: Option<String>,
    pub closed: bool,
    pub closed_by: Option<String>,
    pub closed_at: Option<String>,
    pub closed_note: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct VariableRow {
    pub id: String,
    pub label: String,
    /// The value in use: set during the run, or else the runbook's default.
    pub value: Option<String>,
    pub default: Option<String>,
    pub required: bool,
    pub hint: Option<String>,
    /// Who set it and when, if someone did during the run.
    pub set_by: Option<String>,
    pub set_at: Option<String>,
    /// Outline numbers of the steps that use it.
    pub used_by: Vec<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct StepRow {
    pub id: String,
    pub number: usize,
    /// Outline number as shown, for example "2.1" for the first sub-step of step 2.
    pub outline: String,
    /// 0 for top-level steps, 1 for their sub-steps, and so on.
    pub depth: usize,
    /// The group this step belongs to.
    pub parent: Option<String>,
    /// Number of direct sub-steps (only groups have any).
    pub children: usize,
    pub title: String,
    pub kind: &'static str,
    pub kind_label: &'static str,
    pub risk: &'static str,
    pub exclusive: bool,
    pub agent: bool,
    /// "pending", "ready", "running", "blocked", "passed", "failed", "skipped" or "cancelled".
    pub state: &'static str,
    pub state_label: &'static str,
    /// One human sentence about where the step stands.
    pub sentence: String,
    pub needs_verification: bool,
    pub attempts: Vec<AttemptRow>,
    pub notes: Vec<NoteRow>,
    pub gate: Option<GateRow>,
    pub skip_reason: Option<String>,
    pub command: Option<String>,
    pub expected: Option<String>,
    pub rollback: Option<String>,
    /// The step's instructions from the runbook, as safe HTML (raw HTML shown as text, only web and
    /// mail links, no pictures: a run does not know the runbook's folder).
    pub instructions_html: Option<String>,
    /// What the operator fills in to pass or fail the step.
    pub fields: Vec<nero_core::FieldDef>,
    /// The runbook variables this step uses, in order of first use. `command`, `expected` and
    /// `rollback` keep their `{{NAME}}` placeholders; the interface fills them in.
    pub variables_used: Vec<String>,
    /// Required variables the step uses that have no value yet: it cannot start without them.
    pub variables_missing: Vec<String>,
    /// For a group that is a day of work: the date it is planned for, `YYYY-MM-DD`.
    pub planned: Option<String>,
    /// The same date in words, for example "Sat 12 Dec 2026".
    pub planned_label: Option<String>,
    /// Why this step could start, once it has.
    pub why_started: Option<String>,
    /// What this device may do with the step now: "start", "pass", "fail", "retry", "skip",
    /// "gate_go", "gate_nogo", "note", "deviate", "attach", and for a linked runbook "start_child", "end_child".
    pub actions: Vec<&'static str>,
    /// For a `kind: runbook` step: the runbook it runs.
    pub link: Option<LinkRow>,
    /// A final check: it waits for every other step, and the run closes once it passed.
    pub is_final: bool,
    /// What was done differently from the runbook, as declared.
    pub deviations: Vec<DeviationRow>,
    /// Output attached to the step, in order.
    pub outputs: Vec<OutputRow>,
    /// Files attached to the step as evidence, in order.
    pub files: Vec<FileRow>,
    /// What the recorded outcome rests on (ADR 0011): "confirmed" (two people), "declared" (one
    /// person) or "agent_declared". None while the step has no outcome.
    pub proof: Option<&'static str>,
}

#[derive(Clone, Debug, Serialize)]
pub struct FileRow {
    pub attempt: u32,
    pub name: String,
    pub size: u64,
    pub hash: String,
    pub by: String,
    pub you: bool,
    pub at: String,
    /// False when the file's bytes are not in this workspace (attached on another device, or
    /// deleted). Filled by the session, which knows the workspace.
    pub here: bool,
}

#[derive(Clone, Debug, Serialize)]
pub struct OutputRow {
    pub attempt: u32,
    pub text: String,
    pub lines: usize,
    pub by: String,
    pub you: bool,
    pub at: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct LinkRow {
    pub runbook: String,
    pub revision: u32,
    /// The run started by the current attempt, if any.
    pub child_run: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct AttemptRow {
    pub number: u32,
    pub outcome: Option<&'static str>,
    pub started_at: Option<String>,
    pub ended_at: Option<String>,
    pub minutes: Option<i64>,
    pub note: Option<String>,
    /// For a linked runbook: the run started in this attempt.
    pub child_run: Option<String>,
    /// The values given with the outcome, labelled as the runbook labels them.
    pub values: Vec<ValueRow>,
}

#[derive(Clone, Debug, Serialize)]
pub struct ValueRow {
    pub label: String,
    pub value: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct ClosedRow {
    pub by: String,
    pub at: String,
    pub note: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct DeviationRow {
    pub attempt: u32,
    pub instead: String,
    pub why: String,
    pub by: String,
    pub you: bool,
    pub at: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct NoteRow {
    pub at: String,
    pub author: String,
    pub you: bool,
    pub text: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct GateRow {
    pub decision: &'static str,
    pub rationale: String,
    pub by: String,
    pub you: bool,
    pub at: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct ParticipantRow {
    pub device: String,
    pub short: String,
    /// "operator" or "agent".
    pub role: &'static str,
    pub you: bool,
    pub creator: bool,
}

#[derive(Clone, Debug, Serialize)]
pub struct HistoryRow {
    pub seq: u64,
    pub text: String,
    /// A note, reason or rationale that goes with the entry.
    pub detail: Option<String>,
    pub at: String,
    pub at_unix: i64,
    pub author: String,
    pub role: &'static str,
    pub you: bool,
    pub hash: String,
}

/// The cockpit for `run` as seen by device `me`, using the system clock for "running for".
pub fn cockpit_view(run: &Run, me: DeviceId) -> CockpitView {
    cockpit_view_at(run, me, now_unix())
}

/// Same as [`cockpit_view`] with an explicit "now" (seconds since the Unix epoch).
pub fn cockpit_view_at(run: &Run, me: DeviceId, now: i64) -> CockpitView {
    let state = run.state();
    let steps: Vec<StepRow> = state
        .outline()
        .into_iter()
        .enumerate()
        .map(|(i, entry)| step_row(state, &entry, i, me, now))
        .collect();
    // Groups are derived from their sub-steps, so only executed steps are counted.
    let leaves = || steps.iter().filter(|s| s.kind != "group");
    let passed = leaves().filter(|s| s.state == "passed").count();
    let skipped = leaves().filter(|s| s.state == "skipped").count();
    let total = leaves().count();
    let mut counts = format!("{passed} of {total} passed");
    if skipped > 0 {
        counts.push_str(&format!(", {skipped} skipped"));
    }

    let history: Vec<HistoryRow> = run
        .events()
        .iter()
        .rev()
        .map(|e| {
            let (text, detail) = describe(state, &e.payload);
            HistoryRow {
                seq: e.seq,
                text,
                detail,
                at: e.at.to_string(),
                at_unix: e.at.as_second(),
                author: e.author.short(),
                role: role_name(state.role_of(e.author)),
                you: e.author == me,
                hash: e.hash.chars().take(8).collect(),
            }
        })
        .collect();
    let mut signers: Vec<DeviceId> = run.events().iter().map(|e| e.author).collect();
    signers.sort();
    signers.dedup();
    let history_summary = format!(
        "{} {} from {} {}.",
        history.len(),
        plural(history.len(), "entry", "entries"),
        signers.len(),
        plural(signers.len(), "device", "devices"),
    );

    let participants = state
        .participants
        .iter()
        .map(|d| ParticipantRow {
            device: d.to_hex(),
            short: d.short(),
            role: role_name(state.role_of(*d)),
            you: *d == me,
            creator: *d == state.created_by,
        })
        .collect();

    let variables = state
        .variables
        .iter()
        .map(|v| {
            let set = state.variable_set(&v.id);
            VariableRow {
                id: v.id.clone(),
                label: v.label.clone(),
                value: state.variable(&v.id).map(str::to_owned),
                default: v.default.clone(),
                required: v.required,
                hint: v.hint.clone(),
                set_by: set.map(|s| who(state, s.by, me)),
                set_at: set.map(|s| s.at.to_string()),
                used_by: steps
                    .iter()
                    .filter(|s| s.variables_used.contains(&v.id))
                    .map(|s| s.outline.clone())
                    .collect(),
            }
        })
        .collect();
    let can_set_variables = state.variables.first().is_some_and(|v| {
        state
            .decide(
                me,
                Command::SetVariable {
                    name: v.id.clone(),
                    value: String::new(),
                },
            )
            .is_ok()
    });

    let points = state
        .open_points
        .iter()
        .map(|p| {
            let step = p
                .step
                .as_ref()
                .and_then(|id| steps.iter().find(|s| s.id == id.as_str()));
            PointRow {
                number: p.number,
                text: p.text.clone(),
                step: step.map(|s| format!("{} {}", s.outline, s.title)),
                step_id: p.step.as_ref().map(|s| s.to_string()),
                raised_by: p
                    .opened_by
                    .map_or_else(|| "the runbook".to_owned(), |d| who(state, d, me)),
                raised_at: p.opened_at.map(|t| t.to_string()),
                closed: p.closed.is_some(),
                closed_by: p.closed.as_ref().map(|c| who(state, c.by, me)),
                closed_at: p.closed.as_ref().map(|c| c.at.to_string()),
                closed_note: p.closed.as_ref().map(|c| c.note.clone()),
            }
        })
        .collect();
    let can_raise_points = state
        .decide(
            me,
            Command::OpenPoint {
                text: "x".into(),
                step: None,
            },
        )
        .is_ok();
    // Asked of the engine with a point that may not exist: only the agent rule matters here.
    let can_close_points = can_raise_points && !state.agents.contains(&me);

    CockpitView {
        variables,
        can_set_variables,
        design: match run.events().first().map(|e| &e.payload) {
            Some(nero_runbook::RunEvent::RunCreated { runbook, .. }) => runbook.design.clone(),
            _ => None,
        },
        flows: match run.events().first().map(|e| &e.payload) {
            Some(nero_runbook::RunEvent::RunCreated { runbook, .. }) => {
                nero_core::flow::all_levels(runbook)
            }
            _ => Vec::new(),
        },
        points,
        can_raise_points,
        can_close_points,
        run_id: state.run.to_string(),
        title: state.title.clone(),
        revision: state.revision,
        verified: nero_log::verify(run.events()).is_ok(),
        created_at: state.created_at.to_string(),
        created_at_unix: state.created_at.as_second(),
        passed,
        total,
        counts,
        cancelled: state.cancelled.clone(),
        closed: state.closed.as_ref().map(|c| ClosedRow {
            by: who(state, c.by, me),
            at: c.at.to_string(),
            note: c.note.clone(),
        }),
        can_close: state.decide(me, Command::Close { note: None }).is_ok(),
        has_lessons: state
            .steps
            .iter()
            .any(|s| !s.deviations.is_empty() || !s.notes.is_empty()),
        focus: focus_index(&steps),
        steps,
        participants,
        me: me.to_hex(),
        me_short: me.short(),
        can_invite: state
            .decide(
                me,
                Command::AddParticipant {
                    recipient: None,
                    device: me,
                    role: Role::Operator,
                },
            )
            .is_ok(),
        can_cancel: state
            .decide(
                me,
                Command::Cancel {
                    reason: "x".to_owned(),
                },
            )
            .is_ok(),
        history_summary,
        history,
    }
}

fn now_unix() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .ok()
        .and_then(|d| i64::try_from(d.as_secs()).ok())
        .unwrap_or(0)
}

fn plural<'a>(n: usize, one: &'a str, many: &'a str) -> &'a str {
    if n == 1 { one } else { many }
}

fn role_name(role: Option<Role>) -> &'static str {
    match role {
        Some(Role::Agent) => "agent",
        _ => "operator",
    }
}

/// The step the operator most likely wants: what is running, else what failed, else what is
/// ready, else the last one that passed.
fn focus_index(steps: &[StepRow]) -> usize {
    let find = |state: &str| steps.iter().position(|s| s.state == state);
    find("running")
        .or_else(|| find("failed"))
        .or_else(|| find("ready"))
        .or_else(|| steps.iter().rposition(|s| s.state == "passed"))
        .unwrap_or(0)
}

fn kind_name(kind: StepKind) -> (&'static str, &'static str) {
    match kind {
        StepKind::Manual => ("manual", "manual"),
        StepKind::Shell => ("shell", "shell command"),
        StepKind::Sql => ("sql", "SQL"),
        StepKind::Gate => ("gate", "go or no-go decision"),
        StepKind::Runbook => ("runbook", "linked runbook"),
        StepKind::Group => ("group", "group of steps"),
    }
}

fn risk_name(risk: Risk) -> &'static str {
    match risk {
        Risk::Low => "low",
        Risk::Medium => "medium",
        Risk::High => "high",
    }
}

fn state_name(state: StepState) -> (&'static str, &'static str) {
    match state {
        StepState::Pending => ("pending", "Waiting"),
        StepState::Ready => ("ready", "Ready"),
        StepState::Running => ("running", "Running"),
        StepState::Blocked => ("blocked", "Blocked"),
        StepState::Passed => ("passed", "Passed"),
        StepState::Failed => ("failed", "Failed"),
        StepState::Skipped => ("skipped", "Skipped"),
        StepState::Cancelled => ("cancelled", "Cancelled"),
    }
}

/// "4 min", "45 sec", "1 h 5 min".
pub fn duration_text(seconds: i64) -> String {
    let s = seconds.max(0);
    if s < 60 {
        format!("{s} sec")
    } else if s < 3600 {
        format!("{} min", (s + 30) / 60)
    } else {
        let minutes = (s + 30) / 60;
        let (h, m) = (minutes / 60, minutes % 60);
        if m == 0 {
            format!("{h} h")
        } else {
            format!("{h} h {m} min")
        }
    }
}

fn who(state: &RunState, device: DeviceId, me: DeviceId) -> String {
    if device == me {
        "you".to_owned()
    } else if state.agents.contains(&device) {
        format!("agent {}", device.short())
    } else {
        format!("operator {}", device.short())
    }
}

/// Number of a step by id, as the interface shows it (1-based), or the raw id if unknown.
fn number_of(state: &RunState, id: &StepId) -> String {
    state.label_of(id).unwrap_or_else(|| id.to_string())
}

fn step_row(
    state: &RunState,
    entry: &OutlineEntry<'_>,
    index: usize,
    me: DeviceId,
    now: i64,
) -> StepRow {
    let step = entry.step;
    let id = step.def.id.clone();
    let (kind, kind_label) = kind_name(step.def.kind);
    let (state_key, state_label) = state_name(step.state);
    let is_gate = step.def.kind == StepKind::Gate;

    let attempts = step
        .attempts
        .iter()
        .map(|a| AttemptRow {
            number: a.number,
            outcome: a.outcome.map(|o| state_name(o).0),
            started_at: a.started_at.map(|t| t.to_string()),
            ended_at: a.ended_at.map(|t| t.to_string()),
            minutes: a.duration_seconds().map(|s| (s + 30) / 60),
            note: a.note.clone(),
            child_run: a.child_run.map(|r| r.to_string()),
            // In the runbook's order; a value whose field is gone keeps its id as label.
            values: step
                .def
                .fields
                .iter()
                .filter_map(|f| a.values.get(&f.id).map(|v| (f.label.clone(), v.clone())))
                .chain(
                    a.values
                        .iter()
                        .filter(|(k, _)| !step.def.fields.iter().any(|f| &f.id == *k))
                        .map(|(k, v)| (k.clone(), v.clone())),
                )
                .map(|(label, value)| ValueRow { label, value })
                .collect(),
        })
        .collect();
    let notes = step
        .notes
        .iter()
        .map(|n| NoteRow {
            at: n.at.to_string(),
            author: who(state, n.author, me),
            you: n.author == me,
            text: n.text.clone(),
        })
        .collect();
    let gate = step.gate.as_ref().map(|g| GateRow {
        decision: match g.decision {
            Decision::Go => "go",
            Decision::NoGo => "no_go",
        },
        rationale: g.rationale.clone(),
        by: g.by.short(),
        you: g.by == me,
        at: g.at.to_string(),
    });

    StepRow {
        id: id.to_string(),
        number: index + 1,
        outline: entry.label.clone(),
        depth: entry.depth,
        parent: step.def.parent.as_ref().map(ToString::to_string),
        children: state
            .steps
            .iter()
            .filter(|s| s.def.parent.as_ref() == Some(&step.def.id))
            .count(),
        title: step.def.title.clone(),
        kind,
        kind_label,
        risk: risk_name(step.def.risk),
        exclusive: step.def.exclusive,
        agent: step.def.agent,
        state: state_key,
        state_label,
        sentence: sentence(state, step, me, now),
        needs_verification: step.needs_verification,
        attempts,
        notes,
        gate,
        skip_reason: step.skip_reason.clone(),
        command: step.def.command.clone(),
        expected: step.def.expected.clone(),
        rollback: step.def.rollback.clone(),
        instructions_html: step.def.instructions.as_deref().map(|md| {
            let filled = nero_core::variables::substitute(md, |name| state.variable(name));
            nero_core::markdown::render_html(&filled, &|_| None)
        }),
        fields: step.def.fields.clone(),
        variables_used: step
            .def
            .variables_used()
            .into_iter()
            .map(str::to_owned)
            .collect(),
        variables_missing: step
            .def
            .variables_used()
            .into_iter()
            .filter(|name| {
                state.variables.iter().any(|v| v.id == *name && v.required)
                    && state.variable(name).is_none_or(|v| v.trim().is_empty())
            })
            .map(str::to_owned)
            .collect(),
        planned: step.def.planned.map(|d| d.to_string()),
        planned_label: step
            .def
            .planned
            .map(|d| d.strftime("%a %-d %b %Y").to_string()),
        why_started: why_started(state, step, me, is_gate),
        actions: actions(state, &id, me),
        is_final: step.def.is_final,
        deviations: step
            .deviations
            .iter()
            .map(|d| DeviationRow {
                attempt: d.attempt,
                instead: d.instead.clone(),
                why: d.why.clone(),
                by: who(state, d.by, me),
                you: d.by == me,
                at: d.at.to_string(),
            })
            .collect(),
        outputs: step
            .outputs
            .iter()
            .map(|x| OutputRow {
                attempt: x.attempt,
                lines: x.text.lines().count(),
                text: x.text.clone(),
                by: who(state, x.by, me),
                you: x.by == me,
                at: x.at.to_string(),
            })
            .collect(),
        files: step
            .files
            .iter()
            .map(|f| FileRow {
                attempt: f.attempt,
                name: f.name.clone(),
                size: f.size,
                hash: f.hash.clone(),
                by: who(state, f.by, me),
                you: f.by == me,
                at: f.at.to_string(),
                here: true,
            })
            .collect(),
        proof: state.proof(step).map(|p| match p {
            nero_runbook::Proof::Confirmed => "confirmed",
            nero_runbook::Proof::Declared => "declared",
            nero_runbook::Proof::AgentDeclared => "agent_declared",
        }),
        link: step.def.runbook.map(|l| LinkRow {
            runbook: l.id.to_string(),
            revision: l.revision,
            child_run: step
                .attempts
                .last()
                .and_then(|a| a.child_run)
                .map(|r| r.to_string()),
        }),
    }
}

/// Which things `me` could do with the step right now. The engine decides; nothing is written.
fn actions(state: &RunState, id: &StepId, me: DeviceId) -> Vec<&'static str> {
    let step = || id.clone();
    let text = || "x".to_owned();
    let child = state
        .step(id)
        .and_then(|s| s.attempts.last())
        .and_then(|a| a.child_run);
    let candidates: [(&'static str, Command); 12] = [
        (
            "start_child",
            Command::StartChild {
                step: step(),
                run: nero_core::RunId::new(),
            },
        ),
        (
            "end_child",
            Command::EndChild {
                step: step(),
                run: child.unwrap_or_default(),
                passed: true,
            },
        ),
        ("start", Command::Start { step: step() }),
        (
            "pass",
            Command::Pass {
                step: step(),
                note: None,
                values: Default::default(),
            },
        ),
        (
            "fail",
            Command::Fail {
                step: step(),
                note: None,
                values: Default::default(),
            },
        ),
        ("retry", Command::Retry { step: step() }),
        (
            "skip",
            Command::Skip {
                step: step(),
                reason: text(),
            },
        ),
        (
            "gate_go",
            Command::Gate {
                step: step(),
                decision: Decision::Go,
                rationale: text(),
            },
        ),
        (
            "gate_nogo",
            Command::Gate {
                step: step(),
                decision: Decision::NoGo,
                rationale: text(),
            },
        ),
        (
            "note",
            Command::Note {
                step: Some(step()),
                text: text(),
            },
        ),
        (
            "deviate",
            Command::Deviate {
                step: step(),
                instead: text(),
                why: text(),
            },
        ),
        (
            "attach",
            Command::AttachOutput {
                step: step(),
                text: text(),
            },
        ),
    ];
    candidates
        .into_iter()
        .filter(|(_, c)| state.decide(me, c.clone()).is_ok())
        .map(|(name, _)| name)
        .collect()
}

fn waiting_on_text(state: &RunState, step: &StepView) -> String {
    let numbers: Vec<String> = state
        .waiting_on(step)
        .iter()
        .map(|d| number_of(state, d))
        .collect();
    match numbers.as_slice() {
        [] => "Waiting".to_owned(),
        [one] => format!("Waiting on step {one}"),
        many => format!("Waiting on steps {}", join_and(many)),
    }
}

fn join_and(items: &[String]) -> String {
    match items {
        [] => String::new(),
        [one] => one.clone(),
        [init @ .., last] => format!("{} and {last}", init.join(", ")),
    }
}

fn sentence(state: &RunState, step: &StepView, me: DeviceId, now: i64) -> String {
    let is_gate = step.def.kind == StepKind::Gate;
    if step.def.kind == StepKind::Group && step.state != StepState::Pending {
        let children: Vec<&StepView> = state
            .steps
            .iter()
            .filter(|s| s.def.parent.as_ref() == Some(&step.def.id))
            .collect();
        let passed = children
            .iter()
            .filter(|c| c.state == StepState::Passed)
            .count();
        return format!("{passed} of {} sub-steps passed", children.len());
    }
    match step.state {
        StepState::Pending => waiting_on_text(state, step),
        StepState::Ready if is_gate => "Waiting for a go or no-go decision".to_owned(),
        StepState::Ready => {
            let retried = step.attempts.last().is_some_and(|a| a.number > 1);
            if retried {
                format!(
                    "Ready for attempt {}.{}",
                    step.attempts.last().map_or(1, |a| a.number),
                    earlier_failures(step, usize::MAX)
                )
            } else {
                "Ready to start".to_owned()
            }
        }
        StepState::Running => {
            let started = step
                .attempts
                .last()
                .and_then(|a| a.started_at)
                .map(|t| t.as_second());
            let base = match started {
                Some(t) => format!("Running for {}", duration_text(now - t)),
                None => "Running".to_owned(),
            };
            if step.needs_verification {
                format!("{base}. Outcome unknown: check it, then record what happened")
            } else {
                base
            }
        }
        StepState::Blocked => "Blocked".to_owned(),
        StepState::Passed => {
            if let Some(g) = &step.gate {
                return format!(
                    "{}, decided by {}",
                    decision_word(g.decision),
                    approver(g.by, me)
                );
            }
            let last = step.attempts.last();
            let number = last.map_or(1, |a| a.number);
            let took = last
                .and_then(|a| a.duration_seconds())
                .map(duration_text)
                .map(|d| format!(", {d}"))
                .unwrap_or_default();
            if number > 1 || step.attempts.len() > 1 {
                format!(
                    "Passed on attempt {number}{took}.{}",
                    earlier_failures(step, usize::MAX)
                )
            } else {
                let took = last
                    .and_then(|a| a.duration_seconds())
                    .map(duration_text)
                    .map(|d| format!(" in {d}"))
                    .unwrap_or_default();
                format!("Passed{took}")
            }
        }
        StepState::Failed => {
            if let Some(g) = &step.gate {
                return format!(
                    "{}, decided by {}",
                    decision_word(g.decision),
                    approver(g.by, me)
                );
            }
            let number = step.attempts.last().map_or(1, |a| a.number);
            match step.attempts.last().and_then(|a| a.note.as_deref()) {
                Some(note) if !note.is_empty() => {
                    format!("Failed on attempt {number}: {note}")
                }
                _ => format!("Failed on attempt {number}"),
            }
        }
        StepState::Skipped => match &step.skip_reason {
            Some(r) if !r.is_empty() => format!("Skipped: {r}"),
            _ => "Skipped".to_owned(),
        },
        StepState::Cancelled => "Cancelled with the run".to_owned(),
    }
}

fn decision_word(d: Decision) -> &'static str {
    match d {
        Decision::Go => "Go",
        Decision::NoGo => "No-go",
    }
}

fn approver(by: DeviceId, me: DeviceId) -> String {
    if by == me {
        "you".to_owned()
    } else {
        format!("approver {}", by.short())
    }
}

/// "Attempt 1 failed: disk full." for every earlier failed attempt, in order.
fn earlier_failures(step: &StepView, _limit: usize) -> String {
    let current = step.attempts.last().map_or(0, |a| a.number);
    let parts: Vec<String> = step
        .attempts
        .iter()
        .filter(|a| a.number != current || step.state == StepState::Ready)
        .filter(|a| a.outcome == Some(StepState::Failed))
        .map(|a| match a.note.as_deref() {
            Some(n) if !n.is_empty() => format!("Attempt {} failed: {n}.", a.number),
            _ => format!("Attempt {} failed.", a.number),
        })
        .collect();
    if parts.is_empty() {
        String::new()
    } else {
        format!(" {}", parts.join(" "))
    }
}

fn why_started(state: &RunState, step: &StepView, me: DeviceId, is_gate: bool) -> Option<String> {
    // Inherited dependencies count too: a sub-step starts when its groups' dependencies passed.
    let mut deps = state.effective_deps(step);
    let mut seen = std::collections::BTreeSet::new();
    deps.retain(|d| seen.insert(d.clone()));
    if deps.is_empty() || matches!(step.state, StepState::Pending) {
        return None;
    }
    let mut parts: Vec<String> = Vec::new();
    let mut plain: Vec<String> = Vec::new();
    for dep in &deps {
        let Some(view) = state.step(dep) else {
            continue;
        };
        let n = number_of(state, dep);
        match (&view.gate, view.def.kind) {
            (Some(g), StepKind::Gate) => {
                let reason = if g.rationale.is_empty() {
                    String::new()
                } else {
                    format!(": \u{201c}{}\u{201d}", g.rationale)
                };
                parts.push(format!(
                    "Gate {n} was decided {} by {}{reason}.",
                    decision_word(g.decision),
                    if g.by == me {
                        "you".to_owned()
                    } else {
                        g.by.short()
                    }
                ));
            }
            _ => plain.push(n),
        }
    }
    if !plain.is_empty() {
        let label = if plain.len() == 1 { "Step" } else { "Steps" };
        parts.insert(0, format!("{label} {} passed.", join_and(&plain)));
    }
    if is_gate && step.def.distinct_approver {
        parts.push(
            "The runbook requires an approver who ran none of the steps before this gate."
                .to_owned(),
        );
    }
    if parts.is_empty() {
        None
    } else {
        Some(parts.join(" "))
    }
}

fn step_label(state: &RunState, id: &StepId) -> String {
    format!("step {}", number_of(state, id))
}

fn describe(state: &RunState, event: &RunEvent) -> (String, Option<String>) {
    let non_empty = |s: &str| (!s.trim().is_empty()).then(|| s.to_owned());
    match event {
        RunEvent::RunCreated { runbook, .. } => (
            format!("Run created from revision {}", runbook.revision),
            None,
        ),
        RunEvent::StepStarted { step, attempt } => {
            let mut text = format!("Started {}", step_label(state, step));
            if *attempt > 1 {
                text.push_str(&format!(", attempt {attempt}"));
            }
            (text, None)
        }
        RunEvent::StepPassed { step, note, .. } => (
            format!("Passed {}", step_label(state, step)),
            note.as_deref().and_then(non_empty),
        ),
        RunEvent::StepFailed { step, note, .. } => (
            format!("Failed {}", step_label(state, step)),
            note.as_deref().and_then(non_empty),
        ),
        RunEvent::StepSkipped { step, reason } => (
            format!("Skipped {}", step_label(state, step)),
            non_empty(reason),
        ),
        RunEvent::ChildStarted { step, run, .. } => (
            format!("Started the linked runbook of {}", step_label(state, step)),
            Some(format!("run {run}")),
        ),
        RunEvent::ChildEnded {
            step, passed, run, ..
        } => (
            format!(
                "{} {}: its linked run {}",
                if *passed { "Passed" } else { "Failed" },
                step_label(state, step),
                if *passed {
                    "succeeded"
                } else {
                    "did not succeed"
                }
            ),
            Some(format!("run {run}")),
        ),
        RunEvent::StepRetried { step, attempt } => (
            format!("Opened attempt {attempt} of {}", step_label(state, step)),
            None,
        ),
        RunEvent::NoteAdded { step, text } => (
            match step {
                Some(s) => format!("Note on {}", step_label(state, s)),
                None => "Note on the run".to_owned(),
            },
            non_empty(text),
        ),
        RunEvent::GateDecided {
            step,
            decision,
            rationale,
        } => (
            format!(
                "Gate {} decided: {}",
                number_of(state, step),
                decision_word(*decision)
            ),
            non_empty(rationale),
        ),
        RunEvent::RunCancelled { reason } => ("Run cancelled".to_owned(), non_empty(reason)),
        RunEvent::DeviationDeclared {
            step, instead, why, ..
        } => (
            format!("Deviation declared on {}", step_label(state, step)),
            Some(format!("{instead} (why: {why})")),
        ),
        RunEvent::RunClosed { note } => {
            ("Run closed".to_owned(), note.as_deref().and_then(non_empty))
        }
        RunEvent::FileAttached {
            step, name, size, ..
        } => (
            format!("File attached to {}", step_label(state, step)),
            Some(format!("{name}, {size} bytes")),
        ),
        RunEvent::OutputAttached { step, text, .. } => (
            format!("Output attached to {}", step_label(state, step)),
            Some(format!("{} line(s)", text.lines().count())),
        ),
        RunEvent::ParticipantAdded { device, role, .. } => (
            format!(
                "Added device {} as {}",
                device.short(),
                match role {
                    Role::Agent => "an AI agent",
                    Role::Operator => "an operator",
                }
            ),
            None,
        ),
        RunEvent::ParticipantRevoked { device, reason } => (
            format!("Revoked device {}", device.short()),
            non_empty(reason),
        ),
        RunEvent::VariableSet { name, value } if value.is_empty() => {
            (format!("Reset {name} to its default"), None)
        }
        RunEvent::VariableSet { name, value } => (format!("Set {name}"), non_empty(value)),
        RunEvent::PointOpened { number, text, .. } => {
            (format!("Raised open point {number}"), non_empty(text))
        }
        RunEvent::PointClosed { number, note } => {
            (format!("Closed open point {number}"), non_empty(note))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nero_core::Runbook;
    use nero_log::DeviceKey;
    use nero_runbook::Run;

    const DEMO: &str = include_str!("../../../fixtures/synthetic/db-migration.yaml");

    fn id(s: &str) -> StepId {
        StepId::from(s)
    }

    struct Fixture {
        run: Run,
        creator: DeviceKey,
        approver: DeviceKey,
    }

    fn fixture() -> Fixture {
        let creator = DeviceKey::generate();
        let approver = DeviceKey::generate();
        let mut run = Run::create(
            &creator,
            Runbook::from_yaml(DEMO).expect("demo runbook"),
            at(0),
        );
        run.execute(
            &creator,
            Command::AddParticipant {
                recipient: None,
                device: approver.device_id(),
                role: Role::Operator,
            },
            at(1),
        )
        .expect("invite");
        Fixture {
            run,
            creator,
            approver,
        }
    }

    /// A time `seconds` after 2027-01-15 08:00:00 UTC (Unix 1_800_000_000), within that day.
    /// Parsed into whatever clock type the engine asks for, so the tests need no clock crate.
    fn at<T: std::str::FromStr>(seconds: i64) -> T
    where
        T::Err: std::fmt::Debug,
    {
        let day = 8 * 3600 + seconds;
        let text = format!(
            "2027-01-15T{:02}:{:02}:{:02}Z",
            day / 3600,
            day % 3600 / 60,
            day % 60
        );
        text.parse().expect("valid time")
    }

    fn exec(f: &mut Fixture, by: &DeviceKey, c: Command, t: i64) {
        f.run.execute(by, c, at(t)).expect("command accepted");
    }

    fn start(step: &str) -> Command {
        Command::Start { step: id(step) }
    }
    fn pass(step: &str) -> Command {
        Command::Pass {
            step: id(step),
            note: None,
            values: Default::default(),
        }
    }

    fn row<'a>(v: &'a CockpitView, step: &str) -> &'a StepRow {
        v.steps.iter().find(|s| s.id == step).expect("step")
    }

    #[test]
    fn fresh_run_offers_only_the_first_step() {
        let f = fixture();
        let v = cockpit_view_at(&f.run, f.creator.device_id(), 1_800_000_100);
        assert_eq!(v.counts, "0 of 6 passed");
        assert_eq!(v.total, 6);
        assert!(v.verified);
        assert_eq!(v.focus, 0);
        assert_eq!(v.steps[0].number, 1);
        assert_eq!(v.steps[0].state, "ready");
        assert!(v.steps[0].actions.contains(&"start"));
        assert!(v.steps[0].actions.contains(&"skip"));
        assert!(!v.steps[0].actions.contains(&"pass"));
        assert_eq!(row(&v, "backup").sentence, "Waiting on step 1");
        assert_eq!(row(&v, "backup").actions, vec!["skip", "note", "deviate"]);
        assert_eq!(row(&v, "unfreeze").sentence, "Waiting on step 5");
        assert!(v.can_invite);
        assert!(v.can_cancel);
    }

    #[test]
    fn running_step_reports_elapsed_time_and_pass_fail() {
        let mut f = fixture();
        let c = f.creator.device_id();
        let k = DeviceKey::from_bytes(&f.creator.to_bytes());
        exec(&mut f, &k, start("freeze"), 10);
        let now = 1_800_000_000 + 10 + 4 * 60;
        let v = cockpit_view_at(&f.run, c, now);
        let s = row(&v, "freeze");
        assert_eq!(s.state, "running");
        assert_eq!(s.sentence, "Running for 4 min");
        assert!(!s.needs_verification);
        assert_eq!(s.actions, vec!["pass", "fail", "note", "deviate", "attach"]);
        assert_eq!(v.focus, 0);
    }

    #[test]
    fn passed_after_a_failed_attempt_names_both() {
        let mut f = fixture();
        let k = DeviceKey::from_bytes(&f.creator.to_bytes());
        exec(&mut f, &k, start("freeze"), 10);
        exec(&mut f, &k, pass("freeze"), 130);
        exec(&mut f, &k, start("backup"), 200);
        exec(
            &mut f,
            &k,
            Command::Fail {
                step: id("backup"),
                note: Some("disk full".into()),
                values: Default::default(),
            },
            260,
        );
        exec(&mut f, &k, Command::Retry { step: id("backup") }, 300);
        exec(&mut f, &k, start("backup"), 310);
        exec(&mut f, &k, pass("backup"), 310 + 19 * 60);
        let v = cockpit_view_at(&f.run, k.device_id(), 1_800_005_000);
        assert_eq!(row(&v, "freeze").sentence, "Passed in 2 min");
        assert_eq!(
            row(&v, "backup").sentence,
            "Passed on attempt 2, 19 min. Attempt 1 failed: disk full."
        );
        assert_eq!(v.counts, "2 of 6 passed");
        assert_eq!(row(&v, "backup").attempts.len(), 2);
        assert_eq!(row(&v, "backup").attempts[0].outcome, Some("failed"));
    }

    #[test]
    fn failed_step_offers_retry_and_says_why() {
        let mut f = fixture();
        let k = DeviceKey::from_bytes(&f.creator.to_bytes());
        exec(&mut f, &k, start("freeze"), 10);
        exec(
            &mut f,
            &k,
            Command::Fail {
                step: id("freeze"),
                note: Some("nobody answered".into()),
                values: Default::default(),
            },
            20,
        );
        let v = cockpit_view_at(&f.run, k.device_id(), 1_800_000_100);
        let s = row(&v, "freeze");
        assert_eq!(s.sentence, "Failed on attempt 1: nobody answered");
        assert!(s.actions.contains(&"retry"));
        assert!(!s.actions.contains(&"pass"));
        assert_eq!(v.focus, 0);
    }

    fn run_to_gate(f: &mut Fixture) {
        let k = DeviceKey::from_bytes(&f.creator.to_bytes());
        exec(f, &k, start("freeze"), 10);
        exec(f, &k, pass("freeze"), 20);
        exec(f, &k, start("backup"), 30);
        exec(f, &k, pass("backup"), 40);
    }

    #[test]
    fn gate_is_offered_to_the_approver_but_not_to_the_executor() {
        let mut f = fixture();
        run_to_gate(&mut f);
        let creator = f.creator.device_id();
        let mine = cockpit_view_at(&f.run, creator, 1_800_000_100);
        let gate = row(&mine, "go-migrate");
        assert_eq!(gate.state, "ready");
        assert_eq!(gate.sentence, "Waiting for a go or no-go decision");
        assert!(!gate.actions.contains(&"gate_go"), "{:?}", gate.actions);
        assert!(!gate.actions.contains(&"start"));

        let theirs = cockpit_view_at(&f.run, f.approver.device_id(), 1_800_000_100);
        let gate = row(&theirs, "go-migrate");
        assert!(gate.actions.contains(&"gate_go"));
        assert!(gate.actions.contains(&"gate_nogo"));
        assert!(!theirs.can_invite);
        assert!(theirs.participants.iter().any(|p| p.you));
    }

    #[test]
    fn decided_gate_names_the_approver_and_unlocks_the_next_step() {
        let mut f = fixture();
        run_to_gate(&mut f);
        let approver = DeviceKey::from_bytes(&f.approver.to_bytes());
        exec(
            &mut f,
            &approver,
            Command::Gate {
                step: id("go-migrate"),
                decision: Decision::Go,
                rationale: "Backup verified".into(),
            },
            50,
        );
        let v = cockpit_view_at(&f.run, f.creator.device_id(), 1_800_000_100);
        let short = f.approver.device_id().short();
        assert_eq!(
            row(&v, "go-migrate").sentence,
            format!("Go, decided by approver {short}")
        );
        assert_eq!(row(&v, "migrate").state, "ready");
        let why = row(&v, "migrate").why_started.clone().expect("why");
        assert!(why.contains("Gate 3 was decided Go"), "{why}");
        assert!(why.contains("Backup verified"), "{why}");
        assert_eq!(
            row(&v, "go-migrate").gate.as_ref().map(|g| g.decision),
            Some("go")
        );
        // The approver sees themselves as "you".
        let own = cockpit_view_at(&f.run, f.approver.device_id(), 1_800_000_100);
        assert_eq!(row(&own, "go-migrate").sentence, "Go, decided by you");
    }

    #[test]
    fn no_go_is_shown_and_can_be_retried() {
        let mut f = fixture();
        run_to_gate(&mut f);
        let approver = DeviceKey::from_bytes(&f.approver.to_bytes());
        exec(
            &mut f,
            &approver,
            Command::Gate {
                step: id("go-migrate"),
                decision: Decision::NoGo,
                rationale: "Window closed".into(),
            },
            50,
        );
        let v = cockpit_view_at(&f.run, approver.device_id(), 1_800_000_100);
        let g = row(&v, "go-migrate");
        assert_eq!(g.state, "failed");
        assert!(
            g.sentence.starts_with("No-go, decided by you"),
            "{}",
            g.sentence
        );
        assert!(g.actions.contains(&"retry"));
    }

    #[test]
    fn skipped_step_gives_its_reason() {
        let mut f = fixture();
        let k = DeviceKey::from_bytes(&f.creator.to_bytes());
        exec(
            &mut f,
            &k,
            Command::Skip {
                step: id("freeze"),
                reason: "already frozen".into(),
            },
            10,
        );
        let v = cockpit_view_at(&f.run, k.device_id(), 1_800_000_100);
        assert_eq!(row(&v, "freeze").sentence, "Skipped: already frozen");
        assert_eq!(v.counts, "0 of 6 passed, 1 skipped");
    }

    #[test]
    fn reopened_running_step_needs_verification() {
        let mut f = fixture();
        let k = DeviceKey::from_bytes(&f.creator.to_bytes());
        exec(&mut f, &k, start("freeze"), 10);
        let reopened = Run::open(f.run.events().to_vec()).expect("reopens");
        let v = cockpit_view_at(&reopened, k.device_id(), 1_800_000_100);
        let s = row(&v, "freeze");
        assert!(s.needs_verification);
        assert!(s.sentence.contains("Outcome unknown"), "{}", s.sentence);
        // Never offered as done on its own; a person may still record the result.
        assert_eq!(s.actions, vec!["pass", "fail", "note", "deviate", "attach"]);
    }

    #[test]
    fn notes_are_attached_to_the_step() {
        let mut f = fixture();
        let k = DeviceKey::from_bytes(&f.creator.to_bytes());
        exec(
            &mut f,
            &k,
            Command::Note {
                step: Some(id("freeze")),
                text: "Slack announcement sent".into(),
            },
            10,
        );
        let v = cockpit_view_at(&f.run, k.device_id(), 1_800_000_100);
        let notes = &row(&v, "freeze").notes;
        assert_eq!(notes.len(), 1);
        assert_eq!(notes[0].text, "Slack announcement sent");
        assert!(notes[0].you);
    }

    #[test]
    fn history_is_newest_first_in_plain_words() {
        let mut f = fixture();
        let k = DeviceKey::from_bytes(&f.creator.to_bytes());
        exec(&mut f, &k, start("freeze"), 10);
        exec(
            &mut f,
            &k,
            Command::Fail {
                step: id("freeze"),
                note: Some("no reply".into()),
                values: Default::default(),
            },
            20,
        );
        let v = cockpit_view_at(&f.run, k.device_id(), 1_800_000_100);
        let seqs: Vec<u64> = v.history.iter().map(|h| h.seq).collect();
        assert_eq!(seqs, vec![4, 3, 2, 1]);
        assert_eq!(v.history[0].text, "Failed step 1");
        assert_eq!(v.history[0].detail.as_deref(), Some("no reply"));
        assert_eq!(v.history[1].text, "Started step 1");
        assert!(v.history[2].text.starts_with("Added device "));
        assert_eq!(v.history[3].text, "Run created from revision 1");
        assert_eq!(v.history_summary, "4 entries from 1 device.");
        assert!(v.history.iter().all(|h| h.you && h.hash.len() == 8));
        let all = v
            .history
            .iter()
            .map(|h| format!("{} {:?}", h.text, h.detail))
            .collect::<String>()
            .to_lowercase();
        for jargon in ["payload", "event", "chain"] {
            assert!(!all.contains(jargon), "{jargon} in {all}");
        }
    }

    #[test]
    fn history_marks_who_wrote_each_entry() {
        let mut f = fixture();
        run_to_gate(&mut f);
        let approver = DeviceKey::from_bytes(&f.approver.to_bytes());
        exec(
            &mut f,
            &approver,
            Command::Gate {
                step: id("go-migrate"),
                decision: Decision::Go,
                rationale: String::new(),
            },
            50,
        );
        let v = cockpit_view_at(&f.run, f.creator.device_id(), 1_800_000_100);
        let top = &v.history[0];
        assert_eq!(top.text, "Gate 3 decided: Go");
        assert_eq!(top.detail, None);
        assert!(!top.you);
        assert_eq!(top.author, f.approver.device_id().short());
        assert_eq!(top.at_unix, 1_800_000_050);
        assert!(v.history_summary.contains("2 devices"));
    }

    #[test]
    fn participants_show_role_and_you() {
        let f = fixture();
        let v = cockpit_view_at(&f.run, f.approver.device_id(), 1_800_000_100);
        assert_eq!(v.participants.len(), 2);
        assert!(v.participants[0].creator && !v.participants[0].you);
        assert!(v.participants[1].you);
        assert_eq!(v.participants[1].role, "operator");
        assert_eq!(v.me_short, f.approver.device_id().short());
    }

    #[test]
    fn agents_only_get_agent_steps() {
        let mut f = fixture();
        let agent = DeviceKey::generate();
        let k = DeviceKey::from_bytes(&f.creator.to_bytes());
        exec(
            &mut f,
            &k,
            Command::AddParticipant {
                recipient: None,
                device: agent.device_id(),
                role: Role::Agent,
            },
            5,
        );
        let v = cockpit_view_at(&f.run, agent.device_id(), 1_800_000_100);
        // The freeze step is not marked for agents, so only a note is possible.
        assert_eq!(row(&v, "freeze").actions, vec!["note"]);
        assert!(!v.can_invite && !v.can_cancel);
        assert!(v.participants.iter().any(|p| p.role == "agent" && p.you));
        let verify = row(&v, "verify");
        assert!(verify.agent);
    }

    #[test]
    fn stranger_gets_no_actions() {
        let f = fixture();
        let stranger = DeviceKey::generate();
        let v = cockpit_view_at(&f.run, stranger.device_id(), 1_800_000_100);
        assert!(v.steps.iter().all(|s| s.actions.is_empty()));
        assert!(!v.can_invite && !v.can_cancel);
    }

    #[test]
    fn cancelled_run_is_closed() {
        let mut f = fixture();
        let k = DeviceKey::from_bytes(&f.creator.to_bytes());
        exec(
            &mut f,
            &k,
            Command::Cancel {
                reason: "window missed".into(),
            },
            10,
        );
        let v = cockpit_view_at(&f.run, k.device_id(), 1_800_000_100);
        assert_eq!(v.cancelled.as_deref(), Some("window missed"));
        assert!(v.steps.iter().all(|s| s.actions.is_empty()));
        assert_eq!(row(&v, "freeze").sentence, "Cancelled with the run");
        assert!(!v.can_cancel);
        assert_eq!(v.history[0].text, "Run cancelled");
    }

    #[test]
    fn view_serializes_to_json() {
        let f = fixture();
        let v = cockpit_view_at(&f.run, f.creator.device_id(), 1_800_000_100);
        let json = serde_json::to_value(&v).expect("serializes");
        assert_eq!(json["counts"], "0 of 6 passed");
        assert_eq!(json["steps"][0]["kind"], "manual");
        assert_eq!(json["steps"][3]["exclusive"], true);
    }

    #[test]
    fn durations_read_naturally() {
        assert_eq!(duration_text(5), "5 sec");
        assert_eq!(duration_text(120), "2 min");
        assert_eq!(duration_text(3600), "1 h");
        assert_eq!(duration_text(3900), "1 h 5 min");
        assert_eq!(duration_text(-4), "0 sec");
    }

    #[test]
    fn sub_steps_are_shown_as_an_outline_and_groups_only_take_notes() {
        const NESTED: &str = include_str!("../../../fixtures/synthetic/release-with-substeps.yaml");
        let me = DeviceKey::generate();
        let mut run = Run::create(&me, Runbook::from_yaml(NESTED).expect("runbook"), at(0));
        let v = cockpit_view_at(&run, me.device_id(), 1_800_000_000);
        let outline: Vec<(&str, usize, &str)> = v
            .steps
            .iter()
            .map(|s| (s.outline.as_str(), s.depth, s.id.as_str()))
            .collect();
        assert_eq!(
            outline,
            [
                ("1", 0, "freeze"),
                ("2", 0, "prepare"),
                ("2.1", 1, "build"),
                ("2.2", 1, "checks"),
                ("2.2.1", 2, "disk"),
                ("2.2.2", 2, "replicas"),
                ("3", 0, "go-release"),
                ("4", 0, "deploy"),
            ]
        );
        // Groups are derived, so only the six executed steps count.
        assert_eq!(v.total, 6);
        let prepare = row(&v, "prepare");
        assert_eq!((prepare.kind, prepare.children), ("group", 2));
        assert_eq!(prepare.actions, ["note", "deviate"]);
        assert_eq!(row(&v, "disk").sentence, "Waiting on step 1");
        assert_eq!(row(&v, "go-release").sentence, "Waiting on step 2");

        run.execute(&me, start("freeze"), at(10)).unwrap();
        run.execute(&me, pass("freeze"), at(20)).unwrap();
        run.execute(&me, start("disk"), at(30)).unwrap();
        let v = cockpit_view_at(&run, me.device_id(), 1_800_000_000);
        assert_eq!(row(&v, "checks").state, "running");
        assert_eq!(row(&v, "checks").sentence, "0 of 2 sub-steps passed");
        assert_eq!(row(&v, "prepare").parent, None);
        assert_eq!(row(&v, "checks").parent.as_deref(), Some("prepare"));
    }
}
