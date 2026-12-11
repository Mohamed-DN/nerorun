---
id: 0193a5f0-0000-7000-8000-000000001062
title: Linux service does not start
revision: 1
variables:
  - id: HOST
    label: Server
    required: true
  - id: UNIT
    label: systemd unit
    required: true
---

# Linux service does not start

systemctl start fails. Read the unit's own log first; most causes are a config error, a port in use,
a permission or a full disk.

## Status and log {#status}

```nero
kind: shell
expected: The error message found
fields:
  - id: error
    label: Error
    kind: text
    required: true
```

```sh
ssh {{HOST}} "systemctl status {{UNIT}} --no-pager; journalctl -u {{UNIT}} -n 50 --no-pager"
```

## Config test {#config}

```nero
kind: shell
depends_on: [status]
expected: "The program's own config test passes (nginx -t, sshd -t, named-checkconf...)"
```

## Port and disk {#ports}

```nero
kind: shell
depends_on: [config]
expected: "Port free; disk and inodes not full"
```

```sh
ssh {{HOST}} "ss -ltnp; df -h; df -i"
```

## Fix {#fix}

```nero
kind: manual
risk: medium
depends_on: [ports]
expected: Cause fixed
```

## Start {#start}

```nero
kind: shell
depends_on: [fix]
expected: Unit active (running), enabled at boot
final: true
```

```sh
ssh {{HOST}} "sudo systemctl start {{UNIT}} && systemctl is-active {{UNIT}} && systemctl is-enabled {{UNIT}}"
```
