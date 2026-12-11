---
id: 0193a5f0-0000-7000-8000-000000001015
title: Oracle RAC database stop and start
revision: 1
variables:
  - id: DB_NAME
    label: Database (srvctl name)
    required: true
---

# Oracle RAC database stop and start

Stops and starts a RAC database cleanly with srvctl, never with sqlplus on one node, so the cluster
knows the state of every instance and service.

Takes 15-30 minutes. For maintenance. Run by the DBA.

## State before {#before}

```nero
kind: shell
expected: Instances, services and their nodes written down
```

```sh
srvctl status database -d {{DB_NAME}} -v
srvctl status service -d {{DB_NAME}}
```

## Drain the services {#drain}

```nero
kind: shell
risk: medium
depends_on: [before]
expected: "Services stopped with a drain timeout; sessions moved or finished"
```

```sh
srvctl stop service -d {{DB_NAME}} -drain_timeout 300 -stopoption IMMEDIATE
```

## Stop the database {#stop}

```nero
kind: shell
risk: medium
depends_on: [drain]
expected: All instances down
```

```sh
srvctl stop database -d {{DB_NAME}} -o immediate
```

## The maintenance {#work}

```nero
kind: manual
depends_on: [stop]
expected: The maintenance done
```

## Start {#start}

```nero
kind: shell
depends_on: [work]
expected: "All instances open; services on their preferred nodes"
```

```sh
srvctl start database -d {{DB_NAME}}
srvctl status service -d {{DB_NAME}}
```

## Compare with before {#check}

```nero
kind: manual
depends_on: [start]
expected: "Same instances and services as before; no errors in the alert logs"
final: true
```
