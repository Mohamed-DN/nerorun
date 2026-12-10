# Importing a runbook written as text

Many teams keep their procedures as plain text files: a title between two lines of `=`, parts
between `=` lines, numbered sections between `-` lines. NERORUN turns such a file into a Markdown
runbook you can review in the editor, publish and run.

```sh
nero import procedure.txt -o procedure.md
```

In the app: **Runbooks → Import a runbook written as text**. It asks for the text file, then
where to save the Markdown runbook, adds it in preparation and opens it in the editor.

## What becomes what

| In the text | In the runbook |
|---|---|
| Title between the first two `====` lines | the runbook's title |
| Lines before the first part, an index or a flow map before the first section | the introduction (layout kept) |
| `PART A — ...` between `====` lines | a group |
| `A17 — ...` between `----` lines | a step of that group |
| `A17.03 — ...` | a sub-step: `A17` becomes a group |
| A part without sections after the steps (an execution record) | a manual step holding its text |
| The first SQL, shell or parameter-file block of a section | the step's command (kind `sql` or `shell`) |
| Further code blocks | notes, each in its own block with its language |
| `RISULTATO ATTESO:` / `EXPECTED RESULT:` and what follows | the step's expected result |
| `[ ] item` lines | items to tick (`kind: task`, required): the step passes only with all of them ticked; in a gate they stay a list in the notes |
| `GO / NO-GO` in a title | a gate |
| `OPERAZIONE DISTRUTTIVA`, `DROP USER`, `TRUNCATE`... | risk high; `ALTER SYSTEM`, `SHUTDOWN`... risk medium |

Steps follow the order of the text: each waits for the one before it in its group, and each
part for the part before it.

## Review before publishing

The import guesses from the text. Before publishing, check in the editor:

- the **kinds**: a section that only says what to verify may be better as a manual step;
- the **risks** and which steps need a **gate**;
- the **order**: steps that can run side by side can wait for an earlier step instead;
- that no password or token was written in the text: the editor lists any it finds, and a
  runbook holding one cannot be published.

The text file itself is never changed, and the import never overwrites a file.
