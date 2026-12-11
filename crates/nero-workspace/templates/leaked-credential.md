---
id: 0193a5f0-0000-7000-8000-000000000403
title: "Leaked secret: revoke and rotate"
revision: 1
variables:
  - id: SECRET_NAME
    label: Which secret leaked
    required: true
    hint: The name in the vault, never the value
---

# Leaked secret: revoke and rotate

A password, token or key was pasted somewhere public, committed to a repository or sent to the
wrong person. Revoke first, ask questions after.

## Record what leaked and where {#record}

```nero
kind: manual
risk: high
expected: What, where, when and who found it, written without the secret itself
fields:
  - id: where
    label: Where it appeared
    kind: text
    required: true
```

## Revoke the secret {#revoke}

```nero
kind: manual
risk: high
depends_on: [record]
expected: "{{SECRET_NAME}} no longer works"
```

## Issue a new secret {#issue}

```nero
kind: manual
risk: medium
depends_on: [revoke]
expected: A new secret in the vault, nowhere else
```

## Update everything that used it {#update}

```nero
kind: manual
risk: medium
depends_on: [issue]
expected: Every service that used the old secret works with the new one
```

## Look for misuse {#audit}

```nero
kind: manual
depends_on: [revoke]
expected: Access logs from the leak to the revocation checked
fields:
  - id: misuse
    label: Misuse found
    kind: choice
    required: true
    choices: [None, Suspected, Confirmed]
```

## Remove the copy {#remove}

```nero
kind: manual
depends_on: [update, audit]
final: true
expected: The copy removed where possible (history rewritten, message deleted), people told
```
