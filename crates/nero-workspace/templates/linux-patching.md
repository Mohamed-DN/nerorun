---
id: 0193a5f0-0000-7000-8000-000000000201
title: "Linux server patching"
revision: 1
variables:
  - id: HOST
    label: Server to patch
    required: true
  - id: SERVICE
    label: Main service on the server
    required: true
    hint: The systemd unit that must be running after the reboot
---

# Linux server patching

Monthly operating system updates for one server, with a reboot. For a fleet, run one copy of this
runbook per server, or start with the least important ones.

## Check the server before {#before}

```nero
kind: shell
expected: Uptime, free disk and running services written down
```

```sh
ssh {{HOST}} "uptime; df -h /; systemctl --failed --no-legend"
```

## Take a snapshot or backup {#snapshot}

```nero
kind: manual
risk: medium
depends_on: [before]
expected: A snapshot of the virtual machine, or a recent backup, that can bring the server back
fields:
  - id: snapshot
    label: Snapshot name
    kind: text
    required: true
```

## Drain the server {#drain}

```nero
kind: manual
risk: medium
depends_on: [snapshot]
expected: No traffic reaches the server (load balancer, cluster or DNS)
```

## Install the updates {#update}

```nero
kind: shell
risk: medium
depends_on: [drain]
expected: Updates installed with no errors
rollback: Revert to the snapshot
```

```sh
ssh {{HOST}} "sudo apt-get update && sudo apt-get -y full-upgrade"
```

## Reboot {#reboot}

```nero
kind: shell
risk: high
exclusive: true
depends_on: [update]
expected: The server is back within 10 minutes
rollback: Revert to the snapshot
```

```sh
ssh {{HOST}} "sudo systemctl reboot"
```

## Check the server after {#after}

```nero
kind: shell
depends_on: [reboot]
expected: New kernel running, {{SERVICE}} active, no failed units
```

```sh
ssh {{HOST}} "uname -r; systemctl is-active {{SERVICE}}; systemctl --failed --no-legend"
```

## Put the server back in service {#undrain}

```nero
kind: manual
depends_on: [after]
final: true
expected: Traffic reaches the server again, error rate normal
```
