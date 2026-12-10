//! Runbooks written in Markdown, readable on any Git host and editable in any editor.
//!
//! ````text
//! ---
//! id: 0193a5f0-0000-7000-8000-000000000001     runbook fields, as in YAML, without `steps`
//! title: Database migration
//! revision: 3
//! ---
//!
//! Any text: documentation, kept byte for byte.
//!
//! ## Take a backup {#backup}                     a step: heading with an id; ### for sub-steps
//!
//! ```nero                                        the step's fields, as in YAML
//! kind: shell
//! depends_on: [freeze]
//! ```
//!
//! ```sh                                          the first other code block: the command
//! pg_dump ...
//! ```
//! ````
//!
//! A heading without `{#id}`, tables, lists, images, HTML: documentation inside the section it is
//! in. [`RunbookDoc::render`] gives back the exact bytes it was parsed from, so a document edited
//! here and there by tools never loses what they do not understand.

use std::fmt::Write;

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::{DefinitionError, Risk, Runbook, RunbookId, StepDef, StepId, StepKind};

#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum MarkdownError {
    #[error(
        "a Markdown runbook starts with front matter: a line `---`, its fields (id, title, revision), and `---`"
    )]
    NoFrontMatter,
    #[error("front matter: {0}")]
    FrontMatter(String),
    #[error("the ```nero block at line {line}: {reason}")]
    Fields { line: usize, reason: String },
    #[error("the code block opened at line {0} is never closed")]
    Unclosed(usize),
    #[error(
        "step `{step}` at line {line} is a sub-step (one more #) but the step above it is not a group: give that step `kind: group`, or use fewer #"
    )]
    NotUnderGroup { step: String, line: usize },
    #[error(transparent)]
    Definition(#[from] DefinitionError),
}

/// The runbook's own fields, in the front matter.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Front {
    id: RunbookId,
    title: String,
    revision: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    agent_max_risk: Option<Risk>,
}

/// A step's fields, in its ```nero block. Defaults as in YAML, except `kind` (manual).
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Fields {
    #[serde(default = "manual")]
    kind: StepKind,
    #[serde(default, skip_serializing_if = "is_low")]
    risk: Risk,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    depends_on: Vec<StepId>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    exclusive: bool,
    #[serde(default = "yes", skip_serializing_if = "is_true")]
    distinct_approver: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    agent: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    agent_override: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    expected: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    rollback: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    fields: Vec<crate::FieldDef>,
}

fn manual() -> StepKind {
    StepKind::Manual
}
fn yes() -> bool {
    true
}
fn is_true(b: &bool) -> bool {
    *b
}
fn is_low(r: &Risk) -> bool {
    *r == Risk::Low
}

impl Default for Fields {
    fn default() -> Self {
        serde_norway::from_str("{}").expect("all fields have defaults")
    }
}

/// One step section: its heading level (2 for `##`), its definition without children, and the
/// exact text it was parsed from.
#[derive(Clone, Debug)]
struct StepSection {
    level: usize,
    line: usize,
    def: StepDef,
    raw: String,
}

#[derive(Clone, Debug)]
enum Section {
    Text(String),
    Step(Box<StepSection>),
}

/// A runbook document: what it means, and every byte it was written with.
#[derive(Clone, Debug)]
pub struct RunbookDoc {
    front: Front,
    front_raw: String,
    sections: Vec<Section>,
}

/// A line without its line break.
fn content(line: &str) -> &str {
    line.trim_end_matches(['\n', '\r'])
}

/// `(marker, length, info)` if the line opens or closes a fenced code block.
fn fence(line: &str) -> Option<(char, usize, &str)> {
    let t = content(line).trim_start();
    let marker = t.chars().next().filter(|c| *c == '`' || *c == '~')?;
    let len = t.chars().take_while(|c| *c == marker).count();
    (len >= 3).then(|| (marker, len, t[len..].trim()))
}

/// `(level, title, id)` if the line is a step heading: `## Title {#id}`.
fn step_heading(line: &str) -> Option<(usize, String, String)> {
    let t = content(line);
    let level = t.chars().take_while(|c| *c == '#').count();
    if !(2..=6).contains(&level) || !t[level..].starts_with(' ') {
        return None;
    }
    let rest = t[level..].trim();
    let open = rest.rfind("{#")?;
    let id = rest[open + 2..].strip_suffix('}')?;
    let valid = !id.is_empty()
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
    valid.then(|| (level, rest[..open].trim().to_owned(), id.to_owned()))
}

