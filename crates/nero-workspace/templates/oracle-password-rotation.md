---
id: 0193a5f0-0000-7000-8000-00000000101c
title: Oracle application password rotation
revision: 1
variables:
  - id: USERNAME
    label: Application user
    required: true
---

# Oracle application password rotation

Rotating an application account without an outage: the application gets the new password first where
possible, and failed logins are watched so a forgotten server is found quickly.

Takes 30 minutes. On a schedule or after a leak. Run by the DBA with the application team.

## Where it is used {#where}

```nero
kind: manual
expected: "Every server, pool and job using {{USERNAME}} listed"
```

## New password in the vault {#vault}

```nero
kind: manual
depends_on: [where]
expected: The new password created and stored in the secrets vault, never typed in a ticket
```

## Change it {#change}

```nero
kind: sql
risk: high
depends_on: [vault]
expected: Password changed
```

```sql
ALTER USER {{USERNAME}} IDENTIFIED BY "&new_password";
```

## Applications updated {#apps}

```nero
kind: manual
risk: medium
depends_on: [change]
expected: Every user of the account restarted or reloaded with the new password
```

## Watch failed logins {#failures}

```nero
kind: sql
depends_on: [apps]
expected: "No failed logins for {{USERNAME}} in the next hour"
final: true
```

```sql
SELECT os_username, userhost, event_timestamp FROM unified_audit_trail
WHERE dbusername = '{{USERNAME}}' AND return_code = 1017 AND event_timestamp > SYSTIMESTAMP - INTERVAL '1' HOUR;
```
