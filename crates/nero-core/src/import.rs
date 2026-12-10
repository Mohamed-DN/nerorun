//! Importing a runbook written as plain text into a Markdown runbook.
//!
//! The text this reads is the shape many operations teams keep their procedures in: a banner with
//! the title between two `====` lines, parts between `====` lines (`PART A — PRE-MIGRATION`),
//! numbered sections between `----` lines (`A17.03 — CREATE THE PROFILE`), and in each section
//! prose, commands (SQL, shell, parameter files), `RISULTATO ATTESO` / `EXPECTED RESULT` and
//! checklists (`[ ] item`).
//!
//! What comes out is an ordinary Markdown runbook, built through [`RunbookDoc::apply_edit`], so the
//! editor shows it exactly as if it had been written there:
//! - a part with sections becomes a group, each section a step inside it; `A02.01` goes inside
//!   `A02`, which becomes a group;
//! - a part without sections before the first step (an index, a flow map) is documentation in the
//!   introduction; later, it becomes a manual step holding its text (an execution record);
//! - the first code block of a section is the step's command, the others stay in its notes;
//! - siblings run in the order written: each waits for the one before.
//!
//! The result is a draft to review: the import guesses kinds, risks and order from the text.

use thiserror::Error;

use crate::markdown::{EditDoc, EditStep, MarkdownError, RunbookDoc};
use crate::{FieldDef, FieldKind, Risk, Runbook, RunbookId, StepDef, StepId, StepKind};

/// What the import found.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ImportReport {
    /// Parts that became steps (groups, or a step holding a part's text).
    pub parts: usize,
    /// Steps that are not groups.
    pub steps: usize,
    /// Code blocks recognised, commands included.
    pub code_blocks: usize,
    /// Checklists (`[ ] item` lines) turned into task lists.
    pub checklists: usize,
}

#[derive(Clone, Debug)]
pub struct Imported {
    pub markdown: String,
    pub report: ImportReport,
}

#[derive(Debug, Error)]
pub enum ImportError {
    #[error(
        "no numbered sections found: a section is a title such as `A01 — Baseline` between two lines of dashes"
    )]
    NoSections,
    #[error("the imported runbook cannot be written as Markdown: {0}")]
    Markdown(#[from] MarkdownError),
}

/// Imports `text` as a new runbook with the id `id`.
pub fn plain_text(text: &str, id: RunbookId) -> Result<Imported, ImportError> {
    let parsed = parse(text);
    if parsed.parts.iter().all(|p| p.sections.is_empty()) {
        return Err(ImportError::NoSections);
    }
    let mut report = ImportReport::default();
    let mut intro = String::from("\n");
    push_text(&mut intro, &parsed.preamble, &mut report);
    let mut steps: Vec<EditStep> = Vec::new();
    // The last step at each depth, to chain siblings.
    let mut last_at: Vec<Option<StepId>> = Vec::new();
    let mut chain = |steps: &mut Vec<EditStep>, depth: usize, mut step: EditStep| {
        last_at.truncate(depth + 1);
        last_at.resize(depth + 1, None);
        if let Some(prev) = last_at[depth].take() {
            step.def.depends_on = vec![prev];
        }
        last_at[depth] = Some(step.def.id.clone());
        step.depth = depth;
        steps.push(step);
    };
    for part in &parsed.parts {
        if part.sections.is_empty() {
            let mut notes = String::new();
            push_verbatim(
                &mut notes,
                &part.body,
                if steps.is_empty() {
                    "text"
                } else {
                    "text note"
                },
            );
            if steps.is_empty() {
                intro.push_str(&format!("## {}\n\n{notes}", part.heading));
            } else {
                report.parts += 1;
                report.steps += 1;
                let mut step = new_step(&part_id(&part.heading), &part.heading, StepKind::Manual);
                step.notes = notes;
                chain(&mut steps, 0, step);
            }
            continue;
        }
        report.parts += 1;
        let mut group = new_step(&part_id(&part.heading), &part.heading, StepKind::Group);
        group.notes = body_notes(&part.body, &mut report).notes();
        chain(&mut steps, 0, group);
        // Depth of each section inside the part, from its numbering.
        let mut codes: Vec<(String, usize)> = Vec::new();
        for (i, section) in part.sections.iter().enumerate() {
            let depth = codes
                .iter()
                .rev()
                .find(|(c, _)| section.code.starts_with(&format!("{c}.")))
                .map_or(1, |(_, d)| d + 1);
            codes.push((section.code.clone(), depth));
            let has_children = part.sections[i + 1..]
                .iter()
                .any(|s| s.code.starts_with(&format!("{}.", section.code)));
            let mut body = body_notes(&section.body, &mut report);
            let kind = if has_children {
                StepKind::Group
            } else if is_gate(&section.title) {
                StepKind::Gate
            } else {
                match body.first_code_lang() {
                    Some("sql") => StepKind::Sql,
                    Some(_) => StepKind::Shell,
                    None => StepKind::Manual,
                }
            };
            if kind != StepKind::Group {
                report.steps += 1;
            }
            let mut step = new_step(&section_id(&section.code), &section.title, kind);
            step.def.risk = risk_of(&section.body);
            step.def.expected = body.expected.clone();
            if !matches!(kind, StepKind::Gate | StepKind::Group) {
                step.def.fields = body.take_checklists();
            }
            let takes_command = matches!(kind, StepKind::Sql | StepKind::Shell);
            let (command, notes) = body.split(takes_command);
            if let Some((lang, code)) = command {
                step.command_lang = lang.to_owned();
                step.def.command = Some(code);
            }
            step.notes = notes;
            chain(&mut steps, depth, step);
        }
    }
    let edit = EditDoc {
        id,
        title: parsed
            .title
            .unwrap_or_else(|| "Imported runbook".to_owned()),
        revision: 1,
        agent_max_risk: None,
        design: None,
        intro,
        steps,
    };
    let placeholder = Runbook::from_yaml(&format!(
        "id: {id}\ntitle: t\nrevision: 1\nsteps:\n  - {{id: placeholder, title: t, kind: manual}}\n"
    ))
    .expect("placeholder runbook is valid");
    let doc = RunbookDoc::from_runbook(&placeholder).apply_edit(&edit)?;
    Ok(Imported {
        markdown: doc.render(),
        report,
    })
}

