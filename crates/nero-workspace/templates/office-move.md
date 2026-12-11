---
id: 0193a5f0-0000-7000-8000-0000000010be
title: Office move
revision: 1
variables:
  - id: SITE
    label: New site
    required: true
---

# Office move

Moves a team to a new office with network, desks and access ready before day one.

## Plan {#plan}

```nero
kind: manual
expected: Date, seating, network and access plan
```

## Network {#network}

```nero
kind: manual
depends_on: [plan]
expected: Network and Wi-Fi tested
```

## Badges {#access}

```nero
kind: manual
depends_on: [network]
expected: Badges for everyone
```

## Move {#move}

```nero
kind: manual
depends_on: [access]
expected: Equipment moved and set up
```

## Check {#check}

```nero
kind: manual
depends_on: [move]
expected: Everyone working on day one
final: true
```
