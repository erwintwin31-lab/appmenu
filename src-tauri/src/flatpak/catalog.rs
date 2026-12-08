//! Flathub AppStream metadata: fixed HTTPS host, size and time limits, sanitized output.
use super::id::valid_app_id;
use serde_json::{json, Value};
use std::io::Read;
use std::time::Duration;

pub struct AppInfo {
    pub id: String,
    pub name: String,
    pub summary: String,
    pub description: String,
    pub developer: String,
    pub license: String,
    pub free: bool,
    pub verified: bool,
    pub eol: bool,
    pub version: Option<String>,
    pub homepage: Option<String>,
    pub bugtracker: Option<String>,
    pub help: Option<String>,
    pub donation: Option<String>,
    pub icon: Option<String>,
    pub screenshots: Vec<String>,
    pub categories: Vec<String>,
}

impl AppInfo {
    pub fn to_json(&self) -> Value {
        json!({
            "id": self.id,
            "name": self.name,
            "summary": self.summary,
            "description": self.description,
            "developer": self.developer,
            "license": self.license,
            "free": self.free,
            "verified": self.verified,
            "eol": self.eol,
            "version": self.version,
            "homepage": self.homepage,
            "bugtracker": self.bugtracker,
            "help": self.help,
            "donation": self.donation,
            "icon": self.icon,
            "screenshots": self.screenshots,
            "categories": self.categories,
            "flathubPage": format!("https://flathub.org/apps/{}", self.id),
        })
    }
}

pub fn strip_html(input: &str) -> String {
    let mut out = String::new();
    let mut tag = String::new();
    let mut in_tag = false;
    for c in input.chars() {
        match c {
            '<' => {
                in_tag = true;
                tag.clear();
            }
            '>' if in_tag => {
                in_tag = false;
                let lowered = tag.trim_start_matches('/').to_ascii_lowercase();
                let name = lowered
                    .split(|ch: char| ch.is_whitespace() || ch == '/')
                    .next()
                    .unwrap_or("");
                if matches!(name, "p" | "li" | "br" | "ul" | "ol") {
                    out.push('\n');
                }
            }
            _ if in_tag => tag.push(c),
            _ => out.push(c),
        }
    }
    let decoded = out
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&amp;", "&");
    decoded
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect::<Vec<_>>()
        .join("\n")
}

fn clean(value: &Value, max: usize) -> String {
    let text = strip_html(value.as_str().unwrap_or(""));
    text.chars()
        .filter(|c| !c.is_control() || *c == '\n')
        .take(max)
        .collect()
}

fn https_url(value: &Value) -> Option<String> {
    value
        .as_str()
        .filter(|s| {
            s.starts_with("https://")
                && s.len() <= 300
                && !s.chars().any(|c| c.is_control() || c.is_whitespace())
        })
        .map(str::to_string)
}

fn media_url(value: &Value) -> Option<String> {
    https_url(value).filter(|s| s.starts_with("https://dl.flathub.org/"))
}

fn width_of(size: &Value) -> u32 {
    size["width"]
        .as_str()
        .and_then(|w| w.parse::<u32>().ok())
        .or_else(|| size["width"].as_u64().and_then(|w| u32::try_from(w).ok()))
        .unwrap_or(0)
}

fn best_screenshot(shot: &Value) -> Option<String> {
    let sizes = shot["sizes"].as_array()?;
    let usable = sizes.iter().filter(|s| media_url(&s["src"]).is_some());
    let best = usable
        .clone()
        .filter(|s| width_of(s) <= 1300)
        .max_by_key(|s| width_of(s))
        .or_else(|| usable.clone().next())?;
    media_url(&best["src"])
}

pub fn parse_appstream(expected_id: &str, body: &str) -> Result<AppInfo, String> {
    let v: Value =
        serde_json::from_str(body).map_err(|_| "Ungültige Antwort von Flathub.".to_string())?;
    if v["id"].as_str() != Some(expected_id) {
        return Err("Flathub lieferte Daten für eine andere App.".into());
    }
    let license = clean(&v["project_license"], 80);
    let proprietary_text = license.to_ascii_lowercase().contains("proprietary");
    let urls = &v["urls"];
    Ok(AppInfo {
        id: expected_id.to_string(),
        name: {
            let name = clean(&v["name"], 120);
            if name.is_empty() {
                expected_id.to_string()
            } else {
                name
            }
        },
        summary: clean(&v["summary"], 300),
        description: clean(&v["description"], 4000),
        developer: clean(&v["developer_name"], 120),
        license: if license.is_empty() { "unknown".to_string() } else { license },
        free: v["is_free_license"].as_bool().unwrap_or(false) && !proprietary_text,
        verified: v["metadata"]["flathub::verification::verified"]
            .as_bool()
            .unwrap_or(false),
        eol: v["is_eol"].as_bool().unwrap_or(false),
        version: v["releases"][0]["version"]
            .as_str()
            .map(|s| s.chars().take(40).collect()),
        homepage: https_url(&urls["homepage"]),
        bugtracker: https_url(&urls["bugtracker"]),
        help: https_url(&urls["help"]),
        donation: https_url(&urls["donation"]),
        icon: media_url(&v["icon"]),
        screenshots: v["screenshots"]
            .as_array()
            .map(|a| a.iter().filter_map(best_screenshot).take(8).collect())
            .unwrap_or_default(),
        categories: v["categories"]
            .as_array()
            .map(|a| {
                a.iter()
                    .filter_map(Value::as_str)
                    .map(|s| s.chars().take(40).collect())
                    .take(8)
                    .collect()
            })
            .unwrap_or_default(),
    })
}

