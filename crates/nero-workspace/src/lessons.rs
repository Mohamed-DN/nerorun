//! Lessons back to the runbook: what a run learned (its declared deviations and the notes written
//! on its steps) becomes a proposed change of its runbook. The lessons are written into a draft
//! revision, each in the step it is about and naming the run it came from, so the editor shows
//! them where the change belongs and whoever publishes next decides what to keep.

use nero_core::{RunId, RunbookDoc, RunbookId, StepId};
use nero_log::DeviceKey;
use nero_runbook::{LifecycleCommand, RunState, Stage};

use crate::{Error, Workspace};

/// One thing a run learned about one step.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lesson {
    pub step: StepId,
    /// The Markdown line written into the step, naming the run.
    pub text: String,
}

/// What [`Workspace::propose_lessons`] wrote.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Proposal {
    pub runbook: RunbookId,
    /// The lessons added now; those already in the draft are not added again.
    pub lessons: Vec<Lesson>,
}

/// Every lesson of a run, in step order: deviations first, then notes.
fn lessons_of(state: &RunState) -> Vec<Lesson> {
    let run = state.run;
    let one_line = |text: &str| text.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut out = Vec::new();
    for step in &state.steps {
        for d in &step.deviations {
            out.push(Lesson {
                step: step.def.id.clone(),
                text: format!(
                    "> **Lesson from run `{run}`**: done differently. {} Why: {} ({}, {})",
                    one_line(&d.instead),
                    one_line(&d.why),
                    d.by.short(),
                    d.at.strftime("%Y-%m-%d"),
                ),
            });
        }
        for n in &step.notes {
            out.push(Lesson {
                step: step.def.id.clone(),
                text: format!(
                    "> **Lesson from run `{run}`**: note. {} ({}, {})",
                    one_line(&n.text),
                    n.author.short(),
                    n.at.strftime("%Y-%m-%d"),
                ),
            });
        }
    }
    out
}

/// Appends `line` to a block of Markdown, after a blank line.
fn append(notes: &mut String, line: &str) {
    let kept = notes.trim_end().len();
    notes.truncate(kept);
    if !notes.is_empty() {
        notes.push_str("\n\n");
    }
    notes.push_str(line);
    notes.push('\n');
}

impl Workspace {
    /// Writes the lessons of `run` into a draft revision of its runbook: opens a new draft when
    /// the runbook is in use, or adds to the draft being prepared. A lesson already in the draft
    /// is not added again.
    pub async fn propose_lessons(&self, key: &DeviceKey, run: RunId) -> Result<Proposal, Error> {
        let loaded = self.load_run(run).await?;
        let state = loaded.state();
        let all = lessons_of(state);
        if all.is_empty() {
            return Err(Error::NothingToLearn(run));
        }
        let id = state.runbook_id;
        if self.library_entry(id)?.stage() == Stage::InUse {
            self.library_change(key, id, LifecycleCommand::OpenDraft)?;
        }
        let draft = self.library_draft(id)?;
        let mut added = Vec::new();
        let text = if draft.markdown {
            let doc = RunbookDoc::parse(&draft.text).map_err(|e| Error::Markdown {
                path: draft.path.clone(),
                source: e,
            })?;
            let mut edit = doc.to_edit();
            for lesson in all {
                let Some(step) = edit.steps.iter_mut().find(|s| s.def.id == lesson.step) else {
                    continue;
                };
                if step.notes.contains(&lesson.text) {
                    continue;
                }
                append(&mut step.notes, &lesson.text);
                added.push(lesson);
            }
            doc.apply_edit(&edit)
                .map_err(|e| Error::Markdown {
                    path: draft.path.clone(),
                    source: e,
                })?
                .render()
        } else {
            let mut runbook = crate::read_runbook(&draft.path)?;
            for lesson in all {
                let Some(step) = runbook.steps.iter_mut().find(|s| s.id == lesson.step) else {
                    continue;
                };
                let instructions = step.instructions.get_or_insert_with(String::new);
                if instructions.contains(&lesson.text) {
                    continue;
                }
                append(instructions, &lesson.text);
                added.push(lesson);
            }
            runbook.to_authored_yaml()
        };
        if !added.is_empty() {
            self.library_save_draft(id, &text, &draft.hash)?;
        }
        Ok(Proposal {
            runbook: id,
            lessons: added,
        })
    }
}
