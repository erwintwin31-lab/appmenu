//! Windows store for the CLI, modelled on UniGetUI: WinGet (official source,
//! preinstalled), Scoop (per user, never admin) and optional Chocolatey.
//! The parsers are pure and tested on every platform; process calls only run
//! on Windows. Nothing here runs a shell with user-controlled text: every
//! package name is validated before it becomes an argument.
use serde_json::{json, Map, Value};
use std::path::{Path, PathBuf};

pub(crate) const WINGET_SECTIONS: &[(&str, &str)] = &[
    ("popular", ""),
    ("browser", "browser"),
    ("development", "developer-tools"),
    ("games", "game"),
    ("graphics", "graphics"),
    ("video", "video"),
    ("music", "music"),
    ("office", "office"),
    ("communication", "chat"),
    ("security", "security"),
    ("utilities", "utility"),
];

/// Curated start page: well-known packages of the official winget source.
/// Versions and details always come live from WinGet.
pub(crate) const POPULAR: &[(&str, &str, &str)] = &[
    ("Mozilla.Firefox", "Mozilla Firefox", "Mozilla"),
    ("Google.Chrome", "Google Chrome", "Google LLC"),
    ("Brave.Brave", "Brave", "Brave Software"),
    ("VideoLAN.VLC", "VLC media player", "VideoLAN"),
    ("7zip.7zip", "7-Zip", "Igor Pavlov"),
    ("Notepad++.Notepad++", "Notepad++", "Notepad++ Team"),
    ("Microsoft.VisualStudioCode", "Visual Studio Code", "Microsoft"),
    ("Git.Git", "Git", "The Git Development Community"),
    ("Valve.Steam", "Steam", "Valve"),
    ("Discord.Discord", "Discord", "Discord Inc."),
    ("OBSProject.OBSStudio", "OBS Studio", "OBS Project"),
    ("GIMP.GIMP.3", "GIMP", "The GIMP Team"),
    ("KDE.Krita", "Krita", "KDE"),
    ("BlenderFoundation.Blender", "Blender", "Blender Foundation"),
    ("TheDocumentFoundation.LibreOffice", "LibreOffice", "The Document Foundation"),
    ("Spotify.Spotify", "Spotify", "Spotify AB"),
    ("Microsoft.PowerToys", "PowerToys", "Microsoft"),
    ("voidtools.Everything", "Everything", "voidtools"),
    ("Bitwarden.Bitwarden", "Bitwarden", "Bitwarden Inc."),
    ("KeePassXCTeam.KeePassXC", "KeePassXC", "KeePassXC Team"),
    ("Audacity.Audacity", "Audacity", "Audacity Team"),
    ("ShareX.ShareX", "ShareX", "ShareX Team"),
    ("Microsoft.WindowsTerminal", "Windows Terminal", "Microsoft"),
    ("Python.Python.3.13", "Python 3.13", "Python Software Foundation"),
];

// ---------------------------------------------------------------- WinGet

/// Reads a winget result table (search, list, upgrade). Columns are found by
/// the header positions, so the parser does not depend on the display
/// language; only the column order (Name, Id, Version, [Match|Available],
/// Source) is assumed.
pub(crate) fn winget_rows(lines: &[String], limit: usize) -> Vec<Value> {
    let Some(di) = lines
        .iter()
        .position(|l| l.trim().len() >= 5 && l.trim().chars().all(|c| c == '-'))
    else {
        return vec![];
    };
    if di == 0 {
        return vec![];
    }
    let header = crate::packages::cells(&lines[di - 1]);
    let starts: Vec<usize> = (0..header.len())
        .filter(|&i| header[i] != ' ' && (i == 0 || header[i - 1] == ' '))
        .collect();
    if starts.len() < 3 {
        return vec![];
    }
    let mut rows = vec![];
    for line in &lines[di + 1..] {
        if rows.len() >= limit {
            break;
        }
        let c = crate::packages::cells(line);
        let cell = |i: usize| -> String {
            let a = starts[i].min(c.len());
            let b = starts.get(i + 1).map_or(c.len(), |&b| b.min(c.len()));
            crate::packages::cell_text(&c[a..b]).trim().to_string()
        };
        let id = cell(1);
        // Ids never contain spaces; a cell with one means the row is not
        // aligned (footer text, second table) and is skipped.
        if !crate::packages::valid_id(&id) {
            continue;
        }
        let n = starts.len();
        let mut row = json!({"id": id, "nm": cell(0), "ver": cell(2), "source": "winget"});
        if n >= 5 {
            let third = cell(3);
            if third.contains(':') {
                row["match"] = json!(third);
            } else if !third.is_empty() {
                row["available"] = json!(third);
            }
        }
        rows.push(row);
    }
    rows
}

/// `winget show` prints `Version: 1.2.3` in most languages; used only to find
/// the matching manifest.
pub(crate) fn show_version(text: &str) -> Option<String> {
    text.lines().find_map(|l| {
        let (k, v) = l.split_once(':')?;
        let k = k.trim();
        (k.eq_ignore_ascii_case("version") || k == "Versión" || k == "Versione")
            .then(|| v.trim().to_string())
            .filter(|v| valid_version(v))
    })
}

pub(crate) fn valid_version(v: &str) -> bool {
    !v.is_empty()
        && v.len() <= 64
        && v.starts_with(|c: char| c.is_ascii_alphanumeric())
        && v.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_' | '+'))
        && !v.contains("..")
}

/// Path of a manifest in microsoft/winget-pkgs: dots in the id become folders.
pub(crate) fn manifest_url(id: &str, version: &str, file: &str) -> Option<String> {
    if !crate::packages::valid_id(id) || !valid_version(version) || id.contains("..") {
        return None;
    }
    let first = id.chars().next()?.to_ascii_lowercase();
    Some(format!(
        "https://raw.githubusercontent.com/microsoft/winget-pkgs/master/manifests/{first}/{}/{version}/{file}",
        id.replace('.', "/")
    ))
}

