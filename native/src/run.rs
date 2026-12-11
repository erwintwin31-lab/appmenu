//! "Run files" for the native beta: the same launcher core as the desktop app and
//! the CLI (`appmenu_cli::launcher`). Everything blocking runs on a worker thread.
use appmenu_cli::launcher::{self, Info, Kind};
use iced::futures::channel::oneshot;
use std::path::PathBuf;

async fn worker<T: Send + 'static>(
    f: impl FnOnce() -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    let (tx, rx) = oneshot::channel();
    std::thread::spawn(move || {
        let _ = tx.send(f());
    });
    rx.await
        .map_err(|_| "Backend stopped unexpectedly.".to_string())?
}

/// Runnable files in Downloads, Desktop and the usual AppImage folders.
pub async fn scan() -> Vec<(PathBuf, Kind)> {
    worker(|| Ok(launcher::scan(&launcher::default_dirs(), 60)))
        .await
        .unwrap_or_default()
}

/// System file dialog (XDG portal on Linux).
pub async fn pick() -> Option<PathBuf> {
    let exts: &[&str] = if cfg!(windows) {
        &["exe", "bat", "cmd", "ps1"]
    } else {
        &["AppImage", "appimage", "sh", "run", "bash"]
    };
    rfd::AsyncFileDialog::new()
        .add_filter("Programs and scripts", exts)
        .add_filter("All files", &["*"])
        .pick_file()
        .await
        .map(|f| f.path().to_path_buf())
}

pub async fn inspect(path: PathBuf) -> Result<Info, String> {
    worker(move || launcher::inspect(&path)).await
}

/// Starts the reviewed file. Returns the backend message and whether Appmenu
/// made the file executable.
pub async fn start(path: PathBuf, sha256: String) -> Result<(String, bool), String> {
    worker(move || {
        let info = launcher::prepare(&path, &sha256)?;
        let made = if matches!(info.kind, Kind::Exe | Kind::WinScript) {
            false
        } else {
            launcher::make_executable(&info.path)?
        };
        let plan = launcher::plan(&info)?;
        let message = if plan.terminal {
            in_terminal(&plan, &info)?
        } else {
            launcher::spawn_direct(&info)?
        };
        Ok((message, made))
    })
    .await
}

#[cfg(target_os = "linux")]
fn in_terminal(plan: &launcher::Plan, _info: &Info) -> Result<String, String> {
    crate::backend::run_in_terminal(&plan.argv)
        .map(|_| {
            "Im Terminal gestartet. Dort siehst du jeden Schritt und bestätigst selbst.".to_string()
        })
        .map_err(|_| "Kein unterstützter Terminalstarter gefunden.".to_string())
}

#[cfg(windows)]
fn in_terminal(plan: &launcher::Plan, info: &Info) -> Result<String, String> {
    launcher::spawn_console(plan, info.path.parent().unwrap_or(&info.path))
}

#[cfg(not(any(target_os = "linux", windows)))]
fn in_terminal(_plan: &launcher::Plan, _info: &Info) -> Result<String, String> {
    Err("Diesen Dateityp startet Appmenu auf diesem System nicht.".into())
}
