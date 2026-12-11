---
id: 0193a5f0-0000-7000-8000-000000001085
title: On-call handover
revision: 1
---

# On-call handover

What the next person must know: open incidents, things being watched, changes planned during their
shift.

Takes 15 minutes. At each change of shift. Run by the outgoing and incoming on-call.

## Open incidents {#open}

```nero
kind: manual
expected: Every open incident with its state and next step
```

## Things to watch {#watch}

```nero
kind: manual
depends_on: [open]
expected: Alerts that are noisy, systems that are fragile now
```

## Changes in the next shift {#changes}

```nero
kind: manual
depends_on: [watch]
expected: Planned changes and who runs them
```

## Access works {#access}

```nero
kind: manual
depends_on: [changes]
expected: The incoming person can log in to the pager, VPN and consoles
```

## Accepted {#accept}

```nero
kind: gate
depends_on: [access]
expected: The incoming person accepts the shift
final: true
```
