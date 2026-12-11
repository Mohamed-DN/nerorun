---
id: 0193a5f0-0000-7000-8000-000000001097
title: Hypercare after go-live
revision: 1
---

# Hypercare after go-live

Extra support right after go-live: daily check-ins, fast fixes, then a clean handover to normal
support.

Takes 2-4 weeks. After go-live. Run by the project team.

## Daily check-in {#daily}

```nero
kind: manual
expected: Issues of the day reviewed and assigned
```

## Metrics {#metrics}

```nero
kind: manual
depends_on: [daily]
expected: Adoption, errors and ticket volume watched
```

## Exit criteria {#exit}

```nero
kind: gate
depends_on: [metrics]
expected: "Ticket volume normal; no critical issue open"
```

## Handover {#handover}

```nero
kind: manual
depends_on: [exit]
expected: "Support team owns the system; documents handed over"
final: true
```
