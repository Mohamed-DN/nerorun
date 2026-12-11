---
id: 0193a5f0-0000-7000-8000-0000000010aa
title: New legal matter intake
revision: 1
variables:
  - id: CLIENT
    label: Client
    required: true
  - id: MATTER
    label: Matter
    required: true
---

# New legal matter intake

A new matter opened cleanly: conflicts checked, engagement agreed, file and deadlines set.

## Conflict check {#conflicts}

```nero
kind: gate
expected: No conflict with current or former clients, or a waiver obtained
```

## Engagement letter {#engagement}

```nero
kind: manual
depends_on: [conflicts]
expected: Scope, fees and responsibilities signed
```

## Client identification {#kyc}

```nero
kind: manual
depends_on: [engagement]
expected: Anti-money-laundering identification done where required
```

## Open the file {#file}

```nero
kind: manual
depends_on: [kyc]
expected: Matter number, team and budget set
```

## Deadlines {#deadlines}

```nero
kind: manual
depends_on: [file]
expected: Limitation periods and court dates in the docket
final: true
```
