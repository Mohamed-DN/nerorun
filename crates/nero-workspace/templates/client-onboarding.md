---
id: 0193a5f0-0000-7000-8000-0000000010ac
title: New client engagement start
revision: 1
variables:
  - id: CLIENT
    label: Client
    required: true
---

# New client engagement start

A new engagement started with the scope, people and ways of working agreed, so nobody discovers in
week six that they expected something else.

## Statement of work {#sow}

```nero
kind: gate
expected: Scope, deliverables, fees and acceptance signed
```

## Teams {#team}

```nero
kind: manual
depends_on: [sow]
expected: "Both sides' team members and decision makers named"
```

## Access {#access}

```nero
kind: manual
depends_on: [team]
expected: Access to systems and data the work needs, and nothing more
```

## Kickoff {#kickoff}

```nero
kind: manual
depends_on: [access]
expected: "Kickoff held; plan and communication rhythm agreed"
```

## Risks {#risks}

```nero
kind: manual
depends_on: [kickoff]
expected: First risks and assumptions logged
final: true
```
