---
id: 0193a5f0-0000-7000-8000-0000000010a9
title: Board resolution
revision: 1
variables:
  - id: RESOLUTION
    label: Resolution
    required: true
---

# Board resolution

A decision of the board recorded properly: notice, quorum, vote and minutes.

## Draft {#draft}

```nero
kind: manual
expected: Resolution drafted with its supporting papers
```

## Notice {#notice}

```nero
kind: manual
depends_on: [draft]
expected: Directors given notice as the articles require
```

## Meeting or written resolution {#meeting}

```nero
kind: manual
depends_on: [notice]
expected: "Quorum present; vote recorded"
```

## Minutes {#minutes}

```nero
kind: manual
depends_on: [meeting]
expected: "Minutes signed and filed; registry filing done if needed"
final: true
```
