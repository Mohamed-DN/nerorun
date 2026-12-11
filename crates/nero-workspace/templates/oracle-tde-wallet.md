---
id: 0193a5f0-0000-7000-8000-000000001019
title: Oracle TDE keystore closed or rotated
revision: 1
variables:
  - id: ORACLE_SID
    label: Instance
    required: true
---

# Oracle TDE keystore closed or rotated

With TDE the database cannot read encrypted data while the keystore is closed. Keep a copy of the
keystore before every change: a lost keystore means lost data.

Takes 15-30 minutes. On ORA-28365 or for a planned key rotation. Run by the DBA with security.

## Keystore status {#status}

```nero
kind: sql
expected: "Status OPEN on every instance and PDB; type AUTOLOGIN or PASSWORD"
```

```sql
SELECT inst_id, con_id, wrl_type, status, wallet_type FROM gv$encryption_wallet;
```

## Back up the keystore {#backup}

```nero
kind: sql
depends_on: [status]
expected: A backup of the keystore files stored apart from the database backups
```

```sql
ADMINISTER KEY MANAGEMENT BACKUP KEYSTORE USING 'before_change' FORCE KEYSTORE
  IDENTIFIED BY "&keystore_password";
```

## Open, or rotate the key {#open}

```nero
kind: sql
risk: high
depends_on: [backup]
expected: Keystore open everywhere, or a new master key set
```

```sql
ADMINISTER KEY MANAGEMENT SET KEYSTORE OPEN IDENTIFIED BY "&keystore_password" CONTAINER = ALL;
-- rotation: ADMINISTER KEY MANAGEMENT SET KEY FORCE KEYSTORE IDENTIFIED BY "&pw" WITH BACKUP CONTAINER = ALL;
```

## Copy to the standby {#standby}

```nero
kind: manual
risk: medium
depends_on: [open]
expected: The standby has the same keystore files after a rotation
```

## Check {#check}

```nero
kind: sql
depends_on: [standby]
expected: "Encrypted tablespaces readable; status OPEN"
final: true
```

```sql
SELECT tablespace_name, encrypted FROM dba_tablespaces WHERE encrypted = 'YES';
```
