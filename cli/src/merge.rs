//! One app, several sources: groups Flathub, repo and AUR hits that name the same app.
//! Same rules as `src/store-merge.js`; both are checked against
//! `tests/fixtures/merge-cases.json`.
use serde_json::{json, Value};
use std::collections::HashMap;

const GENERIC: [&str; 12] = [
    "app",
    "application",
    "client",
    "desktop",
    "gui",
    "gtk",
    "qt",
    "launcher",
    "flatpak",
    "linux",
    "stable",
    "beta",
];

fn norm(s: &str) -> String {
    s.chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .map(|c| c.to_ascii_lowercase())
        .collect()
}

/// `flathub`, `repo` or `aur`, like the source filter in the interface.
pub fn source_of(v: &Value) -> &'static str {
    match v["source"].as_str() {
        Some("aur") => "aur",
        Some("repo") => "repo",
        _ => "flathub",
    }
}

fn rank(source: &str) -> u8 {
    match source {
        "flathub" => 0,
        "repo" => 1,
        _ => 2,
    }
}

fn text<'a>(v: &'a Value, a: &str, b: &str) -> &'a str {
    v[a].as_str()
        .filter(|s| !s.is_empty())
        .or_else(|| v[b].as_str())
        .unwrap_or("")
}

/// The names under which an entry counts as "the same app".
pub fn keys(v: &Value) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut add = |k: String| {
        if k.len() >= 3 && !GENERIC.contains(&k.as_str()) && !out.contains(&k) {
            out.push(k);
        }
    };
    let src = source_of(v);
    if src == "flathub" {
        add(norm(text(v, "nm", "name")));
        add(norm(
            v["id"]
                .as_str()
                .unwrap_or("")
                .rsplit('.')
                .next()
                .unwrap_or(""),
        ));
    } else {
        let name = text(v, "name", "nm");
        add(norm(name));
        if src == "aur" {
            let base = name
                .strip_suffix("-bin")
                .or_else(|| name.strip_suffix("-git"))
                .unwrap_or(name);
            add(norm(base));
        }
    }
    out
}

fn find(parent: &mut [usize], i: usize) -> usize {
    let mut r = i;
    while parent[r] != r {
        r = parent[r];
    }
    let mut j = i;
    while parent[j] != r {
        let next = parent[j];
        parent[j] = r;
        j = next;
    }
    r
}

/// Groups the list. The first entry of each group gets `also` with the other sources:
/// the installed entry first, otherwise Flathub, then repo, then AUR.
pub fn merge(items: &[Value]) -> Vec<Value> {
    let mut parent: Vec<usize> = (0..items.len()).collect();
    let mut owner: HashMap<String, usize> = HashMap::new();
    for (i, v) in items.iter().enumerate() {
        for k in keys(v) {
            match owner.get(&k) {
                Some(&o) => {
                    let (a, b) = (find(&mut parent, i), find(&mut parent, o));
                    parent[a] = b;
                }
                None => {
                    owner.insert(k, i);
                }
            }
        }
    }
    let mut groups: Vec<(usize, Vec<usize>)> = Vec::new();
    for i in 0..items.len() {
        let r = find(&mut parent, i);
        match groups.iter_mut().find(|(root, _)| *root == r) {
            Some((_, g)) => g.push(i),
            None => groups.push((r, vec![i])),
        }
    }
    groups.sort_by_key(|(_, g)| g[0]);
    let mut out = Vec::new();
    for (_, idx) in groups {
        let list: Vec<&Value> = idx.iter().map(|&i| &items[i]).collect();
        // Two Flathub app IDs are two different apps: such a group is not merged.
        if list.iter().filter(|v| source_of(v) == "flathub").count() > 1 {
            for v in list {
                let mut v = v.clone();
                v["also"] = json!([]);
                out.push(v);
            }
            continue;
        }
        let mut sorted = list.clone();
        sorted.sort_by_key(|v| (v["installed"] != true, rank(source_of(v))));
        let also: Vec<Value> = sorted[1..]
            .iter()
            .map(|v| {
                json!({
                    "id": v["id"],
                    "source": source_of(v),
                    "repo": v["repo"].as_str().unwrap_or(""),
                    "name": text(v, "nm", "name"),
                    "ver": v["ver"].as_str().unwrap_or(""),
                })
            })
            .collect();
        let mut first = sorted[0].clone();
        first["also"] = json!(also);
        out.push(first);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shared_cases_match_the_interface() {
        let cases: Value =
            serde_json::from_str(include_str!("../../tests/fixtures/merge-cases.json")).unwrap();
        for c in cases["cases"].as_array().unwrap() {
            let items = c["items"].as_array().unwrap();
            let got: Vec<Vec<String>> = merge(items)
                .iter()
                .map(|v| {
                    let mut g = vec![v["id"].as_str().unwrap().to_string()];
                    for a in v["also"].as_array().unwrap() {
                        g.push(a["id"].as_str().unwrap().to_string());
                    }
                    g
                })
                .collect();
            let want: Vec<Vec<String>> = serde_json::from_value(c["groups"].clone()).unwrap();
            assert_eq!(got, want, "{}", c["name"]);
        }
    }

    #[test]
    fn generic_and_short_keys_are_ignored() {
        assert_eq!(
            keys(&json!({"id": "com.spotify.Client", "nm": "Spotify"})),
            ["spotify"]
        );
        assert!(keys(&json!({"id": "aur:qt", "name": "qt", "source": "aur"})).is_empty());
    }
}
