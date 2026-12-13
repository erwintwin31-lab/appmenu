//! Process execution for Flatpak: no shell, absolute executable, cleared environment.
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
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

/// Extra variables a launched desktop app needs so it uses the user's language
/// and the right display backend. Only passed when starting apps, never for queries.
const DESKTOP_ENV: [&str; 14] = [
    "LANG",
    "LANGUAGE",
    "LC_ALL",
    "LC_MESSAGES",
    "LC_CTYPE",
    "LC_TIME",
    "LC_NUMERIC",
    "LC_MONETARY",
    "XDG_SESSION_TYPE",
    "XDG_CURRENT_DESKTOP",
    "XDG_SESSION_DESKTOP",
    "XDG_DATA_DIRS",
    "DESKTOP_SESSION",
    "PULSE_SERVER",
];

const XDG_OPEN: [&str; 2] = ["/usr/bin/xdg-open", "/bin/xdg-open"];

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
    Ok(command_for(&flatpak_path()?, args))
}

/// Same hardened command for another absolute program (pacman, pkexec, checkupdates).
fn command_for(program: &Path, args: &[String]) -> Command {
    let mut c = Command::new(program);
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
    c
}

/// How long readers may keep going after the process itself has ended. A
/// grandchild (a helper or a daemon the program started) can inherit the pipe and
/// keep it open for minutes; the result must not wait for it.
pub(crate) const LINGER: Duration = Duration::from_secs(2);

/// Output of one stream, read in its own thread.
struct Capped {
    handle: JoinHandle<()>,
    data: Arc<Mutex<Vec<u8>>>,
}

impl Capped {
    /// What was read so far, once the reader is done or `deadline` has passed.
    fn take(self, deadline: Instant) -> Vec<u8> {
        if settle(&self.handle, deadline) {
            let _ = self.handle.join();
        }
        self.data
            .lock()
            .map(|mut d| std::mem::take(&mut *d))
            .unwrap_or_default()
    }
}

/// Waits until the thread has finished or `deadline` has passed; true if finished.
pub(crate) fn settle<T>(handle: &JoinHandle<T>, deadline: Instant) -> bool {
    while !handle.is_finished() {
        if Instant::now() >= deadline {
            return false;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    true
}

fn read_capped<R: Read + Send + 'static>(mut r: R, max: usize) -> Capped {
    let data = Arc::new(Mutex::new(Vec::new()));
    let kept = data.clone();
    let handle = std::thread::spawn(move || {
        let mut buf = [0u8; 4096];
        loop {
            match r.read(&mut buf) {
                Ok(0) | Err(_) => break,
                Ok(n) => {
                    if let Ok(mut kept) = kept.lock() {
                        let room = max.saturating_sub(kept.len());
                        kept.extend_from_slice(&buf[..n.min(room)]);
                    }
                }
            }
        }
    });
    Capped { handle, data }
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

fn join(capped: Option<Capped>, deadline: Instant) -> String {
    let bytes = capped.map(|c| c.take(deadline)).unwrap_or_default();
    String::from_utf8_lossy(&bytes).into_owned()
}

/// Runs flatpak, captures at most `max` bytes per stream and kills it after `timeout`.
pub fn run(args: &[String], timeout: Duration, max: usize) -> Result<Output, String> {
    capture(command(args)?, "flatpak", timeout, max)
}

/// Runs another absolute program with the same limits as `run`.
#[allow(dead_code)]
pub fn run_program(
    program: &Path,
    args: &[String],
    timeout: Duration,
    max: usize,
) -> Result<Output, String> {
    let name = program
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("Programm")
        .to_string();
    capture(command_for(program, args), &name, timeout, max)
}

fn capture(mut cmd: Command, name: &str, timeout: Duration, max: usize) -> Result<Output, String> {
    let mut child = cmd
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("{name} konnte nicht gestartet werden: {e}"))?;
    let out = child.stdout.take().map(|o| read_capped(o, max));
    let err = child.stderr.take().map(|o| read_capped(o, max));
    let status = wait(&mut child, timeout);
    let deadline = Instant::now() + LINGER;
    let stdout = join(out, deadline);
    let stderr = join(err, deadline);
    Ok(Output {
        status: status?,
        stdout,
        stderr,
    })
}

/// Longest output line kept, in bytes. Longer lines end in "…".
pub(crate) const LINE_MAX: usize = 400;

/// One output line as text. A line cut at `LINE_MAX` can end inside a
/// multi-byte character; that broken rest is dropped instead of shown as "�".
fn line_text(bytes: &[u8], cut: bool) -> String {
    let mut text = String::from_utf8_lossy(bytes).trim().to_string();
    if cut {
        if text.ends_with('\u{FFFD}') {
            text.pop();
        }
        text.push('…');
    }
    text
}

fn emit(line: &mut Vec<u8>, cut: &mut bool, sink: &Sink) {
    let text = line_text(line, *cut);
    line.clear();
    *cut = false;
    if text.chars().count() > 1 && !text.contains(['█', '▒', '▓', '░']) {
        (**sink)(text);
    }
}

/// Reads `r` line by line (on \n and \r) and hands every readable line to `sink`.
pub(crate) fn pump<R: Read + Send + 'static>(mut r: R, sink: Sink) -> JoinHandle<()> {
    std::thread::spawn(move || {
        let mut buf = [0u8; 4096];
        let mut line: Vec<u8> = Vec::new();
        let mut cut = false;
        loop {
            let n = match r.read(&mut buf) {
                Ok(0) | Err(_) => break,
                Ok(n) => n,
            };
            for &b in &buf[..n] {
                if b == b'\n' || b == b'\r' {
                    emit(&mut line, &mut cut, &sink);
                } else if line.len() < LINE_MAX {
                    line.push(b);
                } else {
                    cut = true;
                }
            }
        }
        emit(&mut line, &mut cut, &sink);
    })
}

