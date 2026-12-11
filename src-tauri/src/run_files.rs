//! Tauri commands for the "Run files" page: find or pick a file, show what it is,
//! and start it only after the user confirmed in the dialog.
//!
//! The frontend never sends a path: it gets opaque tokens for files found by
//! [`run_scan`] or chosen in the system file dialog ([`run_pick`]). Starting
//! needs the SHA-256 the user reviewed; a changed file is refused.
use crate::launcher;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;
use tauri::State;

#[derive(Default)]
pub struct RunState {
    files: Mutex<HashMap<String, PathBuf>>,
}

static COUNTER: AtomicU64 = AtomicU64::new(0);

fn token() -> String {
    let n = COUNTER.fetch_add(1, Ordering::SeqCst);
    let t = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let h = Sha256::digest(format!("run-{n}-{t}-{}", std::process::id()));
    h.iter().take(8).map(|b| format!("{b:02x}")).collect()
}

fn remember(state: &RunState, path: PathBuf) -> Result<String, String> {
    let t = token();
    let mut files = state
        .files
        .lock()
        .map_err(|_| "Interner Fehler.".to_string())?;
    if files.len() > 500 {
        files.clear();
    }
    files.insert(t.clone(), path);
    Ok(t)
}

fn lookup(state: &RunState, token: &str) -> Result<PathBuf, String> {
    state
        .files
        .lock()
        .map_err(|_| "Interner Fehler.".to_string())?
        .get(token)
        .cloned()
        .ok_or_else(|| "Unbekannte Auswahl.".to_string())
}

fn entry(token: String, path: &std::path::Path, kind: launcher::Kind) -> Value {
    json!({
        "token": token,
        "name": path.file_name().and_then(|n| n.to_str()).unwrap_or(""),
        "dir": path.parent().map(|d| d.display().to_string()).unwrap_or_default(),
        "kind": kind.key(),
    })
}

#[tauri::command]
pub async fn run_scan(state: State<'_, RunState>) -> Result<Value, String> {
    let found =
        tauri::async_runtime::spawn_blocking(|| launcher::scan(&launcher::default_dirs(), 60))
            .await
            .map_err(|e| e.to_string())?;
    let mut list = vec![];
    for (path, kind) in found {
        let t = remember(&state, path.clone())?;
        list.push(entry(t, &path, kind));
    }
    Ok(json!({ "files": list }))
}

#[tauri::command]
pub async fn run_pick(state: State<'_, RunState>) -> Result<Value, String> {
    let chosen = tauri::async_runtime::spawn_blocking(|| {
        let exts: &[&str] = if cfg!(windows) {
            &["exe", "bat", "cmd", "ps1"]
        } else {
            &["AppImage", "appimage", "sh", "run", "bash"]
        };
        rfd::FileDialog::new()
            .set_title("Datei zum Starten wählen")
            .add_filter("Programme und Skripte", exts)
            .add_filter("Alle Dateien", &["*"])
            .pick_file()
    })
    .await
    .map_err(|e| e.to_string())?;
    match chosen {
        Some(path) => {
            let path = launcher::resolve(&path)?;
            let kind = launcher::inspect(&path)?.kind;
            let t = remember(&state, path.clone())?;
            Ok(entry(t, &path, kind))
        }
        None => Ok(json!({ "token": Value::Null })),
    }
}

#[tauri::command]
pub async fn run_inspect(token: String, state: State<'_, RunState>) -> Result<Value, String> {
    let path = lookup(&state, &token)?;
    tauri::async_runtime::spawn_blocking(move || launcher::inspect(&path).map(|i| i.to_value()))
        .await
        .map_err(|e| e.to_string())?
}

/// Starts the reviewed file: checks the hash again, makes it executable for the
/// user if needed (no manual `chmod +x`), then runs AppImages directly and scripts
/// in a visible terminal.
#[tauri::command]
pub async fn run_file(
    token: String,
    sha256: String,
    state: State<'_, RunState>,
) -> Result<Value, String> {
    launcher::require_user()?;
    let path = lookup(&state, &token)?;
    tauri::async_runtime::spawn_blocking(move || -> Result<Value, String> {
        let info = launcher::prepare(&path, &sha256)?;
        let made_executable =
            if matches!(info.kind, launcher::Kind::Exe | launcher::Kind::WinScript) {
                false
            } else {
                launcher::make_executable(&info.path)?
            };
        let plan = launcher::plan(&info)?;
        let message = if plan.terminal {
            start_in_terminal(&plan, &info)?
        } else {
            launcher::spawn_direct(&info)?
        };
        Ok(json!({ "message": message, "madeExecutable": made_executable }))
    })
    .await
    .map_err(|e| e.to_string())?
}

#[cfg(target_os = "linux")]
fn start_in_terminal(plan: &launcher::Plan, _info: &launcher::Info) -> Result<String, String> {
    crate::terminal::run_visible(&plan.argv)?;
    Ok("Im Terminal gestartet. Dort siehst du jeden Schritt und bestätigst selbst.".into())
}

#[cfg(windows)]
fn start_in_terminal(plan: &launcher::Plan, info: &launcher::Info) -> Result<String, String> {
    launcher::spawn_console(plan, info.path.parent().unwrap_or(&info.path))
}

#[cfg(not(any(target_os = "linux", windows)))]
fn start_in_terminal(_plan: &launcher::Plan, _info: &launcher::Info) -> Result<String, String> {
    Err("Auf diesem System startet Appmenu keine Skripte.".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokens_are_unique_and_lookup_is_strict() {
        let state = RunState::default();
        let a = remember(&state, PathBuf::from("/tmp/a.sh")).unwrap();
        let b = remember(&state, PathBuf::from("/tmp/b.sh")).unwrap();
        assert_ne!(a, b);
        assert_eq!(a.len(), 16);
        assert_eq!(lookup(&state, &a).unwrap(), PathBuf::from("/tmp/a.sh"));
        assert!(lookup(&state, "../../etc/passwd").is_err());
    }
}
