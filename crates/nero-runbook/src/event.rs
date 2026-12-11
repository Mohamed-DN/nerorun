use std::collections::BTreeMap;

use nero_core::{DeviceId, RunId, Runbook, StepId};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Decision {
    Go,
    NoGo,
}

/// What a participant may do in a run.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    /// A person: may do everything the runbook rules allow.
    Operator,
    /// An AI agent with its own key: may only execute steps marked `agent: true` and add notes.
    Agent,
}

/// What an operator asks for. Validated before anything is written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Command {
    Start {
        step: StepId,
    },
    Pass {
        step: StepId,
        note: Option<String>,
        /// Values of the step's fields, by field id.
        values: BTreeMap<String, String>,
    },
    Fail {
        step: StepId,
        note: Option<String>,
        values: BTreeMap<String, String>,
    },
    Skip {
        step: StepId,
        reason: String,
    },
    /// Opens a new attempt on a failed step; earlier attempts are kept.
    Retry {
        step: StepId,
    },
    /// Records the run started for a `kind: runbook` step: the step is running until that run ends.
    StartChild {
        step: StepId,
        run: RunId,
    },
    /// Ends a `kind: runbook` step with the outcome of the run it started.
    EndChild {
        step: StepId,
        run: RunId,
        passed: bool,
    },
    Note {
        step: Option<StepId>,
        text: String,
    },
    Gate {
        step: StepId,
        decision: Decision,
        rationale: String,
    },
    /// Admits another device to the run. Only the run's creator may do this.
    AddParticipant {
        device: DeviceId,
        role: Role,
        /// Its mailbox encryption key, from `nero whoami`.
        recipient: Option<String>,
    },
    /// Withdraws a device's right to record, from now on (stolen laptop, leaked key). Only the
    /// run's creator, never itself. What the device recorded before stays valid.
    RevokeParticipant {
        device: DeviceId,
        reason: String,
    },
    Cancel {
        reason: String,
    },
    /// Gives a runbook variable its value for this run, from now on. An empty value goes back to
    /// the runbook's default.
    SetVariable {
        name: String,
        value: String,
    },
    /// Raises an open point: a question or loose end to settle, optionally about a step. It gets
    /// the next number.
    OpenPoint {
        text: String,
        step: Option<StepId>,
    },
    /// Closes an open point, saying how it was settled.
    ClosePoint {
        number: u32,
        note: String,
    },
    /// Declares that a step was (or is being) done differently from the runbook: what was done
    /// instead, and why. Recorded on its own; it never passes or fails the step.
    Deviate {
        step: StepId,
        instead: String,
        why: String,
    },
    /// Attaches what a step's command printed, pasted by whoever ran it, to the step's current
    /// attempt. Secrets the patterns recognise are removed before signing. At most
    /// [`crate::MAX_OUTPUT`] bytes.
    AttachOutput {
        step: StepId,
        text: String,
    },
    /// Attaches a file to a step's current attempt as evidence. Only its name, size and BLAKE3
    /// hash are signed; the bytes are kept by the workspace, which checks them against the hash.
    AttachFile {
        step: StepId,
        /// The file's own name, without any folder.
        name: String,
        size: u64,
        /// BLAKE3 of the bytes kept, in lowercase hex.
        hash: String,
    },
    /// Closes a run whose steps are all done and whose final checks passed. Nothing more can be
    /// recorded after it.
    Close {
        note: Option<String>,
    },
}

