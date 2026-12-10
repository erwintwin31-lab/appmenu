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

const SYSTEM: &str = "You help people choose apps. You may ONLY copy text word for word from the numbered sources. Pick one to four short passages that best answer the question, the most relevant first. Never add, change, translate or summarise words. Reply only with JSON: {\"quotes\":[{\"source_id\":<number>,\"quote\":\"<exact text from that source>\"}]}";

/// Request body for Ollama's /api/chat: deterministic, JSON-only, no thinking.
pub fn overview_request(model: &str, question: &str, sources: &[TrustedSource]) -> Value {
    let mut user = format!("Question: {}\n\nSources:\n", question.trim());
    for s in sources {
        user.push_str(&format!("\n[{}] {}\n{}\n", s.id, s.title, s.text));
    }
    json!({
        "model": model,
        "stream": false,
        "think": false,
        "format": {
            "type": "object",
            "properties": {"quotes": {"type": "array", "maxItems": 4, "items": {
                "type": "object",
                "properties": {"source_id": {"type": "integer"}, "quote": {"type": "string"}},
                "required": ["source_id", "quote"]
            }}},
            "required": ["quotes"]
        },
        "options": {"temperature": 0, "num_ctx": 4096},
        "messages": [
            {"role": "system", "content": SYSTEM},
            {"role": "user", "content": user}
        ]
    })
}

/// Checks every quotation of a model reply on its own: verified ones are
/// kept, anything not found literally in its source is dropped and counted.
pub fn verify_reply(reply: &str, sources: &[TrustedSource]) -> (Vec<Value>, usize) {
    let Ok(v) = serde_json::from_str::<Value>(reply) else {
        return (vec![], 1);
    };
    let Some(items) = v.get("quotes").and_then(Value::as_array) else {
        return (vec![], 1);
    };
    let mut kept: Vec<Value> = Vec::new();
    let mut rejected = 0;
    for item in items.iter().take(10) {
        let one = json!({"quotes": [item]}).to_string();
        match validate_quotes(&one, sources) {
            Ok(ok) => {
                let q = ok["quotes"][0].clone();
                if !kept.iter().any(|k| k["quote"] == q["quote"]) {
                    kept.push(q);
                }
            }
            Err(_) => rejected += 1,
        }
    }
    (kept, rejected)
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
) -> Value {
    let base = |ai: &str, model: Option<&str>, message: Option<String>| {
        json!({
            "ai": ai,
            "model": model,
            "message": message,
            "quotes": [],
            "rejected": 0,
            "experimental": true,
            "claims_verified": false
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
    match ask_ollama(&overview_request(&model, question, sources)) {
        Ok(reply) => {
            let (quotes, rejected) = verify_reply(&reply, sources);
            let mut v = base(
                if quotes.is_empty() { "failed" } else { "ok" },
                Some(&model),
                quotes
                    .is_empty()
                    .then(|| "The model did not quote the sources literally.".to_string()),
            );
            v["quotes"] = json!(quotes);
            v["rejected"] = json!(rejected);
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
    fn keeps_only_literal_quotes_of_a_reply() {
        let sources = [TrustedSource {
            id: 1,
            title: "GIMP".into(),
            url: "https://flathub.org/apps/org.gimp.GIMP".into(),
            text: source_text(
                "GIMP",
                "High-end image creation and manipulation",
                "It can be used as a paint program, an expert quality photo retouching program.",
            ),
        }];
        let reply = r#"{"quotes":[
            {"source_id":1,"quote":"an expert quality photo retouching program"},
            {"source_id":1,"quote":"GIMP is the best editor in the world"},
            {"source_id":2,"quote":"High-end image creation and manipulation"},
            {"source_id":1,"quote":"an expert quality photo retouching program"}
        ]}"#;
        let (kept, rejected) = verify_reply(reply, &sources);
        assert_eq!(kept.len(), 1);
        assert_eq!(rejected, 2);
        assert_eq!(kept[0]["quotation_verified"], true);
        assert_eq!(kept[0]["claim_verified"], false);
        assert_eq!(verify_reply("not json", &sources), (vec![], 1));
    }

    #[test]
    fn overview_without_model_still_answers_with_a_status() {
        let sources = [source()];
        let v = overview("x", &sources, None, Err("offline".into()));
        assert_eq!(v["ai"], "offline");
        let v = overview("x", &sources, None, Ok(vec![]));
        assert_eq!(v["ai"], "no_model");
        assert_eq!(overview("x", &[], None, Ok(vec![]))["ai"], "no_sources");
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
        let body = overview_request("qwen3:1.7b", "image editor", &[source()]);
        assert_eq!(body["stream"], false);
        assert_eq!(body["options"]["temperature"], 0);
        assert!(body["messages"][1]["content"]
            .as_str()
            .unwrap()
            .contains("[1]"));
        assert!(OLLAMA.starts_with("http://127.0.0.1:"));
        let long = source_text("A", "", &"x".repeat(5000));
        assert_eq!(long.chars().count(), 1500);
    }
}