// ---- reading the text ---------------------------------------------------------------------

#[derive(Default)]
struct Parsed {
    title: Option<String>,
    preamble: Vec<String>,
    parts: Vec<Part>,
}

struct Part {
    heading: String,
    body: Vec<String>,
    sections: Vec<Section>,
}

struct Section {
    code: String,
    title: String,
    body: Vec<String>,
}

fn is_rule(line: &str, ch: char) -> bool {
    let t = line.trim();
    t.len() >= 10 && t.chars().all(|c| c == ch)
}

fn parse(text: &str) -> Parsed {
    let lines: Vec<&str> = text.lines().collect();
    let mut out = Parsed::default();
    let mut i = 0;
    // Lines between two rules of `ch` starting at `i`, and the index after the closing rule.
    let heading = |i: usize, ch: char| -> Option<(Vec<String>, usize)> {
        let close = (i + 1..lines.len())
            .take(4)
            .find(|&j| is_rule(lines[j], ch))?;
        let words: Vec<String> = lines[i + 1..close]
            .iter()
            .map(|l| l.trim().to_owned())
            .filter(|l| !l.is_empty())
            .collect();
        (!words.is_empty()).then_some((words, close + 1))
    };
    while i < lines.len() {
        let line = lines[i];
        if is_rule(line, '=') {
            if let Some((words, next)) = heading(i, '=') {
                i = next;
                let joined = words.join(" — ");
                if out.title.is_none() && out.parts.is_empty() && out.preamble.is_empty() {
                    out.title = Some(joined);
                } else if !joined.to_ascii_uppercase().starts_with("END OF") {
                    out.parts.push(Part {
                        heading: joined,
                        body: Vec::new(),
                        sections: Vec::new(),
                    });
                }
                continue;
            }
        } else if is_rule(line, '-')
            && let Some((words, next)) = heading(i, '-')
        {
            i = next;
            let joined = words.join(" ");
            let (code, title) = split_heading(&joined);
            if out.parts.is_empty() {
                out.parts.push(Part {
                    heading: "Steps".to_owned(),
                    body: Vec::new(),
                    sections: Vec::new(),
                });
            }
            let part = out.parts.last_mut().expect("a part");
            part.sections.push(Section {
                code,
                title,
                body: Vec::new(),
            });
            continue;
        }
        let target = match out.parts.last_mut() {
            None => &mut out.preamble,
            Some(p) => match p.sections.last_mut() {
                Some(s) => &mut s.body,
                None => &mut p.body,
            },
        };
        target.push(line.trim_end().to_owned());
        i += 1;
    }
    out
}

