# Environment

- Rust 1.100, edition 2024, MSVC on Windows (`rust-toolchain.toml`).
- Windows paths over 260 characters break the MSVC linker: build with a short target dir,
  `CARGO_TARGET_DIR=C:/nrt`. Git worktrees under deep folders fail for the same reason.
- No Python and no Node on the main development machine: tools are Rust, PowerShell or shell.
- Checks CI runs, in order: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`,
  `cargo test --workspace --locked`, `cargo deny check`. Linux CI needs the webkit packages for Tauri.
- Crypto crates are optimized in dev builds (`Cargo.toml` profile); without it the sync simulation takes minutes.
- Cockpit UI preview in a plain browser: `.claude/launch.json` config `cockpit-ui` (demo data, port 8765).
- Commits use the repo identity Mohamed-DN and carry no co-author line.

## Proxmox lab (owner's node)
- SSH: `ssh -i ~/.ssh/nerorun_proxmox root@<node>` (dedicated key, comment `nerorun-claude-20261210`;
  revoke by deleting that line from `/root/.ssh/authorized_keys`).
- Containers 260 `nerorun-a` and 261 `nerorun-b` (Debian 12, unprivileged, created for this project,
  safe to delete); shared folder `/var/lib/nerorun-mailbox` mounted at `/mailbox`.
- `pct exec` has no `/usr/local/bin` in PATH: pass `env PATH=/usr/local/bin:/usr/bin:/bin`.
- Building turso_core in release needs more than 2 GB: give the build container 6 GB.
- The desktop crate needs `libwebkit2gtk-4.1-dev libxdo-dev libssl-dev librsvg2-dev
  libayatana-appindicator3-dev` to build tests on Linux.
- Two-device test: `scripts/lab-sync-test.sh` steps b0, a1, b1, a2, b2, check, run in each container
  with `MAILBOX=/mailbox/box SHARE=/mailbox/share HOME=/root` (the script sets
  `NERO_KEY_STORE=file`: containers have no Secret Service). 2026-12-10 at 89b3faf: 4 sealed `.age`
  files, no step name readable in the folder, both devices at 7 identical verified events.
- `.cargo/config.toml` sets `NERO_KEY_STORE=file`: tests and `cargo run` never write to the real
  credential store. Installed binaries default to the credential store.
