fn main() {
    // Only the app's own commands exist; each gets an `allow-<name>` permission that the
    // capability in `capabilities/default.json` grants to the main window.
    let app = tauri_build::AppManifest::new().commands(&[
        "open_workspace",
        "list_runs",
        "cockpit",
        "start_run",
        "act",
        "invite",
        "export_pack",
        "whoami",
    ]);
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(app))
        .expect("failed to run the Tauri build step");
}
