//! `nero` — run provable runbooks from the command line.

mod library;
mod status;
mod sync;

use std::path::{Path, PathBuf};

use clap::{Parser, Subcommand};
use miette::{IntoDiagnostic, Result, WrapErr, miette};
use nero_core::{DeviceId, RunId, RunbookId};
use nero_runbook::{Command, Decision, Role, Run, report};
use nero_workspace::{Workspace, identity, read_runbook};

#[derive(Debug, Parser)]
#[command(
    name = "nero",
    version,
    about = "Run provable runbooks",
    propagate_version = true
)]
struct Cli {
    #[command(subcommand)]
    command: Cmd,
}

#[derive(Debug, Subcommand)]
enum LibraryCmd {
    /// List the runbooks of this workspace with their stage.
    List,
    /// Add an existing runbook file (YAML or Markdown) as a draft.
    Add { file: PathBuf },
    /// Write a new Markdown runbook and add it as a draft: from a ready-made template
    /// (`--template`, see `templates`), or from a blank one with three steps.
    New {
        file: PathBuf,
        title: String,
        #[arg(long)]
        template: Option<String>,
    },
    /// List the ready-made runbooks a new one can start from.
    Templates,
    /// Show one runbook's stage, published revision and signed history.
    Show { runbook: RunbookId },
    /// Submit the draft file, as it is now, for review by the given devices.
    Submit {
        runbook: RunbookId,
        #[arg(long = "approver", required = true, value_parser = parse_device)]
        approvers: Vec<DeviceId>,
    },
    /// Approve the content under review (its hash is shown by `show`).
    Approve { runbook: RunbookId, hash: String },
    /// Send the draft back to its author.
    RequestChanges { runbook: RunbookId, reason: String },
    /// Publish the draft file, as it is now: runs start from this revision.
    Publish { runbook: RunbookId },
    /// Open a new draft of a published runbook; the published revision stays in use.
    Edit { runbook: RunbookId },
    /// Retire a runbook: kept for the record, starts no runs.
    Retire { runbook: RunbookId, reason: String },
    /// Start a run of the published revision. Prints the run id.
    Start { runbook: RunbookId },
}

#[derive(Debug, Subcommand)]
enum KeyCmd {
    /// Say where the key is: the operating system's credential store or a file
    Where,
    /// Move a key file into the credential store, then delete the file
    Migrate,
}

