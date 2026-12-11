---
id: 0193a5f0-0000-7000-8000-0000000010b9
title: Whistleblowing report handling
revision: 1
variables:
  - id: RECEIVED
    label: Received
    required: true
---

# Whistleblowing report handling

A report through the whistleblowing channel: acknowledge, protect the reporter, investigate
independently, answer in the legal time.

## Acknowledge {#acknowledge}

```nero
kind: manual
expected: Receipt acknowledged within 7 days
```

## Protect {#protect}

```nero
kind: manual
depends_on: [acknowledge]
expected: "Identity kept confidential; no retaliation"
```

## Assess {#assess}

```nero
kind: manual
depends_on: [protect]
expected: Whether it is in scope
```

## Investigate {#investigate}

```nero
kind: manual
depends_on: [assess]
expected: Independent investigation done
```

## Feedback {#feedback}

```nero
kind: manual
depends_on: [investigate]
expected: Reporter told the outcome within 3 months
final: true
```
