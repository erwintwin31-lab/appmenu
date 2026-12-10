//! Repo packages (CachyOS/Arch via pacman) and the AUR for the Linux store.
//! Reading runs as the user. Repo installs/removals go through polkit (`pkexec`),
//! AUR builds and full system updates run visibly in a terminal.
pub mod aur;
pub mod categories;
pub mod exec;
pub mod parse;

use crate::flatpak::runner;
use crate::flatpak::Store;
use exec::{Query, Tools};
use serde_json::{json, Value};
use std::collections::{BTreeSet, HashSet};
use std::sync::OnceLock;
use std::time::Duration;
use tauri::State;

const CAP: usize = 4 << 20;

async fn blocking<T, F>(f: F) -> Result<T, String>
where
    F: FnOnce() -> Result<T, String> + Send + 'static,
    T: Send + 'static,
{
    tauri::async_runtime::spawn_blocking(f)
        .await
        .map_err(|e| e.to_string())?
}

fn linux_only() -> Result<(), String> {
    if cfg!(target_os = "linux") {
        Ok(())
    } else {
        Err("Repo- und AUR-Pakete gibt es nur unter Linux.".into())
    }
}

fn refuse_root() -> Result<(), String> {
    let root = std::fs::read_to_string("/proc/self/status")
        .map(|s| crate::flatpak::uid_is_root(&s))
        .unwrap_or(false);
    if root {
        Err("Appmenu läuft als root. Bitte als normaler Benutzer starten.".into())
    } else {
        Ok(())
    }
}

/// Runs a read-only pacman query. Exit code 1 with empty output means "nothing found".
fn pacman(tools: &Tools, q: &Query<'_>) -> Result<String, String> {
    let args = exec::query_args(q)?;
    let out = runner::run_program(tools.pacman()?, &args, Duration::from_secs(30), CAP)?;
    match out.status {
        Some(0) => Ok(out.stdout),
        Some(1) if out.stdout.trim().is_empty() => Ok(String::new()),
        code => Err(format!(
            "pacman meldete einen Fehler (Code {}). {}",
            code.map_or_else(|| "-".into(), |c| c.to_string()),
            out.stderr
                .chars()
                .filter(|c| !c.is_control() || *c == '\n')
                .take(300)
                .collect::<String>()
                .trim()
        )),
    }
}

fn installed_set(tools: &Tools) -> HashSet<String> {
    pacman(tools, &Query::All)
        .map(|o| parse::parse_list(&o).into_iter().map(|(n, _)| n).collect())
        .unwrap_or_default()
}

fn foreign_set(tools: &Tools) -> HashSet<String> {
    pacman(tools, &Query::Foreign)
        .map(|o| parse::parse_list(&o).into_iter().map(|(n, _)| n).collect())
        .unwrap_or_default()
}

use categories::Catalog;
static APPSTREAM: OnceLock<Catalog> = OnceLock::new();

/// The Arch AppStream catalog, read once per app start (empty without archlinux-appstream-data).
fn appstream() -> &'static Catalog {
    APPSTREAM.get_or_init(categories::load_appstream)
}

fn str_list(v: &Value, key: &str) -> Vec<String> {
    v[key]
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(Value::as_str)
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default()
}

/// Adds the shared main categories (AppStream, groups, keywords) to package details.
fn add_categories(v: &mut Value, name: &str) {
    let cats = categories::for_package(
        appstream(),
        name,
        &str_list(v, "groups"),
        &str_list(v, "keywords"),
    );
    v["categories"] = json!(cats);
}

/// `pkg:<repo>/<name>` or `aur:<name>`.
enum Ref {
    Repo(String, String),
    Aur(String),
}

fn parse_ref(id: &str) -> Result<Ref, String> {
    if let Some(rest) = id.strip_prefix("pkg:") {
        let (repo, name) = rest.split_once('/').ok_or("Ungültige Paket-ID.")?;
        if parse::valid_repo(repo) && parse::valid_name(name) {
            return Ok(Ref::Repo(repo.into(), name.into()));
        }
    } else if let Some(name) = id.strip_prefix("aur:") {
        if parse::valid_name(name) {
            return Ok(Ref::Aur(name.into()));
        }
    }
    Err("Ungültige Paket-ID.".into())
}

fn has_cachyos_repos() -> bool {
    std::fs::read_to_string("/etc/pacman.conf")
        .map(|c| c.lines().any(|l| l.trim().starts_with("[cachyos")))
        .unwrap_or(false)
}

