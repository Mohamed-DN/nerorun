---
id: 0193a5f0-0000-7000-8000-000000001095
title: Go / no-go decision for a launch
revision: 1
variables:
  - id: RELEASE
    label: Release
    required: true
---

# Go / no-go decision for a launch

The decision to go live, made against criteria agreed in advance: tests, support, rollback, users
ready.

Takes 1 hour. Before every go-live. Run by the project manager with the decision makers.

## Criteria {#criteria}

```nero
kind: manual
expected: Each criterion marked met or not, with evidence
```

## Tests {#tests}

```nero
kind: manual
depends_on: [criteria]
expected: "User acceptance signed; no open blocking defect"
```

## Support ready {#support}

```nero
kind: manual
depends_on: [tests]
expected: "Support trained; on-call and escalation published"
```

## Way back {#rollback}

```nero
kind: manual
depends_on: [support]
expected: Rollback plan tested
```

## Decision {#decide}

```nero
kind: gate
risk: high
depends_on: [rollback]
expected: GO or NO-GO recorded with names
final: true
```
