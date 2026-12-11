//! NERORUN desktop: the run cockpit as a Tauri 2 app over the Rust core.
//!
//! The commands here are thin: they call [`session::Session`], which calls `nero-workspace`.
//! All rules live in the engine; the interface (in `ui/`) only shows what [`view`] returns.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod editor;
mod library;
mod session;
mod view;
mod windows;

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use editor::EditorView;
use library::LibraryItem;
use session::{Identity, RunSummary, Session};
use tauri::State;
use view::CockpitView;

/// The folder being worked in, and the open session on it if opening succeeded.
struct AppState {
    root: Mutex<PathBuf>,
    session: Mutex<Option<Arc<Session>>>,
}

impl AppState {
    fn current(&self) -> Result<Arc<Session>, String> {
        self.session
            .lock()
            .map_err(|_| "Internal error: state is locked.".to_owned())?
            .clone()
            .ok_or_else(|| "No workspace is open. Open a folder first.".to_owned())
    }
}

fn device_home() -> Result<PathBuf, String> {
    // `default_home` honours `$NERO_HOME` first, then the user's data directory.
    nero_workspace::identity::default_home().map_err(|e| session::explain(&e))
}

/// Opens `path` (or the folder given on the command line, or the current one) as the workspace.
#[tauri::command]
async fn open_workspace(
    state: State<'_, AppState>,
    path: Option<String>,
) -> Result<Identity, String> {
    let root = match path.as_deref().map(str::trim).filter(|p| !p.is_empty()) {
        Some(p) => PathBuf::from(p.trim_matches('"')),
        None => state.root.lock().map_err(|_| "Internal error.")?.clone(),
    };
    if !root.is_dir() {
        return Err(format!("{} is not a folder.", root.display()));
    }
    let session = Arc::new(Session::open(&root, &device_home()?).await?);
    let identity = session.whoami();
    *state.root.lock().map_err(|_| "Internal error.")? = root;
    *state.session.lock().map_err(|_| "Internal error.")? = Some(session);
    Ok(identity)
}

#[tauri::command]
async fn list_runs(state: State<'_, AppState>) -> Result<Vec<RunSummary>, String> {
    state.current()?.list_runs().await
}

#[tauri::command]
async fn cockpit(state: State<'_, AppState>, run: String) -> Result<CockpitView, String> {
    state.current()?.cockpit(&run).await
}

#[tauri::command]
async fn start_run(
    state: State<'_, AppState>,
    runbook_path: String,
) -> Result<CockpitView, String> {
    state.current()?.start_run(&runbook_path).await
}

#[tauri::command]
async fn act(
    state: State<'_, AppState>,
    run: String,
    action: String,
    step: Option<String>,
    note: Option<String>,
    rationale: Option<String>,
    values: Option<std::collections::BTreeMap<String, String>>,
) -> Result<CockpitView, String> {
    state
        .current()?
        .act(
            &run,
            &action,
            step.as_deref(),
            note.as_deref(),
            rationale.as_deref(),
            values.unwrap_or_default(),
        )
        .await
}

#[tauri::command]
async fn invite(
    state: State<'_, AppState>,
    run: String,
    device: String,
    agent: bool,
) -> Result<CockpitView, String> {
    state.current()?.invite(&run, &device, agent).await
}

#[tauri::command]
async fn set_variable(
    state: State<'_, AppState>,
    run: String,
    name: String,
    value: String,
) -> Result<CockpitView, String> {
    state.current()?.set_variable(&run, &name, &value).await
}

#[tauri::command]
async fn open_point(
    state: State<'_, AppState>,
    run: String,
    text: String,
    step: Option<String>,
) -> Result<CockpitView, String> {
    state.current()?.open_point(&run, &text, step).await
}

#[tauri::command]
async fn close_point(
    state: State<'_, AppState>,
    run: String,
    number: u32,
    note: String,
) -> Result<CockpitView, String> {
    state.current()?.close_point(&run, number, &note).await
}

/// Opens a run in a window of its own (a linked runbook's child run, next to its parent), or
/// brings that window forward when it is already open.
#[tauri::command]
async fn open_run_window(
    app: tauri::AppHandle,
    run: String,
    parent: Option<String>,
) -> Result<(), String> {
    open_window(
        &app,
        windows::run_window(&run, parent.as_deref())?,
        (1200.0, 800.0),
    )
}