/// Minimal reader for the flat winget manifest YAML: top-level scalars,
/// quoted scalars, block scalars (`|`, `|-`, `>`) and lists of scalars.
/// Nested maps are skipped. Enough for the locale manifest; not a YAML parser.
pub(crate) fn manifest_fields(text: &str) -> Map<String, Value> {
    let lines: Vec<&str> = text.lines().map(|l| l.trim_end_matches('\r')).collect();
    let mut out = Map::new();
    let mut i = 0;
    while i < lines.len() {
        let line = lines[i];
        i += 1;
        if line.is_empty() || line.starts_with([' ', '#', '-']) {
            continue;
        }
        let Some((key, rest)) = line.split_once(':') else { continue };
        let key = key.trim().to_string();
        let rest = rest.trim();
        if rest.starts_with('|') || rest.starts_with('>') {
            let fold = rest.starts_with('>');
            let mut block = vec![];
            while i < lines.len() && (lines[i].starts_with(' ') || lines[i].is_empty()) {
                block.push(lines[i].strip_prefix("  ").unwrap_or(lines[i].trim_start()));
                i += 1;
            }
            let text = if fold { block.join(" ") } else { block.join("\n") };
            out.insert(key, json!(text.trim_end()));
        } else if rest.is_empty() {
            let mut items = vec![];
            while i < lines.len() && (lines[i].starts_with('-') || lines[i].starts_with(' ')) {
                let l = lines[i].trim_start();
                if let Some(item) = l.strip_prefix("- ") {
                    if !item.contains(": ") {
                        items.push(json!(unquote(item.trim())));
                    }
                }
                i += 1;
            }
            if !items.is_empty() {
                out.insert(key, Value::Array(items));
            }
        } else {
            out.insert(key, json!(unquote(rest)));
        }
    }
    out
}

fn unquote(s: &str) -> String {
    let s = s.trim();
    for q in ['"', '\''] {
        if s.len() >= 2 && s.starts_with(q) && s.ends_with(q) {
            return s[1..s.len() - 1].to_string();
        }
    }
    s.to_string()
}

/// Detail document from the locale manifest plus the raw `winget show` text.
pub(crate) fn winget_detail(id: &str, version: &str, locale: &Map<String, Value>, show: &str, user_scope: bool) -> Value {
    let s = |k: &str| locale.get(k).and_then(Value::as_str).unwrap_or("").to_string();
    let name = s("PackageName");
    let description = if s("Description").is_empty() { s("ShortDescription") } else { s("Description") };
    json!({
        "kind": "store-detail",
        "source": "winget",
        "id": id,
        "name": if name.is_empty() { id.to_string() } else { name },
        "developer": s("Publisher"),
        "summary": s("ShortDescription"),
        "description": description,
        "version": version,
        "license": s("License"),
        "licenseUrl": s("LicenseUrl"),
        "homepage": if s("PackageUrl").is_empty() { s("PublisherUrl") } else { s("PackageUrl") },
        "tags": locale.get("Tags").cloned().unwrap_or_else(|| json!([])),
        "moniker": s("Moniker"),
        "releaseNotesUrl": s("ReleaseNotesUrl"),
        "userScope": user_scope,
        "text": show,
    })
}

// ----------------------------------------------------------------- Scoop

pub(crate) fn valid_scoop_name(s: &str) -> bool {
    (1..=64).contains(&s.len())
        && s.starts_with(|c: char| c.is_ascii_alphanumeric())
        && s.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_' | '+'))
        && !s.contains("..")
}

/// `name` or `bucket/name`; both parts validated.
pub(crate) fn scoop_spec(spec: &str) -> Option<(Option<&str>, &str)> {
    match spec.split_once('/') {
        Some((b, n)) if valid_scoop_name(b) && valid_scoop_name(n) => Some((Some(b), n)),
        None if valid_scoop_name(spec) => Some((None, spec)),
        _ => None,
    }
}

/// Scoop root: `%SCOOP%` or `%USERPROFILE%\scoop`.
pub(crate) fn scoop_root() -> Option<PathBuf> {
    std::env::var_os("SCOOP")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("USERPROFILE").map(|p| PathBuf::from(p).join("scoop")))
        .filter(|p| p.is_absolute())
}

fn read_json(path: &Path) -> Option<Value> {
    let meta = std::fs::metadata(path).ok()?;
    if !meta.is_file() || meta.len() > 512 * 1024 {
        return None;
    }
    serde_json::from_slice(&std::fs::read(path).ok()?).ok()
}

fn license_of(v: &Value) -> String {
    match &v["license"] {
        Value::String(s) => s.clone(),
        Value::Object(o) => o.get("identifier").and_then(Value::as_str).unwrap_or("").to_string(),
        _ => String::new(),
    }
}

fn text_of(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Array(a) => a.iter().filter_map(Value::as_str).collect::<Vec<_>>().join("\n"),
        _ => String::new(),
    }
}

pub(crate) fn scoop_item(bucket: &str, name: &str, m: &Value) -> Value {
    json!({
        "id": format!("scoop:{bucket}/{name}"),
        "name": name,
        "nm": name,
        "ver": m["version"].as_str().unwrap_or(""),
        "summary": text_of(&m["description"]),
        "homepage": m["homepage"].as_str().unwrap_or(""),
        "license": license_of(m),
        "source": "scoop",
        "bucket": bucket,
    })
}

/// Installed buckets, `main` first; manifests live in `bucket/` or the root.
pub(crate) fn scoop_buckets(root: &Path) -> Vec<(String, PathBuf)> {
    let mut out = vec![];
    if let Ok(entries) = std::fs::read_dir(root.join("buckets")) {
        for e in entries.flatten() {
            let name = e.file_name().to_string_lossy().to_string();
            if !valid_scoop_name(&name) || !e.path().is_dir() {
                continue;
            }
            let dir = e.path().join("bucket");
            out.push((name, if dir.is_dir() { dir } else { e.path() }));
        }
    }
    out.sort_by_key(|(n, _)| (n != "main", n != "extras", n.clone()));
    out
}

