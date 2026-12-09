//! Bridge to the real Appmenu backend. The native beta does not reimplement
//! anything: every store action goes through the same core as the CLI
//! (`appmenu_cli::execute`), which in turn shares its Flatpak/pacman code with
//! the desktop app.
use appmenu_cli::{execute, Cli};
use clap_free::parse;
use iced::futures::channel::oneshot;
use serde_json::Value;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;

mod clap_free {
    use appmenu_cli::Cli;

    /// Parses fixed argument lists built by this app (never user shell text).
    pub fn parse(args: &[String]) -> Result<Cli, String> {
        use clap::Parser;
        let mut full = vec![
            "appmenu-cli".to_string(),
            "--json".to_string(),
            "--timeout".to_string(),
            "300".to_string(),
        ];
        full.extend(args.iter().cloned());
        Cli::try_parse_from(full).map_err(|e| e.to_string())
    }
}

fn run(args: &[String]) -> Result<Value, String> {
    let cli: Cli = parse(args)?;
    execute(&cli, Arc::new(AtomicBool::new(false))).map_err(|f| f.message)
}

/// Runs one backend command on a worker thread.
pub async fn call(args: Vec<String>) -> Result<Value, String> {
    let (tx, rx) = oneshot::channel();
    std::thread::spawn(move || {
        let _ = tx.send(run(&args));
    });
    rx.await
        .map_err(|_| "Backend stopped unexpectedly.".to_string())?
}

/// Runs several commands in parallel and returns their results in order.
pub async fn call_all(cmds: Vec<Vec<String>>) -> Vec<Result<Value, String>> {
    let jobs: Vec<_> = cmds.into_iter().map(call).collect();
    iced::futures::future::join_all(jobs).await
}

pub fn args(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| s.to_string()).collect()
}

const ICON_HOSTS: [&str; 2] = ["https://dl.flathub.org/", "https://flathub.org/"];
const ICON_MAX: usize = 1 << 20;

/// Downloads an app icon from Flathub (HTTPS only, size limited).
pub async fn icon(url: String) -> Result<Vec<u8>, String> {
    if !ICON_HOSTS.iter().any(|h| url.starts_with(h)) {
        return Err("icon host not allowed".into());
    }
    let (tx, rx) = oneshot::channel();
    std::thread::spawn(move || {
        let res = (|| {
            use std::io::Read;
            let client = reqwest::blocking::Client::builder()
                .timeout(std::time::Duration::from_secs(20))
                .user_agent("appmenu-native")
                .build()
                .map_err(|e| e.to_string())?;
            let resp = client.get(&url).send().map_err(|e| e.to_string())?;
            if !resp.status().is_success() {
                return Err(format!("HTTP {}", resp.status()));
            }
            let mut buf = Vec::new();
            resp.take(ICON_MAX as u64 + 1)
                .read_to_end(&mut buf)
                .map_err(|e| e.to_string())?;
            if buf.len() > ICON_MAX {
                return Err("icon too large".into());
            }
            Ok(buf)
        })();
        let _ = tx.send(res);
    });
    rx.await.map_err(|_| "icon download stopped".to_string())?
}

/// Package names as pacman accepts them; nothing else reaches a terminal.
pub fn valid_pkg_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 128
        && !name.starts_with('-')
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || "@._+-".contains(c))
}

/// Opens a visible terminal that runs `argv` and waits for Enter afterwards.
/// The command is passed as separate arguments, never through a shell string.
#[cfg(target_os = "linux")]
pub fn run_in_terminal(argv: &[String]) -> Result<String, String> {
    use std::process::{Command, Stdio};
    const HOLD: &str =
        "\"$@\"; s=$?; printf '\\n[Appmenu] Exit code %s. Press Enter to close.' \"$s\"; read -r _";
    let mut inner = vec![
        "sh".to_string(),
        "-c".to_string(),
        HOLD.to_string(),
        "sh".to_string(),
    ];
    inner.extend(argv.iter().cloned());
    let terms: [(&str, &[&str]); 8] = [
        ("konsole", &["-e"]),
        ("gnome-terminal", &["--"]),
        ("ptyxis", &["--"]),
        ("kgx", &["--"]),
        ("kitty", &[]),
        ("alacritty", &["-e"]),
        ("foot", &[]),
        ("xterm", &["-e"]),
    ];
    for (bin, pre) in terms {
        let found = std::env::var_os("PATH")
            .map(|p| std::env::split_paths(&p).any(|d| d.join(bin).is_file()))
            .unwrap_or(false);
        if !found {
            continue;
        }
        Command::new(bin)
            .args(pre)
            .args(&inner)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| e.to_string())?;
        return Ok(bin.to_string());
    }
    Err("no terminal".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn package_names_are_strict() {
        assert!(valid_pkg_name("gimp"));
        assert!(valid_pkg_name("lib32-mesa"));
        assert!(valid_pkg_name("python-pip"));
        assert!(!valid_pkg_name("-Syu"));
        assert!(!valid_pkg_name("gimp; rm -rf ~"));
        assert!(!valid_pkg_name("Gimp"));
        assert!(!valid_pkg_name(""));
    }

    #[test]
    fn arguments_are_parsed_like_the_cli() {
        assert!(parse(&args(&["search", "firefox"])).is_ok());
        assert!(parse(&args(&["no-such-command"])).is_err());
    }

    #[test]
    fn icons_only_from_flathub() {
        let r = iced::futures::executor::block_on(icon("http://example.com/x.png".into()));
        assert!(r.is_err());
    }
}
