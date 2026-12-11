---
id: 0193a5f0-0000-7000-8000-000000001020
title: Oracle upgrade with AutoUpgrade
revision: 1
variables:
  - id: DB_HOST
    label: Database server
    required: true
  - id: ORACLE_SID
    label: Instance
    required: true
  - id: TARGET_HOME
    label: New Oracle home
    required: true
---

# Oracle upgrade with AutoUpgrade

Upgrades a database to a new release with AutoUpgrade: analyze first, fix what it finds, then deploy
with a guaranteed restore point so it can be undone.

Takes a day of preparation, 1-3 hours of window. Per database. Run by the DBA.

## AutoUpgrade config {#config}

```nero
kind: shell
expected: Config file with source home, target home, SID, and restoration=yes
```

```sh
cat > upg.cfg <<'EOF'
global.autoupg_log_dir=/u01/autoupgrade
upg1.sid={{ORACLE_SID}}
upg1.source_home=/u01/app/oracle/product/19/dbhome_1
upg1.target_home={{TARGET_HOME}}
upg1.restoration=yes
EOF
```

## Analyze {#analyze}

```nero
kind: shell
depends_on: [config]
expected: Analyze mode report with no blocking error
```

```sh
java -jar autoupgrade.jar -config upg.cfg -mode analyze
```

## Fix what it found {#fixups}

```nero
kind: shell
risk: medium
depends_on: [analyze]
expected: "Fixups run; manual items done"
```

```sh
java -jar autoupgrade.jar -config upg.cfg -mode fixups
```

## Test the upgrade on a copy {#test}

```nero
kind: manual
depends_on: [fixups]
expected: "Upgrade rehearsed on a clone; duration and application tests recorded"
fields:
  - id: duration
    label: Duration on the copy (minutes)
    kind: number
```

## GO for the window {#go}

```nero
kind: gate
risk: high
depends_on: [test]
expected: "Change approved; application stopped; backup recent"
```

## Deploy {#deploy}

```nero
kind: shell
risk: high
depends_on: [go]
expected: "AutoUpgrade finished; database open on the new release"
rollback: "java -jar autoupgrade.jar -config upg.cfg -restore -jobs <job> (flashback to the restore point)"
```

```sh
java -jar autoupgrade.jar -config upg.cfg -mode deploy
```

## After {#after}

```nero
kind: manual
depends_on: [deploy]
expected: Statistics gathered, COMPATIBLE left as is until the application is proven, restore point dropped later
final: true
```
