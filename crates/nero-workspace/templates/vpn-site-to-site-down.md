---
id: 0193a5f0-0000-7000-8000-000000001074
title: Site-to-site VPN down
revision: 1
variables:
  - id: PEER
    label: Remote peer
    required: true
---

# Site-to-site VPN down

The tunnel to another site is down. Check phase 1, then phase 2, then the internet link on each
side; call the other side early.

Takes 15-45 minutes. On alert. Run by the network engineer on call.

## Tunnel status {#status}

```nero
kind: manual
expected: Phase 1 and phase 2 state on both ends
```

## Internet link {#link}

```nero
kind: shell
depends_on: [status]
expected: "The peer's public address answers"
```

```sh
ping -c 5 {{PEER}}
```

## Logs {#logs}

```nero
kind: manual
depends_on: [link]
expected: "The IKE error found: proposal mismatch, expired certificate, changed address, pre-shared key"
fields:
  - id: error
    label: Error
    kind: text
```

## Talk to the other side {#other-side}

```nero
kind: manual
depends_on: [logs]
expected: "The other site's engineer checked their end"
```

## Fix {#fix}

```nero
kind: manual
risk: medium
depends_on: [other-side]
expected: "Cause fixed; tunnel up"
```

## Traffic {#traffic}

```nero
kind: manual
depends_on: [fix]
expected: Applications across the tunnel work
final: true
```
