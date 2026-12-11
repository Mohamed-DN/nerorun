---
id: 0193a5f0-0000-7000-8000-000000001071
title: DNS record change
revision: 1
variables:
  - id: NAME
    label: Record name
    required: true
  - id: NEW_VALUE
    label: New value
    required: true
---

# DNS record change

Changes a DNS record with a way back. Lower the TTL a day before so a mistake does not stick in
caches.

## Current value and TTL {#current}

```nero
kind: shell
expected: Current record and TTL written down
fields:
  - id: old
    label: Old value
    kind: text
    required: true
```

```sh
dig +noall +answer {{NAME}}
```

## Lower the TTL {#ttl}

```nero
kind: manual
depends_on: [current]
expected: TTL lowered to 300 a day before the change
```

## Change {#change}

```nero
kind: manual
risk: medium
depends_on: [ttl]
expected: "Record set to {{NEW_VALUE}}"
rollback: Set the record back to the old value
```

## Check from outside {#check}

```nero
kind: shell
depends_on: [change]
expected: Every authoritative server and a public resolver return the new value
```

```sh
dig +short {{NAME}} @1.1.1.1
for ns in $(dig +short NS example.test); do dig +short {{NAME}} @$ns; done
```

## TTL back {#ttl-back}

```nero
kind: manual
depends_on: [check]
expected: TTL raised again after a day
final: true
```
