//! Persistent settings of the native app (JSON in the user config folder).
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
    /// KDE Plasma: see-through window when a KWin blur effect covers it (#241).
    pub blur: bool,
    /// Navigation style: sidebar, icon rail, tab bar on top or bottom, or dock.
    pub nav: Nav,
    /// Sizes, corners and visible areas (the Layout tab), same keys as the web app.
    pub look: Look,
    /// Own accent colour (#rrggbb), used when `accent` is "custom".
    pub accent_color: String,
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
            blur: true,
            nav: Nav::Sidebar,
            look: Look::default(),
            accent_color: "#0078d4".into(),
            run_trust: vec![],
        }
    }
}

fn is_hex(c: &str) -> bool {
    c.len() == 7 && c.starts_with('#') && c[1..].chars().all(|x| x.is_ascii_hexdigit())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Nav {
    Sidebar,
    Rail,
    Bar,
    Bottom,
    Dock,
}

impl Nav {
    pub const ALL: [Nav; 5] = [Nav::Sidebar, Nav::Rail, Nav::Bar, Nav::Bottom, Nav::Dock];

    pub fn key(self) -> &'static str {
        match self {
            Nav::Sidebar => "sidebar",
            Nav::Rail => "rail",
            Nav::Bar => "bar",
            Nav::Bottom => "bottom",
            Nav::Dock => "dock",
        }
    }

    /// Own key ("nav"), else the web app's mode/tabs/icons (themes.js navCard).
    fn from_value(v: &Value) -> Self {
        let s = |k: &str| v.get(k).and_then(Value::as_str);
        if let Some(n) = s("nav").and_then(|k| Nav::ALL.into_iter().find(|n| n.key() == k)) {
            return n;
        }
        match (s("mode"), s("tabs")) {
            (Some("dock"), _) => Nav::Dock,
            (_, Some("bottom")) => Nav::Bottom,
            (_, Some("bar")) => Nav::Bar,
            _ if v.get("icons").and_then(Value::as_bool) == Some(true) => Nav::Rail,
            _ => Nav::Sidebar,
        }
    }
}

/// Number settings of the Layout tab: (key, min, max, default), as in src/themes.js.
pub const NUMBERS: [(&str, u16, u16, u16); 12] = [
    ("side", 140, 300, 200),
    ("hh", 48, 100, 64),
    ("pad", 8, 48, 26),
    ("gap", 4, 32, 14),
    ("cols", 1, 6, 4),
    ("ps", 18, 48, 26),
    ("pp", 4, 32, 18),
    ("wr", 0, 36, 20),
    ("cr", 0, 32, 14),
    ("br", 0, 24, 10),
    ("ir", 0, 24, 12),
    ("opacity", 45, 100, 94),
];

/// Density presets (themes.js edPreset): (name, side, pad, gap, hh, pp).
pub const DENSITY: [(&str, u16, u16, u16, u16, u16); 3] = [
    ("hub", 200, 26, 14, 64, 18),
    ("normal", 248, 30, 16, 64, 20),
    ("compact", 168, 16, 6, 52, 8),
];

/// Corner presets (themes.js edCorners): (name, window, cards, buttons, inputs).
pub const CORNERS: [(&str, u16, u16, u16, u16); 5] = [
    ("eckig", 0, 0, 0, 0),
    ("klein", 6, 6, 4, 4),
    ("mittel", 12, 12, 8, 8),
    ("gross", 20, 20, 14, 14),
    ("rund", 28, 28, 18, 18),
];

#[derive(Debug, Clone, PartialEq)]
pub struct Look {
    /// Density preset last chosen (hub, normal, compact).
    pub density: &'static str,
    /// Values of NUMBERS, same order.
    pub n: [u16; 12],
    pub rounded: bool,
    pub logo: bool,
    pub subtitle: bool,
    pub footer: bool,
}

impl Default for Look {
    fn default() -> Self {
        Self {
            density: "hub",
            n: NUMBERS.map(|x| x.3),
            rounded: true,
            logo: true,
            subtitle: true,
            footer: true,
        }
    }
}

impl Look {
    pub fn get(&self, key: &str) -> u16 {
        NUMBERS
            .iter()
            .position(|x| x.0 == key)
            .map(|i| self.n[i])
            .unwrap_or(0)
    }

    /// Sets a number, kept inside its range; unknown keys are ignored.
    pub fn set(&mut self, key: &str, value: u16) {
        if let Some(i) = NUMBERS.iter().position(|x| x.0 == key) {
            self.n[i] = value.clamp(NUMBERS[i].1, NUMBERS[i].2);
        }
    }

