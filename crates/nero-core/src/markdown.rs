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
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    variables: Vec<crate::VariableDef>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    open_points: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    design: Option<crate::design::Design>,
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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    planned: Option<jiff::civil::Date>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    runbook: Option<crate::LinkedRunbook>,
    #[serde(rename = "final", default, skip_serializing_if = "std::ops::Not::not")]
    is_final: bool,
    /// A file holding this group's sub-steps (see [`crate::parts`]). Kept as written; joining
    /// the parts replaces it with the sub-steps.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    include: Option<String>,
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
    /// Everything in the section but its heading, fields block and command block.
    notes: String,
    /// The info string of the command block (`sh`, `sql`...).
    command_lang: String,
    /// The part file named in the fields block, if any.
    include: Option<String>,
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
pub(crate) fn content(line: &str) -> &str {
    line.trim_end_matches(['\n', '\r'])
}

/// `(marker, length, info)` if the line opens or closes a fenced code block.
pub(crate) fn fence(line: &str) -> Option<(char, usize, &str)> {
    let t = content(line).trim_start();
    let marker = t.chars().next().filter(|c| *c == '`' || *c == '~')?;
    let len = t.chars().take_while(|c| *c == marker).count();
    (len >= 3).then(|| (marker, len, t[len..].trim()))
}

