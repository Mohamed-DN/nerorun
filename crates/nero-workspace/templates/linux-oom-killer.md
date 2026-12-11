---
id: 0193a5f0-0000-7000-8000-000000001061
title: Linux process killed by the OOM killer
revision: 1
variables:
  - id: HOST
    label: Server
    required: true
---

# Linux process killed by the OOM killer

The kernel ran out of memory and killed a process. Find which one, what used the memory, and set a
limit so the next time it is not the database that dies.

## Find the kill {#find}

```nero
kind: shell
expected: The killed process and the time
fields:
  - id: killed
    label: Process killed
    kind: text
    required: true
```

```sh
ssh {{HOST}} "journalctl -k | grep -iE 'out of memory|oom-kill' | tail -10"
```

## Who used the memory {#who}

```nero
kind: shell
depends_on: [find]
expected: The largest processes now, and in the OOM report
```

```sh
ssh {{HOST}} "ps aux --sort=-rss | head -10"
```

## Restart what died {#restart}

```nero
kind: shell
risk: medium
depends_on: [who]
expected: The killed service running again
```

```sh
ssh {{HOST}} "sudo systemctl restart <service>; systemctl status <service> --no-pager"
```

## Limit the culprit {#limit}

```nero
kind: manual
risk: medium
depends_on: [restart]
expected: A memory limit (systemd MemoryMax, container limit) on the process that grew, or more memory
```

## Watch {#watch}

```nero
kind: manual
depends_on: [limit]
expected: No new OOM in a week
final: true
```
