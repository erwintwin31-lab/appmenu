//! Authorization and argument construction for Flatpak. Never spawns processes.
use super::id::valid_app_id;
use std::collections::HashSet;

pub const REMOTE_NAME: &str = "flathub";
pub const REMOTE_URL: &str = "https://dl.flathub.org/repo/flathub.flatpakrepo";

#[derive(Debug, PartialEq, Eq)]
pub enum Action {
    Version,
    Remotes,
    AddRemote,
    Search(String),
    Permissions(String),
    Installed,
    /// Read-only listing of system-wide apps, so the store can show them as installed.
    InstalledSystem,
    Updates,
    Install(Vec<String>),
    Update(Vec<String>),
    Launch(String),
    Uninstall(String),
    /// Read-only: without `--assumeyes` and without a terminal flatpak lists what
    /// it would remove and answers its own question with no.
    UnusedPreview,
    /// Read-only: runtimes of the user installation with their size.
    Runtimes,
    /// Removes the runtimes no installed app needs (pinned ones stay).
    RemoveUnused,
}

/// Authorization comes from backend session state, never from frontend claims.
#[derive(Default)]
pub struct Session {
    discovered: HashSet<String>,
    installed: HashSet<String>,
}

fn need(confirmed: bool, message: &str) -> Result<(), String> {
    if confirmed {
        Ok(())
    } else {
        Err(message.to_string())
    }
}

impl Session {
    /// Call only after a successful, validated answer from the trusted remote.
    pub fn remember_discovered(&mut self, ids: &[String]) -> Result<(), String> {
        validate_ids(ids)?;
        let fresh = ids
            .iter()
            .filter(|id| !self.discovered.contains(*id))
            .count();
        if self.discovered.len() + fresh > 512 {
            return Err("Session catalog limit reached".into());
        }
        self.discovered.extend(ids.iter().cloned());
        Ok(())
    }

    /// Replace the snapshot only after a successful query of the user installation.
    pub fn replace_installed(&mut self, ids: &[String]) -> Result<(), String> {
        validate_ids(ids)?;
        self.installed = ids.iter().cloned().collect();
        Ok(())
    }

    pub fn mark_installed(&mut self, ids: &[String]) -> Result<(), String> {
        validate_ids(ids)?;
        self.installed.extend(ids.iter().cloned());
        Ok(())
    }

    pub fn is_installed(&self, id: &str) -> bool {
        self.installed.contains(id)
    }

    pub fn clear_discovered(&mut self) {
        self.discovered.clear();
    }

    pub fn forget_installed(&mut self, id: &str) {
        self.installed.remove(id);
    }

