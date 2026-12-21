//! AUR (Arch User Repository) over its public RPC v5. Fixed host, no redirects,
//! bounded answers. AUR packages are user-submitted and not reviewed: the store
//! shows the PKGBUILD before anything is built.
use super::parse::valid_name;
use serde_json::{json, Value};
use std::io::Read;
use std::time::Duration;

const HOST: &str = "https://aur.archlinux.org";

fn client() -> Result<reqwest::blocking::Client, String> {
    reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(10))
        .redirect(reqwest::redirect::Policy::none())
        .user_agent("Appmenu")
        .build()
        .map_err(|_| "HTTP-Client konnte nicht erstellt werden.".to_string())
}

/// Largest PKGBUILD Appmenu shows. A larger one is refused instead of being cut
/// off: a shortened build script would look complete while hiding its end.
pub const PKGBUILD_MAX: u64 = 256 * 1024;

/// Reads at most `max` bytes. A longer body is an error (`too_large`), never a
/// silently shortened text.
fn read_limited<R: Read>(reader: R, max: u64, too_large: &str) -> Result<String, String> {
    let mut body = String::new();
    reader
        .take(max.saturating_add(1))
        .read_to_string(&mut body)
        .map_err(|_| "AUR-Antwort konnte nicht gelesen werden.".to_string())?;
    if body.len() as u64 > max {
        return Err(too_large.to_string());
    }
    Ok(body)
}

fn get(url: &str, max: u64, too_large: &str) -> Result<String, String> {
    let response = client()?
        .get(url)
        .send()
        .map_err(|_| "Das AUR ist nicht erreichbar.".to_string())?;
    if !response.status().is_success() {
        return Err(format!(
            "Das AUR meldete Status {}.",
            response.status().as_u16()
        ));
    }
    read_limited(response, max, too_large)
}

const ANSWER_TOO_LARGE: &str = "Die Antwort des AUR ist zu groß.";
const PKGBUILD_TOO_LARGE: &str = "Das PKGBUILD ist größer als 256 KiB und wird nicht gekürzt angezeigt. Bitte direkt auf der AUR-Seite lesen.";

/// Percent-encodes a path/query component (RFC 3986 unreserved characters stay).
pub fn encode(value: &str) -> String {
    value
        .bytes()
        .map(|b| {
            if b.is_ascii_alphanumeric() || b"-._~".contains(&b) {
                (b as char).to_string()
            } else {
                format!("%{b:02X}")
            }
        })
        .collect()
}

fn text(v: &Value, max: usize) -> String {
    v.as_str()
        .unwrap_or("")
        .chars()
        .filter(|c| !c.is_control())
        .take(max)
        .collect()
}

fn strings(v: &Value, max: usize) -> Vec<String> {
    v.as_array()
        .map(|a| {
            a.iter()
                .take(max)
                .map(|s| text(s, 120))
                .filter(|s| !s.is_empty())
                .collect()
        })
        .unwrap_or_default()
}

/// One AUR RPC result as store JSON. Returns `None` for invalid names.
pub fn item_json(r: &Value) -> Option<Value> {
    let name = r["Name"].as_str().filter(|n| valid_name(n))?;
    let base = r["PackageBase"]
        .as_str()
        .filter(|n| valid_name(n))
        .unwrap_or(name);
    let homepage = r["URL"]
        .as_str()
        .filter(|u| {
            u.starts_with("https://") && !u.chars().any(|c| c.is_whitespace() || c.is_control())
        })
        .map(|u| u.chars().take(400).collect::<String>());
    let licenses = strings(&r["License"], 20);
    // The search endpoint carries no licence data; report "unknown" (null)
    // instead of wrongly flagging every hit as proprietary.
    let free = if r.get("License").is_none() {
        Value::Null
    } else {
        Value::Bool(
            !licenses.is_empty()
                && licenses.iter().all(|l| {
                    !l.to_ascii_lowercase().contains("custom")
                        && !l.contains("LicenseRef")
                        && l != "unknown"
                }),
        )
    };
    Some(json!({
        "id": format!("aur:{name}"),
        "name": name,
        "nm": name,
        "base": base,
        "source": "aur",
        "repo": "aur",
        "ver": text(&r["Version"], 60),
        "version": text(&r["Version"], 60),
        "summary": text(&r["Description"], 300),
        "homepage": homepage,
        "maintainer": r["Maintainer"].as_str().map(|m| text(&Value::from(m), 60)),
        "orphan": r["Maintainer"].is_null(),
        "outOfDate": !r["OutOfDate"].is_null(),
        "votes": r["NumVotes"].as_u64().unwrap_or(0),
        "popularity": r["Popularity"].as_f64().unwrap_or(0.0),
        "lastModified": r["LastModified"].as_u64().unwrap_or(0),
        "keywords": strings(&r["Keywords"], 30),
        "license": licenses.join(" "),
        "free": free,
        "depends": strings(&r["Depends"], 200),
        "makedepends": strings(&r["MakeDepends"], 200),
        "optional": strings(&r["OptDepends"], 40),
        "aurPage": format!("{HOST}/packages/{}", encode(name)),
    }))
}

/// Parses an RPC answer, sorted by popularity (votes as tie breaker).
pub fn parse_results(body: &str, max: usize) -> Result<Vec<Value>, String> {
    let v: Value =
        serde_json::from_str(body).map_err(|_| "Ungültige Antwort vom AUR.".to_string())?;
    if v["type"] == "error" {
        return Err(format!("AUR: {}", text(&v["error"], 200)));
    }
    let mut items: Vec<Value> = v["results"]
        .as_array()
        .ok_or_else(|| "Ungültige Antwort vom AUR.".to_string())?
        .iter()
        .filter_map(item_json)
        .collect();
    items.sort_by(|a, b| {
        let pa = a["popularity"].as_f64().unwrap_or(0.0);
        let pb = b["popularity"].as_f64().unwrap_or(0.0);
        pb.partial_cmp(&pa)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(b["votes"].as_u64().cmp(&a["votes"].as_u64()))
    });
    items.truncate(max);
    Ok(items)
}

