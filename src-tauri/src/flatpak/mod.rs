//! Linux Flatpak store backend (Flathub). User installation only, never a shell.
#[path = "../../../core/flatpak/catalog.rs"]
pub(crate) mod catalog;
#[path = "../../../core/flatpak/id.rs"]
mod id;
#[path = "../../../core/flatpak/parse.rs"]
mod parse;
#[path = "../../../core/flatpak/policy.rs"]
mod policy;
#[path = "../../../core/flatpak/runner.rs"]
pub(crate) mod runner;

use crate::safety::{running_as_root, InstallGuard};
use policy::{Action, Session};
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;
use tauri::State;

static COUNTER: AtomicU64 = AtomicU64::new(1);

#[derive(Default)]
struct Job {
    lines: Vec<String>,
    done: bool,
    code: Option<i32>,
}

impl Job {
    fn push_line(&mut self, line: String) {
        if self.lines.last() == Some(&line) {
            return;
        }
        self.lines.push(line);
        if self.lines.len() > 2000 {
            self.lines.remove(0);
        }
    }
}

#[derive(Default)]
pub struct Store {
    session: Arc<Mutex<Session>>,
    jobs: Mutex<HashMap<String, Arc<Mutex<Job>>>>,
    installing: Arc<AtomicBool>,
    /// External links that the backend itself received from Flathub for detail pages.
    links: Mutex<HashSet<String>>,
}

fn lock<T>(m: &Mutex<T>) -> Result<MutexGuard<'_, T>, String> {
    m.lock().map_err(|_| "Interner Fehler.".to_string())
}

fn new_id() -> String {
    format!(
        "fp-{}-{}",
        std::process::id(),
        COUNTER.fetch_add(1, Ordering::SeqCst)
    )
}

fn linux_only() -> Result<(), String> {
    if cfg!(target_os = "linux") {
        Ok(())
    } else {
        Err("Der Flatpak-Store ist nur unter Linux verfügbar.".into())
    }
}

fn refuse_root() -> Result<(), String> {
    if running_as_root() {
        Err("Appmenu läuft als root. Bitte als normaler Benutzer starten.".into())
    } else {
        Ok(())
    }
}

fn failure(action: &str, out: &runner::Output) -> String {
    let code = out
        .status
        .map_or_else(|| "-".to_string(), |c| c.to_string());
    let details: String = out
        .stderr
        .chars()
        .filter(|c| !c.is_control() || *c == '\n')
        .take(400)
        .collect();
    format!(
        "{action} fehlgeschlagen (flatpak-Code {code}). {}",
        details.trim()
    )
}

