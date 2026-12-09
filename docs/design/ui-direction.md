# UI direction (draft, 2026-12-09)

First screen designed: the **run cockpit**, the place where a runbook is executed. Everything
else (editor, knowledge graph, AI chat) will inherit its tokens.

## Idea: drafting film, not a dashboard

An operator in the middle of a cutover needs three answers at once: *where are we*, *what do I do
now*, *can I prove what happened*. The screen is three columns, one per question:

```
┌ Steps ────────┐ ┌ Current step ───────────────────────┐ ┌ Signed history ─┐
│ ● 1 freeze    │ │ Step 4 of 6, SQL, high risk          │ │ ● #10 started 4  │
│ ┃             │ │ Apply schema migration               │ │ │                │
│ ● 2 backup    │ │ [Running] started 14:36, attempt 1   │ │ ■ #9 gate Go     │
│ ┃             │ │ ┌ command (ink) ───────────────┐     │ │ │                │
│ ◆ 3 gate Go   │ │ └──────────────────────────────┘     │ │ ● #8 passed 2    │
│ ┃             │ │ Expected | If it goes wrong          │ │ │ …              │
│ ◎ 4 migrate   │ │ [Mark passed] [Mark failed] Add note │ │ [Export evidence]│
│ ┆             │ │ Why this step could start | Notes    │ │                  │
│ ○ 5 verify    │ └──────────────────────────────────────┘ └──────────────────┘
```

The memorable element is the **step rail**: a thick line that is solid cobalt where steps are
proven, dotted grey where they are still ahead. Gates are diamonds, the running step an orange
ring. Everything else stays quiet.

## Tokens

| Name | Hex | Use |
|---|---|---|
| Film | `#E9EDEA` | App ground (cool, pale green-grey, like drafting film) |
| Paper | `#F7F9F7` | The focused surface (current step) |
| Ink | `#18202B` | Text, command blocks, primary dark button |
| Graphite | `#5A6572` | Secondary text (≥ 4.5:1 on Film) |
| Cobalt | `#2448B8` | Proven: passed steps, verified history, approver marks, primary action |
| Signal | `#C2410C` | Live / needs attention: running step, unknown outcome |
| Hairline | `#C9D1CC` | Dividers only where they separate meaning |

States differ by **shape and lightness**, not hue alone: filled circle = passed, diamond = gate,
ring with dot = running, hollow ring = pending. Device authors: circle (you) vs square (others).

Type: **Geologica** (UI and headings, weights 400/500/600) and **Martian Mono** only for real code:
commands, rollback statements, hashes. No monospace for labels.

## Rules

- Sentence case everywhere; no all-caps labels, no eyebrow labels above headings.
- Numbers on steps only because steps are a real sequence.
- The words describe the operator's world: "Mark passed", "Signed history", "If it goes wrong" —
  never "event", "payload", "chain" on screen.
- Every irreversible action says so next to the button ("signed with this device's key, can't be
  edited later; correct a mistake with a new entry").
- A running step after a restart is never shown as done: an explicit notice tells the operator to
  check and record the outcome.
- Motion only in answer to an action (a step turning cobalt when passed). No ambient animation.
- Touch targets ≥ 44 px, visible focus ring in Cobalt, layout collapses to one column on narrow
  windows.

## Next screens

1. Runbook editor (YAML on the left, live DAG preview on the right, validation errors inline).
2. Gate decision dialog for the approver (what they are approving, who ran what, rationale field).
3. Evidence pack viewer (offline re-verification result, per-step timeline).
