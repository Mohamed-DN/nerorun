---
id: 0193a5f0-0000-7000-8000-0000000010bf
title: Customer complaint handling
revision: 1
variables:
  - id: CUSTOMER
    label: Customer
    required: true
---

# Customer complaint handling

A customer complaint answered quickly, fairly and with a fix for the cause.

## Acknowledge {#acknowledge}

```nero
kind: manual
expected: Acknowledged within a day
```

## Investigate {#investigate}

```nero
kind: manual
depends_on: [acknowledge]
expected: Facts gathered
```

## Resolve {#resolve}

```nero
kind: gate
depends_on: [investigate]
expected: Resolution agreed
```

## Respond {#respond}

```nero
kind: manual
depends_on: [resolve]
expected: Answer sent
```

## Cause {#cause}

```nero
kind: manual
depends_on: [respond]
expected: Root cause fixed
final: true
```
