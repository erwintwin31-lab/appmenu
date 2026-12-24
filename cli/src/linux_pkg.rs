//! Repo packages (CachyOS/Arch) and the AUR for the CLI, with the same core as the app.
//! The CLI already runs in a terminal, so pacman/paru run here with visible prompts.
use crate::flatpak::runner;
use crate::pacman::{aur, categories, exec, parse};
use crate::{confirm, Context, Failure, Result};
use exec::{Query, Tools};
use serde_json::{json, Value};
use std::collections::{BTreeSet, HashSet};
use std::process::Command;
use std::time::Duration;

const CAP: usize = 4 << 20;

fn err(e: String) -> Failure {
    Failure::error(e)
}

fn refuse_root() -> Result<()> {
    if crate::safety::running_as_root() {
        Err(Failure::error("appmenu-cli läuft als root. Bitte als normaler Benutzer starten; Admin-Rechte fragt pacman/paru selbst ab."))
    } else {
        Ok(())
    }
}

fn pacman(tools: &Tools, q: &Query<'_>, ctx: &Context) -> Result<String> {
    ctx.check()?;
    let args = exec::query_args(q).map_err(err)?;
    let out =
        runner::run_program(tools.pacman().map_err(err)?, &args, ctx.timeout, CAP).map_err(err)?;
    ctx.check()?;
    // A failed query is an error, never "nothing found" or "up to date".
    exec::query_output(out.status, &out.stdout, &out.stderr).map_err(err)
}

fn set(out: &str) -> HashSet<String> {
    parse::parse_list(out).into_iter().map(|(n, _)| n).collect()
}

fn tools() -> Result<Tools> {
    let t = Tools::detect();
    t.pacman().map_err(err)?;
    Ok(t)
}

pub fn status() -> Value {
    let t = Tools::detect();
    json!({
        "pacman": t.pacman.is_some(),
        "pkexec": t.pkexec.is_some(),
        "helper": t.helper_name(),
        "checkupdates": t.checkupdates.is_some(),
        "locked": exec::db_locked(),
    })
}

pub fn search(query: &str, with_aur: bool, ctx: &Context) -> Result<Value> {
    let t = tools()?;
    let mut items: Vec<Value> = parse::parse_search(&pacman(&t, &Query::Search(query), ctx)?, 60)
        .iter()
        .map(parse::SearchItem::to_json)
        .collect();
    let mut errors = Vec::new();
    if with_aur {
        ctx.check()?;
        let foreign = set(&pacman(&t, &Query::Foreign, ctx)?);
        match aur::search(query, false) {
            Ok(list) => items.extend(list.into_iter().map(|mut v| {
                v["installed"] = json!(v["name"].as_str().is_some_and(|n| foreign.contains(n)));
                v
            })),
            Err(e) => errors.push(e),
        }
    }
    let needle = query.trim().to_ascii_lowercase();
    items.sort_by_key(|v| {
        (
            v["name"].as_str() != Some(needle.as_str()),
            v["cachyos"] != true,
        )
    });
    Ok(json!({ "kind": "pkg-search", "items": items, "errors": errors }))
}

/// Finds a repo package by name (`gimp` or `extra/gimp`).
fn repo_info(t: &Tools, name: &str, ctx: &Context) -> Result<Value> {
    let (repo, name) = parse::split_target(name).ok_or_else(|| {
        Failure::error(format!(
            "Ungültiger Paketname: {}",
            name.chars().take(60).collect::<String>()
        ))
    })?;
    let out = pacman(t, &Query::Info(&[name.to_string()]), ctx)?;
    let blocks = parse::parse_info(&out);
    let block = blocks
        .iter()
        .find(|b| repo.is_none_or(|r| b.get("Repository").map(String::as_str) == Some(r)))
        .ok_or_else(|| {
            Failure::error(format!(
                "{name} ist in keinem Repo. Für AUR-Pakete --aur angeben."
            ))
        })?;
    let installed = set(&pacman(t, &Query::All, ctx)?).contains(name);
    let mut v = parse::info_json(block, installed)
        .ok_or_else(|| Failure::error("Paketdaten unvollständig."))?;
    categories::add_to(&mut v, name);
    v["kind"] = json!("pkg-detail");
    Ok(v)
}