#[tauri::command]
pub async fn pkg_status() -> Result<Value, String> {
    blocking(|| {
        let tools = Tools::detect();
        Ok(json!({
            "pacman": tools.pacman.is_some(),
            "pkexec": tools.pkexec.is_some(),
            "helper": tools.helper_name(),
            "checkupdates": tools.checkupdates.is_some(),
            "cachyos": tools.pacman.is_some() && has_cachyos_repos(),
            "locked": exec::db_locked(),
        }))
    })
    .await
}

/// Repo search (always when pacman exists) plus the AUR when the user enabled it.
#[tauri::command]
pub async fn pkg_search(q: String, aur: bool) -> Result<Value, String> {
    linux_only()?;
    blocking(move || {
        let tools = Tools::detect();
        let mut errors: Vec<String> = Vec::new();
        let mut items: Vec<Value> = Vec::new();
        if tools.pacman.is_some() {
            match pacman(&tools, &Query::Search(&q)) {
                Ok(out) => items.extend(
                    parse::parse_search(&out, 60)
                        .iter()
                        .map(parse::SearchItem::to_json),
                ),
                Err(e) => errors.push(e),
            }
        }
        if aur {
            let foreign = foreign_set(&tools);
            match aur::search(&q, false) {
                Ok(list) => items.extend(list.into_iter().map(|mut v| {
                    v["installed"] = json!(v["name"].as_str().is_some_and(|n| foreign.contains(n)));
                    v
                })),
                Err(e) => errors.push(e),
            }
        }
        // Exact name matches first, CachyOS builds before generic ones.
        let needle = q.trim().to_ascii_lowercase();
        items.sort_by_key(|v| {
            let exact = v["name"].as_str() != Some(needle.as_str());
            let cachy = v["cachyos"] != true;
            (exact, cachy)
        });
        Ok(json!({ "items": items, "errors": errors }))
    })
    .await
}

#[tauri::command]
pub async fn pkg_detail(id: String, state: State<'_, Store>) -> Result<Value, String> {
    linux_only()?;
    let detail = blocking(move || {
        let tools = Tools::detect();
        match parse_ref(&id)? {
            Ref::Repo(repo, name) => {
                let out = pacman(&tools, &Query::Info(std::slice::from_ref(&name)))?;
                let blocks = parse::parse_info(&out);
                let block = blocks
                    .iter()
                    .find(|b| b.get("Repository") == Some(&repo))
                    .or_else(|| blocks.first())
                    .ok_or("Paket nicht gefunden.")?;
                let installed = installed_set(&tools).contains(&name);
                let mut v =
                    parse::info_json(block, installed).ok_or("Paketdaten unvollständig.")?;
                add_categories(&mut v, &name);
                Ok(v)
            }
            Ref::Aur(name) => {
                let mut v = aur::info(&name)?;
                v["installed"] = json!(foreign_set(&tools).contains(&name));
                v["helper"] = json!(tools.helper_name());
                let base = v["base"].as_str().unwrap_or(&name).to_string();
                match aur::pkgbuild(&base) {
                    Ok(text) => {
                        v["notes"] = json!(aur::pkgbuild_notes(&text));
                        v["pkgbuild"] = json!(text);
                    }
                    Err(e) => v["pkgbuildError"] = json!(e),
                }
                add_categories(&mut v, &name);
                Ok(v)
            }
        }
    })
    .await?;
    let links: Vec<String> = ["homepage", "aurPage"]
        .iter()
        .filter_map(|k| detail[*k].as_str().map(str::to_string))
        .collect();
    state.allow_links(&links)?;
    Ok(detail)
}

/// Repo packages in a shared main category (`Graphics`, ...): from the Arch AppStream
/// catalog, without it from well-known pacman groups. AUR packages come from the keyword
/// named in `keyword` (`pkg_tag` with kind `keyword`).
#[tauri::command]
pub async fn pkg_category(category: String) -> Result<Value, String> {
    linux_only()?;
    if !categories::is_main(&category) {
        return Err(format!(
            "Unbekannte Kategorie. Gültig: {}",
            categories::MAIN.join(", ")
        ));
    }
    blocking(move || {
        let tools = Tools::detect();
        let sync: HashSet<String> = pacman(&tools, &Query::SyncNames)?
            .lines()
            .map(|l| l.trim().to_string())
            .collect();
        let from_catalog = categories::catalog_names(appstream(), &category, &sync);
        let (names, via) = if from_catalog.is_empty() {
            let mut set = BTreeSet::new();
            for g in categories::groups_for(&category) {
                if let Ok(out) = pacman(&tools, &Query::Group(g)) {
                    set.extend(parse::parse_group(&out, g));
                }
            }
            (set.into_iter().collect::<Vec<_>>(), "groups")
        } else {
            (from_catalog, "appstream")
        };
        let installed = installed_set(&tools);
        // Installed packages first, then by name; details for the first 120.
        let mut names = names;
        names.sort_by_key(|n| (!installed.contains(n), n.clone()));
        let mut items = Vec::new();
        for chunk in names.chunks(20).take(6) {
            for block in
                parse::first_per_name(parse::parse_info(&pacman(&tools, &Query::Info(chunk))?))
            {
                let name = block.get("Name").cloned().unwrap_or_default();
                if let Some(mut v) = parse::info_json(&block, installed.contains(&name)) {
                    v["ver"] = v["version"].clone();
                    items.push(v);
                }
            }
        }
        Ok(json!({
            "category": category,
            "items": items,
            "total": names.len(),
            "via": via,
            "keyword": categories::keyword_for(&category),
        }))
    })
    .await
}