#[derive(Debug, Subcommand)]
enum Cmd {
    /// Create this device's identity and a `.nero/` workspace folder here.
    Init,
    /// Print this device's full identity, to be invited into someone else's run.
    Whoami {
        /// Print instead this device's mailbox encryption key (public), for `nero run invite
        /// --mailbox-key`: runs whose participants all have one travel encrypted.
        #[arg(long)]
        mailbox_key: bool,
    },
    /// Where this device's key is kept, and moving it into the credential store
    #[command(subcommand)]
    Key(KeyCmd),
    /// Check a runbook file without running it.
    Validate { file: PathBuf },
    /// Start the run of the runbook a `kind: runbook` step links to; the step waits for it.
    StartChild { run: RunId, step: String },
    /// End a `kind: runbook` step with the outcome of its child run, once that run is over.
    EndChild { run: RunId, step: String },
    /// Move each top-level group of a Markdown runbook into its own file, `parts/<group>.md`
    /// next to it; the runbook names each part with `include:`. Steps and hash do not change.
    Split {
        file: PathBuf,
        /// Replace part files that already exist.
        #[arg(long)]
        force: bool,
    },
    /// Put a Markdown runbook and its parts back into one file.
    Join {
        file: PathBuf,
        /// Where to write it; prints it when left out.
        #[arg(short, long)]
        out: Option<PathBuf>,
    },
    /// Print a runbook's flow as a Mermaid diagram: groups as boxes, gates as diamonds, every
    /// dependency as an arrow. Paste it into a Markdown file that draws Mermaid.
    Flow { file: PathBuf },
    /// Print the JSON Schema of runbook files (for editors; see docs/guide/vscode.md).
    Schema,
    /// Turn a runbook written as plain text (parts between `====` lines, numbered sections between
    /// `----` lines) into a Markdown runbook to review and edit.
    Import {
        file: PathBuf,
        #[arg(short, long)]
        output: PathBuf,
    },
    /// Write a runbook in the other format: YAML to Markdown, Markdown to YAML.
    Convert {
        file: PathBuf,
        #[arg(short, long)]
        output: Option<PathBuf>,
    },
    /// The runbook library: drafts, review, publishing, retiring.
    #[command(subcommand)]
    Library(LibraryCmd),
    /// Runs: start, list, status, verify, export, report.
    #[command(subcommand)]
    Run(RunCmd),
    /// Record what happened to a step.
    #[command(subcommand)]
    Step(StepCmd),
    /// Decide a GO / NO-GO gate.
    #[command(subcommand)]
    Gate(GateCmd),
    /// Check an exported evidence pack on its own.
    #[command(subcommand)]
    Pack(PackCmd),
    /// Signed checkpoints of a run (C2SP notes) and witnesses that cosign them.
    #[command(subcommand)]
    Checkpoint(CheckpointCmd),
    /// Add a note to a run or to one of its steps.
    Note {
        run: RunId,
        text: String,
        #[arg(long)]
        step: Option<String>,
    },
    /// Give a runbook variable its value in a run: `nero set <run> MIG_DIR=/u01/mig`. An empty
    /// value (`MIG_DIR=`) goes back to the runbook's default.
    Set { run: RunId, assignment: String },
    /// Raise an open point in a run: a question or loose end to settle.
    Point {
        run: RunId,
        text: String,
        #[arg(long)]
        step: Option<String>,
    },
    /// Close an open point, saying how it was settled: `nero close-point <run> 2 "agreed: 23:00"`.
    ClosePoint {
        run: RunId,
        number: u32,
        note: String,
    },
    /// Declare that a step was done differently from the runbook: what was done instead, and
    /// why. Signed on its own; it does not pass the step.
    Deviate {
        run: RunId,
        step: String,
        #[arg(long)]
        instead: String,
        #[arg(long)]
        why: String,
    },
    /// Attach what a step's command printed to the step, from a file or from standard input
    /// (`-`): `pg_dump -s demo | nero attach <run> dump -`. Secrets the patterns recognise are
    /// removed before it is signed; at most 64 KiB.
    Attach {
        run: RunId,
        step: String,
        /// The file holding the output, or `-` for standard input.
        from: PathBuf,
    },
    /// Attach a file to a step as evidence: a copy is kept in `.nero/blobs/` under its BLAKE3
    /// hash (a text file redacted first) and its name, size and hash are signed.
    AttachFile {
        run: RunId,
        step: String,
        file: PathBuf,
    },
    /// Close a run once every step passed or was skipped and its final checks passed.
    Close {
        run: RunId,
        #[arg(long)]
        note: Option<String>,
    },
    /// Exchange runs with your other devices through a shared folder (cloud drive, network
    /// share, USB stick). Remembers the folder; NERO_MAILBOX also sets it.
    ///
    /// A run is sent only encrypted, to its participants' mailbox keys. While one of them has no
    /// key the run is not synced, unless it is allowed to travel as plain files.
    Sync {
        mailbox: Option<PathBuf>,
        /// Allow this run to be sent unencrypted while a participant has no mailbox key (kept on
        /// this device until --forbid-plain). Repeat for more runs.
        #[arg(long = "allow-plain", value_name = "RUN")]
        allow_plain: Vec<RunId>,
        /// Forbid plain files for this run again.
        #[arg(long = "forbid-plain", value_name = "RUN")]
        forbid_plain: Vec<RunId>,
    },
}

