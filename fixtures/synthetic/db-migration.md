---
id: 0193a5f0-0000-7000-8000-000000000001
title: Synthetic database migration (demo)
revision: 1
---

# Synthetic database migration (demo)

Synthetic runbook: no real systems, hosts or data. This paragraph, the table, the list and the
image below are documentation: NERORUN keeps them exactly as written.

| Window | Owner |
|---|---|
| Saturday 22:00-23:00 | the demo team |

- Read the whole runbook before the window.
- Keep the chat channel open.

![diagram](diagram.png)

```text
an example block in the introduction is documentation, not a command
```

## Announce change freeze {#freeze}

```nero
kind: manual
risk: low
expected: Freeze notice acknowledged by the team
```

Send the notice to the team channel.

## Take full backup of source database {#backup}

```nero
kind: shell
risk: medium
depends_on: [freeze]
expected: backup.dump exists and its checksum is recorded
rollback: Nothing to roll back
```

```sh
pg_dump --format=custom --file=backup.dump demo_source
```

<details><summary>Why custom format</summary>It can be restored table by table.</details>

## GO / NO-GO for migration {#go-migrate}

```nero
kind: gate
risk: high
depends_on: [backup]
expected: Backup verified, window still open
```

### Things to check before deciding

A heading without `{#id}` is documentation inside the step above.

## Apply schema migration {#migrate}

```nero
kind: sql
risk: high
exclusive: true
depends_on: [go-migrate]
expected: Command completes without error
rollback: ALTER TABLE demo_orders DROP COLUMN archived;
```

```sql
ALTER TABLE demo_orders ADD COLUMN archived boolean NOT NULL DEFAULT false;
```

## Verify row counts match {#verify}

```nero
kind: sql
risk: medium
agent: true
depends_on: [migrate]
expected: Count equals pre-migration count
```

```sql
SELECT count(*) FROM demo_orders;
```

## Lift change freeze {#unfreeze}

```nero
kind: manual
risk: low
depends_on: [verify]
```
