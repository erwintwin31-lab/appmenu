use serde_json::{json, Value};
use std::collections::HashSet;

/// Conservative local-model recommendation.
/// These are provisional memory budgets, not measured performance guarantees.
pub fn recommend_model(available_ram_mb: Option<u64>, installed: &[String]) -> Value {
    let Some(ram) = available_ram_mb else {
        return json!({
            "model": null,
            "reason": "Available memory could not be determined. Select a model manually."
        });
    };

    let model = match ram {
        0..=2047 => {
            return json!({
                "model": null,
                "reason": "Not enough free memory for a conservative recommendation."
            })
        }
        2048..=4095 => "qwen3:0.6b",
        4096..=12287 => "qwen3:1.7b",
        _ => "qwen3:4b",
    };

    let installed = installed.iter().any(|name| name == model);

    json!({
        "model": model,
        "installed": installed,
        "requires_download": !installed,
        "download_mb": download_size_mb(model),
        "reason": "Provisional recommendation based on available system memory. Speed and model quality have not been evaluated.",
        "gpu_verified": false,
        "automatically_selected": false
    })
}

/// Parse and validate the model list returned by Ollama's local /api/tags endpoint.
pub fn parse_ollama_tags(body: &str) -> Result<Vec<String>, String> {
    if body.len() > 1_048_576 {
        return Err("Ollama response is too large.".into());
    }

    let value: Value = serde_json::from_str(body).map_err(|_| "Invalid Ollama JSON.")?;

    let models = value
        .get("models")
        .and_then(Value::as_array)
        .ok_or("Ollama response must contain a models array.")?;

    if models.len() > 1000 {
        return Err("Too many models in Ollama response.".into());
    }

    let mut names = Vec::new();

    for model in models {
        let name = model
            .get("name")
            .and_then(Value::as_str)
            .ok_or("Ollama model is missing its name.")?;

        if name.is_empty() || name.len() > 256 || name.chars().any(char::is_control) {
            return Err("Invalid Ollama model name.".into());
        }

        if !names.iter().any(|existing| existing == name) {
            names.push(name.to_owned());
        }
    }

    Ok(names)
}

/// A source fetched by Appmenu itself. Never construct this from model output.
#[derive(Debug, Clone)]
pub struct TrustedSource {
    pub id: u32,
    pub title: String,
    pub url: String,
    pub text: String,
}

fn normalized(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Validate literal quotations against sources fetched by Appmenu.
///
/// This checks provenance only. It does not verify the semantic correctness of
/// generated prose, and it deliberately rejects free-form summaries.
pub fn validate_quotes(raw: &str, sources: &[TrustedSource]) -> Result<Value, String> {
    if raw.len() > 65_536 || sources.is_empty() || sources.len() > 16 {
        return Err("Invalid response or source count.".into());
    }

    let mut ids = HashSet::new();

    for source in sources {
        if !ids.insert(source.id) || source.text.is_empty() || source.text.len() > 200_000 {
            return Err("Invalid or duplicate trusted source.".into());
        }

        if !source.url.starts_with("https://") || source.url.chars().any(char::is_control) {
            return Err("Trusted source must use an HTTPS URL.".into());
        }
    }

    let value: Value = serde_json::from_str(raw).map_err(|_| "Invalid overview JSON.")?;

    let object = value.as_object().ok_or("Expected an overview object.")?;

    if object.len() != 1 || !object.contains_key("quotes") {
        return Err(
            "Only the quotes field is accepted. Generated summaries are not verified.".into(),
        );
    }

    let quotes = object["quotes"]
        .as_array()
        .ok_or("Expected a quotes array.")?;

    if quotes.is_empty() || quotes.len() > 10 {
        return Err("Expected between one and ten quotations.".into());
    }

    let mut verified = Vec::new();

    for item in quotes {
        let fields = item.as_object().ok_or("Expected a quotation object.")?;

        if fields.len() != 2 || !fields.contains_key("source_id") || !fields.contains_key("quote") {
            return Err("Quotation must contain only source_id and quote.".into());
        }

        let id = fields["source_id"]
            .as_u64()
            .and_then(|id| u32::try_from(id).ok())
            .ok_or("Invalid source ID.")?;

        let quote = fields["quote"].as_str().ok_or("Invalid quotation text.")?;

        if quote.trim().chars().count() < 12 || quote.len() > 2000 {
            return Err("Quotation is empty, too short or too long.".into());
        }

        let source = sources
            .iter()
            .find(|source| source.id == id)
            .ok_or("Unknown source ID.")?;

        if !normalized(&source.text).contains(&normalized(quote)) {
            return Err("Quotation does not occur in the fetched source.".into());
        }

        verified.push(json!({
            "source_id": id,
            "quote": quote,
            "title": source.title,
            "url": source.url,
            "quotation_verified": true,
            "claim_verified": false
        }));
    }

    Ok(json!({
        "quotes": verified,
        "experimental": true,
        "semantic_validation": false
    }))
}

// ------------------------------------------------------------ memory

/// Free memory in MiB, so the recommendation works without asking the user.
pub fn available_ram_mb() -> Option<u64> {
    os_available_ram_mb()
}

/// `MemAvailable` from /proc/meminfo, in MiB.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub fn parse_meminfo(text: &str) -> Option<u64> {
    text.lines()
        .find_map(|l| l.strip_prefix("MemAvailable:"))
        .and_then(|rest| rest.split_whitespace().next())
        .and_then(|kb| kb.parse::<u64>().ok())
        .map(|kb| kb / 1024)
}

#[cfg(target_os = "linux")]
fn os_available_ram_mb() -> Option<u64> {
    parse_meminfo(&std::fs::read_to_string("/proc/meminfo").ok()?)
}

#[cfg(windows)]
fn os_available_ram_mb() -> Option<u64> {
    #[repr(C)]
    struct MemoryStatusEx {
        length: u32,
        memory_load: u32,
        total_phys: u64,
        avail_phys: u64,
        total_page_file: u64,
        avail_page_file: u64,
        total_virtual: u64,
        avail_virtual: u64,
        avail_extended_virtual: u64,
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GlobalMemoryStatusEx(buffer: *mut MemoryStatusEx) -> i32;
    }
    let mut status = MemoryStatusEx {
        length: std::mem::size_of::<MemoryStatusEx>() as u32,
        memory_load: 0,
        total_phys: 0,
        avail_phys: 0,
        total_page_file: 0,
        avail_page_file: 0,
        total_virtual: 0,
        avail_virtual: 0,
        avail_extended_virtual: 0,
    };
    // SAFETY: `status` is a fully initialised MEMORYSTATUSEX whose `length`
    // field holds its size, as the API requires; the pointer is valid for
    // the duration of the call.
    let ok = unsafe { GlobalMemoryStatusEx(&mut status) };
    (ok != 0).then_some(status.avail_phys / 1_048_576)
}

#[cfg(not(any(target_os = "linux", windows)))]
fn os_available_ram_mb() -> Option<u64> {
    None
}

// ------------------------------------------------------------ hardware

/// One graphics adapter. `vram_mb` is only set when it could be read
/// reliably; a missing value means "unknown", never "none".
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Gpu {
    pub name: String,
    pub driver: Option<String>,
    pub vram_mb: Option<u64>,
}

impl Gpu {
    pub fn to_value(&self) -> Value {
        json!({"name": self.name, "driver": self.driver, "vram_mb": self.vram_mb})
    }
}

