# The runbook library

A workspace keeps a library of its runbooks. Each one has a stage, recorded in a signed history
of its own under `.nero/library/`:

| Stage | Means | Runs start from |
|---|---|---|
| Draft | being prepared | nothing: a draft cannot start runs |
| In review | waiting for its named approvers | the published revision, if any |
| In use | published | the published revision |
| In use, being changed | a new draft is being prepared | the published revision, unchanged |
| Retired | kept for the record, never deleted | nothing |

The draft is an ordinary YAML or Markdown file you edit with any editor. The library records what
was submitted, who approved which content (by its hash), and what was published: only content an
approver saw can be published with their approval. Publishing without review is allowed and says
so everywhere, so no record ever claims a review that did not happen.

```sh
nero library new drafts/restart.md "Restart the demo service"   # from the starting template
nero library add runbooks/migration.yaml                         # or an existing file
nero library submit ID --approver DEVICE-ID                       # optional review
nero library approve ID HASH                                      # on the approver's device
nero library publish ID                                           # raises nothing by itself: bump `revision` in the file
nero library start ID                                             # a run of the published revision
nero library edit ID                                              # new draft; the published one stays in use
nero library retire ID "replaced by the new procedure"
nero library list
```

Each published revision must have a higher `revision` than the one before, so every run stays
tied to exactly what it ran.

## In the desktop app

Choose **Runbooks** at the top. The library opens by itself when there is no run yet.

- **New runbook**: type a name, choose *Create and choose where to save*; Windows asks for the
  folder and file name. The file starts with three example steps to change.
- **Add a file you already have**: Windows' Open window, filtered to YAML and Markdown.
- **Open the file** opens it in your editor (the cockpit's own editor comes in phase 7d2).
- **Publish**, **Make changes**, **Retire** and **Start a run** appear only when the stage allows
  them.

The window itself has no permission to read or write files: the dialogs are opened by the app's
Rust side and only the path you picked comes back.

## The editor

**Edit** (or **View** for a runbook in use) opens the runbook inside the app:

- on the left, the steps in order: drag one to move it with its sub-steps, click to jump to it;
- one card per step: title, kind, risk and id on top; the operator's instructions, the expected
  result and what it waits for on the left; the command, how to undo it, the options and the values
  to fill in on the right;
- arrows move a step, ⇤ and ⇥ take it out of a group or put it in the group above, *Add a
  sub-step* on a group;
- changes are saved by themselves (Ctrl+S saves now), Ctrl+Z and Ctrl+Y undo and redo, Ctrl+E
  switches to the text of the file;
- the box under the steps lists what keeps the runbook from being published.
- **Preview** under the instructions shows them as operators will see them: lists, tables,
  code and pictures; it follows what you type;
- **Insert a picture** asks for a PNG, JPEG, GIF or WebP file and copies it into the `assets`
  folder next to the runbook (a different picture with the same name is never overwritten), then
  writes `![name](assets/name.png)` where the cursor was.

The preview never runs HTML typed in the instructions (it is shown as text), keeps only web and
mail links, and shows only pictures from the runbook's own folder.
Untouched parts of a Markdown file keep their exact bytes. If the file was changed in another
editor meanwhile, the app does not overwrite it: it asks you to reload.
