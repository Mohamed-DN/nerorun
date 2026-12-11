---
id: 0193a5f0-0000-7000-8000-000000001075
title: Network switch firmware upgrade
revision: 1
variables:
  - id: SWITCH
    label: Switch
    required: true
---

# Network switch firmware upgrade

Upgrades a switch in a window, with the config saved and the old image kept to boot back to.

## Save config {#backup}

```nero
kind: manual
expected: Running config saved off the switch
```

## New image {#image}

```nero
kind: manual
depends_on: [backup]
expected: "Image copied; checksum matches the vendor's"
```

## GO {#go}

```nero
kind: gate
depends_on: [image]
expected: "Window agreed; users of the switch told"
```

## Upgrade and reload {#upgrade}

```nero
kind: manual
risk: high
depends_on: [go]
expected: Switch back on the new version
rollback: Boot the previous image
```

## Check {#check}

```nero
kind: manual
depends_on: [upgrade]
expected: "Ports up as before; no errors on uplinks; spanning tree as before"
final: true
```
