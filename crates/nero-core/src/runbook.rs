//! Runbook definitions: immutable per revision, validated on load.

use std::collections::{BTreeMap, BTreeSet};

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::ids::{RunbookId, StepId};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
/// What kind of step this is: `manual`, `shell`, `sql`, `gate`, `group` or `runbook`.
pub enum StepKind {
    /// Done by a person; the operator confirms the outcome.
    Manual,
    /// A shell command the operator copies and runs (M1 never executes it).
    Shell,
    /// A SQL statement the operator copies and runs.
    Sql,
    /// A GO / NO-GO decision by an approver.
    Gate,
    /// A container of sub-steps. Never executed: its state is derived from its children.
    Group,
    /// Done by running another runbook of the library (named in `runbook:`) in a run of its own;
    /// the step passes or fails with that run.
    Runbook,
}

/// The runbook a `kind: runbook` step runs: its id and the published revision.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct LinkedRunbook {
    pub id: crate::RunbookId,
    pub revision: u32,
}

#[derive(
    Clone,
    Copy,
    Debug,
    Default,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    Serialize,
    Deserialize,
    JsonSchema,
)]
#[serde(rename_all = "snake_case")]
/// How dangerous the step is: `low`, `medium` or `high`. Shown to the operator; it does not change the rules.
pub enum Risk {
    #[default]
    Low,
    Medium,
    High,
}

/// How deep sub-steps may nest. Keeps every walk of the tree short, whatever a stored runbook says.
pub const MAX_DEPTH: usize = 16;

fn default_true() -> bool {
    true
}

/// One step of a runbook. A step of `kind: group` holds sub-steps in `steps:`, to any depth.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct StepDef {
    /// Short identifier you choose, unique within the runbook (for example `backup`).
    pub id: StepId,
    /// What the operator sees in the step list.
    pub title: String,
    /// `manual`, `shell`, `sql`, `gate` (GO / NO-GO decision) or `group` (container of sub-steps).
    pub kind: StepKind,
    /// How dangerous the step is. Defaults to `low`.
    #[serde(default)]
    pub risk: Risk,
    /// Steps that must have passed before this one can start. A group passes its dependencies on to every sub-step.
    #[serde(default)]
    pub depends_on: Vec<StepId>,
    /// Only one actor at a time may run this step (claim required when synced).
    #[serde(default)]
    pub exclusive: bool,
    /// For gates: the approver must not be an executor of the steps the gate depends on.
    #[serde(default = "default_true")]
    pub distinct_approver: bool,
    /// An AI agent participant may execute this step (start, pass, fail, retry). Agents can never
    /// decide gates, skip, cancel or invite, whatever this flag says.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub agent: bool,
    /// Allows `agent: true` on this step above the runbook's `agent_max_risk`. Write why: it is
    /// shown to the operator and kept in every run of this revision.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agent_override: Option<String>,
    /// The command or statement shown to the operator. NERORUN never executes it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub command: Option<String>,
    /// What the operator should see when the step went well.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expected: Option<String>,
    /// How to undo the step if it has to be reverted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rollback: Option<String>,
    /// What the operator reads before and while doing the step, in Markdown: explanations, tables,
    /// lists, code to copy. In a Markdown runbook it is the text of the step's section; it is part
    /// of the signed runbook, so every run keeps the instructions its operators saw.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub instructions: Option<String>,
    /// Values the operator fills in when the step passes or fails (sizes, times, choices, checks).
    /// They are signed with the outcome. Not for gates or groups.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fields: Vec<FieldDef>,
    /// For a group that is a day of work (the day before, migration day): the date it is planned
    /// for, `YYYY-MM-DD`. Shown with the group; the run does not wait for it.
    #[schemars(with = "Option<String>", regex(pattern = r"^\d{4}-\d{2}-\d{2}$"))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub planned: Option<jiff::civil::Date>,
    /// For `kind: runbook`: the runbook of the library this step runs, by id and revision.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub runbook: Option<LinkedRunbook>,
    /// A final check: it becomes ready only when every other step has passed or was skipped, and
    /// a run with final checks closes only once they all passed. Never on a group, and no step
    /// may depend on it.
    #[serde(rename = "final", default, skip_serializing_if = "std::ops::Not::not")]
    pub is_final: bool,
    /// Sub-steps, as written in the file (only for `kind: group`, nesting to any depth, at most 16
    /// levels). Emptied when the runbook is loaded: children become top-level entries that name
    /// their `parent`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub steps: Vec<StepDef>,
    /// The group this step belongs to. Set when nested steps are flattened; authors never write
    /// it (nest the step under its group instead), so it is left out of the authoring schema.
    #[schemars(skip)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent: Option<StepId>,
}