/// Opens one pane of a run (steps, history or step) in a window of its own, for a second
/// monitor, or brings it forward when it is already open.
#[tauri::command]
async fn open_pane_window(app: tauri::AppHandle, run: String, pane: String) -> Result<(), String> {
    open_window(&app, windows::pane_window(&run, &pane)?, (520.0, 820.0))
}

/// Closes a pane's window, when the pane is brought back into the main window.
#[tauri::command]
async fn close_pane_window(app: tauri::AppHandle, run: String, pane: String) -> Result<(), String> {
    use tauri::Manager;
    let plan = windows::pane_window(&run, &pane)?;
    match app.get_webview_window(&plan.label) {
        Some(w) => w.close().map_err(|e| e.to_string()),
        None => Ok(()),
    }
}

fn open_window(
    app: &tauri::AppHandle,
    plan: windows::Plan,
    size: (f64, f64),
) -> Result<(), String> {
    use tauri::Manager;
    if let Some(window) = app.get_webview_window(&plan.label) {
        return window.set_focus().map_err(|e| e.to_string());
    }
    tauri::WebviewWindowBuilder::new(app, plan.label, tauri::WebviewUrl::App(plan.url.into()))
        .title(plan.title)
        .inner_size(size.0, size.1)
        .min_inner_size(360.0, 420.0)
        .build()
        .map(|_| ())
        .map_err(|e| format!("Cannot open the window: {e}"))
}

/// Writes a run's deviations and step notes into a draft revision of its runbook.
#[tauri::command]
async fn propose_lessons(state: State<'_, AppState>, run: String) -> Result<LibraryItem, String> {
    state.current()?.propose_lessons(&run).await
}

#[tauri::command]
async fn start_child(
    state: State<'_, AppState>,
    run: String,
    step: String,
) -> Result<CockpitView, String> {
    state.current()?.start_child(&run, &step).await
}

#[tauri::command]
async fn end_child(
    state: State<'_, AppState>,
    run: String,
    step: String,
) -> Result<CockpitView, String> {
    state.current()?.end_child(&run, &step).await
}

#[tauri::command]
async fn write_record(state: State<'_, AppState>, run: String) -> Result<String, String> {
    state.current()?.write_record(&run).await
}

#[tauri::command]
async fn export_pack(state: State<'_, AppState>, run: String) -> Result<String, String> {
    state.current()?.export_pack(&run).await
}

// ---- library ----------------------------------------------------------------------------
// The Open and Save dialogs are opened here, in Rust: the window itself gets no file-system or
// dialog permission, only the path the person picked comes back.

/// A file dialog owned by the main window: it opens in front of it and keeps it waiting, so it
/// cannot end up hidden behind the cockpit while the cockpit waits for it.
fn file_dialog(app: &tauri::AppHandle) -> tauri_plugin_dialog::FileDialogBuilder<tauri::Wry> {
    use tauri::Manager;
    use tauri_plugin_dialog::DialogExt;
    let dialog = app.dialog().file();
    match app.get_webview_window("main") {
        Some(window) => dialog.set_parent(&window),
        None => dialog,
    }
}

fn runbook_dialog(
    app: &tauri::AppHandle,
    root: &std::path::Path,
) -> tauri_plugin_dialog::FileDialogBuilder<tauri::Wry> {
    file_dialog(app).set_directory(root).add_filter(
        "Runbook (Markdown or YAML)",
        &["md", "markdown", "yaml", "yml"],
    )
}

fn picked(path: Option<tauri_plugin_dialog::FilePath>) -> Result<Option<PathBuf>, String> {
    path.map(|p| p.into_path().map_err(|e| e.to_string()))
        .transpose()
}

/// The ready-made runbooks a new one can start from.
#[tauri::command]
fn library_templates() -> Vec<library::TemplateItem> {
    library::templates()
}

#[tauri::command]
async fn library(state: State<'_, AppState>) -> Result<Vec<LibraryItem>, String> {
    state.current()?.library().await
}

