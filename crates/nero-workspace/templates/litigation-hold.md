---
id: 0193a5f0-0000-7000-8000-0000000010a2
title: Litigation hold
revision: 1
variables:
  - id: MATTER
    label: Matter
    required: true
---

# Litigation hold

Stops the deletion of anything that may be evidence once a dispute is expected. Missing a custodian
or a data source is the most common failure; track every acknowledgement.

Takes 1-3 days. When litigation is reasonably anticipated. Run by the legal team with IT.

## Trigger {#trigger}

```nero
kind: manual
expected: The date litigation became reasonably anticipated, and why
```

## Custodians {#custodians}

```nero
kind: manual
depends_on: [trigger]
expected: People and systems holding relevant information listed
```

## Hold notice {#notice}

```nero
kind: manual
depends_on: [custodians]
expected: "Notice written in plain language: what to keep, what not to delete, whom to ask"
```

## Send and track {#send}

```nero
kind: manual
depends_on: [notice]
expected: "Notice sent; each acknowledgement recorded"
fields:
  - id: acknowledged
    label: Acknowledged / sent
    kind: text
    required: true
```

## Suspend deletion {#it}

```nero
kind: manual
risk: high
depends_on: [send]
expected: "IT suspended automatic deletion for the custodians' mail, files and chat"
```

## Reminders {#remind}

```nero
kind: manual
depends_on: [it]
expected: Reminders scheduled every quarter
```

## Release {#release}

```nero
kind: gate
depends_on: [remind]
expected: Hold released only when the matter ends, in writing
final: true
```
