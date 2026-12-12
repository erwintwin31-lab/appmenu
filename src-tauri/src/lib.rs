use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet};
use std::io::Read;
use std::process::Stdio;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::SystemTime;
use tauri::{Manager, State};

mod ai;
#[cfg(target_os = "linux")]
mod desktop_blur;
#[cfg(target_os = "linux")]
mod flatpak;
mod launcher;
mod native_ui;
mod packages;
#[cfg(target_os = "linux")]
mod pacman;
mod run_files;
mod safety;
mod terminal;
#[cfg_attr(target_os = "linux", allow(dead_code))]
mod win_store;

use ai::{recommend_model, validate_quotes, TrustedSource};
use packages::{
    clean_lines, output_within, parse_table, preflight_user_installer, user_installer_args,
    valid_id, winget_command, winget_failure, winget_version, QUERY_LIMIT,
};

static COUNTER: AtomicU64 = AtomicU64::new(1);

#[derive(Default)]
struct Job {
    lines: Vec<String>,
    done: bool,
    codes: Vec<i32>,
}

#[derive(Default)]
struct AppState {
    jobs: Mutex<HashMap<String, Arc<Mutex<Job>>>>,
    known_packages: Mutex<HashSet<String>>,
    installing: Arc<AtomicBool>,
    pull: Mutex<Option<Arc<PullJob>>>,
}

/// The one model download that may run at a time (AI Overview).
#[derive(Default)]
struct PullJob {
    model: String,
    cancel: AtomicBool,
    state: Mutex<PullState>,
}

#[derive(Default)]
struct PullState {
    progress: ai::PullProgress,
    done: bool,
    error: Option<String>,
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn new_id() -> String {
    let n = COUNTER.fetch_add(1, Ordering::SeqCst);
    let t = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let mut h = Sha256::new();
    h.update(format!("{}-{}-{}", n, t, std::process::id()));
    hex(&h.finalize())[..12].to_string()
}

fn validate_selection(ids: &[String], known: &HashSet<String>) -> Result<(), String> {
    if ids.is_empty() || ids.len() > 10 || !ids.iter().all(|id| valid_id(id)) {
        return Err("Keine gültige Auswahl.".into());
    }
    let unique: HashSet<&String> = ids.iter().collect();
    if unique.len() != ids.len() {
        return Err("Doppelte Paket-IDs in der Auswahl.".into());
    }
    if !ids.iter().all(|id| known.contains(id)) {
        return Err("Pakete müssen aus einer erfolgreichen Suche dieser Sitzung stammen.".into());
    }
    Ok(())
}

/// Adds search hits to the packages this session may install. After about 35
/// searches the list would pass 512 entries: start a fresh list then (like the
/// Flatpak store) instead of refusing every further search until a restart.
fn remember_packages(known: &mut HashSet<String>, found: Vec<String>) {
    if known.len() + found.iter().filter(|id| !known.contains(*id)).count() > 512 {
        known.clear();
    }
    known.extend(found);
}

fn env_or(k: &str) -> String {
    std::env::var(k).unwrap_or_default()
}

fn elevation() -> &'static str {
    safety::elevation()
}

fn cap(state: &str, reason: &str) -> Value {
    json!({ "state": state, "reason": reason })
}

fn caps(elev: &str, winget: bool) -> Value {
    let install = if !safety::execution_allowed(elev) {
        cap(
            "unavailable",
            "Erhöhte oder unbekannte Prozessrechte: Bitte Appmenu normal neu starten.",
        )
    } else if !winget {
        cap(
            "unavailable",
            "Der Windows-Paketdienst (winget) wurde auf diesem Gerät nicht gefunden.",
        )
    } else {
        cap("limited", "Nur Benutzerinstallationen. Paketunterstützung wird geprüft; Geräterichtlinien können die Ausführung trotzdem verhindern.")
    };
    let search = if winget {
        cap("available", "Programmsuche über winget.")
    } else {
        cap(
            "unavailable",
            "Ohne winget ist die Programmsuche nicht verfügbar.",
        )
    };
    json!({
        "search": search,
        "install_user": install,
    })
}

#[tauri::command]
async fn info() -> Result<Value, String> {
    tauri::async_runtime::spawn_blocking(|| {
        let elev = elevation();
        let w = winget_version();
        json!({
            "user": env_or("USERNAME"),
            "pc": env_or("COMPUTERNAME"),
            "elevation": elev,
            "winget": w.is_some(),
            "wingetVersion": w.clone().map(|v| format!("winget {v}")).unwrap_or_default(),
            "caps": caps(elev, w.is_some()),
        })
    })
    .await
    .map_err(|e| e.to_string())
}

