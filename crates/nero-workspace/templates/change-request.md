---
id: 0193a5f0-0000-7000-8000-000000001093
title: Project change request
revision: 1
variables:
  - id: REQUEST
    label: Change request
    required: true
---

# Project change request

A change to scope, time or budget. Assess the impact before saying yes, and get the decision in
writing.

## Describe {#describe}

```nero
kind: manual
expected: What is asked, by whom, and why
```

## Impact {#impact}

```nero
kind: manual
depends_on: [describe]
expected: Effect on scope, schedule, cost, risk and quality
```

## Decide {#decide}

```nero
kind: gate
depends_on: [impact]
expected: The change board or sponsor approved or refused
```

## Update the plan {#update}

```nero
kind: manual
depends_on: [decide]
expected: "Plan, budget and RAID log updated; team told"
final: true
```
