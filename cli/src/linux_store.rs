//! Linux store for the CLI: the same Flathub/Flatpak core as the desktop app,
//! without a WebView. Every process is stateless, so authorization is rebuilt per
//! call from trusted sources (Flathub answers, the user's installed list).
use crate::flatpak::{catalog, parse, policy, runner};
use crate::{confirm, Context, Failure, Result};
use policy::{Action as Fp, Session};
use serde_json::{json, Value};
use std::sync::Arc;
use std::time::Duration;

const CAP: usize = 1 << 20;

fn err(e: String) -> Failure {
    Failure::error(e)
}

pub(crate) fn refuse_root() -> Result<()> {
    if crate::safety::running_as_root() {
        Err(Failure::error(
            "appmenu-cli läuft als root. Bitte als normaler Benutzer starten; Flatpak-Apps werden nur für dein Konto installiert.",
        ))
    } else {
        Ok(())
    }
}

fn failure(action: &str, out: &runner::Output) -> Failure {
    let code = out
        .status
        .map_or_else(|| "-".to_string(), |c| c.to_string());
    let details: String = out
        .stderr
        .chars()
        .filter(|c| !c.is_control() || *c == '\n')
        .take(400)
        .collect();
    Failure::error(format!(
        "{action} fehlgeschlagen (flatpak-Code {code}). {}",
        details.trim()
    ))
}

fn run(session: &Session, action: &Fp, confirmed: bool, ctx: &Context) -> Result<runner::Output> {
    ctx.check()?;
    let args = session.arguments(action, confirmed).map_err(err)?;
    let out = runner::run(&args, ctx.timeout, CAP).map_err(err)?;
    ctx.check()?;
    Ok(out)
}

/// Runs a side-effecting flatpak command and shows its progress on stderr.
fn run_live(args: &[String], ctx: &Context) -> Result<()> {
    ctx.check()?;
    let sink: runner::Sink = Arc::new(|line: String| crate::emit_live(&format!("{line}\n")));
    let code = runner::run_streamed(args, ctx.timeout.max(Duration::from_secs(1800)), sink)
        .map_err(err)?;
    ctx.check()?;
    if code == Some(0) {
        Ok(())
    } else {
        Err(Failure::error(format!(
            "flatpak meldete einen Fehler (Code {}). Bereits abgeschlossene Schritte bleiben bestehen.",
            code.map_or_else(|| "-".to_string(), |c| c.to_string())
        )))
    }
}

pub fn status(ctx: &Context) -> Value {
    let session = Session::default();
    let version = match run(&session, &Fp::Version, false, ctx) {
        Ok(out) if out.status == Some(0) => out.stdout.trim().chars().take(60).collect::<String>(),
        _ => return json!({ "flatpak": false, "flathub": false }),
    };
    let flathub = run(&session, &Fp::Remotes, false, ctx)
        .ok()
        .filter(|o| o.status == Some(0))
        .map(|o| parse::parse_remotes(&o.stdout))
        .unwrap_or_default()
        .iter()
        .any(|(name, url)| {
            name == policy::REMOTE_NAME && url.starts_with("https://dl.flathub.org/")
        });
    json!({ "flatpak": true, "version": version, "flathub": flathub })
}

/// Flatpak must be installed; returns whether Flathub still has to be added
/// for the user (that happens automatically after the install confirmation).
fn require_flatpak(ctx: &Context) -> Result<bool> {
    let s = status(ctx);
    if s["flatpak"] != true {
        return Err(Failure::error("flatpak ist nicht installiert. Bitte über die Paketverwaltung deiner Distribution installieren (z. B. appmenu-cli pkg install flatpak)."));
    }
    Ok(s["flathub"] != true)
}

fn add_flathub(ctx: &Context) -> Result<()> {
    let out = run(&Session::default(), &Fp::AddRemote, true, ctx)?;
    if out.status != Some(0) {
        return Err(failure("Quelle hinzufügen", &out));
    }
    Ok(())
}