/// Asks for a file with the system's Open dialog and attaches it to the step as evidence. `None`
/// when the person cancelled.
#[tauri::command]
async fn attach_file(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    run: String,
    step: String,
) -> Result<Option<CockpitView>, String> {
    let session = state.current()?;
    let root = state.root.lock().map_err(|_| "Internal error.")?.clone();
    let Some(file) = picked(
        file_dialog(&app)
            .set_directory(&root)
            .set_title("Attach a file as evidence")
            .blocking_pick_file(),
    )?
    else {
        return Ok(None);
    };
    session.attach_file(&run, &step, &file).await.map(Some)
}

/// Re-hashes every file attached to the run and says which changed or are missing.
#[tauri::command]
async fn check_files(
    state: State<'_, AppState>,
    run: String,
) -> Result<session::FileReport, String> {
    state.current()?.check_files(&run).await
}

/// Asks for a runbook file with the system's Open dialog and adds it as a draft. `None` when the
/// person cancelled.
#[tauri::command]
async fn library_open_file(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
) -> Result<Option<LibraryItem>, String> {
    let session = state.current()?;
    let root = state.root.lock().map_err(|_| "Internal error.")?.clone();
    let Some(file) = picked(
        runbook_dialog(&app, &root)
            .set_title("Add a runbook to the library")
            .blocking_pick_file(),
    )?
    else {
        return Ok(None);
    };
    session.library_add(&file).await.map(Some)
}

/// Asks for a runbook written as plain text, then where to save it as Markdown, imports it and adds
/// it as a draft. `None` when the person cancelled either dialog.
#[tauri::command]
async fn library_import(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
) -> Result<Option<LibraryItem>, String> {
    let session = state.current()?;
    let root = state.root.lock().map_err(|_| "Internal error.")?.clone();
    let Some(source) = picked(
        file_dialog(&app)
            .set_directory(&root)
            .set_title("Import a runbook written as text")
            .add_filter("Text", &["txt", "text", "md"])
            .blocking_pick_file(),
    )?
    else {
        return Ok(None);
    };
    let name = source
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("imported")
        .to_owned();
    let Some(target) = picked(
        runbook_dialog(&app, &root)
            .set_title("Save the imported runbook")
            .set_file_name(format!("{name}.md"))
            .blocking_save_file(),
    )?
    else {
        return Ok(None);
    };
    session.library_import(&source, &target).await.map(Some)
}

/// Asks where to save a new runbook with the system's Save dialog, writes it from the template and
/// adds it as a draft. `None` when the person cancelled.
#[tauri::command]
async fn library_new(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    title: String,
    template: Option<String>,
) -> Result<Option<LibraryItem>, String> {
    let session = state.current()?;
    let root = state.root.lock().map_err(|_| "Internal error.")?.clone();
    let name: String = title
        .trim()
        .to_lowercase()
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { '-' })
        .collect();
    let name = format!("{}.md", name.trim_matches('-'));
    let Some(file) = picked(
        runbook_dialog(&app, &root)
            .set_title("Save the new runbook")
            .set_file_name(name)
            .blocking_save_file(),
    )?
    else {
        return Ok(None);
    };
    session
        .library_new(&file, &title, template.as_deref())
        .await
        .map(Some)
}

#[tauri::command]
async fn library_act(
    state: State<'_, AppState>,
    runbook: String,
    action: String,
    reason: Option<String>,
) -> Result<LibraryItem, String> {
    state
        .current()?
        .library_act(&runbook, &action, reason.as_deref())
        .await
}

#[tauri::command]
async fn library_start(state: State<'_, AppState>, runbook: String) -> Result<CockpitView, String> {
    state.current()?.library_start(&runbook).await
}

/// Opens the draft file in the application the system uses for it (an editor, until the cockpit
/// has its own).
#[tauri::command]
async fn library_open_in_editor(state: State<'_, AppState>, runbook: String) -> Result<(), String> {
    let file = state.current()?.library_file(&runbook).await?;
    if !file.is_file() {
        return Err(format!(
            "{} is missing. Was it moved or renamed?",
            file.display()
        ));
    }
    #[cfg(windows)]
    let mut command = std::process::Command::new("explorer");
    #[cfg(target_os = "macos")]
    let mut command = std::process::Command::new("open");
    #[cfg(all(unix, not(target_os = "macos")))]
    let mut command = std::process::Command::new("xdg-open");
    command
        .arg(&file)
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("Could not open {}: {e}", file.display()))
}

