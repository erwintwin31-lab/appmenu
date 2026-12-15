//! Real Flatpak run through the CLI: set up Flathub for the user, search,
//! check details, install, start, look for updates and remove again. Needs
//! flatpak and network, so it is ignored by default; the Linux Flatpak
//! workflow runs it (`cargo test --test flatpak_e2e -- --ignored`).
#![cfg(target_os = "linux")]

use serde_json::Value;
use std::process::Command;

const APP: &str = "org.mozilla.firefox";

fn cli(args: &[&str]) -> Value {
    let out = Command::new(env!("CARGO_BIN_EXE_appmenu-cli"))
        .args(["--json", "--timeout", "1800"])
        .args(args)
        .output()
        .expect("appmenu-cli must start");
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(
        out.status.success(),
        "appmenu-cli {args:?} failed: {text}\n{}",
        String::from_utf8_lossy(&out.stderr)
    );
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("{args:?}: no JSON ({e}): {text}"))
}

fn has(value: &Value, id: &str) -> bool {
    value["items"]
        .as_array()
        .is_some_and(|items| items.iter().any(|i| i["id"] == id))
}

#[test]
#[ignore = "needs flatpak and network; run by the Linux Flatpak workflow"]
fn install_launch_uninstall_real_app() {
    cli(&["setup", "--yes"]);

    let popular = cli(&["browse", "popular"]);
    assert!(
        popular["items"].as_array().is_some_and(|i| i.len() >= 10),
        "popular collection too small: {popular}"
    );
    let found = cli(&["search", "firefox"]);
    assert!(has(&found, APP), "search misses {APP}: {found}");

    let detail = cli(&["detail", APP]);
    assert!(detail.to_string().contains("license"), "{detail}");

    cli(&["install", APP, "--yes"]);
    assert!(has(&cli(&["list"]), APP), "{APP} not listed after install");

    let launched = Command::new("flatpak")
        .args(["run", "--user", APP, "--version"])
        .output()
        .expect("flatpak must be runnable");
    let version = String::from_utf8_lossy(&launched.stdout);
    assert!(
        launched.status.success() && version.contains("Firefox"),
        "{version}"
    );

    cli(&["updates"]);
    cli(&["remove", APP, "--yes"]);
    assert!(!has(&cli(&["list"]), APP), "{APP} still listed after remove");
}