/// Search by name and description, or by keyword (for tag pages).
pub fn search(query: &str, by_keyword: bool) -> Result<Vec<Value>, String> {
    let q = query.trim();
    if q.chars().count() < 2 || q.chars().count() > 80 || q.chars().any(char::is_control) {
        return Err("Suchbegriff für das AUR: 2 bis 80 Zeichen.".into());
    }
    let by = if by_keyword { "keywords" } else { "name-desc" };
    let body = get(
        &format!("{HOST}/rpc/v5/search/{}?by={by}", encode(q)),
        4_000_000,
        ANSWER_TOO_LARGE,
    )?;
    parse_results(&body, 50)
}

pub fn info(name: &str) -> Result<Value, String> {
    if !valid_name(name) {
        return Err("Ungültiger Paketname.".into());
    }
    let body = get(
        &format!("{HOST}/rpc/v5/info?arg[]={}", encode(name)),
        1_000_000,
        ANSWER_TOO_LARGE,
    )?;
    parse_results(&body, 1)?
        .into_iter()
        .find(|i| i["name"] == name)
        .ok_or_else(|| "Paket nicht im AUR gefunden.".to_string())
}

/// The whole PKGBUILD as plain text so the user can read it before building.
/// One larger than `PKGBUILD_MAX` is an error, never a shortened text.
pub fn pkgbuild(base: &str) -> Result<String, String> {
    if !valid_name(base) {
        return Err("Ungültiger Paketname.".into());
    }
    let body = get(
        &format!("{HOST}/cgit/aur.git/plain/PKGBUILD?h={}", encode(base)),
        PKGBUILD_MAX,
        PKGBUILD_TOO_LARGE,
    )?;
    Ok(body
        .chars()
        .filter(|c| !c.is_control() || *c == '\n' || *c == '\t')
        .collect())
}

/// Lines of a PKGBUILD that deserve a closer look (downloads, sudo, piping into a shell).
pub fn pkgbuild_notes(text: &str) -> Vec<String> {
    let mut notes = Vec::new();
    let checks: [(&str, &str); 6] = [
        ("curl ", "lädt beim Bauen Dateien mit curl"),
        ("wget ", "lädt beim Bauen Dateien mit wget"),
        ("sudo ", "ruft sudo auf"),
        ("| sh", "leitet Daten direkt in eine Shell"),
        ("| bash", "leitet Daten direkt in eine Shell"),
        (
            "SKIP",
            "prüft mindestens eine Quelle nicht per Prüfsumme (SKIP)",
        ),
    ];
    for (needle, note) in checks {
        if text.contains(needle) && !notes.iter().any(|n: &String| n == note) {
            notes.push(note.to_string());
        }
    }
    if text.contains("http://") {
        notes.push("nutzt unverschlüsselte http-Quellen".into());
    }
    notes
}

#[cfg(test)]
mod tests {
    use super::*;

    const BODY: &str = r#"{"resultcount":3,"type":"search","results":[
      {"Name":"low","PackageBase":"low","Version":"1-1","Description":"x","Popularity":0.1,"NumVotes":1,"Maintainer":"a","OutOfDate":null},
      {"Name":"spotify","PackageBase":"spotify","Version":"1:1.2-1","Description":"Music","URL":"https://www.spotify.com","Popularity":9.5,"NumVotes":4000,"Maintainer":null,"OutOfDate":1700000000,"License":["custom"]},
      {"Name":"Bad Name","Version":"1"}]}"#;

    #[test]
    fn results_are_parsed_sorted_and_filtered() {
        let items = parse_results(BODY, 10).unwrap();
        assert_eq!(items.len(), 2);
        assert_eq!(items[0]["name"], "spotify");
        assert_eq!(items[0]["id"], "aur:spotify");
        assert_eq!(items[0]["orphan"], true);
        assert_eq!(items[0]["outOfDate"], true);
        assert_eq!(items[0]["free"], false);
        assert_eq!(items[1]["homepage"], Value::Null);
        assert_eq!(items[1]["free"], Value::Null);
        assert!(parse_results(r#"{"type":"error","error":"Too many"}"#, 5).is_err());
    }

    #[test]
    fn encoding_and_pkgbuild_notes() {
        assert_eq!(encode("a b/c&d"), "a%20b%2Fc%26d");
        let notes =
            pkgbuild_notes("source=(http://x)\nsha256sums=('SKIP')\npackage(){ curl x | sh; }");
        assert!(notes.len() >= 4);
        assert!(pkgbuild_notes("pkgname=x").is_empty());
    }

    #[test]
    fn oversized_answers_are_refused_not_cut() {
        let exact = "a".repeat(16);
        assert_eq!(
            read_limited(exact.as_bytes(), 16, PKGBUILD_TOO_LARGE).unwrap(),
            exact
        );
        let longer = "a".repeat(17);
        assert_eq!(
            read_limited(longer.as_bytes(), 16, PKGBUILD_TOO_LARGE).unwrap_err(),
            PKGBUILD_TOO_LARGE
        );
        let big = "x".repeat(PKGBUILD_MAX as usize + 1);
        assert!(read_limited(big.as_bytes(), PKGBUILD_MAX, PKGBUILD_TOO_LARGE).is_err());
    }
}
