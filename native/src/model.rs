//! App entries as the backend reports them (Flathub, pacman repos, AUR, WinGet).
use serde_json::Value;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    Flathub,
    Repo,
    Aur,
    Winget,
}

impl Source {
    pub fn key(self) -> &'static str {
        match self {
            Source::Flathub => "flathub",
            Source::Repo => "repo",
            Source::Aur => "aur",
            Source::Winget => "winget",
        }
    }

    pub fn is_pkg(self) -> bool {
        matches!(self, Source::Repo | Source::Aur)
    }
}

#[derive(Debug, Clone)]
pub struct AppItem {
    /// Backend id: Flatpak app id, `pkg:repo/name`, `aur:name` or WinGet id.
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
    pub repo: String,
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
        let source = match v.get("source").and_then(Value::as_str) {
            Some("repo") => Source::Repo,
            Some("aur") => Source::Aur,
            Some("flathub") | Some("flatpak") => Source::Flathub,
            _ => default,
        };
        let name = Some(s(v, "name"))
            .filter(|n| !n.is_empty() && source.is_pkg())
            .unwrap_or_else(|| {
                if source.is_pkg() {
                    id.rsplit('/')
                        .next()
                        .unwrap_or(&id)
                        .trim_start_matches("aur:")
                        .to_string()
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
            repo: s(v, "repo"),
            id,
        })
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
    fn rejects_non_https_icons() {
        let a = AppItem::from_value(
            &json!({"id": "x", "icon": "http://evil/x.png"}),
            Source::Flathub,
        )
        .unwrap();
        assert!(a.icon.is_none());
    }
}