/// A NERORUN runbook: a titled, versioned tree of steps.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Runbook {
    /// UUID that identifies this runbook across all its revisions. Keep it when you edit the file.
    pub id: RunbookId,
    /// Name of the procedure.
    pub title: String,
    /// Revision number; raise it when you change the steps so older runs stay tied to what they ran.
    pub revision: u32,
    /// The highest risk at which an AI agent may execute a step marked `agent: true` (default
    /// `medium`). A step above it needs `agent_override` with a reason.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agent_max_risk: Option<Risk>,
    /// Values the runbook needs from the people running it, used as `{{NAME}}` in commands,
    /// expected results, rollbacks and instructions, and filled during the run.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub variables: Vec<crate::VariableDef>,
    /// Questions and loose ends known when the runbook is written, to be settled before or during
    /// the change. In a run they are numbered from 1 and closed with who and when.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub open_points: Vec<String>,
    /// How the runbook looks: layout, which parts show, a cover, colours and icons. Changes how it
    /// is shown, never what a run records.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub design: Option<crate::design::Design>,
    /// The steps, in the order they are shown.
    pub steps: Vec<StepDef>,
}

#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum DefinitionError {
    #[error("runbook is not valid YAML: {0}")]
    Parse(String),
    #[error("runbook has no steps")]
    NoSteps,
    #[error("step id `{0}` is used more than once")]
    DuplicateStep(StepId),
    #[error("step `{step}`, field `{field}`: {reason}")]
    BadField {
        step: StepId,
        field: String,
        reason: String,
    },
    #[error("step `{step}` depends on `{missing}`, which does not exist")]
    UnknownDependency { step: StepId, missing: StepId },
    #[error("dependency cycle between steps: {}", .0.iter().map(StepId::as_str).collect::<Vec<_>>().join(" → "))]
    Cycle(Vec<StepId>),
    #[error("step `{step}` uses `{{{{{name}}}}}`, but the runbook declares no variable `{name}`")]
    UnknownVariable { step: StepId, name: String },
    #[error("variable `{name}`: {reason}")]
    BadVariable { name: String, reason: String },
    #[error(
        "step `{0}` is `kind: runbook` but names no runbook: add `runbook: {{id: ..., revision: ...}}`"
    )]
    LinkMissing(StepId),
    #[error("step `{0}` names a runbook to run, but only `kind: runbook` steps do")]
    LinkOnWrongKind(StepId),
    #[error(
        "step `{step}` depends on `{on}`, a final check: final checks come after every other step"
    )]
    DependsOnFinal { step: StepId, on: StepId },
    #[error("group `{0}` is marked final: mark its last sub-steps `final: true` instead")]
    FinalGroup(StepId),
    #[error("design, `{field}`: {reason}")]
    BadDesign { field: String, reason: String },
    #[error("open point {0} is empty")]
    EmptyOpenPoint(usize),
    #[error("step `{0}` has a planned date, but only groups have one (use `kind: group`)")]
    PlannedNotAGroup(StepId),
    #[error("group `{0}` has no steps")]
    EmptyGroup(StepId),
    #[error("step `{step}` is nested more than {max} levels deep")]
    TooDeep { step: StepId, max: usize },
    #[error("step `{0}` has sub-steps but is not a group (use `kind: group`)")]
    ChildrenOutsideGroup(StepId),
    #[error("step `{step}` names `{parent}` as its group, but `{parent}` is not a group")]
    ParentNotAGroup { step: StepId, parent: StepId },
    #[error(
        "step `{step}` is `{risk:?}` risk and marked `agent: true`, above `agent_max_risk: {max:?}`; lower the risk, remove `agent`, or add `agent_override: <why>`"
    )]
    AgentAboveRisk { step: StepId, risk: Risk, max: Risk },
}

