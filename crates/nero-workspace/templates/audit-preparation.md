---
id: 0193a5f0-0000-7000-8000-0000000010b5
title: External audit preparation
revision: 1
variables:
  - id: AUDIT
    label: Audit (ISO 27001, SOC 2, other)
    required: true
---

# External audit preparation

Collects evidence before the auditors ask, so the audit tests controls instead of chasing documents.

## Scope {#scope}

```nero
kind: manual
expected: Scope, period and controls in scope
```

## Evidence {#evidence}

```nero
kind: manual
depends_on: [scope]
expected: Evidence for each control collected in one place
```

## Gaps {#gaps}

```nero
kind: manual
depends_on: [evidence]
expected: Missing evidence or failing controls found and fixed or explained
```

## Walkthrough {#walkthrough}

```nero
kind: manual
depends_on: [gaps]
expected: Control owners briefed
```

## Ready {#ready}

```nero
kind: gate
depends_on: [walkthrough]
expected: Compliance lead agreed it is ready
final: true
```
