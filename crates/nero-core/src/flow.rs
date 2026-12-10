//! The flow map: how the steps follow each other, drawn from their dependencies.
//!
//! A map shows one level at a time: the runbook's top-level steps, or the direct sub-steps of one
//! group. A group stands for everything inside it, so a dependency on a step deep inside another
//! group points at that group. Steps are placed in columns (a step's column is one more than the
//! furthest column it depends on) and, within a column, in file order. The whole runbook can also
//! be written as a Mermaid diagram, with groups as subgraphs.

use std::collections::HashMap;
use std::fmt::Write;

use crate::{Runbook, StepId, StepKind};

/// One step on a map.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub struct FlowNode {
    pub id: StepId,
    /// 0 for steps that wait for nothing on this level.
    pub column: usize,
    /// Position within its column, from 0, in file order.
    pub row: usize,
}

/// The map of one level.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub struct FlowLevel {
    /// The group whose sub-steps these are; `None` for the top level.
    pub group: Option<StepId>,
    pub nodes: Vec<FlowNode>,
    /// `(before, after)`: `after` waits for `before`. No duplicates, in file order of `after`.
    pub edges: Vec<(StepId, StepId)>,
}

/// The map of the direct sub-steps of `group`, or of the top level. Requires a validated runbook.
pub fn level(runbook: &Runbook, group: Option<&StepId>) -> FlowLevel {
    let members: Vec<&StepId> = runbook
        .steps
        .iter()
        .filter(|s| s.parent.as_ref() == group)
        .map(|s| &s.id)
        .collect();
    // Which member of this level stands for each step (itself or the group holding it).
    let mut owner: HashMap<&StepId, &StepId> = HashMap::new();
    for m in &members {
        owner.insert(m, m);
        for d in runbook.descendants(m) {
            if let Some(s) = runbook.step(&d) {
                owner.insert(&s.id, m);
            }
        }
    }
    let mut edges: Vec<(StepId, StepId)> = Vec::new();
    for m in &members {
        let mut inside = vec![(*m).clone()];
        inside.extend(runbook.descendants(m));
        for id in &inside {
            let Some(step) = runbook.step(id) else {
                continue;
            };
            for dep in &step.depends_on {
                if let Some(from) = owner.get(dep)
                    && from != m
                {
                    let edge = ((*from).clone(), (*m).clone());
                    if !edges.contains(&edge) {
                        edges.push(edge);
                    }
                }
            }
        }
    }
    // Columns by longest path; members come in an order where dependencies are placed first.
    let mut column: HashMap<&StepId, usize> = HashMap::new();
    let mut remaining: Vec<&StepId> = members.clone();
    while !remaining.is_empty() {
        let before = remaining.len();
        remaining.retain(|m| {
            let preds: Vec<&StepId> = edges.iter().filter(|e| &e.1 == *m).map(|e| &e.0).collect();
            if preds.iter().all(|p| column.contains_key(p)) {
                let c = preds.iter().map(|p| column[p] + 1).max().unwrap_or(0);
                column.insert(m, c);
                false
            } else {
                true
            }
        });
        if remaining.len() == before {
            break; // a cycle, only on an unvalidated runbook
        }
    }
    let mut rows: HashMap<usize, usize> = HashMap::new();
    let nodes = members
        .iter()
        .map(|m| {
            let c = column.get(m).copied().unwrap_or(0);
            let r = rows.entry(c).or_insert(0);
            let node = FlowNode {
                id: (*m).clone(),
                column: c,
                row: *r,
            };
            *r += 1;
            node
        })
        .collect();
    FlowLevel {
        group: group.cloned(),
        nodes,
        edges,
    }
}

/// The map of the top level and of every group, top level first, then groups in file order.
pub fn all_levels(runbook: &Runbook) -> Vec<FlowLevel> {
    std::iter::once(level(runbook, None))
        .chain(
            runbook
                .steps
                .iter()
                .filter(|s| s.kind == StepKind::Group)
                .map(|g| level(runbook, Some(&g.id))),
        )
        .collect()
}

/// Outline numbers as shown in the cockpit: "3" for the third top-level step, "3.1" for its first
/// sub-step.
pub fn outline(runbook: &Runbook) -> HashMap<StepId, String> {
    fn walk(
        rb: &Runbook,
        parent: Option<&StepId>,
        prefix: &str,
        out: &mut HashMap<StepId, String>,
    ) {
        let kids = rb.steps.iter().filter(|s| s.parent.as_ref() == parent);
        for (i, s) in kids.enumerate() {
            let label = format!("{prefix}{}", i + 1);
            walk(rb, Some(&s.id), &format!("{label}."), out);
            out.insert(s.id.clone(), label);
        }
    }
    let mut out = HashMap::new();
    walk(runbook, None, "", &mut out);
    out
}

/// The whole runbook as a Mermaid flowchart: groups as subgraphs, gates as diamonds, every
/// declared dependency as an arrow. Paste it into any Markdown viewer that draws Mermaid.
pub fn mermaid(runbook: &Runbook) -> String {
    let index: HashMap<&StepId, usize> = runbook
        .steps
        .iter()
        .enumerate()
        .map(|(i, s)| (&s.id, i))
        .collect();
    let labels = outline(runbook);
    let text = |id: &StepId, title: &str| {
        let label = format!("{} {}", labels.get(id).map_or("", String::as_str), title);
        label.replace('"', "#quot;")
    };
    let mut out = String::from("flowchart LR\n");
    fn emit(
        rb: &Runbook,
        parent: Option<&StepId>,
        depth: usize,
        index: &HashMap<&StepId, usize>,
        text: &dyn Fn(&StepId, &str) -> String,
        out: &mut String,
    ) {
        let pad = "  ".repeat(depth + 1);
        for s in rb.steps.iter().filter(|s| s.parent.as_ref() == parent) {
            let n = index[&s.id];
            let label = text(&s.id, &s.title);
            match s.kind {
                StepKind::Group => {
                    let _ = writeln!(out, "{pad}subgraph s{n}[\"{label}\"]");
                    emit(rb, Some(&s.id), depth + 1, index, text, out);
                    let _ = writeln!(out, "{pad}end");
                }
                StepKind::Gate => {
                    let _ = writeln!(out, "{pad}s{n}{{\"{label}\"}}");
                }
                _ => {
                    let _ = writeln!(out, "{pad}s{n}[\"{label}\"]");
                }
            }
        }
    }
    emit(runbook, None, 0, &index, &text, &mut out);
    for s in &runbook.steps {
        for dep in &s.depends_on {
            if let Some(from) = index.get(dep) {
                let _ = writeln!(out, "  s{from} --> s{}", index[&s.id]);
            }
        }
    }
    out
}
