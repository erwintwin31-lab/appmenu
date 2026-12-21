//! Parsers for pacman output (always run with `LC_ALL=C` and `--color never`).
//! Pure functions without I/O, shared by the desktop app and the CLI.
use serde_json::{json, Value};
use std::collections::BTreeMap;

/// Package names as pacman/makepkg allow them: lowercase letters, digits and `@._+-`,
/// never starting with `-` or `.`. Blocks options, paths and shell syntax.
pub fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 100
        && !name.starts_with(['-', '.'])
        && name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b"@._+-".contains(&b))
}

/// Repository names from pacman.conf (`core`, `extra`, `cachyos-v3`, ...).
pub fn valid_repo(repo: &str) -> bool {
    !repo.is_empty()
        && repo.len() <= 40
        && !repo.starts_with('-')
        && repo
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

/// A package target as typed: `name` or `repo/name`. Both parts are checked and the
/// repository is kept, so pacman installs from exactly that repository.
pub fn split_target(target: &str) -> Option<(Option<&str>, &str)> {
    match target.split_once('/') {
        Some((repo, name)) => (valid_repo(repo) && valid_name(name)).then_some((Some(repo), name)),
        None => valid_name(target).then_some((None, target)),
    }
}

/// Package groups (`kde-applications`, `pro-audio`, ...).
pub fn valid_group(group: &str) -> bool {
    valid_name(group)
}

/// Search text: no control characters, bounded length. pacman treats it as a regex,
/// so the caller passes it after `--` and the regex can never become an option.
pub fn valid_query(q: &str) -> bool {
    let q = q.trim();
    !q.is_empty() && q.chars().count() <= 80 && !q.chars().any(char::is_control)
}

/// Packages Appmenu never removes, even if pacman would allow it.
pub const PROTECTED: [&str; 24] = [
    "base",
    "base-devel",
    "filesystem",
    "glibc",
    "pacman",
    "pacman-mirrorlist",
    "archlinux-keyring",
    "cachyos-keyring",
    "cachyos-mirrorlist",
    "cachyos-v3-mirrorlist",
    "cachyos-v4-mirrorlist",
    "cachyos-settings",
    "systemd",
    "systemd-libs",
    "sudo",
    "bash",
    "coreutils",
    "linux-firmware",
    "mkinitcpio",
    "grub",
    "limine",
    "efibootmgr",
    "networkmanager",
    "plasma-desktop",
];

/// Kernels (`linux`, `linux-cachyos`, `linux-lts`, ...) are protected as well.
pub fn is_protected(name: &str) -> bool {
    PROTECTED.contains(&name)
        || name == "linux"
        || (name.starts_with("linux-")
            && !name.ends_with("-headers")
            && !name.ends_with("-docs")
            && !name.contains("firmware-")
            && !name.starts_with("linux-tools"))
}

/// Repositories that come from CachyOS (optimized builds).
pub fn is_cachyos_repo(repo: &str) -> bool {
    repo.starts_with("cachyos")
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchItem {
    pub repo: String,
    pub name: String,
    pub version: String,
    pub description: String,
    pub groups: Vec<String>,
    pub installed: bool,
}

impl SearchItem {
    pub fn to_json(&self) -> Value {
        json!({
            "id": format!("pkg:{}/{}", self.repo, self.name),
            "name": self.name,
            "nm": self.name,
            "source": "repo",
            "repo": self.repo,
            "cachyos": is_cachyos_repo(&self.repo),
            "ver": self.version,
            "summary": self.description,
            "groups": self.groups,
            "installed": self.installed,
        })
    }
}

/// `pacman -Ss --color never -- <regex>`:
/// ```text
/// extra/gimp 3.2.8-2 (group) [installed]
///     GNU Image Manipulation Program
/// ```
pub fn parse_search(out: &str, max: usize) -> Vec<SearchItem> {
    let mut items: Vec<SearchItem> = Vec::new();
    for line in out.lines() {
        if line.starts_with(char::is_whitespace) {
            if let Some(last) = items.last_mut() {
                if last.description.is_empty() {
                    last.description = line.trim().chars().take(300).collect();
                }
            }
            continue;
        }
        if items.len() >= max {
            break;
        }
        let mut words = line.split_whitespace();
        let (Some(full), Some(version)) = (words.next(), words.next()) else {
            continue;
        };
        let Some((repo, name)) = full.split_once('/') else {
            continue;
        };
        if !valid_repo(repo) || !valid_name(name) {
            continue;
        }
        let rest: String = words.collect::<Vec<_>>().join(" ");
        let groups = rest
            .split_once('(')
            .and_then(|(_, r)| r.split_once(')'))
            .map(|(g, _)| {
                g.split_whitespace()
                    .filter(|g| valid_group(g))
                    .map(str::to_string)
                    .collect()
            })
            .unwrap_or_default();
        items.push(SearchItem {
            repo: repo.to_string(),
            name: name.to_string(),
            version: version.chars().take(60).collect(),
            description: String::new(),
            groups,
            installed: rest.contains("[installed"),
        });
    }
    items
}

/// One block of `pacman -Si`/`-Qi`: `Key : value` lines, continuation lines indented.
/// `pacman -Si` prints one block per repository that carries a package; CachyOS
/// mirrors `extra`, so listings showed every package twice. Keeps the first
/// block per name: the repository `pacman -S` would actually install from.
pub fn first_per_name(blocks: Vec<BTreeMap<String, String>>) -> Vec<BTreeMap<String, String>> {
    let mut seen = std::collections::HashSet::new();
    blocks
        .into_iter()
        .filter(|b| seen.insert(b.get("Name").cloned().unwrap_or_default()))
        .collect()
}

pub fn parse_info(out: &str) -> Vec<BTreeMap<String, String>> {
    let mut blocks = Vec::new();
    let mut current: BTreeMap<String, String> = BTreeMap::new();
    let mut last_key = String::new();
    for line in out.lines() {
        if line.trim().is_empty() {
            if !current.is_empty() {
                blocks.push(std::mem::take(&mut current));
            }
            continue;
        }
        if line.starts_with(char::is_whitespace) {
            if let Some(v) = current.get_mut(&last_key) {
                if v.len() < 4000 {
                    v.push('\n');
                    v.push_str(line.trim());
                }
            }
            continue;
        }
        if let Some((key, value)) = line.split_once(" : ") {
            last_key = key.trim().to_string();
            current.insert(last_key.clone(), value.trim().to_string());
        }
    }
    if !current.is_empty() {
        blocks.push(current);
    }
    blocks
}

fn none_to_empty(value: Option<&String>) -> Vec<String> {
    match value.map(String::as_str) {
        None | Some("None") => Vec::new(),
        Some(v) => v.split_whitespace().take(200).map(str::to_string).collect(),
    }
}

fn https(value: Option<&String>) -> Option<String> {
    value
        .filter(|v| {
            v.starts_with("https://") && !v.chars().any(|c| c.is_whitespace() || c.is_control())
        })
        .map(|v| v.chars().take(400).collect())
}

/// Turns one `pacman -Si` block into the detail JSON the store shows.
pub fn info_json(block: &BTreeMap<String, String>, installed: bool) -> Option<Value> {
    let name = block.get("Name").filter(|n| valid_name(n))?;
    let repo = block
        .get("Repository")
        .filter(|r| valid_repo(r))
        .cloned()
        .unwrap_or_else(|| "local".into());
    let optional: Vec<String> = block
        .get("Optional Deps")
        .map(|v| {
            v.lines()
                .filter(|l| *l != "None")
                .take(40)
                .map(|l| l.chars().take(160).collect())
                .collect()
        })
        .unwrap_or_default();
    let licenses = none_to_empty(block.get("Licenses"));
    let free = !licenses.is_empty()
        && licenses.iter().all(|l| {
            !l.to_ascii_lowercase().contains("custom")
                && !l.contains("LicenseRef")
                && l != "unknown"
        });
    let get = |k: &str| block.get(k).cloned().unwrap_or_default();
    Some(json!({
        "id": format!("pkg:{repo}/{name}"),
        "name": name,
        "nm": name,
        "source": "repo",
        "repo": repo,
        "cachyos": is_cachyos_repo(&repo),
        "version": get("Version"),
        "summary": get("Description"),
        "homepage": https(block.get("URL")),
        "license": licenses.join(" "),
        "free": free,
        "groups": none_to_empty(block.get("Groups")),
        "depends": none_to_empty(block.get("Depends On")),
        "optional": optional,
        "downloadSize": get("Download Size"),
        "installedSize": get("Installed Size"),
        "packager": get("Packager"),
        "buildDate": get("Build Date"),
        "installed": installed,
        "protected": is_protected(name),
    }))
}

/// `pacman -Q` / `-Qe` / `-Qm`: `name version` per line.
pub fn parse_list(out: &str) -> Vec<(String, String)> {
    out.lines()
        .filter_map(|l| {
            let mut w = l.split_whitespace();
            let name = w.next().filter(|n| valid_name(n))?;
            let ver = w.next().unwrap_or("").chars().take(60).collect();
            Some((name.to_string(), ver))
        })
        .collect()
}

/// `checkupdates`, `pacman -Qu` and `paru -Qua`: `name old -> new` (paru may append `[ignored]`).
pub fn parse_updates(out: &str) -> Vec<(String, String, String)> {
    out.lines()
        .filter_map(|l| {
            let w: Vec<&str> = l.split_whitespace().collect();
            if w.len() < 4 || w[2] != "->" || !valid_name(w[0]) {
                return None;
            }
            Some((
                w[0].to_string(),
                w[1].chars().take(60).collect(),
                w[3].chars().take(60).collect(),
            ))
        })
        .collect()
}

/// `pacman -Sg <group>`: `group package` per line.
pub fn parse_group(out: &str, group: &str) -> Vec<String> {
    out.lines()
        .filter_map(|l| {
            let mut w = l.split_whitespace();
            (w.next() == Some(group)).then_some(())?;
            w.next().filter(|n| valid_name(n)).map(str::to_string)
        })
        // One line per repository that has the group (CachyOS mirrors extra).
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .take(500)
        .collect()
}

/// `.desktop` files of a package from `pacman -Qlq`, as desktop IDs for launching.
pub fn desktop_ids(out: &str) -> Vec<String> {
    out.lines()
        .filter_map(|l| l.strip_prefix("/usr/share/applications/"))
        .filter(|f| !f.contains('/') && f.ends_with(".desktop"))
        .map(|f| f.trim_end_matches(".desktop"))
        .filter(|f| {
            !f.is_empty()
                && f.bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
        })
        .map(str::to_string)
        .take(10)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const SEARCH: &str = "extra/gimp 3.2.8-2\n    GNU Image Manipulation Program\nextra/gimp-help-bg 3.2.0-2 (gimp-help)\n    Bulgarian help files for Gimp\ncachyos/octopi 0.19.0-2 [installed: 0.18.0-1]\n    A powerful Pacman frontend using Qt libs\ncore/bash 5.3.20-1 [installed]\n    The GNU Bourne Again shell\nbad line\n-x/evil 1\n    nope\n";

    #[test]
    fn search_output_is_parsed() {
        let items = parse_search(SEARCH, 50);
        assert_eq!(items.len(), 4);
        assert_eq!(items[0].name, "gimp");
        assert_eq!(items[0].description, "GNU Image Manipulation Program");
        assert_eq!(items[1].groups, ["gimp-help"]);
        assert!(items[2].installed && is_cachyos_repo(&items[2].repo));
        assert!(items[3].installed);
        assert_eq!(items[3].to_json()["id"], "pkg:core/bash");
        assert_eq!(parse_search(SEARCH, 1).len(), 1);
    }

    #[test]
    fn info_blocks_and_continuations_are_parsed() {
        let out = "Repository      : extra\nName            : gimp\nVersion         : 3.2.8-2\nDescription     : GNU Image Manipulation Program\nURL             : https://www.gimp.org/\nLicenses        : GPL-3.0-or-later\nGroups          : None\nDepends On      : babl  gegl\nOptional Deps   : alsa-lib: for MIDI\n                  gvfs: for HTTP/S support\nDownload Size   : 23.82 MiB\n\nRepository      : core\nName            : linux\nLicenses        : custom\n";
        let blocks = parse_info(out);
        assert_eq!(blocks.len(), 2);
        let v = info_json(&blocks[0], false).unwrap();
        assert_eq!(v["homepage"], "https://www.gimp.org/");
        assert_eq!(v["depends"], json!(["babl", "gegl"]));
        assert_eq!(v["optional"].as_array().unwrap().len(), 2);
        assert_eq!(v["free"], true);
        assert_eq!(v["groups"], json!([]));
        let k = info_json(&blocks[1], true).unwrap();
        assert_eq!(k["protected"], true);
        assert_eq!(k["free"], false);
    }

    #[test]
    fn names_reject_options_paths_and_shell() {
        for ok in ["gimp", "lib32-mesa", "gtk+", "python3.12", "noto-fonts@2"] {
            assert!(valid_name(ok), "{ok}");
        }
        for bad in [
            "", "-Syu", "../x", "a b", "a;b", "Gimp", "$(x)", ".hidden", "a/b",
        ] {
            assert!(!valid_name(bad), "{bad}");
        }
        assert!(valid_repo("cachyos-extra-v3") && !valid_repo("--config"));
        assert_eq!(split_target("gimp"), Some((None, "gimp")));
        assert_eq!(split_target("extra/gimp"), Some((Some("extra"), "gimp")));
        for bad in [
            "/gimp",
            "extra/",
            "-x/gimp",
            "extra/-Syu",
            "a/b/c",
            "ex tra/gimp",
        ] {
            assert_eq!(split_target(bad), None, "{bad}");
        }
        assert!(!valid_query("\n") && valid_query("gimp"));
    }

    #[test]
    fn kernels_and_base_are_protected() {
        for p in [
            "linux",
            "linux-cachyos",
            "linux-lts",
            "glibc",
            "pacman",
            "sudo",
        ] {
            assert!(is_protected(p), "{p}");
        }
        for p in ["gimp", "linux-cachyos-headers", "linux-tools-meta"] {
            assert!(!is_protected(p), "{p}");
        }
    }

    #[test]
    fn lists_updates_groups_and_desktop_files() {
        assert_eq!(
            parse_list("bash 5.3-1\ngimp 3.2\n")[1],
            ("gimp".into(), "3.2".into())
        );
        let up = parse_updates("gimp 3.2.7-1 -> 3.2.8-2\nparu-bin 2.0 -> 2.1 [ignored]\nnoise\n");
        assert_eq!(up.len(), 2);
        assert_eq!(up[0].2, "3.2.8-2");
        assert_eq!(
            parse_group(
                "kde-applications dolphin\nkde-applications kate\nother x\n",
                "kde-applications"
            ),
            ["dolphin", "kate"]
        );
        let ids = desktop_ids("/usr/bin/gimp\n/usr/share/applications/gimp.desktop\n/usr/share/applications/sub/x.desktop\n");
        assert_eq!(ids, ["gimp"]);
    }

    #[test]
    fn listings_keep_the_repository_pacman_installs_from() {
        let out = "Repository : cachyos-extra-v3\nName : gwenview\n\nRepository : extra\nName : gwenview\n\nRepository : extra\nName : krita\n";
        let blocks = first_per_name(parse_info(out));
        assert_eq!(blocks.len(), 2);
        assert_eq!(blocks[0]["Repository"], "cachyos-extra-v3");
        assert_eq!(blocks[1]["Name"], "krita");
    }

    #[test]
    fn groups_list_each_package_once() {
        let out = "kde-graphics gwenview\nkde-graphics arianna\nkde-graphics gwenview\n";
        assert_eq!(parse_group(out, "kde-graphics"), ["arianna", "gwenview"]);
    }
}
