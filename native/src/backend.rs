//! Bridge to the real Appmenu backend. The native app does not reimplement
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

pub fn run(args: &[String]) -> Result<Value, String> {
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

/// Opens an https link from store data in the default browser (Linux only).
pub async fn open_link(url: String) -> Result<(), String> {
    let (tx, rx) = oneshot::channel();
    std::thread::spawn(move || {
        #[cfg(target_os = "linux")]
        let r = appmenu_cli::open_link(&url);
        #[cfg(not(target_os = "linux"))]
        let r = {
            let _ = url;
            Err("Links öffnet Appmenu nur unter Linux.".to_string())
        };
        let _ = tx.send(r);
    });
    rx.await
        .map_err(|_| "Backend stopped unexpectedly.".to_string())?
}

/// The appmenu-cli program shipped next to this app (packages and portable
/// builds), else one found on PATH.
#[cfg(target_os = "linux")]
pub fn cli_binary() -> Option<std::path::PathBuf> {
    let name = format!("appmenu-cli{}", std::env::consts::EXE_SUFFIX);
    let sibling = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|d| d.join(&name)))
        .filter(|p| p.is_file());
    sibling.or_else(|| {
        std::env::var_os("PATH").and_then(|path| {
            std::env::split_paths(&path)
                .map(|d| d.join(&name))
                .find(|p| p.is_file())
        })
    })
}

/// An install, update or removal job with live tool output.
#[derive(Debug, Clone)]
pub enum JobEvent {
    Out(String),
    Done(Result<Value, String>),
}

/// Runs commands one after another and stops at the first failure (installers
/// must not overlap; every Chocolatey step shows its own UAC prompt), streaming
/// the tool output (Flatpak, WinGet) while it runs.
pub fn chain_live(cmds: Vec<Vec<String>>) -> impl iced::futures::Stream<Item = JobEvent> {
    let (tx, rx) = iced::futures::channel::mpsc::unbounded();
    std::thread::spawn(move || {
        let out = tx.clone();
        appmenu_cli::set_output(Some(Arc::new(move |chunk: String| {
            let _ = out.unbounded_send(JobEvent::Out(chunk));
        })));
        let result = (|| {
            let mut done = Vec::new();
            for cmd in cmds {
                let v = run(&cmd)?;
                if let Some(e) = failed(&v) {
                    return Err(e);
                }
                done.push(v);
            }
            Ok(match done.len() {
                1 => done.remove(0),
                _ => Value::Array(done),
            })
        })();
        appmenu_cli::set_output(None);
        let _ = tx.unbounded_send(JobEvent::Done(result));
    });
    rx
}

/// One update of a model download.
#[derive(Debug, Clone)]
pub enum PullEvent {
    Progress(Value),
    Done(Result<(), String>),
}

/// Downloads a recommended model through the local Ollama, with live
/// progress. Errors are the same German texts as in the desktop app, so
/// `i18n::backend` shows them in the interface language.
pub fn pull(
    model: String,
    cancel: Arc<AtomicBool>,
) -> impl iced::futures::Stream<Item = PullEvent> {
    use appmenu_cli::model_download::pull_model;
    let (tx, rx) = iced::futures::channel::mpsc::unbounded();
    std::thread::spawn(move || {
        let progress = tx.clone();
        let result = pull_model(&model, &cancel, |p| {
            let _ = progress.unbounded_send(PullEvent::Progress(p.to_value()));
        })
        .map_err(|e| pull_error(&e));
        let _ = tx.unbounded_send(PullEvent::Done(result));
    });
    rx
}

pub fn pull_error(code: &str) -> String {
    match code {
        "not_offered" => "Dieses Modell bietet Appmenu nicht zum Herunterladen an.".into(),
        "offline" => "Ollama ist nicht erreichbar.".into(),
        "stalled" => "Ollama sendet nichts mehr; Download abgebrochen.".into(),
        "ended" => "Ollama hat den Download vorzeitig beendet.".into(),
        "status" => "Ollama hat einen Fehler gemeldet.".into(),
        other => other.into(),
    }
}

/// Runs several commands in parallel and returns their results in order.
pub async fn call_all(cmds: Vec<Vec<String>>) -> Vec<Result<Value, String>> {
    let jobs: Vec<_> = cmds.into_iter().map(call).collect();
    iced::futures::future::join_all(jobs).await
}

