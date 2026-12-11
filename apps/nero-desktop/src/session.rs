//! What the Tauri commands do, with no Tauri in sight so it can be tested.
//!
//! A [`Session`] is one workspace folder plus this device's identity. Every call opens the
//! workspace fresh, so what another device or the MCP agent wrote a moment ago is always seen.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use nero_core::{DeviceId, RunId, StepId};
use nero_runbook::{Command, Decision, Role, Run, RunError, report};
use nero_workspace::{Error, Workspace, identity};
use serde::Serialize;

use crate::view::{CockpitView, cockpit_view};

/// Who this device is and where it works.
#[derive(Clone, Debug, Serialize)]
pub struct Identity {
    pub device: String,
    pub short: String,
    pub workspace: String,
    pub home: String,
}

/// One line of the run picker.
#[derive(Clone, Debug, Serialize)]
pub struct RunSummary {
    pub run_id: String,
    pub title: String,
    pub revision: u32,
    pub counts: String,
    pub created_at: String,
    pub cancelled: bool,
    /// Set when the run could not be opened (for example its history does not verify).
    pub problem: Option<String>,
}

#[derive(Clone, Debug)]
pub struct Session {
    root: PathBuf,
    home: PathBuf,
    me: DeviceId,
}

impl Session {
    /// Opens `root` as a workspace (creating `.nero/` if it is missing) and makes sure this
    /// device has a key in `home`.
    pub async fn open(root: &Path, home: &Path) -> Result<Self, String> {
        let key = identity::load_or_create(home).map_err(|e| explain(&e))?;
        Workspace::init(root, home).await.map_err(|e| explain(&e))?;
        Ok(Self {
            root: root.to_path_buf(),
            home: home.to_path_buf(),
            me: key.device_id(),
        })
    }

    pub fn whoami(&self) -> Identity {
        Identity {
            device: self.me.to_hex(),
            short: self.me.short(),
            workspace: self.root.display().to_string(),
            home: self.home.display().to_string(),
        }
    }

    pub(crate) fn me(&self) -> DeviceId {
        self.me
    }

    pub(crate) async fn workspace(&self) -> Result<Workspace, String> {
        Workspace::open(&self.root, &self.home)
            .await
            .map_err(|e| explain(&e))
    }

    async fn load(&self, ws: &Workspace, run: &str) -> Result<Run, String> {
        let id = parse_run(run)?;
        ws.load_run(id).await.map_err(|e| explain(&e))
    }

    /// Newest first.
    pub async fn list_runs(&self) -> Result<Vec<RunSummary>, String> {
        let ws = self.workspace().await?;
        let mut ids = ws.run_ids().await.map_err(|e| explain(&e))?;
        ids.reverse();
        let mut out = Vec::new();
        for id in ids {
            out.push(match ws.load_run(id).await {
                Ok(run) => {
                    let v = cockpit_view(&run, self.me);
                    RunSummary {
                        run_id: v.run_id,
                        title: v.title,
                        revision: v.revision,
                        counts: v.counts,
                        created_at: v.created_at,
                        cancelled: v.cancelled.is_some(),
                        problem: None,
                    }
                }
                Err(e) => RunSummary {
                    run_id: id.to_string(),
                    title: format!("Run {}", &id.to_string()[..8]),
                    revision: 0,
                    counts: String::new(),
                    created_at: String::new(),
                    cancelled: false,
                    problem: Some(explain(&e)),
                },
            });
        }
        Ok(out)
    }

    pub async fn cockpit(&self, run: &str) -> Result<CockpitView, String> {
        let ws = self.workspace().await?;
        Ok(self.view(&ws, &self.load(&ws, run).await?))
    }

    /// The run's view, with each attached file marked when its bytes are not in this workspace.
    fn view(&self, ws: &Workspace, run: &nero_runbook::Run) -> CockpitView {
        let mut v = cockpit_view(run, self.me);
        for f in v.steps.iter_mut().flat_map(|s| s.files.iter_mut()) {
            f.here = ws.has_blob(&f.hash);
        }
        v
    }

