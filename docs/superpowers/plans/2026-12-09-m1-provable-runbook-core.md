# M1 — Provable Runbook Core Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** A CLI that loads a runbook from YAML, runs it step by step with validated state transitions,
and records every action in a signed, hash-chained event log persisted in Turso, so the execution can
be verified and exported as evidence.

**Architecture:** Event sourcing. `nero-core` holds pure domain types and the step state machine;
`nero-log` holds the signed hash-chained log; `nero-runbook` turns commands into events and derives run
state by replaying events (crash recovery = replay); `nero-store` persists events behind a `Store`
trait (Turso backend + in-memory backend for tests); `apps/nero` is the CLI. Core crates are sans-IO.

**Tech Stack:** Rust 2024 edition (stable), uuid v7, jiff (time), blake3, ed25519-dalek 2, serde +
serde_json + a maintained YAML crate, turso (pinned), tokio, clap 4, miette, thiserror 2, proptest.

**Spec:** [docs/masterplan-v0.1.md](../../masterplan-v0.1.md) §5, §7, §17 (tests A, B, H);
[docs/sync-design-draft.md](../../sync-design-draft.md) (event log, exclusive steps);
[docs/research/unmet-problems.md](../../research/unmet-problems.md) A1, A2, A6.

## Global Constraints

- States exactly: PENDING, READY, RUNNING, BLOCKED, PASSED, FAILED, SKIPPED, CANCELLED.
- Retry creates a new attempt; it never overwrites a previous one.
- Dependencies form a DAG; cycles are rejected at validation.
- After a crash, a RUNNING step stays RUNNING and is flagged as needing verification; never auto-PASSED.
- Gate approval: approver must differ from the executor of the gated run (`approver ≠ executor`).
- No shell execution in M1 (manual mode: copy command, confirm outcome).
- Timestamps persisted as UTC (RFC 3339); ordering is by sequence number, never by wall clock.
- IDs: UUID v7. Hashes: BLAKE3. Signatures: ed25519.
- `#![forbid(unsafe_code)]` in every crate; `cargo clippy -D warnings`; `cargo fmt --check`.
- No real company data anywhere: fixtures are synthetic.

## Review Focus

1. Runbook YAML with a dependency cycle or a dependency on an unknown step → clear error naming the steps.
2. Tampered event (payload edited, event removed, events reordered) → verification fails at the exact sequence.
3. Process killed while a step is RUNNING → reopening shows RUNNING + "needs verification".
4. Starting a step whose dependencies have not PASSED (or were SKIPPED without allowance) → rejected.
5. Same person executing and approving a gate → rejected with a reason.

---

### Task 1: Workspace, CI and runbook definition model

**Files:**
- Create: `Cargo.toml` (workspace), `rust-toolchain.toml`, `.github/workflows/ci.yml`, `deny.toml`
- Create: `crates/nero-core/src/{lib.rs,ids.rs,runbook.rs,error.rs}`
- Test: `crates/nero-core/tests/runbook_validation.rs`, `fixtures/synthetic/db-migration.yaml`

**Interfaces — Produces:**
- `RunbookId`, `StepId(String)`, `RunId`, `DeviceId` newtypes.
- `Runbook { id, title, revision: u32, steps: Vec<StepDef> }`, `StepDef { id, title, kind: StepKind, depends_on: Vec<StepId>, exclusive: bool, risk: Risk, command: Option<String>, expected: Option<String>, rollback: Option<String> }`.
- `StepKind { Manual, Shell, Sql, Gate }`, `Risk { Low, Medium, High }`.
- `Runbook::from_yaml(&str) -> Result<Runbook, DefinitionError>` (validates).
- `Runbook::content_hash(&self) -> blake3::Hash` (canonical JSON).
- `Runbook::topological_order(&self) -> Vec<&StepDef>`.

- [ ] Test: valid fixture parses, 5+ steps, order respects `depends_on`.
- [ ] Test: duplicate step id → `DefinitionError::DuplicateStep("s1")`.
- [ ] Test: unknown dependency → `DefinitionError::UnknownDependency { step, missing }`.
- [ ] Test: cycle → `DefinitionError::Cycle(vec![...])` listing the steps in the cycle.
- [ ] Test: same content → same hash; any field change → different hash.
- [ ] Implement, run `cargo test -p nero-core`, commit.

### Task 2: Step state machine

**Files:** `crates/nero-core/src/state.rs`; test `crates/nero-core/tests/state_machine.rs`

**Interfaces — Produces:** `StepState` enum (8 states, above); `Transition { Ready, Start, Block, Unblock, Pass, Fail, Skip, Cancel }`;
`StepState::apply(self, Transition) -> Result<StepState, InvalidTransition>`; `StepState::is_terminal()`.

Allowed: PENDING→READY|SKIPPED|CANCELLED; READY→RUNNING|SKIPPED|CANCELLED|BLOCKED; RUNNING→PASSED|FAILED|BLOCKED|CANCELLED;
BLOCKED→READY|CANCELLED; FAILED→READY (only through retry = new attempt); terminal: PASSED, SKIPPED, CANCELLED.

- [ ] Test: every allowed transition succeeds; a table test asserts every other pair fails.
- [ ] Proptest: no sequence of transitions leaves a terminal state.
- [ ] Implement, test, commit.