/// Repo packages in a shared main category (AppStream catalog, else pacman groups);
/// with `aur` also AUR packages with the category keyword.
pub fn category(cat: &str, with_aur: bool, ctx: &Context) -> Result<Value> {
    if !categories::is_main(cat) {
        return Err(Failure::usage(format!(
            "Unbekannte Kategorie. Gültig: {}",
            categories::MAIN.join(", ")
        )));
    }
    let t = tools()?;
    let sync: HashSet<String> = pacman(&t, &Query::SyncNames, ctx)?
        .lines()
        .map(|l| l.trim().to_string())
        .collect();
    let mut names = categories::catalog_names(categories::appstream(), cat, &sync);
    let via = if names.is_empty() {
        let mut set = std::collections::BTreeSet::new();
        for g in categories::groups_for(cat) {
            set.extend(parse::parse_group(&pacman(&t, &Query::Group(g), ctx)?, g));
        }
        names = set.into_iter().collect();
        "groups"
    } else {
        "appstream"
    };
    let installed = set(&pacman(&t, &Query::All, ctx)?);
    names.sort_by_key(|n| (!installed.contains(n), n.clone()));
    let mut items = Vec::new();
    for chunk in names.chunks(20).take(6) {
        for block in
            parse::first_per_name(parse::parse_info(&pacman(&t, &Query::Info(chunk), ctx)?))
        {
            let n = block.get("Name").cloned().unwrap_or_default();
            if let Some(mut v) = parse::info_json(&block, installed.contains(&n)) {
                v["ver"] = v["version"].clone();
                items.push(v);
            }
        }
    }
    let mut errors = Vec::new();
    if with_aur {
        if let Some(k) = categories::keyword_for(cat) {
            ctx.check()?;
            match aur::search(k, true) {
                Ok(list) => items.extend(list),
                Err(e) => errors.push(e),
            }
        }
    }
    Ok(
        json!({ "kind": "pkg-search", "category": cat, "via": via, "total": names.len(), "items": items, "errors": errors }),
    )
}

fn aur_info(t: &Tools, name: &str, ctx: &Context) -> Result<Value> {
    ctx.check()?;
    let mut v = aur::info(name).map_err(err)?;
    v["installed"] = json!(set(&pacman(t, &Query::Foreign, ctx)?).contains(name));
    v["helper"] = json!(t.helper_name());
    let base = v["base"].as_str().unwrap_or(name).to_string();
    match aur::pkgbuild(&base) {
        Ok(text) => {
            v["notes"] = json!(aur::pkgbuild_notes(&text));
            v["pkgbuild"] = json!(text);
        }
        Err(e) => v["pkgbuildError"] = json!(e),
    }
    categories::add_to(&mut v, name);
    v["kind"] = json!("pkg-detail");
    Ok(v)
}

pub fn detail(name: &str, is_aur: bool, ctx: &Context) -> Result<Value> {
    let t = tools()?;
    if is_aur {
        aur_info(&t, name, ctx)
    } else {
        repo_info(&t, name, ctx)
    }
}