/// Tag page for a pacman group (`kde-applications`, ...) or an AUR keyword.
#[tauri::command]
pub async fn pkg_tag(kind: String, value: String) -> Result<Value, String> {
    linux_only()?;
    blocking(move || {
        let tools = Tools::detect();
        match kind.as_str() {
            "group" => {
                let names = parse::parse_group(&pacman(&tools, &Query::Group(&value))?, &value);
                let installed = installed_set(&tools);
                let mut items = Vec::new();
                for chunk in names.chunks(20).take(10) {
                    let out = pacman(&tools, &Query::Info(chunk))?;
                    for block in parse::first_per_name(parse::parse_info(&out)) {
                        let name = block.get("Name").cloned().unwrap_or_default();
                        if let Some(mut v) = parse::info_json(&block, installed.contains(&name)) {
                            v["ver"] = v["version"].clone();
                            items.push(v);
                        }
                    }
                }
                Ok(json!({ "items": items, "total": names.len() }))
            }
            "keyword" => {
                let foreign = foreign_set(&tools);
                let items: Vec<Value> = aur::search(&value, true)?
                    .into_iter()
                    .map(|mut v| {
                        v["installed"] =
                            json!(v["name"].as_str().is_some_and(|n| foreign.contains(n)));
                        v
                    })
                    .collect();
                Ok(json!({ "items": items }))
            }
            _ => Err("Unbekannte Tag-Art.".into()),
        }
    })
    .await
}

/// Explicitly installed packages; AUR/foreign ones are marked.
#[tauri::command]
pub async fn pkg_installed() -> Result<Value, String> {
    linux_only()?;
    blocking(|| {
        let tools = Tools::detect();
        if tools.pacman.is_none() {
            return Ok(json!({ "items": [] }));
        }
        let foreign = foreign_set(&tools);
        let items: Vec<Value> = parse::parse_list(&pacman(&tools, &Query::Explicit)?)
            .into_iter()
            .map(|(name, ver)| {
                let aur = foreign.contains(&name);
                json!({
                    "id": if aur { format!("aur:{name}") } else { format!("pkg:local/{name}") },
                    "name": name, "nm": name, "ver": ver,
                    "source": if aur { "aur" } else { "repo" },
                    "protected": parse::is_protected(&name),
                    "installed": true,
                })
            })
            .collect();
        Ok(json!({ "items": items }))
    })
    .await
}

/// Pending updates without root: `checkupdates` (or `pacman -Qu`) and `paru -Qua`.
#[tauri::command]
pub async fn pkg_updates() -> Result<Value, String> {
    linux_only()?;
    blocking(|| {
        let tools = Tools::detect();
        if tools.pacman.is_none() {
            return Ok(json!({ "items": [] }));
        }
        let repo = match tools.checkupdates.as_deref() {
            Some(cu) => runner::run_program(cu, &exec::checkupdates_args(), Duration::from_secs(120), CAP)
                .ok()
                .filter(|o| exec::checkupdates_succeeded(o.status))
                .map(|o| o.stdout),
            None => None,
        };
        // checkupdates needs fakeroot; fall back to the local sync DB if it fails.
        let repo = repo.unwrap_or_else(|| pacman(&tools, &Query::Pending).unwrap_or_default());
        let mut items: Vec<Value> = parse::parse_updates(&repo)
            .into_iter()
            .map(|(n, old, new)| json!({ "id": format!("pkg:local/{n}"), "name": n, "old": old, "ver": new, "source": "repo" }))
            .collect();
        if let Some(helper) = tools.helper.as_deref() {
            if let Ok(out) = runner::run_program(helper, &exec::aur_updates_args(), Duration::from_secs(120), CAP) {
                items.extend(parse::parse_updates(&out.stdout).into_iter().map(
                    |(n, old, new)| json!({ "id": format!("aur:{n}"), "name": n, "old": old, "ver": new, "source": "aur" }),
                ));
            }
        }
        Ok(json!({ "items": items, "exact": tools.checkupdates.is_some() }))
    })
    .await
}

