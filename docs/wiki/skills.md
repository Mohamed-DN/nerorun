# Skills for this repo

Installed in the user's Claude skills folder (text only, audited 2026-12-10). Use them by job:

| Job | Skill |
|---|---|
| New feature or bug fix, test first | `tdd` (Matt Pocock), `superpowers-test-driven-development` |
| A hard bug or a slow path | `diagnosing-bugs` (build a red, tight loop first) |
| Shape of a module, where a seam goes | `codebase-design`, `architect` (pstack) |
| Terms, `GLOSSARY.md`, ADRs | `domain-modeling` |
| What a change could break | `blast-radius` (pstack): prove the one fact it is safe because of |
| Review of a branch | `mp-code-review` (standards and spec, in parallel), `code-review` |
| Writing docs, commit messages | `technical-writing`, `unslop` (pstack) |
| Measuring performance | `benchmark-checklist`, `principle-explain-the-number` |
| Keeping this wiki | `llm-wiki` |
| End of a long session | `handoff`, `retro` |

Design principles to cite in decisions: the `principle-*` skills (pstack), for example
`principle-make-operations-idempotent`, `principle-separate-before-serializing-shared-state`,
`principle-subtract-before-you-add`, `principle-prove-it-works`.

Not installed: gstack (needs Bun, runs its own binaries on every skill load, 146 MB) and pstack
`poteto-mode` (its autonomy rules conflict with asking before external actions).
