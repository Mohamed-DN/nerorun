# NERORUN in VS Code

What works today, with no NERORUN extension: validation and autocomplete for runbook files,
an AI agent in VS Code's agent mode acting on runs through MCP, and tasks that call `nero`. A
dedicated extension is only assessed so far (see [ideas](../ideas.md#vs-code-extension)).

## 1. Validation and autocomplete for runbooks

`schemas/runbook.schema.json` describes runbook files: every field of a runbook and of a step,
nested sub-steps (`kind: group` with `steps:`, to any depth), the allowed `kind` and `risk`
values, `distinct_approver` defaulting to `true`, and the runbook `id` as a UUID. Hovers show the
same explanations as the field documentation in `crates/nero-core/src/runbook.rs`. The file is
generated from the Rust types and a test fails if it drifts. `parent` is not part of it: the
loader sets it from nesting, authors never write it.

Install the [YAML extension](https://marketplace.visualstudio.com/items?itemName=redhat.vscode-yaml)
(`redhat.vscode-yaml`). Opening this repository suggests it, together with rust-analyzer.

**In this repository** `.vscode/settings.json` already maps the schema to `**/runbooks/**/*.yaml`
and `fixtures/**/*.yaml`, and the fixtures carry a modeline.

**In your own workspace** copy the schema next to your runbooks (or point at it by absolute path
or URL) and add this to your user or workspace `settings.json`:

```json
{
  "yaml.schemas": {
    "/path/to/schemas/runbook.schema.json": ["**/runbooks/**/*.yaml"]
  }
}
```

Alternatively put a modeline on the first line of a single file; the path is relative to that file:

```yaml
# yaml-language-server: $schema=../../schemas/runbook.schema.json
```

Print the schema from any installed binary with `nero schema > runbook.schema.json`. The schema
checks shape only. Rules across steps (unknown dependencies, cycles, duplicate ids) are checked by
`nero validate`; see the task below.

## 2. An AI agent through VS Code's MCP support

`nero-mcp` is an MCP server over stdio. Build it (`cargo build --release -p nero-mcp`) and give
the agent its own identity folder, separate from yours:

```sh
nero-mcp --workspace . --home ../agent-home --whoami     # prints the agent's device id
nero run invite <run> <device-id> --agent                # you, the run's creator, invite it
```

Checked against the current VS Code documentation (2026-12-10): VS Code has two configuration
formats.

- `.vscode/mcp.json` uses a top-level `servers` object and supports `${workspaceFolder}`. The
  documentation marks it as the format of the deprecated Local harness, to be removed in
  February 2027. It still works with the built-in agent mode today.
- Workspace-root `.mcp.json` uses a top-level `mcpServers` object (the portable format read by
  the Copilot harness). It does not define `${workspaceFolder}`; only `${NAME}` environment
  references.

`.vscode/mcp.json`:

```json
{
  "servers": {
    "nerorun": {
      "type": "stdio",
      "command": "nero-mcp",
      "args": ["--workspace", "${workspaceFolder}", "--home", "C:/Users/me/nero-agent-home"]
    }
  }
}
```

Portable `.mcp.json` equivalent (use absolute paths, or set `NERO_WORKSPACE` in the environment
that starts VS Code, since `${workspaceFolder}` is not available there):

```json
{
  "mcpServers": {
    "nerorun": {
      "type": "stdio",
      "command": "nero-mcp",
      "args": ["--workspace", "${NERO_WORKSPACE}", "--home", "${NERO_AGENT_HOME}"],
      "tools": ["*"]
    }
  }
}
```

`command` must be on `PATH` or a full path to `nero-mcp`. Use `nero-mcp` from `target/release`
if you did not install it. VS Code asks you to trust the server on first start; approve the
tool calls you understand. The agent can only run steps marked `agent: true`, add notes and read
state; gates, skips, cancellations and invitations stay with people. I did not run this inside
VS Code on the machine this was written on (the `code` CLI is not installed there), so the
configuration is verified against the documentation only.

## 3. Tasks

`.vscode/tasks.json` (the `${file}` variable is the file open in the editor):

```json
{
  "version": "2.0.0",
  "tasks": [
    {
      "label": "nero: validate this runbook",
      "type": "shell",
      "command": "nero",
      "args": ["validate", "${file}"],
      "problemMatcher": [],
      "presentation": { "reveal": "always", "panel": "shared" }
    },
    {
      "label": "nero: run status",
      "type": "shell",
      "command": "nero",
      "args": ["run", "status", "${input:runId}"],
      "problemMatcher": []
    }
  ],
  "inputs": [
    { "id": "runId", "type": "promptString", "description": "Run id (see `nero run list`)" }
  ]
}
```

Run them with Terminal > Run Task. Tasks only read state; recording steps stays on the command
line, in the cockpit, or with the agent.
