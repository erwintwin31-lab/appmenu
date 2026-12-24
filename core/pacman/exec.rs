//! Fixed argument lists for pacman, pkexec and AUR helpers. Every name is validated
//! and passed after `--`, programs are absolute paths, and no shell is involved.
use super::parse::{is_protected, split_target, valid_group, valid_name, valid_query};
use std::path::{Path, PathBuf};

fn find(candidates: &[&str]) -> Option<PathBuf> {
    candidates
        .iter()
        .map(Path::new)
        .find(|p| p.is_file())
        .map(Path::to_path_buf)
}

/// Programs Appmenu may call. Missing ones simply disable a feature.
#[derive(Debug, Clone, Default)]
pub struct Tools {
    pub pacman: Option<PathBuf>,
    pub pkexec: Option<PathBuf>,
    pub sudo: Option<PathBuf>,
    pub checkupdates: Option<PathBuf>,
    /// `paru` (shipped with CachyOS) or `yay`.
    pub helper: Option<PathBuf>,
    pub gtk_launch: Option<PathBuf>,
}

impl Tools {
    pub fn detect() -> Self {
        if !cfg!(target_os = "linux") {
            return Self::default();
        }
        Self {
            pacman: find(&["/usr/bin/pacman"]),
            pkexec: find(&["/usr/bin/pkexec"]),
            sudo: find(&["/usr/bin/sudo", "/usr/bin/doas"]),
            checkupdates: find(&["/usr/bin/checkupdates"]),
            helper: find(&["/usr/bin/paru", "/usr/bin/yay"]),
            gtk_launch: find(&["/usr/bin/gtk-launch", "/usr/bin/gtk4-launch"]),
        }
    }

    pub fn pacman(&self) -> Result<&Path, String> {
        self.pacman
            .as_deref()
            .ok_or_else(|| "pacman wurde nicht gefunden. Repo-Pakete gibt es nur auf Arch-basierten Systemen wie CachyOS.".into())
    }

    pub fn helper_name(&self) -> Option<String> {
        self.helper
            .as_deref()
            .and_then(Path::file_name)
            .and_then(|n| n.to_str())
            .map(str::to_string)
    }
}

/// True while another pacman process holds the database lock.
pub fn db_locked() -> bool {
    Path::new("/var/lib/pacman/db.lck").exists()
}

fn strings(parts: &[&str]) -> Vec<String> {
    parts.iter().map(|s| (*s).to_string()).collect()
}

fn names(list: &[String]) -> Result<(), String> {
    if list.is_empty() || list.len() > 20 {
        return Err("Bitte 1 bis 20 Pakete angeben.".into());
    }
    match list.iter().find(|n| !valid_name(n)) {
        Some(bad) => Err(format!(
            "Ungültiger Paketname: {}",
            bad.chars().take(60).collect::<String>()
        )),
        None => Ok(()),
    }
}

fn confirmed(yes: bool) -> Result<(), String> {
    if yes {
        Ok(())
    } else {
        Err("Diese Aktion braucht eine ausdrückliche Bestätigung.".into())
    }
}

