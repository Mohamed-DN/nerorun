# ADR 0009 — Sync of runs: deterministic fork choice, re-applied offline work, mailbox folder first

- Status: accepted (2026-12-10), first slice of M2 built
- Builds on: [ADR 0004](0004-local-first-sync-with-roles.md), [sync design](../sync-design-draft.md)

## Context

A run's history is a signed hash chain. Two devices that record in the same run while apart both
append "event n+1" on top of the same event n: the chain forks. Every device must end up with
the same history, no recorded action may be lost, and conflicting facts (one device passed a
step, the other failed it) must reach a person instead of being settled by a rule.

## Decision

1. **Canonical history by a deterministic walk.** Gather every known event of the run; drop the
   ones whose hash or signature does not hold (checked *before* de-duplication, so a forged copy
   cannot displace the genuine event). From the creation event, at each fork take the continuation
   that the engine accepts (re-decided from the state before it) with the lowest hash. Same set of
   events, same history, on every device, whatever the arrival order.
2. **Losing events are re-applied by their author, never rewritten by others.** Only the author can
   sign, so each device re-decides its own off-branch actions on top of the canonical history and
   signs the results (same time as the original). If the rules refuse an action now, nothing is
   resolved automatically: a note on that step records what was done offline and why it was not
   applied ("a person must decide"). If the canonical history already holds the identical event
   (two devices started the same step), it is "already recorded", not a conflict.
3. **Nothing is lost.** A device sends everything the mailbox lacks — including events it is about
   to replace — before it changes its local history. Original losing events stay in the mailbox
   as evidence. The local store gains `replace_from`, used only by sync, in one transaction. The
   device remembers which of its own events it already re-applied (`synced/<run>.json` next to its
   key), so they are never applied twice; the head witness is updated with the re-based head.
4. **First transport: a mailbox folder.** Any folder all devices can see (cloud drive, network
   share, USB stick). Each device only creates files under `runs/<run>/<device>/`, named from
   their content, written to a temporary file and hard-linked into place: a file is either
   complete or absent and never overwritten. Half-copied files are skipped and read next time.
   A folder that is not empty and has no `nerorun-mailbox` marker is refused.

## Consequences

- Convergence is eventual: devices converge once each has synced after the last action (the
  simulation needs at most a few rounds); a device that re-applies its work produces new events
  the others pick up on their next sync.
- Whoever can grind hashes can win a fork, but winning only decides which concurrent action is
  applied first: the other side's action is re-applied or noted, never dropped.
- Proven by a seeded simulation (`nero-sync/tests/simulation.rs`): three devices, random actions
  and syncs; afterwards all histories are equal, every event ever recorded is in the mailbox, and
  no action appears twice.

## Not yet (next slices of M2)

- **Encryption of mailbox files.** Today they hold signed but readable events: use only storage
  you trust. Next: a workspace key shared at pairing, files encrypted with it.
- Direct device-to-device transport (iroh), object storage (S3-compatible) as a mailbox.
- Exclusive-step claims (needs a sequencer or compare-and-swap storage).
- Sync of documents (Loro CRDT) — M3.
