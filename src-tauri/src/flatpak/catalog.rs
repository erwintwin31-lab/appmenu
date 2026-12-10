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
        license: if license.is_empty() {
            "unknown".to_string()
        } else {
            license
        },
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
    let response = client()?
        .get(format!("https://flathub.org/api/v2/appstream/{id}"))
        .send()
        .map_err(|_| "Flathub ist nicht erreichbar.".to_string())?;
    parse_appstream(id, &read_body(response)?)
}

/// One app card from a Flathub collection or search answer.
pub struct BrowseItem {
    pub id: String,
    pub name: String,
    pub summary: String,
    pub developer: String,
    pub license: String,
    pub free: bool,
    pub verified: bool,
    pub icon: Option<String>,
    pub installs: u64,
}

impl BrowseItem {
    pub fn to_json(&self) -> Value {
        json!({
            "id": self.id,
            "nm": self.name,
            "summary": self.summary,
            "developer": self.developer,
            "license": self.license,
            "free": self.free,
            "verified": self.verified,
            "icon": self.icon,
            "installs": self.installs,
        })
    }
}

/// Flathub main categories that the store offers. Anything else is rejected.
pub const CATEGORIES: [&str; 10] = [
    "AudioVideo",
    "Development",
    "Education",
    "Game",
    "Graphics",
    "Network",
    "Office",
    "Science",
    "System",
    "Utility",
];

/// Parses `hits` from Flathub collection and search answers. Only desktop apps
/// with a valid ID are kept; duplicates are dropped.
pub fn parse_hits(body: &str, max: usize) -> Result<Vec<BrowseItem>, String> {
    let v: Value =
        serde_json::from_str(body).map_err(|_| "Ungültige Antwort von Flathub.".to_string())?;
    let hits = v["hits"]
        .as_array()
        .ok_or_else(|| "Ungültige Antwort von Flathub.".to_string())?;
    let mut items: Vec<BrowseItem> = Vec::new();
    for hit in hits {
        let Some(id) = hit["app_id"].as_str().filter(|id| valid_app_id(id)) else {
            continue;
        };
        if hit["type"]
            .as_str()
            .is_some_and(|t| t != "desktop-application")
        {
            continue;
        }
        if items.iter().any(|i| i.id == id) {
            continue;
        }
        let license = clean(&hit["project_license"], 80);
        let proprietary = license.to_ascii_lowercase().contains("proprietary");
        let name = clean(&hit["name"], 120);
        items.push(BrowseItem {
            id: id.to_string(),
            name: if name.is_empty() {
                id.to_string()
            } else {
                name
            },
            summary: clean(&hit["summary"], 300),
            developer: clean(&hit["developer_name"], 120),
            license: if license.is_empty() {
                "unknown".to_string()
            } else {
                license
            },
            free: hit["is_free_license"].as_bool().unwrap_or(false) && !proprietary,
            verified: hit["verification_verified"].as_bool().unwrap_or(false),
            icon: media_url(&hit["icon"]),
            installs: hit["installs_last_month"].as_u64().unwrap_or(0),
        });
        if items.len() >= max {
            break;
        }
    }
    Ok(items)
}

fn client() -> Result<reqwest::blocking::Client, String> {
    reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(10))
        .redirect(reqwest::redirect::Policy::none())
        .user_agent("Appmenu")
        .build()
        .map_err(|_| "HTTP-Client konnte nicht erstellt werden.".to_string())
}

fn read_body(response: reqwest::blocking::Response) -> Result<String, String> {
    if !response.status().is_success() {
        return Err(format!(
            "Flathub meldete Status {}.",
            response.status().as_u16()
        ));
    }
    let mut body = String::new();
    response
        .take(2_000_000)
        .read_to_string(&mut body)
        .map_err(|_| "Flathub-Antwort konnte nicht gelesen werden.".to_string())?;
    Ok(body)
}

/// Collection URL for the start page (`popular`) or a whitelisted category.
pub fn collection_url(section: &str) -> Result<String, String> {
    match section {
        "popular" | "trending" | "recently-updated" | "recently-added" => Ok(format!(
            "https://flathub.org/api/v2/collection/{section}?page=1&per_page=30"
        )),
        cat if CATEGORIES.contains(&cat) => Ok(format!(
            "https://flathub.org/api/v2/collection/category/{cat}?page=1&per_page=30"
        )),
        _ => Err(format!(
            "Unbekannte Kategorie. Möglich: popular, trending, recently-updated, recently-added, {}",
            CATEGORIES.join(", ")
        )),
    }
}

