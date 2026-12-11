---
id: 0193a5f0-0000-7000-8000-0000000010a4
title: NDA review
revision: 1
variables:
  - id: COUNTERPARTY
    label: Counterparty
    required: true
---

# NDA review

A short review for the most common contract. Check whether it is mutual, what counts as
confidential, how long it lasts.

## Mutual or one-way {#type}

```nero
kind: manual
expected: The direction fits who shares what
```

## Scope {#scope}

```nero
kind: manual
depends_on: [type]
expected: Definition of confidential information and the exclusions
```

## Term {#term}

```nero
kind: manual
depends_on: [scope]
expected: Duration of the obligations
```

## Other clauses {#other}

```nero
kind: manual
depends_on: [term]
expected: No hidden non-solicit, non-compete or IP assignment
```

## Sign {#sign}

```nero
kind: manual
depends_on: [other]
expected: Signed and stored
final: true
```
