---
id: 0193a5f0-0000-7000-8000-00000000107f
title: Cloud access key rotation
revision: 1
variables:
  - id: KEY_OWNER
    label: User or service account
    required: true
---

# Cloud access key rotation

Replaces a cloud access key: create the new one, move every user to it, watch the old one's last
use, then delete it.

## Where it is used {#usage}

```nero
kind: manual
expected: Every system using the key listed
```

## New key {#create}

```nero
kind: manual
risk: medium
depends_on: [usage]
expected: New key created and stored in the vault
```

## Move users {#move}

```nero
kind: manual
risk: medium
depends_on: [create]
expected: Every system uses the new key
```

## Old key unused {#quiet}

```nero
kind: manual
depends_on: [move]
expected: "The old key's last-used date is before the move"
```

## Delete the old key {#delete}

```nero
kind: manual
risk: high
depends_on: [quiet]
expected: Old key disabled, then deleted after a week
final: true
```