pub fn setup(yes: bool, ctx: &Context) -> Result<Value> {
    refuse_root()?;
    if status(ctx)["flathub"] == true {
        return Ok(
            json!({ "message": "Flathub ist bereits für dein Benutzerkonto eingerichtet." }),
        );
    }
    confirm(
        &format!(
            "Quelle hinzufügen: flatpak remote-add --user {} {}",
            policy::REMOTE_NAME,
            policy::REMOTE_URL
        ),
        yes,
        ctx,
    )?;
    add_flathub(ctx)?;
    Ok(json!({ "message": "Flathub wurde für dein Benutzerkonto eingerichtet." }))
}

fn items(list: &[catalog::BrowseItem]) -> Vec<Value> {
    list.iter().map(catalog::BrowseItem::to_json).collect()
}

pub fn sections() -> Value {
    let mut names = vec!["popular", "trending", "recently-updated", "recently-added"];
    names.extend(catalog::CATEGORIES.iter());
    json!({ "sections": names })
}

pub fn browse(section: &str, ctx: &Context) -> Result<Value> {
    ctx.check()?;
    let list = catalog::fetch_collection(section).map_err(err)?;
    Ok(json!({ "section": section, "items": items(&list) }))
}

/// Every Flathub app with a tag (`Graphics` or `Graphics/2DGraphics`), page by page.
pub fn tag(tag: &str, page: u32, ctx: &Context) -> Result<Value> {
    ctx.check()?;
    let (list, total, pages) = catalog::fetch_tag(tag, page).map_err(err)?;
    Ok(
        json!({ "tag": tag, "page": page.clamp(1, 50), "pages": pages, "total": total, "items": items(&list) }),
    )
}

pub fn search(query: &str, ctx: &Context) -> Result<Value> {
    let session = Session::default();
    let args = session
        .arguments(&Fp::Search(query.to_string()), false)
        .map_err(err)?;
    let q = args.last().cloned().unwrap_or_default();
    match catalog::search_flathub(&q) {
        Ok(list) => Ok(json!({ "items": items(&list), "source": "flathub-api" })),
        Err(api) => {
            let out = run(&session, &Fp::Search(q), false, ctx)
                .map_err(|e| Failure::error(format!("{api} {}", e.message)))?;
            if out.status != Some(0) {
                return Err(failure("Suche", &out));
            }
            let list: Vec<Value> = parse::parse_search(&out.stdout)
                .iter()
                .map(parse::SearchItem::to_json)
                .collect();
            // An empty local catalog must not look like "nothing found on Flathub".
            if list.is_empty() {
                // `api` already says "Flathub ist nicht erreichbar."
                return Err(Failure::error(format!(
                    "{api} Der lokale Katalog hat keine Treffer."
                )));
            }
            Ok(json!({ "items": list, "source": "flatpak-local", "warning": format!("{api} Treffer aus dem lokalen Katalog.") }))
        }
    }
}

fn session_with(ids: &[String]) -> Result<Session> {
    let mut s = Session::default();
    s.remember_discovered(ids).map_err(err)?;
    Ok(s)
}

/// Details from Flathub plus sandbox permissions with a risk rating.
pub fn detail(id: &str, ctx: &Context) -> Result<Value> {
    ctx.check()?;
    let info = catalog::fetch_appstream(id).map_err(err)?;
    let session = session_with(std::slice::from_ref(&info.id))?;
    let mut v = info.to_json();
    match run(&session, &Fp::Permissions(info.id.clone()), false, ctx) {
        Ok(out) if out.status == Some(0) => {
            let p = parse::parse_permissions(&out.stdout);
            v["risk"] = json!(parse::overall_risk(&p));
            v["permissions"] = p
                .iter()
                .map(|p| json!({ "key": p.key, "risk": p.risk }))
                .collect::<Vec<_>>()
                .into();
        }
        Ok(out) => v["permissionsError"] = json!(failure("Berechtigungen lesen", &out).message),
        Err(e) => v["permissionsError"] = json!(e.message),
    }
    v["kind"] = json!("flatpak-detail");
    Ok(v)
}

fn installed_session(ctx: &Context) -> Result<(Session, Vec<parse::InstalledItem>)> {
    let mut session = Session::default();
    let out = run(&session, &Fp::Installed, false, ctx)?;
    if out.status != Some(0) {
        return Err(failure("Liste der installierten Apps", &out));
    }
    let list = parse::parse_installed(&out.stdout);
    let ids: Vec<String> = list.iter().map(|i| i.id.clone()).collect();
    session.replace_installed(&ids).map_err(err)?;
    Ok((session, list))
}