async fn blocking<T, F>(f: F) -> Result<T, String>
where
    F: FnOnce() -> Result<T, String> + Send + 'static,
    T: Send + 'static,
{
    tauri::async_runtime::spawn_blocking(f)
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn store_status() -> Result<Value, String> {
    blocking(|| {
        if !cfg!(target_os = "linux") {
            return Ok(json!({ "platform": "other", "supported": false }));
        }
        let session = Session::default();
        let run = |action: &Action| -> Result<runner::Output, String> {
            let args = session.arguments(action, false)?;
            runner::run(&args, Duration::from_secs(10), 1 << 20)
        };
        let version = match run(&Action::Version) {
            Ok(out) if out.status == Some(0) => out.stdout.trim().to_string(),
            _ => {
                return Ok(json!({
                    "platform": "linux",
                    "supported": true,
                    "flatpak": false,
                    "root": running_as_root(),
                }));
            }
        };
        let remotes = run(&Action::Remotes)
            .ok()
            .filter(|out| out.status == Some(0))
            .map(|out| parse::parse_remotes(&out.stdout))
            .unwrap_or_default();
        let flathub = remotes.iter().any(|(name, url)| {
            name == policy::REMOTE_NAME && url.starts_with("https://dl.flathub.org/")
        });
        Ok(json!({
            "platform": "linux",
            "supported": true,
            "flatpak": true,
            "version": version.chars().take(60).collect::<String>(),
            "flathub": flathub,
            "root": running_as_root(),
        }))
    })
    .await
}

#[tauri::command]
pub async fn store_add_remote(confirmed: bool, state: State<'_, Store>) -> Result<Value, String> {
    linux_only()?;
    refuse_root()?;
    let args = lock(&state.session)?.arguments(&Action::AddRemote, confirmed)?;
    let out = blocking(move || runner::run(&args, Duration::from_secs(120), 1 << 20)).await?;
    if out.status != Some(0) {
        return Err(failure("Quelle hinzufügen", &out));
    }
    Ok(json!({ "message": "Flathub wurde für dein Benutzerkonto eingerichtet." }))
}

fn remember(state: &Store, ids: &[String]) -> Result<(), String> {
    let mut session = lock(&state.session)?;
    if session.remember_discovered(ids).is_err() {
        // A long session can fill the catalog; start a fresh one instead of failing.
        session.clear_discovered();
        session.remember_discovered(ids)?;
    }
    Ok(())
}

/// Start page and categories from the Flathub API (fixed host, whitelisted sections).
#[tauri::command]
pub async fn store_browse(section: String, state: State<'_, Store>) -> Result<Value, String> {
    linux_only()?;
    let items = blocking(move || catalog::fetch_collection(&section)).await?;
    let ids: Vec<String> = items.iter().map(|i| i.id.clone()).collect();
    remember(&state, &ids)?;
    let items: Vec<Value> = items.iter().map(catalog::BrowseItem::to_json).collect();
    Ok(json!({ "items": items }))
}

/// Tag page: every Flathub app in a category or subcategory, page by page.
#[tauri::command]
pub async fn store_tag(
    tag: String,
    page: Option<u32>,
    state: State<'_, Store>,
) -> Result<Value, String> {
    linux_only()?;
    let page = page.unwrap_or(1);
    let (items, total, pages) = blocking(move || catalog::fetch_tag(&tag, page)).await?;
    let ids: Vec<String> = items.iter().map(|i| i.id.clone()).collect();
    remember(&state, &ids)?;
    let items: Vec<Value> = items.iter().map(catalog::BrowseItem::to_json).collect();
    Ok(json!({ "items": items, "total": total, "pages": pages, "page": page.clamp(1, 50) }))
}

/// Searches Flathub. Falls back to the local `flatpak search` when the API is unreachable.
#[tauri::command]
pub async fn store_search(q: String, state: State<'_, Store>) -> Result<Value, String> {
    linux_only()?;
    let args = lock(&state.session)?.arguments(&Action::Search(q), false)?;
    let query = args.last().cloned().unwrap_or_default();
    let (items, source) = blocking(move || match catalog::search_flathub(&query) {
        Ok(items) => Ok((
            items.iter().map(catalog::BrowseItem::to_json).collect(),
            "flathub-api",
        )),
        Err(api_error) => {
            let out = runner::run(&args, Duration::from_secs(30), 1 << 20)
                .map_err(|e| format!("{api_error} {e}"))?;
            if out.status != Some(0) {
                return Err(format!("{api_error} {}", failure("Suche", &out)));
            }
            let items: Vec<Value> = parse::parse_search(&out.stdout)
                .iter()
                .map(parse::SearchItem::to_json)
                .collect();
            Ok((items, "flatpak-local"))
        }
    })
    .await?;
    let ids: Vec<String> = items
        .iter()
        .filter_map(|i| i["id"].as_str().map(str::to_string))
        .collect();
    remember(&state, &ids)?;
    Ok(json!({ "items": items, "source": source }))
}

#[tauri::command]
pub async fn store_detail(id: String, state: State<'_, Store>) -> Result<Value, String> {
    linux_only()?;
    let args = lock(&state.session)?.arguments(&Action::Permissions(id.clone()), false)?;
    let (info, metadata) = blocking(move || {
        let info = catalog::fetch_appstream(&id)?;
        let metadata = runner::run(&args, Duration::from_secs(30), 256 * 1024);
        Ok((info, metadata))
    })
    .await?;
    let mut detail = info.to_json();
    {
        let mut links = lock(&state.links)?;
        if links.len() > 2000 {
            links.clear();
        }
        let page = format!("https://flathub.org/apps/{}", info.id);
        for url in [&info.homepage, &info.bugtracker, &info.help, &info.donation]
            .into_iter()
            .flatten()
            .chain(std::iter::once(&page))
        {
            links.insert(url.clone());
        }
    }
    match metadata {
        Ok(out) if out.status == Some(0) => {
            let permissions = parse::parse_permissions(&out.stdout);
            detail["risk"] = json!(parse::overall_risk(&permissions));
            detail["permissions"] = permissions
                .iter()
                .map(|p| json!({ "key": p.key, "risk": p.risk }))
                .collect::<Vec<_>>()
                .into();
        }
        Ok(out) => detail["permissionsError"] = json!(failure("Berechtigungen lesen", &out)),
        Err(error) => detail["permissionsError"] = json!(error),
    }
    Ok(detail)
}

#[tauri::command]
pub async fn store_installed(state: State<'_, Store>) -> Result<Value, String> {
    linux_only()?;
    let (user_args, system_args) = {
        let session = lock(&state.session)?;
        (
            session.arguments(&Action::Installed, false)?,
            session.arguments(&Action::InstalledSystem, false)?,
        )
    };
    let (user, system) = blocking(move || {
        let user = runner::run(&user_args, Duration::from_secs(20), 1 << 20)?;
        let system = runner::run(&system_args, Duration::from_secs(20), 1 << 20).ok();
        Ok((user, system))
    })
    .await?;
    if user.status != Some(0) {
        return Err(failure("Liste der installierten Apps", &user));
    }
    let items = parse::parse_installed(&user.stdout);
    let ids: Vec<String> = items.iter().map(|i| i.id.clone()).collect();
    lock(&state.session)?.replace_installed(&ids)?;
    let mut list: Vec<Value> = items
        .iter()
        .map(|i| {
            let mut v = i.to_json();
            v["scope"] = json!("user");
            v
        })
        .collect();
    if let Some(out) = system.filter(|o| o.status == Some(0)) {
        for item in parse::parse_installed(&out.stdout) {
            if !ids.contains(&item.id) {
                let mut v = item.to_json();
                v["scope"] = json!("system");
                list.push(v);
            }
        }
    }
    Ok(json!({ "items": list }))
}

#[tauri::command]
pub async fn store_updates(state: State<'_, Store>) -> Result<Value, String> {
    linux_only()?;
    let args = lock(&state.session)?.arguments(&Action::Updates, false)?;
    let out = blocking(move || runner::run(&args, Duration::from_secs(60), 1 << 20)).await?;
    if out.status != Some(0) {
        return Err(failure("Updates prüfen", &out));
    }
    let session = lock(&state.session)?;
    let items: Vec<Value> = parse::parse_updates(&out.stdout)
        .into_iter()
        .filter(|(id, _)| session.is_installed(id))
        .map(|(id, ver)| json!({ "id": id, "ver": ver }))
        .collect();
    Ok(json!({ "items": items }))
}

#[tauri::command]
pub fn store_open_link(url: String, state: State<'_, Store>) -> Result<Value, String> {
    linux_only()?;
    if !lock(&state.links)?.contains(&url) {
        return Err("Dieser Link stammt nicht aus den Flathub-Daten.".into());
    }
    runner::open_url(&url)?;
    Ok(json!({ "message": "Der Link wurde im Browser geöffnet." }))
}

fn run_job(
    args: Vec<String>,
    ids: Vec<String>,
    job: Arc<Mutex<Job>>,
    session: Arc<Mutex<Session>>,
) {
    let writer = job.clone();
    let sink: runner::Sink = Arc::new(move |line: String| {
        if let Ok(mut j) = writer.lock() {
            j.push_line(line);
        }
    });
    let code = match runner::run_streamed(&args, Duration::from_secs(1800), sink) {
        Ok(code) => code,
        Err(error) => {
            if let Ok(mut j) = job.lock() {
                j.push_line(error);
            }
            None
        }
    };
    if code == Some(0) {
        if let Ok(mut s) = session.lock() {
            let _ = s.mark_installed(&ids);
        }
    }
    if let Ok(mut j) = job.lock() {
        let summary = if code == Some(0) {
            "OK".to_string()
        } else {
            format!(
                "Fehler (Code {})",
                code.map_or_else(|| "-".to_string(), |c| c.to_string())
            )
        };
        j.push_line(summary);
        j.code = code;
        j.done = true;
    }
}

impl Store {
    /// Allows `store_open_link` for URLs another store backend (pacman/AUR) received.
    pub(crate) fn allow_links(&self, urls: &[String]) -> Result<(), String> {
        let mut links = lock(&self.links)?;
        if links.len() > 2000 {
            links.clear();
        }
        for url in urls {
            if url.starts_with("https://") {
                links.insert(url.clone());
            }
        }
        Ok(())
    }

    /// Runs another absolute program (e.g. `pkexec pacman`) as a tracked job that
    /// `store_job` can poll. Shares the install lock, so only one job runs at a time.
    pub(crate) fn start_program_job(
        &self,
        program: std::path::PathBuf,
        args: Vec<String>,
    ) -> Result<Value, String> {
        let guard = InstallGuard::acquire(self.installing.clone())?;
        let job = Arc::new(Mutex::new(Job::default()));
        let job_id = new_id();
        {
            let mut jobs = lock(&self.jobs)?;
            if jobs.len() >= 64 {
                jobs.retain(|_, j| j.lock().map(|j| !j.done).unwrap_or(false));
            }
            if jobs.len() >= 64 {
                return Err(
                    "Zu viele Aufträge in dieser Sitzung. Bitte Appmenu neu starten.".into(),
                );
            }
            jobs.insert(job_id.clone(), job.clone());
        }
        std::thread::Builder::new()
            .name("appmenu-pacman-job".into())
            .spawn(move || {
                let _guard = guard;
                let writer = job.clone();
                let sink: runner::Sink = Arc::new(move |line: String| {
                    if let Ok(mut j) = writer.lock() {
                        j.push_line(line);
                    }
                });
                let code = match runner::run_program_streamed(
                    &program,
                    &args,
                    Duration::from_secs(3600),
                    sink,
                ) {
                    Ok(code) => code,
                    Err(error) => {
                        if let Ok(mut j) = job.lock() {
                            j.push_line(error);
                        }
                        None
                    }
                };
                if let Ok(mut j) = job.lock() {
                    let summary = match code {
                        Some(0) => "OK".to_string(),
                        Some(126) | Some(127) => {
                            "Abgebrochen: Die Admin-Bestätigung wurde abgelehnt oder geschlossen."
                                .to_string()
                        }
                        other => format!(
                            "Fehler (Code {})",
                            other.map_or_else(|| "-".to_string(), |c| c.to_string())
                        ),
                    };
                    j.push_line(summary);
                    j.code = code;
                    j.done = true;
                }
            })
            .map_err(|e| format!("Auftrag konnte nicht gestartet werden: {e}"))?;
        Ok(json!({ "job": job_id }))
    }
}

fn start_job(state: &Store, args: Vec<String>, ids: Vec<String>) -> Result<Value, String> {
    let guard = InstallGuard::acquire(state.installing.clone())?;
    let job = Arc::new(Mutex::new(Job::default()));
    let job_id = new_id();
    {
        let mut jobs = lock(&state.jobs)?;
        if jobs.len() >= 64 {
            jobs.retain(|_, j| j.lock().map(|j| !j.done).unwrap_or(false));
        }
        if jobs.len() >= 64 {
            return Err("Zu viele Aufträge in dieser Sitzung. Bitte Appmenu neu starten.".into());
        }
        jobs.insert(job_id.clone(), job.clone());
    }
    let session = state.session.clone();
    std::thread::Builder::new()
        .name("appmenu-flatpak-job".into())
        .spawn(move || {
            let _guard = guard;
            run_job(args, ids, job, session);
        })
        .map_err(|e| format!("Auftrag konnte nicht gestartet werden: {e}"))?;
    Ok(json!({ "job": job_id }))
}

#[tauri::command]
pub async fn store_install(
    ids: Vec<String>,
    confirmed: bool,
    state: State<'_, Store>,
) -> Result<Value, String> {
    linux_only()?;
    refuse_root()?;
    let args = lock(&state.session)?.arguments(&Action::Install(ids.clone()), confirmed)?;
    start_job(&state, args, ids)
}

#[tauri::command]
pub async fn store_update(
    ids: Vec<String>,
    confirmed: bool,
    state: State<'_, Store>,
) -> Result<Value, String> {
    linux_only()?;
    refuse_root()?;
    let args = lock(&state.session)?.arguments(&Action::Update(ids.clone()), confirmed)?;
    start_job(&state, args, ids)
}

#[tauri::command]
pub fn store_job(id: String, state: State<'_, Store>) -> Result<Value, String> {
    let job = lock(&state.jobs)?
        .get(&id)
        .cloned()
        .ok_or_else(|| "Unbekannter Job.".to_string())?;
    let j = lock(&job)?;
    let skip = j.lines.len().saturating_sub(80);
    let lines: Vec<&String> = j.lines.iter().skip(skip).collect();
    let result = json!({ "lines": lines, "done": j.done, "ok": j.done && j.code == Some(0) });
    Ok(result)
}

#[tauri::command]
pub async fn store_launch(
    id: String,
    confirmed: bool,
    state: State<'_, Store>,
) -> Result<Value, String> {
    linux_only()?;
    refuse_root()?;
    let args = lock(&state.session)?.arguments(&Action::Launch(id), confirmed)?;
    blocking(move || runner::spawn_detached(&args)).await?;
    Ok(json!({ "message": "Der Startbefehl wurde abgesetzt." }))
}

#[tauri::command]
pub async fn store_uninstall(
    id: String,
    confirmed: bool,
    state: State<'_, Store>,
) -> Result<Value, String> {
    linux_only()?;
    refuse_root()?;
    let args = lock(&state.session)?.arguments(&Action::Uninstall(id.clone()), confirmed)?;
    let out = blocking(move || runner::run(&args, Duration::from_secs(300), 1 << 20)).await?;
    if out.status != Some(0) {
        return Err(failure("Entfernen", &out));
    }
    lock(&state.session)?.forget_installed(&id);
    Ok(json!({ "message": "Die App wurde entfernt." }))
}

#[cfg(test)]
mod e2e {
    use super::*;

    const APP: &str = "org.mozilla.firefox";

    fn flatpak(args: &[&str]) -> runner::Output {
        let args: Vec<String> = args.iter().map(|s| (*s).to_string()).collect();
        runner::run(&args, Duration::from_secs(1800), 1 << 20).expect("flatpak must be runnable")
    }

    fn checked(session: &Session, action: &Action) -> runner::Output {
        let args = session
            .arguments(action, true)
            .expect("policy must allow action");
        runner::run(&args, Duration::from_secs(1800), 1 << 20).expect("flatpak must be runnable")
    }

    #[test]
    #[ignore = "needs flatpak and network; run by the Linux Flatpak workflow"]
    fn install_launch_uninstall_real_app() {
        let mut session = Session::default();
        assert_eq!(checked(&session, &Action::Version).status, Some(0));
        assert_eq!(checked(&session, &Action::AddRemote).status, Some(0));
        let _ = flatpak(&["update", "--user", "--appstream"]);

        let popular = catalog::fetch_collection("popular").expect("Flathub popular collection");
        assert!(popular.len() >= 10, "popular collection too small");
        let api = catalog::search_flathub("firefox").expect("Flathub search API");
        assert!(api.iter().any(|i| i.id == APP), "API search misses {APP}");

        let found = checked(&session, &Action::Search("firefox".into()));
        assert_eq!(found.status, Some(0), "{}", found.stderr);
        let items = parse::parse_search(&found.stdout);
        assert!(
            items.iter().any(|i| i.id == APP),
            "search output: {}",
            found.stdout
        );
        let ids: Vec<String> = items.iter().map(|i| i.id.clone()).collect();
        session.remember_discovered(&ids).unwrap();

        let info = catalog::fetch_appstream(APP).expect("Flathub metadata");
        assert!(!info.name.is_empty() && !info.license.is_empty());
        let meta = checked(&session, &Action::Permissions(APP.into()));
        assert_eq!(meta.status, Some(0), "{}", meta.stderr);
        assert!(!parse::parse_permissions(&meta.stdout).is_empty());

        let install = checked(&session, &Action::Install(vec![APP.into()]));
        assert_eq!(install.status, Some(0), "{}", install.stderr);
        let list = checked(&session, &Action::Installed);
        let installed = parse::parse_installed(&list.stdout);
        assert!(installed.iter().any(|i| i.id == APP));
        session
            .replace_installed(&installed.iter().map(|i| i.id.clone()).collect::<Vec<_>>())
            .unwrap();

        let launched = flatpak(&["run", "--user", APP, "--version"]);
        assert_eq!(launched.status, Some(0), "{}", launched.stderr);
        assert!(launched.stdout.contains("Firefox"), "{}", launched.stdout);

        let updates = checked(&session, &Action::Updates);
        assert_eq!(updates.status, Some(0), "{}", updates.stderr);

        let removed = checked(&session, &Action::Uninstall(APP.into()));
        assert_eq!(removed.status, Some(0), "{}", removed.stderr);
        let after = checked(&session, &Action::Installed);
        assert!(!parse::parse_installed(&after.stdout)
            .iter()
            .any(|i| i.id == APP));
    }
}
