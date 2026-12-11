---
id: 0193a5f0-0000-7000-8000-00000000101b
title: Oracle audit evidence for an auditor
revision: 1
variables:
  - id: ORACLE_SID
    label: Instance
    required: true
  - id: PERIOD
    label: Period asked (e.g. 2026-Q3)
    required: true
---

# Oracle audit evidence for an auditor

Auditors ask who has power over the data and whether it is recorded. Answer from the database
itself, with the queries attached, so the answer can be checked again.

Takes 1-2 hours. On an audit request. Run by the DBA with compliance.

## Unified audit policies {#policies}

```nero
kind: sql
expected: "Enabled policies listed: logons, privileged actions, schema changes"
```

```sql
SELECT policy_name, enabled_option, entity_name FROM audit_unified_enabled_policies;
```

## Privileged users {#privileged}

```nero
kind: sql
depends_on: [policies]
expected: Users with DBA, SYSDBA or ANY privileges listed with their owners
```

```sql
SELECT grantee, granted_role FROM dba_role_privs WHERE granted_role IN ('DBA','DATAPUMP_EXP_FULL_DATABASE');
SELECT * FROM v$pwfile_users;
SELECT grantee, privilege FROM dba_sys_privs WHERE privilege LIKE '%ANY%' AND grantee NOT IN
  (SELECT username FROM dba_users WHERE oracle_maintained = 'Y');
```

## Audit trail for the period {#trail}

```nero
kind: sql
depends_on: [privileged]
expected: "Counts of logons, failed logons and privileged actions in {{PERIOD}}"
```

```sql
SELECT action_name, return_code, COUNT(*) FROM unified_audit_trail
WHERE event_timestamp >= TIMESTAMP '&from' AND event_timestamp < TIMESTAMP '&to'
GROUP BY action_name, return_code ORDER BY 3 DESC;
```

## Retention and protection {#retention}

```nero
kind: manual
depends_on: [trail]
expected: How long the trail is kept, and who can purge it, written down
```

## Hand over {#pack}

```nero
kind: manual
depends_on: [retention]
expected: Queries and results attached to this run, exported as the evidence pack
fields:
  - id: sent-to
    label: Sent to
    kind: text
    required: true
final: true
```