/// Valid Flathub (sub)category names: ASCII letters and digits, as in the AppStream spec.
pub fn valid_category(value: &str) -> bool {
    !value.is_empty() && value.len() <= 40 && value.bytes().all(|b| b.is_ascii_alphanumeric())
}

/// URL for a tag page: a main category or `Main/Sub`, with a page number (1..=50).
pub fn tag_url(tag: &str, page: u32) -> Result<String, String> {
    let page = page.clamp(1, 50);
    match tag.split_once('/') {
        None if CATEGORIES.contains(&tag) => Ok(format!(
            "https://flathub.org/api/v2/collection/category/{tag}?page={page}&per_page=30"
        )),
        Some((main, sub)) if CATEGORIES.contains(&main) && valid_category(sub) => Ok(format!(
            "https://flathub.org/api/v2/collection/category/{main}/subcategories?subcategory={sub}&page={page}&per_page=30"
        )),
        _ => Err("Unbekannte Kategorie.".into()),
    }
}

/// Fetches one page of a tag and reports how many apps carry it in total.
pub fn fetch_tag(tag: &str, page: u32) -> Result<(Vec<BrowseItem>, u64, u64), String> {
    let url = tag_url(tag, page)?;
    let response = client()?
        .get(url)
        .send()
        .map_err(|_| "Flathub ist nicht erreichbar.".to_string())?;
    let body = read_body(response)?;
    let items = parse_hits(&body, 30)?;
    let v: Value = serde_json::from_str(&body).unwrap_or(Value::Null);
    Ok((
        items,
        v["totalHits"].as_u64().unwrap_or(0).min(100_000),
        v["totalPages"].as_u64().unwrap_or(1).min(50),
    ))
}

pub fn fetch_collection(section: &str) -> Result<Vec<BrowseItem>, String> {
    let url = collection_url(section)?;
    let response = client()?
        .get(url)
        .send()
        .map_err(|_| "Flathub ist nicht erreichbar.".to_string())?;
    parse_hits(&read_body(response)?, 30)
}

pub fn search_flathub(query: &str) -> Result<Vec<BrowseItem>, String> {
    // Flathub returns 21 hits by default, ordered by text match only; the app
    // most people mean (GIMP for "image editor") can land on page two.
    let response = client()?
        .post("https://flathub.org/api/v2/search")
        .json(&json!({ "query": query, "filters": [], "hits_per_page": 60 }))
        .send()
        .map_err(|_| "Flathub ist nicht erreichbar.".to_string())?;
    let mut items = parse_hits(&read_body(response)?, 60)?;
    rank(query, &mut items);
    items.truncate(40);
    Ok(items)
}

