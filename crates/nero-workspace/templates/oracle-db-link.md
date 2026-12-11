---
id: 0193a5f0-0000-7000-8000-000000001018
title: Oracle database link created or changed
revision: 1
variables:
  - id: SOURCE_DB
    label: Database that gets the link
    required: true
  - id: TARGET_SERVICE
    label: Service the link points to
    required: true
  - id: LINK_USER
    label: User on the target
    required: true
---

# Oracle database link created or changed

A database link gives one database access to another: treat it like a password. Use a dedicated user
with only the grants it needs, and check who can use the link.

## Why it is needed {#need}

```nero
kind: manual
expected: The need, the owner and the objects used are written in the ticket
```

## Least privilege on the target {#target-user}

```nero
kind: sql
depends_on: [need]
expected: LINK_USER has CREATE SESSION and only the grants on the objects needed
```

```sql
GRANT CREATE SESSION TO {{LINK_USER}};
GRANT SELECT ON app.orders TO {{LINK_USER}};
```

## Create the link {#create}

```nero
kind: sql
risk: medium
depends_on: [target-user]
expected: Private link in the owning schema (not PUBLIC)
rollback: "DROP DATABASE LINK <name>"
```

```sql
CREATE DATABASE LINK target_link CONNECT TO {{LINK_USER}} IDENTIFIED BY "&password"
  USING '{{TARGET_SERVICE}}';
```

## Test {#test}

```nero
kind: sql
depends_on: [create]
expected: A query through the link returns rows
```

```sql
SELECT * FROM dual@target_link;
```

## Record {#record}

```nero
kind: manual
depends_on: [test]
expected: The link is in the inventory with its owner and review date
final: true
```
