---
id: 0193a5f0-0000-7000-8000-0000000010b2
title: Access recertification campaign
revision: 1
variables:
  - id: SYSTEM
    label: System
    required: true
---

# Access recertification campaign

Managers confirm who should keep access to each important system. Access not confirmed is removed.

Takes 2-4 weeks. Twice a year. Run by compliance with system owners.

## Extract {#extract}

```nero
kind: manual
expected: "List of accounts and rights of {{SYSTEM}}"
```

## Review {#review}

```nero
kind: manual
depends_on: [extract]
expected: Each manager confirmed or revoked each line
```

## Remove {#remove}

```nero
kind: manual
risk: medium
depends_on: [review]
expected: Revoked access removed
```

## Evidence {#evidence}

```nero
kind: manual
depends_on: [remove]
expected: Extract, decisions and removals kept for the auditors
final: true
```
