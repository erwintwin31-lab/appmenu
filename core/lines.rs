//! Reading a program's output line by line, shared by the Flatpak/pacman runner
//! (Linux) and WinGet installs (Windows).
use std::io::Read;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

/// Set by the CLI on Ctrl+C: running programs are stopped instead of waited for.
pub static CANCEL: AtomicBool = AtomicBool::new(false);

/// Tests that run programs or set [`CANCEL`] take this lock, so a cancel test
/// never stops another test's program.
#[cfg(test)]
pub static PROGRAM_TESTS: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Receives one readable output line at a time.
pub type Sink = Arc<dyn Fn(String) + Send + Sync>;

/// How long readers may keep going after the process itself has ended. A
/// grandchild (a helper or a daemon the program started) can inherit the pipe and
/// keep it open for minutes; the result must not wait for it.
pub const LINGER: Duration = Duration::from_secs(2);

/// Waits until the thread has finished or `deadline` has passed; true if finished.
pub fn settle<T>(handle: &JoinHandle<T>, deadline: Instant) -> bool {
    while !handle.is_finished() {
        if Instant::now() >= deadline {
            return false;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    true
}

/// Longest output line kept, in bytes. Longer lines end in "…".
pub const LINE_MAX: usize = 400;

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
pub fn pump<R: Read + Send + 'static>(mut r: R, sink: Sink) -> JoinHandle<()> {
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;
    use std::sync::Mutex;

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
