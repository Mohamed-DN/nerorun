//! Signed checkpoints and witnesses (phase 18, ADR 0011 "Witnessed").
//!
//! The device that keeps a run signs the head of its history as a C2SP checkpoint
//! ([`nero_log::note`]). Another device cosigns it as a witness only if it is consistent with the
//! history the witness holds and with the last checkpoint of the run it cosigned before, which it
//! keeps next to its key. A witness therefore refuses a history cut short (truncated) or replaced
//! (forked), and a cosigned checkpoint shows later whether a copy of the history is whole.
//!
//! Checkpoints are kept as notes in `.nero/checkpoints/<run>/<size>.note`.

use std::path::PathBuf;

use nero_core::{DeviceId, RunId};
use nero_log::note::{Checkpoint, Note};
use nero_log::{ChainError, DeviceKey, Head};
use nero_runbook::Run;
use nero_store::Store as _;

use crate::{Error, Workspace, identity};

/// What a kept checkpoint says about the history here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CheckpointProblem {
    /// The checkpoint names more events than this copy of the history holds.
    Truncated,
    /// The event at the checkpoint's position is not the one it names.
    Forked,
}

/// One kept checkpoint of a run, checked against the history here.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CheckpointCheck {
    pub size: u64,
    /// The witnesses whose cosignatures verify.
    pub cosigners: Vec<DeviceId>,
    pub problem: Option<CheckpointProblem>,
}

fn problem(head: &Head, run: &Run) -> Option<CheckpointProblem> {
    match head.check(run.events()) {
        Ok(()) => None,
        Err(ChainError::Truncated { .. }) => Some(CheckpointProblem::Truncated),
        Err(_) => Some(CheckpointProblem::Forked),
    }
}

impl Workspace {
    fn checkpoints_dir(&self, run: RunId) -> PathBuf {
        self.root
            .join(crate::DIR)
            .join("checkpoints")
            .join(run.to_string())
    }

    /// Signs the head of `run`'s history as a checkpoint, keeps it and returns the note, to hand
    /// to witnesses.
    pub async fn checkpoint(&self, key: &DeviceKey, run: RunId) -> Result<String, Error> {
        let r = self.load_run(run).await?;
        let cp = Checkpoint::of(run, r.events()).ok_or(Error::NoSuchRun(run))?;
        let note = cp.sign(key).render();
        self.keep_checkpoint(&note)?;
        Ok(note)
    }

    /// Cosigns `note` as a witness, after checking that it is signed by a participant of the
    /// run, consistent with the history held here, and consistent with the last checkpoint of
    /// the run this device cosigned. Returns the note with the cosignature added.
    pub async fn witness(&self, key: &DeviceKey, note: &str) -> Result<String, Error> {
        let refuse = |reason: String| Error::WitnessRefused { reason };
        let mut parsed = Note::parse(note)?;
        let cp = Checkpoint::parse(&parsed.text)?;
        let run_id = cp
            .run()
            .ok_or_else(|| refuse(format!("`{}` is not the origin of a run", cp.origin)))?;
        let run = self.load_run(run_id).await?;
        let state = run.state();
        let mut signed_by_participant = false;
        for device in &state.participants {
            if parsed.verify(&nero_log::note::key_name(*device), &device.0)? {
                signed_by_participant = true;
            }
        }
        if !signed_by_participant {
            return Err(refuse(
                "it is not signed by a participant of the run".into(),
            ));
        }
        let head = cp.head();
        if let Some(before) = identity::witnessed(&self.home, run_id)? {
            if cp.size < before.seq {
                return Err(refuse(format!(
                    "the history is truncated: it names {} events, but this device cosigned {} before",
                    cp.size, before.seq
                )));
            }
            if cp.size == before.seq && head.hash != before.hash {
                return Err(refuse(format!(
                    "the history is a fork: event {} is not the one this device cosigned",
                    cp.size
                )));
            }
            if before.check(run.events()).is_err() {
                return Err(refuse(
                    "the history held here no longer contains the checkpoint cosigned before (a fork)"
                        .into(),
                ));
            }
        }
        match head.check(run.events()) {
            Ok(()) => {}
            Err(ChainError::Truncated { found, .. }) => {
                return Err(refuse(format!(
                    "this device holds only {found} events of the run, not {}: sync first",
                    cp.size
                )));
            }
            Err(_) => {
                return Err(refuse(format!(
                    "the history is a fork: event {} differs from the one held here",
                    cp.size
                )));
            }
        }
        let now = jiff::Timestamp::now().as_second().max(0) as u64;
        cp.cosign(&mut parsed, key, now);
        identity::remember_witnessed(&self.home, run_id, &head)?;
        let out = parsed.render();
        self.keep_checkpoint(&out)?;
        Ok(out)
    }

