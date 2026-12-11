---
id: 0193a5f0-0000-7000-8000-000000001089
title: "Game day: a planned failure exercise"
revision: 1
variables:
  - id: SERVICE
    label: Service
    required: true
  - id: FAILURE
    label: Failure to inject
    required: true
---

# Game day: a planned failure exercise

Break something on purpose, at a planned time, to see whether alerts, runbooks and people work. Stop
at once if real users are hurt.

Takes half a day. Each quarter. Run by SRE with the service team.

## Plan {#plan}

```nero
kind: manual
expected: Hypothesis, failure, blast radius, stop condition and observers written down
```

## GO {#go}

```nero
kind: gate
risk: high
depends_on: [plan]
expected: "Owner and on-call agreed; users told if needed"
```

## Inject {#inject}

```nero
kind: manual
risk: high
depends_on: [go]
expected: "{{FAILURE}} injected at the planned time"
rollback: Stop the injection
```

## Observe {#observe}

```nero
kind: manual
depends_on: [inject]
expected: Detection time, alert, runbook used, recovery time noted
fields:
  - id: detect
    label: Minutes to detect
    kind: number
```

## Recover {#recover}

```nero
kind: manual
depends_on: [observe]
expected: Service back to normal
```

## Lessons {#lessons}

```nero
kind: manual
depends_on: [recover]
expected: Actions with owners
final: true
```
