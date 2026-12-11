---
id: 0193a5f0-0000-7000-8000-000000001014
title: Oracle Data Guard standby build
revision: 1
variables:
  - id: PRIMARY
    label: Primary (DB_UNIQUE_NAME)
    required: true
  - id: STANDBY
    label: Standby (DB_UNIQUE_NAME)
    required: true
  - id: STBY_HOST
    label: Standby server
    required: true
---

# Oracle Data Guard standby build

A new physical standby made from the primary over the network, then put under the broker. The
primary must be in force logging and archivelog mode.

Takes 2-8 hours. Once per database. Run by the DBA.

## Prepare the primary {#primary}

```nero
kind: sql
expected: Archivelog, force logging, flashback on, standby redo logs (one more group than online logs per thread)
```

```sql
ALTER DATABASE FORCE LOGGING;
ALTER DATABASE FLASHBACK ON;
ALTER DATABASE ADD STANDBY LOGFILE THREAD 1 SIZE 2G;
```

## Network {#net}

```nero
kind: shell
depends_on: [primary]
expected: tnsnames entries both sides, static listener entry on the standby, password file copied
```

```sh
scp $ORACLE_HOME/dbs/orapw{{PRIMARY}} {{STBY_HOST}}:$ORACLE_HOME/dbs/orapw{{STANDBY}}
```

## Duplicate for standby {#duplicate}

```nero
kind: shell
risk: medium
depends_on: [net]
expected: Standby created and mounted
```

```sh
rman target sys@{{PRIMARY}} auxiliary sys@{{STANDBY}} <<'EOF'
DUPLICATE TARGET DATABASE FOR STANDBY FROM ACTIVE DATABASE DORECOVER NOFILENAMECHECK;
EOF
```

## Add to the broker {#broker}

```nero
kind: shell
depends_on: [duplicate]
expected: Configuration enabled, status SUCCESS
```

```sh
dgmgrl sys@{{PRIMARY}} <<'EOF'
CREATE CONFIGURATION dg AS PRIMARY DATABASE IS {{PRIMARY}} CONNECT IDENTIFIER IS {{PRIMARY}};
ADD DATABASE {{STANDBY}} AS CONNECT IDENTIFIER IS {{STANDBY}};
ENABLE CONFIGURATION;
EOF
```

## Validate {#validate}

```nero
kind: shell
depends_on: [broker]
expected: "Apply lag seconds; \"Ready for Switchover: Yes\""
```

```sh
dgmgrl / "validate database {{STANDBY}}"
```

## Backups and monitoring {#backups}

```nero
kind: manual
depends_on: [validate]
expected: "Archive deletion policy set to APPLIED ON ALL STANDBY; the standby in monitoring"
final: true
```
