---
id: 0193a5f0-0000-7000-8000-00000000108b
title: "Ransomware: the first hour"
revision: 1
---

# Ransomware: the first hour

Files are being encrypted. Contain first: isolate, keep evidence, protect the backups. Do not switch
machines off and do not pay or talk to the attackers without the crisis team.

Takes the first hour. On suspicion. Run by the incident commander with security.

## Declare {#declare}

```nero
kind: manual
expected: "A major security incident declared; crisis team called"
```

## Isolate {#isolate}

```nero
kind: manual
risk: high
depends_on: [declare]
expected: Affected machines cut from the network (not switched off)
```

## Protect the backups {#backups}

```nero
kind: manual
risk: high
depends_on: [isolate]
expected: Backup servers and repositories isolated and checked for tampering
```

## Scope {#scope}

```nero
kind: manual
depends_on: [backups]
expected: Patient zero, affected systems and the variant identified
```

## Accounts {#accounts}

```nero
kind: manual
risk: high
depends_on: [scope]
expected: "Privileged passwords reset; suspect accounts disabled"
```

## Notify {#notify}

```nero
kind: gate
risk: high
depends_on: [accounts]
expected: Legal decided on notifications to authorities, insurers and customers
```

## Recovery plan {#recover}

```nero
kind: manual
depends_on: [notify]
expected: Restore from clean backups planned, in order of business priority
final: true
```
