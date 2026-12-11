---
id: 0193a5f0-0000-7000-8000-00000000109d
title: "New joiner: IT setup"
revision: 1
variables:
  - id: PERSON
    label: New joiner
    required: true
  - id: START
    label: Start date
    required: true
---

# New joiner: IT setup

Everything a new colleague needs on day one, ready the day before.

## Accounts {#accounts}

```nero
kind: manual
expected: Directory account, email and groups for the role
```

## Device {#device}

```nero
kind: manual
depends_on: [accounts]
expected: Laptop prepared, encrypted, enrolled in management
```

## Applications {#apps}

```nero
kind: manual
depends_on: [device]
expected: "Licences and access for the role's applications"
```

## MFA {#mfa}

```nero
kind: manual
depends_on: [apps]
expected: MFA set up on the first day with the person
```

## Welcome {#welcome}

```nero
kind: manual
depends_on: [mfa]
expected: Login details and a short guide handed over
final: true
```