    /// Keeps a copy of the file at `path` as evidence on the step and signs its name, size and
    /// hash. Text files are redacted first; the original is not changed.
    pub async fn attach_file(
        &self,
        run: &str,
        step: &str,
        path: &std::path::Path,
    ) -> Result<CockpitView, String> {
        let id = parse_run(run)?;
        let ws = self.workspace().await?;
        let key = ws.device_key().map_err(|e| explain(&e))?;
        let (run, _) = ws
            .attach_file(&key, id, step.into(), path)
            .await
            .map_err(|e| explain(&e))?;
        Ok(self.view(&ws, &run))
    }

    /// Re-hashes every attached file of the run: the names of those whose kept bytes changed
    /// since they were attached, and of those missing here.
    pub async fn check_files(&self, run: &str) -> Result<FileReport, String> {
        let ws = self.workspace().await?;
        let run = self.load(&ws, run).await?;
        let mut report = FileReport::default();
        for c in ws.check_files(&run) {
            match c.problem {
                None => report.intact += 1,
                Some(nero_workspace::FileProblem::Missing) => report.missing.push(c.name),
                Some(nero_workspace::FileProblem::Changed) => report.changed.push(c.name),
            }
        }
        Ok(report)
    }

    /// Starts a run of the runbook file at `path` (relative paths are relative to the workspace).
    pub async fn start_run(&self, path: &str) -> Result<CockpitView, String> {
        let trimmed = path.trim().trim_matches('"');
        if trimmed.is_empty() {
            return Err(
                "Enter the path of a runbook file, for example runbooks/cutover.yaml.".into(),
            );
        }
        let file = PathBuf::from(trimmed);
        let file = if file.is_absolute() {
            file
        } else {
            self.root.join(file)
        };
        let (runbook, parts) =
            nero_workspace::read_runbook_with_parts(&file).map_err(|e| explain(&e))?;
        let ws = self.workspace().await?;
        let key = ws.device_key().map_err(|e| explain(&e))?;
        let run = ws
            .start_run_with_parts(&key, runbook, parts)
            .await
            .map_err(|e| explain(&e))?;
        Ok(cockpit_view(&run, self.me))
    }

    pub async fn act(
        &self,
        run: &str,
        action: &str,
        step: Option<&str>,
        note: Option<&str>,
        rationale: Option<&str>,
        values: BTreeMap<String, String>,
    ) -> Result<CockpitView, String> {
        let command = command_for(action, step, note, rationale, values)?;
        self.record(run, command).await
    }

    /// Gives a runbook variable its value in this run (empty: back to the default).
    pub async fn set_variable(
        &self,
        run: &str,
        name: &str,
        value: &str,
    ) -> Result<CockpitView, String> {
        self.record(
            run,
            Command::SetVariable {
                name: name.trim().to_owned(),
                value: value.to_owned(),
            },
        )
        .await
    }

    pub async fn open_point(
        &self,
        run: &str,
        text: &str,
        step: Option<String>,
    ) -> Result<CockpitView, String> {
        self.record(
            run,
            Command::OpenPoint {
                text: text.to_owned(),
                step: step.filter(|s| !s.is_empty()).map(Into::into),
            },
        )
        .await
    }

    pub async fn close_point(
        &self,
        run: &str,
        number: u32,
        note: &str,
    ) -> Result<CockpitView, String> {
        self.record(
            run,
            Command::ClosePoint {
                number,
                note: note.to_owned(),
            },
        )
        .await
    }

    pub async fn invite(
        &self,
        run: &str,
        device: &str,
        agent: bool,
    ) -> Result<CockpitView, String> {
        let device = DeviceId::from_hex(&device.trim().to_ascii_lowercase()).ok_or_else(|| {
            "A device id is 64 characters, made of 0-9 and a-f. Copy it from the other device."
                .to_owned()
        })?;
        let role = if agent { Role::Agent } else { Role::Operator };
        self.record(
            run,
            Command::AddParticipant {
                recipient: None,
                device,
                role,
            },
        )
        .await
    }

