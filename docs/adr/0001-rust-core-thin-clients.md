# ADR 0001 — Rust core, thin clients

- Status: accepted (2026-12-09)
- Supersedes: masterplan v0.1 §2 (Eclipse Theia base)

## Context

The masterplan proposed a TypeScript/Theia workbench. The project's distinctive value — provable
runbooks, signed logs, CRDT sync, safe AI agents — is engine logic that must be correct, fast and
identical on every device, including a headless always-on node.

## Decision

All logic lives in Rust crates (`nero-core`, `nero-log`, `nero-runbook`, `nero-store`, later sync,
index, AI, plugins). Every interface is a thin client over the same crates: CLI (`nero`), headless
daemon (`nerod`), MCP server, desktop UI. Core crates are **sans-IO** (time, randomness, network and
disk are passed in) so they can run inside deterministic simulations.

## Consequences

- One tested engine for every client; the UI can be replaced without touching it.
- No VS Code / Theia extension host. Compatibility through LSP, DAP, Tree-sitter, MCP and WASM plugins.
- `#![forbid(unsafe_code)]` workspace-wide; clippy and rustfmt enforced in CI.