pub fn detail_text(v: &Value, show_pkgbuild: bool) -> String {
    let s = |k: &str| v[k].as_str().unwrap_or("").to_string();
    let list = |k: &str| {
        v[k].as_array()
            .map(|a| {
                a.iter()
                    .filter_map(Value::as_str)
                    .collect::<Vec<_>>()
                    .join(", ")
            })
            .unwrap_or_default()
    };
    let source = if v["source"] == "aur" {
        "AUR (von Nutzern eingereicht, nicht geprüft)".to_string()
    } else if v["cachyos"] == true {
        format!("{} (CachyOS, optimiert)", s("repo"))
    } else {
        s("repo")
    };
    let mut lines = vec![
        format!("{}  {}", s("name"), s("version")),
        s("summary"),
        format!(
            "Quelle: {source} · Lizenz: {}{}",
            if s("license").is_empty() {
                "?".into()
            } else {
                s("license")
            },
            if v["free"] == true { " (frei)" } else { "" }
        ),
    ];
    if v["installed"] == true {
        lines.push("Installiert".into());
    }
    if v["protected"] == true {
        lines.push("Systempaket: Appmenu entfernt es nicht.".into());
    }
    for (label, key) in [
        ("Gruppen (Tags)", "groups"),
        ("Schlagwörter (Tags)", "keywords"),
        ("Kategorien", "categories"),
        ("Abhängigkeiten", "depends"),
        ("Zum Bauen", "makedepends"),
    ] {
        let l = list(key);
        if !l.is_empty() {
            lines.push(format!(
                "{label}: {}",
                l.chars().take(600).collect::<String>()
            ));
        }
    }
    for (label, key) in [
        ("Download", "downloadSize"),
        ("Installiert", "installedSize"),
    ] {
        if !s(key).is_empty() {
            lines.push(format!("{label}: {}", s(key)));
        }
    }
    if v["source"] == "aur" {
        lines.push(format!(
            "Betreuer: {} · Stimmen: {}{}",
            v["maintainer"].as_str().unwrap_or("verwaist (niemand)"),
            v["votes"],
            if v["outOfDate"] == true {
                " · als veraltet markiert"
            } else {
                ""
            }
        ));
        let notes = list("notes");
        let pkgbuild_error = s("pkgbuildError");
        lines.push(if !pkgbuild_error.is_empty() {
            format!("PKGBUILD nicht geprüft: {pkgbuild_error}")
        } else if notes.is_empty() {
            "PKGBUILD-Prüfung: keine auffälligen Muster gefunden (ersetzt kein eigenes Lesen)."
                .into()
        } else {
            format!("PKGBUILD-Hinweise: {notes}")
        });
        if v["helper"].is_null() {
            lines.push("Kein AUR-Helfer (paru/yay) gefunden; Installation nicht möglich.".into());
        }
        if show_pkgbuild && !pkgbuild_error.is_empty() {
            lines.push(format!(
                "PKGBUILD lesen: {}",
                if s("aurPage").is_empty() {
                    "AUR-Seite".to_string()
                } else {
                    s("aurPage")
                }
            ));
        } else if show_pkgbuild {
            lines.push(String::new());
            lines.push("----- PKGBUILD -----".into());
            lines.push(s("pkgbuild"));
            lines.push("--------------------".into());
        } else {
            lines.push(format!(
                "PKGBUILD lesen: appmenu-cli pkg detail {} --aur --pkgbuild",
                s("name")
            ));
        }
    }
    for (label, key) in [("Webseite", "homepage"), ("AUR-Seite", "aurPage")] {
        if !s(key).is_empty() {
            lines.push(format!("{label}: {}", s(key)));
        }
    }
    let target = if v["source"] == "aur" {
        format!("{} --aur", s("name"))
    } else {
        s("name")
    };
    lines.push(String::new());
    lines.push(if v["installed"] == true {
        format!("Entfernen: appmenu-cli pkg remove {}", s("name"))
    } else {
        format!("Installieren: appmenu-cli pkg install {target}")
    });
    lines.join("\n")
}

fn run_visible(program: &str, args: &[String], ctx: &Context) -> Result<()> {
    ctx.check()?;
    // Output goes to stderr: stdout stays reserved for the result (`--json`).
    let status = Command::new(program)
        .args(args)
        .env("LC_ALL", "C.UTF-8")
        .stdout(std::process::Stdio::from(std::io::stderr()))
        .status()
        .map_err(|e| Failure::error(format!("{program} konnte nicht gestartet werden: {e}")))?;
    ctx.check()?;
    if status.success() {
        Ok(())
    } else {
        Err(Failure::error(format!(
            "Abgebrochen oder fehlgeschlagen (Code {}). Bereits abgeschlossene Schritte bleiben bestehen.",
            status.code().unwrap_or(-1)
        )))
    }
}

