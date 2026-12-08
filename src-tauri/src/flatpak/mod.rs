//! Linux Flatpak store backend (Flathub). User installation only, never a shell.
mod catalog;
mod id;
mod parse;
mod policy;
mod runner;

use crate::safety::InstallGuard;
use policy::{Action, Session};
use serde_json::{json, Value};
use std::collections::HashMap;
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

fn running_as_root() -> bool {
    std::fs::read_to_string("/proc/self/status")
        .map(|s| parse::uid_is_root(&s))
        .unwrap_or(false)
}

fn refuse_root() -> Result<(), String> {
    if running_as_root() {
        Err("Appmenu läuft als root. Bitte als normaler Benutzer starten.".into())
    } else {
        Ok(())
    }
}

fn failure(action: &str, out: &runner::Output) -> String {
    let code = out.status.map_or_else(|| "-".to_string(), |c| c.to_string());
    let details: String = out
        .stderr
        .chars()
        .filter(|c| !c.is_control() || *c == '\n')
        .take(400)
        .collect();
    format!("{action} fehlgeschlagen (flatpak-Code {code}). {}", details.trim())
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
        let flathub = remotes
            .iter()
            .any(|(name, url)| name == policy::REMOTE_NAME && url.starts_with("https://dl.flathub.org/"));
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

#[tauri::command]
pub async fn store_search(q: String, state: State<'_, Store>) -> Result<Value, String> {
    linux_only()?;
    let args = lock(&state.session)?.arguments(&Action::Search(q), false)?;
    let out = blocking(move || runner::run(&args, Duration::from_secs(30), 1 << 20)).await?;
    if out.status != Some(0) {
        return Err(failure("Suche", &out));
    }
    let items = parse::parse_search(&out.stdout);
    let ids: Vec<String> = items.iter().map(|i| i.id.clone()).collect();
    lock(&state.session)?.remember_discovered(&ids)?;
    let items: Vec<Value> = items.iter().map(parse::SearchItem::to_json).collect();
    Ok(json!({ "items": items }))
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
    let args = lock(&state.session)?.arguments(&Action::Installed, false)?;
    let out = blocking(move || runner::run(&args, Duration::from_secs(20), 1 << 20)).await?;
    if out.status != Some(0) {
        return Err(failure("Liste der installierten Apps", &out));
    }
    let items = parse::parse_installed(&out.stdout);
    let ids: Vec<String> = items.iter().map(|i| i.id.clone()).collect();
    lock(&state.session)?.replace_installed(&ids)?;
    let items: Vec<Value> = items.iter().map(parse::InstalledItem::to_json).collect();
    Ok(json!({ "items": items }))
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
            format!("Fehler (Code {})", code.map_or_else(|| "-".to_string(), |c| c.to_string()))
        };
        j.push_line(summary);
        j.code = code;
        j.done = true;
    }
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
    let guard = InstallGuard::acquire(state.installing.clone())?;
    let job = Arc::new(Mutex::new(Job::default()));
    let job_id = new_id();
    {
        let mut jobs = lock(&state.jobs)?;
        if jobs.len() >= 64 {
            return Err("Zu viele Aufträge in dieser Sitzung. Bitte Appmenu neu starten.".into());
        }
        jobs.insert(job_id.clone(), job.clone());
    }
    let session = state.session.clone();
    std::thread::Builder::new()
        .name("appmenu-flatpak-install".into())
        .spawn(move || {
            let _guard = guard;
            run_job(args, ids, job, session);
        })
        .map_err(|e| format!("Installation konnte nicht gestartet werden: {e}"))?;
    Ok(json!({ "job": job_id }))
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
        let args = session.arguments(action, true).expect("policy must allow action");
        runner::run(&args, Duration::from_secs(1800), 1 << 20).expect("flatpak must be runnable")
    }

    #[test]
    #[ignore = "needs flatpak and network; run by the Linux Flatpak workflow"]
    fn install_launch_uninstall_real_app() {
        let mut session = Session::default();
        assert_eq!(checked(&session, &Action::Version).status, Some(0));
        assert_eq!(checked(&session, &Action::AddRemote).status, Some(0));
        let _ = flatpak(&["update", "--user", "--appstream"]);

        let found = checked(&session, &Action::Search("firefox".into()));
        assert_eq!(found.status, Some(0), "{}", found.stderr);
        let items = parse::parse_search(&found.stdout);
        assert!(items.iter().any(|i| i.id == APP), "search output: {}", found.stdout);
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

        let removed = checked(&session, &Action::Uninstall(APP.into()));
        assert_eq!(removed.status, Some(0), "{}", removed.stderr);
        let after = checked(&session, &Action::Installed);
        assert!(!parse::parse_installed(&after.stdout).iter().any(|i| i.id == APP));
    }
}
