//! A NERORUN workspace: a folder with a `.nero/` directory holding the run store.
//!
//! Every client (CLI, MCP server, desktop app) goes through [`Workspace`], so they all load runs
//! the same safe way: chain, signatures and runbook rules verified on open, the run id checked,
//! and the result compared with the head this device saw last (truncation witness).

mod checkpoints;
mod files;
pub mod identity;
mod lessons;
mod library;
mod linked;
mod template_list;
pub mod templates;
pub use checkpoints::{CheckpointCheck, CheckpointProblem};
pub use files::{FileCheck, FileProblem, Kept, MAX_FILE};
pub use lessons::{Lesson, Proposal};
pub use library::Draft;
pub use linked::child_outcome;

use std::path::{Path, PathBuf};

use miette::Diagnostic;
use nero_core::{DefinitionError, RunId, Runbook};
use nero_log::{ChainError, DeviceKey, Head};
use nero_runbook::{Command, Run, RunError};
use nero_store::{Store, StoreError, TursoStore};
use nero_sync::{Mailbox, MailboxError, MergeError, Reconciled, SyncError};
use thiserror::Error;

pub use nero_log;
pub use nero_runbook;
pub use nero_sync;

/// The folder inside a workspace that holds NERORUN's data.
pub const DIR: &str = ".nero";

/// The largest runbook file read, in bytes. Real runbooks are a few KB.
pub const MAX_RUNBOOK_FILE: u64 = 4 * 1024 * 1024;

/// The longest note, reason or rationale recorded, in bytes. Longer output belongs in an
/// attachment, not in a signed event every device must carry.
pub const MAX_NOTE: usize = 64 * 1024;

