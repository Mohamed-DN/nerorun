---
id: 0193a5f0-0000-7000-8000-000000000602
title: "File backup restore test"
revision: 1
variables:
  - id: SOURCE
    label: What is backed up
    required: true
  - id: SCRATCH
    label: Folder to restore into
    default: /tmp/restore-test
---

# File backup restore test

A backup that was never restored is a hope. Restore a sample, compare it, and write down the time.

## Pick the files {#pick}

```nero
kind: manual
expected: Five files chosen from different folders of {{SOURCE}}, with their checksums
```

## Restore them {#restore}

```nero
kind: manual
depends_on: [pick]
expected: The files restored into {{SCRATCH}}
fields:
  - id: minutes
    label: Minutes to restore
    kind: number
    required: true
```

## Compare {#compare}

```nero
kind: shell
depends_on: [restore]
expected: Every checksum matches
```

```sh
sha256sum {{SCRATCH}}/*
```

## Record the result {#record}

```nero
kind: manual
depends_on: [compare]
final: true
expected: Result and time written in the backup register
fields:
  - id: result
    label: Result
    kind: choice
    required: true
    choices: [All files restored, Some files missing, Failed]
```