### Task 3: Signed hash-chained event log

**Files:** `crates/nero-log/src/{lib.rs,event.rs,keys.rs,verify.rs}`; test `crates/nero-log/tests/chain.rs`

**Interfaces — Produces:**
- `DeviceKey` (wraps `ed25519_dalek::SigningKey`): `generate()`, `from_bytes`, `to_bytes`, `device_id() -> DeviceId`.
- `SignedEvent<P> { seq: u64, prev: Option<blake3::Hash>, at: jiff::Timestamp, author: DeviceId, payload: P, hash, signature }`.
- `EventLog<P>`: `append(&mut self, key: &DeviceKey, payload: P, at) -> &SignedEvent<P>`, `events()`, `verify(&[SignedEvent<P>]) -> Result<(), ChainError>`.
- `ChainError { BadHash { seq }, BadSignature { seq }, BrokenLink { seq }, Gap { expected, found } }`.
- Hash = BLAKE3 over canonical JSON of `(seq, prev, at, author, payload)`; signature over the hash.

- [ ] Test: append 3 events, verify ok.
- [ ] Test: edit payload of event 2 → `BadHash { seq: 2 }`; drop event 2 → `Gap`; swap 2 and 3 → error at 2.
- [ ] Test: event signed by another key → `BadSignature`.
- [ ] Implement, test, commit.

### Task 4: Run engine (commands → events → state)

**Files:** `crates/nero-runbook/src/{lib.rs,command.rs,event.rs,run.rs,report.rs}`; test `crates/nero-runbook/tests/{run_flow.rs,recovery.rs,gates.rs}`

**Interfaces — Produces:**
- `RunEvent` payload enum: `RunCreated { run, runbook_hash, runbook: Runbook }`, `StepStarted { step, attempt }`, `StepPassed { step, attempt, note }`, `StepFailed { step, attempt, note }`, `StepSkipped { step, reason }`, `StepRetried { step, attempt }`, `NoteAdded { step, text }`, `GateDecided { step, decision: Go|NoGo, rationale }`, `RunCancelled { reason }`.
- `Command` enum mirroring the above (without derived fields).
- `RunState::replay(&[SignedEvent<RunEvent>]) -> Result<RunState, RunError>`.
- `RunState::decide(&self, actor: DeviceId, cmd: Command) -> Result<RunEvent, RunError>` (validation only, no IO).
- `RunState::step(&self, id) -> &StepView { state, attempts: Vec<Attempt>, needs_verification: bool, notes }`.
- `report::to_json(&RunState, &[SignedEvent<RunEvent>]) -> serde_json::Value` (evidence pack).

- [ ] Test (masterplan A): start step 1, drop the process (replay from events only) → step 1 RUNNING + `needs_verification`, notes preserved.
- [ ] Test (masterplan B): fail a required step → dependent gate cannot start; retry creates attempt 2 and attempt 1 is still present.
- [ ] Test: starting a step with unmet dependencies → `RunError::DependenciesNotMet`.
- [ ] Test: gate decided by the same actor who executed the run's steps → `RunError::ApproverIsExecutor`.
- [ ] Test (masterplan H): export JSON, replay it in a fresh state → identical states, hashes and timings.
- [ ] Implement, test, commit.

### Task 5: Turso persistence

**Files:** `crates/nero-store/src/{lib.rs,memory.rs,turso.rs}`; test `crates/nero-store/tests/store.rs`

**Interfaces — Produces:** `#[async_trait]`-free async trait `Store` (Rust 2024 native async fn in traits):
`append(&self, run: RunId, event: &SignedEvent<RunEvent>) -> Result<()>`, `load(&self, run: RunId) -> Result<Vec<SignedEvent<RunEvent>>>`, `runs(&self) -> Result<Vec<RunId>>`.
`MemoryStore`, `TursoStore::open(path) -> Result<Self>`. Table `events(run TEXT, seq INTEGER, body BLOB, PRIMARY KEY(run, seq))`; append is insert-only (duplicate seq → error).

- [ ] Shared test suite run against both stores: append/load roundtrip; duplicate seq rejected; reopen file → same events (Turso only).
- [ ] Implement, test, commit.

### Task 6: CLI `nero`

**Files:** `apps/nero/src/main.rs` (+ `commands/*.rs`); test `apps/nero/tests/cli.rs` (assert_cmd)

Commands: `nero init` (creates device key in the user data dir and `.nero/` in the workspace),
`nero validate <file>`, `nero run start <file>` (prints run id), `nero step start|pass|fail|skip|retry <run> <step> [--note]`,
`nero gate go|nogo <run> <step> --rationale`, `nero run status <run>`, `nero run verify <run>`, `nero run export <run> [-o file]`.

- [ ] CLI test: full happy path on the fixture in a temp dir, `verify` exits 0, `export` produces JSON.
- [ ] CLI test: `validate` on a cyclic runbook exits non-zero and names the cycle.
- [ ] Implement with miette diagnostics, test, commit.

### Task 7: Documentation

- [ ] ADRs in `docs/adr/`: 0001 Rust core + thin clients, 0002 Turso store, 0003 event-sourced signed runbook log, 0004 sync model (local-first + roles), 0005 networking on-ramps.
- [ ] `docs/guide/getting-started.md` with the CLI walkthrough; README status updated.
- [ ] Commit and push.
