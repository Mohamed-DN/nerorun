---
id: 0193a5f0-0000-7000-8000-000000000202
title: "Disk almost full"
revision: 1
variables:
  - id: HOST
    label: Server
    required: true
  - id: MOUNT
    label: Filesystem that is filling up
    default: /
---

# Disk almost full

A full disk stops databases, logs and package managers, and can freeze virtual machines whose disks
live on it. Free space first, then find out why it filled up.

## Measure {#measure}

```nero
kind: shell
expected: Used and free space of {{MOUNT}} written down
fields:
  - id: free-before
    label: Free before (GB)
    kind: number
    required: true
```

```sh
ssh {{HOST}} "df -h {{MOUNT}}; df -i {{MOUNT}}"
```

## Find what grew {#find}

```nero
kind: shell
depends_on: [measure]
expected: The largest folders listed
```

```sh
ssh {{HOST}} "sudo du -xh --max-depth=2 {{MOUNT}} 2>/dev/null | sort -h | tail -20"
```

## Free the safe things first {#safe}

```nero
kind: shell
risk: low
depends_on: [find]
expected: Package cache emptied, journal trimmed
```

```sh
ssh {{HOST}} "sudo apt-get clean; sudo journalctl --vacuum-size=200M"
```

## Decide what else to remove {#decide}

```nero
kind: gate
risk: medium
depends_on: [safe]
expected: The owner agreed which old backups, dumps or images can go
```

## Remove what was agreed {#remove}

```nero
kind: manual
risk: high
depends_on: [decide]
expected: Only what was agreed is removed
fields:
  - id: removed
    label: What was removed
    kind: text
    required: true
```

## Check the services {#services}

```nero
kind: shell
depends_on: [remove]
expected: No failed units, no paused virtual machines
fields:
  - id: free-after
    label: Free after (GB)
    kind: number
    required: true
```

```sh
ssh {{HOST}} "df -h {{MOUNT}}; systemctl --failed --no-legend"
```

## Stop it happening again {#prevent}

```nero
kind: manual
depends_on: [services]
final: true
expected: An alert at 80 % and a ticket for the cause (log rotation, retention, a bigger disk)
```
