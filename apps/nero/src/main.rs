//! `nero` — run provable runbooks from the command line.

mod identity;
mod status;

use std::path::{Path, PathBuf};

use clap::{Parser, Subcommand};
use miette::{IntoDiagnostic, Result, WrapErr, miette};
use nero_core::{DeviceId, RunId, Runbook};
use nero_log::Head;
use nero_runbook::{Command, Decision, Run, report};
use nero_store::{Store, TursoStore};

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
enum Cmd {
    /// Create this device's identity and a `.nero/` workspace folder here.
    Init,
    /// Print this device's full identity, to be invited into someone else's run.
    Whoami,
    /// Check a runbook file without running it.
    Validate { file: PathBuf },
    /// Runs: start, list, status, verify, export.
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
    /// Add a note to a run or to one of its steps.
    Note {
        run: RunId,
        text: String,
        #[arg(long)]
        step: Option<String>,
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
    /// Allow another device (see `nero whoami`) to record in this run. Creator only.
    Invite {
        run: RunId,
        device: String,
    },
    Cancel {
        run: RunId,
        reason: String,
    },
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
    },
    Fail {
        run: RunId,
        step: String,
        #[arg(long)]
        note: Option<String>,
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

const WORKSPACE_DIR: &str = ".nero";

fn db_path() -> Result<PathBuf> {
    let dir = Path::new(WORKSPACE_DIR);
    if !dir.is_dir() {
        return Err(miette!(
            help = "run `nero init` in this folder first",
            "no NERORUN workspace here"
        ));
    }
    Ok(dir.join("nero.db"))
}

async fn open_store() -> Result<TursoStore> {
    TursoStore::open(db_path()?).await.into_diagnostic()
}

async fn load_run(store: &TursoStore, id: RunId) -> Result<Run> {
    let events = store.load(id).await.into_diagnostic()?;
    if events.is_empty() {
        return Err(miette!("no run with id {id}"));
    }
    let run = Run::open(events)
        .into_diagnostic()
        .wrap_err("cannot open run")?;
    if run.id() != id {
        return Err(miette!(
            "the history stored under {id} belongs to run {}",
            run.id()
        ));
    }
    // The chain cannot show that its newest events were deleted; this device's memory can.
    if let Some(seen) = identity::seen_head(id)? {
        seen.check(run.events())
            .into_diagnostic()
            .wrap_err("this run's history is not the one this device saw")?;
    }
    remember(&run)?;
    Ok(run)
}

fn remember(run: &Run) -> Result<()> {
    match Head::of(run.events()) {
        Some(head) => identity::remember_head(run.id(), &head),
        None => Ok(()),
    }
}

/// Loads the run, applies one command, persists the new event.
async fn record(run_id: RunId, command: Command) -> Result<Run> {
    let key = identity::load()?;
    let store = open_store().await?;
    let mut run = load_run(&store, run_id).await?;
    let event = run
        .execute(&key, command, jiff::Timestamp::now())
        .into_diagnostic()?;
    store.append(run_id, event).await.into_diagnostic()?;
    remember(&run)?;
    Ok(run)
}

fn read_runbook(file: &Path) -> Result<Runbook> {
    let src = std::fs::read_to_string(file)
        .into_diagnostic()
        .wrap_err_with(|| format!("cannot read {}", file.display()))?;
    Runbook::from_yaml(&src)
        .into_diagnostic()
        .wrap_err_with(|| format!("{} is not a valid runbook", file.display()))
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Cmd::Init => {
            let key = identity::load_or_create()?;
            std::fs::create_dir_all(WORKSPACE_DIR).into_diagnostic()?;
            open_store().await?;
            println!("device {}", key.device_id());
            println!("workspace {}", Path::new(WORKSPACE_DIR).display());
        }
        Cmd::Whoami => println!("{}", identity::load()?.device_id()),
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
        Cmd::Run(cmd) => run_cmd(cmd).await?,
        Cmd::Step(cmd) => {
            let (run, command) = match cmd {
                StepCmd::Start { run, step } => (run, Command::Start { step: step.into() }),
                StepCmd::Pass { run, step, note } => (
                    run,
                    Command::Pass {
                        step: step.into(),
                        note,
                    },
                ),
                StepCmd::Fail { run, step, note } => (
                    run,
                    Command::Fail {
                        step: step.into(),
                        note,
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
    }
    Ok(())
}

async fn run_cmd(cmd: RunCmd) -> Result<()> {
    match cmd {
        RunCmd::Start { file, quiet } => {
            let runbook = read_runbook(&file)?;
            let key = identity::load()?;
            let store = open_store().await?;
            let run = Run::create(&key, runbook, jiff::Timestamp::now());
            store
                .append(run.id(), &run.events()[0])
                .await
                .into_diagnostic()?;
            remember(&run)?;
            if quiet {
                println!("{}", run.id());
            } else {
                println!("run {}", run.id());
                print!("{}", status::render(run.state()));
            }
        }
        RunCmd::List => {
            let store = open_store().await?;
            for id in store.runs().await.into_diagnostic()? {
                // One damaged run must not hide the others.
                match load_run(&store, id).await {
                    Ok(run) => {
                        let s = run.state();
                        println!("{id}  {}  rev {}  {}", s.created_at, s.revision, s.title);
                    }
                    Err(e) => println!("{id}  does not verify: {e}"),
                }
            }
        }
        RunCmd::Status { run } => {
            let store = open_store().await?;
            print!("{}", status::render(load_run(&store, run).await?.state()));
        }
        RunCmd::Verify { run } => {
            let store = open_store().await?;
            let run = load_run(&store, run).await?; // opening verifies the whole chain
            let authors: std::collections::BTreeSet<_> =
                run.events().iter().map(|e| e.author.short()).collect();
            println!(
                "verified: {} events, chain and signatures intact, authors {}",
                run.events().len(),
                authors.into_iter().collect::<Vec<_>>().join(", ")
            );
        }
        RunCmd::Export { run, output } => {
            let store = open_store().await?;
            let pack = report::evidence_pack(&load_run(&store, run).await?);
            let text = serde_json::to_string_pretty(&pack).into_diagnostic()?;
            match output {
                Some(path) => {
                    std::fs::write(&path, text).into_diagnostic()?;
                    println!("evidence written to {}", path.display());
                }
                None => println!("{text}"),
            }
        }
        RunCmd::Invite { run, device } => {
            let device = DeviceId::from_hex(device.trim()).ok_or_else(|| {
                miette!(
                    help = "ask the other person to run `nero whoami`",
                    "expected a 64-character device id"
                )
            })?;
            record(run, Command::AddParticipant { device }).await?;
            println!("device {} can now record in this run", device.short());
        }
        RunCmd::Cancel { run, reason } => {
            record(run, Command::Cancel { reason }).await?;
            println!("run cancelled");
        }
    }
    Ok(())
}
