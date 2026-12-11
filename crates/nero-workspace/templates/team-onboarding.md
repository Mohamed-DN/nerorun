---
id: 0193a5f0-0000-7000-8000-000000000703
title: "New team member: first week"
revision: 1
variables:
  - id: PERSON
    label: New team member
    required: true
  - id: BUDDY
    label: Buddy
    required: true
---

# New team member: first week

Gives a new colleague the accesses and the context they need, and nothing more.

## Accounts {#accounts}

```nero
kind: manual
expected: Directory, chat, code hosting and ticketing accounts for {{PERSON}}
```

## Least access to start {#access}

```nero
kind: manual
risk: medium
depends_on: [accounts]
expected: Read access to production dashboards only; write access comes later
```

## Walk through the systems {#tour}

```nero
kind: manual
depends_on: [accounts]
expected: "{{BUDDY}} showed the architecture, the runbook library and the on-call rota"
```

## Shadow a change {#shadow}

```nero
kind: manual
depends_on: [tour]
expected: "{{PERSON}} followed a real run of a runbook as an observer"
```

## First week review {#review}

```nero
kind: manual
depends_on: [shadow, access]
final: true
expected: Questions answered, next steps agreed
```