impl Command {
    /// The same command with every secret the patterns recognise removed from its free text and
    /// field values (see [`nero_core::redact`]). Applied before a command is decided and signed.
    pub fn redacted(self) -> Self {
        let clean = |text: String| nero_core::redact::redact(&text).text;
        let clean_values = |values: BTreeMap<String, String>| {
            values.into_iter().map(|(k, v)| (k, clean(v))).collect()
        };
        match self {
            Command::Pass { step, note, values } => Command::Pass {
                step,
                note: note.map(clean),
                values: clean_values(values),
            },
            Command::Fail { step, note, values } => Command::Fail {
                step,
                note: note.map(clean),
                values: clean_values(values),
            },
            Command::Skip { step, reason } => Command::Skip {
                step,
                reason: clean(reason),
            },
            Command::Note { step, text } => Command::Note {
                step,
                text: clean(text),
            },
            Command::Gate {
                step,
                decision,
                rationale,
            } => Command::Gate {
                step,
                decision,
                rationale: clean(rationale),
            },
            Command::Cancel { reason } => Command::Cancel {
                reason: clean(reason),
            },
            Command::RevokeParticipant { device, reason } => Command::RevokeParticipant {
                device,
                reason: clean(reason),
            },
            Command::SetVariable { name, value } => Command::SetVariable {
                name,
                value: clean(value),
            },
            Command::OpenPoint { text, step } => Command::OpenPoint {
                text: clean(text),
                step,
            },
            Command::ClosePoint { number, note } => Command::ClosePoint {
                number,
                note: clean(note),
            },
            Command::Deviate { step, instead, why } => Command::Deviate {
                step,
                instead: clean(instead),
                why: clean(why),
            },
            Command::Close { note } => Command::Close {
                note: note.map(clean),
            },
            other @ Command::AttachFile { .. } => other,
            Command::AttachOutput { step, text } => Command::AttachOutput {
                step,
                text: clean(text),
            },
            other @ (Command::Start { .. }
            | Command::StartChild { .. }
            | Command::EndChild { .. }
            | Command::Retry { .. }
            | Command::AddParticipant { .. }) => other,
        }
    }

    /// The free text a person or agent typed into this command (notes, reasons, rationales).
    pub fn text(&self) -> Option<&str> {
        match self {
            Command::Pass { note, .. } | Command::Fail { note, .. } => note.as_deref(),
            Command::Skip { reason, .. }
            | Command::RevokeParticipant { reason, .. }
            | Command::Cancel { reason } => Some(reason),
            Command::Note { text, .. } => Some(text),
            Command::Gate { rationale, .. } => Some(rationale),
            Command::SetVariable { value, .. } => Some(value),
            Command::OpenPoint { text, .. } => Some(text),
            Command::ClosePoint { note, .. } => Some(note),
            Command::Deviate { instead, .. } => Some(instead),
            Command::Close { note } => note.as_deref(),
            Command::AttachOutput { text, .. } => Some(text),
            Command::AttachFile { .. } => None,
            Command::Start { .. }
            | Command::Retry { .. }
            | Command::StartChild { .. }
            | Command::EndChild { .. }
            | Command::AddParticipant { .. } => None,
        }
    }
}

