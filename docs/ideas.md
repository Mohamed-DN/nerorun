# Ideas to improve later

Not decided, not planned. Each idea records the need, a first assessment and what it would touch.

## Exclusive control window ("super mode")

**Idea (project owner, 2026-12-09):** a mode where one session takes control of a run for a set
time (for example 20 minutes) and every other device or agent is blocked from recording until the
window ends or is released.

**Need behind it:** during the riskiest part of a cutover, two people (or a person and an agent)
acting at once is dangerous; one pair of hands should be on the controls.

**First assessment:** worth doing, but as a scoped, signed *lease* rather than a global lock.

- It generalises what `exclusive: true` already promises for a single step: a claim that only one
  actor holds. A window would cover a set of steps (or the whole run) for a duration.
- It must be an event in the signed history (`ControlTaken { by, steps, until, reason }`,
  `ControlReleased`), so the evidence shows who held control and when.
- Expiry must not depend on the holder's clock alone. With sync, the always-on node (Sequencer
  role) or the mailbox lease (compare-and-swap, see deployment modes) arbitrates.
- Everyone else keeps **reading** and adding **notes**; only state changes are blocked.
- Gates stay outside the window: the approver must still be someone else.
- An emergency break-glass, recorded and requiring a second participant, avoids a holder who
  disappears blocking the run until the timer ends.
- Offline: a device that took control offline cannot prove others did not act meanwhile; the
  merge must show the overlap to a person, never resolve it silently.

**Touches:** nero-runbook (events, decide rules), sync design (lease arbitration), cockpit UI
(who holds control, time left, release button).