/// Error text when a finished command reports failure inside its JSON
/// (`"ok": false`, also per entry in `results`), as Scoop and Chocolatey do.
pub fn failed(v: &Value) -> Option<String> {
    let bad = |x: &Value| x.get("ok").and_then(Value::as_bool) == Some(false);
    let step = std::iter::once(v)
        .chain(
            v.get("results")
                .and_then(Value::as_array)
                .into_iter()
                .flatten(),
        )
        .find(|x| bad(x))?;
    let who = step
        .get("names")
        .and_then(Value::as_array)
        .map(|n| {
            n.iter()
                .filter_map(Value::as_str)
                .collect::<Vec<_>>()
                .join(", ")
        })
        .or_else(|| {
            step.get("name")
                .or(step.get("id"))
                .and_then(Value::as_str)
                .map(str::to_string)
        })
        .unwrap_or_default();
    let code = step
        .get("code")
        .map(|c| c.to_string())
        .unwrap_or_else(|| "?".into());
    Some(format!("{who} (exit code {code})").trim_start().to_string())
}

pub fn args(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| s.to_string()).collect()
}

/// How many earlier rounds go along as context (same limit as the backend).
const FOLLOW_UP_TURNS: usize = 3;

/// The checked statements of an answer as plain text, for the context of a
/// follow-up: claims, then quotes that back none of them, at most 600
/// characters, without control characters (the backend rejects those).
pub fn answer_text(v: &Value) -> String {
    let claims = v["claims"].as_array().cloned().unwrap_or_default();
    let backing: Vec<&Value> = claims.iter().map(|c| &c["evidence"]).collect();
    let mut parts: Vec<String> = claims
        .iter()
        .filter_map(|c| c["text"].as_str().map(str::to_string))
        .collect();
    for q in v["quotes"].as_array().into_iter().flatten() {
        if !backing.contains(&&q["quote"]) {
            if let Some(t) = q["quote"].as_str() {
                parts.push(format!("\"{t}\""));
            }
        }
    }
    parts
        .join(" / ")
        .chars()
        .map(|c| if c.is_control() && c != '\n' { ' ' } else { c })
        .take(600)
        .collect()
}

/// Arguments for `ai overview`. With earlier rounds it becomes a follow-up:
/// the first question stays the topic (it picks the sources) and only the
/// newest checked answers go along. The question comes after `--`, so text
/// that starts with a dash is never read as an option.
pub fn overview_args(question: &str, turns: &[(String, Value)]) -> Vec<String> {
    let mut a = args(&["ai", "overview"]);
    if let Some((topic, _)) = turns.first() {
        let history: Vec<Value> = turns[turns.len().saturating_sub(FOLLOW_UP_TURNS)..]
            .iter()
            .map(|(q, v)| serde_json::json!({"question": q, "answer": answer_text(v)}))
            .collect();
        a.push(format!("--topic={topic}"));
        a.push(format!("--history-json={}", Value::Array(history)));
    }
    a.push("--".into());
    a.push(question.into());
    a
}

const ICON_HOSTS: [&str; 2] = ["https://dl.flathub.org/", "https://flathub.org/"];
const ICON_MAX: usize = 1 << 20;
const SHOT_MAX: usize = 6 << 20;

/// Whether the local sync database has updates the system has not installed yet.
/// Installing a single package (repo or AUR) then would be a partial upgrade,
/// which Arch does not support. Only reads the local database (`pacman -Qu`); no
/// network. Fails closed: when the check itself fails the answer is an error,
/// never "no pending updates".
#[cfg(target_os = "linux")]
pub async fn pending_updates() -> Result<bool, String> {
    let (tx, rx) = oneshot::channel();
    std::thread::spawn(move || {
        let res = (|| {
            let tools = appmenu_cli::pkg_rules::Tools::detect();
            let out = std::process::Command::new(tools.pacman()?)
                .args(["--color", "never", "-Qu"])
                .env("LC_ALL", "C.UTF-8")
                .stdin(std::process::Stdio::null())
                .output()
                .map_err(|e| format!("pacman could not be started: {e}"))?;
            pending_from(
                out.status.code(),
                &String::from_utf8_lossy(&out.stdout),
                &String::from_utf8_lossy(&out.stderr),
            )
        })();
        let _ = tx.send(res);
    });
    rx.await
        .map_err(|_| "The check for pending updates stopped.".to_string())?
}