#[derive(Debug, Subcommand)]
enum RunCmd {
    /// Start a new run of a runbook. Prints the run id.
    Start {
        file: PathBuf,
        /// Print only the run id.
        #[arg(long)]
        quiet: bool,
    },
    List,
    Status {
        run: RunId,
    },
    /// Verify the run's signed history.
    Verify {
        run: RunId,
    },
    /// Write the evidence pack (JSON) to stdout or a file.
    Export {
        run: RunId,
        #[arg(short, long)]
        output: Option<PathBuf>,
    },
    /// Bring what the run learned back to its runbook: its deviations and step notes are written
    /// into a draft revision of the runbook in the library, each in its step and naming the run.
    Lessons {
        run: RunId,
    },
    /// Write the run's timeline (Markdown) for an incident review or an audit.
    Report {
        run: RunId,
        #[arg(short, long)]
        output: Option<PathBuf>,
    },
    /// Write the run's execution record (Markdown): start, end, duration and result of every step
    /// and group.
    Record {
        run: RunId,
        #[arg(short, long)]
        output: Option<PathBuf>,
    },
    /// Allow another device (see `nero whoami`) to record in this run. Creator only.
    Invite {
        run: RunId,
        device: String,
        /// Admit the device as an AI agent: it may only execute steps marked `agent: true`.
        #[arg(long)]
        agent: bool,
        /// The device's mailbox encryption key (`nero whoami --mailbox-key` on that device). Invite
        /// a device already in the run again to give it one.
        #[arg(long)]
        mailbox_key: Option<String>,
    },
    /// Withdraw a device's right to record in this run (stolen laptop, leaked agent key). Creator
    /// only. The device may be given by the short id shown in `nero run status`.
    Revoke {
        run: RunId,
        device: String,
        #[arg(long)]
        reason: String,
    },
    Cancel {
        run: RunId,
        reason: String,
    },
}

#[derive(Debug, Subcommand)]
enum CheckpointCmd {
    /// Sign the head of a run's history as a checkpoint, keep it, and print the note (or write
    /// it to --output) to hand to a witness.
    Sign {
        run: RunId,
        #[arg(long, short)]
        output: Option<PathBuf>,
    },
    /// Cosign a checkpoint note as a witness. Refused when it does not match the history held
    /// here, or contradicts a checkpoint this device cosigned before (a truncated or forked
    /// history). Prints the cosigned note, or writes it to --output.
    Witness {
        file: PathBuf,
        #[arg(long, short)]
        output: Option<PathBuf>,
    },
    /// Keep a checkpoint note (for example one a witness sent back) with the run.
    Keep { file: PathBuf },
}

#[derive(Debug, Subcommand)]
enum PackCmd {
    /// Re-verify signatures, chain, runbook rules and the summary of an evidence pack.
    Verify { file: PathBuf },
}

#[derive(Debug, Subcommand)]
enum StepCmd {
    Start {
        run: RunId,
        step: String,
    },
    Pass {
        run: RunId,
        step: String,
        #[arg(long)]
        note: Option<String>,
        /// A value for one of the step's fields, as `field=value` (repeat for each field).
        #[arg(long = "value", value_parser = parse_value)]
        values: Vec<(String, String)>,
    },
    Fail {
        run: RunId,
        step: String,
        #[arg(long)]
        note: Option<String>,
        #[arg(long = "value", value_parser = parse_value)]
        values: Vec<(String, String)>,
    },
    Skip {
        run: RunId,
        step: String,
        reason: String,
    },
    /// Open a new attempt on a failed step (earlier attempts are kept).
    Retry {
        run: RunId,
        step: String,
    },
}

#[derive(Debug, Subcommand)]
enum GateCmd {
    Go {
        run: RunId,
        step: String,
        #[arg(long)]
        rationale: String,
    },
    Nogo {
        run: RunId,
        step: String,
        #[arg(long)]
        rationale: String,
    },
}

