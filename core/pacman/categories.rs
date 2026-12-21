//! Shared categories across Flathub, the pacman repositories and the AUR.
//!
//! Flathub already uses the freedesktop main categories (AudioVideo, Graphics, …).
//! Repo packages get theirs from the Arch AppStream catalog (`archlinux-appstream-data`,
//! the same data KDE Discover and GNOME Software use). Without that catalog a small,
//! hand-checked table maps well-known pacman groups. AUR packages are matched by keyword.
use crate::flatpak::runner;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::Duration;

/// The freedesktop main categories, in the order of the store chips.
pub const MAIN: [&str; 10] = [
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

/// Freedesktop sub categories that imply a main category (AppStream files sometimes
/// list only these).
const SUB: [(&str, &str); 14] = [
    ("Audio", "AudioVideo"),
    ("Video", "AudioVideo"),
    ("Player", "AudioVideo"),
    ("Music", "AudioVideo"),
    ("IDE", "Development"),
    ("TextEditor", "Utility"),
    ("WebBrowser", "Network"),
    ("Email", "Network"),
    ("Chat", "Network"),
    ("InstantMessaging", "Network"),
    ("RasterGraphics", "Graphics"),
    ("2DGraphics", "Graphics"),
    ("TerminalEmulator", "System"),
    ("Monitor", "System"),
];

/// pacman groups with a clear category. Large mixed groups (kde-applications,
/// gnome-extra, …) stay out on purpose.
const GROUPS: [(&str, &str); 14] = [
    ("kde-graphics", "Graphics"),
    ("kde-multimedia", "AudioVideo"),
    ("kde-games", "Game"),
    ("kde-education", "Education"),
    ("kde-network", "Network"),
    ("kde-pim", "Office"),
    ("kde-office", "Office"),
    ("kde-system", "System"),
    ("kde-utilities", "Utility"),
    ("kdesdk", "Development"),
    ("kde-sdk", "Development"),
    ("pro-audio", "AudioVideo"),
    ("xfce4-goodies", "Utility"),
    ("texlive", "Office"),
];

/// AUR keywords per category; the first one is used to list AUR packages.
const KEYWORDS: [(&str, &[&str]); 10] = [
    (
        "AudioVideo",
        &["music", "audio", "video", "player", "media", "streaming"],
    ),
    (
        "Development",
        &["development", "ide", "editor", "programming", "compiler"],
    ),
    ("Education", &["education", "learning"]),
    ("Game", &["game", "games", "gaming", "emulator"]),
    ("Graphics", &["graphics", "image", "photo", "drawing"]),
    (
        "Network",
        &["browser", "network", "chat", "email", "messenger"],
    ),
    ("Office", &["office", "document", "pdf", "spreadsheet"]),
    ("Science", &["science", "math", "astronomy", "chemistry"]),
    ("System", &["system", "terminal", "monitor"]),
    ("Utility", &["utility", "utilities", "tool"]),
];

pub fn is_main(cat: &str) -> bool {
    MAIN.contains(&cat)
}

/// Main category of a freedesktop category, sub categories included.
pub fn main_of(cat: &str) -> Option<&'static str> {
    MAIN.iter()
        .find(|m| **m == cat)
        .copied()
        .or_else(|| SUB.iter().find(|(s, _)| *s == cat).map(|(_, m)| *m))
}

pub fn group_category(group: &str) -> Option<&'static str> {
    GROUPS
        .iter()
        .find(|(g, _)| *g == group || group.starts_with(&format!("{g}-")))
        .map(|(_, c)| *c)
}

pub fn groups_for(cat: &str) -> Vec<&'static str> {
    GROUPS
        .iter()
        .filter(|(_, c)| *c == cat)
        .map(|(g, _)| *g)
        .collect()
}

pub fn keyword_category(word: &str) -> Option<&'static str> {
    let w = word.to_ascii_lowercase();
    KEYWORDS
        .iter()
        .find(|(_, list)| list.contains(&w.as_str()))
        .map(|(c, _)| *c)
}

/// The keyword used to list AUR packages for a category.
pub fn keyword_for(cat: &str) -> Option<&'static str> {
    KEYWORDS.iter().find(|(c, _)| *c == cat).map(|(_, l)| l[0])
}

/// Main categories of a package from its groups and keywords.
pub fn from_tags(groups: &[String], keywords: &[String]) -> Vec<&'static str> {
    let set: BTreeSet<&'static str> = groups
        .iter()
        .filter_map(|g| group_category(g))
        .chain(keywords.iter().filter_map(|k| keyword_category(k)))
        .collect();
    MAIN.iter().filter(|m| set.contains(*m)).copied().collect()
}

fn between<'a>(s: &'a str, open: &str, close: &str) -> Option<&'a str> {
    let a = s.find(open)? + open.len();
    let b = s[a..].find(close)? + a;
    Some(s[a..b].trim())
}