pub fn install(
    names: &[String],
    is_aur: bool,
    dry_run: bool,
    yes: bool,
    ctx: &Context,
) -> Result<Value> {
    refuse_root()?;
    let t = tools()?;
    // Validates every target first; `repo/name` keeps its repository for pacman.
    let targets = if is_aur {
        Vec::new()
    } else {
        exec::repo_targets(names).map_err(err)?
    };
    let mut plan = Vec::new();
    for n in names {
        plan.push(if is_aur {
            aur_info(&t, n, ctx)?
        } else {
            repo_info(&t, n, ctx)?
        });
    }
    let names: Vec<String> = plan
        .iter()
        .filter_map(|v| v["name"].as_str().map(str::to_string))
        .collect();
    // Same guard for repo and AUR installs: paru/yay install repo dependencies
    // too, so pending updates would make an AUR build a partial upgrade as well.
    install_guard(exec::db_locked(), &pacman(&t, &Query::Pending, ctx)?)?;
    if is_aur {
        let argv = exec::aur_install_argv(&t, &names, true).map_err(err)?;
        if dry_run {
            return Ok(
                json!({ "dry_run": true, "source": "aur", "plan": plan, "arguments": argv }),
            );
        }
        for v in &plan {
            eprintln!("{}\n", crate::terminal_text(&detail_text(v, false)));
        }
        confirm("AUR-Pakete werden aus fremden Bauskripten (PKGBUILD) auf deinem Rechner gebaut. paru/yay zeigt dir die Dateien gleich noch einmal und fragt nach deinem sudo-Passwort. Fortfahren?", yes, ctx)?;
        run_visible(&argv[0], &argv[1..], ctx)?;
        return Ok(json!({ "message": "AUR-Installation abgeschlossen." }));
    }
    // In a terminal sudo is the natural prompt; pkexec is used by the desktop app.
    let pacman_path = t.pacman().map_err(err)?.to_string_lossy().into_owned();
    let sudo = t
        .sudo
        .as_deref()
        .ok_or_else(|| Failure::error("sudo wurde nicht gefunden."))?;
    let mut args = vec![pacman_path, "-S".into(), "--needed".into()];
    if yes {
        // --yes is an explicit, scriptable confirmation: pacman must not ask again.
        args.push("--noconfirm".into());
    }
    args.push("--".into());
    args.extend(targets);
    if dry_run {
        return Ok(
            json!({ "dry_run": true, "source": "repo", "plan": plan, "program": sudo, "arguments": args }),
        );
    }
    for v in &plan {
        eprintln!("{}\n", crate::terminal_text(&detail_text(v, false)));
    }
    confirm("Diese Systempakete mit pacman installieren? pacman zeigt danach die Abhängigkeiten und fragt dein sudo-Passwort ab.", yes, ctx)?;
    run_visible(&sudo.to_string_lossy(), &args, ctx)?;
    Ok(json!({ "message": "Installation abgeschlossen." }))
}

/// Refuses an install while pacman holds its lock or the system has pending
/// updates (`pacman -Qu` output): installing single packages then would be a
/// partial upgrade, which Arch does not support.
fn install_guard(locked: bool, pending: &str) -> Result<()> {
    if locked {
        return Err(Failure::error(
            "Ein anderer Paketvorgang läuft gerade (pacman-Sperre). Bitte warten.",
        ));
    }
    if !pending.trim().is_empty() {
        return Err(Failure::error("Dein System hat ausstehende Updates. Bitte zuerst `appmenu-cli pkg upgrade` ausführen, sonst droht ein Teil-Update."));
    }
    Ok(())
}

pub fn remove(name: &str, yes: bool, ctx: &Context) -> Result<Value> {
    refuse_root()?;
    let t = tools()?;
    let args = exec::remove_argv(&t, name).map_err(err)?;
    if !set(&pacman(&t, &Query::All, ctx)?).contains(name) {
        return Err(Failure::error(format!("{name} ist nicht installiert.")));
    }
    let sudo = t
        .sudo
        .as_deref()
        .ok_or_else(|| Failure::error("sudo wurde nicht gefunden."))?;
    // Without --noconfirm: pacman lists what goes away and asks again.
    // With --yes the confirmation was given explicitly, so pacman may skip it.
    let args: Vec<String> = args
        .into_iter()
        .filter(|a| yes || a != "--noconfirm")
        .collect();
    confirm(
        &format!("{name} und nicht mehr benötigte Abhängigkeiten entfernen (pacman -Rs)?"),
        yes,
        ctx,
    )?;
    run_visible(&sudo.to_string_lossy(), &args, ctx)?;
    Ok(json!({ "message": format!("{name} wurde entfernt.") }))
}

/// All installed package names and, where pacman exists, all names in its repositories.
pub fn known_packages(ctx: &Context) -> Result<(BTreeSet<String>, Option<BTreeSet<String>>)> {
    let t = Tools::detect();
    if t.pacman.is_none() {
        return Ok((BTreeSet::new(), None));
    }
    let all = set(&pacman(&t, &Query::All, ctx)?).into_iter().collect();
    let repos = pacman(&t, &Query::SyncNames, ctx)?
        .lines()
        .map(|l| l.trim().to_string())
        .collect();
    Ok((all, Some(repos)))
}