    /// Starts the run of the runbook a `kind: runbook` step links to. Returns the child's cockpit.
    pub async fn start_child(&self, run: &str, step: &str) -> Result<CockpitView, String> {
        let id = parse_run(run)?;
        let ws = self.workspace().await?;
        let key = ws.device_key().map_err(|e| explain(&e))?;
        let child = ws
            .start_child(&key, id, &step.into())
            .await
            .map_err(|e| explain(&e))?;
        Ok(cockpit_view(&child, self.me))
    }

    /// Ends a `kind: runbook` step with the outcome of its child run.
    pub async fn end_child(&self, run: &str, step: &str) -> Result<CockpitView, String> {
        let id = parse_run(run)?;
        let ws = self.workspace().await?;
        let key = ws.device_key().map_err(|e| explain(&e))?;
        let run = ws
            .end_child(&key, id, &step.into())
            .await
            .map_err(|e| explain(&e))?;
        Ok(cockpit_view(&run, self.me))
    }

    async fn record(&self, run: &str, command: Command) -> Result<CockpitView, String> {
        let id = parse_run(run)?;
        let ws = self.workspace().await?;
        let key = ws.device_key().map_err(|e| explain(&e))?;
        let run = ws
            .record(&key, id, command)
            .await
            .map_err(|e| explain(&e))?;
        Ok(self.view(&ws, &run))
    }

    /// Writes `evidence-<run>.json` into the workspace folder and returns its path.
    pub async fn export_pack(&self, run: &str) -> Result<String, String> {
        let ws = self.workspace().await?;
        let run = self.load(&ws, run).await?;
        let pack = report::evidence_pack(&run);
        let text = serde_json::to_string_pretty(&pack)
            .map_err(|e| format!("The evidence pack could not be written: {e}"))?;
        let path = self.root.join(format!("evidence-{}.json", run.id()));
        std::fs::write(&path, text)
            .map_err(|e| format!("Could not write {}: {e}", path.display()))?;
        Ok(path.display().to_string())
    }

    /// Writes the run's execution record (Markdown) next to the runs and says where.
    pub async fn write_record(&self, run: &str) -> Result<String, String> {
        let ws = self.workspace().await?;
        let run = self.load(&ws, run).await?;
        let path = self.root.join(format!("record-{}.md", run.id()));
        std::fs::write(&path, report::execution_record(&run))
            .map_err(|e| format!("Could not write {}: {e}", path.display()))?;
        Ok(path.display().to_string())
    }
}

pub(crate) fn parse_run(run: &str) -> Result<RunId, String> {
    run.trim()
        .parse()
        .map_err(|_| "That run id is not valid. Pick a run from the list.".to_owned())
}

fn present(text: Option<&str>) -> Option<String> {
    text.map(str::trim)
        .filter(|t| !t.is_empty())
        .map(str::to_owned)
}

/// The values the operator gave, without the fields left empty.
fn filled(values: BTreeMap<String, String>) -> BTreeMap<String, String> {
    values
        .into_iter()
        .map(|(k, v)| (k, v.trim().to_owned()))
        .filter(|(_, v)| !v.is_empty())
        .collect()
}

