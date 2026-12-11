---
id: 0193a5f0-0000-7000-8000-0000000010bb
title: Supplier payment run
revision: 1
---

# Supplier payment run

Pays approved invoices. Two people, and new bank details confirmed by phone, because invoice fraud
starts with a changed account number.

## Select {#select}

```nero
kind: manual
expected: Due and approved invoices selected
```

## Bank detail changes {#bank}

```nero
kind: gate
risk: high
depends_on: [select]
expected: Every changed bank detail confirmed by a call to a known number
```

## Approve {#approve}

```nero
kind: gate
risk: high
depends_on: [bank]
expected: A second person approved the run
```

## Pay {#pay}

```nero
kind: manual
risk: high
depends_on: [approve]
expected: Payments sent
```

## Record {#record}

```nero
kind: manual
depends_on: [pay]
expected: Payments recorded
final: true
```