pub fn list(ctx: &Context) -> Result<Value> {
    let (session, user) = installed_session(ctx)?;
    let mut out: Vec<Value> = user
        .iter()
        .map(|i| {
            let mut v = i.to_json();
            v["scope"] = json!("user");
            v
        })
        .collect();
    if let Ok(sys) = run(&session, &Fp::InstalledSystem, false, ctx) {
        if sys.status == Some(0) {
            for i in parse::parse_installed(&sys.stdout) {
                if !session.is_installed(&i.id) {
                    let mut v = i.to_json();
                    v["scope"] = json!("system");
                    out.push(v);
                }
            }
        }
    }
    Ok(json!({ "items": out, "kind": "installed" }))
}

fn pending_updates(session: &Session, ctx: &Context) -> Result<Vec<(String, String)>> {
    let out = run(session, &Fp::Updates, false, ctx)?;
    if out.status != Some(0) {
        return Err(failure("Updates prüfen", &out));
    }
    Ok(parse::parse_updates(&out.stdout)
        .into_iter()
        .filter(|(id, _)| session.is_installed(id))
        .collect())
}

pub fn updates(ctx: &Context) -> Result<Value> {
    let (session, _) = installed_session(ctx)?;
    let list: Vec<Value> = pending_updates(&session, ctx)?
        .into_iter()
        .map(|(id, ver)| json!({ "id": id, "ver": ver, "nm": "" }))
        .collect();
    Ok(json!({ "items": list, "kind": "updates" }))
}

/// Installs a longer list in steps of ten (each with its own plan and confirmation).
/// Apps Flathub no longer offers are returned as the second list, not installed.
pub fn install_available(
    ids: &[String],
    yes: bool,
    ctx: &Context,
) -> Result<(Vec<String>, Vec<String>)> {
    let mut found = Vec::new();
    let mut gone = Vec::new();
    for id in ids {
        match detail(id, ctx) {
            Ok(d) => found.push(d),
            // Only a clear "not there" skips an app; offline or a server error stops.
            Err(e) if e.message == "Flathub meldete Status 404." => gone.push(id.clone()),
            Err(e) => return Err(e),
        }
    }
    let mut done = Vec::new();
    for chunk in found.chunks(10) {
        let ids: Vec<String> = chunk
            .iter()
            .filter_map(|d| d["id"].as_str().map(str::to_string))
            .collect();
        install_details(&ids, chunk.to_vec(), false, yes, ctx)?;
        done.extend(ids);
    }
    Ok((done, gone))
}

/// Runtimes in the user installation that no app needs any more.
pub fn unused_runtimes(ctx: &Context) -> Result<Vec<Value>> {
    let session = Session::default();
    let out = run(&session, &Fp::UnusedPreview, false, ctx)?;
    let unused = parse::unused_preview(out.status, &out.stdout)
        .ok_or_else(|| failure("Ungenutzte Laufzeiten suchen", &out))?;
    if unused.is_empty() {
        return Ok(Vec::new());
    }
    let sizes = run(&session, &Fp::Runtimes, false, ctx)
        .map(|o| parse::parse_runtimes(&o.stdout))
        .unwrap_or_default();
    Ok(unused
        .into_iter()
        .map(|(id, ver)| {
            let size = sizes
                .iter()
                .find(|(i, b, _)| *i == id && *b == ver)
                .map(|s| s.2.as_str())
                .unwrap_or_default();
            json!({ "id": id, "ver": ver, "size": size })
        })
        .collect())
}

/// Call only after the user confirmed the list from `unused_runtimes`.
pub fn remove_unused(ctx: &Context) -> Result<()> {
    let args = Session::default()
        .arguments(&Fp::RemoveUnused, true)
        .map_err(err)?;
    run_live(&args, ctx)
}

pub fn install(ids: &[String], dry_run: bool, yes: bool, ctx: &Context) -> Result<Value> {
    refuse_root()?;
    require_flatpak(ctx)?;
    let details = ids
        .iter()
        .map(|id| detail(id, ctx))
        .collect::<Result<Vec<_>>>()?;
    install_details(ids, details, dry_run, yes, ctx)
}

