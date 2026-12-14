//! Shell-free WinGet helpers shared by native GUI and CLI.
use crate::safety;
use serde_json::{json, Value};
use std::io::Read;
#[cfg(windows)]
use std::os::windows::process::CommandExt;
use std::process::{Command, Output, Stdio};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

/// Time limits for the desktop app's WinGet queries. The first query of a day
/// may refresh the source catalog, so searches get generous limits; a hanging
/// winget must still never leave the interface waiting forever.
#[allow(dead_code)] // GUI helper; CLI adds bounded capture and cancellation.
pub(crate) const QUERY_LIMIT: Duration = Duration::from_secs(120);
#[allow(dead_code)]
const VERSION_LIMIT: Duration = Duration::from_secs(20);

pub(crate) fn winget_command() -> Result<Command, String> {
    let mut c = Command::new(safety::winget_path()?);
    c.stdin(Stdio::null());
    #[cfg(windows)]
    c.creation_flags(0x0800_0000);
    Ok(c)
}

#[allow(dead_code)]
fn drain<R: Read + Send + 'static>(pipe: Option<R>) -> Option<JoinHandle<Vec<u8>>> {
    const MAX: usize = 4 << 20;
    pipe.map(|mut r| {
        std::thread::spawn(move || {
            let mut kept = Vec::new();
            let mut buf = [0u8; 8192];
            while let Ok(n) = r.read(&mut buf) {
                if n == 0 {
                    break;
                }
                let room = MAX.saturating_sub(kept.len());
                kept.extend_from_slice(&buf[..n.min(room)]);
            }
            kept
        })
    })
}

/// `Command::output` with a time limit (`what` names the program in errors).
/// Both pipes are read while the process runs; after `limit` it is killed.
#[allow(dead_code)] // GUI helper; CLI adds bounded capture and cancellation.
pub(crate) fn output_within(
    cmd: &mut Command,
    limit: Duration,
    what: &str,
) -> Result<Output, String> {
    let mut child = cmd
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("{what} konnte nicht gestartet werden: {e}"))?;
    let out = drain(child.stdout.take());
    let err = drain(child.stderr.take());
    let start = Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if start.elapsed() > limit => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(format!(
                    "{what} hat nicht innerhalb von {} Sekunden geantwortet und wurde beendet.",
                    limit.as_secs()
                ));
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(50)),
            Err(e) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(format!("{what} konnte nicht überwacht werden: {e}"));
            }
        }
    };
    let join = |h: Option<JoinHandle<Vec<u8>>>| h.and_then(|h| h.join().ok()).unwrap_or_default();
    Ok(Output {
        status,
        stdout: join(out),
        stderr: join(err),
    })
}

#[allow(dead_code)] // GUI helper; CLI adds bounded capture and cancellation.
pub(crate) fn winget_failure(action: &str, output: &std::process::Output) -> String {
    let code = output.status.code().unwrap_or(-1);
    let details: String = String::from_utf8_lossy(&output.stderr)
        .chars()
        .filter(|c| !c.is_control() || *c == '\n' || *c == '\t')
        .take(1200)
        .collect();
    format!(
        "{action} fehlgeschlagen (winget-Code {code}). {}",
        details.trim()
    )
}

pub(crate) fn user_installer_args<'a>(action: &'a str, id: &'a str) -> Vec<&'a str> {
    let mut args = vec![
        action,
        "--id",
        id,
        "--exact",
        "--scope",
        "user",
        "--source",
        "winget",
        "--accept-source-agreements",
        "--disable-interactivity",
    ];
    if action == "install" {
        args.push("--accept-package-agreements");
    }
    args
}

#[allow(dead_code)] // GUI helper; CLI adds bounded capture and cancellation.
pub(crate) fn preflight_user_installer(id: &str) -> Result<String, String> {
    if !valid_id(id) {
        return Err("Ungültige Paket-ID.".into());
    }
    let out = output_within(
        winget_command()?.args(user_installer_args("show", id)),
        QUERY_LIMIT,
        "Paketprüfung",
    )?;
    if !out.status.success() {
        return Err(winget_failure("Prüfung der Benutzerinstallation", &out));
    }
    let lines: Vec<String> = clean_lines(&String::from_utf8_lossy(&out.stdout))
        .into_iter()
        .take(45)
        .collect();
    if lines.is_empty() {
        return Err("winget lieferte keine lesbaren Paketdetails.".into());
    }
    Ok(lines.join("\n"))
}

pub(crate) fn valid_id(s: &str) -> bool {
    let first_ok = s.starts_with(|c: char| c.is_ascii_alphanumeric());
    first_ok
        && s.len() <= 100
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_' | '+'))
}

pub(crate) fn clean_lines(text: &str) -> Vec<String> {
    text.split('\n')
        .filter_map(|l| {
            let seg = l.rsplit('\r').find(|s| !s.trim().is_empty())?;
            let t = seg.trim_end();
            if t.trim().chars().count() <= 1 || t.contains(['█', '▒', '▓', '░']) {
                return None;
            }
            Some(t.to_string())
        })
        .collect()
}

