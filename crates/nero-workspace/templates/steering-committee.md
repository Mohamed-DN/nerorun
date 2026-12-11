---
id: 0193a5f0-0000-7000-8000-000000001094
title: Steering committee meeting
revision: 1
---

# Steering committee meeting

The meeting where the sponsor and senior people decide what the project cannot decide alone. Send
the pack early and leave with decisions, not discussions.

## Pack {#pack}

```nero
kind: manual
expected: Status, decisions needed and options sent two days before
```

## Decisions to ask for {#decisions}

```nero
kind: manual
depends_on: [pack]
expected: Each decision needed written as a question with options and a recommendation
```

## Meeting {#meeting}

```nero
kind: manual
depends_on: [decisions]
expected: Each decision taken or deferred with a date
```

## Minutes {#minutes}

```nero
kind: manual
depends_on: [meeting]
expected: Minutes with decisions and actions sent within a day
final: true
```