/// A Linux DRM card from `/sys/class/drm/cardN/device`: PCI vendor id,
/// kernel driver and, for amdgpu, `mem_info_vram_total` in bytes.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub fn drm_gpu(vendor: &str, driver: Option<&str>, vram_bytes: Option<&str>) -> Gpu {
    let name = match vendor.trim().to_ascii_lowercase().as_str() {
        "0x10de" => "NVIDIA".to_string(),
        "0x1002" => "AMD".to_string(),
        "0x8086" => "Intel".to_string(),
        other => format!("GPU {other}"),
    };
    Gpu {
        name,
        driver: driver.map(str::to_string).filter(|d| !d.is_empty()),
        vram_mb: vram_bytes
            .and_then(|b| b.trim().parse::<u64>().ok())
            .map(|b| b / 1_048_576)
            .filter(|mb| *mb > 0),
    }
}

/// `nvidia-smi --query-gpu=name,memory.total,driver_version --format=csv,noheader,nounits`
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub fn parse_nvidia_smi(out: &str) -> Vec<Gpu> {
    out.lines()
        .filter_map(|line| {
            let mut parts = line.split(',').map(str::trim);
            let name = parts.next().filter(|n| !n.is_empty())?;
            let vram = parts.next().and_then(|m| m.parse::<u64>().ok());
            let driver = parts.next().filter(|d| !d.is_empty());
            Some(Gpu {
                name: name.chars().take(120).collect(),
                driver: driver.map(|d| format!("nvidia {d}")),
                vram_mb: vram.filter(|mb| *mb > 0),
            })
        })
        .take(8)
        .collect()
}

/// `Get-CimInstance Win32_VideoController | Select Name,DriverVersion,AdapterRAM | ConvertTo-Json`
/// gives one object or an array. AdapterRAM is a 32-bit value and stops at
/// 4 GiB, so anything at that limit counts as unknown.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn parse_win_video(json_text: &str) -> Vec<Gpu> {
    let Ok(v) = serde_json::from_str::<Value>(json_text) else {
        return Vec::new();
    };
    let items = match v {
        Value::Array(items) => items,
        Value::Object(_) => vec![v],
        _ => Vec::new(),
    };
    items
        .iter()
        .filter_map(|item| {
            let name = item["Name"].as_str().filter(|n| !n.trim().is_empty())?;
            let vram = item["AdapterRAM"]
                .as_u64()
                .filter(|b| *b > 0 && *b < 4_294_967_295)
                .map(|b| b / 1_048_576)
                .filter(|mb| *mb < 4095);
            Some(Gpu {
                name: name.trim().chars().take(120).collect(),
                driver: item["DriverVersion"].as_str().map(str::to_string),
                vram_mb: vram,
            })
        })
        .take(8)
        .collect()
}

/// Runs a diagnostic tool and gives up after `secs`; a missing tool or a
/// timeout simply means "no extra information".
/// Stdout is read while the tool runs: a tool that writes more than the pipe
/// buffer would otherwise block and only end at the time limit.
#[cfg_attr(not(any(target_os = "linux", windows)), allow(dead_code))]
fn tool_output(cmd: &mut std::process::Command, secs: u64) -> Option<String> {
    use std::io::Read;
    use std::process::Stdio;
    const MAX: usize = 65_536;
    let mut child = cmd
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let mut stdout = child.stdout.take()?;
    let reader = std::thread::spawn(move || {
        let mut kept = Vec::new();
        let mut buf = [0u8; 8192];
        // Keep draining after the cap so the tool never blocks on a full pipe.
        while let Ok(n) = stdout.read(&mut buf) {
            if n == 0 {
                break;
            }
            let room = MAX.saturating_sub(kept.len());
            kept.extend_from_slice(&buf[..n.min(room)]);
        }
        kept
    });
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(secs);
    loop {
        match child.try_wait() {
            Ok(Some(status)) if status.success() => break,
            Ok(Some(_)) | Err(_) => return None,
            Ok(None) if std::time::Instant::now() > deadline => {
                let _ = child.kill();
                let _ = child.wait();
                return None;
            }
            Ok(None) => std::thread::sleep(std::time::Duration::from_millis(50)),
        }
    }
    let bytes = reader.join().ok()?;
    Some(String::from_utf8_lossy(&bytes).into_owned())
}

#[cfg(target_os = "linux")]
pub fn detect_gpus() -> Vec<Gpu> {
    let mut gpus = Vec::new();
    let Ok(entries) = std::fs::read_dir("/sys/class/drm") else {
        return gpus;
    };
    let mut cards: Vec<_> = entries
        .flatten()
        .map(|e| e.file_name().to_string_lossy().to_string())
        .filter(|n| {
            n.strip_prefix("card")
                .is_some_and(|d| !d.is_empty() && d.chars().all(|c| c.is_ascii_digit()))
        })
        .collect();
    cards.sort();
    for card in cards {
        let dev = std::path::Path::new("/sys/class/drm")
            .join(&card)
            .join("device");
        let Ok(vendor) = std::fs::read_to_string(dev.join("vendor")) else {
            continue;
        };
        let driver = std::fs::read_link(dev.join("driver"))
            .ok()
            .and_then(|p| p.file_name().map(|f| f.to_string_lossy().to_string()));
        let vram = std::fs::read_to_string(dev.join("mem_info_vram_total")).ok();
        gpus.push(drm_gpu(&vendor, driver.as_deref(), vram.as_deref()));
    }
    if gpus.iter().any(|g| g.name == "NVIDIA") {
        let smi = tool_output(
            std::process::Command::new("nvidia-smi").args([
                "--query-gpu=name,memory.total,driver_version",
                "--format=csv,noheader,nounits",
            ]),
            3,
        )
        .map(|o| parse_nvidia_smi(&o))
        .unwrap_or_default();
        if !smi.is_empty() {
            gpus.retain(|g| g.name != "NVIDIA");
            gpus.extend(smi);
        }
    }
    gpus
}

#[cfg(windows)]
pub fn detect_gpus() -> Vec<Gpu> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    tool_output(
        std::process::Command::new("powershell")
            .args([
                "-NoProfile",
                "-NonInteractive",
                "-Command",
                "Get-CimInstance Win32_VideoController | Select-Object Name,DriverVersion,AdapterRAM | ConvertTo-Json -Compress",
            ])
            .creation_flags(CREATE_NO_WINDOW),
        8,
    )
    .map(|o| parse_win_video(&o))
    .unwrap_or_default()
}

#[cfg(not(any(target_os = "linux", windows)))]
pub fn detect_gpus() -> Vec<Gpu> {
    Vec::new()
}

/// Total memory in MiB (`MemTotal` on Linux).
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub fn parse_meminfo_total(text: &str) -> Option<u64> {
    text.lines()
        .find_map(|l| l.strip_prefix("MemTotal:"))
        .and_then(|rest| rest.split_whitespace().next())
        .and_then(|kb| kb.parse::<u64>().ok())
        .map(|kb| kb / 1024)
}

#[cfg(target_os = "linux")]
pub fn total_ram_mb() -> Option<u64> {
    parse_meminfo_total(&std::fs::read_to_string("/proc/meminfo").ok()?)
}

#[cfg(not(target_os = "linux"))]
pub fn total_ram_mb() -> Option<u64> {
    None
}

