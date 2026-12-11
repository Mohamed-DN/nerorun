---
id: 0193a5f0-0000-7000-8000-00000000101a
title: Oracle database user created or changed
revision: 1
variables:
  - id: USERNAME
    label: User
    required: true
  - id: REQUEST
    label: Request ticket
    required: true
---

# Oracle database user created or changed

A new account, a role change or a locked user. Accounts are personal or owned by an application, get
roles rather than direct grants, and have a profile with password rules.

## Request approved {#approve}

```nero
kind: gate
expected: "The data owner approved the access in {{REQUEST}}"
```

## Create or change {#create}

```nero
kind: sql
risk: medium
depends_on: [approve]
expected: User with the right profile, default tablespace, quota and roles
rollback: "DROP USER {{USERNAME}} (new user) or revoke what was granted"
```

```sql
CREATE USER {{USERNAME}} IDENTIFIED BY "&temp_password" PASSWORD EXPIRE
  DEFAULT TABLESPACE users QUOTA 0 ON users PROFILE app_users;
GRANT CREATE SESSION, app_read_role TO {{USERNAME}};
```

## Unlock if that was the request {#unlock}

```nero
kind: sql
depends_on: [create]
expected: "Account OPEN; the cause of the lock found (failed logins from an application with an old password)"
```

```sql
SELECT username, account_status, lock_date, profile FROM dba_users WHERE username = '{{USERNAME}}';
ALTER USER {{USERNAME}} ACCOUNT UNLOCK;
```

## Check the grants {#check}

```nero
kind: sql
depends_on: [unlock]
expected: Only the requested roles and privileges
```

```sql
SELECT granted_role FROM dba_role_privs WHERE grantee = '{{USERNAME}}';
SELECT privilege FROM dba_sys_privs WHERE grantee = '{{USERNAME}}';
```

## Tell the requester {#tell}

```nero
kind: manual
depends_on: [check]
expected: The temporary password sent through the agreed channel, never in the ticket
final: true
```
