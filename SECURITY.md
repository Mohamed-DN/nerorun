# Security policy

NERORUN records who did what during an operation and proves it with signatures. A flaw that lets
someone forge, hide, reorder or silently drop a record is a security issue, as is anything that
exposes a device key.

## Reporting a vulnerability

Use GitHub's private vulnerability reporting on this repository (Security tab, "Report a
vulnerability"). Do not open a public issue for it. Include what you did, what you expected, what
happened, and the commit you tested. Expect an acknowledgement within seven days.

There is no bug bounty. Reporters are credited in the release notes unless they ask otherwise.

## Supported versions

NERORUN has no stable release yet. Fixes land on `main`; there are no backports.

## What NERORUN protects, and what it does not

The full threat model is in [docs/architecture.md](docs/architecture.md) and the ADRs under
[docs/adr/](docs/adr/). In short:

| Protected | Not protected (yet) |
|---|---|
| A recorded event cannot be changed, removed or reordered without detection (ed25519 signatures, BLAKE3 chain, replay re-decides every event) | Someone who holds a device's key can sign as that device: keep keys in the OS credential store (the default) and revoke a lost device |
| Rules (dependencies, gates, roles, agent limits) are enforced on every device, also on replay | Mailbox file names (run and device ids, sizes, times) are visible to the folder; files sent while a participant had no mailbox key stay readable |
| Device keys live in the OS credential store; a key file only with `NERO_KEY_STORE=file` | A device can withhold its own events; signed checkpoints and witnesses are planned (phase 18) |
| Text written by others is marked untrusted when returned to AI agents over MCP | A signature proves who declared an action, not that the action happened in the real world |
| Files are created only if absent; inputs have size limits | NERORUN never executes commands; a future runner will have its own model |

## Dependencies

`cargo deny` checks advisories, licences and sources on every CI run.