pub fn fetch_appstream(id: &str) -> Result<AppInfo, String> {
    if !valid_app_id(id) {
        return Err("Ungültige App-ID.".into());
    }
    let client = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(10))
        .redirect(reqwest::redirect::Policy::none())
        .user_agent("Appmenu")
        .build()
        .map_err(|_| "HTTP-Client konnte nicht erstellt werden.".to_string())?;
    let response = client
        .get(format!("https://flathub.org/api/v2/appstream/{id}"))
        .send()
        .map_err(|_| "Flathub ist nicht erreichbar.".to_string())?;
    if !response.status().is_success() {
        return Err(format!("Flathub meldete Status {}.", response.status().as_u16()));
    }
    let mut body = String::new();
    response
        .take(2_000_000)
        .read_to_string(&mut body)
        .map_err(|_| "Flathub-Antwort konnte nicht gelesen werden.".to_string())?;
    parse_appstream(id, &body)
}

#[cfg(test)]
mod tests {
    use super::*;

    const KRITA: &str = r#"{
        "id": "org.kde.krita", "name": "Krita", "summary": "Digital Painting, Creative Freedom",
        "description": "<p>This flatpak is community maintained.</p>\n<p>Krita &amp; friends</p><ul><li>One</li><li>Two</li></ul>",
        "developer_name": "Krita Foundation", "project_license": "GPL-3.0-only",
        "is_free_license": true, "is_eol": false, "categories": ["Graphics", "2DGraphics"],
        "icon": "https://dl.flathub.org/media/org/kde/krita/x/icons/128x128/org.kde.krita.png",
        "urls": {"homepage": "https://www.krita.org/", "bugtracker": "javascript:alert(1)", "help": null},
        "metadata": {"flathub::verification::verified": true},
        "releases": [{"version": "5.3.4.1"}, {"version": "5.3.4"}],
        "screenshots": [
          {"sizes": [
            {"src": "https://dl.flathub.org/media/a/image-1_orig.png", "width": "1920"},
            {"src": "https://dl.flathub.org/media/a/image-1_1248x677@1.png", "width": "1248"},
            {"src": "https://dl.flathub.org/media/a/image-1_752x408@1.png", "width": "752"}]},
          {"sizes": [{"src": "http://evil.example/x.png", "width": "100"}]}]
    }"#;

    #[test]
    fn krita_metadata_is_parsed() {
        let info = parse_appstream("org.kde.krita", KRITA).unwrap();
        assert_eq!(info.name, "Krita");
        assert_eq!(info.license, "GPL-3.0-only");
        assert!(info.free && info.verified && !info.eol);
        assert_eq!(info.version.as_deref(), Some("5.3.4.1"));
        assert_eq!(info.homepage.as_deref(), Some("https://www.krita.org/"));
        assert_eq!(info.categories, ["Graphics", "2DGraphics"]);
        assert!(info.icon.is_some());
    }

    #[test]
    fn unsafe_urls_are_dropped_and_screenshots_choose_a_reasonable_size() {
        let info = parse_appstream("org.kde.krita", KRITA).unwrap();
        assert_eq!(info.bugtracker, None);
        assert_eq!(info.help, None);
        assert_eq!(
            info.screenshots,
            ["https://dl.flathub.org/media/a/image-1_1248x677@1.png"]
        );
    }

    #[test]
    fn html_is_converted_to_plain_text() {
        let info = parse_appstream("org.kde.krita", KRITA).unwrap();
        assert!(info.description.contains("Krita & friends"));
        assert!(!info.description.contains('<'));
        assert!(info.description.lines().count() >= 4);
    }

    #[test]
    fn mismatched_ids_and_bad_json_are_rejected() {
        assert!(parse_appstream("org.other.App", KRITA).is_err());
        assert!(parse_appstream("org.kde.krita", "not json").is_err());
    }

    #[test]
    fn proprietary_licenses_are_not_marked_free() {
        let body = r#"{"id":"com.example.App","project_license":"LicenseRef-proprietary","is_free_license":true}"#;
        let info = parse_appstream("com.example.App", body).unwrap();
        assert!(!info.free);
        assert_eq!(info.name, "com.example.App");
    }

    #[test]
    fn missing_license_information_is_not_free() {
        let info = parse_appstream("com.example.App", r#"{"id":"com.example.App"}"#).unwrap();
        assert!(!info.free);
        assert_eq!(info.license, "unknown");
    }
}
