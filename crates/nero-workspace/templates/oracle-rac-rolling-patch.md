---
id: 0193a5f0-0000-7000-8000-00000000101f
title: Oracle RAC rolling patch
revision: 1
variables:
  - id: DB_NAME
    label: Database (srvctl name)
    required: true
  - id: PATCH_ID
    label: Patch number
    required: true
---

# Oracle RAC rolling patch

Patches a RAC one node at a time so the database stays open. Services move away from each node
before it is patched; check the patch is rolling-installable first.

Takes 2-6 hours. Every quarter. Run by the DBA in a change window.

## Rolling installable {#rolling}

```nero
kind: manual
expected: "The patch README says rolling; conflicts checked on every node"
```

## Services before {#services}

```nero
kind: shell
depends_on: [rolling]
expected: Services and their nodes written down
```

```sh
srvctl status service -d {{DB_NAME}}
```

## Patch each node in turn {#node}

```nero
kind: group
depends_on: [services]
```

### Drain the node {#drain}

```nero
kind: shell
risk: medium
expected: "Services relocated from the node; sessions drained"
```

```sh
srvctl relocate service -d {{DB_NAME}} -s app -oldinst <inst> -newinst <other> -drain_timeout 300
```

### Patch the node with opatchauto {#patch}

```nero
kind: shell
risk: high
depends_on: [drain]
expected: "opatchauto finished on the node; stack back up"
```

```sh
sudo $GRID_HOME/OPatch/opatchauto apply /stage/{{PATCH_ID}}
```

### Services back {#back}

```nero
kind: shell
depends_on: [patch]
expected: "Instances up; services back where they were"
```

```sh
srvctl status database -d {{DB_NAME}} -v
```

## Datapatch once {#datapatch}

```nero
kind: shell
risk: medium
depends_on: [node]
expected: datapatch run once, from one node, after the last node
```

```sh
$ORACLE_HOME/OPatch/datapatch -verbose
```

## Verify {#verify}

```nero
kind: sql
depends_on: [datapatch]
expected: "Registry shows the patch SUCCESS on all; services as before"
final: true
```

```sql
SELECT patch_id, status FROM dba_registry_sqlpatch ORDER BY action_time DESC;
```