#[tauri::command]
async fn editor_load(state: State<'_, AppState>, runbook: String) -> Result<EditorView, String> {
    state.current()?.editor_load(&runbook).await
}

#[tauri::command]
async fn editor_save(
    state: State<'_, AppState>,
    runbook: String,
    doc: nero_core::EditDoc,
    base: String,
) -> Result<EditorView, String> {
    state.current()?.editor_save(&runbook, &doc, &base).await
}

#[tauri::command]
async fn editor_check_source(
    state: State<'_, AppState>,
    runbook: String,
    text: String,
) -> Result<editor::SourceCheck, String> {
    state.current()?.editor_check_source(&runbook, &text).await
}

#[tauri::command]
async fn editor_save_part(
    state: State<'_, AppState>,
    runbook: String,
    path: String,
    text: String,
    base: String,
) -> Result<EditorView, String> {
    state
        .current()?
        .editor_save_part(&runbook, &path, &text, &base)
        .await
}

#[tauri::command]
async fn editor_save_source(
    state: State<'_, AppState>,
    runbook: String,
    text: String,
    base: String,
) -> Result<EditorView, String> {
    state
        .current()?
        .editor_save_source(&runbook, &text, &base)
        .await
}

/// Instructions rendered as safe HTML for the editor preview.
#[tauri::command]
async fn editor_preview(
    state: State<'_, AppState>,
    runbook: String,
    markdown: String,
) -> Result<String, String> {
    state.current()?.editor_preview(&runbook, &markdown).await
}

/// Asks for a picture with the system's Open dialog, copies it next to the runbook and returns the
/// path to write in the Markdown. `None` when the person cancelled.
#[tauri::command]
async fn editor_add_image(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    runbook: String,
) -> Result<Option<String>, String> {
    let session = state.current()?;
    let dir = session
        .library_file(&runbook)
        .await?
        .parent()
        .map(std::path::Path::to_path_buf)
        .unwrap_or_default();
    let Some(file) = picked(
        file_dialog(&app)
            .set_directory(dir)
            .set_title("Insert a picture")
            .add_filter("Picture", &["png", "jpg", "jpeg", "gif", "webp"])
            .blocking_pick_file(),
    )?
    else {
        return Ok(None);
    };
    session.editor_add_image(&runbook, &file).await.map(Some)
}

/// Asks for a workspace folder with the system's folder dialog and opens it.
#[tauri::command]
async fn choose_workspace(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
) -> Result<Option<Identity>, String> {
    let Some(folder) = picked(
        file_dialog(&app)
            .set_title("Open a workspace folder")
            .blocking_pick_folder(),
    )?
    else {
        return Ok(None);
    };
    open_workspace(state, Some(folder.to_string_lossy().into_owned()))
        .await
        .map(Some)
}

#[tauri::command]
fn whoami(state: State<'_, AppState>) -> Result<Identity, String> {
    Ok(state.current()?.whoami())
}

fn main() {
    let root = std::env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .or_else(|| std::env::current_dir().ok())
        .unwrap_or_else(|| PathBuf::from("."));
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(AppState {
            root: Mutex::new(root),
            session: Mutex::new(None),
        })
        .invoke_handler(tauri::generate_handler![
            open_workspace,
            list_runs,
            cockpit,
            start_run,
            act,
            invite,
            export_pack,
            write_record,
            set_variable,
            open_point,
            close_point,
            start_child,
            end_child,
            propose_lessons,
            open_run_window,
            open_pane_window,
            close_pane_window,
            attach_file,
            check_files,
            whoami,
            library,
            library_open_file,
            library_new,
            library_templates,
            library_act,
            library_start,
            library_open_in_editor,
            choose_workspace,
            editor_load,
            editor_save,
            editor_save_source,
            editor_save_part,
            editor_check_source,
            editor_preview,
            library_import,
            editor_add_image
        ])
        .run(tauri::generate_context!())
        .expect("the nerorun window could not start");
}
