---
id: 0193a5f0-0000-7000-8000-000000001091
title: RAID log review
revision: 1
variables:
  - id: PROJECT
    label: Project
    required: true
---

# RAID log review

Risks, assumptions, issues and decisions in one place, reviewed weekly. A risk without an owner and
a next step is only a worry.

Takes 30 minutes. Every week. Run by the project manager.

## Risks {#risks}

```nero
kind: manual
expected: "Each risk has a likelihood, impact, owner and next step; new risks added"
```

## Assumptions {#assumptions}

```nero
kind: manual
depends_on: [risks]
expected: "Assumptions checked; those proven wrong became issues"
```

## Issues {#issues}

```nero
kind: manual
depends_on: [assumptions]
expected: "Each issue has an owner and a due date; overdue ones escalated"
```

## Decisions {#decisions}

```nero
kind: manual
depends_on: [issues]
expected: Decisions of the week recorded with who decided
```

## Escalations {#escalate}

```nero
kind: gate
depends_on: [decisions]
expected: The sponsor agreed what goes to the steering committee
final: true
```
