---
id: 0193a5f0-0000-7000-8000-000000000701
title: "Leaver: remove access"
revision: 1
variables:
  - id: PERSON
    label: Person leaving
    required: true
  - id: LAST_DAY
    label: Last working day
    required: true
---

# Leaver: remove access

Removes every access of someone who leaves, on their last day, and hands over what they owned.

## Hand over what they own {#handover}

```nero
kind: manual
expected: Repositories, runbooks, on-call shifts and open tickets of {{PERSON}} have a new owner
```

## Disable the main account {#disable}

```nero
kind: manual
risk: high
depends_on: [handover]
expected: Directory account disabled at the end of {{LAST_DAY}}, sessions revoked
```

## Remove the other accesses {#accesses}

```nero
kind: group
depends_on: [disable]
```

### SSH keys {#ssh}

```nero
kind: manual
expected: Their keys removed from every server and bastion
```

### Cloud and SaaS {#cloud}

```nero
kind: manual
expected: Cloud consoles, code hosting, chat and ticketing accounts removed
```

### Shared secrets {#secrets}

```nero
kind: manual
risk: medium
expected: Shared passwords and tokens they knew are rotated
```

## Return the equipment {#equipment}

```nero
kind: manual
depends_on: [disable]
expected: Laptop, tokens and badges returned and wiped
```

## Confirm {#confirm}

```nero
kind: manual
depends_on: [accesses, equipment]
final: true
expected: The manager confirms nothing is left
```
