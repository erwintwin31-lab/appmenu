//! Persistent settings of the native beta (JSON in the user config folder).
use crate::i18n::Lang;
use crate::theme::{Appearance, Surface, ACCENTS};
use serde_json::{json, Value};
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct Config {
    pub surface: Surface,
    pub appearance: Appearance,
    pub accent: String,
    pub lang: Lang,
    pub aur: bool,
    /// Windows: Chocolatey is optional and needs UAC, so it is opt-in.
    pub choco: bool,
    pub motion: bool,
    /// Navigation as a floating labelled dock instead of the sidebar.
    pub dock: bool,
    /// "Run files": files the user trusts, as (path, SHA-256). A changed file asks again.
    pub run_trust: Vec<(String, String)>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            surface: Surface::Glass,
            appearance: Appearance::System,
            accent: "glas".into(),
            lang: Lang::detect(),
            aur: false,
            choco: false,
            motion: true,
            dock: false,
            run_trust: vec![],
        }
    }
}

fn path() -> Option<PathBuf> {
    directories::ProjectDirs::from("org", "appmenu", "appmenu-native")
        .map(|d| d.config_dir().join("settings.json"))
}

impl Config {
    pub fn from_value(v: &Value) -> Self {
        let d = Self::default();
        let s = |k: &str| v.get(k).and_then(Value::as_str);
        let accent = s("accent")
            .filter(|a| ACCENTS.iter().any(|x| x.0 == *a))
            .unwrap_or("glas");
        Self {
            surface: s("surface").map(Surface::from_key).unwrap_or(d.surface),
            appearance: s("appearance")
                .map(Appearance::from_key)
                .unwrap_or(d.appearance),
            accent: accent.into(),
            lang: s("lang").map(Lang::from_key).unwrap_or(d.lang),
            aur: v.get("aur").and_then(Value::as_bool).unwrap_or(false),
            choco: v.get("choco").and_then(Value::as_bool).unwrap_or(false),
            motion: v.get("motion").and_then(Value::as_bool).unwrap_or(true),
            dock: s("nav") == Some("dock"),
            run_trust: v
                .get("runTrust")
                .and_then(Value::as_object)
                .map(|m| {
                    m.iter()
                        .filter_map(|(k, h)| h.as_str().map(|h| (k.clone(), h.to_string())))
                        .filter(|(_, h)| h.len() == 64 && h.chars().all(|c| c.is_ascii_hexdigit()))
                        .take(200)
                        .collect()
                })
                .unwrap_or_default(),
        }
    }

    pub fn to_value(&self) -> Value {
        json!({
            "surface": self.surface.key(),
            "appearance": self.appearance.key(),
            "accent": self.accent,
            "lang": self.lang.key(),
            "aur": self.aur,
            "choco": self.choco,
            "motion": self.motion,
            "nav": if self.dock { "dock" } else { "sidebar" },
            "runTrust": self
                .run_trust
                .iter()
                .map(|(k, h)| (k.clone(), Value::from(h.clone())))
                .collect::<serde_json::Map<String, Value>>(),
        })
    }

    pub fn load() -> Self {
        path()
            .and_then(|p| std::fs::read(p).ok())
            .filter(|b| b.len() < 64 * 1024)
            .and_then(|b| serde_json::from_slice::<Value>(&b).ok())
            .map(|v| Self::from_value(&v))
            .unwrap_or_default()
    }

    pub fn save(&self) {
        if let Some(p) = path() {
            if let Some(dir) = p.parent() {
                let _ = std::fs::create_dir_all(dir);
            }
            let _ = std::fs::write(
                p,
                serde_json::to_vec_pretty(&self.to_value()).unwrap_or_default(),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_and_validation() {
        let c = Config {
            surface: Surface::Midnight,
            appearance: Appearance::Light,
            accent: "violett".into(),
            lang: Lang::De,
            aur: true,
            choco: true,
            motion: false,
            dock: true,
            run_trust: vec![("/home/u/Downloads/tool.AppImage".into(), "a".repeat(64))],
        };
        let back = Config::from_value(&c.to_value());
        assert_eq!(back.surface, Surface::Midnight);
        assert_eq!(back.appearance, Appearance::Light);
        assert_eq!(back.accent, "violett");
        assert_eq!(back.lang, Lang::De);
        assert!(back.aur && back.choco && !back.motion && back.dock);
        assert_eq!(back.run_trust, c.run_trust);
        // Trust entries without a valid SHA-256 are dropped.
        let junk = Config::from_value(&json!({"runTrust": {"/x.sh": "nope", "/y.sh": 3}}));
        assert!(junk.run_trust.is_empty());
        // Existing settings without the key keep the sidebar.
        assert!(!Config::from_value(&json!({})).dock);
        assert!(!Config::from_value(&json!({"nav": "weird"})).dock);
        assert!(!Config::from_value(&json!({})).choco);
        let bad = Config::from_value(&json!({"accent": "#evil", "surface": 3}));
        assert_eq!(bad.accent, "glas");
        assert_eq!(bad.surface, Surface::Glass);
    }
}
