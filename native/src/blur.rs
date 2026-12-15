//! Real glass on KDE Plasma (#241). A KWin effect (glass, better_blur_dx or
//! forceblur) blurs whatever lies behind a transparent window. Appmenu only
//! reads `kwinrc` to find out whether such an effect is active and covers its
//! window; it never changes the KWin configuration. Same rules as the old web
//! app (desktop_blur.rs).

/// Window classes Appmenu can appear under (Wayland app id / X11 class).
const OWN_CLASSES: [&str; 3] = ["appmenu", "de.appmenu.app", "Appmenu"];

/// Force-blur effects: plugin switch in `[Plugins]`, settings group, name.
const EFFECTS: [(&str, &str, &str); 3] = [
    ("glassEnabled", "Effect-blurplus", "glass"),
    (
        "better_blur_dxEnabled",
        "Effect-better-blur-dx",
        "better_blur_dx",
    ),
    ("forceblurEnabled", "Effect-forceblur", "forceblur"),
];

#[derive(Clone, Debug, PartialEq)]
pub enum Blur {
    /// Not KDE Plasma (or not Linux).
    NotKde,
    /// KDE, but no force-blur effect is switched on.
    NoEffect,
    /// An effect is on. `covers`: it blurs Appmenu's window. `radius`: its
    /// corner radius, so the window's corners match the blurred area.
    Effect {
        name: &'static str,
        covers: bool,
        radius: f32,
    },
}

impl Blur {
    /// The window can be see-through: an effect blurs what lies behind it.
    pub fn covers(&self) -> bool {
        matches!(self, Blur::Effect { covers: true, .. })
    }
}

/// Value of `key` in `[group]` of an INI-style KDE config file.
fn value<'a>(text: &'a str, group: &str, key: &str) -> Option<&'a str> {
    let header = format!("[{group}]");
    let mut inside = false;
    for line in text.lines().map(str::trim) {
        if line.starts_with('[') {
            inside = line == header;
        } else if inside {
            if let Some((k, v)) = line.split_once('=') {
                if k.trim() == key {
                    return Some(v.trim());
                }
            }
        }
    }
    None
}

/// Status from the text of `kwinrc` and `XDG_CURRENT_DESKTOP`.
pub fn status(kwinrc: &str, desktop: &str) -> Blur {
    if !desktop.split(':').any(|d| d.eq_ignore_ascii_case("KDE")) {
        return Blur::NotKde;
    }
    let Some((_, group, name)) = EFFECTS
        .iter()
        .find(|(switch, _, _)| value(kwinrc, "Plugins", switch) == Some("true"))
    else {
        return Blur::NoEffect;
    };
    let listed = value(kwinrc, group, "WindowClasses")
        .unwrap_or("")
        .split("\\n")
        .flat_map(|part| part.split(','))
        .map(str::trim)
        .any(|c| OWN_CLASSES.contains(&c));
    let whitelist = value(kwinrc, group, "BlurMatching") == Some("true");
    let radius = |key| {
        value(kwinrc, group, key)
            .and_then(|v| v.parse::<f32>().ok())
            .unwrap_or(0.0)
            .clamp(0.0, 40.0)
    };
    Blur::Effect {
        name,
        // Whitelist mode blurs only listed windows; otherwise every window that is not excluded.
        covers: if whitelist { listed } else { !listed },
        radius: radius("TopCornerRadius").min(radius("BottomCornerRadius")),
    }
}

/// Reads `kwinrc` of the current user (Linux only).
pub fn detect() -> Blur {
    if !cfg!(target_os = "linux") {
        return Blur::NotKde;
    }
    let dir = std::env::var_os("XDG_CONFIG_HOME")
        .map(std::path::PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| std::path::Path::new(&h).join(".config")));
    let text = dir
        .and_then(|d| std::fs::read_to_string(d.join("kwinrc")).ok())
        .unwrap_or_default();
    status(
        &text,
        &std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_default(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const GLASS: &str = "[Effect-blurplus]\nBlurDecorations=true\n\n[Plugins]\nblurEnabled=false\nglassEnabled=true\n";

    #[test]
    fn active_glass_effect_covers_every_window_by_default() {
        assert_eq!(
            status(GLASS, "KDE"),
            Blur::Effect {
                name: "glass",
                covers: true,
                radius: 0.0
            }
        );
        assert!(status(GLASS, "KDE").covers());
    }

    #[test]
    fn window_lists_and_corner_radius_are_respected() {
        let listed = "[Plugins]\nglassEnabled=true\n[Effect-blurplus]\nBlurMatching=true\nWindowClasses=firefox\\nappmenu\nTopCornerRadius=12\nBottomCornerRadius=10\n";
        assert_eq!(
            status(listed, "KDE"),
            Blur::Effect {
                name: "glass",
                covers: true,
                radius: 10.0
            }
        );
        let missing = listed.replace("appmenu", "dolphin");
        assert!(!status(&missing, "KDE").covers());
        let excluded = "[Plugins]\nglassEnabled=true\n[Effect-blurplus]\nWindowClasses=appmenu\n";
        assert!(!status(excluded, "KDE").covers());
    }

    #[test]
    fn other_desktops_and_disabled_effects_are_unsupported() {
        assert_eq!(status(GLASS, "GNOME"), Blur::NotKde);
        assert_eq!(
            status(
                &GLASS.replace("glassEnabled=true", "glassEnabled=false"),
                "KDE"
            ),
            Blur::NoEffect
        );
        assert_eq!(status("", "KDE"), Blur::NoEffect);
        let dx = "[Plugins]\nbetter_blur_dxEnabled=true\n[Effect-better-blur-dx]\nBlurNonMatching=true\n";
        assert!(matches!(
            status(dx, "ubuntu:KDE"),
            Blur::Effect {
                name: "better_blur_dx",
                covers: true,
                ..
            }
        ));
    }
}
