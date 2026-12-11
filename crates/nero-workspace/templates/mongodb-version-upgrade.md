---
id: 0193a5f0-0000-7000-8000-00000000105d
title: MongoDB version upgrade
revision: 1
variables:
  - id: MONGO_HOST
    label: Primary
    required: true
---

# MongoDB version upgrade

Upgrades a replica set one member at a time, secondaries first, then steps the primary down. The
feature compatibility version is raised only when everything works.

## Current versions {#fcv}

```nero
kind: shell
expected: Version and featureCompatibilityVersion written down
```

```sh
mongosh --host {{MONGO_HOST}} --eval "db.adminCommand({getParameter:1, featureCompatibilityVersion:1})"
```

## Upgrade the secondaries {#secondaries}

```nero
kind: manual
risk: medium
depends_on: [fcv]
expected: Each secondary upgraded and back to SECONDARY before the next
```

## Step down the primary {#stepdown}

```nero
kind: shell
risk: medium
depends_on: [secondaries]
expected: "A secondary elected; old primary upgraded"
```

```sh
mongosh --host {{MONGO_HOST}} --eval "rs.stepDown()"
```

## Let it run {#soak}

```nero
kind: manual
depends_on: [stepdown]
expected: Days without problems
```

## Raise the FCV {#fcv-raise}

```nero
kind: shell
risk: high
depends_on: [soak]
expected: featureCompatibilityVersion set to the new version
final: true
```

```sh
mongosh --host {{MONGO_HOST}} --eval "db.adminCommand({setFeatureCompatibilityVersion: '8.0', confirm: true})"
```
