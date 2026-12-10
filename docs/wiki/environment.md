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