impl Runbook {
    /// The JSON Schema of a runbook file as authors write it, pretty-printed with a trailing
    /// newline. Derived from the types, so it cannot drift; `parent` is not part of it.
    pub fn authoring_schema() -> String {
        let schema = schemars::schema_for!(Runbook);
        let mut out = serde_json::to_string_pretty(&schema).expect("a schema is valid JSON");
        out.push('\n');
        out
    }

    /// Parse and validate a runbook. Invalid runbooks never leave this function.
    ///
    /// Nested `steps:` of groups are flattened: every step becomes a top-level entry, children
    /// right after their group and naming it as `parent`. The flat form is what runs record.
    pub fn from_yaml(src: &str) -> Result<Self, DefinitionError> {
        let rb: Runbook =
            serde_norway::from_str(src).map_err(|e| DefinitionError::Parse(e.to_string()))?;
        Self::from_authored(rb)
    }

    /// The runbook as an author writes it in YAML: sub-steps nested under their group again.
    pub fn to_authored_yaml(&self) -> String {
        fn children(all: &[StepDef], parent: Option<&StepId>) -> Vec<StepDef> {
            all.iter()
                .filter(|s| s.parent.as_ref() == parent)
                .map(|s| {
                    let mut s = s.clone();
                    s.parent = None;
                    s.steps = children(all, Some(&s.id));
                    s
                })
                .collect()
        }
        let mut authored = self.clone();
        authored.steps = children(&self.steps, None);
        serde_norway::to_string(&authored).expect("a runbook serializes")
    }

    /// Checks a runbook as an author wrote it (sub-steps nested under their group) and flattens
    /// it. The one path every file format goes through.
    pub fn from_authored(mut rb: Runbook) -> Result<Self, DefinitionError> {
        let authored = std::mem::take(&mut rb.steps);
        flatten(authored, None, &mut rb.steps)?;
        rb.validate()?;
        rb.check_agent_risk()?;
        Ok(rb)
    }

    pub fn validate(&self) -> Result<(), DefinitionError> {
        if self.steps.is_empty() {
            return Err(DefinitionError::NoSteps);
        }
        if let Some(design) = &self.design {
            design.validate()?;
        }
        let mut seen = BTreeSet::new();
        for step in &self.steps {
            if !seen.insert(&step.id) {
                return Err(DefinitionError::DuplicateStep(step.id.clone()));
            }
            if !step.steps.is_empty() {
                return Err(DefinitionError::ChildrenOutsideGroup(step.id.clone()));
            }
            step.check_fields()?;
        }
        for step in &self.steps {
            if let Some(missing) = step.depends_on.iter().find(|d| !seen.contains(d)) {
                return Err(DefinitionError::UnknownDependency {
                    step: step.id.clone(),
                    missing: missing.clone(),
                });
            }
            if let Some(parent) = &step.parent {
                match self.step(parent) {
                    Some(p) if p.kind == StepKind::Group => {}
                    _ => {
                        return Err(DefinitionError::ParentNotAGroup {
                            step: step.id.clone(),
                            parent: parent.clone(),
                        });
                    }
                }
            }
            match (step.kind == StepKind::Runbook, step.runbook.is_some()) {
                (true, false) => return Err(DefinitionError::LinkMissing(step.id.clone())),
                (false, true) => return Err(DefinitionError::LinkOnWrongKind(step.id.clone())),
                _ => {}
            }
            if step.is_final && step.kind == StepKind::Group {
                return Err(DefinitionError::FinalGroup(step.id.clone()));
            }
            if let Some(on) = step
                .depends_on
                .iter()
                .find(|d| self.step(d).is_some_and(|d| d.is_final))
                && !step.is_final
            {
                return Err(DefinitionError::DependsOnFinal {
                    step: step.id.clone(),
                    on: on.clone(),
                });
            }
            if step.planned.is_some() && step.kind != StepKind::Group {
                return Err(DefinitionError::PlannedNotAGroup(step.id.clone()));
            }
            if step.kind == StepKind::Group && self.children(&step.id).is_empty() {
                return Err(DefinitionError::EmptyGroup(step.id.clone()));
            }
        }
        // A stored runbook names parents directly; a loop there would make every walk up or down
        // the tree endless, so it is refused before anything walks it.
        for step in &self.steps {
            let mut chain = vec![step.id.clone()];
            let mut parent = step.parent.clone();
            while let Some(p) = parent {
                if chain.contains(&p) {
                    chain.push(p);
                    return Err(DefinitionError::Cycle(chain));
                }
                if chain.len() > MAX_DEPTH {
                    return Err(DefinitionError::TooDeep {
                        step: step.id.clone(),
                        max: MAX_DEPTH,
                    });
                }
                parent = self.step(&p).and_then(|s| s.parent.clone());
                chain.push(p);
            }
        }
        if let Some(cycle) = self.find_cycle() {
            return Err(DefinitionError::Cycle(cycle));
        }
        self.check_variables()
    }

