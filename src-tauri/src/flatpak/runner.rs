//! Process execution for Flatpak: no shell, absolute executable, cleared environment.
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

const CANDIDATES: [&str; 3] = ["/usr/bin/flatpak", "/usr/local/bin/flatpak", "/bin/flatpak"];
const PASS_ENV: [&str; 9] = [
    "HOME",
    "XDG_RUNTIME_DIR",
    "XDG_DATA_HOME",
    "XDG_CONFIG_HOME",
    "XDG_CACHE_HOME",
    "DBUS_SESSION_BUS_ADDRESS",
    "DISPLAY",
    "WAYLAND_DISPLAY",
    "XAUTHORITY",
];

pub type Sink = Arc<dyn Fn(String) + Send + Sync>;

pub struct Output {
    pub status: Option<i32>,
    pub stdout: String,
    pub stderr: String,
}

fn flatpak_path() -> Result<PathBuf, String> {
    CANDIDATES
        .iter()
        .copied()
        .map(Path::new)
        .find(|p| p.is_file())
        .map(Path::to_path_buf)
        .ok_or_else(|| "flatpak wurde nicht gefunden.".to_string())
}

fn command(args: &[String]) -> Result<Command, String> {
    let mut c = Command::new(flatpak_path()?);
    c.args(args)
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .env("LC_ALL", "C.UTF-8")
        .stdin(Stdio::null());
    for key in PASS_ENV {
        if let Some(value) = std::env::var_os(key) {
            c.env(key, value);
        }
    }
    Ok(c)
}

fn read_capped<R: Read + Send + 'static>(mut r: R, max: usize) -> JoinHandle<Vec<u8>> {
    std::thread::spawn(move || {
        let mut kept = Vec::new();
        let mut buf = [0u8; 4096];
        loop {
            match r.read(&mut buf) {
                Ok(0) | Err(_) => break,
                Ok(n) => {
                    let room = max.saturating_sub(kept.len());
                    kept.extend_from_slice(&buf[..n.min(room)]);
                }
            }
        }
        kept
    })
}

fn wait(child: &mut Child, timeout: Duration) -> Result<Option<i32>, String> {
    let start = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return Ok(status.code()),
            Ok(None) => {}
            Err(e) => return Err(format!("Prozess konnte nicht überwacht werden: {e}")),
        }
        if start.elapsed() > timeout {
            let _ = child.kill();
            let _ = child.wait();
            return Err("Zeitlimit überschritten.".into());
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

fn join(handle: Option<JoinHandle<Vec<u8>>>) -> String {
    let bytes = handle.and_then(|h| h.join().ok()).unwrap_or_default();
    String::from_utf8_lossy(&bytes).into_owned()
}

/// Runs flatpak, captures at most `max` bytes per stream and kills it after `timeout`.
pub fn run(args: &[String], timeout: Duration, max: usize) -> Result<Output, String> {
    let mut child = command(args)?
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("flatpak konnte nicht gestartet werden: {e}"))?;
    let out = child.stdout.take().map(|o| read_capped(o, max));
    let err = child.stderr.take().map(|o| read_capped(o, max));
    let status = wait(&mut child, timeout);
    let stdout = join(out);
    let stderr = join(err);
    Ok(Output {
        status: status?,
        stdout,
        stderr,
    })
}

fn emit(line: &mut Vec<u8>, sink: &Sink) {
    let text = String::from_utf8_lossy(line).trim().to_string();
    line.clear();
    if text.chars().count() > 1 && !text.contains(['█', '▒', '▓', '░']) {
        (**sink)(text);
    }
}

fn pump<R: Read + Send + 'static>(mut r: R, sink: Sink) -> JoinHandle<()> {
    std::thread::spawn(move || {
        let mut buf = [0u8; 4096];
        let mut line: Vec<u8> = Vec::new();
        loop {
            let n = match r.read(&mut buf) {
                Ok(0) | Err(_) => break,
                Ok(n) => n,
            };
            for &b in &buf[..n] {
                if b == b'\n' || b == b'\r' {
                    emit(&mut line, &sink);
                } else if line.len() < 400 {
                    line.push(b);
                }
            }
        }
        emit(&mut line, &sink);
    })
}

/// Runs flatpak and forwards output lines to `sink` while it runs.
pub fn run_streamed(
    args: &[String],
    timeout: Duration,
    sink: Sink,
) -> Result<Option<i32>, String> {
    let mut child = command(args)?
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("flatpak konnte nicht gestartet werden: {e}"))?;
    let h1 = child.stdout.take().map(|o| pump(o, sink.clone()));
    let h2 = child.stderr.take().map(|o| pump(o, sink));
    let status = wait(&mut child, timeout);
    for handle in [h1, h2].into_iter().flatten() {
        let _ = handle.join();
    }
    status
}

/// Starts flatpak without waiting, for launching graphical apps.
pub fn spawn_detached(args: &[String]) -> Result<(), String> {
    let mut child = command(args)?
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("flatpak konnte nicht gestartet werden: {e}"))?;
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;
    use std::sync::Mutex;

    #[test]
    fn output_is_capped_but_fully_drained() {
        let kept = read_capped(Cursor::new(vec![b'x'; 10_000]), 10).join().unwrap();
        assert_eq!(kept.len(), 10);
    }

    #[test]
    fn lines_split_on_carriage_return_and_skip_progress_bars() {
        let seen = Arc::new(Mutex::new(Vec::<String>::new()));
        let store = seen.clone();
        let sink: Sink = Arc::new(move |l: String| store.lock().unwrap().push(l));
        let data = "Installing 1/2\rbar █████\nOK\n".as_bytes().to_vec();
        pump(Cursor::new(data), sink).join().unwrap();
        assert_eq!(*seen.lock().unwrap(), ["Installing 1/2", "OK"]);
    }

    #[test]
    fn overlong_lines_are_truncated() {
        let seen = Arc::new(Mutex::new(Vec::<String>::new()));
        let store = seen.clone();
        let sink: Sink = Arc::new(move |l: String| store.lock().unwrap().push(l));
        pump(Cursor::new(vec![b'a'; 5_000]), sink).join().unwrap();
        assert_eq!(seen.lock().unwrap()[0].len(), 400);
    }
}
