---
id: 0193a5f0-0000-7000-8000-0000000010a1
title: Printer not working
revision: 1
variables:
  - id: PRINTER
    label: Printer
    required: true
---

# Printer not working

The classic. Check the simple things in order before calling the vendor.

## Basics {#basics}

```nero
kind: manual
expected: Power, paper, toner, jams and error on the screen checked
```

## Network {#network}

```nero
kind: shell
depends_on: [basics]
expected: The printer answers on the network
```

```sh
ping -c 3 {{PRINTER}}
```

## Queue {#queue}

```nero
kind: manual
depends_on: [network]
expected: Stuck jobs cleared from the print server queue
```

## Driver {#driver}

```nero
kind: manual
depends_on: [queue]
expected: "The right driver on the user's computer"
```

## Vendor {#vendor}

```nero
kind: manual
depends_on: [driver]
expected: If still broken, the vendor called with the error code
final: true
```
