//! A Markdown runbook in one file or in many.
//!
//! A group's sub-steps can live in a file of their own, named in the group's ```nero block:
//!
//! ````markdown
//! ## Export {#export}
//!
//! ```nero
//! kind: group
//! include: parts/export.md
//! ```
//! ````
//!
//! The part holds the sub-steps as if they were at the top: `##` for the group's direct sub-steps,
//! `###` below them. A part may include further parts; paths are relative to the file that names
//! them and may not leave the runbook's folder. [`join`] puts everything back in one text, which
//! is what is parsed, hashed and recorded in a run: the hash of a runbook does not depend on how
//! it is split, and editing a part later never changes a run already made. [`split`] does the
//! reverse, one part per top-level group.

use thiserror::Error;

use crate::markdown::{content, fence, step_heading};

/// Why the parts of a runbook could not be put together.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum PartError {
    #[error("the part `{0}` does not exist")]
    Missing(String),
    #[error("parts include each other in a loop: {}", .0.join(" → "))]
    Cycle(Vec<String>),
    #[error(
        "`{0}` is not a usable part path: write a path relative to the runbook, inside its folder"
    )]
    BadPath(String),
    #[error("group `{0}` takes its sub-steps from a part and also has sub-steps of its own")]
    PartAndSubSteps(String),
    #[error("the part `{0}` nests steps deeper than a Markdown heading can go (######)")]
    TooDeep(String),
}

/// One file that went into a joined runbook.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct PartFile {
    /// Its path, relative to the runbook's folder, with `/`.
    pub path: String,
    /// BLAKE3 of its bytes, hex.
    pub hash: String,
}

/// A runbook put back into one text, with the parts it was made of.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Joined {
    pub text: String,
    /// Every part read, in the order they were included.
    pub parts: Vec<PartFile>,
    /// `(step id, part path)` for every step written in a part; steps of the main file are not
    /// listed.
    pub origin: Vec<(String, String)>,
}

/// A runbook cut into a main file and one file per top-level group.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Split {
    pub main: String,
    /// `(path, text)`, paths relative to the main file.
    pub parts: Vec<(String, String)>,
}

/// Puts a runbook and its parts into one text. `load` reads a part by its path relative to the
/// runbook's folder (`parts/export.md`) and returns `None` when there is no such file.
pub fn join(text: &str, load: &dyn Fn(&str) -> Option<String>) -> Result<Joined, PartError> {
    let mut parts = Vec::new();
    let text = expand(text, "", &mut Vec::new(), load, &mut parts)?;
    // A part's own text holds only its own steps: nested parts are still `include:` lines there.
    let origin = parts
        .iter()
        .flat_map(|p| {
            let raw = load(&p.path).unwrap_or_default();
            step_ids(&raw)
                .into_iter()
                .map(|id| (id, p.path.clone()))
                .collect::<Vec<_>>()
        })
        .collect();
    Ok(Joined {
        text,
        parts,
        origin,
    })
}

/// The ids of the step headings in `text`, outside code blocks.
fn step_ids(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut open: Option<(char, usize)> = None;
    for line in text.split_inclusive('\n') {
        if let Some((marker, len)) = open {
            if let Some((m, l, info)) = fence(line)
                && m == marker
                && l >= len
                && info.is_empty()
            {
                open = None;
            }
            continue;
        }
        if let Some((m, l, _)) = fence(line) {
            open = Some((m, l));
        } else if let Some((_, _, id)) = step_heading(line) {
            out.push(id);
        }
    }
    out
}

/// Whether the text names any part.
pub fn has_parts(text: &str) -> bool {
    let mut parts = Vec::new();
    expand(
        text,
        "",
        &mut Vec::new(),
        &|_| Some(String::new()),
        &mut parts,
    )
    .is_ok_and(|_| !parts.is_empty())
}

/// A step section whose block named a part, waiting for its section to end.
struct Including {
    level: usize,
    id: String,
    path: String,
}

