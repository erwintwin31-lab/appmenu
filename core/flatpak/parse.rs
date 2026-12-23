//! Parsers for Flatpak CLI output and app metadata. Pure functions, no I/O.
use super::id::valid_app_id;
use serde_json::{json, Value};

pub struct SearchItem {
    pub id: String,
    pub name: String,
    pub summary: String,
    pub version: String,
}

impl SearchItem {
    pub fn to_json(&self) -> Value {
        json!({ "id": self.id, "nm": self.name, "summary": self.summary, "ver": self.version })
    }
}

pub struct InstalledItem {
    pub id: String,
    pub origin: String,
    pub version: String,
}

impl InstalledItem {
    pub fn to_json(&self) -> Value {
        json!({ "id": self.id, "origin": self.origin, "ver": self.version })
    }
}

/// Flatpak prints tab-separated columns when not attached to a terminal.
/// A fallback splits on runs of two or more spaces.
fn split_cols(line: &str) -> Vec<String> {
    if line.contains('\t') {
        return line.split('\t').map(|c| c.trim().to_string()).collect();
    }
    line.split("  ")
        .map(str::trim)
        .filter(|c| !c.is_empty())
        .map(str::to_string)
        .collect()
}

pub fn parse_search(text: &str) -> Vec<SearchItem> {
    let mut items: Vec<SearchItem> = Vec::new();
    for line in text.lines() {
        let cols = split_cols(line);
        if cols.len() < 5 || !valid_app_id(&cols[0]) || !cols[4].contains("flathub") {
            continue;
        }
        if items.iter().any(|i| i.id == cols[0]) {
            continue;
        }
        items.push(SearchItem {
            id: cols[0].clone(),
            name: cols[1].chars().take(120).collect(),
            summary: cols[2].chars().take(300).collect(),
            version: cols[3].chars().take(40).collect(),
        });
        if items.len() >= 40 {
            break;
        }
    }
    items
}

pub fn parse_installed(text: &str) -> Vec<InstalledItem> {
    let mut items: Vec<InstalledItem> = Vec::new();
    for line in text.lines() {
        let cols = split_cols(line);
        if cols.len() < 2 || !valid_app_id(&cols[0]) || items.iter().any(|i| i.id == cols[0]) {
            continue;
        }
        items.push(InstalledItem {
            id: cols[0].clone(),
            origin: cols[1].chars().take(60).collect(),
            version: cols
                .get(2)
                .map(|v| v.chars().take(40).collect())
                .unwrap_or_default(),
        });
        if items.len() >= 500 {
            break;
        }
    }
    items
}

/// Rows of `flatpak uninstall --unused`: ` 1.<tab>   <tab>ID<tab>branch<tab>r`.
/// Returns (id, branch); prompts and headings are not rows.
pub fn parse_unused(text: &str) -> Vec<(String, String)> {
    let mut items: Vec<(String, String)> = Vec::new();
    for line in text.lines() {
        let cols: Vec<&str> = line.split('\t').map(str::trim).collect();
        let numbered = cols.first().is_some_and(|c| {
            c.strip_suffix('.')
                .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
        });
        let Some(at) = cols.iter().position(|c| valid_app_id(c)) else {
            continue;
        };
        let branch: String = cols
            .get(at + 1)
            .map(|b| b.chars().take(40).collect())
            .unwrap_or_default();
        let item = (cols[at].to_string(), branch);
        if numbered && !items.contains(&item) {
            items.push(item);
        }
        if items.len() >= 500 {
            break;
        }
    }
    items
}

/// Result of the `uninstall --unused` preview. flatpak exits with 0 when nothing is
/// unused and with 1 after answering its own question with no, so 1 is only a
/// failure when no rows came with it. None: the preview failed.
pub fn unused_preview(status: Option<i32>, stdout: &str) -> Option<Vec<(String, String)>> {
    let rows = parse_unused(stdout);
    match status {
        Some(0) => Some(rows),
        Some(1) if !rows.is_empty() => Some(rows),
        _ => None,
    }
}

/// Parses `list --runtime --columns=application,branch,size`.
pub fn parse_runtimes(text: &str) -> Vec<(String, String, String)> {
    text.lines()
        .map(split_cols)
        .filter(|c| c.len() >= 3 && valid_app_id(&c[0]))
        .map(|c| {
            let short = |s: &str| s.replace('\u{a0}', " ").chars().take(40).collect();
            (c[0].clone(), short(&c[1]), short(&c[2]))
        })
        .take(1000)
        .collect()
}