/// Larger optional model for strong devices (#28): only with plenty of free
/// memory and a graphics card whose memory could actually be read.
pub const STRONG_MODEL: &str = "phi4-mini:3.8b";

/// The RAM recommendation plus what the graphics check adds: whether VRAM
/// was verified, and Phi-4-mini as an optional alternative on strong devices.
pub fn recommend_with_hardware(ram_mb: Option<u64>, installed: &[String], gpus: &[Gpu]) -> Value {
    let mut v = recommend_model(ram_mb, installed);
    let vram = gpus.iter().filter_map(|g| g.vram_mb).max();
    v["gpu_verified"] = json!(vram.is_some());
    v["gpu_vram_mb"] = json!(vram);
    let strong = ram_mb.is_some_and(|r| r >= 12_288) && vram.is_some_and(|m| m >= 6_144);
    v["alternatives"] = if strong {
        json!([{
            "model": STRONG_MODEL,
            "installed": installed.iter().any(|m| m == STRONG_MODEL || m == "phi4-mini:latest" || m == "phi4-mini"),
            "download_mb": download_size_mb(STRONG_MODEL),
            "reason": "Optional for strong devices. Not evaluated on this device."
        }])
    } else {
        json!([])
    };
    v
}

/// Request for a short trial answer that shows the model loads and replies.
pub fn trial_request(model: &str) -> Value {
    json!({
        "model": model,
        "stream": false,
        "think": false,
        "options": {"temperature": 0, "num_predict": 16},
        "messages": [{"role": "user", "content": "Reply with the single word OK."}]
    })
}

/// Trial run with an installed model only; returns the time and a short
/// excerpt of the reply. The reply is never used for anything else.
pub fn trial_model(model: &str, installed: &[String]) -> Result<Value, String> {
    if !installed.iter().any(|m| m == model) {
        return Err("model_missing".into());
    }
    let started = std::time::Instant::now();
    let reply = ask_ollama(&trial_request(model))?;
    let excerpt: String = reply.trim().chars().take(80).collect();
    Ok(json!({
        "model": model,
        "ok": !excerpt.is_empty(),
        "ms": started.elapsed().as_millis() as u64,
        "reply": excerpt
    }))
}

// ------------------------------------------------------------ download

/// The only models Appmenu downloads itself: the ones it recommends, with
/// their approximate download size in MB from the Ollama library. Anything
/// else is refused, so the interface can never pull an arbitrary name.
pub const DOWNLOADABLE: [(&str, u64); 4] = [
    ("qwen3:0.6b", 523),
    ("qwen3:1.7b", 1400),
    ("qwen3:4b", 2500),
    (STRONG_MODEL, 2500),
];

/// Approximate download size in MB, or `None` if Appmenu does not offer it.
pub fn download_size_mb(model: &str) -> Option<u64> {
    DOWNLOADABLE
        .iter()
        .find(|(name, _)| *name == model)
        .map(|(_, mb)| *mb)
}

/// Request body for Ollama's `/api/pull`, streamed as one JSON object per line.
pub fn pull_request(model: &str) -> Value {
    json!({"model": model, "stream": true})
}

/// Progress of a download over all layers of the model.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PullProgress {
    /// Ollama's own status text, e.g. "pulling manifest" or "verifying sha256 digest".
    pub status: String,
    pub completed: u64,
    pub total: u64,
}

impl PullProgress {
    pub fn to_value(&self) -> Value {
        let percent = (self.total > 0).then(|| self.completed.min(self.total) * 100 / self.total);
        json!({
            "status": self.status,
            "completed_mb": self.completed / 1_048_576,
            "total_mb": self.total / 1_048_576,
            "percent": percent,
        })
    }
}

/// Reads the lines of a pull one by one. Each layer (digest) reports its
/// own `completed`/`total`; the sum over all layers is the overall progress.
#[derive(Debug, Default)]
pub struct PullTracker {
    layers: Vec<(String, u64, u64)>,
    status: String,
}

impl PullTracker {
    /// `Ok(true)` once Ollama reports success, `Err` with Ollama's error text.
    pub fn line(&mut self, line: &str) -> Result<bool, String> {
        let line = line.trim();
        if line.is_empty() {
            return Ok(false);
        }
        let v: Value =
            serde_json::from_str(line).map_err(|_| "Invalid Ollama JSON.".to_string())?;
        if let Some(e) = v["error"].as_str() {
            return Err(e.chars().take(300).collect());
        }
        let status = v["status"].as_str().unwrap_or("");
        self.status = status.chars().take(80).collect();
        if let (Some(digest), Some(total)) = (v["digest"].as_str(), v["total"].as_u64()) {
            let completed = v["completed"].as_u64().unwrap_or(0).min(total);
            let full = self.layers.len() >= 64;
            match self.layers.iter_mut().find(|l| l.0 == digest) {
                Some(l) => {
                    l.1 = l.1.max(completed);
                    l.2 = total;
                }
                None if !full => self.layers.push((digest.to_string(), completed, total)),
                None => {}
            }
        }
        Ok(status == "success")
    }

    pub fn progress(&self) -> PullProgress {
        PullProgress {
            status: self.status.clone(),
            completed: self.layers.iter().map(|l| l.1).sum(),
            total: self.layers.iter().map(|l| l.2).sum(),
        }
    }
}

/// Downloads one of the [`DOWNLOADABLE`] models through the local Ollama.
/// `on_progress` gets every update; setting `cancel` stops after the next
/// update (Ollama keeps finished parts and resumes from them next time).
/// Errors: `not_offered`, `offline`, `cancelled`, `stalled`, `ended`, `status`
/// or Ollama's own error text.
pub fn pull_model(
    model: &str,
    cancel: &std::sync::atomic::AtomicBool,
    mut on_progress: impl FnMut(&PullProgress),
) -> Result<(), String> {
    use std::io::{BufRead, Read};
    use std::sync::atomic::Ordering;
    if download_size_mb(model).is_none() {
        return Err("not_offered".into());
    }
    // The timeout applies to each read, so it only fires when Ollama sends
    // nothing for two minutes; a long download as such is fine.
    let response = reqwest::blocking::Client::builder()
        .no_proxy()
        .redirect(reqwest::redirect::Policy::none())
        .connect_timeout(std::time::Duration::from_secs(5))
        .timeout(std::time::Duration::from_secs(120))
        .build()
        .map_err(|e| e.to_string())?
        .post(format!("{OLLAMA}/api/pull"))
        .json(&pull_request(model))
        .send()
        .map_err(|_| "offline".to_string())?;
    let ok = response.status().is_success();
    let mut reader = std::io::BufReader::new(response);
    let mut tracker = PullTracker::default();
    let mut buf = Vec::new();
    loop {
        if cancel.load(Ordering::Acquire) {
            return Err("cancelled".into());
        }
        buf.clear();
        let n = (&mut reader)
            .take(65_536)
            .read_until(b'\n', &mut buf)
            .map_err(|_| "stalled".to_string())?;
        if n == 0 {
            return Err(if ok { "ended" } else { "status" }.into());
        }
        let done = tracker.line(&String::from_utf8_lossy(&buf))?;
        on_progress(&tracker.progress());
        if done {
            return Ok(());
        }
    }
}

// ------------------------------------------------------------ overview

/// Local Ollama only; nothing leaves the computer.
pub const OLLAMA: &str = "http://127.0.0.1:11434";
const SOURCE_CHARS: usize = 1500;

