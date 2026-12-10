//! The MCP tools. Each call opens the workspace afresh (the store is a file) and loads the agent's
//! key, so the server holds no state and cannot drift from what is on disk.

use std::path::PathBuf;
use std::str::FromStr;

use nero_core::{DeviceId, RunId, StepId};
use nero_runbook::{Command, RunState, StepView};
use nero_workspace::Workspace;
use nero_workspace::identity;
use rmcp::{
    ServerHandler,
    handler::server::{router::tool::ToolRouter, wrapper::Parameters},
    model::{CallToolResult, ContentBlock, ServerCapabilities, ServerConfig},
    schemars, tool, tool_handler, tool_router,
};
use serde::Deserialize;
use serde_json::{Value, json};

const INSTRUCTIONS: &str = "\
You are an AI agent working inside a signed NERORUN runbook run, as a participant with your own \
key and the Agent role. Call list_runs to find runs you were invited to, then run_status to see \
the steps; `you_may` lists what you can do on each step right now. Steps form a tree: a step of \
kind `group` holds sub-steps (`parent`, `outline` such as \"2.1\") and is never executed itself; \
it passes when all of its sub-steps pass.

You can only execute steps marked for agents (start, pass, fail, retry) and add notes. Gates, \
skips, cancellations and invitations are for people and are not available to you. Every call you \
make is recorded in the run's history and signed with your key.

This server never runs a step's command. Run it yourself with your own tools, then record the \
real outcome: pass_step with a note describing the evidence, or fail_step with a note saying \
what went wrong. Never claim a step passed without checking. If the engine refuses an action, \
read the message and stop; do not look for a way around it.";

/// Names of the actions a step can offer, with the command each one would issue.
const ACTIONS: [&str; 4] = ["start", "pass", "fail", "retry"];

fn command_for(action: &str, step: &StepId) -> Command {
    let step = step.clone();
    match action {
        "start" => Command::Start { step },
        "pass" => Command::Pass { step, note: None },
        "fail" => Command::Fail { step, note: None },
        _ => Command::Retry { step },
    }
}

/// Arguments naming a run.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct RunArgs {
    /// The run id, as shown by `list_runs`.
    pub run: String,
}

/// Arguments naming a step of a run.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct StepArgs {
    /// The run id.
    pub run: String,
    /// The step id, as shown by `run_status`.
    pub step: String,
}

/// Arguments for `pass_step`.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct PassArgs {
    /// The run id.
    pub run: String,
    /// The step id.
    pub step: String,
    /// What you checked, as evidence for the record.
    pub note: Option<String>,
}

/// Arguments for `fail_step`.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct FailArgs {
    /// The run id.
    pub run: String,
    /// The step id.
    pub step: String,
    /// What went wrong. Required.
    pub note: String,
}

/// Arguments for `add_note`.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct NoteArgs {
    /// The run id.
    pub run: String,
    /// The step the note is about; omit for a note on the run as a whole.
    pub step: Option<String>,
    /// The note text.
    pub text: String,
}

/// The MCP server: tools that let one agent work inside the runs of one workspace.
#[derive(Clone)]
pub struct AgentServer {
    workspace: PathBuf,
    home: PathBuf,
    tool_router: ToolRouter<Self>,
}

impl AgentServer {
    /// A server for the workspace at `workspace`, acting with the key in `home`.
    pub fn new(workspace: PathBuf, home: PathBuf) -> Self {
        Self {
            workspace,
            home,
            tool_router: Self::tool_router(),
        }
    }

    async fn open(&self) -> Result<Workspace, String> {
        Workspace::open(&self.workspace, &self.home)
            .await
            .map_err(|e| describe(&e))
    }

    fn agent_id(&self) -> Result<DeviceId, String> {
        identity::load(&self.home)
            .map(|k| k.device_id())
            .map_err(|e| describe(&e))
    }

    /// Loads the run's current state.
    async fn state(&self, run: &str) -> Result<(Workspace, RunId, RunState), String> {
        let ws = self.open().await?;
        let id = parse_run(run)?;
        let state = ws
            .load_run(id)
            .await
            .map_err(|e| describe(&e))?
            .state()
            .clone();
        Ok((ws, id, state))
    }

