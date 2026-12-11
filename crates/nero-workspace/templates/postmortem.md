---
id: 0193a5f0-0000-7000-8000-000000001084
title: Blameless post-incident review
revision: 1
variables:
  - id: INCIDENT
    label: Incident
    required: true
---

# Blameless post-incident review

What happened, why it made sense to the people at the time, and what changes. Look at the system,
not for someone to blame.

Takes 1-2 hours of meeting, within a week. After every major incident. Run by the incident
commander.

## Timeline {#timeline}

```nero
kind: manual
expected: Timeline from detection to resolution written from logs and chat
```

## Impact {#impact}

```nero
kind: manual
depends_on: [timeline]
expected: Users, duration, data and money affected
fields:
  - id: minutes
    label: Minutes of impact
    kind: number
    required: true
```

## The meeting {#meeting}

```nero
kind: manual
depends_on: [impact]
expected: "Everyone involved heard; contributing factors listed"
```

## Actions {#actions}

```nero
kind: manual
depends_on: [meeting]
expected: "Each action has an owner and a date; few and important"
fields:
  - id: actions
    label: Actions
    kind: text
    required: true
```

## Publish {#publish}

```nero
kind: manual
depends_on: [actions]
expected: Review shared with the teams concerned
final: true
```
