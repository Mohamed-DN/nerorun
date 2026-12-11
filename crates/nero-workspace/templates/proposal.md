---
id: 0193a5f0-0000-7000-8000-0000000010ae
title: Proposal to a client
revision: 1
variables:
  - id: CLIENT
    label: Client
    required: true
---

# Proposal to a client

From the client's problem to a priced proposal, reviewed before it leaves.

## Understand {#understand}

```nero
kind: manual
expected: The problem, decision makers and budget known
```

## Solution {#solution}

```nero
kind: manual
depends_on: [understand]
expected: Approach, phases, deliverables and assumptions written
```

## Price {#price}

```nero
kind: manual
depends_on: [solution]
expected: "Effort estimated; price and margin checked"
```

## Review {#review}

```nero
kind: gate
depends_on: [price]
expected: A partner reviewed scope, risk and price
```

## Send {#send}

```nero
kind: manual
depends_on: [review]
expected: "Sent; follow-up date set"
final: true
```
