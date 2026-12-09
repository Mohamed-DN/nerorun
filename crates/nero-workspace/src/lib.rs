//! A NERORUN workspace: a folder with a `.nero/` directory holding the run store.
//!
//! Every client (CLI, MCP server, desktop app) goes through [`Workspace`], so they all load runs
//! the same safe way: chain, signatures and runbook rules verified on open, the run id checked,
//! and the result compared with the head this device saw last (truncation witness).

pub mod identity;

use std::path::{Path, PathBuf};

use miette::Diagnostic;
use nero_core::{DefinitionError, RunId, Runbook};
use nero_log::{ChainError, DeviceKey, Head};
use nero_runbook::{Command, Run, RunError};
use nero_store::{Store, StoreError, TursoStore};
use thiserror::Error;

pub use nero_log;
pub use nero_runbook;

/// The folder inside a workspace that holds NERORUN's data.
pub const DIR: &str = ".nero";

#[derive(Debug, Error, Diagnostic)]
pub enum Error {
    #[error("no NERORUN workspace in {}", .0.display())]
    #[diagnostic(help("run `nero init` in this folder first"))]
    NoWorkspace(PathBuf),
    #[error("no device identity")]
    #[diagnostic(help("run `nero init` to create this device's identity"))]
    NoIdentity,
    #[error("device key at {} is damaged", .0.display())]
    #[diagnostic(help("restore the file from a backup; it was not replaced"))]
    DamagedKey(PathBuf),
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
    #[error(transparent)]
    Store(#[from] StoreError),
    #[error("no run with id {0}")]
    NoSuchRun(RunId),
    #[error("the history stored under {requested} belongs to run {found}")]
    WrongRun { requested: RunId, found: RunId },
    #[error("cannot open run {run}")]
    Open {
        run: RunId,
        #[source]
        source: RunError,
    },
    #[error("this run's history is not the one this device saw")]
    NotWhatWasSeen(#[source] ChainError),
    /// The engine refused a command. Nothing was written.
    #[error(transparent)]
    Rejected(RunError),
}

/// Reads and validates a runbook file.
pub fn read_runbook(path: &Path) -> Result<Runbook, Error> {
    let src = std::fs::read_to_string(path).map_err(|source| Error::Io {
        path: path.to_path_buf(),
        source,
    })?;
    Runbook::from_yaml(&src).map_err(|source| Error::Runbook {
        path: path.to_path_buf(),
        source,
    })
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

    /// Starts a new run of `runbook`, signed by `key`.
    pub async fn start_run(&self, key: &DeviceKey, runbook: Runbook) -> Result<Run, Error> {
        let run = Run::create(key, runbook, jiff::Timestamp::now());
        self.store.append(run.id(), &run.events()[0]).await?;
        self.remember(&run)?;
        Ok(run)
    }

    /// Loads the run, applies one command signed by `key`, persists the new event.
    pub async fn record(&self, key: &DeviceKey, id: RunId, command: Command) -> Result<Run, Error> {
        let mut run = self.load_run(id).await?;
        let event = run
            .execute(key, command, jiff::Timestamp::now())
            .map_err(Error::Rejected)?;
        self.store.append(id, event).await?;
        self.remember(&run)?;
        Ok(run)
    }

    fn remember(&self, run: &Run) -> Result<(), Error> {
        match Head::of(run.events()) {
            Some(head) => identity::remember_head(&self.home, run.id(), &head),
            None => Ok(()),
        }
    }
}