/// Builds the text of one trusted source from store data Appmenu fetched
/// itself (name, summary, description), cut at a character boundary.
pub fn source_text(name: &str, summary: &str, description: &str) -> String {
    let mut text = name.trim().to_string();
    if !summary.trim().is_empty() {
        text.push_str(". ");
        text.push_str(summary.trim());
    }
    if !description.trim().is_empty() {
        text.push('\n');
        text.push_str(description.trim());
    }
    match text.char_indices().nth(SOURCE_CHARS) {
        Some((cut, _)) => text[..cut].to_string(),
        None => text,
    }
}

/// The model to use: the one asked for (must be installed), else the
/// recommended one if installed, else the smallest installed Qwen3, else the
/// first installed model.
pub fn choose_model(
    wanted: Option<&str>,
    installed: &[String],
    ram_mb: Option<u64>,
) -> Result<String, String> {
    if installed.is_empty() {
        return Err("no_model".into());
    }
    if let Some(w) = wanted.filter(|w| !w.trim().is_empty()) {
        return installed
            .iter()
            .find(|m| *m == w || m.strip_suffix(":latest") == Some(w))
            .cloned()
            .ok_or_else(|| "model_missing".to_string());
    }
    let rec = recommend_model(ram_mb, installed);
    if let Some(m) = rec["model"]
        .as_str()
        .filter(|m| installed.iter().any(|i| i == m))
    {
        return Ok(m.to_string());
    }
    for small in ["qwen3:0.6b", "qwen3:1.7b", "qwen3:4b"] {
        if installed.iter().any(|i| i == small) {
            return Ok(small.to_string());
        }
    }
    Ok(installed[0].clone())
}

const SYSTEM: &str = "You help people choose apps. Give one to four findings, the most relevant first. For each finding: source_id is the number of one source; evidence is a passage copied character for character from that source (a phrase or sentence, never a placeholder); text is a short statement in the language of that source that says only what the evidence says, using its words. Do not add facts, numbers or opinions. Reply only with JSON in the requested format.";

/// One earlier round of a follow-up conversation. `answer` is what the
/// interface showed: checked statements and quotations, never raw model text.
#[derive(Debug, Clone, PartialEq)]
pub struct Turn {
    pub question: String,
    pub answer: String,
}

/// At most this many earlier rounds go to the model, newest kept.
pub const MAX_TURNS: usize = 3;

/// Earlier rounds from the interface, bounded: the last [`MAX_TURNS`], each
/// question up to 200 and each answer up to 600 characters, no control
/// characters except line breaks.
pub fn parse_turns(v: &Value) -> Result<Vec<Turn>, String> {
    if v.is_null() {
        return Ok(Vec::new());
    }
    let items = v.as_array().ok_or("Ungültiger Gesprächsverlauf.")?;
    if items.len() > 20 {
        return Err("Ungültiger Gesprächsverlauf.".into());
    }
    let clean = |x: &Value, max: usize| -> Result<String, String> {
        let t = x.as_str().ok_or("Ungültiger Gesprächsverlauf.")?.trim();
        if t.chars().any(|c| c.is_control() && c != '\n') {
            return Err("Ungültiger Gesprächsverlauf.".into());
        }
        Ok(t.chars().take(max).collect())
    };
    let mut turns = Vec::new();
    for item in &items[items.len().saturating_sub(MAX_TURNS)..] {
        turns.push(Turn {
            question: clean(&item["question"], 200)?,
            answer: clean(&item["answer"], 600)?,
        });
    }
    Ok(turns)
}

/// Request body for Ollama's /api/chat: deterministic, JSON-only, no thinking.
/// Earlier rounds only give context; the answer must still come from the sources.
pub fn overview_request(
    model: &str,
    question: &str,
    sources: &[TrustedSource],
    history: &[Turn],
) -> Value {
    let mut user = String::new();
    if !history.is_empty() {
        user.push_str("Conversation so far (answers were checked against the sources):\n");
        for t in history {
            user.push_str(&format!("Q: {}\nA: {}\n", t.question, t.answer));
        }
        user.push_str("\nFollow-up question. Answer it from the sources below only.\n");
    }
    user.push_str(&format!("Question: {}\n\nSources:\n", question.trim()));
    for s in sources {
        user.push_str(&format!("\n[{}] {}\n{}\n", s.id, s.title, s.text));
    }
    json!({
        "model": model,
        "stream": false,
        "think": false,
        "format": {
            "type": "object",
            "properties": {"claims": {"type": "array", "maxItems": 4, "items": {
                "type": "object",
                "properties": {
                    "source_id": {"type": "integer"},
                    "evidence": {"type": "string"},
                    "text": {"type": "string"}
                },
                "required": ["source_id", "evidence", "text"]
            }}},
            "required": ["claims"]
        },
        "options": {"temperature": 0, "num_ctx": 4096},
        "messages": [
            {"role": "system", "content": SYSTEM},
            {"role": "user", "content": user}
        ]
    })
}

// ------------------------------------------------------------ claims

/// Words that carry no content of their own (EN/DE/FR): ignored when a
/// statement is compared with its evidence.
const STOP: &[&str] = &[
    "a",
    "an",
    "the",
    "and",
    "or",
    "of",
    "to",
    "in",
    "on",
    "for",
    "with",
    "by",
    "at",
    "from",
    "as",
    "is",
    "are",
    "be",
    "it",
    "its",
    "this",
    "that",
    "these",
    "can",
    "you",
    "your",
    "also",
    "which",
    "app",
    "application",
    "program",
    "tool",
    "lets",
    "allows",
    "offers",
    "provides",
    "has",
    "have",
    "der",
    "die",
    "das",
    "ein",
    "eine",
    "und",
    "oder",
    "mit",
    "für",
    "von",
    "zu",
    "im",
    "ist",
    "sind",
    "es",
    "auch",
    "man",
    "kann",
    "le",
    "la",
    "les",
    "un",
    "une",
    "et",
    "ou",
    "de",
    "des",
    "du",
    "pour",
    "avec",
    "est",
    "sont",
    "il",
    "elle",
    "qui",
    "permet",
];

/// Words that turn a statement around. If the statement and its evidence
/// disagree on them, the statement is not backed.
const NEGATION: &[&str] = &[
    "not", "no", "never", "without", "cannot", "nicht", "kein", "keine", "keinen", "ohne", "nie",
    "pas", "sans", "jamais", "aucun", "aucune",
];

fn words(text: &str) -> Vec<String> {
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_lowercase)
        .collect()
}

/// The same word in another form ("edit", "editing", "edits"): equal, or
/// both at least four letters long with the same first four.
fn same_word(a: &str, b: &str) -> bool {
    a == b || {
        let (a4, b4): (String, String) = (a.chars().take(4).collect(), b.chars().take(4).collect());
        a4.chars().count() == 4 && a4 == b4
    }
}

