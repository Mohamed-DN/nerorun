---
id: 0193a5f0-0000-7000-8000-000000001080
title: Cloud cost spike
revision: 1
variables:
  - id: ACCOUNT
    label: Account or subscription
    required: true
---

# Cloud cost spike

The bill jumped. Find the service and the resource, and whether it was planned.

## Which service {#where}

```nero
kind: manual
expected: The service and region behind the increase (cost explorer by service, by day)
```

## Which resource {#what}

```nero
kind: manual
depends_on: [where]
expected: The resources, tags and owners
```

## Planned or not {#planned}

```nero
kind: gate
depends_on: [what]
expected: The owner says planned, a mistake, or an attack
```

## Act {#act}

```nero
kind: manual
risk: medium
depends_on: [planned]
expected: Stopped, resized, or a budget alert added
```

## Prevent {#prevent}

```nero
kind: manual
depends_on: [act]
expected: Budget alerts and tag rules in place
final: true
```
