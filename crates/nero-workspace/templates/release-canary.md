---
id: 0193a5f0-0000-7000-8000-000000000501
title: "Application release with canary"
revision: 1
variables:
  - id: VERSION
    label: Version to release
    required: true
  - id: PREVIOUS
    label: Version running now
    required: true
---

# Application release with canary

Sends a small share of traffic to the new version first, and the rest only when it holds.

## Prepare {#prepare}

```nero
kind: group
```

### Release notes and tests {#notes}

```nero
kind: manual
expected: Notes for {{VERSION}} written, test suite green on the release commit
```

### Way back ready {#wayback}

```nero
kind: manual
expected: "{{PREVIOUS}} can be redeployed in one command; database changes are backwards compatible"
```

## GO / NO-GO for the canary {#go-canary}

```nero
kind: gate
risk: medium
depends_on: [prepare]
expected: Release manager and on-call agree
```

## Canary at 5 % {#canary}

```nero
kind: manual
risk: medium
depends_on: [go-canary]
expected: "{{VERSION}} takes 5 % of traffic for 30 minutes, error rate no worse"
rollback: Send all traffic back to {{PREVIOUS}}
fields:
  - id: errors
    label: Error rate of the canary (%)
    kind: number
    required: true
```

## GO / NO-GO for everyone {#go-full}

```nero
kind: gate
risk: high
depends_on: [canary]
expected: Canary healthy
```

## Release to everyone {#full}

```nero
kind: manual
risk: high
depends_on: [go-full]
expected: "{{VERSION}} takes all traffic"
rollback: Redeploy {{PREVIOUS}}
```

## Announce {#announce}

```nero
kind: manual
depends_on: [full]
final: true
expected: Release announced with the notes
```
