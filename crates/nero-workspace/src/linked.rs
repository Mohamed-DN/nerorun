//! Linked runbooks: a `kind: runbook` step is done by a run of another runbook of the library.
//!
//! Before a run starts, every runbook it links to must be published at the revision it names,
//! and links may not loop back. The parent step records the child run it started and ends with
//! that run's outcome: passed when every step of the child passed or was skipped, failed when the
//! child was cancelled.

use nero_core::{RunId, Runbook, RunbookId, StepId, StepKind, StepState};
use nero_log::DeviceKey;
use nero_runbook::{Command, Run};

use crate::{Error, Workspace};

impl Workspace {
    /// Refuses a runbook whose linked runbooks cannot run: not in the library, not published,
    /// published at another revision, or linking back to a runbook already on the way.
    pub(crate) fn check_links(&self, runbook: &Runbook) -> Result<(), Error> {
        self.check_links_from(runbook, &mut vec![runbook.id])
    }

    fn check_links_from(&self, runbook: &Runbook, path: &mut Vec<RunbookId>) -> Result<(), Error> {
        for step in runbook.steps.iter().filter(|s| s.kind == StepKind::Runbook) {
            let Some(link) = step.runbook else { continue };
            let refuse = |reason: String| Error::LinkNotUsable {
                step: step.id.clone(),
                runbook: link.id,
                revision: link.revision,
                reason,
            };
            if path.contains(&link.id) {
                return Err(refuse("it links back to a runbook that runs it".into()));
            }
            let entry = self
                .library_entry(link.id)
                .map_err(|_| refuse("it is not in this workspace's library".into()))?;
            let published = entry
                .published()
                .ok_or_else(|| refuse("it has no published revision".into()))?;
            if published.revision != link.revision {
                return Err(refuse(format!(
                    "the published revision is {}",
                    published.revision
                )));
            }
            path.push(link.id);
            self.check_links_from(published, path)?;
            path.pop();
        }
        Ok(())
    }

    /// Starts the run of the runbook linked from `step` of run `parent`, and records it on the
    /// parent step, which is running until that run ends. Returns the child run.
    pub async fn start_child(
        &self,
        key: &DeviceKey,
        parent: RunId,
        step: &StepId,
    ) -> Result<Run, Error> {
        let run = self.load_run(parent).await?;
        let view = run
            .state()
            .step(step)
            .ok_or_else(|| Error::Rejected(nero_runbook::RunError::UnknownStep(step.clone())))?;
        let Some(link) = view.def.runbook else {
            return Err(Error::Rejected(nero_runbook::RunError::NotALinkedRunbook(
                step.clone(),
            )));
        };
        let entry = self.library_entry(link.id).ok();
        let parts = entry
            .as_ref()
            .map(|e| e.published_parts().to_vec())
            .unwrap_or_default();
        let runbook = entry
            .and_then(|e| e.published().cloned())
            .filter(|rb| rb.revision == link.revision)
            .ok_or_else(|| Error::LinkNotUsable {
                step: step.clone(),
                runbook: link.id,
                revision: link.revision,
                reason: "it is no longer published at that revision".into(),
            })?;
        self.check_links(&runbook)?;
        let child = self.new_run(key, runbook, parts)?;
        // The parent records the child first: if the engine refuses, no run is left behind.
        self.record(
            key,
            parent,
            Command::StartChild {
                step: step.clone(),
                run: child.id(),
            },
        )
        .await?;
        self.persist_new(&child).await?;
        Ok(child)
    }

    /// Ends `step` of run `parent` with the outcome of the child run it started. Refused while
    /// that run is still going.
    pub async fn end_child(
        &self,
        key: &DeviceKey,
        parent: RunId,
        step: &StepId,
    ) -> Result<Run, Error> {
        let run = self.load_run(parent).await?;
        let child_id = run
            .state()
            .step(step)
            .and_then(|v| v.attempts.last())
            .and_then(|a| a.child_run)
            .ok_or_else(|| {
                Error::Rejected(nero_runbook::RunError::NotALinkedRunbook(step.clone()))
            })?;
        let child = self.load_run(child_id).await?;
        let passed = child_outcome(&child).ok_or(Error::ChildNotFinished { run: child_id })?;
        self.record(
            key,
            parent,
            Command::EndChild {
                step: step.clone(),
                run: child_id,
                passed,
            },
        )
        .await
    }
}

/// `Some(true)` when every step of the child passed or was skipped, `Some(false)` when it was
/// cancelled, `None` while it is still going.
pub fn child_outcome(child: &Run) -> Option<bool> {
    let state = child.state();
    if state.cancelled.is_some() {
        return Some(false);
    }
    state
        .leaves()
        .all(|s| matches!(s.state, StepState::Passed | StepState::Skipped))
        .then_some(true)
}
