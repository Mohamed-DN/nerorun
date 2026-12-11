---
id: 0193a5f0-0000-7000-8000-0000000010a0
title: Ticket escalated to a higher level
revision: 1
variables:
  - id: TICKET
    label: Ticket
    required: true
---

# Ticket escalated to a higher level

A ticket needs a specialist. Hand it over with everything already tried so nobody starts again.

## Summary {#summary}

```nero
kind: manual
expected: Symptom, impact, what was tried, logs and screenshots in the ticket
```

## Priority {#priority}

```nero
kind: manual
depends_on: [summary]
expected: Priority set by impact and urgency
```

## Assign {#assign}

```nero
kind: manual
depends_on: [priority]
expected: "Assigned to the right team; they acknowledged"
```

## Tell the user {#user}

```nero
kind: manual
depends_on: [assign]
expected: User told who has it and when they will hear next
final: true
```
