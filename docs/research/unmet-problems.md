# Research: real problems no app (or almost none) solves

Date: 2026-12-09. Three parallel web investigations (notes/PKM, runbooks/operations, sync/privacy/AI
agents). Evidence is forum threads with like counts, Hacker News, postmortems, regulator texts and
vendor docs. Reddit could not be reached by the research tools. Items marked *unverified* need checking.

## Where NERORUN can be unique

No existing product combines: plain files you own + CRDT sync without a mandatory server + signed
operational evidence + safe AI agents. Closest neighbours each miss a part:

- **Cutover.com**: runbooks with audit, but closed enterprise SaaS, no offline, no MCP-safe execution.
- **Atuin Desktop, Runme**: executable runbooks, but no gates, no signed audit, no rollback model.
- **Obsidian / Logseq / Anytype**: notes, but file-level sync with silent losses, no runbooks.
- **MCP gateways**: approve single tool calls, but nothing binds an agent to a reviewed procedure.

## A. Runbooks and operations

| # | Problem | Evidence | NERORUN answer |
|---|---|---|---|
| A1 | **Nobody can prove what was actually executed.** Evidence is rebuilt afterwards from screenshots | DORA RTS 2024/1774 art. 17 (in force Jan 2025): independent approval, fallback, records ([MFSA](https://www.mfsa.mt/publication/ict-change-management-under-the-digital-operational-resilience-act-dora/)); SOX evidence "complete but not trustworthy" ([nhimg](https://nhimg.org/faq/how-do-organisations-know-if-sox-evidence-is-reliable/)); [HN 43766200](https://news.ycombinator.com/item?id=43766200) | Signed, hash-chained log of command, output, exit code, host, operator, time → exportable **auditor evidence pack** |
| A2 | **AI agents run destructive operations with no enforced gate** | Replit deleted a production DB ([The Register](https://www.theregister.com/2025/07/21/replit_saastr_vibe_coding_incident)); agent ran `terraform destroy` on prod ([AIID 1424](https://incidentdatabase.ai/cite/1424/)) | Agent may only execute steps of an **approved runbook**; destructive steps need a human GO **bound to the hash of the exact payload**, time-limited, preconditions rechecked at execution |
| A3 | **Wrong environment / wrong target** | GitLab 2017 (deleted db1 instead of db2) ([postmortem](https://about.gitlab.com/blog/2017/02/10/postmortem-of-database-outage-of-january-31/)); UniSuper/Google Cloud 2024 ([blog](https://cloud.google.com/blog/products/infrastructure/details-of-google-cloud-gcve-incident)) | Each run bound to an environment; **preflight identity checks** (host fingerprint, `current_database()`, account id); typed confirmation for prod |
| A4 | **Cutover plans live in Excel** | AWS cutover template is a spreadsheet ([AWS](https://docs.aws.amazon.com/prescriptive-guidance/latest/cutover-runbook/cutover-runbook-template.html)); no open-source alternative found | DAG with planned durations, **live critical path**, automatic actual times, xlsx import/export |
| A5 | **Rehearsal vs real run never compared** | "The dry run … did not prove the move fits in the window" ([dev.to](https://dev.to/michaelnocito/stage-7-freeze-cutover-bridge-14ac)) | Every run is a stored attempt: **per-step diff rehearsal vs live**, projected end time vs window |
| A6 | **Weak GO/NO-GO governance** | TSB fined £48.65m for its 2018 migration ([FCA](https://www.fca.org.uk/news/press-releases/tsb-fined-48m-operational-resilience-failings)) | Gates with criteria, named approvers or quorum, **approver ≠ executor**, signed rationale |
| A7 | **Rollback plans exist only on paper** | "A rollback nobody has run is a document, not a control" ([regulation-dora.eu](https://www.regulation-dora.eu/blog/dora-database-change-governance)) | Rollback branch per step, point-of-no-return markers; rehearsal complete only after rollback ran |
| A8 | **Runbooks go stale** | [CACM](https://cacm.acm.org/practice/why-sre-documents-matter); HN 43766200 | Deviations during a run (edited command, skipped step) become **suggested patches** to the template; "last successful run" freshness badge |
| A9 | **Copy-paste from wikis; manual and automated steps mixed** | HN 43766200, [HN 45431001](https://news.ycombinator.com/item?id=45431001); 76% of notebooks show out-of-order execution ([arXiv](https://arxiv.org/pdf/2012.06981)) | Typed steps (manual, shell, SQL, gate), DAG order, no hidden state |
| A10 | **Timeline reconstruction after incidents** | 60–90 min per incident (*vendor claim*) | Timeline and postmortem Markdown generated from the log |
| A11 | **Secrets leak into captured output** | Atuin filters only common formats ([docs](https://docs.atuin.sh/main/guide/excluding-commands/)) | Redact **before** writing and signing; secret references, not values; per-runbook patterns |
| A12 | **Handoffs between people / shifts** | [GitLab handbook](https://handbook.gitlab.com/handbook/engineering/devops/oncall/handoff-and-continuity/) | Synced run state, claim/release per step, crash-safe resume |
| A13 | **Offline / air-gapped / data sovereignty** | "most orgs would never allow some terminal app to connect out" ([HN 40506913](https://news.ycombinator.com/item?id=40506913)) | No account, self-hosted relay, **USB sync bundles** carrying the signed log |

## B. Notes and second brain

| # | Problem | Evidence (Obsidian forum likes unless stated) | NERORUN answer |
|---|---|---|---|
| B1 | **Sync duplicates, overwrites or loses text** | "Sync duplicates sections" 105 posts, open 2025–2026 ([/t/94732](https://forum.obsidian.md/t/94732)); iPhone overwrites newer data ([/t/85214](https://forum.obsidian.md/t/85214)); Logseq "data loss happened twice" 12k views ([link](https://discuss.logseq.com/t/6896)); Anytype local-only vaults synced by mistake, Feb 2026 ([post-mortem](https://community.anytype.io/t/port-mortem-local-only-mode-and-sync-bug/30158)) | Per-file text CRDT; **every merge visible** in an inspectable sync log |
| B2 | **No stable block identity; transclusion breaks** | Edit transcluded notes in place: **1,082** ([/t/15339](https://forum.obsidian.md/t/15339)); inline block embeds 569; auto-update links on rename 352 | Stable block ids in the CRDT, written to Markdown as anchors; **editable embeds** |
| B3 | **Query notes like a database, keep plain Markdown** | Typed links 823 ([/t/6994](https://forum.obsidian.md/t/6994)); nested YAML properties 801; rename tag across files 813; bulk property edit 432 | Rust index with **typed edges, nested properties**, atomic bulk refactors across files |
| B4 | **Large vaults slow, especially on mobile** | Android >5 min start with 10k+ notes ([/t/18591](https://forum.obsidian.md/t/18591)) | Native incremental index, on-demand loading; write before indexing finishes |
| B5 | **AI memory you can see, audit, delete** | [Simon Willison](https://simonwillison.net/2025/May/21/chatgpt-new-memory/) on loss of context control | Memory = Markdown notes with provenance; "forget" syncs everywhere |
| B6 | **AI agents edit the vault without review** | [HN "OpenKnowledge"](https://news.ycombinator.com/item?id=48675435) asks for red-lining suggestions | Agent edits land as **CRDT branches** you accept or reject |
| B7 | **AI answers without citations or "not found"** | Plugins "hit and miss" ([/t/93020](https://forum.obsidian.md/t/93020)) | Citations to the exact text span; explicit "not in your notes"; built-in answer-quality harness on your own vault |
| B8 | **Collaboration without losing file ownership** | Open since 2020, 44k views ([/t/6058](https://forum.obsidian.md/t/6058)) | Share a folder peer-to-peer with the same CRDT; comments and suggested edits |
| B9 | **Vault-wide history / time travel** | File Recovery is per device, ~7 days ([docs](https://obsidian.md/help/plugins/file-recovery)) | CRDT history = vault-wide timeline with diffs and named checkpoints |
| B10 | **Format lock-in / app death** | Pocket shut down and deleted data ([Mozilla](https://support.mozilla.org/en-US/kb/future-of-pocket)); Logseq split into Markdown vs SQLite versions; Anytype export loses relations | Markdown is the source of truth; CRDT and index always rebuildable from files |
| B11 | **PDF annotations linked to notes** | 507 likes, 68k views, "on roadmap" ([/t/31015](https://forum.obsidian.md/t/31015)) | Annotations as Markdown sidecars with text-quote anchors; PDF text indexed |
| B12 | **Tasks and reminders across notes** | Reminders 555 ([/t/8850](https://forum.obsidian.md/t/8850)) | Tasks as typed blocks, OS notifications, link to runbooks |
| B13 | **Encrypted folders** | 354 likes, 81k views ([/t/1754](https://forum.obsidian.md/t/1754)) | Per-folder keys; sync carries ciphertext only |
| B14 | **Knowledge rot: duplicates, contradictions, stale notes** | Merge-notes requests since 2020 ([/t/2916](https://forum.obsidian.md/t/2916)) | Background "vault health": near-duplicates, contradictions, stale notes, merges as suggestions |

## C. Sync, privacy, AI agents

| # | Problem | Evidence | NERORUN answer |
|---|---|---|---|
| C1 | **Sync over drives people already have breaks silently** | Logseq/iCloud data loss ([link](https://discuss.logseq.com/t/im-using-logseq-with-icloud-but-experiencing-data-loss-or-file-conflict-errors-whats-going-on/13393)); Remotely Save conflicted copies ([/t/55984](https://forum.obsidian.md/t/conflicted-copies-when-using-remotely-save-with-dropbox/55984)) | **Mailbox mode**: each device appends only its own encrypted segments → write conflicts impossible ([deployment-modes-draft.md](../deployment-modes-draft.md)) |
| C2 | **Free cloud APIs throttle sync** | OneDrive throttling: fresh device cannot sync ([Joplin](https://discourse.joplinapp.org/t/constantly-throttled-by-onedrive-cannot-sync-at-all-on-fresh-device/45071)) | Few large chunks, snapshots + deltas, own client id, p2p bootstrap |
| C3 | **Mobile background sync barely works** | Background sync on mobile 399 likes ([/t/25906](https://forum.obsidian.md/t/25906)); [dontkillmyapp](https://dontkillmyapp.com) | Instant outbox flush on backgrounding; VM pulls, or mailbox |
| C4 | **LAN/USB sync fragile or dying** | Syncthing Android discontinued Dec 2024 ([forum](https://forum.syncthing.net/t/discontinuing-syncthing-android/23002)); Anytype LAN sync unreliable | QR pairing + iroh direct addresses (no mDNS dependency); signed USB bundles |
| C5 | **Agents destroy work; undo incomplete** | 48k files deleted ([TechRadar](https://techradar.com/pro/security/i-broke-something-a-claude-code-ai-agent-deleted-48-000-files-in-just-over-100-seconds-then-apologized-for-doing-so)); Bash changes not checkpointed ([docs](https://code.claude.com/docs/en/checkpointing)) | Every AI write is its own CRDT actor + changeset: reviewable, **undoable per workspace** |
| C6 | **MCP tool poisoning / prompt injection** | [Invariant Labs](https://invariantlabs.ai/blog/mcp-security-notification); 22.9% attack success across 12 frameworks ([arXiv](https://arxiv.org/html/2603.22489v1)) | **Pin tool descriptions by hash**, show diff on change; tool output is tainted: no writes/egress without fresh approval |
| C7 | **Approval fatigue, "always allow" too broad** | [arXiv 2605.11360](https://arxiv.org/pdf/2605.11360); [claude-code#25966](https://github.com/anthropics/claude-code/issues/25966) | Approvals scoped to arguments, path and time ("write only under /notes/x for 1 h") |
| C8 | **No audit of what an agent did** | [CSA whitepaper](https://labs.cloudsecurityalliance.org/research-rb/csa-whitepaper-mcp-architectural-design-flaw-enterprise-risk/) | Hash-chained log of every tool call, linked to the CRDT changes it produced |
| C9 | **Tool definitions burn tokens and money** | ~55–66k tokens for one MCP server (*developer blogs*) ([WorkOS](https://workos.com/blog/mcp-server-token-cost)) | Lazy tool loading, per-run budget with hard stop, local LLM routing |
| C10 | **AI memory not portable between assistants** | [CDT](https://cdt.org/insights/dont-let-perfect-be-the-enemy-of-portable/) | Memory lives in your workspace, exposed to any assistant via MCP |

## Proposed differentiators (to discuss)

1. **Provable execution** (A1, A2, A6, C8): signed evidence pack that satisfies DORA/SOX auditors.
2. **Agents bound to procedures** (A2, C5–C7): AI runs only approved steps; GO bound to payload hash.
3. **Sync that never loses text, even over free cloud drives** (B1, C1–C4).
4. **Cutover cockpit** (A3–A5, A7): environment guard, critical path, rehearsal diff, tested rollback.
5. **Markdown with database powers** (B2, B3, B9): stable blocks, typed links, time travel.
6. **Your AI memory, portable and auditable** (B5–B7, C10).
