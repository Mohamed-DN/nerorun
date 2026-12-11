---
id: 0193a5f0-0000-7000-8000-000000000502
title: "Database schema change with rollback"
revision: 1
variables:
  - id: SCHEMA
    label: Schema
    required: true
  - id: CHANGE_TICKET
    label: Change ticket
    required: true
    hint: From the change calendar
---

# Database schema change with rollback

A schema change applied in a window, with its rollback tested before it is needed.

## Test the change and its rollback {#rehearse}

```nero
kind: manual
expected: Change and rollback both ran on a copy of production, times written down
fields:
  - id: minutes
    label: Minutes the change took on the copy
    kind: number
    required: true
```

## Back up the schema {#backup}

```nero
kind: shell
risk: medium
depends_on: [rehearse]
expected: A dump of {{SCHEMA}} with its size
```

```sh
pg_dump --schema={{SCHEMA}} --format=custom --file={{SCHEMA}}-{{CHANGE_TICKET}}.dump appdb
```

## GO / NO-GO {#go}

```nero
kind: gate
risk: high
depends_on: [backup]
expected: Backup done, window open, application owner present
```

## Apply the change {#apply}

```nero
kind: sql
risk: high
exclusive: true
depends_on: [go]
expected: The statement completes without error
rollback: Run the rollback script tested in the rehearsal
```

```sql
-- the change for {{CHANGE_TICKET}} goes here
ALTER TABLE {{SCHEMA}}.example ADD COLUMN note text;
```

## Check the application {#verify}

```nero
kind: manual
depends_on: [apply]
final: true
expected: The application reads and writes the changed tables
```
