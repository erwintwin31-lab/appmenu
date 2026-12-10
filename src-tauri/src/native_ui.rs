//! Native beta interface (pure Rust, iced) as an opt-in switch.
//!
//! The web app stays the launcher: when the switch is on, it starts the bundled
//! `appmenu-native` binary, closes its own window and waits until the native
//! window is closed. Waiting (instead of exiting) keeps an AppImage mounted
//! while the native binary runs from it. `appmenu --web` turns the switch off.
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use tauri::Manager;

/// Command-line flag that turns the native interface off and starts the web UI.
pub const WEB_FLAG: &str = "--web";
/// Tells the native beta which program to start for "back to the classic interface".
pub const CLASSIC_ENV: &str = "APPMENU_CLASSIC_EXE";
const FLAG_FILE: &str = "native-ui";

static RUNNING: AtomicBool = AtomicBool::new(false);

/// True while the native window is open; the web process must not exit then.
pub fn running() -> bool {
    RUNNING.load(Ordering::SeqCst)
}

fn binary_name() -> String {
    format!("appmenu-native{}", std::env::consts::EXE_SUFFIX)
}

/// A usable native binary: a non-empty regular file (dev builds ship an empty
/// placeholder), executable on Unix.
fn usable(path: &Path) -> bool {
    std::fs::metadata(path).is_ok_and(|meta| meta.is_file() && meta.len() > 0 && executable(&meta))
}

#[cfg(unix)]
fn executable(meta: &std::fs::Metadata) -> bool {
    use std::os::unix::fs::PermissionsExt;
    meta.permissions().mode() & 0o111 != 0
}

#[cfg(not(unix))]
fn executable(_: &std::fs::Metadata) -> bool {
    true
}

/// The bundled resource first, then a copy next to the program (portable build).
fn native_path(app: &tauri::AppHandle) -> Option<PathBuf> {
    let bundled = app
        .path()
        .resolve(binary_name(), tauri::path::BaseDirectory::Resource)
        .ok();
    let sibling = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|dir| dir.join(binary_name())));
    bundled
        .into_iter()
        .chain(sibling)
        .find(|p| usable(p))
        .and_then(|p| std::fs::canonicalize(p).ok())
}

fn flag_path(app: &tauri::AppHandle) -> Option<PathBuf> {
    app.path()
        .app_config_dir()
        .ok()
        .map(|dir| dir.join(FLAG_FILE))
}

fn set_flag(app: &tauri::AppHandle, on: bool) -> Result<(), String> {
    let path = flag_path(app).ok_or("Kein Konfigurationsordner gefunden.")?;
    if on {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
        std::fs::write(&path, b"1\n").map_err(|e| e.to_string())
    } else {
        match std::fs::remove_file(&path) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.to_string()),
            _ => Ok(()),
        }
    }
}

fn flag_set(app: &tauri::AppHandle) -> bool {
    flag_path(app).is_some_and(|p| p.is_file())
}

/// What the native beta starts to return: the AppImage file itself when packaged
/// as one (the running binary lives in a temporary mount), otherwise this program.
fn classic_exe() -> Option<PathBuf> {
    std::env::var_os("APPIMAGE")
        .map(PathBuf::from)
        .filter(|p| p.is_file())
        .or_else(|| std::env::current_exe().ok())
}

/// Starts the native window, closes every web window and exits once it is closed.
/// `defer` lets a running command answer before its own window goes away.
fn hand_over(app: &tauri::AppHandle, defer: bool) -> Result<(), String> {
    let path =
        native_path(app).ok_or("Die native Oberfläche ist in diesem Build nicht enthalten.")?;
    let mut cmd = Command::new(&path);
    cmd.stdin(Stdio::null());
    if let Some(exe) = classic_exe() {
        cmd.env(CLASSIC_ENV, exe);
    }
    let mut child = cmd
        .spawn()
        .map_err(|e| format!("Die native Oberfläche konnte nicht starten: {e}"))?;
    RUNNING.store(true, Ordering::SeqCst);
    let handle = app.clone();
    std::thread::spawn(move || {
        let _ = child.wait();
        RUNNING.store(false, Ordering::SeqCst);
        handle.exit(0);
    });
    let close = |app: &tauri::AppHandle| {
        for window in app.webview_windows().values() {
            let _ = window.destroy();
        }
    };
    if defer {
        let handle = app.clone();
        std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(250));
            close(&handle);
        });
    } else {
        close(app);
    }
    Ok(())
}

/// Called once at startup. Returns an error text when the switch is on but the
/// native interface could not start; the switch is then turned off again.
pub fn startup(app: &tauri::AppHandle) -> Option<String> {
    if std::env::args().any(|a| a == WEB_FLAG) {
        let _ = set_flag(app, false);
        return None;
    }
    if !flag_set(app) {
        return None;
    }
    hand_over(app, false).err().inspect(|_| {
        let _ = set_flag(app, false);
    })
}

/// Error from the last automatic start, shown once by the web UI.
#[derive(Default)]
pub struct StartupError(pub std::sync::Mutex<Option<String>>);

#[tauri::command]
pub fn native_ui_status(app: tauri::AppHandle, err: tauri::State<StartupError>) -> Value {
    let error = err.0.lock().ok().and_then(|mut e| e.take());
    json!({ "available": native_path(&app).is_some(), "error": error })
}

/// Turns the native interface on and switches to it right away.
#[tauri::command]
pub fn native_ui_enable(app: tauri::AppHandle) -> Result<Value, String> {
    if native_path(&app).is_none() {
        return Err("Die native Oberfläche ist in diesem Build nicht enthalten.".into());
    }
    set_flag(&app, true)?;
    if let Err(e) = hand_over(&app, true) {
        let _ = set_flag(&app, false);
        return Err(e);
    }
    Ok(json!({ "ok": true }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_placeholder_is_not_usable() {
        let dir = std::env::temp_dir().join(format!("appmenu-native-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join(binary_name());
        std::fs::write(&file, b"").unwrap();
        assert!(!usable(&file));
        assert!(!usable(&dir));
        assert!(!usable(&dir.join("missing")));
        std::fs::remove_dir_all(dir).unwrap();
    }
}
