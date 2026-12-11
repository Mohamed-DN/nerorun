---
id: 0193a5f0-0000-7000-8000-0000000010a3
title: Contract review
revision: 1
variables:
  - id: CONTRACT
    label: Contract
    required: true
  - id: COUNTERPARTY
    label: Counterparty
    required: true
---

# Contract review

A contract read against the house playbook: the risky clauses first, then the rest. Every change
proposed with a reason the other side can accept.

## Basics {#basics}

```nero
kind: manual
expected: Parties, term, value, governing law, signatories
```

## Risk clauses {#risk}

```nero
kind: manual
depends_on: [basics]
expected: Liability caps, indemnities, warranties, termination, IP, confidentiality, data protection checked against the playbook
```

## Redline {#redline}

```nero
kind: manual
depends_on: [risk]
expected: Changes marked with comments
```

## Internal approval {#approve}

```nero
kind: gate
depends_on: [redline]
expected: The business owner and, above the limit, the legal head approved
```

## Signature {#sign}

```nero
kind: manual
depends_on: [approve]
expected: "Signed by authorised people; copy stored"
```

## Dates {#calendar}

```nero
kind: manual
depends_on: [sign]
expected: Renewal, notice and obligation dates in the calendar
final: true
```
