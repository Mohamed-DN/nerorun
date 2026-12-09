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
}

impl Runbook {
    /// Parse and validate a runbook. Invalid runbooks never leave this function.
    pub fn from_yaml(src: &str) -> Result<Self, DefinitionError> {
        let rb: Runbook =
            serde_norway::from_str(src).map_err(|e| DefinitionError::Parse(e.to_string()))?;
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
        }
        for step in &self.steps {
            if let Some(missing) = step.depends_on.iter().find(|d| !seen.contains(d)) {
                return Err(DefinitionError::UnknownDependency {
                    step: step.id.clone(),
                    missing: missing.clone(),
                });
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

    /// Steps in an order where every step comes after all of its dependencies.
    /// Ties keep the order of the file. Requires a validated (acyclic) runbook.
    pub fn topological_order(&self) -> Vec<&StepDef> {
        let mut done: BTreeSet<&StepId> = BTreeSet::new();
        let mut out = Vec::with_capacity(self.steps.len());
        while out.len() < self.steps.len() {
            let before = out.len();
            for step in &self.steps {
                if !done.contains(&step.id) && step.depends_on.iter().all(|d| done.contains(d)) {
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

    /// BLAKE3 over the canonical JSON encoding. Two runbooks with the same content have the same
    /// hash on every platform; runs record it to prove which revision they executed.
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
        let deps: BTreeMap<&StepId, &Vec<StepId>> =
            self.steps.iter().map(|s| (&s.id, &s.depends_on)).collect();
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
                let node_deps = deps[node];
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
