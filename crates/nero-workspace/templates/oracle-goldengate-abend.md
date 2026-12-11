---
id: 0193a5f0-0000-7000-8000-000000001024
title: Oracle GoldenGate process abended
revision: 1
variables:
  - id: GG_HOST
    label: GoldenGate server
    required: true
  - id: PROCESS
    label: Process name
    required: true
---

# Oracle GoldenGate process abended

An Extract or Replicat stopped with ABENDED. Read the report file before restarting: restarting a
Replicat over a data error repeats the error, or worse, skips data.

Takes 15-60 minutes. On alert. Run by the DBA on call.

## Status and lag {#info}

```nero
kind: shell
expected: Which processes are ABENDED, with their lag and checkpoint
```

```sh
ssh {{GG_HOST}} "echo 'info all' | ./ggsci"
```

## Read the report {#report}

```nero
kind: shell
depends_on: [info]
expected: The error found in the report file and ggserr.log
fields:
  - id: error
    label: OGG error
    kind: text
    required: true
```

```sh
ssh {{GG_HOST}} "tail -100 dirrpt/{{PROCESS}}.rpt; tail -50 ggserr.log"
```

## Cause {#cause}

```nero
kind: manual
depends_on: [report]
expected: "Cause found: missing archive log, a data conflict, a DDL not replicated, space"
```

## Fix {#fix}

```nero
kind: manual
risk: high
depends_on: [cause]
expected: "Fix agreed with the data owner; no skipped transaction without their approval"
```

## Restart {#start}

```nero
kind: shell
risk: medium
depends_on: [fix]
expected: "Process RUNNING; lag going down"
```

```sh
ssh {{GG_HOST}} "echo 'start {{PROCESS}}' | ./ggsci; sleep 30; echo 'lag {{PROCESS}}' | ./ggsci"
```

## Compare the data {#compare}

```nero
kind: manual
depends_on: [start]
expected: Row counts or Veridata on the tables involved match
final: true
```
