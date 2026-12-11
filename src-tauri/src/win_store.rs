//! Windows: Scoop and Chocolatey through the bundled `appmenu-cli`, so the app
//! uses the same core and safety rules as the CLI (#114). Only fixed
//! subcommands pass; every name is checked here and again by the CLI.
use serde_json::Value;
use std::process::{Command, Stdio};

const VERBS: [&str; 8] = [
    "search", "detail", "list", "updates", "install", "remove", "update", "status",
];

fn valid_name(s: &str) -> bool {
    (1..=100).contains(&s.len())
        && s.starts_with(|c: char| c.is_ascii_alphanumeric())
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_' | '/'))
        && s.matches('/').count() <= 1
}

fn valid_query(s: &str) -> bool {
    let n = s.chars().count();
    (2..=80).contains(&n) && !s.starts_with('-') && !s.chars().any(char::is_control)
}

/// Accepts `<scoop|choco> <verb> [args]` as the interface builds it. Changing
/// verbs must end with `--yes`: the interface only adds it after the user
/// confirmed in its own dialog.
pub(crate) fn allowed(args: &[String]) -> Result<(), String> {
    let bad = || Err("Dieser Store-Befehl ist nicht erlaubt.".to_string());
    let [tool, verb, rest @ ..] = args else {
        return bad();
    };
    if !matches!(tool.as_str(), "scoop" | "choco") || !VERBS.contains(&verb.as_str()) {
        return bad();
    }
    let ok = match verb.as_str() {
        "list" | "updates" | "status" => rest.is_empty(),
        "search" => matches!(rest, [q] if valid_query(q)),
        "detail" => matches!(rest, [n] if valid_name(n)),
        _ => match rest {
            [names @ .., yes] if yes == "--yes" => {
                !names.is_empty()
                    && names.len() <= 10
                    && names.iter().all(|n| valid_name(n))
                    && (verb != "remove" || names.len() == 1)
            }
            _ => false,
        },
    };
    if ok {
        Ok(())
    } else {
        bad()
    }
}

/// Per-process limit handed to the CLI. It applies to queries (search, list,
/// updates, details), so a hanging `choco` no longer keeps the page waiting
/// for 30 minutes; installs, updates and removals always get at least
/// 30 minutes in the CLI itself.
const CLI_TIMEOUT: &str = "300";

/// Runs the bundled CLI with `--json` and returns its JSON answer.
fn run(cli: &std::path::Path, args: &[String]) -> Result<Value, String> {
    let mut cmd = Command::new(cli);
    cmd.args(["--json", "--timeout", CLI_TIMEOUT])
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    let out = cmd
        .output()
        .map_err(|e| format!("appmenu-cli konnte nicht gestartet werden: {e}"))?;
    if out.stdout.len() > 4 * 1024 * 1024 {
        return Err("Antwort der CLI ist zu groß.".into());
    }
    let v: Value = serde_json::from_slice(&out.stdout)
        .map_err(|_| "Antwort der CLI konnte nicht gelesen werden.".to_string())?;
    if v.get("ok") == Some(&Value::Bool(false)) && v.get("error").is_some() {
        return Err(v["error"]["message"]
            .as_str()
            .unwrap_or("Fehler in appmenu-cli.")
            .to_string());
    }
    Ok(v)
}

#[tauri::command]
pub async fn win_store(app: tauri::AppHandle, args: Vec<String>) -> Result<Value, String> {
    allowed(&args)?;
    let cli = crate::terminal::cli_path(&app)?;
    tauri::async_runtime::spawn_blocking(move || run(&cli, &args))
        .await
        .map_err(|e| e.to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;

    fn a(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn only_fixed_store_commands_pass() {
        assert!(allowed(&a(&["scoop", "search", "7zip"])).is_ok());
        assert!(allowed(&a(&["scoop", "detail", "extras/everything"])).is_ok());
        assert!(allowed(&a(&[
            "scoop",
            "install",
            "main/7zip",
            "extras/everything",
            "--yes"
        ]))
        .is_ok());
        assert!(allowed(&a(&["choco", "list"])).is_ok());
        assert!(allowed(&a(&["choco", "update", "git", "--yes"])).is_ok());
        assert!(allowed(&a(&["choco", "remove", "git", "--yes"])).is_ok());
    }

    #[test]
    fn everything_else_is_refused() {
        for bad in [
            &["winget", "search", "x"][..],
            &["scoop", "refresh"],
            &["scoop", "install", "7zip"],
            &["scoop", "install", "--yes"],
            &["scoop", "install", "-g", "--yes"],
            &["scoop", "install", "a/b/c", "--yes"],
            &["choco", "remove", "a", "b", "--yes"],
            &["choco", "install", "git & calc", "--yes"],
            &["scoop", "search", "-x"],
            &["scoop", "list", "extra"],
            &["choco"],
        ] {
            assert!(allowed(&a(bad)).is_err(), "{bad:?}");
        }
        let eleven: Vec<String> = (0..11)
            .map(|i| format!("p{i}"))
            .chain(["--yes".to_string()])
            .collect();
        let mut cmd = a(&["scoop", "install"]);
        cmd.extend(eleven);
        assert!(allowed(&cmd).is_err());
    }
}