/// Installs many repo packages in one pacman transaction (restored app list).
pub fn install_repo_list(names: &[String], yes: bool, ctx: &Context) -> Result<()> {
    refuse_root()?;
    let t = tools()?;
    let args = exec::bulk_install_argv(&t, names).map_err(err)?;
    install_guard(exec::db_locked(), &pacman(&t, &Query::Pending, ctx)?)?;
    confirm(
        &format!("{} Systempakete mit pacman installieren? pacman zeigt danach die Abhängigkeiten und fragt dein sudo-Passwort ab.", names.len()),
        yes,
        ctx,
    )?;
    run_sudo(&t, args, yes, ctx)
}

/// Packages that came as a dependency and are needed by nothing any more.
/// Protected system packages are never offered.
pub fn orphans(ctx: &Context) -> Result<Vec<Value>> {
    let t = tools()?;
    let list: Vec<(String, String)> = parse::parse_list(&pacman(&t, &Query::Orphans, ctx)?)
        .into_iter()
        .filter(|(n, _)| parse::valid_name(n) && !parse::is_protected(n))
        .collect();
    let names: Vec<String> = list.iter().map(|(n, _)| n.clone()).collect();
    let mut sizes = std::collections::HashMap::new();
    for chunk in names.chunks(20) {
        for mut b in parse::parse_info(&pacman(&t, &Query::LocalInfo(chunk), ctx)?) {
            if let (Some(n), Some(s)) = (b.remove("Name"), b.remove("Installed Size")) {
                sizes.insert(n, s);
            }
        }
    }
    Ok(list
        .into_iter()
        .map(|(n, ver)| {
            let size = sizes.remove(&n).unwrap_or_default();
            json!({ "id": n, "ver": ver, "size": size })
        })
        .collect())
}

pub fn remove_orphans(names: &[String], yes: bool, ctx: &Context) -> Result<()> {
    refuse_root()?;
    let t = tools()?;
    let args = exec::bulk_remove_argv(&t, names).map_err(err)?;
    if exec::db_locked() {
        return install_guard(true, "");
    }
    confirm(
        &format!("Diese {} verwaisten Pakete entfernen (pacman -Rs)? pacman zeigt die Liste noch einmal.", names.len()),
        yes,
        ctx,
    )?;
    run_sudo(&t, args, yes, ctx)
}

/// Runs a pacman argv visibly through sudo. Only an explicit `--yes` skips pacman's question.
fn run_sudo(t: &Tools, mut args: Vec<String>, yes: bool, ctx: &Context) -> Result<()> {
    let sudo = t
        .sudo
        .as_deref()
        .ok_or_else(|| Failure::error("sudo wurde nicht gefunden."))?;
    if yes {
        args.insert(2, "--noconfirm".into());
    }
    run_visible(&sudo.to_string_lossy(), &args, ctx)
}

pub fn list(ctx: &Context) -> Result<Value> {
    let t = tools()?;
    let foreign = set(&pacman(&t, &Query::Foreign, ctx)?);
    let items: Vec<Value> = parse::parse_list(&pacman(&t, &Query::Explicit, ctx)?)
        .into_iter()
        .map(|(name, ver)| {
            let aur = foreign.contains(&name);
            json!({ "id": name, "nm": "", "ver": ver, "source": if aur { "aur" } else { "repo" }, "repo": if aur { "aur" } else { "" }, "installed": true })
        })
        .collect();
    Ok(json!({ "kind": "installed-pkg", "items": items }))
}

pub fn updates(ctx: &Context) -> Result<Value> {
    let t = tools()?;
    let repo = match t.checkupdates.as_deref() {
        Some(cu) => runner::run_program(
            cu,
            &exec::checkupdates_args(),
            ctx.timeout.max(Duration::from_secs(60)),
            CAP,
        )
        .ok()
        .filter(|o| exec::checkupdates_succeeded(o.status))
        .map(|o| o.stdout),
        None => None,
    };
    // checkupdates needs fakeroot; fall back to the local sync DB if it fails.
    let repo = match repo {
        Some(out) => out,
        None => pacman(&t, &Query::Pending, ctx)?,
    };
    let mut items: Vec<Value> = parse::parse_updates(&repo)
        .into_iter()
        .map(|(n, old, new)| json!({ "id": n, "ver": format!("{old} -> {new}"), "source": "repo" }))
        .collect();
    if let Some(helper) = t.helper.as_deref() {
        if let Ok(out) = runner::run_program(
            helper,
            &exec::aur_updates_args(),
            ctx.timeout.max(Duration::from_secs(60)),
            CAP,
        ) {
            items.extend(parse::parse_updates(&out.stdout).into_iter().map(|(n, old, new)| {
                json!({ "id": n, "ver": format!("{old} -> {new}"), "source": "aur", "repo": "aur" })
            }));
        }
    }
    Ok(json!({ "kind": "updates", "items": items, "exact": t.checkupdates.is_some() }))
}

