//! App entries as the backend reports them (Flathub, pacman repos, AUR,
//! WinGet, Scoop, Chocolatey).
use serde_json::Value;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    Flathub,
    Repo,
    Aur,
    Winget,
    Scoop,
    Choco,
}

impl Source {
    pub fn key(self) -> &'static str {
        match self {
            Source::Flathub => "flathub",
            Source::Repo => "repo",
            Source::Aur => "aur",
            Source::Winget => "winget",
            Source::Scoop => "scoop",
            Source::Choco => "choco",
        }
    }

    /// pacman/AUR packages: installed in a terminal, never from the app.
    pub fn is_pkg(self) -> bool {
        matches!(self, Source::Repo | Source::Aur)
    }

    /// Sources whose backend commands take a package name, not the id.
    fn by_name(self) -> bool {
        matches!(
            self,
            Source::Repo | Source::Aur | Source::Scoop | Source::Choco
        )
    }

    fn from_key(key: &str) -> Option<Self> {
        Some(match key {
            "repo" => Source::Repo,
            "aur" => Source::Aur,
            "flathub" | "flatpak" => Source::Flathub,
            "winget" => Source::Winget,
            "scoop" => Source::Scoop,
            "choco" => Source::Choco,
            _ => return None,
        })
    }
}

#[derive(Debug, Clone)]
pub struct AppItem {
    /// Backend id: Flatpak app id, `pkg:repo/name`, `aur:name`, WinGet id,
    /// `scoop:bucket/name` or `choco:name`.
    pub id: String,
    /// Package name for pacman/AUR, otherwise the id.
    pub name: String,
    pub title: String,
    pub developer: String,
    pub summary: String,
    pub icon: Option<String>,
    pub verified: bool,
    pub free: Option<bool>,
    pub source: Source,
    pub version: String,
    pub installed: bool,
    pub cachyos: bool,
    /// pacman repository or Scoop bucket.
    pub repo: String,
    /// Newer version on the updates page.
    pub available: String,
    /// The same app from other sources (merged search results, Linux).
    pub also: Vec<AppItem>,
}

fn s(v: &Value, k: &str) -> String {
    v.get(k)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string()
}

impl AppItem {
    pub fn from_value(v: &Value, default: Source) -> Option<Self> {
        let id = s(v, "id");
        if id.is_empty() {
            return None;
        }
        let source = v
            .get("source")
            .and_then(Value::as_str)
            .and_then(Source::from_key)
            .unwrap_or(default);
        let name = Some(s(v, "name"))
            .filter(|n| !n.is_empty() && source.by_name())
            .unwrap_or_else(|| {
                if source.by_name() {
                    id.rsplit(['/', ':']).next().unwrap_or(&id).to_string()
                } else {
                    id.clone()
                }
            });
        let title = [s(v, "nm"), s(v, "name")]
            .into_iter()
            .find(|t| !t.is_empty())
            .unwrap_or_else(|| name.clone());
        Some(Self {
            name,
            title,
            developer: [s(v, "developer"), s(v, "maintainer")]
                .into_iter()
                .find(|t| !t.is_empty())
                .unwrap_or_default(),
            summary: s(v, "summary"),
            icon: Some(s(v, "icon")).filter(|i| i.starts_with("https://")),
            verified: v.get("verified").and_then(Value::as_bool).unwrap_or(false),
            free: v.get("free").and_then(Value::as_bool),
            source,
            version: [s(v, "ver"), s(v, "version")]
                .into_iter()
                .find(|t| !t.is_empty())
                .unwrap_or_default(),
            installed: v.get("installed").and_then(Value::as_bool).unwrap_or(false),
            cachyos: v.get("cachyos").and_then(Value::as_bool).unwrap_or(false),
            repo: [s(v, "repo"), s(v, "bucket")]
                .into_iter()
                .find(|t| !t.is_empty())
                .unwrap_or_default(),
            available: s(v, "available"),
            also: v
                .get("also")
                .and_then(Value::as_array)
                .map(|l| {
                    l.iter()
                        .filter_map(|x| Self::from_value(x, Source::Repo))
                        .collect()
                })
                .unwrap_or_default(),
            id,
        })
    }

