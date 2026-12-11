---
id: 0193a5f0-0000-7000-8000-0000000010a7
title: Data subject access request
revision: 1
variables:
  - id: REQUESTER
    label: Requester
    required: true
  - id: RECEIVED
    label: Date received
    required: true
---

# Data subject access request

A person asks for the personal data held about them. Verify who they are, search everywhere, remove
other people's data, and answer within one month.

Takes within one month. On each request. Run by the privacy team.

## Verify identity {#verify}

```nero
kind: gate
expected: Identity verified without asking for more data than needed
```

## Search {#search}

```nero
kind: manual
depends_on: [verify]
expected: "Every system searched: CRM, email, HR, support, backups as policy says"
```

## Redact {#redact}

```nero
kind: manual
depends_on: [search]
expected: Third-party data and privileged content removed
```

## Legal review {#review}

```nero
kind: gate
depends_on: [redact]
expected: Legal checked exemptions
```

## Answer {#answer}

```nero
kind: manual
depends_on: [review]
expected: "Copy and the required information sent within one month of {{RECEIVED}}"
```

## Log {#log}

```nero
kind: manual
depends_on: [answer]
expected: Request logged with dates
final: true
```