pub fn upgrade(yes: bool, ctx: &Context) -> Result<Value> {
    refuse_root()?;
    let t = tools()?;
    let argv = exec::system_update_argv(&t, true).map_err(err)?;
    confirm(
        &format!("Komplettes System aktualisieren ({})?", argv.join(" ")),
        yes,
        ctx,
    )?;
    run_visible(&argv[0], &argv[1..], ctx)?;
    Ok(json!({ "message": "Systemaktualisierung abgeschlossen." }))
}

pub fn group(name: &str, ctx: &Context) -> Result<Value> {
    let t = tools()?;
    let names = parse::parse_group(&pacman(&t, &Query::Group(name), ctx)?, name);
    let installed = set(&pacman(&t, &Query::All, ctx)?);
    let mut items = Vec::new();
    for chunk in names.chunks(20).take(10) {
        for block in
            parse::first_per_name(parse::parse_info(&pacman(&t, &Query::Info(chunk), ctx)?))
        {
            let n = block.get("Name").cloned().unwrap_or_default();
            if let Some(mut v) = parse::info_json(&block, installed.contains(&n)) {
                v["ver"] = v["version"].clone();
                items.push(v);
            }
        }
    }
    Ok(json!({ "kind": "pkg-search", "items": items, "total": names.len() }))
}

pub fn keyword(word: &str, ctx: &Context) -> Result<Value> {
    ctx.check()?;
    let items = aur::search(word, true).map_err(err)?;
    Ok(json!({ "kind": "pkg-search", "items": items }))
}

pub fn launch(name: &str, ctx: &Context) -> Result<Value> {
    refuse_root()?;
    let t = tools()?;
    let ids = parse::desktop_ids(&pacman(&t, &Query::Files(name), ctx)?);
    let first = ids
        .iter()
        .find(|d| d.to_ascii_lowercase().contains(name))
        .or_else(|| ids.first())
        .ok_or_else(|| {
            Failure::error(format!(
                "{name} hat keinen Starteintrag; Kommandozeilenprogramme direkt aufrufen."
            ))
        })?;
    let (program, args) = exec::launch_args(&t, first).map_err(err)?;
    runner::spawn_program_detached(&program, &args).map_err(err)?;
    Ok(json!({ "message": format!("{first} wurde gestartet.") }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn installs_are_refused_while_locked_or_with_pending_updates() {
        assert!(install_guard(false, "").is_ok());
        assert!(install_guard(false, "  \n").is_ok());
        assert!(install_guard(true, "").is_err());
        let partial = install_guard(false, "gimp 3.2.7-1 -> 3.2.8-2\n").unwrap_err();
        assert!(partial.message.contains("Teil-Update"));
    }

    #[test]
    fn pkgbuild_errors_are_shown_instead_of_an_empty_pkgbuild() {
        let v = json!({
            "name": "big", "version": "1-1", "source": "aur", "helper": "paru",
            "notes": [], "aurPage": "https://aur.archlinux.org/packages/big",
            "pkgbuildError": "Das PKGBUILD ist größer als 256 KiB und wird nicht gekürzt angezeigt.",
        });
        let text = detail_text(&v, true);
        assert!(text.contains("PKGBUILD nicht geprüft: Das PKGBUILD ist größer"));
        assert!(!text.contains("keine auffälligen Muster"));
        assert!(!text.contains("----- PKGBUILD -----"));
        assert!(text.contains("PKGBUILD lesen: https://aur.archlinux.org/packages/big"));
        let ok = json!({
            "name": "small", "source": "aur", "helper": "paru", "notes": [],
            "pkgbuild": "pkgname=small",
        });
        let text = detail_text(&ok, true);
        assert!(text.contains("----- PKGBUILD -----\npkgname=small"));
        assert!(text.contains("keine auffälligen Muster"));
    }
}
