---
id: 0193a5f0-0000-7000-8000-0000000010b3
title: Policy annual review
revision: 1
variables:
  - id: POLICY
    label: Policy
    required: true
---

# Policy annual review

Each policy reviewed yearly: still true, still followed, owner named.

## Read {#read}

```nero
kind: manual
expected: Policy read against current practice and law
```

## Changes {#changes}

```nero
kind: manual
depends_on: [read]
expected: Changes drafted
```

## Approve {#approve}

```nero
kind: gate
depends_on: [changes]
expected: Owner and management approved
```

## Publish {#publish}

```nero
kind: manual
depends_on: [approve]
expected: "Published; staff told; acknowledgements requested"
final: true
```