/// Whether a short statement says no more than its evidence (plus the name
/// of the app). A word check, not an understanding of the text: every number
/// must occur in the evidence, negations must match, and every content word
/// must occur there (one invented word such as "videos" next to "edits
/// photos" would otherwise pass). Too long a statement fails.
pub fn claim_supported(claim: &str, evidence: &str, title: &str) -> bool {
    let claim_words = words(claim);
    if claim_words.len() > 30 || claim.chars().count() > 240 {
        return false;
    }
    let backing: Vec<String> = words(evidence).into_iter().chain(words(title)).collect();
    let has = |w: &str| backing.iter().any(|b| same_word(w, b));
    let negated = |ws: &[String]| ws.iter().any(|w| NEGATION.contains(&w.as_str()));
    if negated(&claim_words) != negated(&words(evidence)) {
        return false;
    }
    if claim_words
        .iter()
        .filter(|w| w.chars().any(|c| c.is_ascii_digit()))
        .any(|n| !backing.contains(n))
    {
        return false;
    }
    let content: Vec<&String> = claim_words
        .iter()
        .filter(|w| !STOP.contains(&w.as_str()) && !NEGATION.contains(&w.as_str()))
        .collect();
    if content.is_empty() {
        return false;
    }
    let found = content.iter().filter(|w| has(w)).count();
    found == content.len()
}

/// The checked parts of a model reply.
#[derive(Debug, Default)]
pub struct CheckedReply {
    /// Evidence found word for word in its source (shown even if the
    /// statement next to it was not backed).
    pub quotes: Vec<Value>,
    /// Statements backed by their evidence, with that evidence.
    pub claims: Vec<Value>,
    /// Evidence not found word for word, or unreadable entries.
    pub rejected: usize,
    /// Statements whose evidence was real but did not back them.
    pub unsupported: usize,
}

/// Checks every statement of a model reply on its own. Its evidence must
/// occur word for word in the named source ([`validate_quotes`]); the
/// statement itself must pass [`claim_supported`]. Nothing else is kept.
pub fn verify_reply(reply: &str, sources: &[TrustedSource]) -> CheckedReply {
    let mut out = CheckedReply::default();
    let Some(items) = serde_json::from_str::<Value>(reply)
        .ok()
        .and_then(|v| v.get("claims").and_then(Value::as_array).cloned())
    else {
        out.rejected = 1;
        return out;
    };
    for item in items.iter().take(10) {
        let text = item["text"].as_str().map(str::trim).unwrap_or("");
        let check = |quote: &Value| {
            let one = json!({"quotes": [{"source_id": item["source_id"], "quote": quote}]});
            validate_quotes(&one.to_string(), sources)
                .ok()
                .map(|ok| ok["quotes"][0].clone())
        };
        let mut keep = |quote: &Value| {
            if !out.quotes.iter().any(|q| q["quote"] == quote["quote"]) {
                out.quotes.push(quote.clone());
            }
        };
        // Copied word for word (models often do that, small ones with only
        // the title as "evidence"): a quotation, not a statement of its own.
        if let Some(own) = (!text.is_empty()).then(|| check(&item["text"])).flatten() {
            keep(&own);
            continue;
        }
        let Some(quote) = check(&item["evidence"]) else {
            out.rejected += 1;
            continue;
        };
        keep(&quote);
        let evidence = quote["quote"].as_str().unwrap_or("");
        let title = quote["title"].as_str().unwrap_or("");
        if !text.is_empty() && claim_supported(text, evidence, title) {
            if !out.claims.iter().any(|c| c["text"] == text) {
                out.claims.push(json!({
                    "text": text,
                    "source_id": quote["source_id"],
                    "evidence": evidence,
                    "title": title,
                    "url": quote["url"],
                    "check": "words",
                }));
            }
        } else {
            out.unsupported += 1;
        }
    }
    out
}

/// Asks the local model and returns the message text of its reply.
pub fn ask_ollama(body: &Value) -> Result<String, String> {
    use std::io::Read;
    let response = reqwest::blocking::Client::builder()
        .no_proxy()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(std::time::Duration::from_secs(180))
        .build()
        .map_err(|e| e.to_string())?
        .post(format!("{OLLAMA}/api/chat"))
        .json(body)
        .send()
        .map_err(|_| "offline".to_string())?;
    let status = response.status();
    let mut text = String::new();
    response
        .take(1_048_577)
        .read_to_string(&mut text)
        .map_err(|e| e.to_string())?;
    if text.len() > 1_048_576 {
        return Err("Ollama response is too large.".into());
    }
    let v: Value = serde_json::from_str(&text).map_err(|_| "Invalid Ollama JSON.".to_string())?;
    if !status.is_success() {
        return Err(v["error"]
            .as_str()
            .unwrap_or("Ollama reported an error.")
            .to_string());
    }
    v["message"]["content"]
        .as_str()
        .map(str::to_string)
        .ok_or_else(|| "Ollama reply without text.".into())
}

/// Installed models of the local Ollama (`/api/tags`). Like every other call
/// to Ollama: never through a proxy (a system or `HTTP_PROXY` proxy would
/// otherwise receive the request for 127.0.0.1), no redirects, bounded answer.
/// Errors: the codes `client`, `offline`, `status`, `read`, or the reason
/// from [`parse_ollama_tags`].
pub fn installed_models() -> Result<Vec<String>, String> {
    use std::io::Read;
    let response = reqwest::blocking::Client::builder()
        .no_proxy()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(std::time::Duration::from_secs(3))
        .build()
        .map_err(|_| "client".to_string())?
        .get(format!("{OLLAMA}/api/tags"))
        .send()
        .map_err(|_| "offline".to_string())?;
    if !response.status().is_success() {
        return Err("status".into());
    }
    let mut text = String::new();
    response
        .take(1_048_577)
        .read_to_string(&mut text)
        .map_err(|_| "read".to_string())?;
    parse_ollama_tags(&text)
}

/// Request body that asks Ollama to unload a model from memory right away
/// (`keep_alive: 0`). A request that is still running finishes first.
pub fn unload_request(model: &str) -> Value {
    json!({"model": model, "keep_alive": 0})
}

/// Unloads a local model. Only names from Ollama's own installed list are
/// accepted, so nothing else is ever sent to the local server.
pub fn unload_model(model: &str, installed: &[String]) -> Result<Value, String> {
    if !installed.iter().any(|m| m == model) {
        return Err("model_missing".into());
    }
    let response = reqwest::blocking::Client::builder()
        .no_proxy()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(std::time::Duration::from_secs(15))
        .build()
        .map_err(|e| e.to_string())?
        .post(format!("{OLLAMA}/api/generate"))
        .json(&unload_request(model))
        .send()
        .map_err(|_| "offline".to_string())?;
    if !response.status().is_success() {
        return Err("Ollama reported an error.".into());
    }
    Ok(json!({"unloaded": model}))
}