/// File-based search over the local buckets (as `scoop search` does offline).
pub(crate) fn scoop_search(root: &Path, query: &str, limit: usize) -> Vec<Value> {
    let q = query.to_lowercase();
    let mut hits: Vec<(u8, String, Value)> = vec![];
    for (bucket, dir) in scoop_buckets(root) {
        let Ok(entries) = std::fs::read_dir(&dir) else { continue };
        for e in entries.flatten() {
            let path = e.path();
            if path.extension().and_then(|x| x.to_str()) != Some("json") {
                continue;
            }
            let Some(name) = path.file_stem().and_then(|s| s.to_str()).map(str::to_string) else { continue };
            if !valid_scoop_name(&name) {
                continue;
            }
            let lower = name.to_lowercase();
            let by_name = if lower == q { Some(0) } else if lower.starts_with(&q) { Some(1) } else if lower.contains(&q) { Some(2) } else { None };
            let Some(m) = (if by_name.is_some() || q.len() >= 3 { read_json(&path) } else { None }) else { continue };
            let score = match by_name {
                Some(s) => s,
                None if text_of(&m["description"]).to_lowercase().contains(&q) => 3,
                None => continue,
            };
            hits.push((score, lower, scoop_item(&bucket, &name, &m)));
        }
    }
    hits.sort_by(|a, b| (a.0, &a.1).cmp(&(b.0, &b.1)));
    hits.into_iter().take(limit).map(|h| h.2).collect()
}

fn bucket_manifest(root: &Path, bucket: Option<&str>, name: &str) -> Option<(String, Value)> {
    scoop_buckets(root)
        .into_iter()
        .filter(|(b, _)| bucket.is_none_or(|want| want == b))
        .find_map(|(b, dir)| read_json(&dir.join(format!("{name}.json"))).map(|m| (b, m)))
}

/// Download hosts of a manifest, shown so users see where files come from.
fn download_hosts(m: &Value) -> Vec<String> {
    let mut urls = vec![];
    let mut push = |v: &Value| match v {
        Value::String(s) => urls.push(s.clone()),
        Value::Array(a) => urls.extend(a.iter().filter_map(Value::as_str).map(str::to_string)),
        _ => {}
    };
    push(&m["url"]);
    if let Some(arch) = m["architecture"].as_object() {
        for a in arch.values() {
            push(&a["url"]);
        }
    }
    let mut hosts: Vec<String> = urls
        .iter()
        .filter_map(|u| u.split_once("://").map(|(_, r)| r.split(['/', '#']).next().unwrap_or("").to_string()))
        .filter(|h| !h.is_empty())
        .collect();
    hosts.sort();
    hosts.dedup();
    hosts
}

pub(crate) fn scoop_detail(root: &Path, spec: &str) -> Option<Value> {
    let (bucket, name) = scoop_spec(spec)?;
    let (bucket, m) = bucket_manifest(root, bucket, name)?;
    let installed = scoop_installed(root).into_iter().find(|i| i["name"] == name);
    let mut v = scoop_item(&bucket, name, &m);
    v["kind"] = json!("store-detail");
    v["description"] = v["summary"].clone();
    v["version"] = v["ver"].clone();
    v["developer"] = json!(bucket);
    v["notes"] = json!(text_of(&m["notes"]));
    v["depends"] = match &m["depends"] {
        Value::String(s) => json!([s]),
        Value::Array(a) => json!(a),
        _ => json!([]),
    };
    v["downloadHosts"] = json!(download_hosts(&m));
    v["installed"] = json!(installed.is_some());
    v["installedVersion"] = installed.map_or(Value::Null, |i| i["ver"].clone());
    v["userScope"] = json!(true);
    Some(v)
}

/// Apps in `apps/<name>/current` with their manifest and install info.
pub(crate) fn scoop_installed(root: &Path) -> Vec<Value> {
    let mut out = vec![];
    let Ok(entries) = std::fs::read_dir(root.join("apps")) else { return out };
    for e in entries.flatten() {
        let name = e.file_name().to_string_lossy().to_string();
        if name == "scoop" || !valid_scoop_name(&name) {
            continue;
        }
        let current = e.path().join("current");
        let Some(m) = read_json(&current.join("manifest.json")) else { continue };
        let bucket = read_json(&current.join("install.json"))
            .and_then(|i| i["bucket"].as_str().map(str::to_string))
            .filter(|b| valid_scoop_name(b))
            .unwrap_or_default();
        let mut item = scoop_item(&bucket, &name, &m);
        item["installed"] = json!(true);
        item["scope"] = json!("user");
        out.push(item);
    }
    out.sort_by(|a, b| a["name"].as_str().cmp(&b["name"].as_str()));
    out
}

/// Installed apps whose bucket has a different version. Buckets are only as
/// fresh as the last `scoop update`.
pub(crate) fn scoop_updates(root: &Path) -> Vec<Value> {
    scoop_installed(root)
        .into_iter()
        .filter_map(|mut i| {
            let name = i["name"].as_str()?.to_string();
            let bucket = i["bucket"].as_str().filter(|b| !b.is_empty()).map(str::to_string);
            let (_, m) = bucket_manifest(root, bucket.as_deref(), &name)?;
            let latest = m["version"].as_str()?.to_string();
            (latest != i["ver"].as_str().unwrap_or("") && latest != "nightly").then(|| {
                i["available"] = json!(latest);
                i
            })
        })
        .collect()
}

// ------------------------------------------------------------ Chocolatey

pub(crate) fn valid_choco_name(s: &str) -> bool {
    (1..=100).contains(&s.len())
        && s.starts_with(|c: char| c.is_ascii_alphanumeric())
        && s.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
}

/// `choco … --limit-output`: `name|version[|available|pinned]` per line.
pub(crate) fn choco_rows(text: &str, outdated: bool) -> Vec<Value> {
    text.lines()
        .filter_map(|l| {
            let parts: Vec<&str> = l.trim().split('|').collect();
            if parts.len() < 2 || !valid_choco_name(parts[0]) {
                return None;
            }
            let mut v = json!({"id": format!("choco:{}", parts[0]), "name": parts[0], "nm": parts[0], "ver": parts[1], "source": "choco"});
            if outdated {
                v["available"] = json!(parts.get(2).copied().unwrap_or(""));
                v["pinned"] = json!(parts.get(3) == Some(&"true"));
            }
            Some(v)
        })
        .collect()
}

