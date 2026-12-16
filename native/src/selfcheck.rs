//! `appmenu --version` and `appmenu --check`: answers without opening a
//! window, for package tests in CI and for bug reports. Every other argument
//! starts the app as before.
use crate::backend;
use crate::blur::{self, Blur};
use serde_json::Value;

/// What the command line asks for.
#[derive(Debug, PartialEq)]
pub enum Cmd {
    Version,
    Check,
    Help,
}

/// `None`: start the app. Only these exact flags are taken, so a file or link
/// passed by a desktop launcher never stops the app from starting.
pub fn parse<I: IntoIterator<Item = String>>(args: I) -> Option<Cmd> {
    args.into_iter().skip(1).find_map(|a| match a.as_str() {
        "--version" | "-V" => Some(Cmd::Version),
        "--check" => Some(Cmd::Check),
        "--help" | "-h" => Some(Cmd::Help),
        _ => None,
    })
}

pub fn version() -> String {
    format!("appmenu {}", env!("CARGO_PKG_VERSION"))
}

const HELP: &str = "Usage: appmenu [--check | --version | --help]

Without arguments Appmenu opens its window.
  --check    check this installation without opening a window
             (backend, appmenu-cli, window icon, KDE blur) and exit;
             exit code 0 when everything works, 1 otherwise
  --version  print the version";

/// One line of the report: `ok` or `FAIL`, a name and a detail.
pub struct Line {
    pub ok: bool,
    pub name: &'static str,
    pub detail: String,
}

/// Short summary of `appmenu-cli info`.
fn info_detail(v: &Value) -> String {
    let caps = v
        .get("capabilities")
        .and_then(Value::as_object)
        .map(|c| c.values().filter(|x| x.as_bool() == Some(true)).count())
        .unwrap_or(0);
    format!(
        "{} {}, {caps} capabilities",
        v.get("platform").and_then(Value::as_str).unwrap_or("?"),
        v.get("version").and_then(Value::as_str).unwrap_or("?"),
    )
}

fn blur_detail(b: &Blur) -> String {
    match b {
        Blur::NotKde => "not KDE Plasma".into(),
        Blur::NoEffect => "KDE without a blur effect".into(),
        Blur::Effect { name, covers, .. } => {
            format!(
                "{name}, {}",
                if *covers {
                    "covers Appmenu"
                } else {
                    "does not cover Appmenu"
                }
            )
        }
    }
}

/// Runs every check. Informational lines (KDE blur) are always `ok`.
pub fn check() -> Vec<Line> {
    let mut out = Vec::new();
    let info = backend::run(&backend::args(&["info"]));
    out.push(Line {
        ok: info.is_ok(),
        name: "backend",
        detail: match &info {
            Ok(v) => info_detail(v),
            Err(e) => e.clone(),
        },
    });
    // AUR packages and visible terminal jobs run the CLI as its own program,
    // so packages must ship it next to the app (or on PATH).
    #[cfg(target_os = "linux")]
    {
        let cli = backend::cli_binary();
        out.push(Line {
            ok: cli.is_some(),
            name: "appmenu-cli",
            detail: cli.map_or_else(
                || "not found next to the app or on PATH".into(),
                |p| p.display().to_string(),
            ),
        });
    }
    let icon =
        iced::window::icon::from_file_data(include_bytes!("../assets/appmenu-256.png"), None);
    out.push(Line {
        ok: icon.is_ok(),
        name: "window icon",
        detail: match icon {
            Ok(_) => "256 px".into(),
            Err(e) => e.to_string(),
        },
    });
    out.push(Line {
        ok: true,
        name: "kde blur",
        detail: blur_detail(&blur::detect()),
    });
    out
}

/// Handles `cmd`, prints the result and returns the exit code.
pub fn run(cmd: Cmd) -> i32 {
    match cmd {
        Cmd::Version => {
            println!("{}", version());
            0
        }
        Cmd::Help => {
            println!("{}\n\n{HELP}", version());
            0
        }
        Cmd::Check => {
            println!("{}", version());
            let lines = check();
            for l in &lines {
                println!(
                    "{:4}  {:12} {}",
                    if l.ok { "ok" } else { "FAIL" },
                    l.name,
                    l.detail
                );
            }
            i32::from(!lines.iter().all(|l| l.ok))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn argv(list: &[&str]) -> Vec<String> {
        std::iter::once("appmenu")
            .chain(list.iter().copied())
            .map(String::from)
            .collect()
    }

    #[test]
    fn only_exact_flags_skip_the_window() {
        assert_eq!(parse(argv(&[])), None);
        assert_eq!(parse(argv(&["--check"])), Some(Cmd::Check));
        assert_eq!(parse(argv(&["-V"])), Some(Cmd::Version));
        assert_eq!(parse(argv(&["--help"])), Some(Cmd::Help));
        // A launcher may pass files or links; they never block the start.
        assert_eq!(parse(argv(&["/tmp/x.flatpakref"])), None);
        assert_eq!(parse(argv(&["--checkx", "check"])), None);
        // The program name itself is not an argument.
        assert_eq!(parse(vec!["--check".to_string()]), None);
    }

    #[test]
    fn check_reports_backend_icon_and_blur() {
        let lines = check();
        let names: Vec<_> = lines.iter().map(|l| l.name).collect();
        assert!(names.contains(&"backend") && names.contains(&"window icon"));
        assert!(lines.iter().find(|l| l.name == "window icon").unwrap().ok);
        assert!(
            lines.iter().find(|l| l.name == "backend").unwrap().ok,
            "{}",
            lines[0].detail
        );
        assert_eq!(
            blur_detail(&Blur::Effect {
                name: "glass",
                covers: false,
                radius: 0.0
            }),
            "glass, does not cover Appmenu"
        );
        assert!(version().starts_with("appmenu "));
    }
}