/// A fenced block inside a step section.
struct Block {
    info: String,
    body: String,
    line: usize,
}

impl RunbookDoc {
    /// Reads a Markdown runbook. Structure errors are reported here; rule errors (an unknown
    /// dependency, a cycle) by [`RunbookDoc::runbook`].
    pub fn parse(text: &str) -> Result<Self, MarkdownError> {
        let lines: Vec<&str> = text.split_inclusive('\n').collect();
        if lines.first().map(|l| content(l)) != Some("---") {
            return Err(MarkdownError::NoFrontMatter);
        }
        let close = lines[1..]
            .iter()
            .position(|l| content(l) == "---")
            .map(|i| i + 1)
            .ok_or(MarkdownError::NoFrontMatter)?;
        let front_yaml: String = lines[1..close].concat();
        let front: Front = serde_norway::from_str(&front_yaml)
            .map_err(|e| MarkdownError::FrontMatter(e.to_string()))?;
        let front_raw = lines[..=close].concat();

        let mut sections = Vec::new();
        let mut text_raw = String::new();
        let mut step: Option<(usize, usize, String, String, String, Vec<Block>)> = None;
        let mut open: Option<(char, usize, String, String, usize)> = None;

        let finish = |step: Option<(usize, usize, String, String, String, Vec<Block>)>,
                      sections: &mut Vec<Section>|
         -> Result<(), MarkdownError> {
            if let Some((level, line, title, id, raw, blocks)) = step {
                sections.push(Section::Step(Box::new(step_section(
                    level, line, title, id, raw, blocks,
                )?)));
            }
            Ok(())
        };

        for (i, line) in lines.iter().enumerate().skip(close + 1) {
            let number = i + 1;
            match &mut step {
                Some((.., raw, _)) => raw.push_str(line),
                None => text_raw.push_str(line),
            }
            if let Some((marker, len, info, body, start)) = &mut open {
                match fence(line) {
                    Some((m, l, rest)) if m == *marker && l >= *len && rest.is_empty() => {
                        if let Some((.., blocks)) = &mut step {
                            blocks.push(Block {
                                info: std::mem::take(info),
                                body: std::mem::take(body),
                                line: *start,
                            });
                        }
                        open = None;
                    }
                    _ => body.push_str(line),
                }
                continue;
            }
            if let Some((marker, len, info)) = fence(line) {
                open = Some((marker, len, info.to_owned(), String::new(), number));
                continue;
            }
            if let Some((level, title, id)) = step_heading(line) {
                // The heading line belongs to the new section, not the one before.
                match &mut step {
                    Some((.., raw, _)) => {
                        raw.truncate(raw.len() - line.len());
                    }
                    None => {
                        text_raw.truncate(text_raw.len() - line.len());
                    }
                }
                if !text_raw.is_empty() {
                    sections.push(Section::Text(std::mem::take(&mut text_raw)));
                }
                finish(step.take(), &mut sections)?;
                step = Some((level, number, title, id, (*line).to_owned(), Vec::new()));
            }
        }
        if let Some((.., start)) = open {
            return Err(MarkdownError::Unclosed(start));
        }
        if !text_raw.is_empty() {
            sections.push(Section::Text(text_raw));
        }
        finish(step, &mut sections)?;
        let doc = Self {
            front,
            front_raw,
            sections,
        };
        doc.check_nesting()?;
        Ok(doc)
    }

    fn check_nesting(&self) -> Result<(), MarkdownError> {
        let mut stack: Vec<(usize, StepKind)> = Vec::new();
        for s in self.steps() {
            while stack.last().is_some_and(|(level, _)| *level >= s.level) {
                stack.pop();
            }
            let fits = match stack.last() {
                None => s.level == 2,
                Some((level, kind)) => s.level == level + 1 && *kind == StepKind::Group,
            };
            if !fits {
                return Err(MarkdownError::NotUnderGroup {
                    step: s.def.id.to_string(),
                    line: s.line,
                });
            }
            stack.push((s.level, s.def.kind));
        }
        Ok(())
    }

    fn steps(&self) -> impl Iterator<Item = &StepSection> {
        self.sections.iter().filter_map(|s| match s {
            Section::Step(step) => Some(step.as_ref()),
            Section::Text(_) => None,
        })
    }

