---
id: 0193a5f0-0000-7000-8000-00000000104d
title: PostgreSQL minor version update
revision: 1
variables:
  - id: CLUSTER
    label: Cluster
    required: true
---

# PostgreSQL minor version update

A minor release (16.3 to 16.4) only fixes bugs and security issues: same data files, a restart.
Replicas first, then a switchover, then the old primary.

## Release notes {#notes}

```nero
kind: manual
expected: Notes read for steps needed after the update (some fixes ask for a REINDEX)
```

## Replicas {#replicas}

```nero
kind: shell
risk: medium
depends_on: [notes]
expected: Packages updated and each replica restarted, streaming again
```

## Switchover {#switchover}

```nero
kind: manual
risk: high
depends_on: [replicas]
expected: An updated replica is the primary
```

## Old primary {#old}

```nero
kind: shell
risk: medium
depends_on: [switchover]
expected: Updated and back as a replica
```

## Check {#check}

```nero
kind: sql
depends_on: [old]
expected: Every node on the new version
final: true
```

```sql
SELECT version();
```