/// `choco info <name>`: ` Key: value` lines; the description runs until the
/// next known key.
pub(crate) fn choco_info(name: &str, text: &str) -> Value {
    let mut fields: Map<String, Value> = Map::new();
    let mut current: Option<String> = None;
    let keys = ["Title", "Summary", "Description", "Tags", "Software Site", "Software License", "Software Source", "Package url", "Number of Downloads", "Release Notes", "Documentation", "Issues"];
    for raw in text.lines() {
        let l = raw.trim();
        let key = keys.iter().find(|k| l.starts_with(&format!("{k}:")) || (**k == "Package url" && l.starts_with("Package url ")));
        if let Some(k) = key {
            let value = l[k.len()..].trim_start_matches(':').trim();
            fields.insert((*k).to_string(), json!(value));
            current = Some((*k).to_string());
        } else if current.as_deref() == Some("Description") && !l.is_empty() {
            let prev = fields["Description"].as_str().unwrap_or("").to_string();
            fields.insert("Description".into(), json!(format!("{prev}\n{l}").trim().to_string()));
        } else {
            current = None;
        }
    }
    let f = |k: &str| fields.get(k).and_then(Value::as_str).unwrap_or("").to_string();
    let version = text
        .lines()
        .find_map(|l| {
            let mut w = l.split_whitespace();
            (w.next()? == name).then(|| w.next().map(str::to_string)).flatten()
        })
        .unwrap_or_default();
    let title = f("Title").split(" | ").next().unwrap_or("").to_string();
    json!({
        "kind": "store-detail",
        "source": "choco",
        "id": format!("choco:{name}"),
        "name": if title.is_empty() { name.to_string() } else { title },
        "version": version,
        "summary": f("Summary"),
        "description": if f("Description").is_empty() { f("Summary") } else { f("Description") },
        "tags": f("Tags").split_whitespace().collect::<Vec<_>>(),
        "homepage": f("Software Site"),
        "license": f("Software License"),
        "approved": text.contains("[Approved]"),
        "downloads": f("Number of Downloads").split(" | ").next().unwrap_or("").to_string(),
        "userScope": false,
    })
}