    /// The runbook this document describes, checked like a YAML runbook.
    pub fn runbook(&self) -> Result<Runbook, DefinitionError> {
        fn nest(steps: &[&StepSection], at: &mut usize, level: usize) -> Vec<StepDef> {
            let mut out = Vec::new();
            while let Some(s) = steps.get(*at) {
                if s.level < level {
                    break;
                }
                *at += 1;
                let mut def = s.def.clone();
                def.steps = nest(steps, at, level + 1);
                out.push(def);
            }
            out
        }
        let steps: Vec<&StepSection> = self.steps().collect();
        Runbook::from_authored(Runbook {
            id: self.front.id,
            title: self.front.title.clone(),
            revision: self.front.revision,
            agent_max_risk: self.front.agent_max_risk,
            steps: nest(&steps, &mut 0, 2),
        })
    }

    /// The document, exactly as it was parsed.
    pub fn render(&self) -> String {
        let mut out = self.front_raw.clone();
        for section in &self.sections {
            match section {
                Section::Text(raw) => out.push_str(raw),
                Section::Step(step) => out.push_str(&step.raw),
            }
        }
        out
    }

    /// A new document for `runbook`, in the canonical layout.
    pub fn from_runbook(runbook: &Runbook) -> Self {
        let front = Front {
            id: runbook.id,
            title: runbook.title.clone(),
            revision: runbook.revision,
            agent_max_risk: runbook.agent_max_risk,
        };
        let yaml = serde_norway::to_string(&front).expect("front matter serializes");
        let mut text = format!("---\n{yaml}---\n");
        let depth = |step: &StepDef| {
            let mut depth = 0;
            let mut parent = step.parent.as_ref();
            while let Some(p) = parent {
                depth += 1;
                parent = runbook
                    .steps
                    .iter()
                    .find(|s| &s.id == p)
                    .and_then(|s| s.parent.as_ref());
            }
            depth
        };
        for step in &runbook.steps {
            let fields = Fields {
                kind: step.kind,
                risk: step.risk,
                depends_on: step.depends_on.clone(),
                exclusive: step.exclusive,
                distinct_approver: step.distinct_approver,
                agent: step.agent,
                agent_override: step.agent_override.clone(),
                expected: step.expected.clone(),
                rollback: step.rollback.clone(),
                fields: step.fields.clone(),
            };
            let yaml = serde_norway::to_string(&fields).expect("fields serialize");
            let _ = write!(
                text,
                "\n{} {} {{#{}}}\n\n```nero\n{yaml}```\n",
                "#".repeat(2 + depth(step)),
                step.title,
                step.id
            );
            if let Some(command) = &step.command {
                let lang = match step.kind {
                    StepKind::Sql => "sql",
                    StepKind::Shell => "sh",
                    _ => "text",
                };
                let fence = if command.contains("```") {
                    "~~~~"
                } else {
                    "```"
                };
                let _ = write!(text, "\n{fence}{lang}\n{command}\n{fence}\n");
            }
        }
        Self::parse(&text).expect("a rendered runbook parses")
    }
}

fn step_section(
    level: usize,
    line: usize,
    title: String,
    id: String,
    raw: String,
    blocks: Vec<Block>,
) -> Result<StepSection, MarkdownError> {
    let fields = match blocks.iter().find(|b| b.info == "nero") {
        Some(block) => serde_norway::from_str::<Option<Fields>>(&block.body)
            .map_err(|e| MarkdownError::Fields {
                line: block.line,
                reason: e.to_string(),
            })?
            .unwrap_or_default(),
        None => Fields::default(),
    };
    let command = blocks.iter().find(|b| b.info != "nero").map(|b| {
        let body = b.body.replace("\r\n", "\n");
        body.strip_suffix('\n').unwrap_or(&body).to_owned()
    });
    let def = StepDef {
        id: StepId::from(id),
        title,
        kind: fields.kind,
        risk: fields.risk,
        depends_on: fields.depends_on,
        exclusive: fields.exclusive,
        distinct_approver: fields.distinct_approver,
        agent: fields.agent,
        agent_override: fields.agent_override,
        command,
        expected: fields.expected,
        rollback: fields.rollback,
        fields: fields.fields,
        steps: Vec::new(),
        parent: None,
    };
    Ok(StepSection {
        level,
        line,
        def,
        raw,
    })
}
