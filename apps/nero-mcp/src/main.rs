//! `nero-mcp`: an MCP server that lets an AI agent work inside a NERORUN run.
//!
//! The agent is a participant with its own ed25519 key and the Agent role. Every tool call that
//! writes is a signed event under that key, and the run engine refuses anything outside the role.
//! The server only records what happened; it never executes a step's command.

mod server;

use std::path::PathBuf;

use miette::{IntoDiagnostic, Result, miette};
use nero_workspace::identity;
use rmcp::{ServiceExt, transport::stdio};

use crate::server::AgentServer;

const USAGE: &str =
    "usage: nero-mcp [--workspace <dir>] [--home <dir>] [--write-budget <n>] [--whoami | --init]";

/// What the command line asked for.
#[derive(Debug, Default)]
struct Args {
    workspace: Option<PathBuf>,
    home: Option<PathBuf>,
    /// Events one agent may record in one run (default 50).
    write_budget: Option<usize>,
    /// Print the agent's device id and exit (`--whoami` and `--init` both do this).
    print_id: bool,
}

fn parse_args(mut args: impl Iterator<Item = String>) -> Result<Args> {
    let mut out = Args::default();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--workspace" => out.workspace = Some(value(&mut args, &arg)?),
            "--home" => out.home = Some(value(&mut args, &arg)?),
            "--write-budget" => {
                let n = value(&mut args, &arg)?;
                out.write_budget = Some(
                    n.to_string_lossy()
                        .parse()
                        .map_err(|_| miette!("--write-budget needs a whole number\n{USAGE}"))?,
                );
            }
            "--whoami" | "--init" => out.print_id = true,
            "-h" | "--help" => {
                println!("{USAGE}");
                std::process::exit(0);
            }
            other => return Err(miette!("unknown argument `{other}`\n{USAGE}")),
        }
    }
    Ok(out)
}

fn value(args: &mut impl Iterator<Item = String>, flag: &str) -> Result<PathBuf> {
    args.next()
        .map(PathBuf::from)
        .ok_or_else(|| miette!("{flag} needs a value\n{USAGE}"))
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = parse_args(std::env::args().skip(1))?;
    let home = match args.home {
        Some(home) => home,
        // `default_home` already honours `$NERO_HOME`.
        None => identity::default_home()?,
    };
    if args.print_id {
        let key = identity::load_or_create(&home)?;
        println!("{}", key.device_id());
        return Ok(());
    }
    let workspace = match args.workspace {
        Some(dir) => dir,
        None => std::env::current_dir().into_diagnostic()?,
    };
    let budget = args.write_budget.unwrap_or(server::DEFAULT_WRITE_BUDGET);
    let running = AgentServer::new(workspace, home, budget)
        .serve(stdio())
        .await
        .into_diagnostic()?;
    running.waiting().await.into_diagnostic()?;
    Ok(())
}