    fn check_variables(&self) -> Result<(), DefinitionError> {
        if let Some(i) = self.open_points.iter().position(|p| p.trim().is_empty()) {
            return Err(DefinitionError::EmptyOpenPoint(i + 1));
        }
        let mut seen = std::collections::HashSet::new();
        for v in &self.variables {
            let bad = |reason: &str| DefinitionError::BadVariable {
                name: v.id.clone(),
                reason: reason.to_owned(),
            };
            if !crate::variables::valid_name(&v.id) {
                return Err(bad(
                    "use a letter or `_` first, then letters, digits and `_`",
                ));
            }
            if !seen.insert(v.id.as_str()) {
                return Err(bad("declared more than once"));
            }
        }
        for step in &self.steps {
            // Instructions may quote `{{...}}` as text; only the parts the operator acts on must
            // name declared variables.
            for name in step.checked_variables() {
                if !seen.contains(name) {
                    return Err(DefinitionError::UnknownVariable {
                        step: step.id.clone(),
                        name: name.to_owned(),
                    });
                }
            }
        }
        Ok(())
    }

    /// The ceiling for agent steps: `agent_max_risk`, or `medium` when the runbook does not say.
    pub fn agent_max_risk(&self) -> Risk {
        self.agent_max_risk.unwrap_or(Risk::Medium)
    }

    /// Authoring rule, checked when a runbook is loaded from a file, not on stored runs: an agent
    /// step above the ceiling needs a written override.
    pub fn check_agent_risk(&self) -> Result<(), DefinitionError> {
        let max = self.agent_max_risk();
        for s in &self.steps {
            let overridden = s
                .agent_override
                .as_deref()
                .is_some_and(|w| !w.trim().is_empty());
            if s.agent && s.risk > max && !overridden {
                return Err(DefinitionError::AgentAboveRisk {
                    step: s.id.clone(),
                    risk: s.risk,
                    max,
                });
            }
        }
        Ok(())
    }

    pub fn step(&self, id: &StepId) -> Option<&StepDef> {
        self.steps.iter().find(|s| &s.id == id)
    }

    /// The direct sub-steps of `group`, in file order.
    pub fn children(&self, group: &StepId) -> Vec<&StepDef> {
        self.steps
            .iter()
            .filter(|s| s.parent.as_ref() == Some(group))
            .collect()
    }

    /// All sub-steps of `group`, at any depth.
    pub fn descendants(&self, group: &StepId) -> Vec<StepId> {
        let mut out: Vec<StepId> = Vec::new();
        let mut stack = vec![group.clone()];
        while let Some(id) = stack.pop() {
            for child in self.children(&id) {
                // Guard against a looped hierarchy even before validation has run.
                if &child.id != group && !out.contains(&child.id) {
                    out.push(child.id.clone());
                    stack.push(child.id.clone());
                }
            }
        }
        out
    }

    /// What must come before each step: its dependencies; for a dependency that is a group, also
    /// everything inside it; and its own group, which opens before its children.
    fn prerequisites(&self) -> BTreeMap<&StepId, Vec<StepId>> {
        self.steps
            .iter()
            .map(|s| {
                let mut pre: Vec<StepId> = Vec::new();
                for dep in &s.depends_on {
                    pre.push(dep.clone());
                    pre.extend(self.descendants(dep));
                }
                pre.extend(s.parent.iter().cloned());
                (&s.id, pre)
            })
            .collect()
    }

