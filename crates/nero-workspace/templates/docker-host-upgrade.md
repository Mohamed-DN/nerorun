---
id: 0193a5f0-0000-7000-8000-000000000303
title: "Docker Compose stack update"
revision: 1
variables:
  - id: HOST
    label: Docker host
    required: true
  - id: STACK_DIR
    label: Folder of the compose file
    required: true
---

# Docker Compose stack update

Pulls new images for a Compose stack and restarts it, keeping the old images for a quick way back.

## Save the current state {#save}

```nero
kind: shell
expected: Running containers and their image digests written down
```

```sh
ssh {{HOST}} "cd {{STACK_DIR}} && docker compose ps && docker compose images"
```

## Back up the volumes {#backup}

```nero
kind: manual
risk: medium
depends_on: [save]
expected: A backup of the stack's data volumes
```

## Pull the new images {#pull}

```nero
kind: shell
depends_on: [save]
expected: New images downloaded, nothing restarted yet
```

```sh
ssh {{HOST}} "cd {{STACK_DIR}} && docker compose pull"
```

## Restart the stack {#up}

```nero
kind: shell
risk: high
depends_on: [backup, pull]
expected: Every container up and healthy
rollback: Pin the old digests in the compose file and run docker compose up -d again
```

```sh
ssh {{HOST}} "cd {{STACK_DIR}} && docker compose up -d && docker compose ps"
```

## Check the service {#check}

```nero
kind: manual
depends_on: [up]
final: true
expected: The service answers, logs show no errors
```
