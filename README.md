# NERORUN

> Provisional name. Status: **design phase** — no product code yet.

A local-first workspace to **write, code, organize knowledge and execute controlled procedures** (runbooks),
built in Rust.

- Your files belong to you: plain Markdown/YAML on disk is the source of truth.
- AI is an authorized collaborator, not the owner of your memory.
- Works fully offline; multi-device sync is optional, real-time, and has no mandatory central server.

The first concrete use case is a database migration runbook (checklist, commands, timings, evidence);
the product stays generic.

## Documents

| Document | What it is |
|---|---|
| [docs/masterplan-v0.1.md](docs/masterplan-v0.1.md) | Original masterplan (9 Dec 2026), Italian |
| [docs/architecture-v0.2-draft.md](docs/architecture-v0.2-draft.md) | Rust-first architecture proposal, **under discussion** |
| [docs/sync-design-draft.md](docs/sync-design-draft.md) | Multi-device sync design, **under discussion** |
| [docs/research/reliability-and-sync.md](docs/research/reliability-and-sync.md) | Research: production sync systems, always-on peer, security, reliability stack |
| [docs/deployment-modes-draft.md](docs/deployment-modes-draft.md) | Two consolidating modes: with an always-on node, or zero-cost mailbox on storage you already have |
| [docs/research/unmet-problems.md](docs/research/unmet-problems.md) | Research: real problems no app solves today, and how NERORUN can solve them |
| [docs/open-questions.md](docs/open-questions.md) | Decisions still open, in the order we will take them |

Decisions get recorded as ADRs in `docs/adr/` once agreed.

## Rules for this repository

- No real company data, ever. Fixtures are synthetic.
- No dependency is "approved" before a license and threat review.
- No performance claim without a published, reproducible benchmark.
