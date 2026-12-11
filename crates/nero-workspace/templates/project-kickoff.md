---
id: 0193a5f0-0000-7000-8000-000000001090
title: Project kickoff
revision: 1
variables:
  - id: PROJECT
    label: Project
    required: true
  - id: SPONSOR
    label: Sponsor
    required: true
---

# Project kickoff

The first weeks of a project: the why, the who and the how agreed and written down, so the team
starts with the same picture.

Takes 1-2 weeks. At the start of every project. Run by the project manager.

## Charter {#charter}

```nero
kind: manual
expected: Goal, scope, out of scope, budget, deadline and success measures written
```

## Sponsor signs {#sponsor}

```nero
kind: gate
depends_on: [charter]
expected: "{{SPONSOR}} approved the charter"
```

## Stakeholders {#stakeholders}

```nero
kind: manual
depends_on: [sponsor]
expected: Stakeholder list with interest, influence and how each is kept informed
```

## Team and roles {#team}

```nero
kind: manual
depends_on: [stakeholders]
expected: Roles and responsibilities (RACI) agreed
```

## Tools and access {#tools}

```nero
kind: manual
depends_on: [team]
expected: Everyone has access to the board, repository, chat and documents
```

## Meeting cadence {#cadence}

```nero
kind: manual
depends_on: [tools]
expected: Stand-up, weekly status and steering meetings in calendars
```

## Kickoff meeting {#meeting}

```nero
kind: manual
depends_on: [cadence]
expected: "Kickoff held; questions and risks recorded"
fields:
  - id: risks
    label: First risks
    kind: text
final: true
```
