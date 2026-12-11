---
id: 0193a5f0-0000-7000-8000-0000000010a5
title: Contract renewal or termination
revision: 1
variables:
  - id: CONTRACT
    label: Contract
    required: true
  - id: NOTICE_DATE
    label: Last day to give notice
    required: true
---

# Contract renewal or termination

The notice date of a contract is coming. Decide renew, renegotiate or end, in time.

## Use and value {#use}

```nero
kind: manual
expected: Whether the contract is still needed and used
```

## Decide {#decide}

```nero
kind: gate
depends_on: [use]
expected: Renew, renegotiate, or terminate, decided by the owner
```

## Notice {#notice}

```nero
kind: manual
risk: medium
depends_on: [decide]
expected: "Notice sent in the form the contract requires before {{NOTICE_DATE}}"
```

## Record {#record}

```nero
kind: manual
depends_on: [notice]
expected: Outcome and new dates recorded
final: true
```
