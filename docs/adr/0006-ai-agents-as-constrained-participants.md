# ADR 0006 — AI agents are participants with their own key and a narrow role

- Status: accepted (2026-12-09)
- Relates to: ADR 0003 (signed runbook log), masterplan principle "AI is an authorized collaborator"

## Context

Teams want AI to help during procedures (run read-only checks, collect evidence, write notes), but
nobody can later prove what the AI did, and nothing stops it from doing more than intended. Tools
today either give an agent a person's credentials or keep the agent outside the record.

## Decision

- An AI agent is a **participant of a run** with its own ed25519 key, admitted by the run's
  creator with the `agent` role (`nero run invite <run> <device> --agent`). Every action it takes
  is a signed event under that key, distinguishable from people's actions in the evidence.
- A runbook opts steps in with `agent: true`. An agent may **start, pass, fail and retry** only
  those steps, and **add notes** anywhere. It may **never** decide gates, skip steps, cancel the
  run or invite others, whatever the runbook says.
- The rule lives in the engine (`RunState::decide`), so it holds for every client and is re-checked
  on replay: a forged agent decision written straight into storage does not open.
- Agents reach runs through `nero-mcp`, an MCP server over stdio. It records outcomes; it never
  executes a step's command itself. The AI does the work with its own tools and must report the
  real result.

## Consequences

- Gates remain human by construction: "AI proposes, a person approves".
- An agent's key on a compromised machine can still record false outcomes on agent steps; the
  evidence shows they came from the agent. Limiting which steps are agent steps is the control.
- Later: per-agent step allow-lists, rate limits, and agent keys held by the always-on node.
