# Outside sources

## Agent skills (installed 2026-12-10, see [skills.md](skills.md))

- Matt Pocock, `mattpocock/skills` (MIT): engineering habits as skills.
- Lauren Tan (poteto), pstack, via the standalone mirror `backnotprop/pstack`: principles against
  slop code.
- Garry Tan, `garrytan/gstack`: read, not installed (reasons in [skills.md](skills.md)).
- Andrej Karpathy, "LLM Wiki" gist: the pattern behind this wiki.

## The user's other repositories (surveyed 2026-12-10, read-only)

Ideas ranked by value for effort. Origin in brackets (repo, path). Status: idea unless marked.

1. **Typed risk classes** `read-only | change | destructive` on steps; agents only on read-only;
   destructive needs a gate. [PG-DN_scripts `_support/catalog.json`, SQL headers]
2. **Guarded command runner**: run a step's command only if it matches the runbook exactly, with
   dry run, timeout and output saved as hashed evidence; never from MCP. [PG-DN_scripts
   `_support/tools/pgdn.py`; repjenk `DRY_RUN`, `CONFIRM_DESTRUCTIVE`]
3. **Importer from markdown runbooks** to a draft YAML a person reviews. [dba_oracle_lab
   `RUNBOOK_00..35`; PG-DN_scripts `procedures/`]
4. **Parameters and environments** recorded at run creation; destructive steps on production get a
   gate automatically. [repjenk `config/databases.yaml`, Jenkinsfile parameters]
5. **Store hardening**: format stamp with feature bits; fault-injection tests (failed fsync, torn
   tail); a failed append fails the store until reopened. [NeroFs `nerofs-core/src/format.rs`,
   `nerofs-journal/src/sim.rs`]
6. **Signed checkpoints, key id and canonical-form version per event**, for key rotation.
   [neronet-proxy `AuditChainService.js`]
7. **Approval re-checked at execution**: a gate counts only if its approver is still a participant.
   [neronet-proxy `docs/destruction-governance.md`]
8. **Drills and evidence manifests**: `kind: drill` runs; dated hash manifest in packs.
   [PG-DN_scripts `evidence/*.json`; dba_oracle_lab `dr-drill.yml`]
9. **Decision branches** `on_fail: stop | escalate | goto`. [PG-DN_scripts pitr decision tree]
10. **Golden fixtures** of signed events and packs checked in CI on every platform. **Done.** [neronet-proxy
    `api/contract/v4` with fixtures]

Lesson from repjenk's own review: documentation claimed guarantees the code did not have. Here a
claim in the docs needs a test.

Good synthetic examples (generic, no host data): Oracle RAC patching with a Data Guard switchover;
RMAN backup check and restore drill; Data Pump schema refresh; PostgreSQL triage by an agent;
PostgreSQL point-in-time recovery with an owner's promotion gate; hypervisor host upgrade.