    /// Steps in an order where every step comes after all of its prerequisites (dependencies,
    /// everything inside a group it depends on, and its own group). Ties keep the order of the
    /// file, so children follow their group. Requires a validated (acyclic) runbook.
    pub fn topological_order(&self) -> Vec<&StepDef> {
        let pre = self.prerequisites();
        let mut done: BTreeSet<&StepId> = BTreeSet::new();
        let mut out = Vec::with_capacity(self.steps.len());
        while out.len() < self.steps.len() {
            let before = out.len();
            for step in &self.steps {
                if !done.contains(&step.id) && pre[&step.id].iter().all(|d| done.contains(d)) {
                    done.insert(&step.id);
                    out.push(step);
                }
            }
            if out.len() == before {
                break; // cycle: only reachable on an unvalidated runbook
            }
        }
        out
    }

    pub fn content_hash(&self) -> blake3::Hash {
        let json = serde_json::to_vec(self).expect("runbook serializes");
        blake3::hash(&json)
    }

    /// Returns the steps of one cycle, if any (iterative three-colour DFS).
    fn find_cycle(&self) -> Option<Vec<StepId>> {
        #[derive(Clone, Copy, PartialEq)]
        enum Colour {
            White,
            Grey,
            Black,
        }
        let deps = self.prerequisites();
        let mut colour: BTreeMap<&StepId, Colour> =
            self.steps.iter().map(|s| (&s.id, Colour::White)).collect();

        for root in &self.steps {
            if colour[&root.id] != Colour::White {
                continue;
            }
            // Stack of (node, index of next dependency to visit); `path` mirrors the grey nodes.
            let mut stack: Vec<(&StepId, usize)> = vec![(&root.id, 0)];
            let mut path: Vec<&StepId> = vec![&root.id];
            colour.insert(&root.id, Colour::Grey);
            while let Some(&(node, next)) = stack.last() {
                let node_deps = &deps[node];
                if next < node_deps.len() {
                    let dep = &node_deps[next];
                    if let Some(top) = stack.last_mut() {
                        top.1 += 1;
                    }
                    match colour[dep] {
                        Colour::White => {
                            colour.insert(dep, Colour::Grey);
                            stack.push((dep, 0));
                            path.push(dep);
                        }
                        Colour::Grey => {
                            let start = path.iter().position(|p| *p == dep).unwrap_or(0);
                            return Some(path[start..].iter().map(|s| (*s).clone()).collect());
                        }
                        Colour::Black => {}
                    }
                } else {
                    colour.insert(node, Colour::Black);
                    stack.pop();
                    path.pop();
                }
            }
        }
        None
    }
}

/// Moves nested steps to the top level, each right after its group and naming it as parent.
fn flatten(
    steps: Vec<StepDef>,
    parent: Option<&StepId>,
    out: &mut Vec<StepDef>,
) -> Result<(), DefinitionError> {
    for mut step in steps {
        let children = std::mem::take(&mut step.steps);
        if !children.is_empty() && step.kind != StepKind::Group {
            return Err(DefinitionError::ChildrenOutsideGroup(step.id));
        }
        if parent.is_some() {
            step.parent = parent.cloned();
        }
        let id = step.id.clone();
        out.push(step);
        flatten(children, Some(&id), out)?;
    }
    Ok(())
}

/// What kind of value a step field holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum FieldKind {
    /// Free text, one or more lines.
    Text,
    /// A decimal number, such as `42` or `12.5`.
    Number,
    /// A moment in time, RFC 3339 (`2026-12-10T10:00:00Z`).
    Datetime,
    /// One of `choices`.
    Choice,
    /// `true` or `false`.
    Checkbox,
    /// An item of a checklist, `true` when ticked: a required one must be ticked for the step to
    /// pass (a required checkbox only has to be answered).
    Task,
}

/// A value the operator fills in on a step (see [`StepDef::fields`]).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FieldDef {
    /// Short identifier, unique within the step: letters, digits, `-` and `_`.
    pub id: String,
    /// What the operator sees.
    pub label: String,
    pub kind: FieldKind,
    /// The step cannot pass without it (a failed attempt may leave it empty).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub required: bool,
    /// The allowed values, for `kind: choice` only.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub choices: Vec<String>,
}

/// The longest field value accepted, in bytes.
pub const MAX_FIELD_VALUE: usize = 4096;

