---
id: 0193a5f0-0000-7000-8000-000000001086
title: Noisy alert tuned
revision: 1
variables:
  - id: ALERT
    label: Alert
    required: true
---

# Noisy alert tuned

An alert fires often and nobody acts on it. Either it needs an action, or it should not page.

## How often {#count}

```nero
kind: manual
expected: Firings in the last 30 days, and how many led to an action
fields:
  - id: firings
    label: Firings
    kind: number
    required: true
```

## Decide {#decide}

```nero
kind: gate
depends_on: [count]
expected: "Agreed: delete, change the threshold, make it a ticket instead of a page, or add a runbook"
```

## Change {#change}

```nero
kind: manual
risk: medium
depends_on: [decide]
expected: Alert changed in the monitoring config
```

## Check after two weeks {#check}

```nero
kind: manual
depends_on: [change]
expected: "Fewer firings; nothing missed"
final: true
```
