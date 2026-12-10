//! The life of a runbook in a library, as a signed history of its own.
//!
//! ```text
//!            submit             approve (all)            publish
//!   Draft ───────────▶ InReview ────────────▶ (complete) ─────────▶ InUse
//!     ▲  ◀── request changes ──┘                                    │  ▲
//!     │                                                  open draft │  │ publish
//!     └──────── publish (no review: recorded as such) ──────────── ▼  │
//!                                                              BeingChanged
//!   any stage ── retire ──▶ Retired (kept, never deleted; starts no runs)
//! ```
//!
//! Runs start only from the published revision ([`Lifecycle::published`]), never from a draft. An
//! approval names the content hash of what was submitted, and only that content can be published
//! with it. Publishing without a review is allowed and says so ([`Lifecycle::approvers_of_published`]
//! is empty), so nothing ever claims a review that did not happen.

use std::collections::BTreeSet;

use jiff::Timestamp;
use nero_core::{DeviceId, Runbook, RunbookId};
use nero_log::{ChainError, DeviceKey, EventLog, SignedEvent};
use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Where a runbook is in its life.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Stage {
    /// Being prepared; it cannot start runs.
    Draft,
    /// Waiting for its named approvers.
    InReview,
    /// Published: runs start from the published revision.
    InUse,
    /// Published, with a new draft being prepared beside it.
    BeingChanged,
    /// Kept for the record; starts no runs.
    Retired,
}

/// What a person asks of the library entry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LifecycleCommand {
    SubmitForReview {
        runbook: Runbook,
        approvers: Vec<DeviceId>,
    },
    Approve {
        /// The content hash shown to the approver: what they approve.
        hash: String,
    },
    RequestChanges {
        reason: String,
    },
    Publish {
        runbook: Runbook,
        /// The part files it was joined from, recorded with the published revision.
        parts: Vec<nero_core::parts::PartFile>,
    },
    OpenDraft,
    Retire {
        reason: String,
    },
}