/// Placeholder for the second terminal column of a wide character.
const WIDE_PAD: char = '\0';

/// East Asian wide and fullwidth characters (and emoji) take two terminal
/// columns. WinGet pads its tables by that display width, so a name like
/// "微信" shifts every later column by two cells, not one.
fn is_wide(c: char) -> bool {
    matches!(c as u32,
        0x1100..=0x115F
        | 0x2E80..=0x303E
        | 0x3041..=0x33FF
        | 0x3400..=0x4DBF
        | 0x4E00..=0x9FFF
        | 0xA000..=0xA4CF
        | 0xAC00..=0xD7A3
        | 0xF900..=0xFAFF
        | 0xFE30..=0xFE4F
        | 0xFF00..=0xFF60
        | 0xFFE0..=0xFFE6
        | 0x1F300..=0x1F64F
        | 0x1F900..=0x1F9FF
        | 0x20000..=0x3FFFD)
}

/// A table line as terminal cells: one entry per display column, so header
/// positions line up with the rows whatever script the names are in.
pub(crate) fn cells(line: &str) -> Vec<char> {
    let mut out = Vec::with_capacity(line.len());
    for c in line.chars() {
        out.push(c);
        if is_wide(c) {
            out.push(WIDE_PAD);
        }
    }
    out
}

/// The text of a cell range, without the placeholders `cells` added.
pub(crate) fn cell_text(c: &[char]) -> String {
    c.iter().filter(|&&ch| ch != WIDE_PAD).collect()
}

pub(crate) fn find_word(h: &[char], word: &str) -> Option<usize> {
    let w: Vec<char> = word.chars().collect();
    if h.len() < w.len() {
        return None;
    }
    for i in 0..=(h.len() - w.len()) {
        let slice: String = h[i..i + w.len()].iter().collect();
        if slice.eq_ignore_ascii_case(word) {
            let before_ok = i == 0 || h[i - 1] == ' ';
            let after_ok = i + w.len() == h.len() || h[i + w.len()] == ' ';
            if before_ok && after_ok {
                return Some(i);
            }
        }
    }
    None
}

pub(crate) fn first_token(c: &[char]) -> String {
    let s = cell_text(c);
    s.split_whitespace().next().unwrap_or("").to_string()
}

pub(crate) fn parse_table(lines: &[String]) -> Vec<Value> {
    let di = match lines
        .iter()
        .position(|l| l.trim().len() >= 5 && l.trim().chars().all(|c| c == '-'))
    {
        Some(i) if i >= 1 => i,
        _ => return vec![],
    };
    let header = cells(&lines[di - 1]);
    let id_i = match find_word(&header, "id") {
        Some(i) => i,
        None => return vec![],
    };
    // The headers are translated ("Version", "版本", ...); the version is the
    // column right after the Id, which WinGet always prints in that order.
    let ver_i = find_word(&header, "version")
        .or_else(|| (id_i + 1..header.len()).find(|&i| header[i] != ' ' && header[i - 1] == ' '));
    let mut res = vec![];
    for l in lines.iter().skip(di + 1) {
        if res.len() >= 15 {
            break;
        }
        let c = cells(l);
        if c.len() <= id_i {
            continue;
        }
        let name = cell_text(&c[..id_i]).trim().to_string();
        let (id, ver) = match ver_i {
            Some(v) if v > id_i && c.len() > v => (
                cell_text(&c[id_i..v]).trim().to_string(),
                first_token(&c[v..]),
            ),
            _ => (first_token(&c[id_i..]), String::new()),
        };
        if valid_id(&id) {
            res.push(json!({ "id": id, "nm": name, "ver": ver }));
        }
    }
    res
}

#[allow(dead_code)] // GUI helper; CLI adds bounded capture and cancellation.
pub(crate) fn winget_version() -> Option<String> {
    output_within(
        winget_command().ok()?.arg("--version"),
        VERSION_LIMIT,
        "winget",
    )
    .ok()
    .filter(|o| o.status.success())
    .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    #[test]
    fn queries_are_captured_and_stopped_at_the_time_limit() {
        let out = output_within(
            Command::new("sh").args(["-c", "echo found; echo warn >&2"]),
            Duration::from_secs(10),
            "sh",
        )
        .unwrap();
        assert!(out.status.success());
        assert_eq!(String::from_utf8_lossy(&out.stdout), "found\n");
        assert_eq!(String::from_utf8_lossy(&out.stderr), "warn\n");
        let started = Instant::now();
        let err = output_within(
            Command::new("sleep").arg("30"),
            Duration::from_millis(300),
            "winget",
        )
        .unwrap_err();
        assert!(err.starts_with("winget hat nicht"), "{err}");
        assert!(started.elapsed() < Duration::from_secs(10));
        assert!(
            output_within(&mut Command::new("/no/such/winget"), QUERY_LIMIT, "winget")
                .unwrap_err()
                .starts_with("winget konnte nicht gestartet werden")
        );
    }
}