/// `A17.03 — Create the profile` → (`A17.03`, `Create the profile`).
fn split_heading(heading: &str) -> (String, String) {
    for sep in [" — ", " – ", " - "] {
        if let Some((code, title)) = heading.split_once(sep) {
            let code = code.trim();
            if !code.is_empty() && !code.contains(' ') {
                return (code.to_owned(), title.trim().to_owned());
            }
        }
    }
    let code: String = heading.chars().take_while(|c| !c.is_whitespace()).collect();
    let title = heading[code.len()..].trim();
    (
        code.clone(),
        if title.is_empty() {
            code
        } else {
            title.to_owned()
        },
    )
}

fn slug(text: &str) -> String {
    let mut out = String::new();
    for c in text.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
        } else if !out.ends_with('-') && !out.is_empty() {
            out.push('-');
        }
    }
    out.trim_end_matches('-').to_owned()
}

fn section_id(code: &str) -> String {
    let id = slug(code);
    if id.starts_with(|c: char| c.is_ascii_alphabetic()) {
        id
    } else {
        format!("s-{id}")
    }
}

/// `PART A — ...` → `part-a`; `00 — ...` → `part-00`.
fn part_id(heading: &str) -> String {
    let words: Vec<&str> = heading.split_whitespace().collect();
    let code = match words.as_slice() {
        [first, second, ..] if first.eq_ignore_ascii_case("part") => *second,
        [first, ..] => *first,
        [] => "part",
    };
    format!("part-{}", slug(code))
}

fn is_gate(title: &str) -> bool {
    let t = title.to_ascii_uppercase().replace(' ', "");
    t.contains("GO/NO-GO") || t.contains("GO/NOGO")
}

fn risk_of(body: &[String]) -> Risk {
    let text = body.join("\n").to_ascii_uppercase();
    let high = [
        "OPERAZIONE DISTRUTTIVA",
        "DESTRUCTIVE",
        "DROP USER",
        "DROP TABLE",
        "TRUNCATE ",
        "RM -RF",
        "CRONTAB -R",
    ];
    let medium = ["ALTER SYSTEM", "ALTER DATABASE", "SHUTDOWN", "STARTUP"];
    if high.iter().any(|w| text.contains(w)) {
        Risk::High
    } else if medium.iter().any(|w| text.contains(w)) {
        Risk::Medium
    } else {
        Risk::Low
    }
}

fn new_step(id: &str, title: &str, kind: StepKind) -> EditStep {
    EditStep {
        depth: 0,
        def: StepDef {
            id: StepId::from(id),
            title: title.to_owned(),
            kind,
            risk: Risk::Low,
            depends_on: Vec::new(),
            exclusive: false,
            distinct_approver: true,
            is_final: false,
            agent: false,
            agent_override: None,
            command: None,
            expected: None,
            rollback: None,
            instructions: None,
            fields: Vec::new(),
            planned: None,
            runbook: None,
            steps: Vec::new(),
            parent: None,
        },
        command_lang: String::new(),
        notes: String::new(),
        include: None,
    }
}

// ---- the body of a section -----------------------------------------------------------------

enum Block {
    Code {
        lang: &'static str,
        text: String,
    },
    Text(String),
    /// `- [ ] item` lines.
    Checklist(Vec<String>),
}

struct Body {
    blocks: Vec<Block>,
    expected: Option<String>,
}

