//! Linux Flatpak command policy. Not yet registered as Tauri commands.
//! Execution must use an absolute trusted executable, never a shell.
mod id;

use std::collections::HashSet;

#[derive(Debug, PartialEq, Eq)]
pub enum Action {
    Search(String),
    Details(String),
    Permissions(String),
    Installed,
    Install(Vec<String>),
    Launch(String),
    Uninstall(String),
}

/// Authorization comes from backend session state, never frontend assertions.
#[derive(Default)]
pub struct Session {
    discovered: HashSet<String>,
    installed: HashSet<String>,
}

impl Session {
    /// Call only after a successful, validated response from the trusted remote.
    pub fn remember_discovered(&mut self, ids: &[String]) -> Result<(), String> {
        validate_ids(ids)?;
        if self.discovered.union(&ids.iter().cloned().collect()).count() > 512 {
            return Err("Session catalog limit reached".into());
        }
        self.discovered.extend(ids.iter().cloned());
        Ok(())
    }

    /// Replace the snapshot only after a successful user-installation query.
    pub fn replace_installed(&mut self, ids: &[String]) -> Result<(), String> {
        validate_ids(ids)?;
        self.installed = ids.iter().cloned().collect();
        Ok(())
    }

    /// Side effects require separate explicit confirmation by the caller.
    /// These arguments alone are not authorization to spawn a process.
    pub fn arguments(&self, action: &Action, confirmed: bool) -> Result<Vec<String>, String> {
        let strings = |v: &[&str]| v.iter().map(|s| (*s).to_string()).collect::<Vec<_>>();
        let (mut args, ids, allowed) = match action {
            Action::Search(q) => {
                let q = q.trim();
                if q.is_empty() || q.chars().count() > 80 || q.starts_with('-') || q.chars().any(char::is_control) {
                    return Err("Invalid search query".into());
                }
                let mut a = strings(&["search", "--user", "--columns=application,name,version,remotes"]);
                a.push(q.to_string());
                return Ok(a);
            }
            Action::Installed => return Ok(strings(&["list", "--user", "--app", "--columns=application,origin,version"])),
            Action::Details(id) => (strings(&["remote-info", "--user", "flathub"]), vec![id.clone()], &self.discovered),
            Action::Permissions(id) => (strings(&["remote-info", "--user", "--show-metadata", "flathub"]), vec![id.clone()], &self.discovered),
            Action::Install(ids) => {
                if !confirmed { return Err("Installation needs explicit confirmation".into()); }
                if ids.is_empty() || ids.len() > 10 { return Err("Invalid installation selection".into()); }
                (strings(&["install", "--user", "--noninteractive", "--assumeyes", "flathub"]), ids.clone(), &self.discovered)
            }
            Action::Launch(id) => {
                if !confirmed { return Err("Launch needs explicit confirmation".into()); }
                (strings(&["run", "--user"]), vec![id.clone()], &self.installed)
            }
            Action::Uninstall(id) => {
                if !confirmed { return Err("Removal needs explicit confirmation".into()); }
                (strings(&["uninstall", "--user", "--noninteractive", "--assumeyes"]), vec![id.clone()], &self.installed)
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
    if ids.len() > 4096 || ids.iter().any(|id| !id::valid_app_id(id)) {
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
    fn all_operations_are_user_scoped() {
        let s = ready();
        for a in [Action::Search("paint".into()), Action::Details("org.kde.krita".into()), Action::Permissions("org.kde.krita".into()), Action::Installed, Action::Install(vec!["org.kde.krita".into()]), Action::Launch("org.videolan.VLC".into()), Action::Uninstall("org.videolan.VLC".into())] {
            let args = s.arguments(&a, true).unwrap();
            assert!(args.iter().any(|a| a == "--user"));
            assert!(!args.iter().any(|a| a == "--system" || a == "sudo"));
        }
    }
    #[test]
    fn side_effects_need_confirmation() {
        let s = ready();
        for a in [Action::Install(vec!["org.kde.krita".into()]), Action::Launch("org.videolan.VLC".into()), Action::Uninstall("org.videolan.VLC".into())] {
            assert!(s.arguments(&a, false).is_err());
        }
    }
    #[test]
    fn discovery_is_not_installation_and_unknown_ids_fail() {
        let s = ready();
        assert!(s.arguments(&Action::Launch("org.kde.krita".into()), true).is_err());
        assert!(s.arguments(&Action::Install(vec!["org.example.Unknown".into()]), true).is_err());
        assert!(s.arguments(&Action::Install(vec![]), true).is_err());
        assert!(s.arguments(&Action::Install(vec!["org.kde.krita".into(); 2]), true).is_err());
    }
    #[test]
    fn queries_reject_options_and_control_characters() {
        for q in ["", "--system", "paint\n"] {
            assert!(ready().arguments(&Action::Search(q.into()), false).is_err());
        }
    }
    #[test]
    fn invalid_snapshot_does_not_replace_valid_state() {
        let mut s = ready();
        assert!(s.replace_installed(&["--system".into()]).is_err());
        assert!(s.arguments(&Action::Launch("org.videolan.VLC".into()), true).is_ok());
    }
}