    /// Merges entries that name the same app (same rules as the CLI and the desktop app).
    pub fn merged(items: &[AppItem]) -> Vec<AppItem> {
        let values: Vec<Value> = items
            .iter()
            .map(|a| {
                serde_json::json!({
                    "id": a.id, "nm": a.title, "name": a.name, "source": a.source.key(),
                    "repo": a.repo, "installed": a.installed, "ver": a.version,
                })
            })
            .collect();
        appmenu_cli::merge::merge(&values)
            .iter()
            .filter_map(|v| {
                let id = v["id"].as_str()?;
                let mut a = items.iter().find(|a| a.id == id)?.clone();
                a.also = v["also"]
                    .as_array()
                    .map(|l| {
                        l.iter()
                            .filter_map(|x| {
                                items
                                    .iter()
                                    .find(|b| Some(b.id.as_str()) == x["id"].as_str())
                            })
                            .cloned()
                            .collect()
                    })
                    .unwrap_or_default();
                Some(a)
            })
            .collect()
    }

    pub fn list(v: &Value, default: Source) -> Vec<Self> {
        v.get("items")
            .and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .filter_map(|x| Self::from_value(x, default))
                    .collect()
            })
            .unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn parses_flathub_and_pkg_entries() {
        let v = json!({"items": [
            {"id": "org.gimp.GIMP", "nm": "GIMP", "developer": "The GIMP team", "free": true, "verified": true, "icon": "https://dl.flathub.org/x.png"},
            {"id": "pkg:extra/gimp", "name": "gimp", "nm": "gimp", "source": "repo", "repo": "extra", "ver": "3.2.8-2"},
            {"id": "aur:paru-bin", "name": "paru-bin", "source": "aur", "free": null},
            {"id": "arch-install-scripts", "nm": "", "source": "repo", "installed": true},
            {"nm": "missing id"}
        ]});
        let l = AppItem::list(&v, Source::Flathub);
        assert_eq!(l.len(), 4);
        assert_eq!(l[0].source, Source::Flathub);
        assert!(l[0].verified && l[0].free == Some(true));
        assert_eq!(l[1].name, "gimp");
        assert_eq!(l[1].source, Source::Repo);
        assert_eq!(l[2].name, "paru-bin");
        assert_eq!(l[2].free, None);
        assert_eq!(l[3].title, "arch-install-scripts");
        assert!(l[3].installed);
    }

    #[test]
    fn merges_the_same_app_from_flathub_and_repo() {
        let mut l = AppItem::list(
            &json!({"items": [{"id": "org.gimp.GIMP", "nm": "GNU Image Manipulation Program"}]}),
            Source::Flathub,
        );
        l.extend(AppItem::list(
            &json!({"items": [
                {"id": "pkg:extra/gimp", "name": "gimp", "source": "repo", "repo": "extra"},
                {"id": "pkg:extra/krita", "name": "krita", "source": "repo", "repo": "extra"}
            ]}),
            Source::Repo,
        ));
        let m = AppItem::merged(&l);
        assert_eq!(m.len(), 2);
        assert_eq!(m[0].id, "org.gimp.GIMP");
        assert_eq!(m[0].also[0].id, "pkg:extra/gimp");
        assert!(m[1].also.is_empty());
    }

    #[test]
    fn parses_windows_sources() {
        let v = json!({"items": [
            {"id": "Mozilla.Firefox", "nm": "Mozilla Firefox", "ver": "133.0", "source": "winget"},
            {"id": "scoop:extras/everything", "name": "everything", "nm": "everything", "ver": "1.4", "source": "scoop", "bucket": "extras"},
            {"id": "choco:git", "name": "git", "nm": "git", "ver": "2.47.0", "available": "2.47.1", "source": "choco"},
            {"id": "scoop:main/7zip", "source": "scoop"}
        ]});
        let l = AppItem::list(&v, Source::Flathub);
        assert_eq!(l.len(), 4);
        assert_eq!(l[0].source, Source::Winget);
        assert_eq!(l[0].name, "Mozilla.Firefox");
        assert_eq!(l[1].source, Source::Scoop);
        assert_eq!(
            (l[1].name.as_str(), l[1].repo.as_str()),
            ("everything", "extras")
        );
        assert_eq!(l[2].source, Source::Choco);
        assert_eq!(
            (l[2].version.as_str(), l[2].available.as_str()),
            ("2.47.0", "2.47.1")
        );
        assert_eq!(l[3].name, "7zip");
        assert!(!Source::Scoop.is_pkg() && !Source::Choco.is_pkg());
    }

    #[test]
    fn rejects_non_https_icons() {
        let a = AppItem::from_value(
            &json!({"id": "x", "icon": "http://evil/x.png"}),
            Source::Flathub,
        )
        .unwrap();
        assert!(a.icon.is_none());
    }
}
