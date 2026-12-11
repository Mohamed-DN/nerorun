---
id: 0193a5f0-0000-7000-8000-000000000402
title: "Service down: first checks"
revision: 1
variables:
  - id: HOST
    label: Server
    required: true
  - id: UNIT
    label: systemd unit
    required: true
  - id: URL
    label: Health check URL
    required: true
---

# Service down: first checks

The first ten minutes when a monitored service stops answering.

## Confirm it is down {#confirm}

```nero
kind: shell
expected: The health check fails from two places
```

```sh
curl -fsS -m 5 {{URL}} || echo DOWN
```

## Look at the unit {#unit}

```nero
kind: shell
depends_on: [confirm]
expected: State of {{UNIT}} and its last log lines
```

```sh
ssh {{HOST}} "systemctl status {{UNIT}} --no-pager; journalctl -u {{UNIT}} -n 50 --no-pager"
```

## Look at the host {#host}

```nero
kind: shell
depends_on: [confirm]
expected: Disk, memory and load are normal
```

```sh
ssh {{HOST}} "df -h; free -h; uptime; dmesg -T | tail -20"
```

## Restart the service {#restart}

```nero
kind: shell
risk: medium
depends_on: [unit, host]
expected: The unit is active and the health check passes
```

```sh
ssh {{HOST}} "sudo systemctl restart {{UNIT}}" && curl -fsS -m 5 {{URL}}
```

## Escalate or close {#decide}

```nero
kind: manual
depends_on: [restart]
final: true
expected: Closed with the cause written down, or escalated to the major incident runbook
```
