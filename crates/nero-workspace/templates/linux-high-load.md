---
id: 0193a5f0-0000-7000-8000-000000001060
title: Linux server with high load
revision: 1
variables:
  - id: HOST
    label: Server
    required: true
---

# Linux server with high load

The load average is high. Find out whether it is CPU, disk I/O or memory before restarting anything:
the answer decides who fixes it.

Takes 10-20 minutes. On alert. Run by the sysadmin on call.

## Overview {#overview}

```nero
kind: shell
expected: Load, CPU split (user, system, iowait), memory and swap written down
fields:
  - id: kind
    label: Main pressure
    kind: choice
    required: true
    choices: [CPU, Disk I/O, Memory and swap, Not clear]
```

```sh
ssh {{HOST}} "uptime; vmstat 1 5; free -h"
```

## Top processes {#processes}

```nero
kind: shell
depends_on: [overview]
expected: The processes using the most CPU or memory
```

```sh
ssh {{HOST}} "ps aux --sort=-%cpu | head -10; ps aux --sort=-%mem | head -10"
```

## Disk I/O {#io}

```nero
kind: shell
depends_on: [processes]
expected: Busy disks and the processes behind them
```

```sh
ssh {{HOST}} "iostat -xz 1 3; sudo iotop -b -o -n 3 | head -20"
```

## Act {#act}

```nero
kind: gate
depends_on: [io]
expected: "Agreed with the service owner: wait, restart the service, move a job, or add resources"
```

## Check {#check}

```nero
kind: shell
depends_on: [act]
expected: Load back to its usual level
final: true
```

```sh
ssh {{HOST}} "uptime"
```