/// Reads `pacman -Qu`: any output means pending updates, exit 1 without an
/// error means none, and every other result is an error.
#[cfg(target_os = "linux")]
pub fn pending_from(status: Option<i32>, stdout: &str, stderr: &str) -> Result<bool, String> {
    appmenu_cli::pkg_rules::query_output(status, stdout, stderr).map(|out| !out.trim().is_empty())
}

/// System packages (kernels, base, the package manager) that Appmenu never
/// removes. Checked right before a removal, not only through the detail page.
#[cfg(target_os = "linux")]
pub fn protected_pkg(name: &str) -> bool {
    appmenu_cli::pkg_rules::is_protected(name)
}

/// pacman packages only exist on Linux; elsewhere nothing is removed.
#[cfg(not(target_os = "linux"))]
pub fn protected_pkg(_name: &str) -> bool {
    true
}

/// The package programs the visible terminal commands use, as absolute paths
/// (the same fixed locations as the CLI, never a `PATH` lookup: a `sudo` placed
/// earlier in `PATH`, e.g. in `~/.local/bin`, must not get the password).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PkgTools {
    pub sudo: Option<String>,
    pub pacman: Option<String>,
    /// `paru` (shipped with CachyOS) or `yay`.
    pub helper: Option<String>,
}

impl PkgTools {
    /// Detected once per run.
    pub fn get() -> &'static PkgTools {
        static TOOLS: std::sync::OnceLock<PkgTools> = std::sync::OnceLock::new();
        TOOLS.get_or_init(Self::detect)
    }

    #[cfg(target_os = "linux")]
    fn detect() -> Self {
        let t = appmenu_cli::pkg_rules::Tools::detect();
        let s = |p: Option<std::path::PathBuf>| p.and_then(|p| p.to_str().map(str::to_string));
        Self {
            sudo: s(t.sudo),
            pacman: s(t.pacman),
            helper: s(t.helper),
        }
    }

    #[cfg(not(target_os = "linux"))]
    fn detect() -> Self {
        Self::default()
    }

    /// Name of the AUR helper for texts ("paru" when none is installed).
    pub fn helper_name(&self) -> &str {
        self.helper
            .as_deref()
            .and_then(|h| h.rsplit('/').next())
            .unwrap_or("paru")
    }

    /// `sudo pacman <args> -- <name>`; `None` without sudo/pacman or with a bad name.
    pub fn pacman_cmd(&self, op: &[&str], name: Option<&str>) -> Option<Vec<String>> {
        let mut cmd = vec![self.sudo.clone()?, self.pacman.clone()?];
        cmd.extend(op.iter().map(|a| a.to_string()));
        if let Some(name) = name {
            if !valid_pkg_name(name) {
                return None;
            }
            cmd.extend(["--".to_string(), name.to_string()]);
        }
        Some(cmd)
    }

    /// `paru -S --needed -- <name>` (or yay), as the user.
    pub fn aur_install_cmd(&self, name: &str) -> Option<Vec<String>> {
        if !valid_pkg_name(name) {
            return None;
        }
        Some(args(&[
            self.helper.as_deref()?,
            "-S",
            "--needed",
            "--",
            name,
        ]))
    }

    /// Full system update: the AUR helper (repos + AUR), else `sudo pacman -Syu`.
    pub fn system_update_cmd(&self) -> Option<Vec<String>> {
        match &self.helper {
            Some(h) => Some(vec![h.clone(), "-Syu".into()]),
            None => self.pacman_cmd(&["-Syu"], None),
        }
    }
}

/// Downloads an app icon from Flathub (HTTPS only, size limited).
pub async fn icon(url: String) -> Result<Vec<u8>, String> {
    media(url, ICON_MAX).await
}

/// Flathub screenshots: same hosts as icons, larger size limit.
pub async fn screenshot(url: String) -> Result<Vec<u8>, String> {
    media(url, SHOT_MAX).await
}

