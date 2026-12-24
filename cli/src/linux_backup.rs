//! App list backup and restore, e.g. for a second computer or a fresh system.
//! The file holds app and package names only: no versions, paths, user or host name.
use crate::pacman::parse as pkg_parse;
use crate::{linux_pkg, linux_store, Context, Failure, Result};
use serde_json::{json, Value};
use std::collections::BTreeSet;
use std::io::{Read, Write};
use std::path::Path;

const FORMAT: &str = "appmenu-apps";
const VERSION: u64 = 1;
const MAX_FILE: u64 = 1 << 20;
const MAX_NAMES: usize = 5000;

/// What a backup file contains. Sorted and without duplicates.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct AppList {
    pub flatpak: BTreeSet<String>,
    pub repo: BTreeSet<String>,
    pub aur: BTreeSet<String>,
}

impl AppList {
    pub fn to_value(&self) -> Value {
        json!({
            "format": FORMAT,
            "version": VERSION,
            "flatpak": self.flatpak,
            "repo": self.repo,
            "aur": self.aur,
        })
    }

    /// Reads a backup. The file may come from anywhere, so every name is checked:
    /// one bad entry refuses the whole file instead of being skipped silently.
    pub fn from_value(v: &Value) -> std::result::Result<Self, String> {
        if v["format"] != FORMAT {
            return Err("Das ist keine App-Liste von Appmenu.".into());
        }
        if v["version"].as_u64() != Some(VERSION) {
            return Err("Diese App-Liste stammt von einer anderen Appmenu-Version.".into());
        }
        let names = |key: &str, valid: fn(&str) -> bool| {
            let list = match v.get(key) {
                None => return Ok(BTreeSet::new()),
                Some(Value::Array(list)) => list,
                Some(_) => return Err(format!("App-Liste beschädigt: „{key}“ ist keine Liste.")),
            };
            if list.len() > MAX_NAMES {
                return Err(format!(
                    "App-Liste zu groß: über {MAX_NAMES} Einträge in „{key}“."
                ));
            }
            list.iter()
                .map(|n| match n.as_str() {
                    Some(s) if valid(s) => Ok(s.to_string()),
                    _ => Err(format!(
                        "App-Liste beschädigt: ungültiger Name in „{key}“: {}",
                        n.to_string().chars().take(60).collect::<String>()
                    )),
                })
                .collect::<std::result::Result<BTreeSet<_>, String>>()
        };
        Ok(Self {
            flatpak: names("flatpak", crate::flatpak::id::valid_app_id)?,
            repo: names("repo", pkg_parse::valid_name)?,
            aur: names("aur", pkg_parse::valid_name)?,
        })
    }

    pub fn is_empty(&self) -> bool {
        self.flatpak.is_empty() && self.repo.is_empty() && self.aur.is_empty()
    }
}

/// Installed apps, split into what a backup holds, plus Flatpaks from other sources.
fn installed(ctx: &Context) -> Result<(AppList, Vec<String>, Vec<String>)> {
    let mut list = AppList::default();
    let mut other = Vec::new();
    let mut notes = Vec::new();
    let text = |v: &Value, k: &str| v[k].as_str().unwrap_or_default().to_string();
    match linux_store::list(ctx) {
        Ok(v) => {
            for i in v["items"].as_array().into_iter().flatten() {
                let id = text(i, "id");
                if text(i, "origin") == "flathub" {
                    list.flatpak.insert(id);
                } else {
                    other.push(id);
                }
            }
        }
        Err(e) => notes.push(format!("Flatpak: {}", e.message)),
    }
    ctx.check()?;
    match linux_pkg::list(ctx) {
        Ok(v) => {
            for i in v["items"].as_array().into_iter().flatten() {
                let set = if i["source"] == "aur" {
                    &mut list.aur
                } else {
                    &mut list.repo
                };
                set.insert(text(i, "id"));
            }
        }
        Err(e) => notes.push(format!("Pakete: {}", e.message)),
    }
    ctx.check()?;
    Ok((list, other, notes))
}

