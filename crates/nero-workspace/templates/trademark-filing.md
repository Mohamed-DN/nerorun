---
id: 0193a5f0-0000-7000-8000-0000000010a8
title: Trademark application
revision: 1
variables:
  - id: MARK
    label: Mark
    required: true
---

# Trademark application

Files a trademark after a search, in the right classes and countries.

## Search {#search}

```nero
kind: manual
expected: Clearance search for identical and similar marks
```

## Classes {#classes}

```nero
kind: manual
depends_on: [search]
expected: Goods and services classes chosen
```

## Countries {#countries}

```nero
kind: manual
depends_on: [classes]
expected: Countries or the international route decided
```

## File {#file}

```nero
kind: manual
depends_on: [countries]
expected: "Application filed; number recorded"
fields:
  - id: number
    label: Application number
    kind: text
```

## Watch {#watch}

```nero
kind: manual
depends_on: [file]
expected: Deadlines and oppositions watched
final: true
```
