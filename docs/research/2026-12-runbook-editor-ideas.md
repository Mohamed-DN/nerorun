# Runbook editor, library and file handling: ideas from other products

Date: 2026-12-10. Ideas for phase 7d, from web search plus product docs and changelogs. Claims
from community posts only are marked **unverified**. Effort: S (days), M (one to two weeks), L
(more).

Main lesson: the best tools keep a plain text file as the truth and treat the visual editor as a
view of it (Runme, Obsidian). They also separate the version being edited from the version being
run (Tallyfy, FireHydrant). Both fit NERORUN's YAML/Markdown files and signed runs.

## 1. Visual authoring

1. **Step cards with drag handle, insert menu and undo.** Each step is a card; hover shows a handle
   to drag it, with a line where it will land. A "/" or "+" menu inserts a step. Undo, redo and
   "revert all changes" in the toolbar. Who: Rundeck job editor
   ([docs](https://docs.rundeck.com/docs/manual/jobs/job-workflows.html)), Notion-style pattern in
   Tiptap ([drag context menu](https://tiptap.dev/docs/ui-components/components/drag-context-menu)).
   Why: reordering steps is the core edit. Effort: M.
2. **Two-column step layout.** Left: the instruction in Markdown. Right: command, check, expected
   result. Who: Atuin Desktop mixes text with script, terminal and database blocks
   ([blog](https://blog.atuin.sh/atuin-desktop-runbooks-that-run/)); Runme renders Markdown as text
   plus runnable cells ([repo](https://github.com/runmedev/runme)). Why: operators read on the left
   and act on the right. Effort: M.
3. **Typed inputs per step (forms).** A side panel lists field types (text, dropdown, date, number,
   file, table, users); the author drags one into a step. Who: Process Street, 13 field types
   ([form fields](https://www.process.st/help/docs/form-fields/)). Why: typed values go into the
   signed record. Effort: M.
4. **Stable IDs for steps and documents.** Generated IDs that survive edits and reordering. Who:
   Runme lifecycle identity ([docs](https://docs.runme.dev/configuration/lifecycle-identity)). Why:
   signed history must point at "step X of version Y" after steps move. Effort: S.
5. **Per-step failure handler.** A secondary step that runs if the step fails (rollback or report).
   Who: Rundeck error handlers (same docs). Why: rollback sits next to the step it protects.
   Effort: S to M.
6. **Variables.** Inputs given at the start are reused in later commands via placeholders. Who:
   Atuin Desktop (Jinja-style, same blog). Why: one runbook serves many hosts. Effort: M.
7. **Outline/tree toggle.** Show the runbook as an editable tree of steps. Who: FireHydrant Visual
   Explorer ([changelog](https://firehydrant.com/changelog/tutorial-runbooks-runbook-visual-explorer-auto-rerun-steps-and-more/)).
   Why: long runbooks need a map. Effort: S.
8. **Conditional steps.** Show or hide a step based on an earlier input. Who: Process Street
   ([conditional logic](https://www.process.st/help/docs/conditional-logic/)). Why: useful, but
   harder to review and sign. Effort: L. Do it last.

## 2. Library and lifecycle states

1. **Draft next to published; runs pinned to a snapshot.** Editing creates a draft; the published
   version stays usable until the draft is published. Running work keeps the version it started
   with. Who: Tallyfy
   ([templates vs processes](https://tallyfy.com/products/pro/documenting/templates/master-templates-vs-processes/)),
   FireHydrant ([runbook basics](https://docs.firehydrant.com/docs/runbook-basics)). Why: pin each
   run to the content hash it used; "being changed" is simply a published runbook with an open
   draft. Effort: M.
2. **Status badges: Draft, In review, Published, Retired.** Only owners or admins may set Published
   (Confluence's Verified). Who: Confluence content status
   ([community post, unverified](https://community.atlassian.com/t5/Confluence-articles/Verified-Pages-Now-Available-in-Confluence/ba-p/2664827)).
   Why: visible state, easy library filters. Effort: S.
3. **Approval request before publishing.** Author names approvers, adds a note and due date;
   approvers approve or request changes with a comment; past cycles stay in the log. Who:
   Confluence approvals
   ([docs](https://support.atlassian.com/confluence-cloud/docs/request-and-manage-approvals-in-confluence/)),
   Process Street ([approvals](https://www.process.st/help/docs/approvals/)). Why: each approval
   becomes a signed event, so "who approved this version" is provable. Effort: M.
4. **Retire, do not delete.** A retired runbook cannot be started but keeps its history. Who:
   Tallyfy archiving (from search summary, **unverified**). Why: old runs must stay verifiable.
   Effort: S.
5. **Review-due date.** A published runbook untouched for N months returns to "needs review". Who:
   Confluence automation template (community, **unverified**). Why: stale runbooks are a risk.
   Effort: S.
6. **Test run before publishing.** Run a draft in a clearly marked sandbox mode that does not count
   as a real run. Who: FireHydrant test button
   ([best practices](https://docs.firehydrant.com/docs/runbook-best-practices)). Why: catch broken
   steps before approval. Effort: M.

## 3. File handling in the desktop app

1. **Native open/save dialogs with filters.** `.yaml`, `.yml`, `.md` filters; ask/confirm dialog
   for unsaved changes on close. Who: Tauri dialog plugin
   ([docs](https://v2.tauri.app/plugin/dialog/)). Why: already in our stack. Effort: S.
2. **Recent files, in the app and in the OS.** In-app list (pinned and recent), later OS lists:
   Windows Jump Lists via `SHAddToRecentDocs`
   ([Microsoft](https://learn.microsoft.com/en-us/windows/win32/api/shlobj_core/nf-shlobj_core-shaddtorecentdocs)),
   macOS Open Recent via `NSDocumentController`
   ([Apple](https://developer.apple.com/documentation/appkit/nsdocumentcontroller)). Why: users
   expect it. Effort: S (in-app), M (OS).
3. **Autosave drafts plus crash backup.** Save after a short delay; offer unsaved edits back after a
   crash. Who: VS Code hot exit
   ([blog](https://code.visualstudio.com/blogs/2016/11/30/hot-exit-in-insiders)), macOS document
   autosave
   ([guide](https://developer.apple.com/library/archive/documentation/DataManagement/Conceptual/DocBasedAppProgrammingGuideForOSX/StandardBehaviors/StandardBehaviors.html)).
   Why: never lose work. Rule: autosave writes drafts only, never a published version. Effort: M.
4. **"New from template" gallery.** Starters (blank, incident, deploy, rollback, access review)
   opened in the normal editor. Who: Process Street
   ([templates](https://www.process.st/help/docs/templates/)), FireHydrant tutorial runbooks. Why:
   makes the first runbook cheap. Effort: S.
5. **Detect outside changes.** Watch open files; if Git or another editor changes one, offer reload
   or compare. Who: Tauri file-system plugin watch
   ([docs](https://v2.tauri.app/plugin/file-system/)). Why: runbooks live in Git. Effort: S.

## 4. Source and split view (for 7d3)

1. **One-key visual/source toggle.** Who: Obsidian Live Preview and Source mode, Ctrl+E
   ([help](https://obsidian.md/help/edit-and-read)). Effort: S once both views exist.
2. **Side by side with scroll sync and click-to-jump.** Source edits update the preview live;
   double-clicking the preview jumps to the source line. Who: VS Code Markdown preview
   ([docs](https://code.visualstudio.com/docs/languages/markdown)). Effort: M.
3. **Text file stays the truth.** The visual editor writes clean, stable YAML/Markdown so Git diffs
   stay small. Who: Runme. Effort: part of 7d2; prove it with round-trip tests.

## Recommended for phases 7d1/7d2/7d3

**7d1 (library, states, file dialogs)**
- Status badges (2.2); draft next to published, runs pinned to a content hash (2.1).
- Approvals as signed events (2.3); retire instead of delete (2.4); review-due date (2.5) if time.
- Open/save dialogs and unsaved-changes prompt (3.1); in-app recent files (3.2).
- Templates gallery (3.4); file watcher (3.5); stable step and document IDs (1.4).

**7d2 (visual editor)**
- Step cards with drag, insert menu, undo and revert (1.1); two-column layout (1.2).
- Typed inputs (1.3) and variables (1.6); failure handler (1.5); outline toggle (1.7).
- Autosave drafts and crash backup (3.3).
- Later: conditional steps (1.8), test runs (2.6), OS recent lists (3.2).

**7d3 (source and split view)**
- Visual/source toggle (4.1); side by side with scroll sync and click-to-jump (4.2).
- Round-trip tests proving visual edits give clean diffs (4.3).
