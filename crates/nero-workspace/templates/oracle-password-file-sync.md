---
id: 0193a5f0-0000-7000-8000-000000001030
title: Oracle password file synchronised (RAC and Data Guard)
revision: 1
variables:
  - id: PRIMARY
    label: Primary (DB_UNIQUE_NAME)
    required: true
  - id: STANDBY_HOST
    label: Standby server
    required: true
---

# Oracle password file synchronised (RAC and Data Guard)

After changing SYS or SYSDG passwords the standby must get the new password file, or redo transport
fails with ORA-01017.

## Where the file lives {#where}

```nero
kind: shell
expected: "Password file location (ASM or $ORACLE_HOME/dbs)"
```

```sh
srvctl config database -d {{PRIMARY}} | grep -i password
```

## Copy to the standby {#copy}

```nero
kind: shell
risk: medium
depends_on: [where]
expected: File copied to every standby (from ASM with asmcmd pwcopy)
```

```sh
asmcmd pwcopy +DATA/{{PRIMARY}}/PASSWORD/pwd.xxx /tmp/orapw
scp /tmp/orapw {{STANDBY_HOST}}:/tmp/
```

## Transport works {#check}

```nero
kind: shell
depends_on: [copy]
expected: "No ORA-01017 on the destination; lag back to seconds"
```

```sh
dgmgrl / "show configuration"
```

## Remove the copy {#clean}

```nero
kind: shell
depends_on: [check]
expected: "/tmp copies deleted on both servers"
final: true
```
