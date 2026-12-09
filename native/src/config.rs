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
        };
        let back = Config::from_value(&c.to_value());
        assert_eq!(back.surface, Surface::Midnight);
        assert_eq!(back.appearance, Appearance::Light);
        assert_eq!(back.accent, "violett");
        assert_eq!(back.lang, Lang::De);
        assert!(back.aur && back.choco && !back.motion);
        assert!(!Config::from_value(&json!({})).choco);
        let bad = Config::from_value(&json!({"accent": "#evil", "surface": 3}));
        assert_eq!(bad.accent, "glas");
        assert_eq!(bad.surface, Surface::Glass);
    }
}