/// What was recorded. Payload of the signed log.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
// `RunCreated` carries the whole runbook and happens once per run; boxing it would change every
// place that builds or reads it for no gain.
#[allow(clippy::large_enum_variant)]
pub enum RunEvent {
    RunCreated {
        run: RunId,
        runbook_hash: String,
        runbook: Runbook,
        /// Devices allowed to write to this run. The creator is always the first.
        participants: Vec<DeviceId>,
        /// The creator's mailbox encryption key (`age1pq1...`, ML-KEM-768 + X25519). Absent in runs
        /// created before encryption.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        recipient: Option<String>,
        /// The files a Markdown runbook was put together from (`include:`), with their BLAKE3. Their
        /// text is already in `runbook`; this says where it came from.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        parts: Vec<nero_core::parts::PartFile>,
    },
    StepStarted {
        step: StepId,
        attempt: u32,
    },
    StepPassed {
        step: StepId,
        attempt: u32,
        note: Option<String>,
        /// Values of the step's fields, by field id. Absent when none were given.
        #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
        values: BTreeMap<String, String>,
    },
    StepFailed {
        step: StepId,
        attempt: u32,
        note: Option<String>,
        #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
        values: BTreeMap<String, String>,
    },
    StepSkipped {
        step: StepId,
        reason: String,
    },
    StepRetried {
        step: StepId,
        attempt: u32,
    },
    /// A `kind: runbook` step started its child run.
    ChildStarted {
        step: StepId,
        attempt: u32,
        run: RunId,
    },
    /// The child run of a `kind: runbook` step ended; the step passed or failed with it.
    ChildEnded {
        step: StepId,
        attempt: u32,
        run: RunId,
        passed: bool,
    },
    NoteAdded {
        step: Option<StepId>,
        text: String,
    },
    GateDecided {
        step: StepId,
        decision: Decision,
        rationale: String,
    },
    RunCancelled {
        reason: String,
    },
    ParticipantAdded {
        device: DeviceId,
        role: Role,
        /// The device's mailbox encryption key. Adding a participant again with a key sets it.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        recipient: Option<String>,
    },
    ParticipantRevoked {
        device: DeviceId,
        reason: String,
    },
    VariableSet {
        name: String,
        value: String,
    },
    PointOpened {
        number: u32,
        text: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        step: Option<StepId>,
    },
    PointClosed {
        number: u32,
        note: String,
    },
    DeviationDeclared {
        step: StepId,
        attempt: u32,
        instead: String,
        why: String,
    },
    RunClosed {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        note: Option<String>,
    },
    OutputAttached {
        step: StepId,
        attempt: u32,
        text: String,
    },
    FileAttached {
        step: StepId,
        attempt: u32,
        name: String,
        size: u64,
        hash: String,
    },
}

impl RunEvent {
    /// The step this event is about, if any.
    pub fn step(&self) -> Option<&StepId> {
        match self {
            RunEvent::StepStarted { step, .. }
            | RunEvent::StepPassed { step, .. }
            | RunEvent::StepFailed { step, .. }
            | RunEvent::StepSkipped { step, .. }
            | RunEvent::StepRetried { step, .. }
            | RunEvent::ChildStarted { step, .. }
            | RunEvent::ChildEnded { step, .. }
            | RunEvent::GateDecided { step, .. }
            | RunEvent::DeviationDeclared { step, .. }
            | RunEvent::OutputAttached { step, .. }
            | RunEvent::FileAttached { step, .. } => Some(step),
            RunEvent::NoteAdded { step, .. } => step.as_ref(),
            RunEvent::RunCreated { .. }
            | RunEvent::RunCancelled { .. }
            | RunEvent::ParticipantAdded { .. }
            | RunEvent::ParticipantRevoked { .. }
            | RunEvent::VariableSet { .. }
            | RunEvent::PointClosed { .. }
            | RunEvent::RunClosed { .. } => None,
            RunEvent::PointOpened { step, .. } => step.as_ref(),
        }
    }