    pub fn density(&mut self, name: &str) {
        if let Some(&(key, side, pad, gap, hh, pp)) = DENSITY.iter().find(|d| d.0 == name) {
            self.density = key;
            for (k, v) in [
                ("side", side),
                ("pad", pad),
                ("gap", gap),
                ("hh", hh),
                ("pp", pp),
            ] {
                self.set(k, v);
            }
        }
    }

    pub fn corners(&mut self, name: &str) {
        if let Some(&(_, wr, cr, br, ir)) = CORNERS.iter().find(|c| c.0 == name) {
            for (k, v) in [("wr", wr), ("cr", cr), ("br", br), ("ir", ir)] {
                self.set(k, v);
            }
        }
    }

    fn from_value(v: &Value) -> Self {
        let mut l = Look::default();
        for (key, _, _, _) in NUMBERS {
            if let Some(x) = v.get(key).and_then(Value::as_f64).filter(|x| x.is_finite()) {
                l.set(key, x.round().clamp(0.0, 1000.0) as u16);
            }
        }
        let b = |k: &str, d: bool| v.get(k).and_then(Value::as_bool).unwrap_or(d);
        l.rounded = b("rounded", true);
        l.logo = b("logo", true);
        l.subtitle = b("subtitle", true);
        l.footer = b("footer", true);
        if let Some(d) = v
            .get("layout")
            .and_then(Value::as_str)
            .and_then(|k| DENSITY.iter().find(|d| d.0 == k))
        {
            l.density = d.0;
        }
        l
    }

    fn write(&self, v: &mut Value) {
        if let Some(m) = v.as_object_mut() {
            for (i, (key, _, _, _)) in NUMBERS.iter().enumerate() {
                m.insert((*key).into(), Value::from(self.n[i]));
            }
            m.insert("layout".into(), Value::from(self.density));
            m.insert("rounded".into(), Value::from(self.rounded));
            m.insert("logo".into(), Value::from(self.logo));
            m.insert("subtitle".into(), Value::from(self.subtitle));
            m.insert("footer".into(), Value::from(self.footer));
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
            .filter(|a| *a == "custom" || ACCENTS.iter().any(|x| x.0 == *a))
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
            blur: v.get("kdeBlur").and_then(Value::as_bool).unwrap_or(true),
            nav: Nav::from_value(v),
            look: Look::from_value(v),
            accent_color: s("accentColor")
                .filter(|c| is_hex(c))
                .unwrap_or("#0078d4")
                .to_lowercase(),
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
        let mut v = json!({
            "surface": self.surface.key(),
            "appearance": self.appearance.key(),
            "accent": self.accent,
            "lang": self.lang.key(),
            "aur": self.aur,
            "choco": self.choco,
            "motion": self.motion,
            "kdeBlur": self.blur,
            "nav": self.nav.key(),
            "accentColor": self.accent_color,
            "runTrust": self
                .run_trust
                .iter()
                .map(|(k, h)| (k.clone(), Value::from(h.clone())))
                .collect::<serde_json::Map<String, Value>>(),
        });
        self.look.write(&mut v);
        v
    }

    /// The layout file of the web app (Settings → Layout → Export), so a
    /// layout moves between the old web app and the native app unchanged.
    pub fn layout_export(&self) -> Value {
        let (mode, tabs, icons) = match self.nav {
            Nav::Sidebar => ("window", "top", false),
            Nav::Rail => ("window", "top", true),
            Nav::Bar => ("window", "bar", false),
            Nav::Bottom => ("window", "bottom", false),
            Nav::Dock => ("dock", "top", false),
        };
        let mut v = json!({
            "surface": self.surface.key(),
            "appearance": self.appearance.key(),
            "accent": self.accent,
            "accentColor": self.accent_color,
            "mode": mode,
            "tabs": tabs,
            "icons": icons,
            "motion": self.motion,
            "kdeBlur": self.blur,
            "light": matches!(self.appearance, Appearance::Light),
            "blur": 20,
        });
        self.look.write(&mut v);
        v
    }

    /// Takes over design and layout from such a file; language, stores and
    /// trusted files stay as they are.
    pub fn layout_import(&mut self, v: &Value) -> bool {
        if !v.is_object() {
            return false;
        }
        let n = Config::from_value(v);
        self.surface = n.surface;
        self.appearance = n.appearance;
        self.accent = n.accent;
        self.accent_color = n.accent_color;
        self.motion = n.motion;
        self.blur = n.blur;
        self.nav = n.nav;
        self.look = n.look;
        true
    }

    /// Settings → Layout → Reset: design and layout back to the defaults.
    pub fn layout_reset(&mut self) {
        let d = Config::default();
        self.layout_import(&d.layout_export());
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
            blur: false,
            nav: Nav::Dock,
            look: Look::default(),
            accent_color: "#123abc".into(),
            run_trust: vec![("/home/u/Downloads/tool.AppImage".into(), "a".repeat(64))],
        };
        let back = Config::from_value(&c.to_value());
        assert_eq!(back.surface, Surface::Midnight);
        assert_eq!(back.appearance, Appearance::Light);
        assert_eq!(back.accent, "violett");
        assert_eq!(back.lang, Lang::De);
        assert!(back.aur && back.choco && !back.motion && back.nav == Nav::Dock);
        assert!(!back.blur && Config::from_value(&json!({})).blur);
        assert_eq!(back.run_trust, c.run_trust);
        // Trust entries without a valid SHA-256 are dropped.
        let junk = Config::from_value(&json!({"runTrust": {"/x.sh": "nope", "/y.sh": 3}}));
        assert!(junk.run_trust.is_empty());
        // Existing settings without the key keep the sidebar.
        assert_eq!(Config::from_value(&json!({})).nav, Nav::Sidebar);
        assert_eq!(
            Config::from_value(&json!({"nav": "weird"})).nav,
            Nav::Sidebar
        );
        assert!(!Config::from_value(&json!({})).choco);
        let bad = Config::from_value(&json!({"accent": "#evil", "surface": 3}));
        assert_eq!(bad.accent, "glas");
        assert_eq!(bad.surface, Surface::Glass);
    }