/// The first `max` bytes of `s`, shortened to the last whole character so a
/// multi-byte character at the edge never splits (slicing there would panic).
fn head(s: &str, max: usize) -> &str {
    let mut end = s.len().min(max);
    while !s.is_char_boundary(end) {
        end -= 1;
    }
    &s[..end]
}

fn origin(xml: &str) -> String {
    let head = head(xml, 4096);
    head.find("<components")
        .and_then(|i| between(&head[i..], "origin=\"", "\""))
        .unwrap_or("")
        .to_string()
}

/// Package name → (repository, main categories) from one AppStream catalog file.
pub fn parse_appstream(xml: &str) -> BTreeMap<String, (String, Vec<&'static str>)> {
    let repo = origin(xml);
    let mut out = BTreeMap::new();
    for comp in xml.split("</component>") {
        let Some(start) = comp.rfind("<component") else {
            continue;
        };
        let comp = &comp[start..];
        if comp.starts_with("<components") {
            continue;
        }
        let Some(pkg) = between(comp, "<pkgname>", "</pkgname>") else {
            continue;
        };
        if !super::parse::valid_name(pkg) {
            continue;
        }
        let mut cats: Vec<&'static str> = Vec::new();
        if let Some(block) = between(comp, "<categories>", "</categories>") {
            for part in block.split("<category>").skip(1) {
                let c = part.split("</category>").next().unwrap_or("").trim();
                if let Some(m) = main_of(c) {
                    if !cats.contains(&m) {
                        cats.push(m);
                    }
                }
            }
        }
        if cats.is_empty() {
            continue;
        }
        let entry = out
            .entry(pkg.to_string())
            .or_insert_with(|| (repo.clone(), Vec::new()));
        for c in cats {
            if !entry.1.contains(&c) {
                entry.1.push(c);
            }
        }
    }
    out
}

pub type Catalog = BTreeMap<String, (String, Vec<&'static str>)>;

/// Main categories for package details: AppStream first, then groups and keywords.
pub fn for_package(
    catalog: &Catalog,
    name: &str,
    groups: &[String],
    keywords: &[String],
) -> Vec<&'static str> {
    let mut cats: Vec<&'static str> = catalog
        .get(name)
        .map(|(_, c)| c.clone())
        .unwrap_or_default();
    cats.extend(from_tags(groups, keywords));
    MAIN.iter().filter(|m| cats.contains(*m)).copied().collect()
}

/// Packages of a category in the catalog that the configured repositories still offer.
pub fn catalog_names(
    catalog: &Catalog,
    cat: &str,
    sync: &std::collections::HashSet<String>,
) -> Vec<String> {
    catalog
        .iter()
        .filter(|(n, (_, c))| c.contains(&cat) && sync.contains(*n))
        .map(|(n, _)| n.clone())
        .collect()
}

/// AppStream catalog files of the configured repositories (new and old location).
pub fn appstream_files() -> Vec<PathBuf> {
    let mut files = Vec::new();
    for dir in ["/usr/share/swcatalog/xml", "/usr/share/app-info/xmls"] {
        if let Ok(rd) = std::fs::read_dir(dir) {
            let mut list: Vec<PathBuf> = rd
                .flatten()
                .map(|e| e.path())
                .filter(|p| p.extension().is_some_and(|e| e == "gz" || e == "xml"))
                .collect();
            list.sort();
            files.extend(list);
        }
        if !files.is_empty() {
            break;
        }
    }
    files
}

const MAX_XML: usize = 256 << 20;
/// gzip is part of every Arch base system; only these absolute paths are used,
/// never a lookup through `PATH`.
const GZIP: [&str; 2] = ["/usr/bin/gzip", "/bin/gzip"];
const GZIP_TIMEOUT: Duration = Duration::from_secs(60);

fn gzip_path() -> Option<PathBuf> {
    GZIP.iter()
        .map(Path::new)
        .find(|p| p.is_file())
        .map(Path::to_path_buf)
}

fn read_catalog(path: &Path) -> Option<String> {
    let xml = if path.extension().is_some_and(|e| e == "gz") {
        // Fixed arguments, no shell, cleared environment and a time limit (shared runner).
        let args = vec![
            "-dc".to_string(),
            "--".to_string(),
            path.to_str()?.to_string(),
        ];
        let out = runner::run_program(&gzip_path()?, &args, GZIP_TIMEOUT, MAX_XML + 1).ok()?;
        if out.status != Some(0) {
            return None;
        }
        out.stdout
    } else {
        String::from_utf8_lossy(&std::fs::read(path).ok()?).into_owned()
    };
    (xml.len() <= MAX_XML).then_some(xml)
}

/// The whole catalog of this system; empty without `archlinux-appstream-data`.
pub fn load_appstream() -> Catalog {
    let mut all = BTreeMap::new();
    for f in appstream_files() {
        if let Some(xml) = read_catalog(&f) {
            for (k, v) in parse_appstream(&xml) {
                all.entry(k).or_insert(v);
            }
        }
    }
    all
}