fn expand(
    text: &str,
    dir: &str,
    stack: &mut Vec<String>,
    load: &dyn Fn(&str) -> Option<String>,
    parts: &mut Vec<PartFile>,
) -> Result<String, PartError> {
    let mut out = String::with_capacity(text.len());
    let mut open: Option<(char, usize, bool)> = None; // marker, length, is a nero block
    let mut step: Option<(usize, String)> = None;
    let mut pending: Option<Including> = None;
    for line in text.split_inclusive('\n') {
        if let Some((marker, len, nero)) = open {
            if let Some((m, l, info)) = fence(line)
                && m == marker
                && l >= len
                && info.is_empty()
            {
                open = None;
            } else if nero && let Some(path) = content(line).trim().strip_prefix("include:") {
                let (level, id) = step.clone().unwrap_or_default();
                pending = Some(Including {
                    level,
                    id,
                    path: path.trim().trim_matches(['"', '\'']).to_owned(),
                });
                continue;
            }
            out.push_str(line);
            continue;
        }
        if let Some((marker, len, info)) = fence(line) {
            open = Some((marker, len, info == "nero" && step.is_some()));
            out.push_str(line);
            continue;
        }
        if let Some((level, _, id)) = step_heading(line) {
            if let Some(inc) = pending.take() {
                if level > inc.level {
                    return Err(PartError::PartAndSubSteps(inc.id));
                }
                insert(&mut out, &inc, dir, stack, load, parts)?;
            }
            step = Some((level, id));
        }
        out.push_str(line);
    }
    if let Some(inc) = pending.take() {
        insert(&mut out, &inc, dir, stack, load, parts)?;
    }
    Ok(out)
}

fn insert(
    out: &mut String,
    inc: &Including,
    dir: &str,
    stack: &mut Vec<String>,
    load: &dyn Fn(&str) -> Option<String>,
    parts: &mut Vec<PartFile>,
) -> Result<(), PartError> {
    let path = resolve(dir, &inc.path)?;
    if stack.contains(&path) {
        let mut chain = stack.clone();
        chain.push(path);
        return Err(PartError::Cycle(chain));
    }
    let raw = load(&path).ok_or_else(|| PartError::Missing(path.clone()))?;
    parts.push(PartFile {
        path: path.clone(),
        hash: blake3::hash(raw.as_bytes()).to_hex().to_string(),
    });
    stack.push(path.clone());
    let here = path.rsplit_once('/').map_or("", |(d, _)| d).to_owned();
    let body = expand(&raw, &here, stack, load, parts)?;
    stack.pop();
    let body = shift(&body, inc.level as isize - 1).ok_or(PartError::TooDeep(path))?;
    if !out.ends_with('\n') {
        out.push('\n');
    }
    if !out.ends_with("\n\n") {
        out.push('\n');
    }
    out.push_str(body.trim_start_matches('\n'));
    if !out.ends_with('\n') {
        out.push('\n');
    }
    out.push('\n');
    Ok(())
}

/// `path` as seen from the folder `dir`, both relative to the runbook's folder.
fn resolve(dir: &str, path: &str) -> Result<String, PartError> {
    let bad = || PartError::BadPath(path.to_owned());
    let p = path.replace('\\', "/");
    if p.is_empty() || p.starts_with('/') || p.contains(':') {
        return Err(bad());
    }
    let mut segs: Vec<&str> = dir.split('/').filter(|s| !s.is_empty()).collect();
    for seg in p.split('/') {
        match seg {
            "" | "." => {}
            ".." => {
                segs.pop().ok_or_else(bad)?;
            }
            s => segs.push(s),
        }
    }
    if segs.is_empty() {
        return Err(bad());
    }
    Ok(segs.join("/"))
}

