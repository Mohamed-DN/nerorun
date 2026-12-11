---
id: 0193a5f0-0000-7000-8000-00000000108e
title: Penetration test
revision: 1
variables:
  - id: TESTER
    label: Testing company
    required: true
---

# Penetration test

An authorised test by an outside team. Scope, dates and contacts in writing before anyone starts.

Takes weeks. Yearly or before a big launch. Run by security with an external tester.

## Scope and rules {#scope}

```nero
kind: manual
expected: Targets, excluded systems, dates, source addresses and emergency contacts signed
```

## GO {#go}

```nero
kind: gate
depends_on: [scope]
expected: The owners of every system in scope agreed
```

## Test {#test}

```nero
kind: manual
depends_on: [go]
expected: Test done in the window
```

## Report {#report}

```nero
kind: manual
depends_on: [test]
expected: "Report received; findings rated"
fields:
  - id: critical
    label: Critical findings
    kind: number
```

## Fix {#fix}

```nero
kind: manual
depends_on: [report]
expected: Each finding has an owner and a date
```

## Retest {#retest}

```nero
kind: manual
depends_on: [fix]
expected: Critical and high findings retested as fixed
final: true
```