/// Parses `remote-ls --updates --columns=application,version`.
pub fn parse_updates(text: &str) -> Vec<(String, String)> {
    let mut items: Vec<(String, String)> = Vec::new();
    for line in text.lines() {
        let cols = split_cols(line);
        if cols.is_empty() || !valid_app_id(&cols[0]) || items.iter().any(|i| i.0 == cols[0]) {
            continue;
        }
        let version = cols
            .get(1)
            .map(|v| v.chars().take(40).collect())
            .unwrap_or_default();
        items.push((cols[0].clone(), version));
        if items.len() >= 500 {
            break;
        }
    }
    items
}

pub fn parse_remotes(text: &str) -> Vec<(String, String)> {
    text.lines()
        .map(split_cols)
        .filter(|c| c.len() >= 2 && !c[0].is_empty())
        .map(|c| (c[0].clone(), c[1].clone()))
        .take(50)
        .collect()
}

#[derive(Debug, PartialEq, Eq)]
pub struct Permission {
    pub key: &'static str,
    pub risk: u8,
}

fn classify(kind: &str, value: &str) -> (&'static str, u8) {
    let read_only = value.ends_with(":ro");
    let base = value.split(':').next().unwrap_or("");
    match (kind, base) {
        ("shared", "network") => ("network", 1),
        ("shared", "ipc") => ("ipc", 0),
        ("sockets", "wayland" | "fallback-x11") => ("display", 0),
        ("sockets", "x11") => ("x11", 1),
        ("sockets", "pulseaudio") => ("audio", 0),
        ("sockets", "cups") => ("printing", 0),
        ("sockets", "session-bus") => ("session-bus", 2),
        ("sockets", "system-bus") => ("system-bus", 2),
        ("sockets", "ssh-auth") => ("ssh-auth", 2),
        ("sockets", "gpg-agent") => ("gpg-agent", 1),
        ("sockets", "pcsc") => ("smartcard", 1),
        ("devices", "all") => ("devices-all", 2),
        ("devices", "dri") => ("gpu", 0),
        ("devices", "shm") | ("features", "per-app-dev-shm") => ("shm", 0),
        ("devices", "kvm") => ("kvm", 1),
        ("devices", "input") => ("input-devices", 1),
        ("features", "devel") => ("devel", 2),
        ("features", "bluetooth") => ("bluetooth", 1),
        ("features", "canbus") => ("canbus", 1),
        ("features", "multiarch") => ("multiarch", 0),
        ("filesystems", "host") if read_only => ("files-host-ro", 1),
        ("filesystems", "host") => ("files-host", 2),
        ("filesystems", "home") if read_only => ("files-home-ro", 1),
        ("filesystems", "home") => ("files-home", 2),
        ("filesystems", "host-os" | "host-etc") => ("files-system", 1),
        ("filesystems", p) if p.starts_with("xdg-run/") => ("files-runtime", 0),
        ("filesystems", p) if p.starts_with("xdg-") => ("files-xdg", 1),
        ("filesystems", p) if p.starts_with('/') || p.starts_with('~') => ("files-path", 1),
        _ => ("unknown-permission", 1),
    }
}