/// The catalog, read once per process: loading it unpacks and scans tens of MB
/// of XML, and detail pages need it on every click.
pub fn appstream() -> &'static Catalog {
    static CATALOG: OnceLock<Catalog> = OnceLock::new();
    CATALOG.get_or_init(load_appstream)
}

fn str_list(v: &serde_json::Value, key: &str) -> Vec<String> {
    v[key]
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(serde_json::Value::as_str)
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default()
}

/// Adds the shared main categories (AppStream, groups, keywords) to package details.
pub fn add_to(v: &mut serde_json::Value, name: &str) {
    let cats = for_package(
        appstream(),
        name,
        &str_list(v, "groups"),
        &str_list(v, "keywords"),
    );
    v["categories"] = serde_json::json!(cats);
}

#[cfg(test)]
mod tests {
    use super::*;

    const XML: &str = r#"<?xml version="1.0"?>
<components version="0.16" origin="extra">
  <component type="desktop-application">
    <id>org.gimp.GIMP</id><pkgname>gimp</pkgname>
    <categories><category>Graphics</category><category>2DGraphics</category></categories>
  </component>
  <component type="desktop-application">
    <id>org.kde.kdenlive</id><pkgname>kdenlive</pkgname>
    <categories><category>Qt</category><category>KDE</category><category>Video</category></categories>
  </component>
  <component type="addon"><id>x</id><pkgname>no-cats</pkgname></component>
  <component type="desktop-application"><id>y</id><pkgname>bad name!</pkgname>
    <categories><category>Game</category></categories></component>
</components>"#;

    #[test]
    fn appstream_maps_packages_to_main_categories() {
        let m = parse_appstream(XML);
        assert_eq!(m["gimp"], ("extra".to_string(), vec!["Graphics"]));
        assert_eq!(m["kdenlive"].1, vec!["AudioVideo"]);
        assert!(!m.contains_key("no-cats"));
        assert_eq!(m.len(), 2);
        let sync = ["gimp".to_string()].into_iter().collect();
        assert_eq!(catalog_names(&m, "Graphics", &sync), ["gimp"]);
        assert!(catalog_names(&m, "AudioVideo", &sync).is_empty());
        assert_eq!(
            for_package(&m, "kdenlive", &["kde-games".into()], &[]),
            ["AudioVideo", "Game"]
        );
    }

    #[test]
    fn groups_and_keywords_map_conservatively() {
        assert_eq!(group_category("kde-graphics"), Some("Graphics"));
        assert_eq!(group_category("texlive-lang"), Some("Office"));
        assert_eq!(group_category("kde-applications"), None);
        assert_eq!(keyword_category("Games"), Some("Game"));
        assert_eq!(keyword_for("Game"), Some("game"));
        assert_eq!(
            from_tags(&["kde-games".into()], &["music".into(), "game".into()]),
            vec!["AudioVideo", "Game"]
        );
    }

    #[test]
    fn origin_cut_never_splits_a_character() {
        // "ä" is two bytes; put its second byte exactly at the 4096-byte cut.
        let xml = format!(
            "<components origin=\"extra\">{}ä rest",
            "x".repeat(4095 - "<components origin=\"extra\">".len())
        );
        assert!(!xml.is_char_boundary(4096));
        assert_eq!(origin(&xml), "extra");
        assert_eq!(head("aä", 2), "a");
        assert_eq!(head("aä", 3), "aä");
        assert_eq!(head("abc", 10), "abc");
        assert_eq!(origin(&"ä".repeat(3000)), "");
    }

    #[test]
    fn gzip_runs_from_an_absolute_path_with_the_runner() {
        assert!(GZIP.iter().all(|p| Path::new(p).is_absolute()));
        let Some(gzip) = gzip_path() else {
            return;
        };
        assert!(gzip.is_absolute());
        let dir = std::env::temp_dir().join(format!("appmenu-cat-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let xml = dir.join("extra.xml");
        std::fs::write(&xml, XML).unwrap();
        let packed = std::process::Command::new(&gzip)
            .args(["-kf", "--"])
            .arg(&xml)
            .status()
            .unwrap();
        assert!(packed.success());
        let unpacked = read_catalog(&dir.join("extra.xml.gz")).expect("gzip catalog");
        assert_eq!(unpacked, XML);
        assert_eq!(read_catalog(&xml).as_deref(), Some(XML));
        assert!(read_catalog(&dir.join("missing.xml.gz")).is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn every_main_category_has_a_keyword() {
        for m in MAIN {
            assert!(keyword_for(m).is_some(), "{m}");
        }
        assert_eq!(main_of("WebBrowser"), Some("Network"));
        assert!(is_main("Science") && !is_main("Qt"));
    }
}