/// Read-only queries (run as the user, never elevated).
pub enum Query<'a> {
    Search(&'a str),
    Info(&'a [String]),
    Explicit,
    Foreign,
    All,
    Files(&'a str),
    Group(&'a str),
    /// `pacman -Qu`: packages whose local sync database is newer than the installed version.
    Pending,
    /// `pacman -Slq`: names of all packages in the configured repositories.
    SyncNames,
    /// `pacman -Qdt`: installed as a dependency and needed by nothing any more.
    Orphans,
    /// `pacman -Qi`: details of installed packages.
    LocalInfo(&'a [String]),
}

pub fn query_args(q: &Query<'_>) -> Result<Vec<String>, String> {
    let mut a = strings(&["--color", "never"]);
    match q {
        Query::Search(text) => {
            if !valid_query(text) {
                return Err("Suchbegriff: 1 bis 80 Zeichen ohne Steuerzeichen.".into());
            }
            a.extend(strings(&["-Ss", "--"]));
            a.extend(text.split_whitespace().take(5).map(str::to_string));
        }
        Query::Info(list) => {
            names(list)?;
            a.extend(strings(&["-Si", "--"]));
            a.extend(list.iter().cloned());
        }
        Query::Files(name) => {
            if !valid_name(name) {
                return Err("Ungültiger Paketname.".into());
            }
            a.extend(["-Qlq".to_string(), "--".into(), (*name).to_string()]);
        }
        Query::Explicit => a.push("-Qe".into()),
        Query::Foreign => a.push("-Qm".into()),
        Query::All => a.push("-Q".into()),
        Query::Group(group) => {
            if !valid_group(group) {
                return Err("Ungültiger Gruppenname.".into());
            }
            a.extend(["-Sg".to_string(), "--".into(), (*group).to_string()]);
        }
        Query::Pending => a.push("-Qu".into()),
        Query::SyncNames => a.push("-Slq".into()),
        Query::Orphans => a.push("-Qdt".into()),
        Query::LocalInfo(list) => {
            names(list)?;
            a.extend(strings(&["-Qi", "--"]));
            a.extend(list.iter().cloned());
        }
    }
    Ok(a)
}

/// True for pacman's "nothing matched" message (`error: package 'x' was not found`,
/// `error: target not found: x`), which is no failure of pacman itself.
fn not_found(line: &str) -> bool {
    line.starts_with("error:")
        && (line.contains("was not found") || line.contains("target not found"))
}

/// The result of a read-only query. pacman exits with 1 both when nothing matched
/// (no search hit, no pending update, unknown package) and when it failed (locked or
/// broken database, bad option). Only the first case is an empty or partial result;
/// any other failure is an error and never reads as "nothing found" or "up to date".
pub fn query_output(status: Option<i32>, stdout: &str, stderr: &str) -> Result<String, String> {
    let only_not_found = stderr
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .all(not_found);
    match status {
        Some(0) => Ok(stdout.to_string()),
        Some(1) if only_not_found => Ok(stdout.to_string()),
        code => Err(format!(
            "pacman meldete einen Fehler (Code {}). {}",
            code.map_or_else(|| "-".into(), |c| c.to_string()),
            stderr.chars().take(300).collect::<String>().trim()
        )
        .trim()
        .to_string()),
    }
}

/// Install targets for `pacman -S`: `name` or `repo/name`, 1 to 20, each part
/// validated. A given repository is kept so pacman installs from exactly that one.
pub fn repo_targets(list: &[String]) -> Result<Vec<String>, String> {
    if list.is_empty() || list.len() > 20 {
        return Err("Bitte 1 bis 20 Pakete angeben.".into());
    }
    match list.iter().find(|t| split_target(t).is_none()) {
        Some(bad) => Err(format!(
            "Ungültiger Paketname: {}",
            bad.chars().take(60).collect::<String>()
        )),
        None => Ok(list.to_vec()),
    }
}

/// `pkexec /usr/bin/pacman -S --needed --noconfirm -- names`: polkit asks for the
/// admin password in its own dialog. Never `-Sy` (no partial upgrades).
pub fn install_args(
    tools: &Tools,
    list: &[String],
    yes: bool,
) -> Result<(PathBuf, Vec<String>), String> {
    confirmed(yes)?;
    names(list)?;
    let pacman = tools.pacman()?.to_string_lossy().into_owned();
    let pkexec = tools.pkexec.clone().ok_or(
        "pkexec (polkit) fehlt. Systempakete brauchen eine Admin-Bestätigung über polkit.",
    )?;
    let mut a = vec![pacman];
    a.extend(strings(&[
        "-S",
        "--needed",
        "--noconfirm",
        "--color",
        "never",
        "--",
    ]));
    a.extend(list.iter().cloned());
    Ok((pkexec, a))
}

/// `pkexec pacman -Rs --noconfirm -- name`. Kernels, base and the package manager are refused.
pub fn remove_args(tools: &Tools, name: &str, yes: bool) -> Result<(PathBuf, Vec<String>), String> {
    confirmed(yes)?;
    let argv = remove_argv(tools, name)?;
    let pkexec = tools.pkexec.clone().ok_or("pkexec (polkit) fehlt.")?;
    Ok((pkexec, argv))
}

/// `pacman -Rs --noconfirm -- <name>` without an elevation wrapper; the CLI
/// runs it through sudo/doas, the desktop app through pkexec.
pub fn remove_argv(tools: &Tools, name: &str) -> Result<Vec<String>, String> {
    if !valid_name(name) {
        return Err("Ungültiger Paketname.".into());
    }
    if is_protected(name) {
        return Err(format!("{name} ist ein Systempaket (Kernel, Basis oder Paketverwaltung) und wird von Appmenu nicht entfernt."));
    }
    let pacman = tools.pacman()?.to_string_lossy().into_owned();
    let mut a = vec![pacman];
    a.extend(strings(&[
        "-Rs",
        "--noconfirm",
        "--color",
        "never",
        "--",
        name,
    ]));
    Ok(a)
}

/// Largest number of packages one restore or clean-up passes to pacman.
const MAX_BULK: usize = 1000;

fn bulk(list: &[String]) -> Result<(), String> {
    if list.is_empty() || list.len() > MAX_BULK {
        return Err(format!("Bitte 1 bis {MAX_BULK} Pakete angeben."));
    }
    list.chunks(20).try_for_each(names)
}

/// `pacman -S --needed -- <names>` for a restored app list. Without `--noconfirm`:
/// pacman shows the whole transaction and asks.
pub fn bulk_install_argv(tools: &Tools, list: &[String]) -> Result<Vec<String>, String> {
    bulk(list)?;
    let mut a = vec![tools.pacman()?.to_string_lossy().into_owned()];
    a.extend(strings(&["-S", "--needed", "--color", "never", "--"]));
    a.extend(list.iter().cloned());
    Ok(a)
}

/// `pacman -Rs -- <names>` for orphans. One protected name refuses the call.
pub fn bulk_remove_argv(tools: &Tools, list: &[String]) -> Result<Vec<String>, String> {
    bulk(list)?;
    if let Some(name) = list.iter().find(|n| is_protected(n)) {
        return Err(format!("{name} ist ein Systempaket (Kernel, Basis oder Paketverwaltung) und wird von Appmenu nicht entfernt."));
    }
    let mut a = vec![tools.pacman()?.to_string_lossy().into_owned()];
    a.extend(strings(&["-Rs", "--color", "never", "--"]));
    a.extend(list.iter().cloned());
    Ok(a)
}

/// AUR builds run visibly in a terminal through the helper (paru/yay) as the user,
/// so its PKGBUILD review and sudo prompt stay in the user's hands.
pub fn aur_install_argv(tools: &Tools, list: &[String], yes: bool) -> Result<Vec<String>, String> {
    confirmed(yes)?;
    names(list)?;
    let helper = tools.helper.as_deref().ok_or(
        "Kein AUR-Helfer gefunden. CachyOS liefert paru mit; sonst paru oder yay installieren.",
    )?;
    let mut a = vec![helper.to_string_lossy().into_owned()];
    a.extend(strings(&["-S", "--needed", "--"]));
    a.extend(list.iter().cloned());
    Ok(a)
}

/// Full system update in a terminal: `paru -Syu` (repos + AUR) or `sudo pacman -Syu`.
pub fn system_update_argv(tools: &Tools, yes: bool) -> Result<Vec<String>, String> {
    confirmed(yes)?;
    if let Some(helper) = tools.helper.as_deref() {
        return Ok(vec![helper.to_string_lossy().into_owned(), "-Syu".into()]);
    }
    let pacman = tools.pacman()?.to_string_lossy().into_owned();
    let sudo = tools.sudo.as_deref().ok_or("sudo wurde nicht gefunden.")?;
    Ok(vec![
        sudo.to_string_lossy().into_owned(),
        pacman,
        "-Syu".into(),
    ])
}

/// `checkupdates` exits 0 (updates found) or 2 (none); anything else is a failure
/// (e.g. missing fakeroot or no network) and must not be read as "up to date".
pub fn checkupdates_succeeded(status: Option<i32>) -> bool {
    matches!(status, Some(0) | Some(2))
}

/// `checkupdates` (pacman-contrib) uses a temporary database and needs no root.
pub fn checkupdates_args() -> Vec<String> {
    Vec::new()
}

/// AUR updates from the helper (`paru -Qua`), read-only.
pub fn aur_updates_args() -> Vec<String> {
    strings(&["-Qua", "--color", "never"])
}

/// Launches a desktop entry the package owns, e.g. `gtk-launch gimp`.
pub fn launch_args(tools: &Tools, desktop_id: &str) -> Result<(PathBuf, Vec<String>), String> {
    let program = tools
        .gtk_launch
        .clone()
        .ok_or("gtk-launch fehlt. Bitte die App über das Startmenü öffnen.")?;
    if desktop_id.is_empty()
        || !desktop_id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
        || desktop_id.starts_with('-')
    {
        return Err("Ungültiger Starteintrag.".into());
    }
    Ok((program, vec![desktop_id.to_string()]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checkupdates_exit_codes() {
        assert!(checkupdates_succeeded(Some(0)));
        assert!(checkupdates_succeeded(Some(2)));
        assert!(!checkupdates_succeeded(Some(1)));
        assert!(!checkupdates_succeeded(None));
    }

    #[test]
    fn query_errors_are_not_empty_results() {
        // Nothing matched: empty result.
        assert_eq!(query_output(Some(1), "", "").unwrap(), "");
        assert_eq!(
            query_output(Some(1), "", "error: package 'nope' was not found\n").unwrap(),
            ""
        );
        assert_eq!(
            query_output(Some(1), "", "error: target not found: nope").unwrap(),
            ""
        );
        assert_eq!(query_output(Some(0), "gimp 1\n", "").unwrap(), "gimp 1\n");
        // Real failures are errors, with pacman's message.
        let locked = query_output(
            Some(1),
            "",
            "error: failed to init transaction (unable to lock database)\n",
        )
        .unwrap_err();
        assert!(locked.contains("Code 1") && locked.contains("unable to lock database"));
        assert!(query_output(
            Some(1),
            "",
            "warning: database file for 'core' does not exist"
        )
        .is_err());
        assert!(query_output(Some(1), "", "error: invalid option").is_err());
        assert!(query_output(Some(2), "", "").is_err());
        assert!(query_output(None, "", "").unwrap_err().contains("Code -"));
    }

    #[test]
    fn bulk_calls_check_every_name() {
        let t = Tools {
            pacman: Some("/usr/bin/pacman".into()),
            ..Tools::default()
        };
        let many: Vec<String> = (0..45).map(|i| format!("pkg{i}")).collect();
        let a = bulk_install_argv(&t, &many).unwrap();
        assert_eq!(
            a[..6],
            [
                "/usr/bin/pacman",
                "-S",
                "--needed",
                "--color",
                "never",
                "--"
            ]
        );
        assert_eq!(a.len(), 6 + 45);
        assert!(!a.iter().any(|x| x.contains("-Sy") || x == "--noconfirm"));
        let mut bad = many.clone();
        bad[44] = "-Syu".into();
        assert!(bulk_install_argv(&t, &bad).is_err());
        assert!(bulk_remove_argv(&t, &bad).is_err());
        bad[44] = "linux-cachyos".into();
        assert!(bulk_remove_argv(&t, &bad).is_err());
        assert_eq!(bulk_remove_argv(&t, &many).unwrap()[1], "-Rs");
        assert!(bulk_install_argv(&t, &[]).is_err());
        assert!(bulk_install_argv(&t, &vec!["a".to_string(); MAX_BULK + 1]).is_err());
    }

    #[test]
    fn repo_targets_keep_the_repository() {
        assert_eq!(
            repo_targets(&["extra/gimp".into(), "krita".into()]).unwrap(),
            ["extra/gimp", "krita"]
        );
        assert!(repo_targets(&["extra/-Syu".into()]).is_err());
        assert!(repo_targets(&["--config/gimp".into()]).is_err());
        assert!(repo_targets(&["a/b/c".into()]).is_err());
        assert!(repo_targets(&[]).is_err());
    }

    fn tools() -> Tools {
        Tools {
            pacman: Some("/usr/bin/pacman".into()),
            pkexec: Some("/usr/bin/pkexec".into()),
            sudo: Some("/usr/bin/sudo".into()),
            checkupdates: None,
            helper: Some("/usr/bin/paru".into()),
            gtk_launch: Some("/usr/bin/gtk-launch".into()),
        }
    }

    #[test]
    fn queries_put_user_text_after_double_dash() {
        let a = query_args(&Query::Search("-Syu gimp")).unwrap();
        let dd = a.iter().position(|x| x == "--").unwrap();
        assert!(a[dd + 1..].contains(&"-Syu".to_string()));
        assert!(query_args(&Query::Search("")).is_err());
        assert!(query_args(&Query::Group("--root")).is_err());
        assert!(query_args(&Query::Info(&["a;b".into()])).is_err());
    }

    #[test]
    fn installs_need_confirmation_and_never_sync() {
        let t = tools();
        assert!(install_args(&t, &["gimp".into()], false).is_err());
        let (prog, a) = install_args(&t, &["gimp".into()], true).unwrap();
        assert_eq!(prog, PathBuf::from("/usr/bin/pkexec"));
        assert_eq!(a[0], "/usr/bin/pacman");
        assert!(a.contains(&"--needed".into()) && !a.iter().any(|x| x.contains('y')));
        assert_eq!(a.last().unwrap(), "gimp");
        assert!(install_args(&t, &["../x".into()], true).is_err());
    }

    #[test]
    fn protected_packages_are_never_removed() {
        let t = tools();
        assert!(remove_args(&t, "linux-cachyos", true).is_err());
        assert!(remove_args(&t, "pacman", true).is_err());
        assert!(remove_args(&t, "gimp", false).is_err());
        assert_eq!(
            remove_args(&t, "gimp", true).unwrap().1.last().unwrap(),
            "gimp"
        );
    }

    #[test]
    fn aur_and_system_update_use_the_helper() {
        let t = tools();
        assert_eq!(
            aur_install_argv(&t, &["spotify".into()], true).unwrap(),
            ["/usr/bin/paru", "-S", "--needed", "--", "spotify"]
        );
        assert_eq!(
            system_update_argv(&t, true).unwrap(),
            ["/usr/bin/paru", "-Syu"]
        );
        let mut no_helper = t.clone();
        no_helper.helper = None;
        assert!(aur_install_argv(&no_helper, &["x".into()], true).is_err());
        assert_eq!(
            system_update_argv(&no_helper, true).unwrap(),
            ["/usr/bin/sudo", "/usr/bin/pacman", "-Syu"]
        );
        assert!(launch_args(&t, "--help").is_err());
    }
}
