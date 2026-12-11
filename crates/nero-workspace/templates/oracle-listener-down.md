---
id: 0193a5f0-0000-7000-8000-000000001017
title: Oracle listener or SCAN not answering
revision: 1
variables:
  - id: DB_HOST
    label: Database server
    required: true
  - id: SERVICE
    label: Service the clients use
    required: true
---

# Oracle listener or SCAN not answering

Clients get ORA-12541 (no listener) or ORA-12514 (service unknown). Check the listener, then the
service registration, then the network.

Takes 10-20 minutes. On alert or ORA-12541 / ORA-12514. Run by the DBA on call.

## Listener status {#status}

```nero
kind: shell
expected: "Listener running; the service listed with READY instances"
```

```sh
ssh {{DB_HOST}} "lsnrctl status; lsnrctl services | grep -A3 {{SERVICE}}"
```

## Service registered {#register}

```nero
kind: sql
depends_on: [status]
expected: The service is running in the database and registered
```

```sql
SELECT name, network_name FROM v$active_services;
ALTER SYSTEM REGISTER;
```

## Start what is down {#start}

```nero
kind: shell
risk: medium
depends_on: [register]
expected: Listener or service started (srvctl on RAC)
```

```sh
ssh {{DB_HOST}} "srvctl start listener; srvctl start service -d $DB -s {{SERVICE}}"
```

## Test from a client {#client}

```nero
kind: shell
depends_on: [start]
expected: A client connects through the same connect string
```

```sh
tnsping {{SERVICE}}
sqlplus -L app_user@//{{DB_HOST}}:1521/{{SERVICE}}
```

## Cause {#cause}

```nero
kind: manual
depends_on: [client]
expected: Why it went down written in the ticket
final: true
```
