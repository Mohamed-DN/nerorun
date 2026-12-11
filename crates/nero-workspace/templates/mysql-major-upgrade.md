---
id: 0193a5f0-0000-7000-8000-000000001057
title: MySQL major version upgrade
revision: 1
variables:
  - id: REPLICA
    label: Replica to upgrade first
    required: true
---

# MySQL major version upgrade

From 8.0 to 8.4 LTS, for example. Run the upgrade checker, upgrade a replica first and let it run
for days, then switch over to it.

## Upgrade checker {#checker}

```nero
kind: shell
expected: util.checkForServerUpgrade() reports no errors
```

```sh
mysqlsh root@source -- util checkForServerUpgrade
```

## Upgrade a replica {#replica}

```nero
kind: shell
risk: medium
depends_on: [checker]
expected: The replica runs the new version and replicates
```

## Let it run {#soak}

```nero
kind: manual
depends_on: [replica]
expected: Several days with reads on the upgraded replica without errors
```

## GO for the switch {#go}

```nero
kind: gate
risk: high
depends_on: [soak]
expected: Window agreed
```

## Switch over {#switch}

```nero
kind: manual
risk: high
depends_on: [go]
expected: "Applications on the upgraded server; old source becomes a replica, then is upgraded"
rollback: Switch back to the old source while it still replicates
final: true
```