/// Reads the `[Context]` and bus policy sections of Flatpak metadata.
pub fn parse_permissions(metadata: &str) -> Vec<Permission> {
    let mut found: Vec<Permission> = Vec::new();
    let mut section = "";
    for raw in metadata.lines() {
        let line = raw.trim();
        if line.starts_with('[') && line.ends_with(']') {
            section = &line[1..line.len() - 1];
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let mut add = |p: (&'static str, u8)| {
            if !found.iter().any(|f| f.key == p.0) {
                found.push(Permission {
                    key: p.0,
                    risk: p.1,
                });
            }
        };
        match section {
            "Context"
                if matches!(
                    key,
                    "shared" | "sockets" | "devices" | "features" | "filesystems"
                ) =>
            {
                for value in value.split(';').map(str::trim) {
                    if !value.is_empty() && !value.starts_with('!') {
                        add(classify(key, value));
                    }
                }
            }
            "Session Bus Policy" => match (key, value.trim()) {
                ("org.freedesktop.Flatpak", "talk" | "own") => add(("flatpak-escape", 2)),
                ("org.freedesktop.secrets", "talk" | "own") => add(("secrets", 1)),
                _ => {}
            },
            _ => {}
        }
    }
    found.sort_by(|a, b| b.risk.cmp(&a.risk).then(a.key.cmp(b.key)));
    found
}

pub fn overall_risk(permissions: &[Permission]) -> u8 {
    permissions.iter().map(|p| p.risk).max().unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unused_runtimes_are_read_from_the_real_preview() {
        // Recorded from flatpak 1.18.6 with stdin closed.
        let out = "\n\n 1.\t   \torg.appmenutest.Platform\t1\tr\n 2.\t   \torg.kde.Platform.Locale\t6.8\tr\n\nProceed with these changes to the user installation? [Y/n]: n\n";
        assert_eq!(
            parse_unused(out),
            [
                ("org.appmenutest.Platform".to_string(), "1".to_string()),
                ("org.kde.Platform.Locale".to_string(), "6.8".to_string())
            ]
        );
        assert_eq!(unused_preview(Some(1), out).unwrap().len(), 2);
        assert_eq!(
            unused_preview(Some(0), "Nothing unused to uninstall\n"),
            Some(Vec::new())
        );
        assert_eq!(unused_preview(Some(1), "error: broken\n"), None);
        assert_eq!(unused_preview(None, out), None);
        assert!(parse_unused("Nothing unused to uninstall\n").is_empty());
        assert!(parse_unused(" 1.\t \t--user\t1\tr\n org.a.b\t1\n").is_empty());
        assert_eq!(
            parse_runtimes("org.kde.Platform\t6.8\t1.1\u{a0}GB\nbad\t1\t2\n"),
            [(
                "org.kde.Platform".to_string(),
                "6.8".to_string(),
                "1.1 GB".to_string()
            )]
        );
    }

    #[test]
    fn search_table_with_tabs_is_parsed_and_filtered() {
        let text = "org.kde.krita\tKrita\tDigital Painting\t5.3.4\tflathub\n\
                    Application ID\tName\tDescription\tVersion\tRemotes\n\
                    org.example.Other\tOther\tx\t1\tsome-other-remote\n\
                    --system\tBad\tx\t1\tflathub\n\
                    org.kde.krita\tKrita\tDuplicate\t5.3.4\tflathub\n";
        let items = parse_search(text);
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].id, "org.kde.krita");
        assert_eq!(items[0].name, "Krita");
        assert_eq!(items[0].summary, "Digital Painting");
    }

    #[test]
    fn search_table_with_space_columns_is_parsed() {
        let text = "org.videolan.VLC  VLC  Media player  3.0.21  flathub\n";
        let items = parse_search(text);
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].summary, "Media player");
        assert_eq!(items[0].version, "3.0.21");
    }

    #[test]
    fn installed_list_and_remotes_are_parsed() {
        let items = parse_installed("org.kde.krita\tflathub\t5.3.4\nnot an id\tflathub\t1\n");
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].origin, "flathub");
        let remotes = parse_remotes("flathub\thttps://dl.flathub.org/repo/\n");
        assert_eq!(
            remotes,
            [(
                "flathub".to_string(),
                "https://dl.flathub.org/repo/".to_string()
            )]
        );
    }

    #[test]
    fn updates_are_parsed() {
        let u =
            parse_updates("org.kde.krita\t5.3.5\nApplication ID\tVersion\norg.kde.krita\t5.3.5\n");
        assert_eq!(u, [("org.kde.krita".to_string(), "5.3.5".to_string())]);
    }

    const META: &str = "[Application]\nname=org.kde.krita\n\n[Context]\nshared=network;ipc;\n\
        sockets=x11;wayland;pulseaudio;\ndevices=dri;\n\
        filesystems=xdg-pictures;home:ro;!host;/mnt/data;xdg-run/pipewire-0;\n\n\
        [Session Bus Policy]\norg.freedesktop.Flatpak=talk\norg.kde.StatusNotifierWatcher=talk\n";

    #[test]
    fn permissions_are_mapped_sorted_and_deduplicated() {
        let p = parse_permissions(META);
        let keys: Vec<&str> = p.iter().map(|x| x.key).collect();
        assert_eq!(
            p[0],
            Permission {
                key: "flatpak-escape",
                risk: 2
            }
        );
        for expected in [
            "network",
            "x11",
            "display",
            "audio",
            "gpu",
            "files-xdg",
            "files-home-ro",
            "files-path",
            "files-runtime",
        ] {
            assert!(keys.contains(&expected), "{expected}");
        }
        assert!(!keys.contains(&"files-host"));
        assert_eq!(keys.iter().filter(|k| **k == "display").count(), 1);
        assert_eq!(overall_risk(&p), 2);
    }

    #[test]
    fn unknown_values_are_treated_conservatively() {
        let p = parse_permissions("[Context]\nsockets=something-new;\n");
        assert_eq!(
            p,
            [Permission {
                key: "unknown-permission",
                risk: 1
            }]
        );
        assert_eq!(overall_risk(&[]), 0);
    }

    #[test]
    fn full_home_access_is_elevated() {
        let p = parse_permissions("[Context]\nfilesystems=home;\ndevices=all;\n");
        assert_eq!(overall_risk(&p), 2);
    }
}
