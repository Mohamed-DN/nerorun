---
id: 0193a5f0-0000-7000-8000-00000000109c
title: User password reset
revision: 1
variables:
  - id: USER
    label: User
    required: true
---

# User password reset

Resets a user's password after proving it is really them. A reset is a favourite trick of attackers:
never skip the identity check.

## Verify identity {#verify}

```nero
kind: gate
risk: high
expected: Identity verified by the agreed method (call back on the registered number, manager confirmation)
```

## Reset {#reset}

```nero
kind: manual
risk: medium
depends_on: [verify]
expected: Temporary password set, change required at next login
```

## Deliver {#deliver}

```nero
kind: manual
depends_on: [reset]
expected: Temporary password given through a separate channel
```

## Confirm {#confirm}

```nero
kind: manual
depends_on: [deliver]
expected: The user logged in and changed it
final: true
```
