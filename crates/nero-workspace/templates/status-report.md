---
id: 0193a5f0-0000-7000-8000-000000001092
title: Weekly status report
revision: 1
variables:
  - id: PROJECT
    label: Project
    required: true
---

# Weekly status report

One page the sponsor can read in two minutes: status by colour, what changed, what is needed from
them.

## Status {#status}

```nero
kind: manual
expected: Scope, time, cost and quality each green, amber or red, with one line why
fields:
  - id: overall
    label: Overall
    kind: choice
    required: true
    choices: [Green, Amber, Red]
```

## Done and next {#done}

```nero
kind: manual
depends_on: [status]
expected: What was done this week and what comes next
```

## Needs {#needs}

```nero
kind: manual
depends_on: [done]
expected: Decisions or help needed from the sponsor, with a date
```

## Send {#send}

```nero
kind: manual
depends_on: [needs]
expected: Report sent and filed
final: true
```