fn install_details(
    ids: &[String],
    details: Vec<Value>,
    dry_run: bool,
    yes: bool,
    ctx: &Context,
) -> Result<Value> {
    let needs_flathub = require_flatpak(ctx)?;
    let mut plan = Vec::new();
    let mut names = Vec::new();
    for (id, d) in ids.iter().zip(details) {
        names.push(format!(
            "{} ({}) · Lizenz: {} · Risiko: {}",
            d["name"].as_str().unwrap_or(id),
            id,
            d["license"].as_str().unwrap_or("?"),
            risk_label(d["risk"].as_u64())
        ));
        plan.push(d);
    }
    let session = session_with(ids)?;
    let args = session
        .arguments(&Fp::Install(ids.to_vec()), true)
        .map_err(err)?;
    if dry_run {
        return Ok(
            json!({ "dry_run": true, "scope": "user", "plan": plan, "arguments": args, "adds_flathub": needs_flathub }),
        );
    }
    if needs_flathub {
        eprintln!(
            "Flathub wird dafür für dein Benutzerkonto eingerichtet (flatpak remote-add --user)."
        );
    }
    eprintln!("Installationsplan (nur für dein Benutzerkonto, von Flathub):");
    for (line, d) in names.iter().zip(&plan) {
        eprintln!("- {}", crate::terminal_text(line));
        for p in d["permissions"].as_array().into_iter().flatten() {
            eprintln!(
                "    {} {}",
                risk_mark(p["risk"].as_u64()),
                perm_label(p["key"].as_str().unwrap_or(""))
            );
        }
    }
    confirm(
        "Diese Apps installieren? Es gelten die Lizenzen der Entwickler; Appmenu verteilt keine Dateien selbst.",
        yes,
        ctx,
    )?;
    if needs_flathub {
        add_flathub(ctx)?;
    }
    run_live(&args, ctx)?;
    Ok(
        json!({ "scope": "user", "installed": ids, "message": "Installation abgeschlossen. Starten mit: appmenu-cli launch <ID>" }),
    )
}

pub fn update(ids: &[String], all: bool, yes: bool, ctx: &Context) -> Result<Value> {
    refuse_root()?;
    let (session, _) = installed_session(ctx)?;
    let targets: Vec<String> = if all {
        pending_updates(&session, ctx)?
            .into_iter()
            .map(|(id, _)| id)
            .collect()
    } else {
        ids.to_vec()
    };
    if targets.is_empty() {
        return Ok(json!({ "message": "Keine Updates verfügbar.", "updated": [] }));
    }
    let args = session.arguments(&Fp::Update(targets.clone()), true).map_err(|_| {
        Failure::usage("Nur Apps, die für dein Benutzerkonto installiert sind, können aktualisiert werden (siehe `appmenu-cli list`).")
    })?;
    confirm(&format!("Aktualisieren: {}", targets.join(", ")), yes, ctx)?;
    run_live(&args, ctx)?;
    Ok(json!({ "updated": targets, "message": "Update abgeschlossen." }))
}

fn installed_args(action: Fp, ctx: &Context) -> Result<Vec<String>> {
    let (session, _) = installed_session(ctx)?;
    session.arguments(&action, true).map_err(|_| {
        Failure::usage(
            "Die App ist nicht für dein Benutzerkonto installiert (siehe `appmenu-cli list`).",
        )
    })
}

pub fn launch(id: &str, ctx: &Context) -> Result<Value> {
    refuse_root()?;
    let args = installed_args(Fp::Launch(id.to_string()), ctx)?;
    runner::spawn_detached(&args).map_err(err)?;
    Ok(json!({ "started": true, "id": id, "message": "Der Startbefehl wurde abgesetzt." }))
}

pub fn remove(id: &str, yes: bool, ctx: &Context) -> Result<Value> {
    refuse_root()?;
    let args = installed_args(Fp::Uninstall(id.to_string()), ctx)?;
    confirm(
        &format!("{id} entfernen? Persönliche Daten in ~/.var/app/{id} bleiben erhalten."),
        yes,
        ctx,
    )?;
    run_live(&args, ctx)?;
    Ok(json!({ "removed": id, "message": "Die App wurde entfernt." }))
}

