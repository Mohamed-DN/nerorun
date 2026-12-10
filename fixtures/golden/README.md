# Golden fixtures

Files made once and checked on every build, so a format cannot change unnoticed.

- `run-v1.*`, `run-v2.*`: a synthetic run in event format 1 and 2 (fixed test keys), its evidence
  pack and its timeline. Rewrite with `NERO_WRITE_GOLDEN=1 cargo test -p nero-runbook --test golden`.
- `mailbox-sealed.age`: the v2 events sealed for the mailbox; `mailbox-sealed.key` is the
  **synthetic, public test key** that opens it. It protects nothing. Rewrite with
  `NERO_WRITE_GOLDEN=1 cargo test -p nero-sync --test sealed`.
