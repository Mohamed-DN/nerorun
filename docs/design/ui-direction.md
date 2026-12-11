# UI direction (draft, 2026-12-09, themes 2026-12-10, Darknero 2026-12-11)

> **2026-12-11: Darknero.** The owner asked for a squared, technical look, taken from the style of
> their own site and from code editors (VSCodium, Notepad++), because the rounded cards read as
> generated. Darknero is now the default theme and the shape rules changed for every theme:
> square corners, 1 px hairlines, mono capital labels, a condensed display face for the few big
> titles, an editor status bar. The tokens below still name the light Film theme, which stays.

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

In code every colour goes through a **semantic token** (`--bg`, `--surface`, `--text`, `--muted`,
`--line`, `--accent`, `--signal`, `--code-bg` …) in `apps/nero-desktop/ui/app.css`. A theme only
swaps values; components never name a hex.

### Themes and custom colours

| Theme | Ground / ink / proof | For |
|---|---|---|
| Darknero (default) | `#030508` / `#F1F4F2` / `#5FF0EA`, attention `#FFC27A` | The default: near black, hairlines, cyan |
| Film (light) | `#E9EDEA` / `#18202B` / `#2448B8` | Daylight desks |
| Night | `#121820` / `#E4EAE6` / `#7F9CFF` | Control rooms, late cutovers |
| High contrast | `#FFFFFF` / `#000000` / `#0033CC` | Low vision, projectors, bright sun |
| Match the system | Film or Night, following the OS | Default choice |

The **Colours** panel also lets the operator pick the two colour roles: the *proof colour*
(passed, verified) and the *attention colour* (running, failed). A custom colour is checked, not
trusted: the text variant is moved toward the theme ink until it reaches 4.5:1 on the page, text on
the colour uses whichever of white, ink or paper contrasts most, and the panel says in words when a
colour is too faint for step marks (below 3:1). Choices stay on the device and never enter a run.

States differ by **shape and lightness**, not hue alone: filled circle = passed, diamond = gate,
ring with dot = running, hollow ring = pending. Device authors: circle (you) vs square (others).

Type, three roles, each a token: `--font-ui` **IBM Plex Sans** for sentences, `--font-mono`
**JetBrains Mono** for code, hashes, buttons and the small labels, `--font-display`
**Big Shoulders Display** (condensed, capitals) for the screen title and the current step only.
Until the faces are bundled the stacks fall back to Segoe UI, Cascadia Mono and Bahnschrift.

Shape: `--radius: 0` on everything; only status dots stay round, because roundness there is
meaning. Lines are 1 px (`--hair`). The selected thing is marked by a 2 px accent line on one
edge (left for list rows, top for tabs and template cards), never by a filled pill.

The operator can change all three faces (installed fonts only), the text size (80 to 160 %, Ctrl
+ / - / 0) and the spacing (compact, normal, roomy) in the Appearance panel; the defaults above are
what a new device starts with.

## Rules

- Sentences in sentence case. Small labels (column names, section names, metadata, step kind) are
  mono capitals tracked 0.14em: they are signposts, not prose. Buttons are mono, sentence case.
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
- Sub-steps are indented under their group and numbered as an outline (`5`, `5.1`, `5.2`); a group
  has its own mark (a rounded square), never a command or buttons, only its sub-steps and notes.

## Anti-slop checklist

Checked against three public design skills that list the tells of generated interfaces
([Impeccable](https://github.com/pbakaus/impeccable), Apache-2.0;
[Hallmark](https://github.com/nutlope/hallmark), MIT;
[avoid-ai-design](https://github.com/funboy322/avoid-ai-design), MIT). Only the rules are used, no
code. This is an operating tool, so the "operate" rules apply: scanability and precision before
expression.

- Every colour, font and the radius through a token; one theme block per theme.
- No gradients as decoration, no gradient text, no glow, no `rounded-2xl shadow-lg` anywhere:
  hairlines and spacing separate things, corners are square.
- Tiles that sit side by side share their dividers (one line between two tiles, never two).
- No cards inside cards, no icon tiles above headings, no emoji as icons.
- Tracked capitals only for the mono labels described above, never for sentences.
- No invented numbers: every figure on screen comes from the run.
- One primary button style; labels are verb + object ("Mark passed", "Export evidence pack").
- One action appears once: export lives with the signed history, not also in the header.
- Motion only to confirm an action, transform and opacity only, no overshoot or bounce, and none
  with reduced motion. Never `transition: all`.
- Status marks only where they carry meaning (state, author), always with text next to them.
- Visible focus on every control; muted text at 4.5:1 or more in every theme.

## Next screens

1. Runbook editor (YAML on the left, live DAG preview on the right, validation errors inline).
2. Gate decision dialog for the approver (what they are approving, who ran what, rationale field).
3. Evidence pack viewer (offline re-verification result, per-step timeline).
