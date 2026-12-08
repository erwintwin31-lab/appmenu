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
    Install(Vec<String>),
    Launch(String),
    Uninstall(String),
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
        let fresh = ids.iter().filter(|id| !self.discovered.contains(*id)).count();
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

    pub fn forget_installed(&mut self, id: &str) {
        self.installed.remove(id);
    }

    /// Builds arguments only. Side effects need `confirmed`, which the caller may set
    /// only after an explicit user confirmation in the interface.
    pub fn arguments(&self, action: &Action, confirmed: bool) -> Result<Vec<String>, String> {
        let strings = |v: &[&str]| v.iter().map(|s| (*s).to_string()).collect::<Vec<_>>();
        let (mut args, ids, allowed) = match action {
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
            Action::Permissions(id) => (
                strings(&["remote-info", "--user", "--show-metadata", REMOTE_NAME]),
                vec![id.clone()],
                &self.discovered,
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
                    &self.discovered,
                )
            }
            Action::Launch(id) => {
                need(confirmed, "Launch needs explicit confirmation")?;
                (strings(&["run", "--user"]), vec![id.clone()], &self.installed)
            }
            Action::Uninstall(id) => {
                need(confirmed, "Removal needs explicit confirmation")?;
                (
                    strings(&["uninstall", "--user", "--noninteractive", "--assumeyes"]),
                    vec![id.clone()],
                    &self.installed,
                )
            }
        };
        validate_ids(&ids)?;
        if !ids.iter().all(|id| allowed.contains(id)) {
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
            Action::Install(vec!["org.kde.krita".into()]),
            Action::Launch("org.videolan.VLC".into()),
            Action::Uninstall("org.videolan.VLC".into()),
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
            Action::Launch("org.videolan.VLC".into()),
            Action::Uninstall("org.videolan.VLC".into()),
        ];
        for action in actions {
            assert!(s.arguments(&action, false).is_err(), "{action:?}");
        }
    }

    #[test]
    fn discovery_is_not_installation_and_unknown_ids_fail() {
        let s = ready();
        assert!(s.arguments(&Action::Launch("org.kde.krita".into()), true).is_err());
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
            assert!(ready().arguments(&Action::Search(q.into()), false).is_err(), "{q:?}");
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
        assert!(s.arguments(&Action::Launch("org.videolan.VLC".into()), true).is_ok());
    }

    #[test]
    fn installed_state_follows_install_and_removal() {
        let mut s = ready();
        s.mark_installed(&["org.kde.krita".into()]).unwrap();
        assert!(s.arguments(&Action::Launch("org.kde.krita".into()), true).is_ok());
        s.forget_installed("org.kde.krita");
        assert!(s.arguments(&Action::Launch("org.kde.krita".into()), true).is_err());
    }
}
