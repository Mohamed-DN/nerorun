//! NERORUN desktop: the run cockpit as a Tauri 2 app over the Rust core.
//!
//! The commands here are thin: they call [`session::Session`], which calls `nero-workspace`.
//! All rules live in the engine; the interface (in `ui/`) only shows what [`view`] returns.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod session;
mod view;

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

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
) -> Result<CockpitView, String> {
    state
        .current()?
        .act(
            &run,
            &action,
            step.as_deref(),
            note.as_deref(),
            rationale.as_deref(),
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
async fn export_pack(state: State<'_, AppState>, run: String) -> Result<String, String> {
    state.current()?.export_pack(&run).await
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
            whoami
        ])
        .run(tauri::generate_context!())
        .expect("the nerorun window could not start");
}
