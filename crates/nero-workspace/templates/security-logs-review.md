---
id: 0193a5f0-0000-7000-8000-00000000108d
title: Security log review
revision: 1
---

# Security log review

A regular look at what the alerts do not cover: admin sign-ins, new privileged accounts, failed
logins in bulk, unusual countries.

Takes 1 hour. Weekly. Run by the security analyst.

## Admin sign-ins {#admin}

```nero
kind: manual
expected: Privileged sign-ins checked against the expected people and places
```

## New privileged accounts {#new}

```nero
kind: manual
depends_on: [admin]
expected: Every new admin or service account has a ticket
```

## Failed logins {#failed}

```nero
kind: manual
depends_on: [new]
expected: Spikes of failed logins explained
```

## MFA changes {#mfa}

```nero
kind: manual
depends_on: [failed]
expected: MFA resets and new methods explained
```

## Record {#record}

```nero
kind: manual
depends_on: [mfa]
expected: Findings with tickets
final: true
```
