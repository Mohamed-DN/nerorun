# ADR 0008 — The desktop cockpit is a Tauri 2 shell over the same engine

- Status: accepted (2026-12-10)
- Relates to: ADR 0001 (Rust core, thin clients); answers open question "Desktop UI framework"
  for the run cockpit

## Context

Open question 2 asked whether the desktop UI should be Tauri 2 with web technology or a native
GPU UI such as GPUI. The first screen we needed is the run cockpit: a step tree, the current
step, the signed history. It is text and simple shapes, used under pressure, and must be
reviewable by people who do not build the app.

## Decision

- `apps/nero-desktop` is a **Tauri 2** app. The Rust side opens the workspace with
  `nero-workspace` and exposes eight commands (`open_workspace`, `list_runs`, `cockpit`,
  `start_run`, `act`, `invite`, `export_pack`, `whoami`).
- `view.rs` turns a run into one plain `CockpitView` and holds no rules: which buttons appear is
  answered by asking `RunState::decide`. It is pure and unit-tested without a window.
- The interface is **static HTML, CSS and JavaScript with no framework and no build step**.
  `mock.js` stands in for the backend in a plain browser, so the design can be reviewed and
  tested without compiling the app.
- Security: strict CSP (`default-src 'none'`, scripts and styles only from the app), no Tauri
  plugins, no remote content, run data inserted as text, never as HTML.

## Consequences

- The cockpit is small and auditable; a contributor can change the interface with a text editor.
- Webview differences across operating systems remain a risk; the Linux CI builds against
  WebKitGTK, and the UI avoids features newer engines lack.
- A native client (GPUI or other) stays possible later: it would call the same engine and
  replace only `ui/` and the command layer. The editor for documents (M3) is a separate decision.