/// The AI Overview: verified quotations from the given store sources.
/// `ai` tells the interface what happened: `ok`, `offline` (no local
/// Ollama), `no_model`, `model_missing`, `no_sources` or `failed`. The
/// sources themselves are always useful, even without a model.
pub fn overview(
    question: &str,
    sources: &[TrustedSource],
    wanted: Option<&str>,
    installed: Result<Vec<String>, String>,
    history: &[Turn],
) -> Value {
    let base = |ai: &str, model: Option<&str>, message: Option<String>| {
        json!({
            "ai": ai,
            "model": model,
            "message": message,
            "quotes": [],
            "claims": [],
            "rejected": 0,
            "unsupported": 0,
            "experimental": true,
            // Statements are checked word by word against their evidence,
            // not for meaning; see `claim_supported`.
            "claims_verified": false,
            "claim_check": "words"
        })
    };
    if sources.is_empty() {
        return base("no_sources", None, None);
    }
    let installed = match installed {
        Ok(list) => list,
        Err(e) => return base("offline", None, Some(e)),
    };
    let model = match choose_model(wanted, &installed, available_ram_mb()) {
        Ok(m) => m,
        Err(code) => {
            let rec = recommend_model(available_ram_mb(), &installed);
            let mut v = base(&code, None, None);
            v["recommended"] = rec["model"].clone();
            return v;
        }
    };
    match ask_ollama(&overview_request(&model, question, sources, history)) {
        Ok(reply) => {
            let checked = verify_reply(&reply, sources);
            let mut v = base(
                if checked.quotes.is_empty() {
                    "failed"
                } else {
                    "ok"
                },
                Some(&model),
                checked
                    .quotes
                    .is_empty()
                    .then(|| "The model did not quote the sources literally.".to_string()),
            );
            v["quotes"] = json!(checked.quotes);
            v["claims"] = json!(checked.claims);
            v["rejected"] = json!(checked.rejected);
            v["unsupported"] = json!(checked.unsupported);
            v
        }
        Err(e) if e == "offline" => base("offline", Some(&model), None),
        Err(e) => base("failed", Some(&model), Some(e)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn source() -> TrustedSource {
        TrustedSource {
            id: 1,
            title: "Original title".into(),
            url: "https://example.com/source".into(),
            text: "Appmenu does not automatically install models.".into(),
        }
    }

    #[test]
    fn recommends_only_within_memory_budget() {
        assert_eq!(recommend_model(Some(2048), &[])["model"], "qwen3:0.6b");
        assert_eq!(recommend_model(Some(4095), &[])["model"], "qwen3:0.6b");
        assert_eq!(recommend_model(Some(4096), &[])["model"], "qwen3:1.7b");
        assert_eq!(recommend_model(Some(8192), &[])["model"], "qwen3:1.7b");
        assert_eq!(recommend_model(Some(12287), &[])["model"], "qwen3:1.7b");
        assert_eq!(recommend_model(Some(12288), &[])["model"], "qwen3:4b");
        assert!(recommend_model(None, &[])["model"].is_null());
        assert!(recommend_model(Some(2047), &[])["model"].is_null());
    }

    #[test]
    fn installed_model_does_not_override_memory_budget() {
        let result = recommend_model(Some(4096), &["qwen3:32b".to_string()]);
        assert_eq!(result["model"], "qwen3:1.7b");
        assert_eq!(result["automatically_selected"], false);
        let result = recommend_model(Some(4096), &["qwen3:1.7b".to_string()]);
        assert_eq!(result["requires_download"], false);
    }

    #[test]
    fn parses_and_deduplicates_ollama_models() {
        let raw = json!({
            "models": [{"name": "qwen3:1.7b"}, {"name": "qwen3:1.7b"}]
        })
        .to_string();
        assert_eq!(
            parse_ollama_tags(&raw).unwrap(),
            vec!["qwen3:1.7b".to_string()]
        );
        assert!(parse_ollama_tags("not json").is_err());
        assert!(parse_ollama_tags("{}").is_err());
        let missing_name = json!({"models": [{}]}).to_string();
        assert!(parse_ollama_tags(&missing_name).is_err());
    }

    #[test]
    fn validates_literal_quote_against_trusted_source() {
        let raw = json!({
            "quotes": [{"source_id": 1, "quote": "does not automatically install models."}]
        })
        .to_string();
        let result = validate_quotes(&raw, &[source()]).unwrap();
        assert_eq!(result["quotes"][0]["title"], "Original title");
        assert_eq!(result["quotes"][0]["claim_verified"], false);
        assert_eq!(result["semantic_validation"], false);
    }

    #[test]
    fn rejects_fabricated_quote_and_unknown_source() {
        let fabricated = json!({
            "quotes": [{"source_id": 1, "quote": "Appmenu automatically installs every model."}]
        })
        .to_string();
        assert!(validate_quotes(&fabricated, &[source()]).is_err());
        let unknown = json!({
            "quotes": [{"source_id": 99, "quote": "does not automatically install models."}]
        })
        .to_string();
        assert!(validate_quotes(&unknown, &[source()]).is_err());
    }

    #[test]
    fn rejects_summary_and_model_supplied_metadata() {
        let summary = json!({"summary": "Invented claim", "quotes": []}).to_string();
        assert!(validate_quotes(&summary, &[source()]).is_err());
        let extra_field = json!({
            "quotes": [{
                "source_id": 1,
                "quote": "does not automatically install models.",
                "url": "https://wrong.example"
            }]
        })
        .to_string();
        assert!(validate_quotes(&extra_field, &[source()]).is_err());
    }

    #[test]
    fn rejects_empty_output_and_duplicate_sources() {
        let empty = json!({"quotes": []}).to_string();
        assert!(validate_quotes(&empty, &[source()]).is_err());
        let sources = vec![source(), source()];
        let raw = json!({
            "quotes": [{"source_id": 1, "quote": "does not automatically install models."}]
        })
        .to_string();
        assert!(validate_quotes(&raw, &sources).is_err());
    }
    #[test]
    fn reads_available_memory_from_meminfo() {
        let text = "MemTotal:       32000000 kB\nMemFree:  1000 kB\nMemAvailable:   16384000 kB\n";
        assert_eq!(parse_meminfo(text), Some(16000));
        assert_eq!(parse_meminfo("MemTotal: 1 kB"), None);
    }

    #[test]
    fn chooses_an_installed_model() {
        let installed = vec!["llama3.2:3b".to_string(), "qwen3:1.7b".to_string()];
        assert_eq!(
            choose_model(None, &installed, Some(8000)).unwrap(),
            "qwen3:1.7b"
        );
        assert_eq!(
            choose_model(None, &installed, Some(64000)).unwrap(),
            "qwen3:1.7b"
        );
        assert_eq!(
            choose_model(Some("llama3.2:3b"), &installed, None).unwrap(),
            "llama3.2:3b"
        );
        assert_eq!(
            choose_model(Some("mistral"), &installed, None).unwrap_err(),
            "model_missing"
        );
        assert_eq!(choose_model(None, &[], None).unwrap_err(), "no_model");
        let only = vec!["phi4:latest".to_string()];
        assert_eq!(
            choose_model(Some("phi4"), &only, None).unwrap(),
            "phi4:latest"
        );
    }

    #[test]
    fn one_invented_word_is_not_backed() {
        assert!(!claim_supported(
            "GIMP edits videos",
            "GIMP edits photos",
            "GIMP"
        ));
        assert!(!claim_supported(
            "Krita runs on Windows",
            "Krita runs on Linux",
            "Krita"
        ));
        assert!(!claim_supported(
            "Supports layers and HDR",
            "Supports layers and masks",
            "X"
        ));
        assert!(claim_supported(
            "GIMP edits photos",
            "edit your photos",
            "GIMP"
        ));
    }

    #[test]
    fn keeps_only_literal_evidence_of_a_reply() {
        let sources = [gimp()];
        let reply = r#"{"claims":[
            {"text":"GIMP is an expert quality photo retouching program","source_id":1,"evidence":"an expert quality photo retouching program"},
            {"text":"GIMP is the best editor","source_id":1,"evidence":"GIMP is the best editor in the world"},
            {"text":"High-end image creation","source_id":2,"evidence":"High-end image creation and manipulation"},
            {"text":"GIMP is an expert quality photo retouching program","source_id":1,"evidence":"an expert quality photo retouching program"}
        ]}"#;
        let checked = verify_reply(reply, &sources);
        assert_eq!(checked.quotes.len(), 1);
        assert_eq!(checked.claims.len(), 1);
        assert_eq!(checked.rejected, 2);
        assert_eq!(checked.quotes[0]["quotation_verified"], true);
        assert_eq!(checked.quotes[0]["claim_verified"], false);
        assert_eq!(checked.claims[0]["check"], "words");
        assert_eq!(verify_reply("not json", &sources).rejected, 1);
        // A passage copied into `text` (placeholder as evidence): a quotation.
        let swapped = r#"{"claims":[{"source_id":1,"evidence":"<exact text>","text":"It can be used as a paint program"}]}"#;
        let swapped = verify_reply(swapped, &sources);
        assert_eq!(
            (swapped.quotes.len(), swapped.claims.len(), swapped.rejected),
            (1, 0, 0)
        );
        // A whole sentence copied into `text`, with only the title as evidence:
        // shown as a quotation, not counted as an unbacked statement.
        let copied = r#"{"claims":[{"source_id":1,"evidence":"GIMP","text":"Free and open source, released under GPL 3."}]}"#;
        let copied = verify_reply(copied, &sources);
        assert_eq!(
            (copied.quotes.len(), copied.claims.len(), copied.unsupported),
            (1, 0, 0)
        );
        // The old quote-only format is not accepted any more.
        let old =
            r#"{"quotes":[{"source_id":1,"quote":"an expert quality photo retouching program"}]}"#;
        assert_eq!(verify_reply(old, &sources).quotes.len(), 0);
    }

    fn gimp() -> TrustedSource {
        TrustedSource {
            id: 1,
            title: "GIMP".into(),
            url: "https://flathub.org/apps/org.gimp.GIMP".into(),
            text: source_text(
                "GIMP",
                "High-end image creation and manipulation",
                "It can be used as a paint program, an expert quality photo retouching program. Free and open source, released under GPL 3. It does not need an account.",
            ),
        }
    }

    /// Deliberately wrong answers (#197): real evidence, statement says more.
    #[test]
    fn statements_beyond_their_evidence_are_dropped() {
        let sources = [gimp()];
        let claim = |text: &str, evidence: &str| {
            let reply = json!({"claims": [{"text": text, "source_id": 1, "evidence": evidence}]});
            verify_reply(&reply.to_string(), &sources)
        };
        let ok = claim(
            "GIMP can be used as a paint program",
            "It can be used as a paint program",
        );
        assert_eq!((ok.claims.len(), ok.unsupported), (1, 0));
        let ok = claim("GIMP is released under GPL 3", "released under GPL 3");
        assert_eq!(
            ok.claims.len(),
            1,
            "names and numbers from the evidence are fine"
        );

        for (text, evidence, why) in [
            (
                "GIMP is the fastest video editor for professionals",
                "It can be used as a paint program",
                "invented facts",
            ),
            (
                "GIMP is released under GPL 2",
                "released under GPL 3",
                "wrong number",
            ),
            (
                "GIMP costs 30 euros per month",
                "Free and open source",
                "number not in the evidence",
            ),
            (
                "GIMP needs an account",
                "It does not need an account",
                "negation dropped",
            ),
            (
                "GIMP cannot be used as a paint program",
                "It can be used as a paint program",
                "negation added",
            ),
            ("", "It can be used as a paint program", "empty statement"),
            (
                "the and of a",
                "It can be used as a paint program",
                "no content words",
            ),
        ] {
            let c = claim(text, evidence);
            assert_eq!((c.claims.len(), c.unsupported), (0, 1), "{why}: {text}");
            assert_eq!(c.quotes.len(), 1, "{why}: the real evidence is still shown");
        }

        // Statement attributed to the wrong source: evidence is not there.
        let wrong = verify_reply(
            r#"{"claims":[{"text":"paint program","source_id":7,"evidence":"It can be used as a paint program"}]}"#,
            &sources,
        );
        assert_eq!(
            (wrong.claims.len(), wrong.quotes.len(), wrong.rejected),
            (0, 0, 1)
        );
    }

    #[test]
    fn word_forms_count_as_the_same_word() {
        assert!(same_word("editing", "edit"));
        assert!(same_word("programs", "program"));
        assert!(!same_word("art", "artist"));
        assert!(claim_supported(
            "Photos are retouched",
            "a photo retouching program",
            ""
        ));
        assert!(!claim_supported(&"photo ".repeat(31), "photo", ""));
    }

    #[test]
    fn overview_without_model_still_answers_with_a_status() {
        let sources = [source()];
        let v = overview("x", &sources, None, Err("offline".into()), &[]);
        assert_eq!(v["ai"], "offline");
        let v = overview("x", &sources, None, Ok(vec![]), &[]);
        assert_eq!(v["ai"], "no_model");
        assert_eq!(
            overview("x", &[], None, Ok(vec![]), &[])["ai"],
            "no_sources"
        );
    }

    #[test]
    fn unload_request_frees_memory_immediately() {
        let v = unload_request("qwen3:1.7b");
        assert_eq!(v["model"], "qwen3:1.7b");
        assert_eq!(v["keep_alive"], 0);
        assert!(v.get("prompt").is_none());
    }

    #[test]
    fn unload_refuses_models_that_are_not_installed() {
        let installed = vec!["qwen3:1.7b".to_string()];
        assert_eq!(
            unload_model("other:7b", &installed).unwrap_err(),
            "model_missing"
        );
        assert_eq!(unload_model("", &[]).unwrap_err(), "model_missing");
    }

    #[test]
    fn request_is_local_deterministic_json() {
        let body = overview_request("qwen3:1.7b", "image editor", &[source()], &[]);
        assert_eq!(body["stream"], false);
        assert_eq!(body["options"]["temperature"], 0);
        assert!(body["messages"][1]["content"]
            .as_str()
            .unwrap()
            .contains("[1]"));
        assert_eq!(
            body["format"]["properties"]["claims"]["items"]["required"],
            json!(["source_id", "evidence", "text"])
        );
        assert!(OLLAMA.starts_with("http://127.0.0.1:"));
        let long = source_text("A", "", &"x".repeat(5000));
        assert_eq!(long.chars().count(), 1500);
    }
    #[test]
    fn drm_cards_name_vendor_driver_and_amd_vram() {
        let amd = drm_gpu("0x1002\n", Some("amdgpu"), Some("8573157376\n"));
        assert_eq!(
            amd,
            Gpu {
                name: "AMD".into(),
                driver: Some("amdgpu".into()),
                vram_mb: Some(8176)
            }
        );
        let intel = drm_gpu("0x8086", Some("i915"), None);
        assert_eq!((intel.name.as_str(), intel.vram_mb), ("Intel", None));
        assert_eq!(drm_gpu("0x1af4", None, Some("x")).name, "GPU 0x1af4");
    }

    #[test]
    fn nvidia_smi_lines_are_parsed() {
        let g = parse_nvidia_smi("NVIDIA GeForce RTX 3060, 12288, 550.54.14\n\nbroken\n");
        assert_eq!(g.len(), 2);
        assert_eq!(
            g[0],
            Gpu {
                name: "NVIDIA GeForce RTX 3060".into(),
                driver: Some("nvidia 550.54.14".into()),
                vram_mb: Some(12288)
            }
        );
        assert_eq!(g[1].vram_mb, None);
    }

    #[test]
    fn windows_video_controllers_treat_the_4gib_cap_as_unknown() {
        let one = parse_win_video(
            r#"{"Name":"Intel(R) UHD Graphics","DriverVersion":"31.0.101","AdapterRAM":1073741824}"#,
        );
        assert_eq!(one[0].vram_mb, Some(1024));
        let many = parse_win_video(
            r#"[{"Name":"NVIDIA GeForce RTX 4070","DriverVersion":"32.0","AdapterRAM":4293918720},{"Name":" ","AdapterRAM":1}]"#,
        );
        assert_eq!(many.len(), 1);
        assert_eq!(many[0].vram_mb, None);
        assert!(parse_win_video("not json").is_empty());
    }

    #[test]
    fn strong_model_needs_ram_and_verified_vram() {
        let big = [Gpu {
            name: "AMD".into(),
            driver: None,
            vram_mb: Some(8192),
        }];
        let small = [Gpu {
            name: "Intel".into(),
            driver: None,
            vram_mb: None,
        }];
        let v = recommend_with_hardware(Some(16_384), &[], &big);
        assert_eq!(v["model"], "qwen3:4b");
        assert_eq!(v["gpu_verified"], true);
        assert_eq!(v["alternatives"][0]["model"], STRONG_MODEL);
        assert_eq!(v["automatically_selected"], false);
        let v = recommend_with_hardware(Some(16_384), &[], &small);
        assert_eq!(v["gpu_verified"], false);
        assert_eq!(v["alternatives"], json!([]));
        assert_eq!(
            recommend_with_hardware(Some(8_000), &[], &big)["alternatives"],
            json!([])
        );
    }

    #[test]
    fn meminfo_total_and_trial_request() {
        assert_eq!(
            parse_meminfo_total("MemTotal:       16303100 kB\nMemAvailable: 1 kB"),
            Some(15920)
        );
        let r = trial_request("qwen3:1.7b");
        assert_eq!(r["options"]["num_predict"], 16);
        assert_eq!(r["stream"], false);
        assert_eq!(trial_model("qwen3:1.7b", &[]).unwrap_err(), "model_missing");
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn tool_output_reads_more_than_a_pipe_buffer() {
        // 200 KB exceed the 64 KB pipe buffer: reading only after the exit
        // used to block the tool until the time limit and return nothing.
        let started = std::time::Instant::now();
        let out = tool_output(
            std::process::Command::new("sh").args(["-c", "head -c 200000 /dev/zero | tr '\\0' x"]),
            20,
        )
        .expect("tool output");
        assert_eq!(out.len(), 65_536);
        assert!(started.elapsed() < std::time::Duration::from_secs(10));
        assert!(tool_output(&mut std::process::Command::new("false"), 5).is_none());
    }
    #[test]
    fn only_recommended_models_can_be_downloaded() {
        for (model, mb) in DOWNLOADABLE {
            assert_eq!(download_size_mb(model), Some(mb));
        }
        for ram in [3000, 8000, 20000] {
            let model = recommend_model(Some(ram), &[])["model"]
                .as_str()
                .unwrap()
                .to_string();
            assert!(
                download_size_mb(&model).is_some(),
                "{model} must be downloadable"
            );
        }
        assert_eq!(download_size_mb("llama3:70b"), None);
        assert_eq!(download_size_mb("qwen3:1.7b; rm -rf /"), None);
        let never = std::sync::atomic::AtomicBool::new(false);
        assert_eq!(
            pull_model("evil/model", &never, |_| {}).unwrap_err(),
            "not_offered"
        );
        assert_eq!(
            pull_request("qwen3:4b"),
            json!({"model": "qwen3:4b", "stream": true})
        );
    }

    #[test]
    fn pull_progress_sums_all_layers() {
        let mut t = PullTracker::default();
        assert_eq!(t.line(r#"{"status":"pulling manifest"}"#), Ok(false));
        assert_eq!(t.progress().total, 0);
        assert_eq!(t.progress().to_value()["percent"], Value::Null);
        t.line(r#"{"status":"pulling aaa","digest":"sha256:aaa","total":300,"completed":100}"#)
            .unwrap();
        t.line(r#"{"status":"pulling bbb","digest":"sha256:bbb","total":100}"#)
            .unwrap();
        t.line(r#"{"status":"pulling aaa","digest":"sha256:aaa","total":300,"completed":300}"#)
            .unwrap();
        // An older, smaller value does not move the bar back.
        t.line(r#"{"status":"pulling aaa","digest":"sha256:aaa","total":300,"completed":50}"#)
            .unwrap();
        let p = t.progress();
        assert_eq!((p.completed, p.total), (300, 400));
        assert_eq!(p.to_value()["percent"], 75);
        assert_eq!(t.line("\n"), Ok(false));
        assert_eq!(t.line(r#"{"status":"verifying sha256 digest"}"#), Ok(false));
        assert_eq!(t.line(r#"{"status":"success"}"#), Ok(true));
    }

    #[test]
    fn pull_errors_are_reported() {
        let mut t = PullTracker::default();
        assert_eq!(
            t.line(r#"{"error":"pull model manifest: file does not exist"}"#),
            Err("pull model manifest: file does not exist".into())
        );
        assert!(t.line("not json").is_err());
    }

    #[test]
    fn recommendation_names_the_download_size() {
        let v = recommend_model(Some(8000), &[]);
        assert_eq!(v["download_mb"], 1400);
        let gpu = Gpu {
            name: "AMD".into(),
            driver: None,
            vram_mb: Some(8192),
        };
        let v = recommend_with_hardware(Some(16_000), &[], &[gpu]);
        assert_eq!(v["alternatives"][0]["download_mb"], 2500);
    }

    #[test]
    fn follow_up_sends_only_checked_earlier_rounds() {
        let v = json!([
            {"question": "q1", "answer": "a1"},
            {"question": "image editor", "answer": "GIMP can be used as a paint program"},
            {"question": "q3", "answer": "a3"},
            {"question": "free?", "answer": &"x".repeat(900)}
        ]);
        let turns = parse_turns(&v).unwrap();
        assert_eq!(turns.len(), MAX_TURNS, "only the newest rounds");
        assert_eq!(turns[0].question, "image editor");
        assert_eq!(turns[2].answer.chars().count(), 600);
        assert_eq!(parse_turns(&Value::Null).unwrap(), vec![]);
        assert!(parse_turns(&json!([{"question": "a\u{1b}[31m", "answer": ""}])).is_err());
        assert!(parse_turns(&json!({"question": "x"})).is_err());
        assert!(parse_turns(&json!([{"question": 1, "answer": ""}])).is_err());

        let body = overview_request("m", "is it free?", &[source()], &turns);
        let user = body["messages"][1]["content"].as_str().unwrap();
        assert!(user.starts_with("Conversation so far"));
        assert!(user.contains("Q: image editor\nA: GIMP can be used as a paint program"));
        assert!(user.contains("Question: is it free?"));
        assert!(user.find("Question: is it free?") > user.find("Follow-up question"));
        assert_eq!(
            body["messages"].as_array().unwrap().len(),
            2,
            "no fake assistant turns"
        );
        let first = overview_request("m", "q", &[source()], &[]);
        assert!(first["messages"][1]["content"]
            .as_str()
            .unwrap()
            .starts_with("Question: q"));
    }
}
