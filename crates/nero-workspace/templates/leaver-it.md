---
id: 0193a5f0-0000-7000-8000-00000000109e
title: "Leaver: IT offboarding"
revision: 1
variables:
  - id: PERSON
    label: Leaver
    required: true
  - id: LAST_DAY
    label: Last day
    required: true
---

# Leaver: IT offboarding

On the last day: access off at the agreed time, data handed over, devices back.

## Disable access {#disable}

```nero
kind: manual
risk: high
expected: "Account disabled at the agreed time; sessions revoked"
```

## Mail and files {#mail}

```nero
kind: manual
depends_on: [disable]
expected: "Mailbox forwarded or shared to the manager; files moved"
```

## Devices {#devices}

```nero
kind: manual
depends_on: [mail]
expected: Laptop, phone and badges returned
```

## Licences {#licences}

```nero
kind: manual
depends_on: [devices]
expected: Licences freed
```

## Delete later {#delete}

```nero
kind: manual
depends_on: [licences]
expected: Account deleted after the retention period
final: true
```
