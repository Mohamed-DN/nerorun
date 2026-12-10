# Lessons

Each lesson names the check that now catches it, when there is one.

- **Inline styles break the cockpit's CSP.** Use classes or `style.setProperty`. Caught by the
  browser console when the UI loads; no automated check yet.
- **Perl `$/` inside a regex inserted a NUL byte into a JS file.** Prefer the edit tool for
  multi-line replacements; check `grep -P '\x00'` after scripted edits.
- **Rewriting published history needs the owner's explicit approval.** The safety check blocks
  force-pushes; ask, then use `--force-with-lease` with the expected old commit.
- **Check before de-duplicating** anything identified by a self-declared hash (see [sync.md](sync.md)).
- **Every state change must survive a crash at every point** (pstack: make operations idempotent):
  write to a temporary file and link or rename it into place; on restart, derive from what exists.
- **A claim in the docs needs a test.** The README and guides only describe what a test proves;
  example outputs are copied from real runs.
- **Byte-for-byte fixtures need exact bytes in git.** `fixtures/golden/** -text` in `.gitattributes`
  stops line-ending conversion on Windows checkouts. Caught by `nero-runbook/tests/golden.rs`.
- **One wording per event.** `RunEvent::describe` is the single source for timeline, sync notes
  and CLI output; do not write a second one.
- **A test that depends on random keys can pass by luck.** Who wins a fork depends on hashes, so a
  sync test must make every device go through the case (see the interrupted-sync test).
- **"Already in the mailbox" must count only intact copies.** Otherwise a forged copy with the same
  hash makes a device drop its genuine event.
- **New rules on the runbook must not break stored runs.** Replay re-validates `RunCreated`, so an
  authoring rule goes in `from_yaml` (`check_agent_risk`), not in `validate`. New optional fields
  use `skip_serializing_if` so runbook hashes and golden fixtures do not change.
- A fixed temporary name (`path.with_extension("tmp")`) is shared by concurrent writers: always
  use a random temporary name next to the target.
- "Check exists, then rename" is a race; `rename` replaces. Create-only means `create_new` or a
  hard link from a complete temporary file.
- Randomized encryption breaks "same file already there" checks by byte comparison: compare the
  decrypted content instead (the publisher is always a recipient).
