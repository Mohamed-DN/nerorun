---
id: 0193a5f0-0000-7000-8000-000000001098
title: Project closure
revision: 1
variables:
  - id: PROJECT
    label: Project
    required: true
---

# Project closure

Close it properly: deliverables accepted, money closed, documents archived, people released and
lessons written down.

## Acceptance {#acceptance}

```nero
kind: gate
expected: The sponsor accepted the deliverables in writing
```

## Finance {#finance}

```nero
kind: manual
depends_on: [acceptance]
expected: Invoices paid, contracts closed, budget reconciled
```

## Archive {#archive}

```nero
kind: manual
depends_on: [finance]
expected: Documents archived where support can find them
```

## People {#people}

```nero
kind: manual
depends_on: [archive]
expected: "Team members released; feedback given"
```

## Lessons learned {#lessons}

```nero
kind: manual
depends_on: [people]
expected: "Lessons meeting held; lessons published"
final: true
```