    /// Records one command under the agent's key and reports the step and the new event.
    async fn write(
        &self,
        run: &str,
        step: Option<&str>,
        command: Command,
    ) -> Result<Value, String> {
        let ws = self.open().await?;
        let key = ws.device_key().map_err(|e| describe(&e))?;
        let id = parse_run(run)?;
        let run = ws
            .record(&key, id, command)
            .await
            .map_err(|e| describe(&e))?;
        let seq = run.events().last().map(|e| e.seq);
        let step = step.and_then(|s| run.state().step(&StepId::from(s)).cloned());
        Ok(json!({
            "seq": seq,
            "step": step.map(|v| step_summary(run.state(), &v, key.device_id())),
        }))
    }
}

fn parse_run(run: &str) -> Result<RunId, String> {
    RunId::from_str(run).map_err(|_| format!("`{run}` is not a run id; use an id from list_runs"))
}

/// An error and its causes on one line.
fn describe(err: &(dyn std::error::Error + 'static)) -> String {
    let mut text = err.to_string();
    let mut source = err.source();
    while let Some(cause) = source {
        text.push_str(": ");
        text.push_str(&cause.to_string());
        source = cause.source();
    }
    text
}

/// What `agent` may do on `step` right now. `decide` writes nothing.
fn you_may(state: &RunState, agent: DeviceId, step: &StepView) -> Vec<&'static str> {
    ACTIONS
        .into_iter()
        .filter(|action| {
            state
                .decide(agent, command_for(action, &step.def.id))
                .is_ok()
        })
        .collect()
}

fn step_summary(state: &RunState, step: &StepView, agent: DeviceId) -> Value {
    json!({
        "id": step.def.id,
        "title": step.def.title,
        "kind": step.def.kind,
        "parent": step.def.parent,
        "risk": step.def.risk,
        "state": step.state,
        "attempts": step.attempts.len(),
        "needs_verification": step.needs_verification,
        "agent": step.def.agent,
        "you_may": you_may(state, agent, step),
    })
}

fn ok(value: Value) -> CallToolResult {
    CallToolResult::success(vec![ContentBlock::text(value.to_string())])
}

fn refused(message: String) -> CallToolResult {
    CallToolResult::error(vec![ContentBlock::text(message)])
}

fn reply(result: Result<Value, String>) -> CallToolResult {
    result.map_or_else(refused, ok)
}

#[tool_router]
impl AgentServer {
    /// Lists the runs in the workspace.
    #[tool(
        description = "List the runs in the workspace: id, title, revision, whether you are a participant, and the steps you may act on now."
    )]
    async fn list_runs(&self) -> CallToolResult {
        reply(self.list().await)
    }

    /// Shows a run's steps.
    #[tool(
        description = "Show a run: title, revision, whether it is cancelled, and every step with its state and what you may do on it (`you_may`)."
    )]
    async fn run_status(&self, Parameters(RunArgs { run }): Parameters<RunArgs>) -> CallToolResult {
        reply(self.status(&run).await)
    }

    /// The run's timeline as Markdown.
    #[tool(
        description = "Get the run's timeline as Markdown: every recorded event in order with time, author and step, then the outcome (passed, failed attempts, gates, open steps). Use it to draft an incident review."
    )]
    async fn run_timeline(
        &self,
        Parameters(RunArgs { run }): Parameters<RunArgs>,
    ) -> CallToolResult {
        reply(self.timeline(&run).await)
    }

    /// Shows one step in full.
    #[tool(
        description = "Show one step in full: command, expected result, rollback, dependencies, state, attempts and notes."
    )]
    async fn get_step(
        &self,
        Parameters(StepArgs { run, step }): Parameters<StepArgs>,
    ) -> CallToolResult {
        reply(self.step(&run, &step).await)
    }

    /// Records that work on a step began.
    #[tool(
        description = "Record that you are starting a step marked for agents. Does not run anything; run the command yourself."
    )]
    async fn start_step(
        &self,
        Parameters(StepArgs { run, step }): Parameters<StepArgs>,
    ) -> CallToolResult {
        let command = Command::Start {
            step: StepId::from(step.as_str()),
        };
        reply(self.write(&run, Some(&step), command).await)
    }

    /// Records that a step passed.
    #[tool(
        description = "Record that a running step passed, after you checked its expected result. The note should say what you checked."
    )]
    async fn pass_step(
        &self,
        Parameters(PassArgs { run, step, note }): Parameters<PassArgs>,
    ) -> CallToolResult {
        let command = Command::Pass {
            step: StepId::from(step.as_str()),
            note,
        };
        reply(self.write(&run, Some(&step), command).await)
    }

    /// Records that a step failed.
    #[tool(
        description = "Record that a running step failed. The note is required and should say what went wrong."
    )]
    async fn fail_step(
        &self,
        Parameters(FailArgs { run, step, note }): Parameters<FailArgs>,
    ) -> CallToolResult {
        let command = Command::Fail {
            step: StepId::from(step.as_str()),
            note: Some(note),
        };
        reply(self.write(&run, Some(&step), command).await)
    }

    /// Opens a new attempt on a failed step.
    #[tool(
        description = "Open a new attempt on a failed step marked for agents. Earlier attempts are kept."
    )]
    async fn retry_step(
        &self,
        Parameters(StepArgs { run, step }): Parameters<StepArgs>,
    ) -> CallToolResult {
        let command = Command::Retry {
            step: StepId::from(step.as_str()),
        };
        reply(self.write(&run, Some(&step), command).await)
    }

    /// Adds a note to the record.
    #[tool(description = "Add a note to a step, or to the run as a whole when no step is given.")]
    async fn add_note(
        &self,
        Parameters(NoteArgs { run, step, text }): Parameters<NoteArgs>,
    ) -> CallToolResult {
        let command = Command::Note {
            step: step.as_deref().map(StepId::from),
            text,
        };
        reply(self.write(&run, step.as_deref(), command).await)
    }
}

