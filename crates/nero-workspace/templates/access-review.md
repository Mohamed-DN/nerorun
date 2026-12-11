---
id: 0193a5f0-0000-7000-8000-000000000702
title: "Quarterly access review"
revision: 1
variables:
  - id: QUARTER
    label: Quarter reviewed
    required: true
    hint: For example 2027-Q1
---

# Quarterly access review

Every quarter, each owner confirms who still needs access to their systems.

## Export the access lists {#export}

```nero
kind: manual
expected: "One list per system: account, role, last login"
```

## Owners review their lists {#review}

```nero
kind: manual
depends_on: [export]
expected: Each owner marked every account keep or remove
fields:
  - id: removals
    label: Accounts to remove
    kind: number
    required: true
```

## Remove what was marked {#remove}

```nero
kind: manual
risk: medium
depends_on: [review]
expected: Every account marked remove is gone
```

## Keep the evidence {#evidence}

```nero
kind: manual
depends_on: [remove]
final: true
expected: The signed lists for {{QUARTER}} stored for the auditors
```