    /// Builds arguments only. Side effects need `confirmed`, which the caller may set
    /// only after an explicit user confirmation in the interface.
    pub fn arguments(&self, action: &Action, confirmed: bool) -> Result<Vec<String>, String> {
        let strings = |v: &[&str]| v.iter().map(|s| (*s).to_string()).collect::<Vec<_>>();
        let discovered_or_installed =
            |id: &String| self.discovered.contains(id) || self.installed.contains(id);
        let installed = |id: &String| self.installed.contains(id);
        let discovered = |id: &String| self.discovered.contains(id);
        type Check<'a> = &'a dyn Fn(&String) -> bool;
        let (mut args, ids, allowed): (Vec<String>, Vec<String>, Check) = match action {
            Action::Version => return Ok(strings(&["--version"])),
            Action::Remotes => {
                return Ok(strings(&["remotes", "--user", "--columns=name,url"]));
            }
            Action::AddRemote => {
                need(confirmed, "Adding a source needs explicit confirmation")?;
                return Ok(strings(&[
                    "remote-add",
                    "--user",
                    "--if-not-exists",
                    REMOTE_NAME,
                    REMOTE_URL,
                ]));
            }
            Action::Search(q) => {
                let q = q.trim();
                if q.is_empty()
                    || q.chars().count() > 80
                    || q.starts_with('-')
                    || q.chars().any(char::is_control)
                {
                    return Err("Invalid search query".into());
                }
                let mut a = strings(&[
                    "search",
                    "--user",
                    "--columns=application,name,description,version,remotes",
                ]);
                a.push(q.to_string());
                return Ok(a);
            }
            Action::Installed => {
                return Ok(strings(&[
                    "list",
                    "--user",
                    "--app",
                    "--columns=application,origin,version",
                ]));
            }
            Action::InstalledSystem => {
                return Ok(strings(&[
                    "list",
                    "--system",
                    "--app",
                    "--columns=application,origin,version",
                ]));
            }
            Action::Updates => {
                return Ok(strings(&[
                    "remote-ls",
                    "--user",
                    "--updates",
                    "--app",
                    "--columns=application,version",
                ]));
            }
            Action::UnusedPreview => {
                return Ok(strings(&["uninstall", "--user", "--unused"]));
            }
            Action::Runtimes => {
                return Ok(strings(&[
                    "list",
                    "--user",
                    "--runtime",
                    "--columns=application,branch,size",
                ]));
            }
            Action::RemoveUnused => {
                need(confirmed, "Removal needs explicit confirmation")?;
                return Ok(strings(&[
                    "uninstall",
                    "--user",
                    "--unused",
                    "--noninteractive",
                    "--assumeyes",
                ]));
            }
            Action::Permissions(id) => (
                strings(&["remote-info", "--user", "--show-metadata", REMOTE_NAME]),
                vec![id.clone()],
                &discovered_or_installed,
            ),
            Action::Install(ids) => {
                need(confirmed, "Installation needs explicit confirmation")?;
                if ids.is_empty() || ids.len() > 10 {
                    return Err("Invalid installation selection".into());
                }
                (
                    strings(&[
                        "install",
                        "--user",
                        "--noninteractive",
                        "--assumeyes",
                        REMOTE_NAME,
                    ]),
                    ids.clone(),
                    &discovered,
                )
            }
            Action::Update(ids) => {
                need(confirmed, "Update needs explicit confirmation")?;
                if ids.is_empty() || ids.len() > 50 {
                    return Err("Invalid update selection".into());
                }
                (
                    strings(&["update", "--user", "--noninteractive", "--assumeyes"]),
                    ids.clone(),
                    &installed,
                )
            }
            Action::Launch(id) => {
                need(confirmed, "Launch needs explicit confirmation")?;
                (strings(&["run", "--user"]), vec![id.clone()], &installed)
            }
            Action::Uninstall(id) => {
                need(confirmed, "Removal needs explicit confirmation")?;
                (
                    strings(&["uninstall", "--user", "--noninteractive", "--assumeyes"]),
                    vec![id.clone()],
                    &installed,
                )
            }
        };
        validate_ids(&ids)?;
        if !ids.iter().all(allowed) {
            return Err("App is not authorized by backend session state".into());
        }
        args.extend(ids);
        Ok(args)
    }
}