/// Runs flatpak and forwards output lines to `sink` while it runs.
pub fn run_streamed(args: &[String], timeout: Duration, sink: Sink) -> Result<Option<i32>, String> {
    stream(command(args)?, "flatpak", timeout, sink)
}

/// Streams another absolute program (for example `pkexec pacman`).
#[allow(dead_code)]
pub fn run_program_streamed(
    program: &Path,
    args: &[String],
    timeout: Duration,
    sink: Sink,
) -> Result<Option<i32>, String> {
    let name = program
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("Programm")
        .to_string();
    stream(command_for(program, args), &name, timeout, sink)
}

fn stream(
    mut cmd: Command,
    name: &str,
    timeout: Duration,
    sink: Sink,
) -> Result<Option<i32>, String> {
    let mut child = cmd
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("{name} konnte nicht gestartet werden: {e}"))?;
    let h1 = child.stdout.take().map(|o| pump(o, sink.clone()));
    let h2 = child.stderr.take().map(|o| pump(o, sink));
    let status = wait(&mut child, timeout);
    let deadline = Instant::now() + LINGER;
    for handle in [h1, h2].into_iter().flatten() {
        // A reader still blocked after LINGER is left to end on its own.
        if settle(&handle, deadline) {
            let _ = handle.join();
        }
    }
    status
}

fn desktop_command(program: &Path, args: &[String]) -> Command {
    let mut c = Command::new(program);
    c.args(args)
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .stdin(Stdio::null());
    for key in PASS_ENV.iter().chain(DESKTOP_ENV.iter()) {
        if let Some(value) = std::env::var_os(key) {
            c.env(key, value);
        }
    }
    c
}

fn detach(mut child: Child) {
    std::thread::spawn(move || {
        let _ = child.wait();
    });
}

/// Opens an already validated https URL in the user's default browser.
pub fn open_url(url: &str) -> Result<(), String> {
    if !url.starts_with("https://") || url.chars().any(|c| c.is_control() || c.is_whitespace()) {
        return Err("Ungültiger Link.".into());
    }
    let program = XDG_OPEN
        .iter()
        .map(Path::new)
        .find(|p| p.is_file())
        .ok_or_else(|| "xdg-open wurde nicht gefunden.".to_string())?;
    let child = desktop_command(program, &[url.to_string()])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("Link konnte nicht geöffnet werden: {e}"))?;
    detach(child);
    Ok(())
}

/// Starts another absolute program detached with the desktop environment (app launch).
#[allow(dead_code)]
pub fn spawn_program_detached(program: &Path, args: &[String]) -> Result<(), String> {
    let child = desktop_command(program, args)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("Start fehlgeschlagen: {e}"))?;
    detach(child);
    Ok(())
}

/// Starts flatpak without waiting, for launching graphical apps in the user's locale.
pub fn spawn_detached(args: &[String]) -> Result<(), String> {
    let child = desktop_command(&flatpak_path()?, args)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("flatpak konnte nicht gestartet werden: {e}"))?;
    detach(child);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn output_is_capped_but_fully_drained() {
        let kept = read_capped(Cursor::new(vec![b'x'; 10_000]), 10)
            .take(Instant::now() + Duration::from_secs(5));
        assert_eq!(kept.len(), 10);
    }

    #[test]
    #[cfg(unix)]
    fn a_grandchild_holding_the_pipe_does_not_block_the_result() {
        let start = Instant::now();
        let script = "sleep 20 & echo started".to_string();
        let out = run_program(
            Path::new("/bin/sh"),
            &["-c".to_string(), script],
            Duration::from_secs(30),
            4096,
        )
        .unwrap();
        assert_eq!(out.status, Some(0));
        assert_eq!(out.stdout.trim(), "started");
        assert!(
            start.elapsed() < Duration::from_secs(10),
            "{:?}",
            start.elapsed()
        );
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
        let line = seen.lock().unwrap()[0].clone();
        assert_eq!(line.chars().count(), LINE_MAX + 1);
        assert!(line.ends_with('…'));
    }

    #[test]
    fn a_cut_inside_a_character_shows_no_replacement_sign() {
        let seen = Arc::new(Mutex::new(Vec::<String>::new()));
        let store = seen.clone();
        let sink: Sink = Arc::new(move |l: String| store.lock().unwrap().push(l));
        // One ASCII byte, then two-byte characters: byte 400 falls inside one.
        let text = format!("x{}\nnext", "ä".repeat(300));
        pump(Cursor::new(text.into_bytes()), sink).join().unwrap();
        let lines = seen.lock().unwrap().clone();
        assert!(!lines[0].contains('\u{FFFD}'), "{}", lines[0]);
        assert!(lines[0].ends_with("ä…"));
        assert_eq!(lines[1], "next");
    }
}
