---
id: 0193a5f0-0000-7000-8000-0000000010af
title: Deliverable acceptance
revision: 1
variables:
  - id: DELIVERABLE
    label: Deliverable
    required: true
---

# Deliverable acceptance

A deliverable handed over and accepted in writing, so invoicing follows and scope stays clear.

## Internal quality check {#quality}

```nero
kind: gate
expected: Reviewed by someone who did not write it
```

## Deliver {#deliver}

```nero
kind: manual
depends_on: [quality]
expected: Sent with a short note on what it covers
```

## Feedback {#feedback}

```nero
kind: manual
depends_on: [deliver]
expected: Client comments addressed within the agreed rounds
```

## Acceptance {#accept}

```nero
kind: manual
depends_on: [feedback]
expected: Written acceptance received
```

## Invoice {#invoice}

```nero
kind: manual
depends_on: [accept]
expected: Invoice sent if tied to acceptance
final: true
```
