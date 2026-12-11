---
id: 0193a5f0-0000-7000-8000-000000000305
title: "ZFS pool nearly full"
revision: 1
variables:
  - id: HOST
    label: Host
    required: true
  - id: POOL
    label: Pool
    required: true
  - id: TARGET_POOL
    label: Pool with free space, to move data to
    required: false
---

# ZFS pool nearly full

Over 90 % a ZFS pool slows down; at 100 % writes fail and virtual machines on it pause or crash.

## Measure the pool {#measure}

```nero
kind: shell
expected: Capacity and fragmentation written down
```

```sh
ssh root@{{HOST}} "zpool list {{POOL}}; zfs list -o name,used,avail -s used -r {{POOL}} | tail -15"
```

## Look at snapshots and holds {#snapshots}

```nero
kind: shell
depends_on: [measure]
expected: The largest snapshots, and any hold that protects them
```

```sh
ssh root@{{HOST}} "zfs list -t snapshot -o name,used -s used -r {{POOL}} | tail -15"
```

## Decide what to free or move {#decide}

```nero
kind: gate
risk: high
depends_on: [snapshots]
expected: The owner agreed what is deleted and what is moved to {{TARGET_POOL}}
```

## Free or move the agreed data {#act}

```nero
kind: manual
risk: high
depends_on: [decide]
expected: Capacity under 80 %
fields:
  - id: freed
    label: Space freed (GB)
    kind: number
    required: true
```

## Resume paused guests {#resume}

```nero
kind: manual
depends_on: [act]
expected: Every guest paused by the full pool resumed and running
```

## Add an alert {#alert}

```nero
kind: manual
depends_on: [resume]
final: true
expected: An alert at 80 % capacity on {{POOL}}
```
