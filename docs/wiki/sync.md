# Sync of runs

Sources: [ADR 0009](../adr/0009-sync-of-runs.md), `crates/nero-sync`, `Workspace::sync` in
`crates/nero-workspace/src/lib.rs`, tests `crates/nero-sync/tests/`.

## How it works

1. Gather every **Event** of a **Run** from the local store and the **Mailbox**.
2. `merge`: check hash and signature of each event first, then de-duplicate; walk from the creation
   event, at each **Fork** take the continuation the engine accepts with the lowest hash. That is
   the **Canonical history**.
3. `rebase`: the device **Re-applies** its own events that lost a fork. Refused ones become a
   **Sync conflict** note on the step. Identical outcomes count as "already recorded".
4. `Workspace::sync`: publish everything the mailbox lacks first, then replace the local tail
   (`Store::replace_from`), remember the new **Head** and the re-applied event hashes.

## Invariants (each proven by a test)

- All devices end with the same history after syncing in turn (`simulation.rs`, seeded).
- Every event ever recorded is still in the mailbox (`simulation.rs`).
- No action appears twice in a history (`simulation.rs`).
- Forged or stranger events never enter a history (`merge_and_rebase.rs`).

## Traps found while building it

- De-duplicating by hash *before* checking let a forged copy with a genuine hash push the genuine
  event out. Fixed: check first. Found by `events_from_strangers_or_with_bad_signatures_are_rejected`.
- A crash between replacing the local history and saving the new head made the run refuse to open.
  Fixed: sync accepts a replaced head when it is intact in the mailbox. Test:
  `an_interrupted_rebase_recovers_but_a_missing_head_is_still_refused`.
- Convergence needs rounds: a device that re-applies work creates events the others pick up on
  their next sync. Tests use `settle` (sync in turn until a quiet round).

## Not done

Mailbox files are signed, not encrypted. No direct transport yet. No exclusive-step claims.