impl Body {
    fn first_code_lang(&self) -> Option<&'static str> {
        self.blocks.iter().find_map(|b| match b {
            Block::Code { lang, .. } => Some(*lang),
            _ => None,
        })
    }

    /// Takes the checklists out of the notes, as items the step needs ticked to pass.
    fn take_checklists(&mut self) -> Vec<FieldDef> {
        let mut fields = Vec::new();
        self.blocks.retain(|b| match b {
            Block::Checklist(items) => {
                for item in items {
                    fields.push(FieldDef {
                        id: format!("check-{:02}", fields.len() + 1),
                        label: item[5..].trim().to_owned(),
                        kind: FieldKind::Task,
                        required: true,
                        choices: Vec::new(),
                    });
                }
                false
            }
            _ => true,
        });
        fields
    }

    /// The command (the first code block, when the step takes one) and the notes.
    fn split(self, takes_command: bool) -> (Option<(&'static str, String)>, String) {
        let mut command = None;
        let mut notes = String::new();
        for block in self.blocks {
            match block {
                Block::Code { lang, text } if takes_command && command.is_none() => {
                    command = Some((lang, text));
                }
                Block::Code { lang, text } => {
                    // Without a command, a block must say it is a note, or it would be read back
                    // as the command.
                    let mark = if takes_command { "" } else { " note" };
                    notes.push_str(&format!("```{lang}{mark}\n{text}\n```\n\n"));
                }
                Block::Text(t) => {
                    notes.push_str(&t);
                    notes.push_str("\n\n");
                }
                Block::Checklist(items) => {
                    notes.push_str(&items.join("\n"));
                    notes.push_str("\n\n");
                }
            }
        }
        (command, notes)
    }

    fn notes(self) -> String {
        self.split(false).1
    }
}

fn paragraphs(lines: &[String]) -> Vec<Vec<String>> {
    let mut out: Vec<Vec<String>> = Vec::new();
    let mut current: Vec<String> = Vec::new();
    for line in lines {
        if line.trim().is_empty() {
            if !current.is_empty() {
                out.push(std::mem::take(&mut current));
            }
        } else {
            current.push(line.clone());
        }
    }
    if !current.is_empty() {
        out.push(current);
    }
    out
}

const SQL_WORDS: &[&str] = &[
    "SELECT", "WITH", "INSERT", "UPDATE", "DELETE", "MERGE", "ALTER", "CREATE", "DROP", "GRANT",
    "REVOKE", "TRUNCATE", "SHOW", "SPOOL", "SET", "BEGIN", "DECLARE", "EXEC", "EXECUTE",
    "WHENEVER", "DEFINE", "ARCHIVE", "SHUTDOWN", "STARTUP", "COMMIT", "ROLLBACK", "COLUMN", "EXIT",
    "PROMPT", "RECOVER", "LIST", "RUN", "BACKUP", "RESTORE",
];
const SHELL_WORDS: &[&str] = &[
    "cd",
    "ls",
    "export",
    "mkdir",
    "sqlplus",
    "expdp",
    "impdp",
    "crontab",
    "ps",
    "grep",
    "df",
    "du",
    "tail",
    "head",
    "cat",
    "nohup",
    "bash",
    "sh",
    "rman",
    "find",
    "diff",
    "echo",
    "for",
    "while",
    "do",
    "done",
    "if",
    "then",
    "fi",
    "umask",
    "whoami",
    "lscpu",
    "free",
    "uptime",
    "vmstat",
    "iostat",
    "top",
    "adrci",
    "sha256sum",
    "md5sum",
    "wc",
    "cp",
    "mv",
    "rm",
    "chmod",
    "chown",
    "test",
    "command",
    "sudo",
    "systemctl",
    "kill",
    "tar",
    "gzip",
    "sort",
    "comm",
    "awk",
    "sed",
    "ssh",
    "scp",
    "rsync",
    "srvctl",
    "lsnrctl",
    "tnsping",
    "dgmgrl",
    "asmcmd",
    "set",
    "source",
    "exec",
    "printf",
    "id",
    "hostname",
    "date",
    "touch",
    "ln",
];

/// The language of a paragraph, from its first line; `None` for prose.
fn code_lang(paragraph: &[String]) -> Option<&'static str> {
    let first = paragraph[0].trim();
    if first.starts_with("#!") {
        return Some("sh");
    }
    let is_param = |l: &str| {
        let l = l.trim();
        l.split_once('=').is_some_and(|(k, v)| {
            !v.is_empty()
                && k.starts_with(|c: char| c.is_ascii_uppercase())
                && k.chars()
                    .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
        }) && !l.contains('$')
            && !l.contains(' ')
    };
    if paragraph.iter().all(|l| is_param(l)) {
        return Some("ini");
    }
    if first.starts_with('@') || first == "/" {
        return Some("sql");
    }
    let word: String = first
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '$' || *c == '-')
        .collect();
    if SQL_WORDS.contains(&word.as_str()) {
        return Some("sql");
    }
    if SHELL_WORDS.contains(&word.as_str()) {
        return Some("sh");
    }
    // A shell assignment: `NAME=value`, `RUN_DIR=$(...)`.
    let rest = &first[word.len()..];
    if !word.is_empty()
        && rest.starts_with('=')
        && word.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
    {
        return Some("sh");
    }
    None
}