#[tauri::command]
async fn search(q: String, state: State<'_, AppState>) -> Result<Value, String> {
    let q = q.trim().to_string();
    if q.is_empty()
        || q.chars().count() > 80
        || q.chars().any(|c| c.is_control())
        || q.starts_with('-')
    {
        return Err("Ungültige Suche.".into());
    }
    let result = tauri::async_runtime::spawn_blocking(move || winget_search(&q))
        .await
        .map_err(|e| e.to_string())??;
    let found: Vec<String> = result["items"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|item| item["id"].as_str().map(str::to_string))
        .collect();
    let mut known = state
        .known_packages
        .lock()
        .map_err(|_| "Interner Fehler.".to_string())?;
    remember_packages(&mut known, found);
    Ok(result)
}

fn winget_search(q: &str) -> Result<Value, String> {
    {
        let out = output_within(
            winget_command()?.args([
                "search",
                "--query",
                q,
                "--source",
                "winget",
                "--accept-source-agreements",
                "--disable-interactivity",
            ]),
            QUERY_LIMIT,
            "winget",
        )?;
        if !out.status.success() {
            if out.status.code().map(|c| c as u32) == Some(0x8a15_0014) {
                return Ok(json!({ "items": [] }));
            }
            return Err(winget_failure("Suche", &out));
        }
        let lines = clean_lines(&String::from_utf8_lossy(&out.stdout));
        let items = parse_table(&lines);
        if items.is_empty() {
            return Err("Die winget-Ausgabe konnte nicht zuverlässig gelesen werden.".into());
        }
        Ok(json!({ "items": items }))
    }
}

#[tauri::command]
async fn detail(id: String) -> Result<Value, String> {
    tauri::async_runtime::spawn_blocking(move || {
        preflight_user_installer(&id).map(|text| json!({ "text": text }))
    })
    .await
    .map_err(|e| e.to_string())?
}

fn push(job: &Arc<Mutex<Job>>, s: String) {
    if let Ok(mut j) = job.lock() {
        j.lines.push(s);
        if j.lines.len() > 2000 {
            j.lines.remove(0);
        }
    }
}

fn flush(acc: &mut Vec<u8>, job: &Arc<Mutex<Job>>) {
    if acc.is_empty() {
        return;
    }
    let s = String::from_utf8_lossy(acc).to_string();
    acc.clear();
    let t = s.trim();
    if t.chars().count() <= 1 || t.contains(['█', '▒', '▓', '░']) {
        return;
    }
    if let Ok(mut j) = job.lock() {
        if j.lines.last().is_some_and(|l| l == t) {
            return;
        }
        j.lines.push(t.to_string());
        if j.lines.len() > 2000 {
            j.lines.remove(0);
        }
    }
}

fn pump<R: Read + Send + 'static>(mut r: R, job: Arc<Mutex<Job>>) -> std::thread::JoinHandle<()> {
    std::thread::spawn(move || {
        let mut buf = [0u8; 4096];
        let mut acc: Vec<u8> = Vec::new();
        loop {
            let n = match r.read(&mut buf) {
                Ok(0) | Err(_) => break,
                Ok(n) => n,
            };
            for &b in &buf[..n] {
                if b == b'\r' || b == b'\n' {
                    flush(&mut acc, &job);
                } else {
                    acc.push(b);
                    if acc.len() >= 16 * 1024 {
                        flush(&mut acc, &job);
                    }
                }
            }
        }
        flush(&mut acc, &job);
    })
}

fn run_install(ids: Vec<String>, job: Arc<Mutex<Job>>) {
    for id in ids {
        push(&job, format!("== {id} =="));
        let mut command = match safety::require_normal_process().and_then(|_| winget_command()) {
            Ok(command) => command,
            Err(error) => {
                push(&job, error);
                if let Ok(mut j) = job.lock() {
                    j.codes.push(-1);
                }
                break;
            }
        };
        let child = command
            .args(user_installer_args("install", &id))
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn();
        let code = match child {
            Ok(mut c) => {
                let h1 = c.stdout.take().map(|o| pump(o, job.clone()));
                let h2 = c.stderr.take().map(|o| pump(o, job.clone()));
                let code = c.wait().ok().and_then(|s| s.code()).unwrap_or(-1);
                if let Some(h) = h1 {
                    let _ = h.join();
                }
                if let Some(h) = h2 {
                    let _ = h.join();
                }
                code
            }
            Err(e) => {
                push(&job, format!("winget konnte nicht gestartet werden: {e}"));
                -1
            }
        };
        push(
            &job,
            if code == 0 {
                "OK".to_string()
            } else {
                format!("Fehler (Code {code})")
            },
        );
        if let Ok(mut j) = job.lock() {
            j.codes.push(code);
        }
    }
    if let Ok(mut j) = job.lock() {
        j.done = true;
    }
}