pub fn backup(path: &Path, force: bool, ctx: &Context) -> Result<Value> {
    // Checked before the slow part; `create_new` below is what really protects the file.
    if !force && path.symlink_metadata().is_ok() {
        return Err(exists());
    }
    let (list, other, notes) = installed(ctx)?;
    // A source that failed just now must not empty its part of an existing list.
    if !notes.is_empty() && read_file(path).is_ok_and(|old| loses_a_source(&old, &list)) {
        return Err(Failure::error(format!(
            "Die vorhandene App-Liste bleibt unverändert, weil die neue unvollständig wäre. {}",
            notes.join(" ")
        )));
    }
    if list.is_empty() {
        let why = notes.join(" ");
        return Err(Failure::error(
            format!("Keine Apps zum Sichern gefunden. {why}")
                .trim()
                .to_string(),
        ));
    }
    let mut body = serde_json::to_string_pretty(&list.to_value())
        .map_err(|e| Failure::error(e.to_string()))?;
    body.push('\n');
    write_file(path, &body, force)?;
    let mut message = format!(
        "App-Liste gespeichert: {} Flatpak-Apps, {} Repo-Pakete, {} AUR-Pakete.",
        list.flatpak.len(),
        list.repo.len(),
        list.aur.len()
    );
    if !other.is_empty() {
        message.push_str(&format!(
            "\nNicht enthalten, weil nicht von Flathub: {}",
            other.join(", ")
        ));
    }
    for n in &notes {
        message.push_str(&format!("\nHinweis: {n}"));
    }
    Ok(json!({
        "kind": "backup",
        "path": path.to_string_lossy(),
        "flatpak": list.flatpak.len(),
        "repo": list.repo.len(),
        "aur": list.aur.len(),
        "skipped": other,
        "notes": notes,
        "message": message,
    }))
}

/// The old list holds Flatpak apps or packages, the new one none of that kind.
fn loses_a_source(old: &AppList, new: &AppList) -> bool {
    let packages = |l: &AppList| !l.repo.is_empty() || !l.aur.is_empty();
    (!old.flatpak.is_empty() && new.flatpak.is_empty()) || (packages(old) && !packages(new))
}

fn exists() -> Failure {
    Failure::error("Die Datei gibt es schon. Mit --force überschreiben oder anderen Namen wählen.")
}

/// Never leaves a half-written file: a new file appears complete or not at all,
/// and an existing one is only replaced once the new content is on disk.
fn write_file(path: &Path, body: &str, force: bool) -> Result<()> {
    let io = |e: std::io::Error| {
        Failure::error(format!("Die Datei konnte nicht gespeichert werden: {e}"))
    };
    let name = path
        .file_name()
        .ok_or_else(|| Failure::usage("Bitte einen Dateinamen angeben."))?;
    if path.is_dir() {
        return Err(Failure::usage(
            "Das ist ein Ordner. Bitte einen Dateinamen angeben.",
        ));
    }
    let mut tmp_name = std::ffi::OsString::from(".");
    tmp_name.push(name);
    tmp_name.push(format!(".{}.tmp", std::process::id()));
    let tmp = path.with_file_name(tmp_name);
    let write = || -> std::io::Result<()> {
        let mut f = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&tmp)?;
        f.write_all(body.as_bytes())?;
        f.sync_all()
    };
    let stored = write().and_then(|()| {
        if force {
            return std::fs::rename(&tmp, path);
        }
        // Unlike rename, a hard link never replaces an existing file.
        match std::fs::hard_link(&tmp, path) {
            Err(e) if e.kind() != std::io::ErrorKind::AlreadyExists => {
                // File systems without hard links (FAT, some network shares).
                let mut f = std::fs::OpenOptions::new()
                    .write(true)
                    .create_new(true)
                    .open(path)?;
                f.write_all(body.as_bytes())?;
                f.sync_all()
            }
            other => other,
        }
    });
    let _ = std::fs::remove_file(&tmp);
    match stored {
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => Err(exists()),
        other => other.map_err(io),
    }
}