/// Turns what the interface sent into an engine command, checking the fields each one needs.
pub fn command_for(
    action: &str,
    step: Option<&str>,
    note: Option<&str>,
    rationale: Option<&str>,
    values: BTreeMap<String, String>,
) -> Result<Command, String> {
    let step_id = || {
        present(step)
            .map(StepId::from)
            .ok_or_else(|| "Pick a step first.".to_owned())
    };
    let note = present(note);
    let rationale = present(rationale);
    Ok(match action {
        "start" => Command::Start { step: step_id()? },
        "pass" => Command::Pass {
            step: step_id()?,
            note,
            values: filled(values),
        },
        "fail" => Command::Fail {
            step: step_id()?,
            note,
            values: filled(values),
        },
        "retry" => Command::Retry { step: step_id()? },
        "skip" => Command::Skip {
            step: step_id()?,
            reason: note
                .or(rationale)
                .ok_or("Say why this step is skipped. The reason is kept in the history.")?,
        },
        "note" => Command::Note {
            step: present(step).map(StepId::from),
            text: note.ok_or("Write the note first.")?,
        },
        "gate_go" | "gate_nogo" => Command::Gate {
            step: step_id()?,
            decision: if action == "gate_go" {
                Decision::Go
            } else {
                Decision::NoGo
            },
            rationale: rationale
                .or(note)
                .ok_or("Give a reason for the decision. It is kept in the signed history.")?,
        },
        "deviate" => Command::Deviate {
            step: step_id()?,
            instead: note.ok_or("Say what was done instead of what the runbook says.")?,
            why: rationale.ok_or("Say why it was done differently.")?,
        },
        "attach" => Command::AttachOutput {
            step: step_id()?,
            text: note.ok_or("Paste the output to attach.")?,
        },
        "close" => Command::Close { note },
        "cancel" => Command::Cancel {
            reason: note
                .or(rationale)
                .ok_or("Say why the run is cancelled. The reason is kept in the history.")?,
        },
        other => return Err(format!("Unknown action \"{other}\".")),
    })
}

/// The error and what caused it, in words an operator can act on.
pub fn explain(error: &Error) -> String {
    match error {
        Error::Rejected(e) => explain_refusal(e),
        other => {
            let mut text = other.to_string();
            let mut source = std::error::Error::source(other);
            while let Some(cause) = source {
                text.push_str(": ");
                text.push_str(&cause.to_string());
                source = cause.source();
            }
            text
        }
    }
}

fn explain_refusal(e: &RunError) -> String {
    match e {
        RunError::DependenciesNotMet { step, waiting_on } => {
            let list: Vec<&str> = waiting_on.iter().map(StepId::as_str).collect();
            format!(
                "Step \"{step}\" cannot start yet. Finish \"{}\" first.",
                list.join("\", \"")
            )
        }
        RunError::InvalidTransition { step, source } => {
            let now = source.from.to_string().to_lowercase();
            format!(
                "Step \"{step}\" is {now}, so it cannot be {} now. Someone may have changed it; the view has been refreshed.",
                match format!("{:?}", source.transition).as_str() {
                    "Start" => "started",
                    "Pass" => "marked passed",
                    "Fail" => "marked failed",
                    "Skip" => "skipped",
                    "Retry" => "retried",
                    _ => "changed that way",
                }
            )
        }
        RunError::ApproverIsExecutor { step } => format!(
            "You ran a step this gate (\"{step}\") guards, so someone else must decide it. Ask another operator to approve."
        ),
        RunError::RunClosed => "This run was cancelled. Nothing more can be recorded.".to_owned(),
        RunError::NotAParticipant(device) => format!(
            "This device ({}) is not part of the run. Ask the device that started it to add this one.",
            device.short()
        ),
        RunError::OnlyCreatorInvites => {
            "Only the device that started the run can add others to it.".to_owned()
        }
        RunError::FieldMissing { step, field } => {
            format!("Step \"{step}\" needs \"{field}\" filled in before it can pass.")
        }
        RunError::BadField {
            step,
            field,
            reason,
        } => format!("Step \"{step}\": \"{field}\" {reason}."),
        RunError::VariableMissing { step, name } => format!(
            "Step \"{step}\" uses {name}, which has no value yet. Fill it in, then start the step."
        ),
        RunError::UnknownVariable(name) => format!("This runbook has no variable {name}."),
        RunError::UnknownPoint(n) => format!("There is no open point {n}."),
        RunError::PointAlreadyClosed(n) => {
            format!("Open point {n} was already closed, perhaps on another device.")
        }
        RunError::EmptyPoint => "Write what the open point is about.".to_owned(),
        RunError::AgentNotAllowed { action } => {
            format!("AI agents may not {action}. A person has to do this.")
        }
        other => other.to_string(),
    }
}

