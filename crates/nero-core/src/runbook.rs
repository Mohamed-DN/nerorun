//! Runbook definitions: immutable per revision, validated on load.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::ids::{RunbookId, StepId};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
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
}

#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
#[serde(rename_all = "snake_case")]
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

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StepDef {
    pub id: StepId,
    pub title: String,
    pub kind: StepKind,
    #[serde(default)]
    pub risk: Risk,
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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub command: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expected: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rollback: Option<String>,
    /// Sub-steps, as written in the file (only for `kind: group`). Emptied when the runbook is
    /// loaded: children become top-level entries that name their `parent`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub steps: Vec<StepDef>,
    /// The group this step belongs to. Set when nested steps are flattened.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent: Option<StepId>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Runbook {
    pub id: RunbookId,
    pub title: String,
    pub revision: u32,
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
    #[error("step `{step}` depends on `{missing}`, which does not exist")]
    UnknownDependency { step: StepId, missing: StepId },
    #[error("dependency cycle between steps: {}", .0.iter().map(StepId::as_str).collect::<Vec<_>>().join(" → "))]
    Cycle(Vec<StepId>),
    #[error("group `{0}` has no steps")]
    EmptyGroup(StepId),
    #[error("step `{step}` is nested more than {max} levels deep")]
    TooDeep { step: StepId, max: usize },
    #[error("step `{0}` has sub-steps but is not a group (use `kind: group`)")]
    ChildrenOutsideGroup(StepId),
    #[error("step `{step}` names `{parent}` as its group, but `{parent}` is not a group")]
    ParentNotAGroup { step: StepId, parent: StepId },
}

impl Runbook {
    /// Parse and validate a runbook. Invalid runbooks never leave this function.
    ///
    /// Nested `steps:` of groups are flattened: every step becomes a top-level entry, children
    /// right after their group and naming it as `parent`. The flat form is what runs record.
    pub fn from_yaml(src: &str) -> Result<Self, DefinitionError> {
        let mut rb: Runbook =
            serde_norway::from_str(src).map_err(|e| DefinitionError::Parse(e.to_string()))?;
        let authored = std::mem::take(&mut rb.steps);
        flatten(authored, None, &mut rb.steps)?;
        rb.validate()?;
        Ok(rb)
    }

    pub fn validate(&self) -> Result<(), DefinitionError> {
        if self.steps.is_empty() {
            return Err(DefinitionError::NoSteps);
        }
        let mut seen = BTreeSet::new();
        for step in &self.steps {
            if !seen.insert(&step.id) {
                return Err(DefinitionError::DuplicateStep(step.id.clone()));
            }
            if !step.steps.is_empty() {
                return Err(DefinitionError::ChildrenOutsideGroup(step.id.clone()));
            }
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