pub fn risk_label(r: Option<u64>) -> &'static str {
    match r {
        Some(0) => "niedrig",
        Some(1) => "mittel",
        Some(_) => "hoch",
        None => "unbekannt",
    }
}

/// German labels, same wording as the desktop store.
pub fn perm_label(key: &str) -> &str {
    match key {
        "network" => "Netzwerkzugriff",
        "ipc" => "Gemeinsamer Speicher mit dem System (IPC)",
        "display" => "Zeigt Fenster an (Wayland)",
        "x11" => "X11-Anzeige (kann andere Fenster lesen)",
        "audio" => "Ton",
        "printing" => "Drucken",
        "session-bus" => "Voller Zugriff auf den Sitzungsbus",
        "system-bus" => "Voller Zugriff auf den Systembus",
        "ssh-auth" => "Nutzt deine SSH-Schlüssel",
        "gpg-agent" => "Nutzt deinen GPG-Agent",
        "smartcard" => "Smartcards",
        "devices-all" => "Alle Geräte (Kamera, USB, …)",
        "gpu" => "Grafikbeschleunigung",
        "shm" => "Gemeinsamer Speicher",
        "kvm" => "Virtualisierung (KVM)",
        "input-devices" => "Eingabegeräte (Gamepads)",
        "devel" => "Entwicklerfunktionen (ptrace)",
        "bluetooth" => "Bluetooth",
        "canbus" => "CAN-Bus",
        "multiarch" => "32-Bit-Bibliotheken",
        "files-host-ro" => "Alle Dateien lesen",
        "files-host" => "Alle Dateien lesen und schreiben",
        "files-home-ro" => "Persönlichen Ordner lesen",
        "files-home" => "Persönlichen Ordner lesen und schreiben",
        "files-system" => "Systemordner lesen",
        "files-runtime" => "Laufzeit-Sockets",
        "files-xdg" => "Benutzerordner (Bilder, Downloads, …)",
        "files-path" => "Bestimmte Ordner",
        "flatpak-escape" => "Kann Programme außerhalb der Sandbox starten",
        "secrets" => "Zugriff auf den Passwortspeicher",
        _ => "Sonstige Berechtigung",
    }
}

fn risk_mark(r: Option<u64>) -> &'static str {
    match r {
        Some(0) => "[ok]  ",
        Some(1) => "[mit] ",
        _ => "[hoch]",
    }
}

/// Plain-text view of a detail answer for the terminal.
pub fn detail_text(v: &Value) -> String {
    let s = |k: &str| v[k].as_str().unwrap_or("").to_string();
    let mut lines = vec![
        format!("{}  ({})", s("name"), s("id")),
        s("summary"),
        format!(
            "Entwickler: {} · Lizenz: {}{} · Version: {}",
            s("developer"),
            s("license"),
            if v["free"] == true { " (frei)" } else { "" },
            v["version"].as_str().unwrap_or("-")
        ),
    ];
    if v["verified"] == true {
        lines.push("Verifiziert auf Flathub".into());
    }
    if v["eol"] == true {
        lines.push("Hinweis: Diese App wird nicht mehr gepflegt (end of life).".into());
    }
    lines.push(String::new());
    lines.push(format!(
        "Berechtigungen · Gesamtrisiko: {}",
        risk_label(v["risk"].as_u64())
    ));
    for p in v["permissions"].as_array().into_iter().flatten() {
        lines.push(format!(
            "  {} {}",
            risk_mark(p["risk"].as_u64()),
            perm_label(p["key"].as_str().unwrap_or(""))
        ));
    }
    if let Some(e) = v["permissionsError"].as_str() {
        lines.push(format!("  nicht lesbar: {e}"));
    }
    lines.push(String::new());
    let desc = s("description");
    if !desc.is_empty() {
        lines.push(desc.chars().take(1200).collect());
        lines.push(String::new());
    }
    for (label, key) in [
        ("Flathub", "flathubPage"),
        ("Website", "homepage"),
        ("Fehler melden", "bugtracker"),
        ("Hilfe", "help"),
        ("Spenden", "donation"),
    ] {
        if let Some(u) = v[key].as_str() {
            lines.push(format!("{label}: {u}"));
        }
    }
    lines.push(String::new());
    lines.push(format!("Installieren: appmenu-cli install {}", s("id")));
    lines.join("\n")
}
