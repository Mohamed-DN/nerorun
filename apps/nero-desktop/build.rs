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
        "write_record",
        "set_variable",
        "open_point",
        "close_point",
        "start_child",
        "end_child",
        "propose_lessons",
        "open_run_window",
        "open_pane_window",
        "close_pane_window",
        "attach_file",
        "check_files",
        "whoami",
        "library",
        "library_open_file",
        "library_new",
        "library_templates",
        "library_act",
        "library_start",
        "library_open_in_editor",
        "choose_workspace",
        "editor_load",
        "editor_save",
        "editor_save_source",
        "editor_save_part",
        "editor_check_source",
        "editor_preview",
        "library_import",
        "editor_add_image",
    ]);
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(app))
        .expect("failed to run the Tauri build step");
}