fn home() -> Result<PathBuf> {
    Ok(identity::default_home()?)
}

async fn workspace() -> Result<Workspace> {
    Ok(Workspace::open(Path::new("."), &home()?).await?)
}

/// Loads the run, applies one command signed by this device, persists the new event.
async fn record(run: RunId, command: Command) -> Result<Run> {
    let key = identity::load(&home()?)?;
    Ok(workspace().await?.record(&key, run, command).await?)
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Cmd::Init => {
            let key = identity::load_or_create(&home()?)?;
            let ws = Workspace::init(Path::new("."), &home()?).await?;
            println!("device {}", key.device_id());
            println!(
                "workspace {}",
                ws.root().join(nero_workspace::DIR).display()
            );
        }
        Cmd::Whoami { mailbox_key: false } => {
            println!("{}", identity::load(&home()?)?.device_id());
        }
        Cmd::Whoami { mailbox_key: true } => {
            println!("{}", identity::mailbox_key(&home()?)?.recipient());
        }
        Cmd::Key(KeyCmd::Where) => {
            let home = home()?;
            match identity::storage(&home) {
                identity::Storage::Os => println!(
                    "credential store (entry named in {})",
                    home.join("device.keyref").display()
                ),
                identity::Storage::File => {
                    println!("file {}", home.join("device.key").display());
                    eprintln!(
                        "warning: anyone who can read this file can sign as this device; `nero key migrate` moves it into the credential store"
                    );
                }
                identity::Storage::None => println!("no key yet: run `nero init`"),
            }
        }
        Cmd::Key(KeyCmd::Migrate) => {
            identity::migrate(&home()?)?;
            println!("the key is in the credential store; the key file was deleted");
        }
        Cmd::Checkpoint(c) => {
            let ws = workspace().await?;
            let key = identity::load(&home()?)?;
            let out = |note: String, output: Option<PathBuf>| -> Result<()> {
                match output {
                    Some(path) => {
                        std::fs::write(&path, note).into_diagnostic()?;
                        println!("checkpoint written to {}", path.display());
                    }
                    None => print!("{note}"),
                }
                Ok(())
            };
            match c {
                CheckpointCmd::Sign { run, output } => {
                    out(ws.checkpoint(&key, run).await?, output)?
                }
                CheckpointCmd::Witness { file, output } => {
                    let note = std::fs::read_to_string(&file).into_diagnostic()?;
                    out(ws.witness(&key, &note).await?, output)?;
                }
                CheckpointCmd::Keep { file } => {
                    ws.keep_checkpoint(&std::fs::read_to_string(&file).into_diagnostic()?)?;
                    println!("checkpoint kept");
                }
            }
        }
        Cmd::Pack(PackCmd::Verify { file }) => {
            let text = std::fs::read_to_string(&file)
                .into_diagnostic()
                .wrap_err_with(|| format!("cannot read {}", file.display()))?;
            let pack: serde_json::Value = serde_json::from_str(&text).into_diagnostic()?;
            let run = report::verify_pack(&pack).into_diagnostic()?;
            println!(
                "evidence verified: run {}, {} events, summary matches the signed history",
                run.id(),
                run.events().len()
            );
            for line in report::what_it_proves(run.state()) {
                println!("  {line}");
            }
            for line in report::check_checkpoints(&pack, &run).into_diagnostic()? {
                println!("  {line}");
            }
        }
        Cmd::Schema => print!("{}", nero_core::Runbook::authoring_schema()),
        Cmd::Import { file, output } => {
            if output.exists() {
                miette::bail!(
                    "{} already exists: an import never overwrites a file",
                    output.display()
                );
            }
            let text = std::fs::read_to_string(&file).into_diagnostic()?;
            let imported = nero_core::import::plain_text(&text, nero_core::RunbookId::new())
                .into_diagnostic()?;
            std::fs::write(&output, &imported.markdown).into_diagnostic()?;
            let r = imported.report;
            println!(
                "{} parts, {} steps, {} code blocks, {} checklists: written to {}. Review kinds, risks and order before publishing.",
                r.parts,
                r.steps,
                r.code_blocks,
                r.checklists,
                output.display()
            );
        }
        Cmd::Convert { file, output } => {
            let runbook = nero_workspace::read_runbook(&file)?;
            let text = if nero_workspace::is_markdown(&file) {
                runbook.to_authored_yaml()
            } else {
                nero_core::RunbookDoc::from_runbook(&runbook).render()
            };
            match output {
                Some(path) => {
                    std::fs::write(&path, text).into_diagnostic()?;
                    println!("written to {}", path.display());
                }
                None => print!("{text}"),
            }
        }
        Cmd::Validate { file } => {
            let rb = read_runbook(&file)?;
            println!(
                "{} — revision {}, {} steps, hash {}",
                rb.title,
                rb.revision,
                rb.steps.len(),
                &rb.content_hash().to_hex()[..16]
            );
        }
        Cmd::StartChild { run, step } => {
            let key = identity::load(&home()?)?;
            let child = workspace()
                .await?
                .start_child(&key, run, &step.into())
                .await?;
            println!(
                "started run {} of {} (revision {}); end the step with `nero end-child {run} <step>` once it is over",
                child.id(),
                child.state().title,
                child.state().revision
            );
        }
        Cmd::EndChild { run, step } => {
            let key = identity::load(&home()?)?;
            let run = workspace()
                .await?
                .end_child(&key, run, &step.into())
                .await?;
            print!("{}", status::render(run.state()));
        }
        Cmd::Split { file, force } => {
            let src = std::fs::read_to_string(&file).into_diagnostic()?;
            // Checked first: the split is only written when the runbook is valid as it stands.
            let before = read_runbook(&file)?;
            let cut = nero_core::parts::split(&src).into_diagnostic()?;
            if cut.parts.is_empty() {
                println!("no top-level group with sub-steps to move: nothing written");
                return Ok(());
            }
            let dir = file.parent().unwrap_or(std::path::Path::new("."));
            for (rel, _) in &cut.parts {
                if dir.join(rel).exists() && !force {
                    miette::bail!(
                        "{} already exists; add --force to replace it",
                        dir.join(rel).display()
                    );
                }
            }
            for (rel, text) in &cut.parts {
                let target = dir.join(rel);
                if let Some(p) = target.parent() {
                    std::fs::create_dir_all(p).into_diagnostic()?;
                }
                std::fs::write(&target, text).into_diagnostic()?;
                println!("wrote {}", target.display());
            }
            std::fs::write(&file, &cut.main).into_diagnostic()?;
            let again = read_runbook(&file);
            if again.as_ref().map(|rb| rb.content_hash()).ok() != Some(before.content_hash()) {
                // Never leave a runbook that means something else: put the original back.
                std::fs::write(&file, &src).into_diagnostic()?;
                for (rel, _) in &cut.parts {
                    let _ = std::fs::remove_file(dir.join(rel));
                }
                miette::bail!("splitting would change the runbook; nothing was changed");
            }
            let again = again?;
            println!(
                "{} now names {} parts; hash {}",
                file.display(),
                cut.parts.len(),
                &again.content_hash().to_hex()[..16]
            );
        }
        Cmd::Join { file, out } => {
            let src = std::fs::read_to_string(&file).into_diagnostic()?;
            let joined = nero_workspace::join_parts(&file, &src)?;
            match out {
                Some(path) => {
                    std::fs::write(&path, &joined.text).into_diagnostic()?;
                    println!("wrote {} from {} parts", path.display(), joined.parts.len());
                }
                None => print!("{}", joined.text),
            }
        }
        Cmd::Flow { file } => print!("{}", nero_core::flow::mermaid(&read_runbook(&file)?)),
        Cmd::Library(cmd) => library::run(cmd).await?,
        Cmd::Run(cmd) => run_cmd(cmd).await?,
        Cmd::Step(cmd) => {
            let (run, command) = match cmd {
                StepCmd::Start { run, step } => (run, Command::Start { step: step.into() }),
                StepCmd::Pass {
                    run,
                    step,
                    note,
                    values,
                } => (
                    run,
                    Command::Pass {
                        step: step.into(),
                        note,
                        values: values.into_iter().collect(),
                    },
                ),
                StepCmd::Fail {
                    run,
                    step,
                    note,
                    values,
                } => (
                    run,
                    Command::Fail {
                        step: step.into(),
                        note,
                        values: values.into_iter().collect(),
                    },
                ),
                StepCmd::Skip { run, step, reason } => (
                    run,
                    Command::Skip {
                        step: step.into(),
                        reason,
                    },
                ),
                StepCmd::Retry { run, step } => (run, Command::Retry { step: step.into() }),
            };
            let run = record(run, command).await?;
            print!("{}", status::render(run.state()));
        }
        Cmd::Gate(cmd) => {
            let (run, step, decision, rationale) = match cmd {
                GateCmd::Go {
                    run,
                    step,
                    rationale,
                } => (run, step, Decision::Go, rationale),
                GateCmd::Nogo {
                    run,
                    step,
                    rationale,
                } => (run, step, Decision::NoGo, rationale),
            };
            let run = record(
                run,
                Command::Gate {
                    step: step.into(),
                    decision,
                    rationale,
                },
            )
            .await?;
            print!("{}", status::render(run.state()));
        }
        Cmd::Sync {
            mailbox,
            allow_plain,
            forbid_plain,
        } => {
            let ws = workspace().await?;
            for run in allow_plain {
                ws.allow_plain_sync(run, true)?;
                println!("run {run} may now be sent unencrypted from this device");
            }
            for run in forbid_plain {
                ws.allow_plain_sync(run, false)?;
                println!("run {run} is sent only encrypted again");
            }
            sync::sync(&ws, mailbox).await?
        }
        Cmd::Note { run, text, step } => {
            record(
                run,
                Command::Note {
                    step: step.map(Into::into),
                    text,
                },
            )
            .await?;
            println!("note recorded");
        }
        Cmd::Point { run, text, step } => {
            record(
                run,
                Command::OpenPoint {
                    text,
                    step: step.map(Into::into),
                },
            )
            .await?;
            println!("open point raised");
        }
        Cmd::ClosePoint { run, number, note } => {
            record(run, Command::ClosePoint { number, note }).await?;
            println!("open point {number} closed");
        }
        Cmd::Deviate {
            run,
            step,
            instead,
            why,
        } => {
            record(
                run,
                Command::Deviate {
                    step: step.into(),
                    instead,
                    why,
                },
            )
            .await?;
            println!("deviation recorded");
        }
        Cmd::Attach { run, step, from } => {
            let text = if from.as_os_str() == "-" {
                let mut text = String::new();
                std::io::Read::read_to_string(&mut std::io::stdin(), &mut text)
                    .into_diagnostic()?;
                text
            } else {
                std::fs::read_to_string(&from).into_diagnostic()?
            };
            record(
                run,
                Command::AttachOutput {
                    step: step.into(),
                    text,
                },
            )
            .await?;
            println!("output attached");
        }
        Cmd::AttachFile { run, step, file } => {
            let key = identity::load(&home()?)?;
            let (_, kept) = workspace()
                .await?
                .attach_file(&key, run, step.into(), &file)
                .await?;
            println!("file attached: {} bytes, blake3 {}", kept.size, kept.hash);
            if !kept.removed.is_empty() {
                println!("removed before keeping it: {}", kept.removed.join(", "));
            }
        }
        Cmd::Close { run, note } => {
            record(run, Command::Close { note }).await?;
            println!("run closed");
        }
        Cmd::Set { run, assignment } => {
            let Some((name, value)) = assignment.split_once('=') else {
                miette::bail!("write the variable as NAME=value, for example MIG_DIR=/u01/mig");
            };
            record(
                run,
                Command::SetVariable {
                    name: name.trim().to_owned(),
                    value: value.to_owned(),
                },
            )
            .await?;
            if value.trim().is_empty() {
                println!("{} is back to the runbook's default", name.trim());
            } else {
                println!("{} set", name.trim());
            }
        }
    }
    Ok(())
}

