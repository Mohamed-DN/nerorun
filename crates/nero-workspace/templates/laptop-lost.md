---
id: 0193a5f0-0000-7000-8000-00000000109f
title: Laptop or phone lost or stolen
revision: 1
variables:
  - id: PERSON
    label: Owner
    required: true
---

# Laptop or phone lost or stolen

A device with company data is gone. Lock and wipe it remotely, revoke its sessions, and check it was
encrypted.

Takes 30 minutes. On report. Run by the service desk with security.

## Report {#report}

```nero
kind: manual
expected: When, where, and a police report number if stolen
```

## Lock and wipe {#lock}

```nero
kind: manual
risk: high
depends_on: [report]
expected: Remote lock, then wipe, sent through device management
```

## Sessions {#sessions}

```nero
kind: manual
risk: high
depends_on: [lock]
expected: "Passwords changed; tokens and sessions revoked"
```

## Encrypted {#encrypted}

```nero
kind: manual
depends_on: [sessions]
expected: "Device was encrypted; if not, security and privacy told"
```

## Replace {#replace}

```nero
kind: manual
depends_on: [encrypted]
expected: A replacement device prepared
final: true
```