#[tauri::command]
async fn install(ids: Vec<String>, state: State<'_, AppState>) -> Result<Value, String> {
    {
        let known = state
            .known_packages
            .lock()
            .map_err(|_| "Interner Fehler.".to_string())?;
        validate_selection(&ids, &known)?;
    }
    safety::require_normal_process()?;
    let guard = safety::InstallGuard::acquire(state.installing.clone())?;
    let ids = tauri::async_runtime::spawn_blocking(move || -> Result<Vec<String>, String> {
        // Check the entire plan before starting any installation.
        safety::require_normal_process()?;
        for id in &ids {
            preflight_user_installer(id)?;
        }
        Ok(ids)
    })
    .await
    .map_err(|e| e.to_string())??;
    let job = Arc::new(Mutex::new(Job::default()));
    let jid = new_id();
    {
        let mut jobs = state
            .jobs
            .lock()
            .map_err(|_| "Interner Fehler.".to_string())?;
        prune_jobs(&mut jobs);
        jobs.insert(jid.clone(), job.clone());
    }
    std::thread::Builder::new()
        .name("appmenu-install".into())
        .spawn(move || {
            let _guard = guard;
            run_install(ids, job);
        })
        .map_err(|e| format!("Installation konnte nicht gestartet werden: {e}"))?;
    Ok(json!({ "job": jid }))
}

/// Finished jobs are kept for their last status poll, but not for the whole
/// session: once there are many, the finished ones are dropped. Installs run one
/// at a time, so the job the UI is still polling is never removed.
fn prune_jobs(jobs: &mut HashMap<String, Arc<Mutex<Job>>>) {
    const KEEP: usize = 16;
    if jobs.len() >= KEEP {
        jobs.retain(|_, j| j.lock().map(|j| !j.done).unwrap_or(false));
    }
}

#[tauri::command]
fn job(id: String, state: State<'_, AppState>) -> Result<Value, String> {
    let arc = state
        .jobs
        .lock()
        .map_err(|_| "Interner Fehler.".to_string())?
        .get(&id)
        .cloned()
        .ok_or_else(|| "Unbekannter Job.".to_string())?;
    let g = arc.lock().map_err(|_| "Interner Fehler.".to_string())?;
    let n = g.lines.len();
    let lines: Vec<&String> = g.lines.iter().skip(n.saturating_sub(80)).collect();
    let ok = g.done && !g.codes.is_empty() && g.codes.iter().all(|c| *c == 0);
    Ok(json!({ "lines": lines, "done": g.done, "ok": ok }))
}

#[tauri::command]
async fn ai_models() -> Result<Value, String> {
    tauri::async_runtime::spawn_blocking(|| -> Result<Value, String> {
        // Shared with the CLI: no proxy for 127.0.0.1, no redirects, bounded body.
        let models = ai::installed_models().map_err(|e| ollama_error(&e))?;
        Ok(json!({ "models": models }))
    })
    .await
    .map_err(|e| e.to_string())?
}

/// German texts (mapped to UI keys in `src/i18n/backend-errors.js`) for the
/// error codes of [`ai::installed_models`].
fn ollama_error(code: &str) -> String {
    match code {
        "client" => "Ollama-Client konnte nicht erstellt werden.".into(),
        "offline" => "Ollama ist nicht erreichbar.".into(),
        "status" => "Ollama hat einen Fehler gemeldet.".into(),
        "read" => "Ollama-Antwort konnte nicht gelesen werden.".into(),
        other => other.into(),
    }
}