    /// What this event records, in words, for notes, reports and timelines.
    pub fn describe(&self) -> String {
        let with = |what: String, text: &Option<String>| match text {
            Some(t) => format!("{what} ({t})"),
            None => what,
        };
        match self {
            RunEvent::RunCreated { .. } => "created the run".into(),
            RunEvent::StepStarted { step, attempt } if *attempt > 1 => {
                format!("started `{step}` (attempt {attempt})")
            }
            RunEvent::StepStarted { step, .. } => format!("started `{step}`"),
            RunEvent::StepPassed { step, note, .. } => with(format!("PASSED `{step}`"), note),
            RunEvent::StepFailed { step, note, .. } => with(format!("FAILED `{step}`"), note),
            RunEvent::StepSkipped { step, reason } => format!("skipped `{step}` ({reason})"),
            RunEvent::StepRetried { step, .. } => format!("retried `{step}`"),
            RunEvent::ChildStarted { step, run, .. } => {
                format!(
                    "started run {} for `{step}`",
                    run.to_string().get(..8).unwrap_or_default()
                )
            }
            RunEvent::ChildEnded {
                step, run, passed, ..
            } => format!(
                "{} `{step}`: its run {} {}",
                if *passed { "PASSED" } else { "FAILED" },
                run.to_string().get(..8).unwrap_or_default(),
                if *passed {
                    "succeeded"
                } else {
                    "did not succeed"
                }
            ),
            RunEvent::NoteAdded { text, .. } => format!("noted: {text}"),
            RunEvent::GateDecided {
                step,
                decision,
                rationale,
            } => {
                let d = match decision {
                    Decision::Go => "GO",
                    Decision::NoGo => "NO-GO",
                };
                format!("decided {d} on `{step}` ({rationale})")
            }
            RunEvent::RunCancelled { reason } => format!("cancelled the run ({reason})"),
            RunEvent::ParticipantAdded { device, role, .. } => match role {
                Role::Operator => format!("invited {} as an operator", device.short()),
                Role::Agent => format!("invited {} as an AI agent", device.short()),
            },
            RunEvent::ParticipantRevoked { device, reason } => {
                format!("revoked {} ({reason})", device.short())
            }
            RunEvent::VariableSet { name, value } if value.is_empty() => {
                format!("reset {name} to the runbook's default")
            }
            RunEvent::VariableSet { name, value } => format!("set {name} to `{value}`"),
            RunEvent::PointOpened { number, text, .. } => {
                format!("raised open point {number}: {text}")
            }
            RunEvent::PointClosed { number, note } => {
                format!("closed open point {number} ({note})")
            }
            RunEvent::DeviationDeclared {
                step, instead, why, ..
            } => format!("declared a deviation on `{step}`: {instead} (because {why})"),
            RunEvent::RunClosed { note } => with("closed the run".into(), note),
            RunEvent::FileAttached {
                step, name, size, ..
            } => format!("attached the file {name} ({size} bytes) to `{step}`"),
            RunEvent::OutputAttached { step, text, .. } => format!(
                "attached {} line(s) of output to `{step}`",
                text.lines().count()
            ),
        }
    }

    /// The command that, validated against the state before this event, must produce exactly this
    /// event. Replay uses it to re-check every recorded event against the engine's rules.
    pub fn as_command(&self) -> Option<Command> {
        Some(match self.clone() {
            RunEvent::RunCreated { .. } => return None,
            RunEvent::StepStarted { step, .. } => Command::Start { step },
            RunEvent::StepPassed {
                step, note, values, ..
            } => Command::Pass { step, note, values },
            RunEvent::StepFailed {
                step, note, values, ..
            } => Command::Fail { step, note, values },
            RunEvent::StepSkipped { step, reason } => Command::Skip { step, reason },
            RunEvent::StepRetried { step, .. } => Command::Retry { step },
            RunEvent::ChildStarted { step, run, .. } => Command::StartChild { step, run },
            RunEvent::ChildEnded {
                step, run, passed, ..
            } => Command::EndChild { step, run, passed },
            RunEvent::NoteAdded { step, text } => Command::Note { step, text },
            RunEvent::GateDecided {
                step,
                decision,
                rationale,
            } => Command::Gate {
                step,
                decision,
                rationale,
            },
            RunEvent::RunCancelled { reason } => Command::Cancel { reason },
            RunEvent::ParticipantAdded {
                device,
                role,
                recipient,
            } => Command::AddParticipant {
                device,
                role,
                recipient,
            },
            RunEvent::ParticipantRevoked { device, reason } => {
                Command::RevokeParticipant { device, reason }
            }
            RunEvent::VariableSet { name, value } => Command::SetVariable { name, value },
            RunEvent::PointOpened { text, step, .. } => Command::OpenPoint { text, step },
            RunEvent::PointClosed { number, note } => Command::ClosePoint { number, note },
            RunEvent::DeviationDeclared {
                step, instead, why, ..
            } => Command::Deviate { step, instead, why },
            RunEvent::RunClosed { note } => Command::Close { note },
            RunEvent::OutputAttached { step, text, .. } => Command::AttachOutput { step, text },
            RunEvent::FileAttached {
                step,
                name,
                size,
                hash,
                ..
            } => Command::AttachFile {
                step,
                name,
                size,
                hash,
            },
        })
    }
}
