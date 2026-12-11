---
id: 0193a5f0-0000-7000-8000-000000001047
title: PostgreSQL role and access change
revision: 1
variables:
  - id: ROLE
    label: Role
    required: true
  - id: DATABASE
    label: Database
    required: true
---

# PostgreSQL role and access change

Roles for people log in and inherit group roles; group roles own the grants. Default privileges make
new tables readable without new grants each time.

## Approved {#approve}

```nero
kind: gate
expected: The data owner approved the access
```

## Create the role {#create}

```nero
kind: sql
risk: medium
depends_on: [approve]
expected: "Login role created with a password expiry; member of the right group role"
rollback: "DROP ROLE {{ROLE}}"
```

```sql
CREATE ROLE {{ROLE}} LOGIN PASSWORD '&temp' VALID UNTIL '2027-01-01' IN ROLE app_read;
```

## Default privileges {#defaults}

```nero
kind: sql
depends_on: [create]
expected: New tables in the schema readable by the group role
```

```sql
ALTER DEFAULT PRIVILEGES FOR ROLE app_owner IN SCHEMA app GRANT SELECT ON TABLES TO app_read;
```

## pg_hba entry {#hba}

```nero
kind: shell
risk: medium
depends_on: [defaults]
expected: "pg_hba allows the role only from the expected network with scram-sha-256; reloaded"
```

```sh
sudo -u postgres psql -c "SELECT pg_reload_conf();"
```

## Check {#check}

```nero
kind: sql
depends_on: [hba]
expected: The role can do what was asked and no more
final: true
```

```sql
SELECT r.rolname, m.rolname member_of FROM pg_auth_members a JOIN pg_roles r ON r.oid = a.member
JOIN pg_roles m ON m.oid = a.roleid WHERE r.rolname = '{{ROLE}}';
```