async fn media(url: String, max: usize) -> Result<Vec<u8>, String> {
    if !ICON_HOSTS.iter().any(|h| url.starts_with(h)) {
        return Err("icon host not allowed".into());
    }
    // One client for all icons: a blocking client starts its own runtime
    // thread and connection pool, so a page of 30 icons used to mean 30
    // runtimes and 30 TLS handshakes with the same host.
    static CLIENT: std::sync::OnceLock<Option<reqwest::blocking::Client>> =
        std::sync::OnceLock::new();
    let (tx, rx) = oneshot::channel();
    std::thread::spawn(move || {
        let res = (|| {
            use std::io::Read;
            let client = CLIENT
                .get_or_init(|| {
                    reqwest::blocking::Client::builder()
                        .timeout(std::time::Duration::from_secs(20))
                        .user_agent("appmenu-native")
                        .build()
                        .ok()
                })
                .as_ref()
                .ok_or("HTTP client could not be created")?;
            let resp = client.get(&url).send().map_err(|e| e.to_string())?;
            if !resp.status().is_success() {
                return Err(format!("HTTP {}", resp.status()));
            }
            let mut buf = Vec::new();
            resp.take(max as u64 + 1)
                .read_to_end(&mut buf)
                .map_err(|e| e.to_string())?;
            if buf.len() > max {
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

/// Fixed script that runs its arguments and keeps the terminal open. The
/// command itself is never part of the script: it follows as arguments.
#[cfg(target_os = "linux")]
const HOLD: &str =
    "\"$@\"; s=$?; printf '\\n[Appmenu] Exit code %s. Press Enter to close.' \"$s\"; read -r _";

/// `sh -c HOLD sh argv...`: every word of `argv` stays a separate argument.
#[cfg(target_os = "linux")]
fn held_command(argv: &[String]) -> Vec<String> {
    let mut inner = vec![
        "/bin/sh".to_string(),
        "-c".to_string(),
        HOLD.to_string(),
        "sh".to_string(),
    ];
    inner.extend(argv.iter().cloned());
    inner
}

/// Opens a visible terminal that runs `argv` and waits for Enter afterwards.
/// The command is passed as separate arguments, never through a shell string.
#[cfg(target_os = "linux")]
pub fn run_in_terminal(argv: &[String]) -> Result<String, String> {
    use std::process::{Command, Stdio};
    let inner = held_command(argv);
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
    for (name, pre) in terms {
        // Only the system folders, never PATH: a fake terminal earlier in PATH
        // could show a fake sudo prompt and read the password.
        let Some(bin) = ["/usr/bin", "/bin"]
            .iter()
            .map(|d| std::path::Path::new(d).join(name))
            .find(|p| p.is_file())
        else {
            continue;
        };
        let mut child = Command::new(&bin)
            .args(pre)
            .args(&inner)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| e.to_string())?;
        // Reap the terminal when it closes, or it stays a zombie process
        // until the native app exits.
        std::thread::spawn(move || {
            let _ = child.wait();
        });
        return Ok(name.to_string());
    }
    Err("no terminal".into())
}

#[cfg(test)]
mod tests {
    #[test]
    fn follow_up_sends_topic_and_only_checked_text() {
        use serde_json::json;
        let answer = json!({
            "ai": "ok",
            "claims": [{"text": "GIMP edits photos.", "evidence": "edit photos", "source_id": 1}],
            "quotes": [
                {"quote": "edit photos", "source_id": 1},
                {"quote": "layers\tand masks", "source_id": 2}
            ],
            "model": "ignored", "raw": "never sent"
        });
        assert_eq!(
            super::answer_text(&answer),
            "GIMP edits photos. / \"layers and masks\""
        );
        assert_eq!(
            super::answer_text(&json!({"claims": [{"text": "x".repeat(900)}]})).len(),
            600
        );

        // A first question is a plain overview; the question always follows `--`.
        assert_eq!(
            super::overview_args("-photo", &[]),
            ["ai", "overview", "--", "-photo"]
        );
        let turns: Vec<(String, serde_json::Value)> = (0..5)
            .map(|i| (format!("question {i}"), answer.clone()))
            .collect();
        let a = super::overview_args("is it free?", &turns);
        assert_eq!(
            a[2], "--topic=question 0",
            "the first question picks the sources"
        );
        let history: serde_json::Value =
            serde_json::from_str(a[3].strip_prefix("--history-json=").unwrap()).unwrap();
        let history = history.as_array().unwrap();
        assert_eq!(history.len(), 3, "only the newest rounds");
        assert_eq!(history[0]["question"], "question 2");
        assert!(!a[3].contains("never sent"));
        // The real command line accepts it.
        assert!(super::clap_free::parse(&a).is_ok(), "{a:?}");
    }

    #[test]
    fn download_errors_follow_the_interface_language() {
        use crate::i18n::{backend, Lang};
        for code in ["not_offered", "offline", "stalled", "ended", "status"] {
            let de = pull_error(code);
            assert_ne!(backend(Lang::En, &de), de, "{code} has no English text");
        }
        assert_eq!(
            pull_error("pull model manifest: file does not exist"),
            "pull model manifest: file does not exist"
        );
    }

    #[test]
    fn download_refuses_models_appmenu_does_not_offer() {
        use iced::futures::{executor::block_on, StreamExt};
        let events: Vec<PullEvent> = block_on(pull("llama3:70b".into(), Arc::default()).collect());
        assert!(
            matches!(events.as_slice(), [PullEvent::Done(Err(e))] if e == "Dieses Modell bietet Appmenu nicht zum Herunterladen an.")
        );
    }

    use super::*;

    #[cfg(target_os = "linux")]
    #[test]
    fn visible_commands_stay_separate_arguments() {
        let argv = vec![
            "/usr/bin/paru".to_string(),
            "-S".into(),
            "--".into(),
            "x; rm -rf ~".into(),
        ];
        let a = held_command(&argv);
        assert_eq!(&a[..4], ["/bin/sh", "-c", HOLD, "sh"]);
        assert_eq!(&a[4..], &argv[..]);
        assert!(!HOLD.contains("rm") && !HOLD.contains("paru"));
    }

    #[test]
    #[cfg(target_os = "linux")]
    fn pending_check_fails_closed() {
        assert_eq!(pending_from(Some(1), "", ""), Ok(false));
        assert_eq!(pending_from(Some(0), "gimp 1 -> 2\n", ""), Ok(true));
        assert!(pending_from(Some(1), "", "error: failed to init transaction").is_err());
        assert!(pending_from(None, "", "").is_err());
        assert!(pending_from(Some(127), "", "").is_err());
    }

    #[test]
    #[cfg(target_os = "linux")]
    fn system_packages_are_protected_before_removal() {
        for p in ["linux", "linux-cachyos", "pacman", "glibc", "sudo"] {
            assert!(protected_pkg(p), "{p}");
        }
        assert!(!protected_pkg("gimp"));
    }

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
    fn windows_commands_parse_like_the_cli() {
        for cmd in [
            &["scoop", "search", "7zip"][..],
            &["scoop", "detail", "extras/everything"],
            &[
                "scoop",
                "install",
                "main/7zip",
                "extras/everything",
                "--yes",
            ],
            &["scoop", "remove", "main/7zip", "--yes"],
            &["scoop", "update", "7zip", "--yes"],
            &["choco", "search", "git"],
            &["choco", "install", "git", "--yes"],
            &["choco", "update", "git", "--yes"],
            &["update", "Mozilla.Firefox", "--yes"],
        ] {
            assert!(parse(&args(cmd)).is_ok(), "{cmd:?}");
        }
    }

    #[test]
    fn failures_inside_json_are_errors() {
        use serde_json::json;
        assert_eq!(failed(&json!({"ok": true, "names": ["7zip"]})), None);
        assert_eq!(
            failed(&json!({"ok": false, "code": 1, "names": ["7zip"]})).as_deref(),
            Some("7zip (exit code 1)")
        );
        assert!(failed(
            &json!({"results": [{"id": "a", "ok": true}, {"id": "b", "ok": false, "code": 5}]})
        )
        .is_some_and(|e| e.starts_with("b ")));
        assert_eq!(failed(&json!({"message": "Alles aktuell"})), None);
    }

    #[test]
    fn icons_only_from_flathub() {
        let r = iced::futures::executor::block_on(icon("http://example.com/x.png".into()));
        assert!(r.is_err());
    }
}
