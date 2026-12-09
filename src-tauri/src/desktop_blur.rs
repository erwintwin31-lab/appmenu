//! Real glass on KDE Plasma: a KWin effect (glass, better_blur_dx or forceblur)
//! blurs whatever lies behind Appmenu's transparent window. Appmenu only reads
//! `kwinrc` to find out whether such an effect is active and covers its window;
//! it never changes the KWin configuration.

use serde_json::{json, Value};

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

/// Value of `key` in `[group]` of an INI-style KDE config file.
fn value<'a>(text: &'a str, group: &str, key: &str) -> Option<&'a str> {
    let mut inside = false;
    for line in text.lines().map(str::trim) {
        if line.starts_with('[') {
            inside = line == format!("[{group}]");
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

/// Status for the settings toggle, from the text of `kwinrc` and the desktop name.
pub fn status(kwinrc: &str, desktop: &str) -> Value {
    if !desktop.split(':').any(|d| d.eq_ignore_ascii_case("KDE")) {
        return json!({ "supported": false, "reason": "not_kde" });
    }
    let Some((_, group, name)) = EFFECTS
        .iter()
        .find(|(switch, _, _)| value(kwinrc, "Plugins", switch) == Some("true"))
    else {
        return json!({ "supported": false, "reason": "no_effect" });
    };
    let classes: Vec<&str> = value(kwinrc, group, "WindowClasses")
        .unwrap_or("")
        .split("\\n")
        .flat_map(|part| part.split(','))
        .map(str::trim)
        .filter(|c| !c.is_empty())
        .collect();
    let listed = classes.iter().any(|c| OWN_CLASSES.contains(c));
    let whitelist = value(kwinrc, group, "BlurMatching") == Some("true");
    let radius = |key| {
        value(kwinrc, group, key)
            .and_then(|v| v.parse::<f64>().ok())
            .unwrap_or(0.0)
            .clamp(0.0, 40.0)
    };
    json!({
        "supported": true,
        "effect": name,
        // Whitelist mode blurs only listed windows; otherwise every window that is not excluded.
        "covers": if whitelist { listed } else { !listed },
        "whitelist": whitelist,
        "radius": radius("TopCornerRadius").min(radius("BottomCornerRadius")),
    })
}

#[tauri::command]
pub fn desktop_blur() -> Value {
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
        let s = status(GLASS, "KDE");
        assert_eq!(s["supported"], true);
        assert_eq!(s["effect"], "glass");
        assert_eq!(s["covers"], true);
        assert_eq!(s["radius"], 0.0);
    }

    #[test]
    fn window_lists_and_corner_radius_are_respected() {
        let listed = "[Plugins]\nglassEnabled=true\n[Effect-blurplus]\nBlurMatching=true\nWindowClasses=firefox\\nappmenu\nTopCornerRadius=12\nBottomCornerRadius=10\n";
        let s = status(listed, "KDE");
        assert_eq!(s["covers"], true);
        assert_eq!(s["radius"], 10.0);
        let missing = listed.replace("appmenu", "dolphin");
        assert_eq!(status(&missing, "KDE")["covers"], false);
        let excluded = "[Plugins]\nglassEnabled=true\n[Effect-blurplus]\nWindowClasses=appmenu\n";
        assert_eq!(status(excluded, "KDE")["covers"], false);
    }

    #[test]
    fn other_desktops_and_disabled_effects_are_unsupported() {
        assert_eq!(status(GLASS, "GNOME")["supported"], false);
        assert_eq!(
            status(
                &GLASS.replace("glassEnabled=true", "glassEnabled=false"),
                "KDE"
            )["supported"],
            false
        );
        assert_eq!(status("", "KDE")["reason"], "no_effect");
        let dx = "[Plugins]\nbetter_blur_dxEnabled=true\n[Effect-better-blur-dx]\nBlurNonMatching=true\n";
        assert_eq!(status(dx, "KDE")["effect"], "better_blur_dx");
    }
}