/// Reorders search hits: name matches first, then a blend of Flathub's text
/// relevance (the original order) and how many people use the app.
pub fn rank(query: &str, items: &mut Vec<BrowseItem>) {
    let q = query.trim().to_lowercase();
    let words: Vec<&str> = q.split_whitespace().collect();
    let score = |pos: usize, it: &BrowseItem| -> f64 {
        let name = it.name.to_lowercase();
        let id_tail = it.id.rsplit('.').next().unwrap_or("").to_lowercase();
        let name_bonus = if name == q || id_tail == q {
            20.0
        } else if name.starts_with(&q) {
            8.0
        } else if !words.is_empty() && words.iter().all(|w| name.contains(w)) {
            4.0
        } else {
            0.0
        };
        let popularity = 3.0 * ((it.installs as f64) + 10.0).log10();
        let verified = if it.verified { 0.5 } else { 0.0 };
        name_bonus + popularity + verified - 0.15 * pos as f64
    };
    let mut scored: Vec<(f64, usize, BrowseItem)> = items
        .drain(..)
        .enumerate()
        .map(|(i, it)| (score(i, &it), i, it))
        .collect();
    scored.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
    items.extend(scored.into_iter().map(|(_, _, it)| it));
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
    const HITS: &str = r#"{"hits": [
        {"app_id": "org.gimp.GIMP", "type": "desktop-application", "name": "GNU Image Manipulation Program",
         "summary": "High-end image creation", "developer_name": "The GIMP team",
         "project_license": "GPL-3.0+", "is_free_license": true, "verification_verified": true,
         "icon": "https://dl.flathub.org/media/org/gimp/GIMP/x/icons/128x128/org.gimp.GIMP.png",
         "installs_last_month": 52589},
        {"app_id": "org.gimp.GIMP", "type": "desktop-application", "name": "Duplicate"},
        {"app_id": "--system", "type": "desktop-application", "name": "Bad"},
        {"app_id": "org.example.Runtime", "type": "runtime", "name": "Runtime"},
        {"app_id": "com.example.Closed", "name": "Closed", "project_license": "LicenseRef-proprietary",
         "is_free_license": true, "icon": "http://evil.example/icon.png"}
    ]}"#;

    #[test]
    fn collection_hits_are_parsed_and_filtered() {
        let items = parse_hits(HITS, 30).unwrap();
        let ids: Vec<&str> = items.iter().map(|i| i.id.as_str()).collect();
        assert_eq!(ids, ["org.gimp.GIMP", "com.example.Closed"]);
        assert!(items[0].free && items[0].verified && items[0].icon.is_some());
        assert_eq!(items[0].installs, 52589);
        assert!(!items[1].free);
        assert_eq!(items[1].icon, None);
        assert_eq!(parse_hits(HITS, 1).unwrap().len(), 1);
        assert!(parse_hits("{}", 5).is_err());
    }

    fn hit(id: &str, name: &str, installs: u64) -> BrowseItem {
        BrowseItem {
            id: id.into(),
            name: name.into(),
            summary: String::new(),
            developer: String::new(),
            license: String::new(),
            free: true,
            verified: true,
            icon: None,
            installs,
        }
    }

    #[test]
    fn ranking_prefers_name_matches_and_widely_used_apps() {
        // Flathub's text order for "image editor" (excerpt, real install counts).
        let mut items = vec![
            hit("io.github.bgrabitmap.LazPaint", "LazPaint", 1199),
            hit("page.kramo.Sly", "Sly", 619),
            hit("org.xfce.ristretto", "Ristretto", 925),
            hit("eu.ngdevelopment.tsukitag", "TsukiTag", 267),
            hit("org.inkscape.Inkscape", "Inkscape", 19600),
            hit("org.gimp.GIMP", "GIMP", 52715),
        ];
        rank("image editor", &mut items);
        assert_eq!(items[0].id, "org.gimp.GIMP");
        assert_eq!(items[1].id, "org.inkscape.Inkscape");
        assert_eq!(items.last().unwrap().id, "eu.ngdevelopment.tsukitag");

        // An exact name beats popularity.
        let mut items = vec![
            hit("org.mozilla.firefox", "Firefox", 300000),
            hit("org.kde.kate", "Kate", 9000),
        ];
        rank("kate", &mut items);
        assert_eq!(items[0].id, "org.kde.kate");
    }

    #[test]
    fn tag_urls_accept_categories_and_subcategories_only() {
        assert!(tag_url("Graphics", 2)
            .unwrap()
            .ends_with("Graphics?page=2&per_page=30"));
        assert!(tag_url("Graphics/2DGraphics", 1)
            .unwrap()
            .contains("subcategories?subcategory=2DGraphics&page=1"));
        assert!(tag_url("Graphics", 999).unwrap().contains("page=50"));
        for bad in ["Evil", "Graphics/../x", "Graphics/a&b=c", "Graphics/", "/x"] {
            assert!(tag_url(bad, 1).is_err(), "{bad}");
        }
    }

    #[test]
    fn only_known_sections_build_urls() {
        assert!(collection_url("popular")
            .unwrap()
            .ends_with("collection/popular?page=1&per_page=30"));
        assert!(collection_url("Graphics")
            .unwrap()
            .contains("collection/category/Graphics"));
        for bad in ["../admin", "graphics", "", "Graphics?x=1"] {
            assert!(collection_url(bad).is_err(), "{bad}");
        }
    }
}