/// `(level, title, id)` if the line is a step heading: `## Title {#id}`.
pub(crate) fn step_heading(line: &str) -> Option<(usize, String, String)> {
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

/// A step section being read.
struct Pending {
    level: usize,
    line: usize,
    title: String,
    id: String,
    raw: String,
    blocks: Vec<Block>,
    notes: String,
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
        let mut step: Option<Pending> = None;
        // An open code block: marker, length, info, body, first line, its raw lines.
        let mut open: Option<(char, usize, String, String, usize, String)> = None;

        let finish =
            |step: Option<Pending>, sections: &mut Vec<Section>| -> Result<(), MarkdownError> {
                if let Some(p) = step {
                    sections.push(Section::Step(Box::new(step_section(p)?)));
                }
                Ok(())
            };

        for (i, line) in lines.iter().enumerate().skip(close + 1) {
            let number = i + 1;
            match &mut step {
                Some(p) => p.raw.push_str(line),
                None => text_raw.push_str(line),
            }
            if let Some((marker, len, info, body, start, fence_raw)) = &mut open {
                fence_raw.push_str(line);
                match fence(line) {
                    Some((m, l, rest)) if m == *marker && l >= *len && rest.is_empty() => {
                        if let Some(p) = &mut step {
                            // The first ```nero block and the first other block are the step's
                            // fields and command; any further block is part of its notes, and so
                            // is a block marked `note` (```` ```sql note ````), wherever it is.
                            let is_fields = info == "nero";
                            if !is_fields && info.split_whitespace().any(|w| w == "note") {
                                p.notes.push_str(fence_raw);
                                open = None;
                                continue;
                            }
                            let taken = p.blocks.iter().any(|b| (b.info == "nero") == is_fields);
                            if taken {
                                p.notes.push_str(fence_raw);
                            }
                            p.blocks.push(Block {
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
                open = Some((
                    marker,
                    len,
                    info.to_owned(),
                    String::new(),
                    number,
                    (*line).to_owned(),
                ));
                continue;
            }
            if let Some((level, title, id)) = step_heading(line) {
                // The heading line belongs to the new section, not the one before.
                match &mut step {
                    Some(p) => p.raw.truncate(p.raw.len() - line.len()),
                    None => text_raw.truncate(text_raw.len() - line.len()),
                }
                if !text_raw.is_empty() {
                    sections.push(Section::Text(std::mem::take(&mut text_raw)));
                }
                finish(step.take(), &mut sections)?;
                step = Some(Pending {
                    level,
                    line: number,
                    title,
                    id,
                    raw: (*line).to_owned(),
                    blocks: Vec::new(),
                    notes: String::new(),
                });
                continue;
            }
            if let Some(p) = &mut step {
                p.notes.push_str(line);
            }
        }
        if let Some((.., start, _)) = open {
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
            variables: self.front.variables.clone(),
            open_points: self.front.open_points.clone(),
            design: self.front.design.clone(),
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
            variables: runbook.variables.clone(),
            open_points: runbook.open_points.clone(),
            design: runbook.design.clone(),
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
                is_final: step.is_final,
                agent: step.agent,
                agent_override: step.agent_override.clone(),
                expected: step.expected.clone(),
                rollback: step.rollback.clone(),
                fields: step.fields.clone(),
                planned: step.planned,
                runbook: step.runbook,
                include: None,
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
            if let Some(instructions) = &step.instructions {
                let instructions = tidy(instructions);
                // Without a command, a code block in the instructions would be read back as one.
                let instructions = if step.command.is_none() {
                    mark_as_notes(&instructions)
                } else {
                    instructions
                };
                let _ = write!(text, "\n{instructions}\n");
            }
        }
        Self::parse(&text).expect("a rendered runbook parses")
    }
}

fn step_section(p: Pending) -> Result<StepSection, MarkdownError> {
    let Pending {
        level,
        line,
        title,
        id,
        raw,
        blocks,
        notes,
    } = p;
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
    let fields_include = fields.include.clone();
    let def = StepDef {
        id: StepId::from(id),
        title,
        kind: fields.kind,
        risk: fields.risk,
        depends_on: fields.depends_on,
        exclusive: fields.exclusive,
        distinct_approver: fields.distinct_approver,
        is_final: fields.is_final,
        agent: fields.agent,
        agent_override: fields.agent_override,
        command,
        expected: fields.expected,
        rollback: fields.rollback,
        instructions: Some(tidy(&notes)).filter(|n| !n.is_empty()),
        fields: fields.fields,
        planned: fields.planned,
        runbook: fields.runbook,
        steps: Vec::new(),
        parent: None,
    };
    let command_lang = blocks
        .iter()
        .find(|b| b.info != "nero")
        .map(|b| b.info.clone())
        .unwrap_or_default();
    Ok(StepSection {
        level,
        line,
        def,
        raw,
        notes: tidy(&notes),
        command_lang,
        include: fields_include,
    })
}

/// Marks every code block of `text` as `note`, so none can be taken for a step's command.
fn mark_as_notes(text: &str) -> String {
    let mut out = String::new();
    let mut open: Option<String> = None;
    for line in text.split('\n') {
        let trimmed = line.trim_start();
        let fence: String = trimmed
            .chars()
            .take_while(|c| *c == '`' || *c == '~')
            .collect();
        match &open {
            None if fence.len() >= 3 => {
                let info = trimmed[fence.len()..].trim();
                let marked = if info.split_whitespace().any(|w| w == "note") {
                    line.to_owned()
                } else if info.is_empty() {
                    format!("{line}text note")
                } else {
                    format!("{line} note")
                };
                out.push_str(&marked);
                open = Some(fence);
            }
            Some(f)
                if fence.starts_with(f.as_str()) && trimmed[fence.len()..].trim().is_empty() =>
            {
                out.push_str(line);
                open = None;
            }
            _ => out.push_str(line),
        }
        out.push('\n');
    }
    out.pop();
    out
}

/// Notes as the editor shows them: no blank lines around, `\n` line ends.
fn tidy(notes: &str) -> String {
    let notes = notes.replace("\r\n", "\n");
    notes.trim_matches('\n').trim_end().to_owned()
}

/// A runbook document as the cockpit's editor works on it: the runbook's own fields, the
/// introduction (Markdown before the first step) and the steps in order. See
/// [`RunbookDoc::to_edit`] and [`RunbookDoc::apply_edit`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EditDoc {
    pub id: RunbookId,
    pub title: String,
    pub revision: u32,
    #[serde(default)]
    pub agent_max_risk: Option<Risk>,
    /// How the runbook looks; `None` is the plain look.
    #[serde(default)]
    pub design: Option<crate::design::Design>,
    /// Markdown before the first step, exactly as written.
    pub intro: String,
    pub steps: Vec<EditStep>,
}

/// One step in the editor.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EditStep {
    /// 0 for a top-level step, 1 for a sub-step of the group above, and so on.
    pub depth: usize,
    /// The step's definition; `steps` and `parent` are ignored (nesting comes from `depth`).
    pub def: StepDef,
    /// The language of the command block (`sh`, `sql`, `text`...).
    #[serde(default)]
    pub command_lang: String,
    /// Markdown shown with the step: explanations, tables, images, links.
    #[serde(default)]
    pub notes: String,
    /// For a group whose sub-steps live in another file: that file (`parts/export.md`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub include: Option<String>,
}

impl StepSection {
    fn to_edit(&self) -> EditStep {
        EditStep {
            depth: self.level - 2,
            // The editor keeps the instructions in `notes`, the text it edits.
            def: StepDef {
                instructions: None,
                ..self.def.clone()
            },
            command_lang: self.command_lang.clone(),
            notes: self.notes.clone(),
            include: self.include.clone(),
        }
    }
}

/// The canonical text of one step section.
fn render_step(step: &EditStep) -> String {
    let def = &step.def;
    let fields = Fields {
        kind: def.kind,
        risk: def.risk,
        depends_on: def.depends_on.clone(),
        exclusive: def.exclusive,
        distinct_approver: def.distinct_approver,
        is_final: def.is_final,
        agent: def.agent,
        agent_override: def.agent_override.clone(),
        expected: def.expected.clone(),
        rollback: def.rollback.clone(),
        fields: def.fields.clone(),
        planned: def.planned,
        runbook: def.runbook,
        include: step.include.clone(),
    };
    let yaml = serde_norway::to_string(&fields).expect("fields serialize");
    let yaml = if yaml.trim() == "{}" {
        String::new()
    } else {
        yaml
    };
    let title = def.title.replace(['\n', '\r'], " ");
    let mut text = format!(
        "{} {} {{#{}}}\n\n```nero\n{yaml}```\n",
        "#".repeat(2 + step.depth),
        title.trim(),
        def.id
    );
    if let Some(command) = &def.command {
        let lang = match step.command_lang.trim() {
            "" => match def.kind {
                StepKind::Sql => "sql",
                StepKind::Shell => "sh",
                _ => "text",
            },
            lang => lang,
        };
        let fence = if command.contains("```") {
            "~~~~"
        } else {
            "```"
        };
        let _ = write!(
            text,
            "\n{fence}{lang}\n{}\n{fence}\n",
            command.trim_end_matches('\n')
        );
    }
    let notes = tidy(&step.notes);
    if !notes.is_empty() {
        let _ = write!(text, "\n{notes}\n");
    }
    text.push('\n');
    text
}

impl RunbookDoc {
    /// The document as the editor shows it.
    pub fn to_edit(&self) -> EditDoc {
        let intro = match self.sections.first() {
            Some(Section::Text(raw)) => raw.clone(),
            _ => String::new(),
        };
        EditDoc {
            id: self.front.id,
            title: self.front.title.clone(),
            revision: self.front.revision,
            agent_max_risk: self.front.agent_max_risk,
            design: self.front.design.clone(),
            intro,
            steps: self.steps().map(StepSection::to_edit).collect(),
        }
    }

    /// The document after the editor's changes. What did not change keeps its exact bytes: the
    /// front matter, the introduction, and every step equal to one of this document's steps.
    /// Changed or new steps are written in the canonical layout. Fails on a structure the
    /// Markdown form cannot hold (for example a sub-step under a step that is not a group).
    pub fn apply_edit(&self, edit: &EditDoc) -> Result<RunbookDoc, MarkdownError> {
        let front = Front {
            id: edit.id,
            title: edit.title.clone(),
            revision: edit.revision,
            agent_max_risk: edit.agent_max_risk,
            // The editor does not change variables yet: they stay as the file has them.
            variables: self.front.variables.clone(),
            open_points: self.front.open_points.clone(),
            design: edit.design.clone(),
        };
        // Rewritten parts follow the line endings the file already uses.
        let crlf = self.front_raw.contains("\r\n");
        let eol = |s: String| {
            if crlf {
                s.replace("\r\n", "\n").replace('\n', "\r\n")
            } else {
                s
            }
        };
        let unchanged_front = self.front.id == front.id
            && self.front.title == front.title
            && self.front.revision == front.revision
            && self.front.agent_max_risk == front.agent_max_risk
            && self.front.design == front.design;
        let mut text = if unchanged_front {
            self.front_raw.clone()
        } else {
            let yaml = serde_norway::to_string(&front).expect("front matter serializes");
            eol(format!("---\n{yaml}---\n"))
        };
        text.push_str(&edit.intro);
        if !edit.intro.is_empty() && !edit.intro.ends_with('\n') {
            text.push('\n');
        }
        let originals: Vec<&StepSection> = self.steps().collect();
        let last = edit.steps.len().saturating_sub(1);
        for (i, step) in edit.steps.iter().enumerate() {
            let mut clean = step.clone();
            clean.def.steps.clear();
            clean.def.parent = None;
            let same = originals
                .iter()
                .find(|o| o.def.id == clean.def.id && o.to_edit() == clean);
            match same {
                Some(original) => text.push_str(&original.raw),
                None => {
                    let rendered = eol(render_step(&clean));
                    // The last step of a file ends without a trailing blank line.
                    text.push_str(if i == last {
                        rendered
                            .strip_suffix(if crlf { "\r\n" } else { "\n" })
                            .unwrap_or(&rendered)
                    } else {
                        &rendered
                    });
                }
            }
            // A section that did not end with a line break would glue the next heading on.
            if i != last && !text.ends_with('\n') {
                text.push('\n');
            }
        }
        Self::parse(&text)
    }
}

/// Renders Markdown instructions to HTML that is safe to show inside the cockpit: raw HTML is shown
/// as text, links keep only `http`, `https` and `mailto` targets (the text of any other link stays),
/// and an image is shown only when `image` turns its path into a URL (the caller reads files next to
/// the runbook and returns a `data:` URL); otherwise its alt text is shown.
pub fn render_html(markdown: &str, image: &dyn Fn(&str) -> Option<String>) -> String {
    use pulldown_cmark::{CowStr, Event, Options, Parser, Tag, TagEnd, html};

    fn safe_link(url: &str) -> bool {
        let lower = url.trim().to_ascii_lowercase();
        ["http://", "https://", "mailto:"]
            .iter()
            .any(|p| lower.starts_with(p))
    }
    fn attr(text: &str) -> String {
        text.replace('&', "&amp;")
            .replace('"', "&quot;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
    }

    let options = Options::ENABLE_TABLES
        | Options::ENABLE_STRIKETHROUGH
        | Options::ENABLE_TASKLISTS
        | Options::ENABLE_GFM;
    // `[!CHECK]` is NERORUN's own callout: read as GitHub's `[!IMPORTANT]`, shown as a check.
    let markdown = &markdown
        .split_inclusive('\n')
        .map(|line| {
            let t = line.trim_start();
            if t.starts_with('>') && t[1..].trim().eq_ignore_ascii_case("[!CHECK]") {
                line.replacen("[!CHECK]", "[!IMPORTANT]", 1)
                    .replacen("[!check]", "[!IMPORTANT]", 1)
            } else {
                line.to_owned()
            }
        })
        .collect::<String>();
    let mut out: Vec<Event> = Vec::new();
    // Per open link: whether it was kept.
    let mut links: Vec<bool> = Vec::new();
    // The image being read: its source and alt text so far.
    let mut img: Option<(String, String)> = None;
    for event in Parser::new_ext(markdown, options) {
        if let Some((_, alt)) = img.as_mut() {
            match event {
                Event::End(TagEnd::Image) => {
                    let (src, alt) = img.take().expect("open image");
                    match image(&src) {
                        Some(url) => out.push(Event::Html(CowStr::from(format!(
                            "<img src=\"{}\" alt=\"{}\">",
                            attr(&url),
                            attr(&alt)
                        )))),
                        None => out.push(Event::Text(CowStr::from(alt))),
                    }
                }
                Event::Text(t) | Event::Code(t) => alt.push_str(&t),
                _ => {}
            }
            continue;
        }
        match event {
            Event::Html(t) | Event::InlineHtml(t) => out.push(Event::Text(t)),
            Event::Start(Tag::BlockQuote(Some(kind))) => {
                use pulldown_cmark::BlockQuoteKind as K;
                let (class, label) = match kind {
                    K::Note => ("note", "Note"),
                    K::Tip => ("tip", "Tip"),
                    K::Important => ("check", "Check"),
                    K::Warning | K::Caution => ("warning", "Warning"),
                };
                out.push(Event::Html(CowStr::from(format!(
                    "<blockquote class=\"callout callout-{class}\">\n<p class=\"callout-title\">{label}</p>\n"
                ))));
            }
            Event::End(TagEnd::BlockQuote(Some(_))) => {
                out.push(Event::Html(CowStr::from("</blockquote>\n")));
            }
            Event::Start(Tag::Image { dest_url, .. }) => {
                img = Some((dest_url.to_string(), String::new()));
            }
            Event::Start(Tag::Link {
                link_type,
                dest_url,
                title,
                id,
            }) => {
                let keep = safe_link(&dest_url);
                links.push(keep);
                if keep {
                    out.push(Event::Start(Tag::Link {
                        link_type,
                        dest_url,
                        title,
                        id,
                    }));
                }
            }
            Event::End(TagEnd::Link) => {
                if links.pop().unwrap_or(false) {
                    out.push(Event::End(TagEnd::Link));
                }
            }
            other => out.push(other),
        }
    }
    let mut html_out = String::with_capacity(markdown.len() * 2);
    html::push_html(&mut html_out, out.into_iter());
    html_out
}
