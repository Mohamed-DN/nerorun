---
id: 0193a5f0-0000-7000-8000-00000000106e
title: NAS share or volume almost full
revision: 1
variables:
  - id: SHARE
    label: Share or volume
    required: true
---

# NAS share or volume almost full

A file share is almost full. Find the big and old files and agree with the owners what goes, before
buying space.

## Measure {#measure}

```nero
kind: manual
expected: "Used and free space; quota if any"
fields:
  - id: pct
    label: Used (%)
    kind: number
    required: true
```

## Largest folders {#largest}

```nero
kind: shell
depends_on: [measure]
expected: The 20 largest folders and their owners
```

```sh
du -h --max-depth=2 /mnt/{{SHARE}} | sort -h | tail -20
```

## Owners agree {#owners}

```nero
kind: gate
depends_on: [largest]
expected: Owners agreed what to archive or delete
```

## Clean {#clean}

```nero
kind: manual
risk: medium
depends_on: [owners]
expected: Agreed files archived or deleted
```

## Grow if still needed {#grow}

```nero
kind: manual
depends_on: [clean]
expected: Volume or quota grown
final: true
```