/// Works without Ollama too: the recommendation then says a download is needed.
#[tauri::command]
async fn ai_recommend(available_ram_mb: Option<u64>) -> Result<Value, String> {
    let (installed, warning) = match ai_models().await {
        Ok(models) => (
            models
                .get("models")
                .and_then(Value::as_array)
                .map(|items| {
                    items
                        .iter()
                        .filter_map(Value::as_str)
                        .map(str::to_string)
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default(),
            None,
        ),
        Err(e) => (Vec::new(), Some(e)),
    };
    let ram = available_ram_mb.or_else(ai::available_ram_mb);
    let mut v = recommend_model(ram, &installed);
    v["available_ram_mb"] = json!(ram);
    v["warning"] = json!(warning);
    Ok(v)
}

/// Installed Ollama models; empty when Ollama is not running.
async fn installed_models() -> Vec<String> {
    ai_models()
        .await
        .ok()
        .and_then(|v| v.get("models").and_then(Value::as_array).cloned())
        .unwrap_or_default()
        .iter()
        .filter_map(Value::as_str)
        .map(str::to_string)
        .collect()
}

/// "Check my hardware": CPU threads, memory and graphics adapters, plus the
/// recommendation that follows from them. Nothing is downloaded or selected.
#[tauri::command]
async fn ai_hardware() -> Result<Value, String> {
    let installed = installed_models().await;
    tauri::async_runtime::spawn_blocking(move || {
        let gpus = ai::detect_gpus();
        let ram = ai::available_ram_mb();
        json!({
            "cpu_threads": std::thread::available_parallelism().map(|n| n.get()).ok(),
            "ram_total_mb": ai::total_ram_mb(),
            "ram_available_mb": ram,
            "gpus": gpus.iter().map(ai::Gpu::to_value).collect::<Vec<_>>(),
            "recommendation": ai::recommend_with_hardware(ram, &installed, &gpus),
        })
    })
    .await
    .map_err(|e| e.to_string())
}

/// Short trial answer from an installed model, to see that it loads and replies.
#[tauri::command]
async fn ai_test(model: String) -> Result<Value, String> {
    let installed = installed_models().await;
    tauri::async_runtime::spawn_blocking(move || {
        ai::trial_model(&model, &installed).map_err(|e| match e.as_str() {
            "model_missing" => "Modell ist nicht installiert.".to_string(),
            "offline" => "Ollama ist nicht erreichbar.".to_string(),
            _ => e,
        })
    })
    .await
    .map_err(|e| e.to_string())?
}

/// Unloads an installed local model from memory right away. Only names from
/// Ollama's own list are accepted.
#[tauri::command]
async fn ai_unload(model: String) -> Result<Value, String> {
    let installed: Vec<String> = ai_models()
        .await?
        .get("models")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(str::to_string)
        .collect();
    tauri::async_runtime::spawn_blocking(move || ai::unload_model(&model, &installed))
        .await
        .map_err(|e| e.to_string())?
}

/// Starts downloading one of the models Appmenu recommends through the local
/// Ollama. Only one download runs at a time; `ai_pull_status` reports it.
#[tauri::command]
fn ai_pull(model: String, state: State<'_, AppState>) -> Result<Value, String> {
    if ai::download_size_mb(&model).is_none() {
        return Err("Dieses Modell bietet Appmenu nicht zum Herunterladen an.".into());
    }
    let mut slot = state
        .pull
        .lock()
        .map_err(|_| "Interner Fehler.".to_string())?;
    if let Some(running) = slot.as_ref() {
        let done = running.state.lock().map(|s| s.done).unwrap_or(true);
        if !done {
            return Err("Es läuft bereits ein Download.".into());
        }
    }
    let job = Arc::new(PullJob {
        model: model.clone(),
        ..Default::default()
    });
    *slot = Some(job.clone());
    drop(slot);
    let started = json!({ "model": model, "started": true });
    tauri::async_runtime::spawn_blocking(move || {
        let result = ai::pull_model(&model, &job.cancel, |p| {
            if let Ok(mut s) = job.state.lock() {
                s.progress = p.clone();
            }
        });
        if let Ok(mut s) = job.state.lock() {
            s.done = true;
            s.error = result.err().map(|e| match e.as_str() {
                "cancelled" => "cancelled".to_string(),
                "offline" => "Ollama ist nicht erreichbar.".to_string(),
                "stalled" => "Ollama sendet nichts mehr; Download abgebrochen.".to_string(),
                "ended" => "Ollama hat den Download vorzeitig beendet.".to_string(),
                "status" => "Ollama hat einen Fehler gemeldet.".to_string(),
                _ => e,
            });
        }
    });
    Ok(started)
}

/// State of the current or last model download; `null` if there was none.
#[tauri::command]
fn ai_pull_status(state: State<'_, AppState>) -> Result<Value, String> {
    let slot = state
        .pull
        .lock()
        .map_err(|_| "Interner Fehler.".to_string())?;
    let Some(job) = slot.as_ref() else {
        return Ok(Value::Null);
    };
    let s = job
        .state
        .lock()
        .map_err(|_| "Interner Fehler.".to_string())?;
    let mut v = s.progress.to_value();
    v["model"] = json!(job.model);
    v["done"] = json!(s.done);
    v["ok"] = json!(s.done && s.error.is_none());
    v["cancelled"] = json!(s.error.as_deref() == Some("cancelled"));
    v["error"] = json!(s.error.as_deref().filter(|e| *e != "cancelled"));
    Ok(v)
}

/// Stops the running download after Ollama's next update. Ollama keeps the
/// parts already loaded and resumes from them next time.
#[tauri::command]
fn ai_pull_cancel(state: State<'_, AppState>) -> Result<Value, String> {
    let slot = state
        .pull
        .lock()
        .map_err(|_| "Interner Fehler.".to_string())?;
    if let Some(job) = slot.as_ref() {
        job.cancel.store(true, Ordering::Release);
    }
    Ok(json!({ "cancelled": slot.is_some() }))
}

/// AI Overview: store hits as trusted sources, the local model may only
/// quote them; every quotation is checked literally before it is shown.
#[tauri::command]
async fn ai_overview(
    question: String,
    model: Option<String>,
    topic: Option<String>,
    history: Option<Value>,
) -> Result<Value, String> {
    let valid = |q: &str| {
        q.chars().count() >= 2
            && q.chars().count() <= 200
            && !q.chars().any(char::is_control)
            && !q.starts_with('-')
    };
    let q = question.trim().to_string();
    // A follow-up keeps the sources of the conversation's first question.
    let topic = topic
        .map(|t| t.trim().to_string())
        .filter(|t| !t.is_empty())
        .unwrap_or_else(|| q.clone());
    if !valid(&q) || !valid(&topic) {
        return Err("Ungültige Frage.".into());
    }
    let history = ai::parse_turns(&history.unwrap_or(Value::Null))?;
    let installed = ai_models().await.map(|v| {
        v["models"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .map(str::to_string)
            .collect::<Vec<_>>()
    });
    tauri::async_runtime::spawn_blocking(move || {
        let (trusted, apps) = overview_sources(&topic)?;
        let mut v = ai::overview(&q, &trusted, model.as_deref(), installed, &history);
        v["query"] = json!(q);
        v["topic"] = json!(topic);
        v["follow_up"] = json!(!history.is_empty());
        v["sources"] = json!(trusted
            .iter()
            .zip(&apps)
            .map(|(t, a)| {
                let mut a = a.clone();
                a["source_id"] = json!(t.id);
                a["title"] = json!(t.title);
                a["url"] = json!(t.url);
                a
            })
            .collect::<Vec<_>>());
        Ok(v)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[cfg(target_os = "linux")]
fn overview_sources(q: &str) -> Result<(Vec<TrustedSource>, Vec<Value>), String> {
    use flatpak::catalog;
    let hits: Vec<_> = catalog::search_flathub(q)?.into_iter().take(5).collect();
    let details: Vec<Option<catalog::AppInfo>> = std::thread::scope(|scope| {
        let jobs: Vec<_> = hits
            .iter()
            .map(|h| scope.spawn(move || catalog::fetch_appstream(&h.id).ok()))
            .collect();
        jobs.into_iter().map(|j| j.join().ok().flatten()).collect()
    });
    let mut trusted = Vec::new();
    let mut apps = Vec::new();
    for (i, (h, d)) in hits.iter().zip(details).enumerate() {
        let description = d.map(|d| d.description).unwrap_or_default();
        trusted.push(TrustedSource {
            id: i as u32 + 1,
            title: h.name.clone(),
            url: format!("https://flathub.org/apps/{}", h.id),
            text: ai::source_text(&h.name, &h.summary, &description),
        });
        apps.push(h.to_json());
    }
    Ok((trusted, apps))
}

#[cfg(not(target_os = "linux"))]
fn overview_sources(q: &str) -> Result<(Vec<TrustedSource>, Vec<Value>), String> {
    let found = winget_search(q)?;
    let mut trusted = Vec::new();
    let mut apps = Vec::new();
    for item in found["items"].as_array().into_iter().flatten().take(3) {
        let (Some(id), Some(name)) = (item["id"].as_str(), item["nm"].as_str()) else {
            continue;
        };
        let text = preflight_user_installer(id).unwrap_or_default();
        trusted.push(TrustedSource {
            id: trusted.len() as u32 + 1,
            title: name.to_string(),
            url: format!(
                "https://github.com/microsoft/winget-pkgs/tree/master/manifests/{}/{}",
                id.chars().next().unwrap_or('_').to_ascii_lowercase(),
                id.replace('.', "/")
            ),
            text: ai::source_text(name, "", &text),
        });
        apps.push(item.clone());
    }
    Ok((trusted, apps))
}

#[tauri::command]
async fn ai_validate(raw: String, sources: Vec<Value>) -> Result<Value, String> {
    if sources.len() > 16 {
        return Err("Zu viele Quellen.".into());
    }

    let trusted = sources
        .into_iter()
        .map(|source| {
            let id = source
                .get("id")
                .and_then(Value::as_u64)
                .and_then(|id| u32::try_from(id).ok())
                .ok_or("Ungültige Quellen-ID.")?;
            let title = source
                .get("title")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string();
            let url = source
                .get("url")
                .and_then(Value::as_str)
                .ok_or("Ungültige Quellen-URL.")?
                .to_string();
            let text = source
                .get("text")
                .and_then(Value::as_str)
                .ok_or("Ungültiger Quellentext.")?
                .to_string();

            Ok(TrustedSource {
                id,
                title,
                url,
                text,
            })
        })
        .collect::<Result<Vec<_>, String>>()?;

    validate_quotes(&raw, &trusted)
}

#[tauri::command]
fn cli_terminal_status(app: tauri::AppHandle) -> Value {
    terminal::status(&app)
}

#[tauri::command]
fn open_cli_terminal(app: tauri::AppHandle) -> Result<Value, String> {
    terminal::launch(&app)
}

pub fn run() {
    let builder = tauri::Builder::default()
        .manage(AppState::default())
        .manage(native_ui::StartupError::default())
        .manage(run_files::RunState::default())
        .setup(|app| {
            let error = native_ui::startup(app.handle());
            if let Ok(mut slot) = app.state::<native_ui::StartupError>().0.lock() {
                *slot = error;
            }
            Ok(())
        });

    #[cfg(target_os = "linux")]
    let builder =
        builder
            .manage(flatpak::Store::default())
            .invoke_handler(tauri::generate_handler![
                info,
                search,
                detail,
                install,
                job,
                ai_models,
                ai_recommend,
                ai_overview,
                ai_unload,
                ai_hardware,
                ai_test,
                ai_pull,
                ai_pull_status,
                ai_pull_cancel,
                ai_validate,
                run_files::run_scan,
                run_files::run_pick,
                run_files::run_inspect,
                run_files::run_file,
                cli_terminal_status,
                open_cli_terminal,
                desktop_blur::desktop_blur,
                flatpak::store_status,
                flatpak::store_add_remote,
                flatpak::store_browse,
                flatpak::store_search,
                flatpak::store_detail,
                flatpak::store_installed,
                flatpak::store_updates,
                flatpak::store_install,
                flatpak::store_update,
                flatpak::store_job,
                flatpak::store_launch,
                flatpak::store_uninstall,
                flatpak::store_open_link,
                flatpak::store_tag,
                pacman::pkg_status,
                pacman::pkg_search,
                pacman::pkg_detail,
                pacman::pkg_tag,
                pacman::pkg_category,
                pacman::pkg_installed,
                pacman::pkg_updates,
                pacman::pkg_install,
                pacman::pkg_remove,
                pacman::pkg_system_update,
                pacman::pkg_launch,
                native_ui::native_ui_status,
                native_ui::native_ui_enable
            ]);

    #[cfg(not(target_os = "linux"))]
    let builder = builder.invoke_handler(tauri::generate_handler![
        info,
        search,
        detail,
        install,
        job,
        ai_models,
        ai_recommend,
        ai_overview,
        ai_unload,
        ai_hardware,
        ai_test,
        ai_pull,
        ai_pull_status,
        ai_pull_cancel,
        win_store::win_store,
        ai_validate,
        run_files::run_scan,
        run_files::run_pick,
        run_files::run_inspect,
        run_files::run_file,
        cli_terminal_status,
        open_cli_terminal,
        native_ui::native_ui_status,
        native_ui::native_ui_enable
    ]);

    builder
        .build(tauri::generate_context!())
        .expect("Fehler beim Start von Appmenu")
        .run(|_, event| {
            // While the native beta window is open, this process only waits for it.
            if let tauri::RunEvent::ExitRequested {
                code: None, api, ..
            } = event
            {
                if native_ui::running() {
                    api.prevent_exit();
                }
            }
        });
}

#[cfg(test)]
mod safety_regressions {
    use super::*;

    #[test]
    fn finished_jobs_do_not_pile_up() {
        let mut jobs = HashMap::new();
        for i in 0..20 {
            let done = i != 7;
            let job = Job {
                done,
                ..Job::default()
            };
            jobs.insert(i.to_string(), Arc::new(Mutex::new(job)));
            prune_jobs(&mut jobs);
        }
        assert!(jobs.len() < 16);
        assert!(jobs.contains_key("7"), "a running job is kept");
    }

    #[test]
    fn ids_reject_options_and_shell_fragments() {
        for id in ["7zip.7zip", "Mozilla.Firefox", "Notepad++.Notepad++"] {
            assert!(valid_id(id));
        }
        for id in ["", "--scope", "a b", "a;b", "a&b", "../x", "a\nb"] {
            assert!(!valid_id(id));
        }
    }

    #[test]
    fn selection_requires_discovered_unique_ids_and_respects_limit() {
        let known = HashSet::from(["Vendor.App".to_string(), "Vendor.Other".to_string()]);
        assert!(validate_selection(&["Vendor.App".into()], &known).is_ok());
        assert!(validate_selection(&["Vendor.Other".into(), "Vendor.App".into()], &known).is_ok());
        assert!(validate_selection(&[], &known).is_err());
        assert!(validate_selection(&["Unseen.App".into()], &known).is_err());
        assert!(validate_selection(&["Vendor.App".into(), "Vendor.App".into()], &known).is_err());
        let many: Vec<String> = (0..11).map(|i| format!("Vendor.App{i}")).collect();
        let all = many.iter().cloned().collect();
        assert!(validate_selection(&many, &all).is_err());
    }

    #[test]
    fn long_sessions_keep_searching() {
        let mut known = HashSet::new();
        for search in 0..100 {
            let found: Vec<String> = (0..15).map(|i| format!("Vendor.App{search}x{i}")).collect();
            remember_packages(&mut known, found.clone());
            assert!(validate_selection(&found[..10], &known).is_ok());
            assert!(known.len() <= 512);
        }
        let before = known.len();
        remember_packages(&mut known, vec!["Vendor.App99x0".into()]);
        assert_eq!(known.len(), before);
    }

    #[test]
    fn installer_and_preflight_share_fixed_user_scope() {
        for action in ["show", "install"] {
            let args = user_installer_args(action, "Vendor.App");
            assert!(args.windows(2).any(|a| a == ["--scope", "user"]));
            assert!(args.windows(2).any(|a| a == ["--source", "winget"]));
            assert!(args.windows(2).any(|a| a == ["--id", "Vendor.App"]));
            assert!(args.contains(&"--disable-interactivity"));
            assert!(!args.contains(&"machine"));
            assert_eq!(
                args.contains(&"--accept-package-agreements"),
                action == "install"
            );
        }
    }

    #[test]
    fn capabilities_fail_closed_and_do_not_promise_policy_approval() {
        for mode in ["unknown", "elevated"] {
            assert_eq!(caps(mode, true)["install_user"]["state"], "unavailable");
        }
        assert_eq!(caps("standard", true)["install_user"]["state"], "limited");
        assert_eq!(caps("standard", false)["search"]["state"], "unavailable");
    }

    #[test]
    fn table_parser_preserves_unicode_names_and_validates_ids() {
        let lines = vec![
            "Name        Id               Version  Source".into(),
            "---------------------------------------------".into(),
            "Äpfel       Vendor.App       1.0      winget".into(),
            "Bad         --scope          2.0      winget".into(),
        ];
        let items = parse_table(&lines);
        assert_eq!(items.len(), 1);
        assert_eq!(items[0]["nm"], "Äpfel");
        assert_eq!(items[0]["id"], "Vendor.App");
        assert!(parse_table(&["not a winget table".into()]).is_empty());
    }
}