/// Plain-text rendering of a store detail for the terminal.
pub(crate) fn detail_text(v: &Value) -> String {
    let s = |k: &str| v[k].as_str().unwrap_or("").to_string();
    let mut out = vec![format!("{}  [{}]  {}", s("name"), s("source"), s("id"))];
    for (label, key) in [("Version", "version"), ("Entwickler", "developer"), ("Lizenz", "license"), ("Webseite", "homepage")] {
        if !s(key).is_empty() {
            out.push(format!("{label}: {}", s(key)));
        }
    }
    if let Some(tags) = v["tags"].as_array().filter(|t| !t.is_empty()) {
        out.push(format!("Tags: {}", tags.iter().filter_map(Value::as_str).collect::<Vec<_>>().join(", ")));
    }
    if let Some(h) = v["downloadHosts"].as_array().filter(|t| !t.is_empty()) {
        out.push(format!("Downloads von: {}", h.iter().filter_map(Value::as_str).collect::<Vec<_>>().join(", ")));
    }
    match v["source"].as_str() {
        Some("winget") if v["userScope"] == false => out.push("Hinweis: kein Benutzer-Installer; Appmenu installiert diese App nicht.".into()),
        Some("choco") => out.push("Hinweis: Chocolatey braucht Adminrechte; Änderungen nur über eine sichtbare UAC-Abfrage.".into()),
        _ => {}
    }
    if !s("description").is_empty() {
        out.push(String::new());
        out.push(s("description"));
    }
    out.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(s: &str) -> Vec<String> {
        crate::packages::clean_lines(s)
    }

    #[test]
    fn winget_tables_follow_header_positions() {
        let search = "Name             Id                Version  Match         Source\n----------------------------------------------------------------\nMozilla Firefox  Mozilla.Firefox   146.0    Tag: browser  winget\nTor Browser      TorProject.Tor…   14.0              winget\n";
        let rows = winget_rows(&lines(search), 40);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0]["id"], "Mozilla.Firefox");
        assert_eq!(rows[0]["nm"], "Mozilla Firefox");
        assert_eq!(rows[0]["match"], "Tag: browser");

        // German headers, list with an empty Available cell and a footer.
        let list = "Name            ID              Version  Verfügbar  Quelle\n------------------------------------------------------------\nGit             Git.Git         2.47.0   2.47.1     winget\nMicrosoft Edge  Microsoft.Edge  131.0               winget\n2 Aktualisierungen verfügbar.\n";
        let rows = winget_rows(&lines(list), 100);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0]["available"], "2.47.1");
        assert!(rows[1].get("available").is_none());
        assert_eq!(rows[1]["ver"], "131.0");
        assert!(winget_rows(&lines("Keine Pakete gefunden."), 10).is_empty());
    }

    #[test]
    fn wide_characters_take_two_columns_like_in_winget() {
        // WinGet pads by display width: CJK characters count twice.
        let pad = |s: &str, w: usize| format!("{s}{}", " ".repeat(w - crate::packages::cells(s).len()));
        let row = |c: [&str; 4]| format!("{}{}{}{}", pad(c[0], 17), pad(c[1], 18), pad(c[2], 9), c[3]);
        let table = [
            row(["名称", "ID", "版本", "源"]),
            "-".repeat(52),
            row(["微信", "Tencent.WeChat", "3.9.12", "winget"]),
            row(["QQ音乐", "Tencent.QQMusic", "20.43", "winget"]),
            row(["Firefox", "Mozilla.Firefox", "146.0", "winget"]),
        ]
        .join("\n");
        let rows = winget_rows(&lines(&table), 10);
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[0]["id"], "Tencent.WeChat");
        assert_eq!(rows[0]["nm"], "微信");
        assert_eq!(rows[0]["ver"], "3.9.12");
        assert_eq!(rows[1]["nm"], "QQ音乐");
        assert_eq!(rows[2]["id"], "Mozilla.Firefox");
        let gui = crate::packages::parse_table(&lines(&table));
        assert_eq!(gui[0]["nm"], "微信");
        assert_eq!(gui[1]["id"], "Tencent.QQMusic");
        assert_eq!(gui[1]["ver"], "20.43", "the version column is found without its English name");
    }

    #[test]
    fn manifest_reader_handles_real_layouts() {
        let git = "# comment\r\nPackageIdentifier: Git.Git\r\nPackageVersion: 2.47.1\r\nPublisher: The Git Development Community\r\nPackageName: Git\r\nLicense: GPL-2.0\r\nShortDescription: A free and open source distributed version control system\r\nDescription: |-\r\n  Git is a free system.\r\n  Git for Windows focuses on tools.\r\nTags:\r\n- git\r\n- vcs\r\nDocumentations:\r\n- DocumentLabel: Wiki\r\n  DocumentUrl: https://github.com/git-for-windows/git/wiki\r\nManifestType: defaultLocale\r\n";
        let f = manifest_fields(git);
        assert_eq!(f["PackageName"], "Git");
        assert_eq!(f["Description"], "Git is a free system.\nGit for Windows focuses on tools.");
        assert_eq!(f["Tags"], json!(["git", "vcs"]));
        assert!(!f.contains_key("Documentations"));
        assert_eq!(f["ManifestType"], "defaultLocale");
        let fx = manifest_fields("PackageVersion: \"146.0\"\nDefaultLocale: en-US\n");
        assert_eq!(fx["PackageVersion"], "146.0");
        let d = winget_detail("Git.Git", "2.47.1", &f, "", true);
        assert_eq!(d["developer"], "The Git Development Community");
        assert_eq!(d["license"], "GPL-2.0");
    }

    #[test]
    fn manifest_urls_are_strict() {
        assert_eq!(
            manifest_url("Mozilla.Firefox", "146.0", "Mozilla.Firefox.yaml").unwrap(),
            "https://raw.githubusercontent.com/microsoft/winget-pkgs/master/manifests/m/Mozilla/Firefox/146.0/Mozilla.Firefox.yaml"
        );
        assert!(manifest_url("Mozilla.Firefox", "../x", "a").is_none());
        assert!(manifest_url("a..b", "1.0", "a").is_none());
        assert!(manifest_url("Moz illa", "1.0", "a").is_none());
        assert_eq!(show_version("Gefunden Git [Git.Git]\nVersion: 2.47.1\nHerausgeber: X"), Some("2.47.1".into()));
        assert_eq!(show_version("Version: <script>"), None);
    }

    fn scoop_fixture() -> PathBuf {
        let root = std::env::temp_dir().join(format!("appmenu-scoop-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let main = root.join("buckets/main/bucket");
        let extras = root.join("buckets/extras/bucket");
        std::fs::create_dir_all(&main).unwrap();
        std::fs::create_dir_all(&extras).unwrap();
        std::fs::write(main.join("ripgrep.json"), r#"{"version":"16.0.0","description":"Recursively searches directories for a regex pattern.","homepage":"https://github.com/BurntSushi/ripgrep","license":"MIT","architecture":{"64bit":{"url":"https://github.com/BurntSushi/ripgrep/releases/download/16.0.0/rg.zip"}},"bin":"rg.exe"}"#).unwrap();
        std::fs::write(main.join("grep.json"), r#"{"version":"3.11","description":"Print lines matching a pattern","license":{"identifier":"GPL-3.0-only"}}"#).unwrap();
        std::fs::write(extras.join("everything.json"), r#"{"version":"1.4.1","description":"Locate files instantly, regex search","url":"https://www.voidtools.com/x.zip","depends":"vcredist"}"#).unwrap();
        std::fs::write(main.join("bad name.json"), "{}").unwrap();
        let app = root.join("apps/ripgrep/current");
        std::fs::create_dir_all(&app).unwrap();
        std::fs::write(app.join("manifest.json"), r#"{"version":"15.1.0","description":"old"}"#).unwrap();
        std::fs::write(app.join("install.json"), r#"{"bucket":"main","architecture":"64bit"}"#).unwrap();
        std::fs::create_dir_all(root.join("apps/scoop/current")).unwrap();
        root
    }

    #[test]
    fn scoop_reads_buckets_and_installed_apps() {
        let root = scoop_fixture();
        let hits = scoop_search(&root, "grep", 10);
        let names: Vec<_> = hits.iter().map(|h| h["name"].as_str().unwrap()).collect();
        assert_eq!(names, ["grep", "ripgrep"]);
        assert_eq!(hits[0]["license"], "GPL-3.0-only");
        assert_eq!(hits[1]["id"], "scoop:main/ripgrep");
        assert_eq!(scoop_search(&root, "regex", 10).len(), 2);
        let d = scoop_detail(&root, "extras/everything").unwrap();
        assert_eq!(d["downloadHosts"], json!(["www.voidtools.com"]));
        assert_eq!(d["depends"], json!(["vcredist"]));
        assert!(scoop_detail(&root, "main/everything").is_none());
        let r = scoop_detail(&root, "ripgrep").unwrap();
        assert_eq!(r["installedVersion"], "15.1.0");
        assert_eq!(r["downloadHosts"], json!(["github.com"]));
        let up = scoop_updates(&root);
        assert_eq!(up.len(), 1);
        assert_eq!(up[0]["available"], "16.0.0");
        assert!(scoop_spec("../x").is_none());
        assert!(scoop_spec("main/a b").is_none());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn choco_output_is_parsed() {
        let rows = choco_rows("Chocolatey v2.4.1\nvlc|3.0.21\ngit|2.45.0|2.47.1|false\nbad name|1\n", true);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[1]["available"], "2.47.1");
        let info = choco_info("vlc", "Chocolatey v2.4.1\nvlc 3.0.21 [Approved]\n Title: VLC media player | Published: 6/10/2024\n Number of Downloads: 1234 | Downloads for this version: 12\n Tags: vlc media player\n Software Site: https://www.videolan.org/vlc/\n Software License: https://www.videolan.org/legal.html\n Summary: VLC Media Player\n Description: VLC is a free player.\n  It plays everything.\n Release Notes: https://x\n\n1 packages found.\n");
        assert_eq!(info["name"], "VLC media player");
        assert_eq!(info["version"], "3.0.21");
        assert_eq!(info["approved"], true);
        assert_eq!(info["description"], "VLC is a free player.\nIt plays everything.");
        assert_eq!(info["tags"], json!(["vlc", "media", "player"]));
        assert!(!valid_choco_name("x;calc"));
    }
}

/// Process calls; only built where WinGet/Scoop/Chocolatey can exist.
#[cfg(not(target_os = "linux"))]
pub(crate) mod ops {
    use super::*;
    use crate::{confirm, packages, require_success, run_command, safety, strings, terminal_text, winget, Context, Failure, Result};
    use std::io::Read;
    use std::process::Command;
    use std::time::Duration;

    const AGREE: &[&str] = &["--source", "winget", "--accept-source-agreements", "--disable-interactivity"];

    fn args(base: &[&str]) -> Vec<String> {
        strings(&[base, AGREE].concat())
    }

    fn table(base: &[&str], limit: usize, ctx: &Context) -> Result<Vec<Value>> {
        let r = winget(&args(base), ctx, false)?;
        // 0x8A150014: no package found.
        if r.status.code().map(|c| c as u32) == Some(0x8a15_0014) {
            return Ok(vec![]);
        }
        let r = require_success(r, "WinGet")?;
        Ok(winget_rows(&packages::clean_lines(&r.stdout), limit))
    }

    pub(crate) fn sections() -> Value {
        json!({"sections": WINGET_SECTIONS.iter().map(|s| s.0).collect::<Vec<_>>()})
    }

    pub(crate) fn browse(section: &str, ctx: &Context) -> Result<Value> {
        let Some((key, tag)) = WINGET_SECTIONS.iter().find(|s| s.0 == section) else {
            return Err(Failure::usage(format!("Unbekannter Bereich. Möglich: {}", WINGET_SECTIONS.iter().map(|s| s.0).collect::<Vec<_>>().join(", "))));
        };
        if tag.is_empty() {
            let items: Vec<Value> = POPULAR.iter().map(|(id, nm, dev)| json!({"id": id, "nm": nm, "developer": dev, "source": "winget"})).collect();
            return Ok(json!({"section": key, "curated": true, "items": items}));
        }
        Ok(json!({"section": key, "tag": tag, "items": table(&["search", "--tag", tag], 60, ctx)?}))
    }

    pub(crate) fn tag(tag: &str, ctx: &Context) -> Result<Value> {
        let t = crate::validate_query(tag)?;
        Ok(json!({"tag": t, "items": table(&["search", "--tag", t], 60, ctx)?}))
    }

    pub(crate) fn search(query: &str, ctx: &Context) -> Result<Value> {
        let q = crate::validate_query(query)?;
        Ok(json!({"items": table(&["search", "--query", q], 40, ctx)?}))
    }

    fn fetch(url: &str) -> Option<String> {
        let client = reqwest::blocking::Client::builder()
            .timeout(Duration::from_secs(10))
            .redirect(reqwest::redirect::Policy::none())
            .user_agent(concat!("appmenu-cli/", env!("CARGO_PKG_VERSION")))
            .build()
            .ok()?;
        let r = client.get(url).send().ok()?;
        if !r.status().is_success() {
            return None;
        }
        let mut s = String::new();
        r.take(256 * 1024 + 1).read_to_string(&mut s).ok()?;
        (s.len() <= 256 * 1024).then_some(s)
    }

    /// Structured details from the official manifests; `winget show --scope user`
    /// tells whether a per-user installer exists.
    pub(crate) fn detail(id: &str, ctx: &Context) -> Result<Value> {
        if !packages::valid_id(id) {
            return Err(Failure::usage("Ungültige exakte Paket-ID."));
        }
        let user = winget(&strings(&packages::user_installer_args("show", id)), ctx, false)?;
        let user_scope = user.status.success();
        let show = if user_scope { user } else { require_success(winget(&args(&["show", "--id", id, "--exact"]), ctx, false)?, "Paketdetails")? };
        let text: String = packages::clean_lines(&show.stdout).into_iter().take(45).map(|s| terminal_text(&s)).collect::<Vec<_>>().join("\n");
        let version = show_version(&text)
            .or_else(|| table(&["search", "--id", id, "--exact"], 1, ctx).ok()?.first()?["ver"].as_str().map(str::to_string))
            .unwrap_or_default();
        let locale = (!version.is_empty())
            .then(|| {
                let def = manifest_fields(&fetch(&manifest_url(id, &version, &format!("{id}.yaml"))?)?);
                let loc = def.get("DefaultLocale").and_then(Value::as_str).filter(|l| l.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')).unwrap_or("en-US").to_string();
                Some(manifest_fields(&fetch(&manifest_url(id, &version, &format!("{id}.locale.{loc}.yaml"))?)?))
            })
            .flatten()
            .unwrap_or_default();
        ctx.check()?;
        Ok(winget_detail(id, &version, &locale, &text, user_scope))
    }

    pub(crate) fn list(ctx: &Context) -> Result<Value> {
        let mut items = table(&["list"], 500, ctx)?;
        for i in &mut items {
            i["installed"] = json!(true);
        }
        Ok(json!({"kind": "installed", "items": items}))
    }

    pub(crate) fn updates(ctx: &Context) -> Result<Value> {
        Ok(json!({"kind": "updates", "items": table(&["upgrade"], 500, ctx)?.into_iter().filter(|i| i.get("available").is_some()).collect::<Vec<_>>()}))
    }

    fn live(command: Vec<String>, ctx: &Context) -> Result<Value> {
        safety::require_normal_process().map_err(Failure::error)?;
        let r = winget(&command, ctx, true)?;
        Ok(json!({"ok": r.status.success(), "code": r.status.code()}))
    }

    pub(crate) fn update(ids: &[String], all: bool, yes: bool, ctx: &Context) -> Result<Value> {
        let ids: Vec<String> = if all { updates(ctx)?["items"].as_array().into_iter().flatten().filter_map(|i| i["id"].as_str().map(str::to_string)).collect() } else { ids.to_vec() };
        if ids.is_empty() {
            return Ok(json!({"message": "Alles aktuell, keine Updates verfügbar.", "results": []}));
        }
        if !ids.iter().all(|i| packages::valid_id(i)) {
            return Err(Failure::usage("Ungültige Paket-ID."));
        }
        confirm(&format!("Diese Apps über WinGet aktualisieren: {}?\nInstaller systemweiter Apps können selbst eine UAC-Abfrage zeigen.", ids.join(", ")), yes, ctx)?;
        let mut results = vec![];
        for id in &ids {
            ctx.check()?;
            crate::emit_live(&format!("\n== {id} ==\n"));
            let mut v = live(args(&["upgrade", "--id", id, "--exact", "--silent", "--accept-package-agreements"]), ctx)?;
            v["id"] = json!(id);
            results.push(v);
        }
        Ok(json!({"results": results}))
    }

    pub(crate) fn remove(id: &str, yes: bool, ctx: &Context) -> Result<Value> {
        if !packages::valid_id(id) {
            return Err(Failure::usage("Ungültige exakte Paket-ID."));
        }
        confirm(&format!("{id} über WinGet deinstallieren?"), yes, ctx)?;
        let mut v = live(args(&["uninstall", "--id", id, "--exact", "--silent"]), ctx)?;
        v["id"] = json!(id);
        Ok(v)
    }

    // ------------------------------------------------------------ Scoop

    fn root() -> Result<PathBuf> {
        scoop_root().filter(|r| r.join("shims").is_dir()).ok_or_else(|| Failure::error("Scoop ist nicht installiert. Anleitung: https://scoop.sh (läuft ohne Adminrechte)."))
    }

    fn scoop_run(argv: &[&str], ctx: &Context, progress: bool) -> Result<crate::Captured> {
        safety::require_normal_process().map_err(Failure::error)?;
        let shim = root()?.join("shims").join("scoop.cmd");
        if !shim.is_file() {
            return Err(Failure::error("scoop.cmd fehlt im Scoop-Ordner."));
        }
        let mut cmd = Command::new(shim);
        cmd.args(argv);
        run_command(&mut cmd, ctx, progress)
    }

    fn scoop_names(names: &[String]) -> Result<Vec<String>> {
        if names.is_empty() || names.len() > 10 || !names.iter().all(|n| scoop_spec(n.trim_start_matches("scoop:")).is_some()) {
            return Err(Failure::usage("1 bis 10 Scoop-Pakete angeben (name oder bucket/name)."));
        }
        Ok(names.iter().map(|n| n.trim_start_matches("scoop:").to_string()).collect())
    }

    pub(crate) fn scoop(action: &crate::ScoopAction, ctx: &Context) -> Result<Value> {
        use crate::ScoopAction as A;
        match action {
            A::Status => Ok(scoop_status()),
            A::Search { query } => Ok(json!({"items": scoop_search(&root()?, crate::validate_query(query)?, 60)})),
            A::Detail { name } => scoop_detail(&root()?, name.trim_start_matches("scoop:")).ok_or_else(|| Failure::error("Paket in keinem Scoop-Bucket gefunden.")),
            A::List => Ok(json!({"kind": "installed", "items": scoop_installed(&root()?)})),
            A::Updates => Ok(json!({"kind": "updates", "items": scoop_updates(&root()?), "note": "Stand der lokalen Buckets; mit `scoop refresh` aktualisieren."})),
            A::Install { names, dry_run, yes } => {
                let names = scoop_names(names)?;
                let root = root()?;
                let plan: Vec<Value> = names.iter().map(|n| scoop_detail(&root, n).ok_or_else(|| Failure::error(format!("{n}: in keinem Bucket gefunden.")))).collect::<Result<_>>()?;
                if *dry_run {
                    return Ok(json!({"dry_run": true, "scope": "user", "plan": plan}));
                }
                eprintln!("Installationsplan:\n{}", plan.iter().map(detail_text).collect::<Vec<_>>().join("\n\n"));
                confirm("Diese Scoop-Pakete für dein Benutzerkonto installieren (ohne Adminrechte)?", *yes, ctx)?;
                let mut argv = vec!["install"];
                argv.extend(names.iter().map(String::as_str));
                let r = scoop_run(&argv, ctx, true)?;
                Ok(json!({"scope": "user", "ok": r.status.success(), "code": r.status.code(), "names": names}))
            }
            A::Remove { name, yes } => {
                let name = scoop_names(std::slice::from_ref(name))?.remove(0);
                let plain = name.rsplit('/').next().unwrap_or(&name).to_string();
                confirm(&format!("{plain} aus Scoop entfernen?"), *yes, ctx)?;
                let r = scoop_run(&["uninstall", &plain], ctx, true)?;
                Ok(json!({"ok": r.status.success(), "code": r.status.code(), "name": plain}))
            }
            A::Update { names, all, yes } => {
                let names: Vec<String> = if *all { scoop_updates(&root()?).iter().filter_map(|i| i["name"].as_str().map(str::to_string)).collect() } else { scoop_names(names)?.into_iter().map(|n| n.rsplit('/').next().unwrap_or(&n).to_string()).collect() };
                if names.is_empty() {
                    return Ok(json!({"message": "Alles aktuell, keine Updates verfügbar."}));
                }
                confirm(&format!("Diese Scoop-Pakete aktualisieren: {}?", names.join(", ")), *yes, ctx)?;
                let mut argv = vec!["update"];
                argv.extend(names.iter().map(String::as_str));
                let r = scoop_run(&argv, ctx, true)?;
                Ok(json!({"ok": r.status.success(), "code": r.status.code(), "names": names}))
            }
            A::Refresh => {
                let r = scoop_run(&["update"], ctx, true)?;
                Ok(json!({"ok": r.status.success(), "code": r.status.code(), "message": "Scoop und Buckets aktualisiert."}))
            }
        }
    }

    pub(crate) fn scoop_status() -> Value {
        let root = scoop_root();
        let ready = root.as_ref().is_some_and(|r| r.join("shims").join("scoop.cmd").is_file());
        let buckets: Vec<String> = root.as_deref().map(scoop_buckets).unwrap_or_default().into_iter().map(|b| b.0).collect();
        json!({"installed": ready, "root": root, "buckets": buckets, "admin": false})
    }

    // ------------------------------------------------------- Chocolatey

    fn choco_path() -> Option<PathBuf> {
        std::env::var_os("ChocolateyInstall")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("ProgramData").map(|p| PathBuf::from(p).join("chocolatey")))
            .map(|p| p.join("bin").join("choco.exe"))
            .filter(|p| p.is_absolute() && p.is_file())
    }

    fn choco_run(argv: &[&str], ctx: &Context) -> Result<crate::Captured> {
        let path = choco_path().ok_or_else(|| Failure::error("Chocolatey ist nicht installiert (optional, https://chocolatey.org)."))?;
        let mut cmd = Command::new(path);
        cmd.args(argv);
        require_success(run_command(&mut cmd, ctx, false)?, "Chocolatey")
    }

    /// Chocolatey changes need admin rights. Appmenu itself stays unelevated
    /// and asks Windows to start choco in its own visible, elevated console
    /// (UAC). Names are validated; values travel via environment variables,
    /// never inside the PowerShell script text.
    fn choco_elevated(verb: &str, names: &[String], ctx: &Context) -> Result<Value> {
        safety::require_normal_process().map_err(Failure::error)?;
        let path = choco_path().ok_or_else(|| Failure::error("Chocolatey ist nicht installiert."))?;
        let ps = std::env::var_os("SystemRoot").map(PathBuf::from).ok_or_else(|| Failure::error("SystemRoot fehlt."))?.join("System32").join("WindowsPowerShell").join("v1.0").join("powershell.exe");
        let script = "$p = Start-Process -FilePath $env:APPMENU_CHOCO -ArgumentList $env:APPMENU_ARGS -Verb RunAs -Wait -PassThru; exit $p.ExitCode";
        let mut cmd = Command::new(ps);
        cmd.args(["-NoProfile", "-NonInteractive", "-Command", script])
            .env("APPMENU_CHOCO", path)
            .env("APPMENU_ARGS", format!("{verb} {} -y", names.join(" ")));
        let r = run_command(&mut cmd, ctx, true)?;
        Ok(json!({"ok": r.status.success(), "code": r.status.code(), "names": names, "elevated": "uac"}))
    }

    fn choco_names(names: &[String]) -> Result<Vec<String>> {
        let n: Vec<String> = names.iter().map(|n| n.trim_start_matches("choco:").to_string()).collect();
        if n.is_empty() || n.len() > 10 || !n.iter().all(|x| valid_choco_name(x)) {
            return Err(Failure::usage("1 bis 10 gültige Chocolatey-Paketnamen angeben."));
        }
        Ok(n)
    }

    pub(crate) fn choco(action: &crate::ChocoAction, ctx: &Context) -> Result<Value> {
        use crate::ChocoAction as A;
        match action {
            A::Status => Ok(json!({"installed": choco_path().is_some(), "path": choco_path(), "admin": true})),
            A::Search { query } => {
                let q = crate::validate_query(query)?;
                Ok(json!({"items": choco_rows(&choco_run(&["search", q, "--limit-output", "--page-size", "40"], ctx)?.stdout, false)}))
            }
            A::Detail { name } => {
                let n = choco_names(std::slice::from_ref(name))?.remove(0);
                Ok(choco_info(&n, &terminal_text(&choco_run(&["info", &n], ctx)?.stdout)))
            }
            A::List => Ok(json!({"kind": "installed", "items": choco_rows(&choco_run(&["list", "--limit-output"], ctx)?.stdout, false)})),
            A::Updates => Ok(json!({"kind": "updates", "items": choco_rows(&choco_run(&["outdated", "--limit-output"], ctx)?.stdout, true)})),
            A::Install { names, dry_run, yes } => {
                let n = choco_names(names)?;
                if *dry_run {
                    return Ok(json!({"dry_run": true, "scope": "machine", "elevated": "uac", "names": n}));
                }
                confirm(&format!("Chocolatey installiert systemweit und braucht Adminrechte.\nWindows fragt gleich per UAC. Installieren: {}?", n.join(", ")), *yes, ctx)?;
                choco_elevated("install", &n, ctx)
            }
            A::Remove { name, yes } => {
                let n = choco_names(std::slice::from_ref(name))?;
                confirm(&format!("{} über Chocolatey deinstallieren (UAC-Abfrage)?", n[0]), *yes, ctx)?;
                choco_elevated("uninstall", &n, ctx)
            }
            A::Update { names, all, yes } => {
                let n = if *all { choco_rows(&choco_run(&["outdated", "--limit-output"], ctx)?.stdout, true).into_iter().filter(|r| r["pinned"] != true).filter_map(|r| r["name"].as_str().map(str::to_string)).collect() } else { choco_names(names)? };
                if n.is_empty() {
                    return Ok(json!({"message": "Alles aktuell, keine Updates verfügbar."}));
                }
                confirm(&format!("Diese Chocolatey-Pakete aktualisieren (UAC-Abfrage): {}?", n.join(", ")), *yes, ctx)?;
                choco_elevated("upgrade", &n, ctx)
            }
        }
    }

    pub(crate) fn status() -> Value {
        json!({"scoop": scoop_status(), "choco": {"installed": choco_path().is_some(), "admin": true}})
    }
}