async fn run_cmd(cmd: RunCmd) -> Result<()> {
    match cmd {
        RunCmd::Start { file, quiet } => {
            let (runbook, parts) = nero_workspace::read_runbook_with_parts(&file)?;
            let key = identity::load(&home()?)?;
            let run = workspace()
                .await?
                .start_run_with_parts(&key, runbook, parts)
                .await?;
            if quiet {
                println!("{}", run.id());
            } else {
                println!("run {}", run.id());
                print!("{}", status::render(run.state()));
            }
        }
        RunCmd::List => {
            let ws = workspace().await?;
            for id in ws.run_ids().await? {
                // One damaged run must not hide the others.
                match ws.load_run(id).await {
                    Ok(run) => {
                        let s = run.state();
                        println!("{id}  {}  rev {}  {}", s.created_at, s.revision, s.title);
                    }
                    Err(e) => println!("{id}  does not verify: {e}"),
                }
            }
        }
        RunCmd::Status { run } => {
            print!(
                "{}",
                status::render(workspace().await?.load_run(run).await?.state())
            );
        }
        RunCmd::Verify { run } => {
            let ws = workspace().await?;
            let run = ws.load_run(run).await?; // opening verifies the whole chain
            let authors: std::collections::BTreeSet<_> =
                run.events().iter().map(|e| e.author.short()).collect();
            println!(
                "verified: {} events, chain and signatures intact, authors {}",
                run.events().len(),
                authors.into_iter().collect::<Vec<_>>().join(", ")
            );
            for line in report::what_it_proves(run.state()) {
                println!("  {line}");
            }
            let mut broken = 0;
            for c in ws.check_checkpoints(&run)? {
                let witnesses: Vec<String> = c.cosigners.iter().map(|d| d.short()).collect();
                let by = if witnesses.is_empty() {
                    "cosigned by no witness".to_owned()
                } else {
                    format!("cosigned by {}", witnesses.join(", "))
                };
                let state = match c.problem {
                    None => "holds",
                    Some(nero_workspace::CheckpointProblem::Truncated) => {
                        broken += 1;
                        "DOES NOT HOLD: this history is shorter (cut short)"
                    }
                    Some(nero_workspace::CheckpointProblem::Forked) => {
                        broken += 1;
                        "DOES NOT HOLD: another event at its position (a fork)"
                    }
                };
                println!("  checkpoint of {} events, {by}: {state}", c.size);
            }
            if broken > 0 {
                miette::bail!("{broken} signed checkpoint(s) do not match this history");
            }
            let checks = ws.check_files(&run);
            let changed: Vec<_> = checks
                .iter()
                .filter(|c| c.problem == Some(nero_workspace::FileProblem::Changed))
                .collect();
            for c in &checks {
                let state = match c.problem {
                    None => "intact",
                    Some(nero_workspace::FileProblem::Missing) => "not in this workspace",
                    Some(nero_workspace::FileProblem::Changed) => "CHANGED since it was attached",
                };
                println!("  file {} on `{}`: {state}", c.name, c.step);
            }
            if !changed.is_empty() {
                miette::bail!(
                    "{} attached file(s) no longer match the hash in the signed history",
                    changed.len()
                );
            }
        }
        RunCmd::Export { run, output } => {
            let ws = workspace().await?;
            let mut pack = report::evidence_pack(&ws.load_run(run).await?);
            report::with_checkpoints(&mut pack, &ws.checkpoint_notes(run)?);
            let text = serde_json::to_string_pretty(&pack).into_diagnostic()?;
            match output {
                Some(path) => {
                    std::fs::write(&path, text).into_diagnostic()?;
                    println!("evidence written to {}", path.display());
                }
                None => println!("{text}"),
            }
        }
        RunCmd::Record { run, output } => {
            let text = report::execution_record(&workspace().await?.load_run(run).await?);
            match output {
                Some(path) => {
                    std::fs::write(&path, text).into_diagnostic()?;
                    println!("execution record written to {}", path.display());
                }
                None => print!("{text}"),
            }
        }
        RunCmd::Lessons { run } => {
            let key = identity::load(&home()?)?;
            let ws = workspace().await?;
            let proposal = ws.propose_lessons(&key, run).await?;
            let file = ws.library_file(proposal.runbook)?;
            match proposal.lessons.len() {
                0 => println!(
                    "nothing new: every lesson of this run is already in {}",
                    file.display()
                ),
                n => println!(
                    "{n} {} written into the draft {}: review it, keep what is right, then publish",
                    if n == 1 { "lesson" } else { "lessons" },
                    file.display()
                ),
            }
        }
        RunCmd::Report { run, output } => {
            let text = report::timeline(&workspace().await?.load_run(run).await?);
            match output {
                Some(path) => {
                    std::fs::write(&path, text).into_diagnostic()?;
                    println!("timeline written to {}", path.display());
                }
                None => print!("{text}"),
            }
        }
        RunCmd::Invite {
            run,
            device,
            agent,
            mailbox_key,
        } => {
            let device = DeviceId::from_hex(device.trim()).ok_or_else(|| {
                miette!(
                    help = "ask the other person to run `nero whoami`",
                    "expected a 64-character device id"
                )
            })?;
            let role = if agent { Role::Agent } else { Role::Operator };
            record(
                run,
                Command::AddParticipant {
                    recipient: mailbox_key.map(|k| k.trim().to_owned()),
                    device,
                    role,
                },
            )
            .await?;
            println!("device {} can now record in this run", device.short());
        }
        RunCmd::Revoke {
            run,
            device,
            reason,
        } => {
            let loaded = workspace().await?.load_run(run).await?;
            let wanted = device.trim().to_ascii_lowercase();
            let matches: Vec<DeviceId> = loaded
                .state()
                .participants
                .iter()
                .copied()
                .filter(|d| d.to_string().starts_with(&wanted))
                .collect();
            let device = match matches.as_slice() {
                [one] if wanted.len() >= 8 => *one,
                [] => {
                    return Err(miette!(
                        "no participant of this run has an id starting with `{wanted}`"
                    ));
                }
                _ => {
                    return Err(miette!(
                        "give at least 8 characters that match exactly one participant"
                    ));
                }
            };
            record(run, Command::RevokeParticipant { device, reason }).await?;
            println!("device {} can no longer record in this run", device.short());
        }
        RunCmd::Cancel { run, reason } => {
            record(run, Command::Cancel { reason }).await?;
            println!("run cancelled");
        }
    }
    Ok(())
}

/// Reads `field=value` for `--value`.
fn parse_value(s: &str) -> Result<(String, String), String> {
    s.split_once('=')
        .map(|(k, v)| (k.trim().to_owned(), v.to_owned()))
        .filter(|(k, _)| !k.is_empty())
        .ok_or_else(|| format!("`{s}` is not field=value"))
}

/// Reads a device id as `nero whoami` prints it.
fn parse_device(s: &str) -> Result<DeviceId, String> {
    DeviceId::from_hex(s.trim())
        .ok_or_else(|| format!("`{s}` is not a device id (see nero whoami)"))
}
