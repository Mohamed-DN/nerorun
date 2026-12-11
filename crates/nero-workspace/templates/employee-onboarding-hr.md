---
id: 0193a5f0-0000-7000-8000-0000000010bc
title: New employee onboarding (HR)
revision: 1
variables:
  - id: PERSON
    label: New employee
    required: true
  - id: START
    label: Start date
    required: true
---

# New employee onboarding (HR)

From signed offer to a productive first week.

## Contract {#contract}

```nero
kind: manual
expected: "Contract signed; documents collected"
```

## Payroll {#payroll}

```nero
kind: manual
depends_on: [contract]
expected: Payroll and benefits set
```

## IT {#it}

```nero
kind: manual
depends_on: [payroll]
expected: IT request done (see the IT new joiner runbook)
```

## Buddy {#buddy}

```nero
kind: manual
depends_on: [it]
expected: Buddy and first-week plan
```

## Day one {#day-one}

```nero
kind: manual
depends_on: [buddy]
expected: Welcome, introductions, policies
```

## 30-day review {#review}

```nero
kind: manual
depends_on: [day-one]
expected: First month review held
final: true
```