/// What re-hashing a run's attached files found.
#[derive(Clone, Debug, Default, serde::Serialize)]
pub struct FileReport {
    pub intact: usize,
    pub changed: Vec<String>,
    pub missing: Vec<String>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use nero_log::DeviceKey;

    const DEMO: &str = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../fixtures/synthetic/db-migration.yaml"
    );

    struct Env {
        _root: tempfile::TempDir,
        _home: tempfile::TempDir,
        session: Session,
    }

    async fn env() -> Env {
        let root = tempfile::tempdir().expect("tempdir");
        let home = tempfile::tempdir().expect("tempdir");
        let session = Session::open(root.path(), home.path())
            .await
            .expect("opens");
        Env {
            _root: root,
            _home: home,
            session,
        }
    }

    #[test]
    fn values_are_trimmed_and_empty_ones_left_out() {
        let values = BTreeMap::from([
            ("size".to_owned(), " 42 ".to_owned()),
            ("check-01".to_owned(), "true".to_owned()),
            ("note".to_owned(), "  ".to_owned()),
        ]);
        assert_eq!(
            command_for("pass", Some("a"), None, None, values),
            Ok(Command::Pass {
                step: "a".into(),
                note: None,
                values: BTreeMap::from([
                    ("check-01".to_owned(), "true".to_owned()),
                    ("size".to_owned(), "42".to_owned()),
                ]),
            })
        );
    }

    #[test]
    fn actions_map_to_commands() {
        assert_eq!(
            command_for("start", Some("a"), None, None, Default::default()),
            Ok(Command::Start { step: "a".into() })
        );
        assert_eq!(
            command_for("pass", Some("a"), Some("  ok "), None, Default::default()),
            Ok(Command::Pass {
                step: "a".into(),
                note: Some("ok".into()),
                values: Default::default(),
            })
        );
        assert_eq!(
            command_for("fail", Some("a"), Some(" "), None, Default::default()),
            Ok(Command::Fail {
                step: "a".into(),
                note: None,
                values: Default::default(),
            })
        );
        assert_eq!(
            command_for("note", None, Some("hi"), None, Default::default()),
            Ok(Command::Note {
                step: None,
                text: "hi".into()
            })
        );
        assert!(matches!(
            command_for(
                "gate_nogo",
                Some("g"),
                None,
                Some("window closed"),
                Default::default()
            ),
            Ok(Command::Gate {
                decision: Decision::NoGo,
                ..
            })
        ));
        assert!(matches!(
            command_for("cancel", None, Some("stop"), None, Default::default()),
            Ok(Command::Cancel { .. })
        ));
    }

    #[test]
    fn missing_fields_are_explained() {
        assert!(
            command_for("skip", Some("a"), None, None, Default::default())
                .unwrap_err()
                .contains("why")
        );
        assert!(
            command_for("gate_go", Some("g"), None, Some("  "), Default::default())
                .unwrap_err()
                .contains("reason")
        );
        assert!(
            command_for("note", None, Some(""), None, Default::default())
                .unwrap_err()
                .contains("note")
        );
        assert!(
            command_for("start", None, None, None, Default::default())
                .unwrap_err()
                .contains("step")
        );
        assert!(
            command_for("dance", Some("a"), None, None, Default::default())
                .unwrap_err()
                .contains("Unknown")
        );
    }

    #[tokio::test]
    async fn empty_workspace_has_no_runs() {
        let e = env().await;
        assert!(e.session.list_runs().await.expect("lists").is_empty());
        let who = e.session.whoami();
        assert_eq!(who.device.len(), 64);
        assert_eq!(who.short, &who.device[..8]);
    }

    #[tokio::test]
    async fn a_deviation_shows_on_the_step_and_the_run_closes_when_done() {
        let e = env().await;
        let s = &e.session;
        let small = e._root.path().join("small.yaml");
        std::fs::write(
            &small,
            "id: 0193a5f0-0000-7000-8000-0000000000c8\ntitle: s\nrevision: 1\nsteps:\n  - {id: copy, title: Copy, kind: manual}\n  - {id: check, title: Check, kind: manual, final: true}\n",
        )
        .unwrap();
        let v = s.start_run(small.to_str().unwrap()).await.expect("starts");
        let run = v.run_id.clone();
        assert!(!v.can_close && v.closed.is_none());
        assert!(v.steps[1].is_final);
        let act = |action: &'static str,
                   step: Option<&'static str>,
                   note: Option<&'static str>,
                   why: Option<&'static str>| {
            s.act(&run, action, step, note, why, Default::default())
        };
        assert!(
            act("deviate", Some("copy"), Some("rsync"), None)
                .await
                .is_err()
        );
        let v = act("deviate", Some("copy"), Some("used rsync"), Some("no scp"))
            .await
            .expect("deviation");
        assert_eq!(v.steps[0].deviations[0].instead, "used rsync");
        assert!(v.steps[0].deviations[0].you);
        assert_eq!(
            v.steps[0].state, "ready",
            "a deviation does not start or pass a step"
        );
        for step in ["copy", "check"] {
            act("start", Some(step), None, None).await.expect("start");
            act("pass", Some(step), None, None).await.expect("pass");
        }
        let v = s.cockpit(&run).await.expect("view");
        assert!(v.can_close);
        let v = act("close", None, Some("all good"), None)
            .await
            .expect("close");
        assert_eq!(v.closed.as_ref().unwrap().note.as_deref(), Some("all good"));
        assert!(!v.can_close && !v.can_cancel);
    }
    #[tokio::test]
    async fn output_is_attached_to_a_running_step_and_the_proof_shows_once_it_ends() {
        let e = env().await;
        let s = &e.session;
        let file = e._root.path().join("out.yaml");
        std::fs::write(
            &file,
            "id: 0193a5f0-0000-7000-8000-0000000000c9\ntitle: s\nrevision: 1\nsteps:\n  - {id: dump, title: Dump, kind: shell, command: echo hi}\n",
        )
        .unwrap();
        let v = s.start_run(file.to_str().unwrap()).await.expect("starts");
        let run = v.run_id.clone();
        assert!(
            !v.steps[0].actions.contains(&"attach"),
            "not before it starts"
        );
        assert_eq!(v.steps[0].proof, None);
        let act = |action: &'static str, note: Option<&'static str>| {
            s.act(&run, action, Some("dump"), note, None, Default::default())
        };
        let v = act("start", None).await.expect("start");
        assert!(v.steps[0].actions.contains(&"attach"));
        assert!(act("attach", None).await.is_err(), "nothing to attach");
        let v = act("attach", Some("hi\nthere")).await.expect("attach");
        let out = &v.steps[0].outputs[0];
        assert_eq!(
            (out.text.as_str(), out.lines, out.you),
            ("hi\nthere", 2, true)
        );
        let v = act("pass", None).await.expect("pass");
        assert_eq!(v.steps[0].proof, Some("declared"));
    }

    #[tokio::test]
    async fn a_file_attached_to_a_step_shows_and_its_check_finds_a_change() {
        let e = env().await;
        let s = &e.session;
        let file = e._root.path().join("f.yaml");
        std::fs::write(
            &file,
            "id: 0193a5f0-0000-7000-8000-0000000000cc\ntitle: s\nrevision: 1\nsteps:\n  - {id: dump, title: Dump, kind: shell, command: echo hi}\n",
        )
        .unwrap();
        let v = s.start_run(file.to_str().unwrap()).await.expect("starts");
        let run = v.run_id.clone();
        s.act(&run, "start", Some("dump"), None, None, Default::default())
            .await
            .expect("start");
        let evidence = e._root.path().join("evidence.txt");
        std::fs::write(&evidence, "3 tables\n").unwrap();
        let v = s
            .attach_file(&run, "dump", &evidence)
            .await
            .expect("attach");
        let f = &v.steps[0].files[0];
        assert_eq!(
            (f.name.as_str(), f.size, f.here, f.you),
            ("evidence.txt", 9, true, true)
        );
        let r = s.check_files(&run).await.unwrap();
        assert_eq!((r.intact, r.changed.len()), (1, 0));

        let ws = s.workspace().await.unwrap();
        std::fs::write(ws.blob_path(&f.hash), "4 tables\n").unwrap();
        let r = s.check_files(&run).await.unwrap();
        assert_eq!(r.changed, vec!["evidence.txt".to_owned()]);
        std::fs::remove_file(ws.blob_path(&f.hash)).unwrap();
        assert!(!s.cockpit(&run).await.unwrap().steps[0].files[0].here);
    }

    #[tokio::test]
    async fn the_run_view_carries_the_runbooks_design() {
        let e = env().await;
        let s = &e.session;
        let file = e._root.path().join("designed.yaml");
        std::fs::write(
            &file,
            "id: 0193a5f0-0000-7000-8000-0000000000c9\ntitle: s\nrevision: 1\ndesign:\n  layout: one_column\n  sections: [command, expected]\n  accent: '#2F6F4E'\n  cover: {owner: Platform, tags: [db]}\nsteps:\n  - {id: copy, title: Copy, kind: shell, command: cp a b}\n",
        )
        .unwrap();
        let v = s.start_run(file.to_str().unwrap()).await.expect("starts");
        let design = v.design.expect("design");
        assert_eq!(design.layout, nero_core::design::Layout::OneColumn);
        assert_eq!(design.accent.as_deref(), Some("#2F6F4E"));
        assert_eq!(design.cover.unwrap().owner.as_deref(), Some("Platform"));
        let json = serde_json::to_value(s.cockpit(&v.run_id).await.unwrap()).unwrap();
        assert_eq!(json["design"]["layout"], "one_column");
        assert_eq!(json["design"]["sections"][0], "command");
        let plain = s.start_run(DEMO).await.expect("starts");
        assert!(plain.design.is_none());
    }

    #[tokio::test]
    async fn run_through_the_first_steps() {
        let e = env().await;
        let s = &e.session;
        let v = s.start_run(DEMO).await.expect("starts");
        assert_eq!(v.counts, "0 of 6 passed");
        let run = v.run_id.clone();

        let runs = s.list_runs().await.expect("lists");
        assert_eq!(runs.len(), 1);
        assert_eq!(runs[0].run_id, run);
        assert!(runs[0].problem.is_none());

        let v = s
            .act(
                &run,
                "start",
                Some("freeze"),
                None,
                None,
                Default::default(),
            )
            .await
            .expect("start");
        assert_eq!(v.steps[0].state, "running");
        let v = s
            .act(
                &run,
                "pass",
                Some("freeze"),
                Some("notice sent"),
                None,
                Default::default(),
            )
            .await
            .expect("pass");
        assert_eq!(v.counts, "1 of 6 passed");
        assert_eq!(
            s.cockpit(&run).await.expect("cockpit").counts,
            "1 of 6 passed"
        );
        let v = s
            .act(
                &run,
                "note",
                None,
                Some("run-level note"),
                None,
                Default::default(),
            )
            .await
            .expect("note");
        assert_eq!(v.history[0].text, "Note on the run");
    }

    #[tokio::test]
    async fn refusals_are_readable() {
        let e = env().await;
        let s = &e.session;
        let run = s.start_run(DEMO).await.expect("starts").run_id;
        let err = s
            .act(
                &run,
                "start",
                Some("backup"),
                None,
                None,
                Default::default(),
            )
            .await
            .unwrap_err();
        assert!(
            err.contains("cannot start yet") && err.contains("freeze"),
            "{err}"
        );
        let err = s
            .act(&run, "pass", Some("freeze"), None, None, Default::default())
            .await
            .unwrap_err();
        assert!(
            err.contains("ready") && err.contains("marked passed"),
            "{err}"
        );
        let err = s
            .act(&run, "start", Some("nope"), None, None, Default::default())
            .await
            .unwrap_err();
        assert!(err.contains("nope"), "{err}");
        let err = s.cockpit("not-a-run").await.unwrap_err();
        assert!(err.contains("not valid"), "{err}");
    }

    #[tokio::test]
    async fn gate_needs_someone_else() {
        let e = env().await;
        let s = &e.session;
        let run = s.start_run(DEMO).await.expect("starts").run_id;
        for (a, st) in [
            ("start", "freeze"),
            ("pass", "freeze"),
            ("start", "backup"),
            ("pass", "backup"),
        ] {
            s.act(&run, a, Some(st), None, None, Default::default())
                .await
                .expect("step");
        }
        let err = s
            .act(
                &run,
                "gate_go",
                Some("go-migrate"),
                None,
                Some("looks fine"),
                Default::default(),
            )
            .await
            .unwrap_err();
        assert!(err.contains("someone else must decide"), "{err}");
    }

    #[tokio::test]
    async fn invite_validates_the_device() {
        let e = env().await;
        let s = &e.session;
        let run = s.start_run(DEMO).await.expect("starts").run_id;
        let err = s.invite(&run, "xyz", false).await.unwrap_err();
        assert!(err.contains("64 characters"), "{err}");
        let other = DeviceKey::generate().device_id().to_hex().to_uppercase();
        let v = s
            .invite(&run, &format!(" {other} "), true)
            .await
            .expect("invites");
        assert_eq!(v.participants.len(), 2);
        assert_eq!(v.participants[1].role, "agent");
    }

    #[tokio::test]
    async fn start_run_explains_bad_paths() {
        let e = env().await;
        let s = &e.session;
        assert!(s.start_run("  ").await.unwrap_err().contains("path"));
        let err = s.start_run("nothing-here.yaml").await.unwrap_err();
        assert!(err.contains("nothing-here.yaml"), "{err}");
    }

    #[tokio::test]
    async fn exported_pack_verifies_offline() {
        let e = env().await;
        let s = &e.session;
        let run = s.start_run(DEMO).await.expect("starts").run_id;
        s.act(
            &run,
            "start",
            Some("freeze"),
            None,
            None,
            Default::default(),
        )
        .await
        .expect("start");
        let path = s.export_pack(&run).await.expect("exports");
        assert!(path.ends_with(&format!("evidence-{run}.json")), "{path}");
        let pack: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&path).expect("file")).expect("json");
        let reopened = report::verify_pack(&pack).expect("pack verifies");
        assert_eq!(reopened.id().to_string(), run);
    }

    #[tokio::test]
    async fn damaged_history_shows_in_the_list() {
        let e = env().await;
        let s = &e.session;
        let run = s.start_run(DEMO).await.expect("starts").run_id;
        // Forget the head this device saw, then remember a different, later one by forging the
        // saved head file: the device sees the history as "truncated".
        let heads = s.home.join("heads").join(format!("{run}.json"));
        let text = std::fs::read_to_string(&heads).expect("head");
        let forged = text.replacen("\"seq\":1", "\"seq\":9", 1);
        assert_ne!(text, forged, "head file has an expected shape: {text}");
        std::fs::write(&heads, forged).expect("write");
        let runs = s.list_runs().await.expect("lists");
        assert!(runs[0].problem.is_some());
        assert!(s.cockpit(&run).await.is_err());
    }
}