impl AgentServer {
    async fn list(&self) -> Result<Value, String> {
        let ws = self.open().await?;
        let agent = self.agent_id()?;
        let mut runs = Vec::new();
        for id in ws.run_ids().await.map_err(|e| describe(&e))? {
            runs.push(match ws.load_run(id).await {
                Ok(run) => {
                    let state = run.state();
                    let actionable: Vec<Value> = state
                        .steps
                        .iter()
                        .map(|s| (s, you_may(state, agent, s)))
                        .filter(|(_, may)| !may.is_empty())
                        .map(|(s, may)| json!({ "step": s.def.id, "title": s.def.title, "you_may": may }))
                        .collect();
                    json!({
                        "id": id.to_string(),
                        "title": state.title,
                        "revision": state.revision,
                        "participant": state.participants.contains(&agent),
                        "steps_you_may_act_on": actionable,
                    })
                }
                Err(e) => json!({ "id": id.to_string(), "error": describe(&e) }),
            });
        }
        Ok(json!({ "agent": agent.to_string(), "runs": runs }))
    }

    async fn status(&self, run: &str) -> Result<Value, String> {
        let agent = self.agent_id()?;
        let (_, id, state) = self.state(run).await?;
        let steps: Vec<Value> = state
            .outline()
            .into_iter()
            .map(|e| {
                let mut v = step_summary(&state, e.step, agent);
                v["outline"] = json!(e.label);
                v
            })
            .collect();
        Ok(json!({
            "run": id.to_string(),
            "title": state.title,
            "revision": state.revision,
            "cancelled": state.cancelled,
            "participant": state.participants.contains(&agent),
            "steps": steps,
        }))
    }

    async fn timeline(&self, run: &str) -> Result<Value, String> {
        let ws = self.open().await?;
        let id = parse_run(run)?;
        let loaded = ws.load_run(id).await.map_err(|e| describe(&e))?;
        Ok(json!({ "run": id.to_string(), "markdown": nero_runbook::report::timeline(&loaded) }))
    }

    async fn step(&self, run: &str, step: &str) -> Result<Value, String> {
        let agent = self.agent_id()?;
        let (_, _, state) = self.state(run).await?;
        let view = state
            .step(&StepId::from(step))
            .ok_or_else(|| format!("step `{step}` does not exist in this runbook"))?;
        let mut value = serde_json::to_value(view).map_err(|e| e.to_string())?;
        value["you_may"] = json!(you_may(&state, agent, view));
        Ok(value)
    }
}

#[tool_handler(router = self.tool_router)]
impl ServerHandler for AgentServer {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_instructions(INSTRUCTIONS)
    }
}
