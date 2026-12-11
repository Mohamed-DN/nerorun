---
id: 0193a5f0-0000-7000-8000-000000001087
title: SLO and error budget review
revision: 1
variables:
  - id: SERVICE
    label: Service
    required: true
---

# SLO and error budget review

Compare each service with its objective. When the budget is spent, reliability work goes before new
features.

Takes 1 hour. Each month. Run by the service owner with SRE.

## Measure {#measure}

```nero
kind: manual
expected: Availability and latency against the objective for the month
fields:
  - id: budget
    label: Error budget left (%)
    kind: number
    required: true
```

## Causes {#causes}

```nero
kind: manual
depends_on: [measure]
expected: "What used the budget: incidents, releases, dependencies"
```

## Decide {#decide}

```nero
kind: gate
depends_on: [causes]
expected: "Agreed: carry on, or slow releases and fix reliability"
```

## Record {#record}

```nero
kind: manual
depends_on: [decide]
expected: Decision written for the next review
final: true
```
