---
id: 0193a5f0-0000-7000-8000-000000001048
title: PostgreSQL security review
revision: 1
variables:
  - id: PGHOST
    label: Server
    required: true
---

# PostgreSQL security review

Who are the superusers, what pg_hba lets in, whether connections are encrypted and passwords hashed
with SCRAM. Each finding gets an owner.

Takes 1-2 hours. Twice a year. Run by the DBA with security.

## Superusers and powerful roles {#superusers}

```nero
kind: sql
expected: Superusers and roles with CREATEROLE, REPLICATION or BYPASSRLS listed with an owner
```

```sql
SELECT rolname, rolsuper, rolcreaterole, rolreplication, rolbypassrls, rolvaliduntil
FROM pg_roles WHERE rolsuper OR rolcreaterole OR rolreplication OR rolbypassrls;
```

## pg_hba rules {#hba}

```nero
kind: sql
depends_on: [superusers]
expected: "No trust or md5 rules; no 0.0.0.0/0"
```

```sql
SELECT type, database, user_name, address, auth_method FROM pg_hba_file_rules;
```

## Password hashing {#passwords}

```nero
kind: sql
depends_on: [hba]
expected: "password_encryption = scram-sha-256; no md5 hashes left"
```

```sql
SHOW password_encryption;
SELECT rolname FROM pg_authid WHERE rolpassword LIKE 'md5%';
```

## Encrypted connections {#tls}

```nero
kind: sql
depends_on: [passwords]
expected: "ssl on; clients connect with TLS"
```

```sql
SHOW ssl;
SELECT ssl, COUNT(*) FROM pg_stat_ssl JOIN pg_stat_activity USING (pid) GROUP BY ssl;
```

## PUBLIC schema rights {#public}

```nero
kind: sql
depends_on: [tls]
expected: PUBLIC cannot create in the public schema
```

```sql
REVOKE CREATE ON SCHEMA public FROM PUBLIC;
```

## Findings {#findings}

```nero
kind: manual
depends_on: [public]
expected: Each finding with an owner and a date
fields:
  - id: findings
    label: Findings
    kind: text
final: true
```
