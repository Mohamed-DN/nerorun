# ADR 0005 — Built-in mesh plus optional network on-ramps

- Status: accepted as direction (2026-12-09); implementation after M1
- Details: [networking-draft.md](../networking-draft.md)

## Decision

The application-level mesh (iroh, membership log, QR pairing with short authentication string) is the
default and needs no VPN, ports or domain. Users with their own VM can add on-ramps that only change
how packets travel: **own domain** (own relay with automatic TLS and own discovery records),
**existing VPN** (Tailscale/Headscale/NetBird/WireGuard/ZeroTier addresses as direct paths),
**LAN only / air-gapped** (plus signed USB bundles), and the **mailbox**. The best available path is
chosen automatically.

## Why not a VPN as the main model

No admin rights or kernel drivers, works on phones, and access follows workspace membership:
revoking a device cuts it off from that workspace only.