    /// Keeps a checkpoint note (for example one a witness cosigned) with the run's others. Its
    /// cosignatures are merged into the note already kept for the same checkpoint.
    pub fn keep_checkpoint(&self, note: &str) -> Result<(), Error> {
        let mut parsed = Note::parse(note)?;
        let cp = Checkpoint::parse(&parsed.text)?;
        let run = cp.run().ok_or_else(|| {
            Error::BadCheckpoint(nero_log::note::NoteError::NotCheckpoint(
                "its origin is not a run".into(),
            ))
        })?;
        let dir = self.checkpoints_dir(run);
        let path = dir.join(format!("{}.note", cp.size));
        if let Ok(old) = std::fs::read_to_string(&path)
            && let Ok(old) = Note::parse(&old)
            && old.text == parsed.text
        {
            for s in old.signatures {
                if !parsed.signatures.contains(&s) {
                    parsed.signatures.push(s);
                }
            }
        }
        std::fs::create_dir_all(&dir).map_err(|source| Error::Io {
            path: dir.clone(),
            source,
        })?;
        std::fs::write(&path, parsed.render()).map_err(|source| Error::Io { path, source })
    }

    /// The checkpoint notes kept for `run`, in order of size.
    pub fn checkpoint_notes(&self, run: RunId) -> Result<Vec<String>, Error> {
        let dir = self.checkpoints_dir(run);
        let Ok(entries) = std::fs::read_dir(&dir) else {
            return Ok(Vec::new());
        };
        let mut notes = Vec::new();
        for e in entries.flatten() {
            let path = e.path();
            if path.extension().is_some_and(|x| x == "note") {
                let text = std::fs::read_to_string(&path).map_err(|source| Error::Io {
                    path: path.clone(),
                    source,
                })?;
                let size = Checkpoint::parse(&Note::parse(&text)?.text)?.size;
                notes.push((size, text));
            }
        }
        notes.sort_by_key(|(size, _)| *size);
        Ok(notes.into_iter().map(|(_, t)| t).collect())
    }

    /// Checks every kept checkpoint of the run against its history here, with the witnesses
    /// whose cosignatures verify.
    pub fn check_checkpoints(&self, run: &Run) -> Result<Vec<CheckpointCheck>, Error> {
        let mut out = Vec::new();
        for text in self.checkpoint_notes(run.id())? {
            let note = Note::parse(&text)?;
            let cp = Checkpoint::parse(&note.text)?;
            out.push(CheckpointCheck {
                size: cp.size,
                cosigners: cp.cosigners(&note)?.into_iter().map(|(d, _)| d).collect(),
                problem: problem(&cp.head(), run),
            });
        }
        Ok(out)
    }

    /// Takes a copy of a run's history received from elsewhere (a file, another device): the
    /// whole chain is verified, and it must continue the history held here, if any.
    pub async fn import_events(
        &self,
        run: RunId,
        events: &[nero_log::SignedEvent<nero_runbook::RunEvent>],
    ) -> Result<(), Error> {
        let incoming = Run::open(events.to_vec()).map_err(|source| Error::Open { run, source })?;
        if incoming.id() != run {
            return Err(Error::WrongRun {
                requested: run,
                found: incoming.id(),
            });
        }
        let here: Vec<nero_log::SignedEvent<nero_runbook::RunEvent>> = self.store.load(run).await?;
        if here.len() > events.len() || here.iter().zip(events).any(|(a, b)| a.hash != b.hash) {
            return Err(Error::NotAContinuation { run });
        }
        for e in &events[here.len()..] {
            self.store.append(run, e).await?;
        }
        self.remember(&incoming)
    }
}