fn read_file(path: &Path) -> Result<AppList> {
    let path = crate::resolved_file(path)?;
    let mut text = String::new();
    std::fs::File::open(path)
        .and_then(|f| f.take(MAX_FILE + 1).read_to_string(&mut text))
        .map_err(|_| Failure::error("Die App-Liste konnte nicht gelesen werden."))?;
    if text.len() as u64 > MAX_FILE {
        return Err(Failure::error("App-Liste zu groß (über 1 MiB)."));
    }
    let v: Value = serde_json::from_str(&text)
        .map_err(|_| Failure::error("Das ist keine App-Liste von Appmenu."))?;
    AppList::from_value(&v).map_err(Failure::error)
}

/// What a restore would do on this computer.
#[derive(Debug, Default, PartialEq, Eq)]
struct Plan {
    flatpak: Vec<String>,
    repo: Vec<String>,
    aur: Vec<String>,
    /// Kernels, boot loader, base: they belong to the computer, not to the app list.
    protected: Vec<String>,
    /// Not in any repository configured here.
    unavailable: Vec<String>,
}

/// `repos` is None where pacman is missing: repo and AUR names are then unavailable.
fn plan(
    wanted: &AppList,
    here: &AppList,
    all: &BTreeSet<String>,
    repos: Option<&BTreeSet<String>>,
) -> Plan {
    let mut p = Plan {
        flatpak: wanted.flatpak.difference(&here.flatpak).cloned().collect(),
        ..Plan::default()
    };
    // `all` also holds packages that are only here as a dependency.
    for name in wanted.repo.iter().chain(&wanted.aur) {
        if all.contains(name) || p.repo.contains(name) {
            continue;
        }
        let from_aur = wanted.aur.contains(name);
        match repos {
            _ if pkg_parse::is_protected(name) => p.protected.push(name.clone()),
            Some(r) if r.contains(name) => p.repo.push(name.clone()),
            Some(_) if from_aur => p.aur.push(name.clone()),
            _ => p.unavailable.push(name.clone()),
        }
    }
    for l in [
        &mut p.repo,
        &mut p.aur,
        &mut p.protected,
        &mut p.unavailable,
    ] {
        l.sort();
        l.dedup();
    }
    p
}

pub fn restore(
    path: &Path,
    packages: bool,
    dry_run: bool,
    yes: bool,
    ctx: &Context,
) -> Result<Value> {
    linux_store::refuse_root()?;
    let wanted = read_file(path)?;
    let (here, other, notes) = installed(ctx)?;
    let mut here = here;
    // An app from another source is still installed; do not offer it twice.
    here.flatpak.extend(other);
    let (all, repos) = linux_pkg::known_packages(ctx)?;
    let mut p = plan(&wanted, &here, &all, repos.as_ref());
    let mut overview = plan_text(&p, packages);
    // Without this, apps of an unreadable source would silently look missing.
    for n in &notes {
        overview.push_str(&format!("Hinweis: {n}\n"));
    }
    eprint!("{}", crate::terminal_text(&overview));
    let result = |p: &Plan, installed: &[String], failed: &[String], message: &str| {
        json!({
            "kind": "restore", "dry_run": dry_run, "message": message,
            "flatpak": p.flatpak, "repo": p.repo, "aur": p.aur,
            "protected": p.protected, "unavailable": p.unavailable,
            "installed": installed, "failed": failed, "notes": notes, "ok": failed.is_empty(),
        })
    };
    if dry_run {
        let m = if p.nothing_missing() {
            complete_text(&p)
        } else {
            "Nur Vorschau; nichts wurde geändert."
        };
        return Ok(result(&p, &[], &[], m));
    }
    let with_packages = packages && !p.repo.is_empty();
    if p.flatpak.is_empty() && !with_packages {
        let m = if p.nothing_missing() {
            complete_text(&p)
        } else {
            "Alle Flatpak-Apps sind schon installiert. Systempakete: siehe oben."
        };
        return Ok(result(&p, &[], &[], m));
    }
    let mut installed_now = Vec::new();
    let mut failed = Vec::new();
    if !p.flatpak.is_empty() {
        let (done, gone) = linux_store::install_available(&p.flatpak, yes, ctx)?;
        installed_now.extend(done);
        p.flatpak.retain(|id| !gone.contains(id));
        failed.extend(gone);
    }
    if with_packages {
        linux_pkg::install_repo_list(&p.repo, yes, ctx)?;
        installed_now.extend(p.repo.iter().cloned());
    }
    let mut message = format!("Wiederhergestellt: {}.", installed_now.len());
    if !failed.is_empty() {
        message.push_str(&format!(
            " Nicht mehr auf Flathub verfügbar: {}.",
            failed.join(", ")
        ));
    }
    Ok(result(&p, &installed_now, &failed, &message))
}

