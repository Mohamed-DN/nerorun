---
id: 0193a5f0-0000-7000-8000-000000001037
title: Oracle Enterprise Manager agent down
revision: 1
variables:
  - id: AGENT_HOST
    label: Server
    required: true
---

# Oracle Enterprise Manager agent down

A target shows as unreachable in Enterprise Manager because its agent stopped. While it is down,
nothing on that host is monitored.

## Status {#status}

```nero
kind: shell
expected: Agent status and last upload
```

```sh
ssh {{AGENT_HOST}} "$AGENT_HOME/bin/emctl status agent"
```

## Start {#start}

```nero
kind: shell
depends_on: [status]
expected: Agent up
```

```sh
ssh {{AGENT_HOST}} "$AGENT_HOME/bin/emctl start agent"
```

## Upload {#upload}

```nero
kind: shell
depends_on: [start]
expected: "Upload succeeds; targets green in the console"
```

```sh
ssh {{AGENT_HOST}} "$AGENT_HOME/bin/emctl upload agent"
```

## Cause {#cause}

```nero
kind: manual
depends_on: [upload]
expected: "Why it stopped: disk full, certificate, a reboot without autostart"
final: true
```