fn validate_ids(ids: &[String]) -> Result<(), String> {
    if ids.len() > 4096 || ids.iter().any(|id| !valid_app_id(id)) {
        return Err("Invalid Flatpak app ID".into());
    }
    if ids.iter().collect::<HashSet<_>>().len() != ids.len() {
        return Err("Duplicate app ID".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ready() -> Session {
        let mut s = Session::default();
        s.remember_discovered(&["org.kde.krita".into()]).unwrap();
        s.replace_installed(&["org.videolan.VLC".into()]).unwrap();
        s
    }

    #[test]
    fn all_operations_except_version_are_user_scoped() {
        let s = ready();
        let actions = [
            Action::Remotes,
            Action::AddRemote,
            Action::Search("paint".into()),
            Action::Permissions("org.kde.krita".into()),
            Action::Installed,
            Action::Updates,
            Action::Install(vec!["org.kde.krita".into()]),
            Action::Update(vec!["org.videolan.VLC".into()]),
            Action::Launch("org.videolan.VLC".into()),
            Action::Uninstall("org.videolan.VLC".into()),
            Action::RemoveUnused,
        ];
        for action in actions {
            let args = s.arguments(&action, true).unwrap();
            assert!(args.iter().any(|a| a == "--user"), "{action:?}");
            assert!(!args.iter().any(|a| a == "--system" || a == "sudo"));
        }
        assert_eq!(s.arguments(&Action::Version, false).unwrap(), ["--version"]);
    }

    #[test]
    fn side_effects_need_confirmation() {
        let s = ready();
        let actions = [
            Action::AddRemote,
            Action::Install(vec!["org.kde.krita".into()]),
            Action::Update(vec!["org.videolan.VLC".into()]),
            Action::Launch("org.videolan.VLC".into()),
            Action::Uninstall("org.videolan.VLC".into()),
            Action::RemoveUnused,
        ];
        for action in actions {
            assert!(s.arguments(&action, false).is_err(), "{action:?}");
        }
    }

    #[test]
    fn the_unused_preview_can_never_remove_anything() {
        let args = ready().arguments(&Action::UnusedPreview, true).unwrap();
        assert!(!args
            .iter()
            .any(|a| a == "-y" || a == "--assumeyes" || a == "--noninteractive"));
        assert_eq!(args, ["uninstall", "--user", "--unused"]);
    }

    #[test]
    fn discovery_is_not_installation_and_unknown_ids_fail() {
        let s = ready();
        assert!(s
            .arguments(&Action::Launch("org.kde.krita".into()), true)
            .is_err());
        let unknown = Action::Install(vec!["org.example.Unknown".into()]);
        assert!(s.arguments(&unknown, true).is_err());
        assert!(s.arguments(&Action::Install(vec![]), true).is_err());
        let twice = Action::Install(vec!["org.kde.krita".into(); 2]);
        assert!(s.arguments(&twice, true).is_err());
    }

    #[test]
    fn install_uses_fixed_remote_and_flags() {
        let args = ready()
            .arguments(&Action::Install(vec!["org.kde.krita".into()]), true)
            .unwrap();
        assert_eq!(
            args,
            [
                "install",
                "--user",
                "--noninteractive",
                "--assumeyes",
                "flathub",
                "org.kde.krita"
            ]
        );
    }

    #[test]
    fn queries_reject_options_and_control_characters() {
        for q in ["", "--system", "pa\nint", "pa\u{7}int"] {
            assert!(
                ready().arguments(&Action::Search(q.into()), false).is_err(),
                "{q:?}"
            );
        }
    }

    #[test]
    fn queries_are_trimmed_before_use() {
        let args = ready()
            .arguments(&Action::Search("  paint\n".into()), false)
            .unwrap();
        assert_eq!(args.last().map(String::as_str), Some("paint"));
    }

    #[test]
    fn invalid_snapshot_does_not_replace_valid_state() {
        let mut s = ready();
        assert!(s.replace_installed(&["--system".into()]).is_err());
        assert!(s
            .arguments(&Action::Launch("org.videolan.VLC".into()), true)
            .is_ok());
    }

    #[test]
    fn installed_state_follows_install_and_removal() {
        let mut s = ready();
        s.mark_installed(&["org.kde.krita".into()]).unwrap();
        assert!(s
            .arguments(&Action::Launch("org.kde.krita".into()), true)
            .is_ok());
        s.forget_installed("org.kde.krita");
        assert!(s
            .arguments(&Action::Launch("org.kde.krita".into()), true)
            .is_err());
    }

    #[test]
    fn system_listing_is_read_only_and_never_mutates() {
        let args = ready().arguments(&Action::InstalledSystem, false).unwrap();
        assert_eq!(args[..2], ["list", "--system"]);
        for word in ["install", "uninstall", "update", "run", "remote-add"] {
            assert!(!args.iter().any(|a| a == word));
        }
    }

    #[test]
    fn updates_and_permissions_follow_installed_state() {
        let s = ready();
        assert!(s
            .arguments(&Action::Permissions("org.videolan.VLC".into()), false)
            .is_ok());
        assert!(s
            .arguments(&Action::Permissions("org.example.X".into()), false)
            .is_err());
        assert!(s
            .arguments(&Action::Update(vec!["org.kde.krita".into()]), true)
            .is_err());
        assert!(s.arguments(&Action::Update(vec![]), true).is_err());
        let args = s
            .arguments(&Action::Update(vec!["org.videolan.VLC".into()]), true)
            .unwrap();
        assert_eq!(args.last().map(String::as_str), Some("org.videolan.VLC"));
    }
}