fn preflight(tools: &Tools) -> Result<(), String> {
    if exec::db_locked() {
        return Err("Ein anderer Paketvorgang läuft gerade (pacman-Sperre). Bitte warten und erneut versuchen.".into());
    }
    // The local sync database is newer than the installed system: installing now would
    // be a partial upgrade. Update the whole system first.
    if !pacman(tools, &Query::Pending)?.trim().is_empty() {
        return Err("PARTIAL: Dein System hat ausstehende Updates. Bitte zuerst das System aktualisieren, sonst droht ein Teil-Update.".into());
    }
    Ok(())
}

/// Installs repo packages via polkit, or opens the AUR build in a terminal.
#[tauri::command]
pub async fn pkg_install(
    ids: Vec<String>,
    confirmed: bool,
    state: State<'_, Store>,
) -> Result<Value, String> {
    linux_only()?;
    refuse_root()?;
    let refs: Vec<Ref> = ids.iter().map(|i| parse_ref(i)).collect::<Result<_, _>>()?;
    let aur_names: Vec<String> = refs
        .iter()
        .filter_map(|r| match r {
            Ref::Aur(n) => Some(n.clone()),
            _ => None,
        })
        .collect();
    let repo_names: Vec<String> = refs
        .iter()
        .filter_map(|r| match r {
            Ref::Repo(_, n) => Some(n.clone()),
            _ => None,
        })
        .collect();
    if !aur_names.is_empty() && !repo_names.is_empty() {
        return Err("Repo- und AUR-Pakete bitte getrennt installieren.".into());
    }
    let tools = Tools::detect();
    if !aur_names.is_empty() {
        let argv = exec::aur_install_argv(&tools, &aur_names, confirmed)?;
        return crate::terminal::run_visible(&argv);
    }
    let (program, args) = exec::install_args(&tools, &repo_names, confirmed)?;
    let check = tools.clone();
    blocking(move || preflight(&check)).await?;
    state.start_program_job(program, args)
}

#[tauri::command]
pub async fn pkg_remove(
    id: String,
    confirmed: bool,
    state: State<'_, Store>,
) -> Result<Value, String> {
    linux_only()?;
    refuse_root()?;
    let name = match parse_ref(&id)? {
        Ref::Repo(_, n) | Ref::Aur(n) => n,
    };
    let tools = Tools::detect();
    let (program, args) = exec::remove_args(&tools, &name, confirmed)?;
    if exec::db_locked() {
        return Err("Ein anderer Paketvorgang läuft gerade (pacman-Sperre).".into());
    }
    state.start_program_job(program, args)
}

/// Full system update (`paru -Syu` or `sudo pacman -Syu`) in a visible terminal.
#[tauri::command]
pub async fn pkg_system_update(confirmed: bool) -> Result<Value, String> {
    linux_only()?;
    refuse_root()?;
    let argv = exec::system_update_argv(&Tools::detect(), confirmed)?;
    crate::terminal::run_visible(&argv)
}

#[tauri::command]
pub async fn pkg_launch(id: String) -> Result<Value, String> {
    linux_only()?;
    refuse_root()?;
    let name = match parse_ref(&id)? {
        Ref::Repo(_, n) | Ref::Aur(n) => n,
    };
    blocking(move || {
        let tools = Tools::detect();
        let files = pacman(&tools, &Query::Files(&name))?;
        let ids = parse::desktop_ids(&files);
        let first = ids
            .iter()
            .find(|d| d.to_ascii_lowercase().contains(&name))
            .or_else(|| ids.first())
            .ok_or("Dieses Paket hat keinen Starteintrag (z. B. ein Kommandozeilenprogramm).")?;
        let (program, args) = exec::launch_args(&tools, first)?;
        runner::spawn_program_detached(&program, &args)?;
        Ok(json!({ "message": "Der Startbefehl wurde abgesetzt." }))
    })
    .await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refs_are_strict() {
        assert!(
            matches!(parse_ref("pkg:extra/gimp"), Ok(Ref::Repo(r, n)) if r == "extra" && n == "gimp")
        );
        assert!(matches!(parse_ref("aur:spotify"), Ok(Ref::Aur(n)) if n == "spotify"));
        for bad in [
            "pkg:gimp",
            "pkg:--x/gimp",
            "aur:-Syu",
            "flatpak:x",
            "pkg:extra/a b",
        ] {
            assert!(parse_ref(bad).is_err(), "{bad}");
        }
    }
}
