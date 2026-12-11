---
id: 0193a5f0-0000-7000-8000-000000001099
title: Lessons learned session
revision: 1
---

# Lessons learned session

What to repeat and what to change, said by the people who did the work, recorded so the next project
can read it.

## Collect {#collect}

```nero
kind: manual
expected: Input gathered from the team before the session
```

## Session {#session}

```nero
kind: manual
depends_on: [collect]
expected: What went well, what did not, what to change
```

## Actions {#actions}

```nero
kind: manual
depends_on: [session]
expected: Each lesson becomes an action with an owner, or a note for the next project
```

## Publish {#publish}

```nero
kind: manual
depends_on: [actions]
expected: Lessons stored in the shared library
final: true
```