impl Plan {
    /// Nothing left that could be installed here.
    fn nothing_missing(&self) -> bool {
        self.flatpak.is_empty() && self.repo.is_empty() && self.aur.is_empty()
    }
}

/// The result when nothing is missing; unavailable entries must not count as installed.
fn complete_text(p: &Plan) -> &'static str {
    if p.unavailable.is_empty() {
        "Alles aus der Liste ist schon installiert."
    } else {
        "Alles, was es hier gibt, ist schon installiert. Nicht verfügbar: siehe oben."
    }
}

fn plan_text(p: &Plan, packages: bool) -> String {
    let mut out = String::new();
    let mut part = |title: &str, list: &[String], hint: &str| {
        if !list.is_empty() {
            out.push_str(&format!("{title} ({}): {}\n", list.len(), list.join(" ")));
            if !hint.is_empty() {
                out.push_str(&format!("  {hint}\n"));
            }
        }
    };
    part("Fehlende Flatpak-Apps", &p.flatpak, "");
    part(
        "Fehlende Repo-Pakete",
        &p.repo,
        if packages {
            ""
        } else {
            "Mit --packages werden sie nach Bestätigung mitinstalliert."
        },
    );
    part(
        "Fehlende AUR-Pakete",
        &p.aur,
        "Appmenu baut sie nicht automatisch. Einzeln prüfen: appmenu-cli pkg install --aur <Name>",
    );
    part(
        "Ausgelassen (Kernel, Basis, Bootloader)",
        &p.protected,
        "Sie gehören zum jeweiligen Rechner.",
    );
    part("Hier nicht verfügbar", &p.unavailable, "");
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set(l: &[&str]) -> BTreeSet<String> {
        l.iter().map(|s| s.to_string()).collect()
    }

    fn list(f: &[&str], r: &[&str], a: &[&str]) -> AppList {
        AppList {
            flatpak: set(f),
            repo: set(r),
            aur: set(a),
        }
    }

    fn dir(name: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("appmenu-backup-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn a_list_survives_the_round_trip() {
        let l = list(&["org.kde.krita"], &["gimp", "htop"], &["paru-bin"]);
        assert_eq!(AppList::from_value(&l.to_value()).unwrap(), l);
        // Only names: nothing that identifies the person or the computer.
        let keys: Vec<String> = l.to_value().as_object().unwrap().keys().cloned().collect();
        assert_eq!(keys.len(), 5, "{keys:?}");
    }

    #[test]
    fn bad_files_are_refused_as_a_whole() {
        let base = || list(&["org.kde.krita"], &["gimp"], &[]).to_value();
        for (key, bad) in [
            ("format", json!("other")),
            ("version", json!(2)),
            ("version", json!("1")),
            ("flatpak", json!(["--user"])),
            ("flatpak", json!(["org.kde.krita/x"])),
            ("repo", json!(["gimp", "-Syu"])),
            ("repo", json!(["gimp;reboot"])),
            ("repo", json!(["../etc"])),
            ("repo", json!([1])),
            ("aur", json!("spotify")),
            ("aur", json!([""])),
        ] {
            let mut v = base();
            v[key] = bad.clone();
            assert!(AppList::from_value(&v).is_err(), "{key}: {bad}");
        }
        assert!(AppList::from_value(&json!([])).is_err());
        let mut big = base();
        big["repo"] = json!(vec!["a"; MAX_NAMES + 1]);
        assert!(AppList::from_value(&big).is_err());
    }

    #[test]
    fn the_plan_only_holds_what_is_missing_and_available() {
        let wanted = list(
            &["org.kde.krita", "org.videolan.VLC"],
            &[
                "gimp",
                "htop",
                "linux-cachyos",
                "grub",
                "removed-pkg",
                "dep-only",
            ],
            &["spotify", "moved-to-repo", "local-build"],
        );
        let here = list(&["org.videolan.VLC"], &["htop"], &["local-build"]);
        let all = set(&["htop", "dep-only", "local-build"]);
        let repos = set(&[
            "gimp",
            "htop",
            "linux-cachyos",
            "grub",
            "dep-only",
            "moved-to-repo",
        ]);
        let p = plan(&wanted, &here, &all, Some(&repos));
        assert_eq!(p.flatpak, ["org.kde.krita"]);
        assert_eq!(p.repo, ["gimp", "moved-to-repo"]);
        assert_eq!(p.aur, ["spotify"]);
        assert_eq!(p.protected, ["grub", "linux-cachyos"]);
        assert_eq!(p.unavailable, ["removed-pkg"]);
        // Without pacman nothing is offered that cannot be installed.
        let p = plan(&wanted, &here, &BTreeSet::new(), None);
        assert!(p.repo.is_empty() && p.aur.is_empty());
        assert!(p.unavailable.contains(&"gimp".to_string()));
        assert!(plan(&here, &here, &all, Some(&repos)) == Plan::default());
    }

    #[test]
    fn a_failed_source_does_not_empty_an_existing_list() {
        let old = list(&["org.kde.krita"], &["gimp"], &["paru-bin"]);
        assert!(loses_a_source(&old, &list(&[], &["gimp"], &["paru-bin"])));
        assert!(loses_a_source(&old, &list(&["org.kde.krita"], &[], &[])));
        // Fewer apps, or no AUR packages any more, is a normal change.
        assert!(!loses_a_source(
            &old,
            &list(&["org.kde.kate"], &["gimp"], &[])
        ));
        // A computer without pacman can still renew its own list.
        let flatpak_only = list(&["org.kde.krita"], &[], &[]);
        assert!(!loses_a_source(&flatpak_only, &flatpak_only));
    }

    #[test]
    fn existing_files_are_kept_unless_forced() {
        let d = dir("keep");
        let f = d.join("apps.json");
        write_file(&f, "one", false).unwrap();
        assert!(write_file(&f, "two", false).is_err());
        assert_eq!(std::fs::read_to_string(&f).unwrap(), "one");
        write_file(&f, "two", true).unwrap();
        assert_eq!(std::fs::read_to_string(&f).unwrap(), "two");
        // A dangling symlink is not followed to create a file somewhere else.
        let link = d.join("link.json");
        std::os::unix::fs::symlink(d.join("elsewhere"), &link).unwrap();
        assert!(write_file(&link, "x", false).is_err());
        assert!(!d.join("elsewhere").exists());
        assert!(write_file(&d, "x", true).is_err());
        assert!(write_file(&d.join("missing/apps.json"), "x", false).is_err());
        // No temporary files stay behind.
        let mut left: Vec<_> = std::fs::read_dir(&d)
            .unwrap()
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .collect();
        left.sort();
        assert_eq!(left, ["apps.json", "link.json"]);
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn a_complete_list_says_so_and_unavailable_is_not_installed() {
        let mut p = Plan::default();
        assert!(p.nothing_missing());
        assert!(complete_text(&p).contains("Alles aus der Liste"));
        p.unavailable.push("gone".into());
        assert!(complete_text(&p).contains("Nicht verfügbar"));
        p.aur.push("x".into());
        assert!(!p.nothing_missing());
    }
}
