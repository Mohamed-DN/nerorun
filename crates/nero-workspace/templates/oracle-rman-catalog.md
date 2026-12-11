---
id: 0193a5f0-0000-7000-8000-00000000102e
title: Oracle RMAN recovery catalog maintenance
revision: 1
variables:
  - id: CATALOG
    label: Catalog connect string
    required: true
---

# Oracle RMAN recovery catalog maintenance

The recovery catalog keeps the backup history beyond the control file. Register new databases,
resync, and upgrade it with the RMAN client.

## Register {#register}

```nero
kind: shell
expected: Every database registered in the catalog
```

```sh
rman target / catalog {{CATALOG}} <<< "REGISTER DATABASE;"
```

## Resync {#resync}

```nero
kind: shell
depends_on: [register]
expected: "Resync done; last resync time recent"
```

```sh
rman target / catalog {{CATALOG}} <<< "RESYNC CATALOG;"
```

## Upgrade when the client is newer {#upgrade}

```nero
kind: shell
risk: medium
depends_on: [resync]
expected: UPGRADE CATALOG run twice as RMAN asks
```

```sh
rman catalog {{CATALOG}} <<< "UPGRADE CATALOG; UPGRADE CATALOG;"
```

## Back up the catalog {#backup}

```nero
kind: manual
depends_on: [upgrade]
expected: The catalog database is itself backed up
final: true
```
