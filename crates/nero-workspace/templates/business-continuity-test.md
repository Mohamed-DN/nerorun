---
id: 0193a5f0-0000-7000-8000-0000000010bd
title: Business continuity test
revision: 1
variables:
  - id: SCENARIO
    label: Scenario
    required: true
---

# Business continuity test

Tests whether the business can keep its critical work going when a site, a system or people are
unavailable.

## Plan {#plan}

```nero
kind: manual
expected: Scenario, participants and success criteria
```

## Run {#run}

```nero
kind: manual
depends_on: [plan]
expected: Exercise held
```

## Measure {#measure}

```nero
kind: manual
depends_on: [run]
expected: Times to recover against the targets
```

## Lessons {#lessons}

```nero
kind: manual
depends_on: [measure]
expected: Actions with owners
final: true
```
