---
id: 0193a5f0-0000-7000-8000-000000001096
title: Go-live cutover
revision: 1
variables:
  - id: RELEASE
    label: Release
    required: true
---

# Go-live cutover

The ordered list of what happens between "old system" and "new system", rehearsed at least once,
with a point of no return named in advance.

Takes hours to a weekend. At go-live. Run by the cutover lead.

## Rehearsal {#rehearsal}

```nero
kind: manual
expected: "Dry run done; timings recorded"
```

## Freeze {#freeze}

```nero
kind: manual
risk: medium
depends_on: [rehearsal]
expected: Change freeze and data freeze in force
```

## Migrate {#migrate}

```nero
kind: manual
risk: high
depends_on: [freeze]
expected: Data migrated and reconciled
```

## Smoke tests {#smoke}

```nero
kind: manual
depends_on: [migrate]
expected: Key business flows tested on the new system
```

## Point of no return {#ponr}

```nero
kind: gate
risk: high
depends_on: [smoke]
expected: Decision to stay on the new system, or roll back
```

## Open to users {#open}

```nero
kind: manual
depends_on: [ponr]
expected: "Users told; hypercare started"
final: true
```