    #[test]
    fn layout_file_matches_the_web_app() {
        // A file exported by the web app (themes.js) with the bar on top.
        let web = json!({"surface": "midnight", "layout": "compact", "tabs": "bar", "mode": "window",
            "appearance": "dark", "rounded": false, "wr": 99, "cr": 3, "side": 10, "cols": 2,
            "logo": false, "footer": false, "subtitle": true, "icons": false, "motion": false,
            "accent": "custom", "accentColor": "#AA5500", "opacity": 60});
        let mut c = Config {
            lang: Lang::Fr,
            ..Default::default()
        };
        assert!(c.layout_import(&web));
        assert_eq!(c.nav, Nav::Bar);
        assert_eq!(c.surface, Surface::Midnight);
        assert_eq!(c.look.density, "compact");
        assert_eq!(c.look.get("wr"), 36, "clamped to the web app's range");
        assert_eq!(c.look.get("side"), 140);
        assert_eq!(c.look.get("cr"), 3);
        assert_eq!(c.look.get("cols"), 2);
        assert_eq!(c.look.get("opacity"), 60);
        assert!(!c.look.rounded && !c.look.logo && !c.look.footer && c.look.subtitle);
        assert_eq!(
            (c.accent.as_str(), c.accent_color.as_str()),
            ("custom", "#aa5500")
        );
        assert_eq!(c.lang, Lang::Fr, "the language is not part of a layout");
        // Export and import again: the same layout, also as the web app reads it.
        let out = c.layout_export();
        assert_eq!(out["tabs"], "bar");
        assert_eq!(out["mode"], "window");
        let mut d = Config::default();
        d.layout_import(&out);
        assert_eq!((d.nav, d.look.clone()), (c.nav, c.look.clone()));
        for (nav, mode, tabs, icons) in [
            (Nav::Rail, "window", "top", true),
            (Nav::Dock, "dock", "top", false),
            (Nav::Bottom, "window", "bottom", false),
        ] {
            let v = json!({"mode": mode, "tabs": tabs, "icons": icons});
            assert_eq!(Nav::from_value(&v), nav);
        }
        assert!(!c.layout_import(&json!([1, 2])));
        c.layout_reset();
        assert_eq!(
            (c.nav, c.look.clone(), c.accent.as_str()),
            (Nav::Sidebar, Look::default(), "glas")
        );
        // Presets.
        let mut l = Look::default();
        l.density("compact");
        assert_eq!((l.get("side"), l.get("hh"), l.get("gap")), (168, 52, 6));
        l.corners("rund");
        assert_eq!((l.get("wr"), l.get("ir")), (28, 18));
        let bad = Config::from_value(&json!({"accentColor": "red", "accent": "custom"}));
        assert_eq!(bad.accent_color, "#0078d4");
    }
}