fn is_expected_label(line: &str) -> Option<String> {
    let line = line.trim();
    [
        "RISULTATO ATTESO",
        "RISULTATI ATTESI",
        "EXPECTED RESULT",
        "EXPECTED",
    ]
    .iter()
    .find_map(|label| {
        let head = line.get(..label.len())?;
        let rest = line[label.len()..].trim_start().strip_prefix(':')?;
        head.eq_ignore_ascii_case(label)
            .then(|| rest.trim().to_owned())
    })
}

/// Text lines as Markdown: lists stay lists, other lines keep their line breaks.
fn prose(paragraph: &[String]) -> String {
    let escape = |l: &str| {
        let l = l.replace('<', "\\<");
        if l.starts_with('#') {
            format!("\\{l}")
        } else {
            l
        }
    };
    let is_item = |l: &str| {
        let t = l.trim_start();
        t.starts_with("- ")
            || t.starts_with("* ")
            || t.split_once(". ")
                .is_some_and(|(n, _)| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()))
    };
    if paragraph.iter().all(|l| is_item(l)) {
        return paragraph
            .iter()
            .map(|l| escape(l.trim()))
            .collect::<Vec<_>>()
            .join("\n");
    }
    let lines: Vec<String> = paragraph.iter().map(|l| escape(l.trim())).collect();
    lines.join("\\\n")
}

fn body_notes(lines: &[String], report: &mut ImportReport) -> Body {
    let mut blocks: Vec<Block> = Vec::new();
    let mut expected: Option<String> = None;
    let mut want_expected = false;
    for paragraph in paragraphs(lines) {
        if want_expected {
            want_expected = false;
            if code_lang(&paragraph).is_none() {
                expected = Some(
                    paragraph
                        .iter()
                        .map(|l| l.trim())
                        .collect::<Vec<_>>()
                        .join("\n"),
                );
                continue;
            }
        }
        if expected.is_none()
            && let Some(rest) = is_expected_label(&paragraph[0])
        {
            {
                let more: Vec<&str> = paragraph[1..].iter().map(|l| l.trim()).collect();
                let text = std::iter::once(rest.as_str())
                    .chain(more)
                    .filter(|l| !l.is_empty())
                    .collect::<Vec<_>>()
                    .join("\n");
                if text.is_empty() {
                    want_expected = true;
                } else {
                    expected = Some(text);
                }
                continue;
            }
        }
        let checklist = paragraph.iter().all(|l| {
            let t = l.trim_start();
            t.starts_with("[ ]") || t.starts_with("[x]") || t.starts_with("[X]")
        });
        if checklist {
            report.checklists += 1;
            let items: Vec<String> = paragraph
                .iter()
                .map(|l| {
                    let t = l.trim_start();
                    format!(
                        "- [{}] {}",
                        if t.starts_with("[ ]") { ' ' } else { 'x' },
                        t[3..].trim()
                    )
                })
                .collect();
            blocks.push(Block::Checklist(items));
            continue;
        }
        match code_lang(&paragraph) {
            Some(lang) => {
                let text = paragraph.join("\n");
                match blocks.last_mut() {
                    Some(Block::Code { lang: l, text: t }) if *l == lang => {
                        t.push_str("\n\n");
                        t.push_str(&text);
                    }
                    _ => {
                        report.code_blocks += 1;
                        blocks.push(Block::Code { lang, text });
                    }
                }
            }
            None => blocks.push(Block::Text(prose(&paragraph))),
        }
    }
    Body { blocks, expected }
}

/// Prose paragraphs as Markdown (for the text before the first part).
fn push_text(out: &mut String, lines: &[String], report: &mut ImportReport) {
    out.push_str(&body_notes(lines, report).notes());
}

/// A part without sections (an index, a flow map, a record to fill in), kept exactly as laid out.
fn push_verbatim(out: &mut String, lines: &[String], info: &str) {
    let mut start = 0;
    let mut end = lines.len();
    while start < end && lines[start].trim().is_empty() {
        start += 1;
    }
    while end > start && lines[end - 1].trim().is_empty() {
        end -= 1;
    }
    if start < end {
        out.push_str(&format!("```{info}\n"));
        out.push_str(&lines[start..end].join("\n"));
        out.push_str("\n```\n\n");
    }
}