impl FieldDef {
    /// Whether `value` is a valid value of this field; the reason if not.
    pub fn check(&self, value: &str) -> Result<(), String> {
        if value.len() > MAX_FIELD_VALUE {
            return Err(format!("longer than {MAX_FIELD_VALUE} bytes"));
        }
        match self.kind {
            FieldKind::Text => Ok(()),
            FieldKind::Number => match value.trim().parse::<f64>() {
                Ok(n) if n.is_finite() => Ok(()),
                _ => Err(format!("`{value}` is not a number")),
            },
            FieldKind::Datetime => value
                .parse::<jiff::Timestamp>()
                .map(|_| ())
                .map_err(|_| format!("`{value}` is not a time like 2026-12-10T10:00:00Z")),
            FieldKind::Choice => {
                if self.choices.iter().any(|c| c == value) {
                    Ok(())
                } else {
                    Err(format!(
                        "`{value}` is not one of: {}",
                        self.choices.join(", ")
                    ))
                }
            }
            FieldKind::Checkbox | FieldKind::Task => match value {
                "true" | "false" => Ok(()),
                _ => Err(format!("`{value}` is not true or false")),
            },
        }
    }

    fn check_definition(&self, step: &StepDef) -> Result<(), DefinitionError> {
        let bad = |reason: &str| DefinitionError::BadField {
            step: step.id.clone(),
            field: self.id.clone(),
            reason: reason.to_owned(),
        };
        let valid_id = !self.id.is_empty()
            && self.id.len() <= 64
            && self
                .id
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
        if !valid_id {
            return Err(bad("the id may hold only letters, digits, - and _"));
        }
        match (self.kind, self.choices.is_empty()) {
            (FieldKind::Choice, true) => Err(bad("a choice field needs choices")),
            (FieldKind::Choice, false) => Ok(()),
            (_, false) => Err(bad("only a choice field has choices")),
            (_, true) => Ok(()),
        }
    }
}

impl StepDef {
    /// The variables the step's command, expected result and rollback use.
    fn checked_variables(&self) -> Vec<&str> {
        let mut out: Vec<&str> = Vec::new();
        for text in [&self.command, &self.expected, &self.rollback]
            .into_iter()
            .flatten()
        {
            for name in crate::variables::names(text) {
                if !out.contains(&name) {
                    out.push(name);
                }
            }
        }
        out
    }

    /// The variables the step uses anywhere (command, expected result, rollback, instructions),
    /// in order of first use.
    pub fn variables_used(&self) -> Vec<&str> {
        let mut out = self.checked_variables();
        if let Some(text) = &self.instructions {
            for name in crate::variables::names(text) {
                if !out.contains(&name) {
                    out.push(name);
                }
            }
        }
        out
    }
    /// Checks the field definitions of this step.
    fn check_fields(&self) -> Result<(), DefinitionError> {
        if !self.fields.is_empty() && matches!(self.kind, StepKind::Gate | StepKind::Group) {
            return Err(DefinitionError::BadField {
                step: self.id.clone(),
                field: self.fields[0].id.clone(),
                reason: "gates and groups have no fields".into(),
            });
        }
        let mut seen = BTreeSet::new();
        for field in &self.fields {
            field.check_definition(self)?;
            if !seen.insert(&field.id) {
                return Err(DefinitionError::BadField {
                    step: self.id.clone(),
                    field: field.id.clone(),
                    reason: "used more than once".into(),
                });
            }
        }
        Ok(())
    }

    /// Checks values given for this step's fields. With `outcome_passed`, every required field
    /// must be there.
    pub fn check_values(
        &self,
        values: &std::collections::BTreeMap<String, String>,
        outcome_passed: bool,
    ) -> Result<(), (String, String)> {
        for (id, value) in values {
            let field = self
                .fields
                .iter()
                .find(|f| &f.id == id)
                .ok_or_else(|| (id.clone(), "this step has no such field".to_owned()))?;
            field.check(value).map_err(|reason| (id.clone(), reason))?;
        }
        if outcome_passed
            && let Some(missing) = self
                .fields
                .iter()
                .find(|f| f.required && !values.contains_key(&f.id))
        {
            return Err((missing.id.clone(), "required to pass the step".to_owned()));
        }
        if outcome_passed
            && let Some(unticked) = self.fields.iter().find(|f| {
                f.required
                    && f.kind == FieldKind::Task
                    && values.get(&f.id).map(String::as_str) != Some("true")
            })
        {
            return Err((
                unticked.id.clone(),
                "must be ticked to pass the step".to_owned(),
            ));
        }
        Ok(())
    }
}
