# Networking: how devices and your own VM reach each other (DRAFT)

Date: 2026-12-09. Complements [deployment-modes-draft.md](deployment-modes-draft.md).

## Principle: the mesh is built in, everything else is an optional "on-ramp"

NERORUN devices already form a private mesh: every device has an ed25519 key (its iroh endpoint id),
the signed membership log says which keys belong to the workspace, and iroh dials **by key, not by
IP**, punching through NAT and falling back to a relay. The user never configures a VPN to get this.

On top of that mesh, users with their own VM can add **on-ramps**. They change *how packets travel*,
never the protocol, the data or the security model. They can be combined, and the app picks the best
path automatically (direct LAN → direct internet → own relay → public relay → mailbox).

| On-ramp | Who it is for | What it adds | Setup |
|---|---|---|---|
| **0. Built-in mesh** (default) | Everyone | Encrypted p2p between paired devices, NAT traversal, no ports, no domain | Scan a QR code |
| **1. Own domain** | Users with a VM and a domain, e.g. `nero.example.com` | Own iroh relay on 443 with automatic TLS (ACME); own discovery records (pkarr/DNS) so devices never depend on public infrastructure; works from corporate networks that only allow HTTPS; later a web UI at `https://nero.example.com` | `nerod init --domain nero.example.com` prints the two DNS records to create; certificates are automatic |
| **2. Existing VPN** (Tailscale, Headscale, NetBird, WireGuard, ZeroTier) | Users who already run one | Devices find each other on VPN addresses with no relay at all; the VM stays invisible from the internet | `nerod` advertises its VPN address as a direct address; nothing else to configure |
| **3. LAN only / air-gapped** | Offices, labs, regulated environments | Sync never leaves the local network; signed USB bundles cross air gaps | Toggle "LAN only" in the workspace policy |
| **4. Mailbox** | No always-on node | Serverless continuity through storage you already have | See deployment modes |

## Why not "join a VPN" as the main model

A VPN joins whole machines to a network; NERORUN only needs specific processes of specific devices to
talk. Doing it at the application layer (iroh) means: no admin rights, no kernel driver, no network
reconfiguration, works on phones without a VPN slot, and access follows the workspace membership
(revoke a device → it is cut off from that workspace only). Users who already have a VPN still benefit
through on-ramp 2.

## Pairing (all modes)

1. Existing device shows a QR code: endpoint ticket + one-time secret (+ domain if on-ramp 1).
2. New device scans it and connects over iroh.
3. Both screens show the same short authentication string (a few words); the user confirms.
4. The existing device signs a device certificate into the membership log; allowlists update
   (endpoint hook, own relay).

## Own-domain details (on-ramp 1)

- `nerod` embeds the iroh relay and an ACME client; ports 80/443.
- Relay accepts only endpoint ids in the membership log (`iroh-relay` 1.0 allowlist).
- Discovery: signed pkarr records served by the VM (self-hosted iroh-dns-server) under the user's
  domain, so the whole path is self-hosted.
- The web UI (later) is served by the same process, only for workspaces that granted the VM a read key.

## Status

Design only. Implementation follows milestone M1 (runbook core), see
[superpowers/plans](superpowers/plans).