/// What happened, signed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum LifecycleEvent {
    Added {
        runbook: RunbookId,
        title: String,
        /// Where the draft file lives, relative to the workspace.
        path: String,
    },
    SubmittedForReview {
        hash: String,
        approvers: Vec<DeviceId>,
        /// The content under review, so approvers and auditors see exactly what was approved.
        runbook: Runbook,
    },
    Approved {
        hash: String,
    },
    ChangesRequested {
        reason: String,
    },
    Published {
        hash: String,
        /// The device ids that approved this content; empty when published without review.
        approvers: Vec<DeviceId>,
        runbook: Runbook,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        parts: Vec<nero_core::parts::PartFile>,
    },
    DraftOpened,
    Retired {
        reason: String,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum LifecycleError {
    #[error(transparent)]
    Chain(#[from] ChainError),
    #[error("this history does not start by adding a runbook to the library")]
    NotALibraryEntry,
    #[error("the runbook is retired; it can no longer change")]
    Retired,
    #[error("that cannot be done while the runbook is {0:?}")]
    WrongStage(Stage),
    #[error("this file is runbook {found}, but the library entry is {expected}")]
    WrongRunbook {
        expected: RunbookId,
        found: RunbookId,
    },
    #[error("revision {given} must be higher than the published revision {published}")]
    RevisionNotRaised { given: u32, published: u32 },
    #[error("name at least one approver, and not yourself")]
    BadApprovers,
    #[error("only the named approvers, other than the author, can approve or ask for changes")]
    NotAnApprover,
    #[error("this approver already approved")]
    AlreadyApproved,
    #[error("this is not the content that was submitted for review")]
    NotWhatWasSubmitted,
    #[error("not every approver has approved yet")]
    ReviewNotComplete,
    #[error("say why")]
    NoReason,
    #[error("{} holds what looks like a secret ({kind}) in its {part}; take it out (use a placeholder or a vault reference) before it is signed", step.as_deref().map_or("the runbook".to_owned(), |s| format!("step `{s}`")))]
    SecretInRunbook {
        step: Option<String>,
        part: &'static str,
        kind: &'static str,
    },
}

#[derive(Clone, Debug)]
struct Review {
    revision: u32,
    hash: String,
    submitter: DeviceId,
    approvers: Vec<DeviceId>,
    approved: BTreeSet<DeviceId>,
}

/// One runbook's library entry: its signed history and the stage it gives.
#[derive(Clone, Debug)]
pub struct Lifecycle {
    log: EventLog<LifecycleEvent>,
    runbook: RunbookId,
    title: String,
    path: String,
    published: Option<(Runbook, Vec<DeviceId>)>,
    /// The part files of the published revision.
    published_parts: Vec<nero_core::parts::PartFile>,
    draft_open: bool,
    review: Option<Review>,
    retired: bool,
}

fn hash_of(runbook: &Runbook) -> String {
    runbook.content_hash().to_hex().to_string()
}

impl Lifecycle {
    /// Adds a runbook to the library as a draft.
    pub fn create(
        key: &DeviceKey,
        runbook: RunbookId,
        title: String,
        path: String,
        at: Timestamp,
    ) -> Self {
        let mut log = EventLog::new();
        log.append(
            key,
            LifecycleEvent::Added {
                runbook,
                title: title.clone(),
                path: path.clone(),
            },
            at,
        );
        Self {
            log,
            runbook,
            title,
            path,
            published: None,
            published_parts: Vec::new(),
            draft_open: true,
            review: None,
            retired: false,
        }
    }

    /// Verifies a stored history and replays it through the same rules.
    pub fn open(events: Vec<SignedEvent<LifecycleEvent>>) -> Result<Self, LifecycleError> {
        let all = EventLog::from_events(events)?;
        let (first, rest) = all
            .events()
            .split_first()
            .ok_or(LifecycleError::NotALibraryEntry)?;
        let LifecycleEvent::Added {
            runbook,
            title,
            path,
        } = &first.payload
        else {
            return Err(LifecycleError::NotALibraryEntry);
        };
        let mut lc = Self {
            log: EventLog::from_events(vec![first.clone()])?,
            runbook: *runbook,
            title: title.clone(),
            path: path.clone(),
            published: None,
            published_parts: Vec::new(),
            draft_open: true,
            review: None,
            retired: false,
        };
        for event in rest {
            let decided = lc.decide(event.author, lifecycle_command(&event.payload)?)?;
            if decided != event.payload {
                return Err(LifecycleError::NotWhatWasSubmitted);
            }
            lc.apply(event.author, &event.payload);
            lc.log.push(event.clone())?;
        }
        Ok(lc)
    }

    /// Checks `command` against the rules, signs it and records it.
    pub fn execute(
        &mut self,
        key: &DeviceKey,
        command: LifecycleCommand,
        at: Timestamp,
    ) -> Result<&SignedEvent<LifecycleEvent>, LifecycleError> {
        let payload = self.decide(key.device_id(), command)?;
        self.apply(key.device_id(), &payload);
        Ok(self.log.append(key, payload, at))
    }

    pub fn runbook_id(&self) -> RunbookId {
        self.runbook
    }

    pub fn title(&self) -> &str {
        &self.title
    }

    /// The draft file, relative to the workspace.
    pub fn path(&self) -> &str {
        &self.path
    }

    pub fn stage(&self) -> Stage {
        match (self.retired, &self.review, &self.published, self.draft_open) {
            (true, ..) => Stage::Retired,
            (_, Some(_), ..) => Stage::InReview,
            (_, None, Some(_), false) => Stage::InUse,
            (_, None, Some(_), true) => Stage::BeingChanged,
            (_, None, None, _) => Stage::Draft,
        }
    }

    /// The revision runs start from; `None` while only a draft exists, or once retired.
    /// The part files the published revision was joined from (empty for a one-file runbook).
    pub fn published_parts(&self) -> &[nero_core::parts::PartFile] {
        &self.published_parts
    }

    pub fn published(&self) -> Option<&Runbook> {
        (!self.retired)
            .then_some(self.published.as_ref())
            .flatten()
            .map(|(rb, _)| rb)
    }

    /// Who approved the published revision; empty when it was published without review.
    pub fn approvers_of_published(&self) -> Vec<DeviceId> {
        self.published
            .as_ref()
            .map(|(_, a)| a.clone())
            .unwrap_or_default()
    }

    /// The approvers still awaited, while in review.
    pub fn awaiting(&self) -> Vec<DeviceId> {
        self.review
            .as_ref()
            .map(|r| {
                r.approvers
                    .iter()
                    .filter(|a| !r.approved.contains(a))
                    .copied()
                    .collect()
            })
            .unwrap_or_default()
    }

    pub fn events(&self) -> &[SignedEvent<LifecycleEvent>] {
        self.log.events()
    }

    /// The signed history, oldest first.
    pub fn history(&self) -> &[SignedEvent<LifecycleEvent>] {
        self.events()
    }

    fn published_revision(&self) -> Option<u32> {
        self.published.as_ref().map(|(rb, _)| rb.revision)
    }

    fn check_content(&self, runbook: &Runbook) -> Result<(), LifecycleError> {
        // A published runbook is signed and copied into every run: a secret in it would be kept for
        // ever. It is refused, not cleaned, so its author decides how to take the secret out.
        if let Some(found) = nero_core::redact::scan_runbook(runbook).into_iter().next() {
            return Err(LifecycleError::SecretInRunbook {
                step: found.step.map(|s| s.to_string()),
                part: found.part,
                kind: found.kind,
            });
        }
        if runbook.id != self.runbook {
            return Err(LifecycleError::WrongRunbook {
                expected: self.runbook,
                found: runbook.id,
            });
        }
        match self.published_revision() {
            Some(published) if runbook.revision <= published => {
                Err(LifecycleError::RevisionNotRaised {
                    given: runbook.revision,
                    published,
                })
            }
            _ => Ok(()),
        }
    }

    fn decide(
        &self,
        by: DeviceId,
        command: LifecycleCommand,
    ) -> Result<LifecycleEvent, LifecycleError> {
        if self.retired {
            return Err(LifecycleError::Retired);
        }
        let stage = self.stage();
        let reviewer = |review: &Review| {
            if by == review.submitter || !review.approvers.contains(&by) {
                Err(LifecycleError::NotAnApprover)
            } else {
                Ok(())
            }
        };
        Ok(match command {
            LifecycleCommand::SubmitForReview { runbook, approvers } => {
                if !matches!(stage, Stage::Draft | Stage::BeingChanged) {
                    return Err(LifecycleError::WrongStage(stage));
                }
                self.check_content(&runbook)?;
                let unique: BTreeSet<_> = approvers.iter().collect();
                if approvers.is_empty()
                    || approvers.contains(&by)
                    || unique.len() != approvers.len()
                {
                    return Err(LifecycleError::BadApprovers);
                }
                LifecycleEvent::SubmittedForReview {
                    hash: hash_of(&runbook),
                    approvers,
                    runbook,
                }
            }
            LifecycleCommand::Approve { hash } => {
                let review = self
                    .review
                    .as_ref()
                    .ok_or(LifecycleError::WrongStage(stage))?;
                reviewer(review)?;
                if hash != review.hash {
                    return Err(LifecycleError::NotWhatWasSubmitted);
                }
                if review.approved.contains(&by) {
                    return Err(LifecycleError::AlreadyApproved);
                }
                LifecycleEvent::Approved { hash }
            }
            LifecycleCommand::RequestChanges { reason } => {
                let review = self
                    .review
                    .as_ref()
                    .ok_or(LifecycleError::WrongStage(stage))?;
                reviewer(review)?;
                if reason.trim().is_empty() {
                    return Err(LifecycleError::NoReason);
                }
                LifecycleEvent::ChangesRequested { reason }
            }
            LifecycleCommand::Publish { runbook, parts } => {
                if stage == Stage::InUse {
                    return Err(LifecycleError::WrongStage(stage));
                }
                self.check_content(&runbook)?;
                let hash = hash_of(&runbook);
                let approvers = match &self.review {
                    Some(review) => {
                        if review.approved.len() != review.approvers.len() {
                            return Err(LifecycleError::ReviewNotComplete);
                        }
                        if review.hash != hash || review.revision != runbook.revision {
                            return Err(LifecycleError::NotWhatWasSubmitted);
                        }
                        review.approvers.clone()
                    }
                    None => Vec::new(),
                };
                LifecycleEvent::Published {
                    hash,
                    approvers,
                    runbook,
                    parts,
                }
            }
            LifecycleCommand::OpenDraft => {
                if stage != Stage::InUse {
                    return Err(LifecycleError::WrongStage(stage));
                }
                LifecycleEvent::DraftOpened
            }
            LifecycleCommand::Retire { reason } => {
                if reason.trim().is_empty() {
                    return Err(LifecycleError::NoReason);
                }
                LifecycleEvent::Retired { reason }
            }
        })
    }

    fn apply(&mut self, by: DeviceId, event: &LifecycleEvent) {
        match event {
            LifecycleEvent::Added { .. } => {}
            LifecycleEvent::SubmittedForReview {
                hash,
                approvers,
                runbook,
            } => {
                self.review = Some(Review {
                    revision: runbook.revision,
                    hash: hash.clone(),
                    submitter: by,
                    approvers: approvers.clone(),
                    approved: BTreeSet::new(),
                });
            }
            LifecycleEvent::Approved { .. } => {
                if let Some(review) = &mut self.review {
                    review.approved.insert(by);
                }
            }
            LifecycleEvent::ChangesRequested { .. } => self.review = None,
            LifecycleEvent::Published {
                runbook,
                approvers,
                parts,
                ..
            } => {
                self.title.clone_from(&runbook.title);
                self.published = Some((runbook.clone(), approvers.clone()));
                self.published_parts.clone_from(parts);
                self.review = None;
                self.draft_open = false;
            }
            LifecycleEvent::DraftOpened => self.draft_open = true,
            LifecycleEvent::Retired { .. } => self.retired = true,
        }
    }
}

/// The command an event records, to re-decide it on replay.
fn lifecycle_command(event: &LifecycleEvent) -> Result<LifecycleCommand, LifecycleError> {
    Ok(match event.clone() {
        LifecycleEvent::Added { .. } => return Err(LifecycleError::NotALibraryEntry),
        LifecycleEvent::SubmittedForReview {
            approvers, runbook, ..
        } => LifecycleCommand::SubmitForReview { runbook, approvers },
        LifecycleEvent::Approved { hash } => LifecycleCommand::Approve { hash },
        LifecycleEvent::ChangesRequested { reason } => LifecycleCommand::RequestChanges { reason },
        LifecycleEvent::Published { runbook, parts, .. } => {
            LifecycleCommand::Publish { runbook, parts }
        }
        LifecycleEvent::DraftOpened => LifecycleCommand::OpenDraft,
        LifecycleEvent::Retired { reason } => LifecycleCommand::Retire { reason },
    })
}