/// Moves every Markdown heading outside code blocks `by` levels (negative: up). `None` if a
/// heading would go past `######`.
fn shift(text: &str, by: isize) -> Option<String> {
    let mut out = String::with_capacity(text.len() + 64);
    let mut open: Option<(char, usize)> = None;
    for line in text.split_inclusive('\n') {
        if let Some((marker, len)) = open {
            if let Some((m, l, info)) = fence(line)
                && m == marker
                && l >= len
                && info.is_empty()
            {
                open = None;
            }
            out.push_str(line);
            continue;
        }
        if let Some((m, l, _)) = fence(line) {
            open = Some((m, l));
            out.push_str(line);
            continue;
        }
        let level = line.chars().take_while(|c| *c == '#').count();
        if level > 0 && line[level..].starts_with(' ') {
            let to = level as isize + by;
            if to > 6 {
                return None;
            }
            if to >= 1 {
                out.push_str(&"#".repeat(to as usize));
                out.push_str(&line[level..]);
                continue;
            }
        }
        out.push_str(line);
    }
    Some(out)
}

/// Cuts a runbook into a main file and one part per top-level group that has sub-steps:
/// `parts/<group id>.md`. Groups that already name a part are left as they are.
pub fn split(text: &str) -> Result<Split, PartError> {
    let lines: Vec<&str> = text.split_inclusive('\n').collect();
    // Indexes of step headings outside code blocks, with their level and id; and for each step,
    // where its ```nero block closes and what it says.
    struct Head {
        at: usize,
        level: usize,
        id: String,
        nero_close: Option<usize>,
        group: bool,
        includes: bool,
    }
    let mut heads: Vec<Head> = Vec::new();
    let mut open: Option<(char, usize, bool)> = None;
    for (i, line) in lines.iter().enumerate() {
        if let Some((marker, len, nero)) = open {
            if let Some((m, l, info)) = fence(line)
                && m == marker
                && l >= len
                && info.is_empty()
            {
                open = None;
                if nero && let Some(h) = heads.last_mut() {
                    h.nero_close.get_or_insert(i);
                }
            } else if nero && let Some(h) = heads.last_mut() {
                let t = content(line).trim();
                h.group |= t == "kind: group";
                h.includes |= t.starts_with("include:");
            }
            continue;
        }
        if let Some((m, l, info)) = fence(line) {
            let first_nero = info == "nero" && heads.last().is_some_and(|h| h.nero_close.is_none());
            open = Some((m, l, first_nero));
            continue;
        }
        if let Some((level, _, id)) = step_heading(line) {
            heads.push(Head {
                at: i,
                level,
                id,
                nero_close: None,
                group: false,
                includes: false,
            });
        }
    }
    let mut main = String::with_capacity(text.len());
    let mut parts = Vec::new();
    let mut i = 0;
    let mut h = 0;
    while i < lines.len() {
        let head = heads.get(h).filter(|hd| hd.at == i);
        let Some(head) = head else {
            main.push_str(lines[i]);
            i += 1;
            continue;
        };
        h += 1;
        let first_child = heads.get(h).filter(|c| c.level > head.level);
        let movable = head.level == 2 && head.group && !head.includes && head.nero_close.is_some();
        let (Some(child), true) = (first_child, movable) else {
            main.push_str(lines[i]);
            i += 1;
            continue;
        };
        // The group's own section, with the include line added to its block.
        let close = head.nero_close.expect("checked");
        let path = format!("parts/{}.md", head.id);
        for (j, line) in lines.iter().enumerate().take(child.at).skip(i) {
            if j == close {
                main.push_str(&format!("include: {path}\n"));
            }
            main.push_str(line);
        }
        // Its sub-steps, up to the next top-level step.
        let end = heads[h..]
            .iter()
            .find(|n| n.level <= head.level)
            .map_or(lines.len(), |n| n.at);
        let body: String = lines[child.at..end].concat();
        let body = shift(&body, -1).expect("moving headings up never goes past ######");
        parts.push((path, body.trim_end_matches('\n').to_owned() + "\n"));
        while h < heads.len() && heads[h].at < end {
            h += 1;
        }
        if !main.ends_with("\n\n") {
            main.push('\n');
        }
        i = end;
    }
    Ok(Split { main, parts })
}