#[derive(Debug, Error, Diagnostic)]
pub enum Error {
    #[error("{} holds what looks like a secret ({kind}) in its {part}", step.as_deref().map_or("the runbook".to_owned(), |s| format!("step `{s}`")))]
    #[diagnostic(help(
        "take it out (use a placeholder or a vault reference): a run keeps its runbook for ever"
    ))]
    SecretInRunbook {
        step: Option<String>,
        part: &'static str,
        kind: &'static str,
    },
    #[error("no NERORUN workspace in {}", .0.display())]
    #[diagnostic(help("run `nero init` in this folder first"))]
    NoWorkspace(PathBuf),
    #[error("no device identity")]
    #[diagnostic(help("run `nero init` to create this device's identity"))]
    NoIdentity,
    #[error("the device key named {0} is not in this computer's credential store")]
    #[diagnostic(help(
        "it was removed or this home was copied from another computer; restore it there, or point NERO_HOME at the right home. A new key was not created"
    ))]
    KeyMissing(String),
    #[error("the credential store refused: {0}")]
    #[diagnostic(help(
        "on a server or in CI without a credential store, set NERO_KEY_STORE=file to keep the key in a file (anyone who can read it can sign as this device)"
    ))]
    KeyStore(String),
    #[error("device key at {} is damaged", .0.display())]
    #[diagnostic(help("restore the file from a backup; it was not replaced"))]
    DamagedKey(PathBuf),
    #[error("there is no runbook template named `{0}`")]
    #[diagnostic(help("`nero library templates` lists them"))]
    NoTemplate(String),
    #[error("cannot find a home directory for the device key")]
    #[diagnostic(help("set NERO_HOME to a folder for this device's key"))]
    NoHome,
    #[error("{} is damaged: {reason}", .path.display())]
    Damaged { path: PathBuf, reason: String },
    #[error("cannot access {}", .path.display())]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("{} is not a valid runbook", .path.display())]
    Runbook {
        path: PathBuf,
        #[source]
        source: DefinitionError,
    },
    #[error("the parts of {} cannot be put together", .path.display())]
    #[diagnostic(help("a part is named with `include: parts/name.md` in a group's ```nero block"))]
    Parts {
        path: PathBuf,
        #[source]
        source: nero_core::parts::PartError,
    },
    #[error("{} is not a valid Markdown runbook", .path.display())]
    #[diagnostic(help("see docs/guide/markdown-runbooks.md for the layout"))]
    Markdown {
        path: PathBuf,
        #[source]
        source: nero_core::MarkdownError,
    },
    #[error(transparent)]
    Store(#[from] StoreError),
    #[error("{what} is {size} bytes, more than the {max} allowed")]
    #[diagnostic(help("shorten it; long output belongs in a file next to the run, not in a note"))]
    TooLarge { what: String, size: u64, max: u64 },
    #[error("no run with id {0}")]
    NoSuchRun(RunId),
    #[error("run {0} has no deviations or step notes to bring back to its runbook")]
    NothingToLearn(RunId),
    #[error("runbook {0} is not in this workspace's library")]
    #[diagnostic(help("add it first: nero library add FILE"))]
    NotInLibrary(nero_core::RunbookId),
    #[error("runbook {0} is already in the library")]
    AlreadyInLibrary(nero_core::RunbookId),
    #[error("runbook {0} has no published revision, so it cannot start runs")]
    #[diagnostic(help("publish it first: nero library publish ID"))]
    NotPublished(nero_core::RunbookId),
    #[error("step `{step}` runs runbook {runbook} revision {revision}, but {reason}")]
    #[diagnostic(help(
        "publish that revision in the library, or change the step to name the published one"
    ))]
    LinkNotUsable {
        step: nero_core::StepId,
        runbook: nero_core::RunbookId,
        revision: u32,
        reason: String,
    },
    #[error(
        "run {run} was not synced: {} without a mailbox key, so it would leave this device unencrypted",
        if missing.len() == 1 { "a participant is".to_owned() } else { format!("{} participants are", missing.len()) }
    )]
    #[diagnostic(help(
        "invite them again with their mailbox key (`nero whoami --mailbox-key`), or allow plain files for this run: nero sync --allow-plain RUN"
    ))]
    WouldSendPlain {
        run: RunId,
        missing: Vec<nero_core::DeviceId>,
    },
    #[error("the witness refused to cosign: {reason}")]
    #[diagnostic(help(
        "a witness cosigns only a checkpoint consistent with the history it holds and with every checkpoint it cosigned before"
    ))]
    WitnessRefused { reason: String },
    #[error("not a checkpoint of a run: {0}")]
    BadCheckpoint(#[from] nero_log::note::NoteError),
    #[error("the history given for run {run} does not continue the one here")]
    NotAContinuation { run: RunId },
    #[error("run {run} is still going: the step waits until it ends")]
    ChildNotFinished { run: RunId },
    #[error("the library entry {} is damaged: {reason}", .path.display())]
    Library { path: PathBuf, reason: String },
    #[error(transparent)]
    Lifecycle(nero_runbook::LifecycleError),
    #[error("this runbook is {0:?}: its file is not edited in place")]
    #[diagnostic(help("choose Make changes to open a new draft"))]
    DraftNotEditable(nero_runbook::Stage),
    #[error("{} was changed outside the app since it was opened", .0.display())]
    #[diagnostic(help("reload it to see those changes; nothing was overwritten"))]
    DraftChangedOutside(PathBuf),
    #[error("the history stored under {requested} belongs to run {found}")]
    WrongRun { requested: RunId, found: RunId },
    #[error("cannot open run {run}")]
    Open {
        run: RunId,
        #[source]
        source: RunError,
    },
    #[error("this run's history is not the one this device saw")]
    #[diagnostic(help(
        "events seen earlier are missing or replaced; if this device syncs, `nero sync` restores a history it re-based"
    ))]
    NotWhatWasSeen(#[source] ChainError),
    #[error(transparent)]
    Mailbox(#[from] MailboxError),
    #[error("cannot sync run {run}")]
    Sync {
        run: RunId,
        #[source]
        source: SyncError,
    },
    /// The engine refused a command. Nothing was written.
    #[error(transparent)]
    Rejected(RunError),
}

/// A Markdown runbook with the parts it names (`include:`) read from its folder and put back in
/// one text. Every part is limited in size like a runbook file, and must stay inside the folder.
pub fn join_parts(path: &Path, src: &str) -> Result<nero_core::parts::Joined, Error> {
    let dir = path.parent().unwrap_or(Path::new("."));
    let load = |rel: &str| -> Option<String> {
        let file = dir.join(rel);
        let size = std::fs::metadata(&file).ok()?.len();
        if size > MAX_RUNBOOK_FILE {
            return None;
        }
        std::fs::read_to_string(file).ok()
    };
    nero_core::parts::join(src, &load).map_err(|source| Error::Parts {
        path: path.to_path_buf(),
        source,
    })
}

/// Reads and validates a runbook file.
pub fn read_runbook(path: &Path) -> Result<Runbook, Error> {
    Ok(read_runbook_with_parts(path)?.0)
}

/// Reads and validates a runbook file, with the part files a Markdown runbook was joined from.
pub fn read_runbook_with_parts(
    path: &Path,
) -> Result<(Runbook, Vec<nero_core::parts::PartFile>), Error> {
    let size = std::fs::metadata(path)
        .map_err(|source| Error::Io {
            path: path.to_path_buf(),
            source,
        })?
        .len();
    if size > MAX_RUNBOOK_FILE {
        return Err(Error::TooLarge {
            what: path.display().to_string(),
            size,
            max: MAX_RUNBOOK_FILE,
        });
    }
    let src = std::fs::read_to_string(path).map_err(|source| Error::Io {
        path: path.to_path_buf(),
        source,
    })?;
    if is_markdown(path) {
        let joined = join_parts(path, &src)?;
        let runbook = nero_core::RunbookDoc::parse(&joined.text)
            .map_err(|source| Error::Markdown {
                path: path.to_path_buf(),
                source,
            })?
            .runbook()
            .map_err(|source| Error::Runbook {
                path: path.to_path_buf(),
                source,
            })?;
        return Ok((runbook, joined.parts));
    }
    let runbook = Runbook::from_yaml(&src).map_err(|source| Error::Runbook {
        path: path.to_path_buf(),
        source,
    })?;
    Ok((runbook, Vec::new()))
}

/// Whether a runbook file is Markdown (`.md`, `.markdown`) rather than YAML.
pub fn is_markdown(path: &Path) -> bool {
    path.extension()
        .is_some_and(|x| x.eq_ignore_ascii_case("md") || x.eq_ignore_ascii_case("markdown"))
}

#[derive(Debug)]
pub struct Workspace {
    root: PathBuf,
    /// This device's folder for its key and the heads it has seen (see [`identity`]).
    home: PathBuf,
    store: TursoStore,
}

impl Workspace {
    /// Creates `.nero/` in `root` if needed and opens it.
    pub async fn init(root: &Path, home: &Path) -> Result<Self, Error> {
        let dir = root.join(DIR);
        std::fs::create_dir_all(&dir).map_err(|source| Error::Io {
            path: dir.clone(),
            source,
        })?;
        Self::open(root, home).await
    }

    /// Opens an existing workspace.
    /// `home` is this device's folder, usually [`identity::default_home`].
    pub async fn open(root: &Path, home: &Path) -> Result<Self, Error> {
        let dir = root.join(DIR);
        if !dir.is_dir() {
            return Err(Error::NoWorkspace(root.to_path_buf()));
        }
        let store = TursoStore::open(dir.join("nero.db")).await?;
        Ok(Self {
            root: root.to_path_buf(),
            home: home.to_path_buf(),
            store,
        })
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn home(&self) -> &Path {
        &self.home
    }

    /// Allows (or forbids again) syncing `run` as plain files while a participant has no mailbox
    /// key. A choice of this device only, kept until changed.
    pub fn allow_plain_sync(&self, run: RunId, allow: bool) -> Result<(), Error> {
        identity::set_allows_plain(&self.home, run, allow)
    }

    /// Whether `run` may be synced as plain files from this device.
    pub fn allows_plain_sync(&self, run: RunId) -> bool {
        identity::allows_plain(&self.home, run)
    }

    /// This device's key, from [`Workspace::home`].
    pub fn device_key(&self) -> Result<DeviceKey, Error> {
        identity::load(&self.home)
    }

    pub async fn run_ids(&self) -> Result<Vec<RunId>, Error> {
        Ok(self.store.runs().await?)
    }

    /// Loads and fully verifies a run, then remembers its head.
    pub async fn load_run(&self, id: RunId) -> Result<Run, Error> {
        let events = self.store.load(id).await?;
        if events.is_empty() {
            return Err(Error::NoSuchRun(id));
        }
        let run = Run::open(events).map_err(|source| Error::Open { run: id, source })?;
        if run.id() != id {
            return Err(Error::WrongRun {
                requested: id,
                found: run.id(),
            });
        }
        // The chain cannot show that its newest events were deleted; this device's memory can.
        if let Some(seen) = identity::seen_head(&self.home, id)? {
            seen.check(run.events()).map_err(Error::NotWhatWasSeen)?;
        }
        self.remember(&run)?;
        Ok(run)
    }

    /// Starts a new run of `runbook`, signed by `key`. Every runbook it links to must be published
    /// at the revision it names.
    pub async fn start_run(&self, key: &DeviceKey, runbook: Runbook) -> Result<Run, Error> {
        self.start_run_with_parts(key, runbook, Vec::new()).await
    }

    /// Like [`Workspace::start_run`], recording the part files the runbook was joined from.
    pub async fn start_run_with_parts(
        &self,
        key: &DeviceKey,
        runbook: Runbook,
        parts: Vec<nero_core::parts::PartFile>,
    ) -> Result<Run, Error> {
        self.check_links(&runbook)?;
        let run = self.new_run(key, runbook, parts)?;
        self.persist_new(&run).await?;
        Ok(run)
    }

    /// A run of `runbook`, not yet stored.
    fn new_run(
        &self,
        key: &DeviceKey,
        runbook: Runbook,
        parts: Vec<nero_core::parts::PartFile>,
    ) -> Result<Run, Error> {
        // The runbook is copied into the run's first signed event: a secret in it is refused.
        if let Some(found) = nero_core::redact::scan_runbook(&runbook).into_iter().next() {
            return Err(Error::SecretInRunbook {
                step: found.step.map(|s| s.to_string()),
                part: found.part,
                kind: found.kind,
            });
        }
        let recipient = identity::mailbox_key(&self.home)?.recipient();
        Ok(Run::create_with_parts(
            key,
            runbook,
            Some(recipient),
            parts,
            jiff::Timestamp::now(),
        ))
    }

    async fn persist_new(&self, run: &Run) -> Result<(), Error> {
        self.store.append(run.id(), &run.events()[0]).await?;
        self.remember(run)
    }

    /// Loads the run, applies one command signed by `key`, persists the new event.
    pub async fn record(&self, key: &DeviceKey, id: RunId, command: Command) -> Result<Run, Error> {
        if let Some(text) = command.text().filter(|t| t.len() > MAX_NOTE) {
            return Err(Error::TooLarge {
                what: "the text".into(),
                size: text.len() as u64,
                max: MAX_NOTE as u64,
            });
        }
        let mut run = self.load_run(id).await?;
        let event = run
            .execute(key, command, jiff::Timestamp::now())
            .map_err(Error::Rejected)?;
        self.store.append(id, event).await?;
        self.remember(&run)?;
        Ok(run)
    }

    /// Syncs every run this device or the mailbox knows: sends what the mailbox lacks, adopts the
    /// merged history, and re-applies this device's own work that lost a fork (see `nero_sync`).
    /// Everything is sent before the local history changes, so no recorded action is ever lost.
    ///
    /// One run that cannot be synced (damaged, or disputed by a stranger) is reported in
    /// [`Synced::failed`] and does not stop the others.
    pub async fn sync(&self, mailbox: &Mailbox) -> Result<Synced, Error> {
        let key = self.device_key()?;
        let mut ids: std::collections::BTreeSet<RunId> =
            self.run_ids().await?.into_iter().collect();
        ids.extend(mailbox.runs()?);
        let mut out = Synced::default();
        for run in ids {
            // Another process (the CLI, the cockpit) may record an event while this run is being
            // merged; the store then refuses the write and the merge is done again with it.
            let mut tries = 0;
            let result = loop {
                tries += 1;
                match self.sync_run(mailbox, run, &key).await {
                    Err(Error::Store(
                        StoreError::Moved { .. } | StoreError::OutOfSequence { .. },
                    )) if tries < 3 => {}
                    other => break other,
                }
            };
            match result {
                Ok(Some(synced)) => out.runs.push(synced),
                Ok(None) => {}
                Err(error) => out.failed.push((run, error)),
            }
        }
        Ok(out)
    }

    /// Sends what the mailbox lacks. When every participant still allowed to record has a mailbox
    /// key, files are sealed to exactly them, and anything not yet sealed to that set is sent
    /// again: a device added later can read the whole history, a revoked one nothing new. Returns
    /// the participants without a key (then files are plain).
    fn send(
        &self,
        mailbox: &Mailbox,
        run: RunId,
        me: nero_core::DeviceId,
        report: &Reconciled,
        fetched: &nero_sync::Fetched,
        mailbox_key: &nero_sync::MailboxKey,
    ) -> Result<Vec<nero_core::DeviceId>, Error> {
        let recipients = Run::open(report.chain.clone())
            .map_err(|source| Error::Open { run, source })?
            .state()
            .mailbox_recipients();
        match recipients {
            Err(missing) => {
                // The shared folder may be a cloud drive: nothing goes there unencrypted unless
                // this run was explicitly allowed to.
                if !identity::allows_plain(&self.home, run) {
                    return Err(Error::WouldSendPlain { run, missing });
                }
                mailbox.publish(run, me, &report.publish)?;
                Ok(missing)
            }
            Ok(recipients) => {
                let seal = nero_sync::Seal::to(&recipients)?;
                let held = fetched.sealed_to.get(seal.id());
                let mut seen = std::collections::HashSet::new();
                let missing: Vec<_> = report
                    .chain
                    .iter()
                    .chain(&report.publish)
                    .filter(|e| held.is_none_or(|h| !h.contains(&e.hash)))
                    .filter(|e| seen.insert(e.hash.clone()))
                    .cloned()
                    .collect();
                mailbox.publish_sealed(run, me, &missing, &seal, mailbox_key)?;
                Ok(Vec::new())
            }
        }
    }

    async fn sync_run(
        &self,
        mailbox: &Mailbox,
        run: RunId,
        key: &nero_log::DeviceKey,
    ) -> Result<Option<RunSync>, Error> {
        {
            let mailbox_key = identity::mailbox_key(&self.home)?;
            let fetched = mailbox.fetch_with(run, Some(&mailbox_key))?;
            let stored = self.store.load(run).await?;
            let local = if stored.is_empty() {
                Vec::new()
            } else {
                let opened = Run::open(stored).map_err(|source| Error::Open { run, source })?;
                if opened.id() != run {
                    return Err(Error::WrongRun {
                        requested: run,
                        found: opened.id(),
                    });
                }
                // The head this device saw last must still be there, unless an earlier sync
                // re-based the history and stopped before remembering the new head: then the old
                // head is in the mailbox, intact, and merging brings it back if it still belongs.
                if let Some(seen) = identity::seen_head(&self.home, run)?
                    && let Err(e) = seen.check(opened.events())
                {
                    let kept = fetched
                        .events
                        .iter()
                        .any(|ev| ev.hash == seen.hash && nero_log::check_event(ev).is_ok());
                    if !kept {
                        return Err(Error::NotWhatWasSeen(e));
                    }
                }
                opened.events().to_vec()
            };
            let mut handled = identity::handled(&self.home, run)?;
            let report = match nero_sync::reconcile(
                run,
                local.clone(),
                fetched.events.clone(),
                key,
                &handled,
            ) {
                Ok(report) => report,
                // Events of a run whose creation has not reached the mailbox yet: wait for it.
                Err(SyncError::Merge(MergeError::NoCreation(_))) if local.is_empty() => {
                    return Ok(None);
                }
                Err(source) => return Err(Error::Sync { run, source }),
            };
            let unsealed = self.send(
                mailbox,
                run,
                key.device_id(),
                &report,
                &fetched,
                &mailbox_key,
            )?;
            // Remembered before the history changes: the re-applied events are already in the
            // mailbox, so a stop after this point loses nothing, and they are not re-applied twice.
            if !report.handled.is_empty() {
                handled.extend(report.handled.iter().cloned());
                identity::remember_handled(&self.home, run, &handled)?;
            }
            let kept = report.kept;
            if kept < local.len() {
                let from = kept as u64 + 1;
                self.store
                    .replace_from(
                        run,
                        from,
                        &local[local.len() - 1].hash,
                        &report.chain[kept..],
                    )
                    .await?;
            } else {
                for event in &report.chain[kept..] {
                    self.store.append(run, event).await?;
                }
            }
            if let Some(head) = Head::of(&report.chain) {
                identity::remember_head(&self.home, run, &head)?;
            }
            let title = match report.chain.first().map(|e| &e.payload) {
                Some(nero_runbook::RunEvent::RunCreated { runbook, .. }) => runbook.title.clone(),
                _ => String::new(),
            };
            Ok(Some(RunSync {
                run,
                title,
                report,
                unreadable: fetched.unreadable,
                not_for_me: fetched.not_for_me.len(),
                unsealed,
            }))
        }
    }

    fn remember(&self, run: &Run) -> Result<(), Error> {
        match Head::of(run.events()) {
            Some(head) => identity::remember_head(&self.home, run.id(), &head),
            None => Ok(()),
        }
    }
}

/// What one sync did: the runs synced, and the runs that could not be, with the reason.
#[derive(Debug, Default)]
pub struct Synced {
    pub runs: Vec<RunSync>,
    pub failed: Vec<(RunId, Error)>,
}

/// What syncing one run did on this device.
#[derive(Debug)]
pub struct RunSync {
    pub run: RunId,
    pub title: String,
    pub report: Reconciled,
    /// Mailbox files that could not be read yet (still being copied, or damaged). Skipped.
    pub unreadable: Vec<PathBuf>,
    /// Encrypted mailbox files this device cannot open: sent before it was given a key, or after
    /// it was revoked.
    pub not_for_me: usize,
    /// Participants without a mailbox key. While there are any, this run is sent unencrypted.
    pub unsealed: Vec<nero_core::DeviceId>,
}
