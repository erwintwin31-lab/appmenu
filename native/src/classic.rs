//! Way back to the classic (web) interface when the native beta was started from
//! the Appmenu app's switch. That app passes its own path in `APPMENU_CLASSIC_EXE`;
//! started with `--web`, it turns the native switch off and opens the web UI.
use std::path::PathBuf;
use std::process::{Command, Stdio};

const CLASSIC_ENV: &str = "APPMENU_CLASSIC_EXE";

fn classic_exe() -> Option<PathBuf> {
    std::env::var_os(CLASSIC_ENV)
        .map(PathBuf::from)
        .filter(|p| p.is_file())
}

/// True when the native beta runs as the switched-on interface of the app.
pub fn available() -> bool {
    classic_exe().is_some()
}

/// Starts the classic interface; the caller closes the native window afterwards.
pub fn switch_back() -> Result<(), String> {
    let exe = classic_exe().ok_or("Classic interface not found")?;
    Command::new(exe)
        .arg("--web")
        .env_remove(CLASSIC_ENV)
        .stdin(Stdio::null())
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string())
}
