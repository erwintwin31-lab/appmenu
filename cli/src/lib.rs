//! Headless interface to the real Appmenu backend, not an arbitrary shell wrapper.
#[path = "../../core/ai.rs"]
mod ai;
#[path = "../../core/packages.rs"]
#[allow(dead_code)] // Shared with the GUI; the CLI uses its own WinGet table reader.
mod packages;
#[path = "../../core/safety.rs"]
mod safety;
/// Line reader shared with the desktop app; used by the Flatpak runner.
#[cfg(target_os = "linux")]
#[allow(dead_code)]
#[path = "../../core/lines.rs"]
mod lines;
/// Same Flatpak core as the desktop app (no Tauri parts).
#[cfg(target_os = "linux")]
#[allow(dead_code)]
#[path = "flatpak_core.rs"]
mod flatpak;
#[cfg(target_os = "linux")]
mod linux_store;
/// Same pacman/AUR core as the desktop app.
#[cfg(target_os = "linux")]
#[allow(dead_code)]
#[path = "pacman_core.rs"]
mod pacman;
#[cfg(target_os = "linux")]
mod linux_pkg;
#[cfg(target_os = "linux")]
mod linux_backup;
#[cfg(target_os = "linux")]
mod linux_cleanup;
/// Shared main categories (Flathub, repos via AppStream, AUR keywords) for the native app.
#[cfg(target_os = "linux")]
pub use pacman::categories;
/// pacman rules shared with the native app: protected system packages and how a
/// read-only query result is read (errors stay errors).
#[cfg(target_os = "linux")]
pub mod pkg_rules {
    pub use crate::pacman::exec::{query_output, Tools};
    pub use crate::pacman::parse::is_protected;
}
/// Windows store: WinGet, Scoop and optional Chocolatey (parsers on every platform).
#[cfg_attr(target_os = "linux", allow(dead_code))]
mod windows_store;
/// Running picked files (AppImages, scripts, programs); shared with the desktop app.
#[path = "../../core/launcher.rs"]
pub mod launcher;
/// Groups hits from several sources that name the same app (shared rules with the interface).
pub mod merge;
/// Opens an https link from store data in the default browser (xdg-open), for the native app.
#[cfg(target_os = "linux")]
pub fn open_link(url: &str) -> std::result::Result<(), String> { flatpak::runner::open_url(url) }
/// Model download through the local Ollama, for the native app's live progress.
pub mod model_download {
    pub use crate::ai::{download_size_mb, pull_model, PullProgress};
}
use clap::{Args, Parser, Subcommand};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{collections::HashSet, io::{self, BufRead, IsTerminal, Read, Write}, path::{Path, PathBuf}, process::{Command, ExitStatus, Stdio}, sync::{atomic::{AtomicBool, Ordering}, mpsc, Arc, OnceLock}, time::{Duration, Instant, SystemTime}};
const MAX_TEXT: u64 = 2 * 1024 * 1024;
const MAX_CAPTURE: usize = 2 * 1024 * 1024;
/// Obergrenze für --history-json (3 Runden à 200 + 600 Zeichen passen weit darunter).
const MAX_HISTORY_JSON: usize = 64 * 1024;
static INSTALLING: OnceLock<Arc<AtomicBool>> = OnceLock::new();
/// Receives live tool output (Flatpak, WinGet) in place of stderr, e.g. the native interface.
pub type OutputSink = Arc<dyn Fn(String) + Send + Sync>;
static OUTPUT: OnceLock<std::sync::Mutex<Option<OutputSink>>> = OnceLock::new();
/// Route live output of installs, updates and removals to `sink` (None: back to stderr).
pub fn set_output(sink: Option<OutputSink>) {
    let slot = OUTPUT.get_or_init(Default::default);
    *slot.lock().unwrap_or_else(|e| e.into_inner()) = sink;
}
/// Live output: to the registered sink, else to stderr. `text` may hold several lines.
pub(crate) fn emit_live(text: &str) {
    let sink = OUTPUT.get().and_then(|m| m.lock().unwrap_or_else(|e| e.into_inner()).clone());
    match sink {
        Some(f) => f(terminal_text(text)),
        None => eprint!("{}", terminal_text(text)),
    }
}
#[derive(Debug)]
pub struct Failure { pub code: u8, pub message: String }
impl Failure {
    pub fn error(s: impl Into<String>) -> Self { Self { code: 1, message: s.into() } }
    pub fn usage(s: impl Into<String>) -> Self { Self { code: 2, message: s.into() } }
}
type Result<T> = std::result::Result<T, Failure>;
fn io_error(e: io::Error) -> Failure { Failure::error(e.to_string()) }
#[derive(Debug, Parser)]
#[command(name = "appmenu-cli", version, about = "Appmenu ohne GUI: Apps suchen (Linux: Flathub, CachyOS/Arch-Repos und AUR; Windows: WinGet, Scoop und optional Chocolatey), Dateien prüfen und bewusst als Benutzer installieren.", after_help = "Ohne Unterbefehl: interaktives Menü (nur im Terminal). Keine Rechteerhöhung oder beliebigen Shell-Befehle. Exitcodes: 0 Erfolg, 1 Fehler/Blockierung, 2 Aufruf, 124 Zeitlimit, 130 Abbruch.")]
pub struct Cli {
    #[arg(long, global = true, help = "Ein JSON-Dokument auf stdout; Fortschritt und Rückfragen auf stderr")]
    pub json: bool,
    #[arg(long, global=true, default_value_t=120, value_parser=clap::value_parser!(u64).range(1..=7200), help="Zeitlimit je externem Prozess in Sekunden")]
    pub timeout: u64,
    #[command(subcommand)]
    pub command: Option<Action>,
}
#[derive(Debug, Subcommand)]
pub enum Action {
    /// Plattform, Prozessrechte und Funktionsumfang.
    Info,
    /// Apps suchen: Linux über Flathub, Windows über die offizielle WinGet-Quelle.
    /// Linux mit --all: Flathub und Repos zusammen, gleiche Apps zu einem Eintrag zusammengefasst.
    Search { query: String, #[arg(long)] all: bool, #[arg(long, requires = "all")] aur: bool },
    /// App-Details. Linux: Lizenz, Berechtigungen mit Risiko, Links. Windows: Benutzerinstallation prüfen.
    #[command(alias = "show")]
    Detail { id: String },
    /// Erst Plan prüfen, dann nach Zustimmung als Benutzer installieren.
    Install(Install),
    /// Store-Startseite oder Kategorie (Linux: Flathub, Windows: WinGet; ohne Angabe: Liste der Bereiche).
    Browse { section: Option<String> },
    /// Installierte Apps (Linux: Flatpak, Windows: WinGet).
    #[command(alias = "installed")]
    List,
    /// Verfügbare Updates (Linux: Flatpak, Windows: WinGet).
    Updates,
    /// Apps aktualisieren (Linux: eigene Flatpak-Installation, Windows: WinGet).
    Update { ids: Vec<String>, #[arg(long, conflicts_with = "ids")] all: bool, #[arg(long)] yes: bool },
    /// Linux: installierte App starten.
    #[command(alias = "run")]
    Launch { id: String },
    /// App entfernen (Linux: aus deinem Benutzerkonto, Windows: WinGet-Deinstallation).
    #[command(alias = "uninstall")]
    Remove { id: String, #[arg(long)] yes: bool },
    /// Alle Apps mit einem Tag (Linux: Flathub, z. B. Graphics/2DGraphics; Windows: WinGet-Tag, z. B. browser).
    Tag { tag: String, #[arg(long, default_value_t = 1, value_parser = clap::value_parser!(u32).range(1..=50))] page: u32 },
    /// Linux (Arch/CachyOS): Repo-Pakete über pacman und optional das AUR.
    Pkg { #[command(subcommand)] command: PkgAction },
    /// Windows: Scoop-Pakete, pro Benutzer und ohne Adminrechte.
    Scoop { #[command(subcommand)] command: ScoopAction },
    /// Windows (optional): Chocolatey; Änderungen nur über eine sichtbare UAC-Abfrage.
    Choco { #[command(subcommand)] command: ChocoAction },
    /// Linux: Flathub für dein Benutzerkonto einrichten (flatpak remote-add --user).
    Setup { #[arg(long)] yes: bool },
    /// Linux: Namen aller installierten Apps und Pakete in eine Datei schreiben (für einen zweiten Rechner oder eine Neuinstallation).
    #[command(alias = "export")]
    Backup { path: PathBuf, #[arg(long, help = "Vorhandene Datei überschreiben")] force: bool },
    /// Linux: fehlende Apps aus einer gesicherten Liste installieren; AUR-Pakete werden nur aufgelistet.
    #[command(alias = "import")]
    Restore { path: PathBuf, #[arg(long, help = "Auch fehlende Repo-Pakete über sudo pacman installieren")] packages: bool, #[arg(long)] dry_run: bool, #[arg(long)] yes: bool },
    /// Linux: ungenutzte Flatpak-Laufzeiten entfernen und verwaiste Pakete anzeigen.
    Cleanup { #[arg(long, help = "Auch verwaiste Pakete über sudo pacman entfernen")] packages: bool, #[arg(long)] dry_run: bool, #[arg(long)] yes: bool },
    /// EXE/MSI auflisten; nicht rekursiv, nichts ausführen.
    Scan { #[arg(long)] dir: Option<PathBuf>, #[arg(long, default_value_t=60, value_parser=clap::value_parser!(u16).range(1..=200))] limit: u16 },
    /// Dateimetadaten, Endungswarnungen und Startfähigkeit.
    FileInfo { path: PathBuf },
    /// SHA-256 einer regulären Datei oder von stdin ("-").
    Hash { path: PathBuf },
    /// EXE direkt unter Windows starten; keine MSI/Skripte/Rechteerhöhung.
    Open { path: PathBuf, #[arg(long)] yes: bool },
    /// Datei starten: Linux AppImage, Skript oder .run, Windows EXE/BAT/CMD/PS1. Zeigt Typ, Prüfsumme,
    /// Warnungen und bei Skripten den Anfang, macht die Datei nach Bestätigung ausführbar und startet sie.
    #[command(alias = "run-file")]
    Start { path: PathBuf, #[arg(long)] yes: bool },
    /// Vorhandene lokale KI-Helfer; keine generative Chatfunktion.
    Ai { #[command(subcommand)] command: AiAction },
    /// Interaktives Menü; leere Eingabe führt zurück.
    Menu,
}
#[derive(Debug, Args)]
pub struct Install {
    #[arg(required=true, num_args=1..=10)] pub ids: Vec<String>,
    #[arg(long)] pub dry_run: bool,
    #[arg(long, help = "Installation und Paketbedingungen ausdrücklich bestätigen")] pub yes: bool,
}
#[derive(Debug, Subcommand)]
pub enum PkgAction {
    /// Repo-Pakete suchen (CachyOS/Arch); mit --aur auch im AUR.
    Search { query: String, #[arg(long)] aur: bool },
    /// Paketdetails (Name oder repo/name); --aur für AUR, --pkgbuild zeigt das Bauskript.
    #[command(alias = "show")]
    Detail { name: String, #[arg(long)] aur: bool, #[arg(long, requires = "aur")] pkgbuild: bool },
    /// Installieren: Repo über sudo pacman, AUR über paru/yay. Ohne -Sy (kein Teil-Update).
    Install { #[arg(required = true, num_args = 1..=20)] names: Vec<String>, #[arg(long)] aur: bool, #[arg(long)] dry_run: bool, #[arg(long)] yes: bool },
    /// Paket entfernen (pacman -Rs); Kernel, Basis und Paketverwaltung sind geschützt.
    #[command(alias = "uninstall")]
    Remove { name: String, #[arg(long)] yes: bool },
    /// Ausdrücklich installierte Pakete (AUR markiert).
    #[command(alias = "installed")]
    List,
    /// Ausstehende Updates (checkupdates bzw. pacman -Qu, AUR über paru -Qua).
    Updates,
    /// Komplettes System aktualisieren (paru -Syu oder sudo pacman -Syu).
    Upgrade { #[arg(long)] yes: bool },
    /// Alle Pakete einer pacman-Gruppe (Tag), z. B. kde-applications.
    Group { name: String },
    /// AUR-Pakete mit einem Schlagwort (Tag).
    Keyword { word: String },
    /// Repo-Pakete einer gemeinsamen Kategorie (Graphics, Game, …) aus dem AppStream-Katalog
    /// von Arch, sonst über pacman-Gruppen; mit --aur auch AUR-Pakete mit passendem Schlagwort.
    Category { name: String, #[arg(long)] aur: bool },
    /// Installiertes Paket über seinen Starteintrag öffnen.
    #[command(alias = "run")]
    Launch { name: String },
    /// pacman, polkit und AUR-Helfer prüfen.
    Status,
}
#[derive(Debug, Subcommand)]
pub enum ScoopAction {
    /// In den lokalen Buckets suchen (Name und Beschreibung).
    Search { query: String },
    /// Manifest-Details mit Download-Hosts (name oder bucket/name).
    #[command(alias = "show")]
    Detail { name: String },
    /// Für dein Konto installieren (ohne Adminrechte).
    Install { #[arg(required = true, num_args = 1..=10)] names: Vec<String>, #[arg(long)] dry_run: bool, #[arg(long)] yes: bool },
    /// Paket entfernen (scoop uninstall).
    #[command(alias = "uninstall")]
    Remove { name: String, #[arg(long)] yes: bool },
    /// Installierte Scoop-Pakete.
    #[command(alias = "installed")]
    List,
    /// Updates laut lokalen Buckets.
    Updates,
    /// Pakete aktualisieren.
    Update { names: Vec<String>, #[arg(long, conflicts_with = "names")] all: bool, #[arg(long)] yes: bool },
    /// Scoop selbst und die Buckets aktualisieren (scoop update).
    Refresh,
    /// Scoop-Ordner und Buckets prüfen.
    Status,
}
#[derive(Debug, Subcommand)]
pub enum ChocoAction {
    /// Im Chocolatey-Community-Repository suchen.
    Search { query: String },
    /// Paketdetails (choco info).
    #[command(alias = "show")]
    Detail { name: String },
    /// Systemweit installieren; Windows fragt per UAC.
    Install { #[arg(required = true, num_args = 1..=10)] names: Vec<String>, #[arg(long)] dry_run: bool, #[arg(long)] yes: bool },
    /// Deinstallieren (UAC).
    #[command(alias = "uninstall")]
    Remove { name: String, #[arg(long)] yes: bool },
    /// Installierte Chocolatey-Pakete.
    #[command(alias = "installed")]
    List,
    /// Veraltete Pakete (choco outdated).
    Updates,
    /// Aktualisieren (UAC); --all ohne angeheftete Pakete.
    Update { names: Vec<String>, #[arg(long, conflicts_with = "names")] all: bool, #[arg(long)] yes: bool },
    /// Prüfen, ob Chocolatey installiert ist.
    Status,
}
#[derive(Debug, Subcommand)]
pub enum AiAction {
    /// Installierte Modelle vom lokalen Ollama abfragen.
    Models,
    /// Konservativer Modellvorschlag; ohne Angabe wird der freie RAM selbst ermittelt.
    Recommend { #[arg(long, value_parser=clap::value_parser!(u64).range(1..=1048576))] available_ram_mb: Option<u64> },
    /// AI Overview: Store-Treffer als Quellen, das lokale Modell zitiert daraus; nur wörtlich geprüfte Zitate.
    /// Nachfrage: --topic ist die erste Frage (bestimmt die Quellen), --history eine JSON-Datei [{"question","answer"}] mit den geprüften Antworten davor.
    Overview { question: String, #[arg(long)] model: Option<String>, #[arg(long, default_value_t = 5, value_parser = clap::value_parser!(u8).range(1..=8))] sources: u8, #[arg(long)] topic: Option<String>, #[arg(long)] history: Option<PathBuf>, /// Wie --history, aber als JSON-Text (für Aufrufe im selben Prozess, z. B. die Native Beta).
        #[arg(long, hide = true, conflicts_with = "history")] history_json: Option<String> },
    /// Installiertes Modell sofort aus dem Arbeitsspeicher entladen (keep_alive 0).
    Unload { model: String },
    /// Zitate gegen bereitgestellte JSON-Quellen prüfen; keine Faktenprüfung.
    Validate { #[arg(long)] response: PathBuf, #[arg(long)] sources: PathBuf },
    /// Hardware prüfen: CPU-Threads, Speicher, Grafikkarten (VRAM, wo verlässlich lesbar) und Modellvorschlag.
    Hardware,
    /// Kurze Probeantwort eines installierten Modells: lädt es und antwortet es?
    Test { model: String },
    /// Empfohlenes Modell über das lokale Ollama herunterladen (nur qwen3:0.6b, qwen3:1.7b, qwen3:4b, phi4-mini:3.8b).
    /// Fortschritt auf stderr; Strg+C bricht ab, Ollama setzt beim nächsten Mal fort.
    Pull { model: String },
}
/// Ctrl+C: stops running programs too (they are killed instead of waited for).
pub fn request_cancel() {
    #[cfg(target_os = "linux")]
    lines::CANCEL.store(true, Ordering::Release);
}
/// Exit code for a failure: 124 for a time limit, 130 after Ctrl+C.
pub fn exit_code(e: &Failure, cancelled: bool) -> u8 {
    if e.code != 1 { e.code } else if cancelled { 130 } else if e.message.contains("Zeitlimit überschritten") { 124 } else { 1 }
}
/// A result that reports a failed step (`"ok": false`, also in `results`).
pub fn reported_failure(v: &Value) -> bool {
    v.get("ok") == Some(&Value::Bool(false)) || v.get("results").and_then(Value::as_array).is_some_and(|r| r.iter().any(|x| x.get("ok") == Some(&Value::Bool(false))))
}
pub fn terminal_text(s: &str) -> String {
    s.chars().filter(|c| (!c.is_control() || matches!(c,'\n'|'\t')) && !matches!(c,'\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}'|'\u{200e}'|'\u{200f}')).collect()
}
struct Context { cancel: Arc<AtomicBool>, timeout: Duration }
impl Context {
    fn check(&self) -> Result<()> {
        if self.cancel.load(Ordering::Acquire) { Err(Failure { code: 130, message: "Abgebrochen; keine Rückabwicklung bereits erfolgter Schritte.".into() }) } else { Ok(()) }
    }
}
pub fn execute(cli: &Cli, cancel: Arc<AtomicBool>) -> Result<Value> {
    let ctx = Context { cancel, timeout: Duration::from_secs(cli.timeout) };
    ctx.check()?;
    match cli.command.as_ref().ok_or_else(|| Failure::usage("Unterbefehl fehlt; --help oder menu verwenden."))? {
        Action::Info => information(&ctx),
        #[cfg(target_os = "linux")]
        Action::Search { query, all, aur } => if *all { search_all(validate_query(query)?, *aur, &ctx) } else { linux_store::search(validate_query(query)?, &ctx) },
        #[cfg(target_os = "linux")]
        Action::Detail { id } => linux_store::detail(id, &ctx),
        #[cfg(target_os = "linux")]
        Action::Install(args) => linux_install(args, &ctx),
        #[cfg(target_os = "linux")]
        Action::Browse { section } => match section { Some(s) => linux_store::browse(s, &ctx), None => Ok(linux_store::sections()) },
        #[cfg(target_os = "linux")]
        Action::List => linux_store::list(&ctx),
        #[cfg(target_os = "linux")]
        Action::Updates => linux_store::updates(&ctx),
        #[cfg(target_os = "linux")]
        Action::Update { ids, all, yes } => {
            if !*all && (ids.is_empty() || ids.len() > 50) { return Err(Failure::usage("1 bis 50 App-IDs oder --all angeben.")); }
            linux_store::update(ids, *all, *yes, &ctx)
        }
        #[cfg(target_os = "linux")]
        Action::Launch { id } => linux_store::launch(id, &ctx),
        #[cfg(target_os = "linux")]
        Action::Remove { id, yes } => linux_store::remove(id, *yes, &ctx),
        #[cfg(target_os = "linux")]
        Action::Setup { yes } => linux_store::setup(*yes, &ctx),
        #[cfg(target_os = "linux")]
        Action::Backup { path, force } => linux_backup::backup(path, *force, &ctx),
        #[cfg(target_os = "linux")]
        Action::Restore { path, packages, dry_run, yes } => {
            let _guard = safety::InstallGuard::acquire(INSTALLING.get_or_init(|| Arc::new(AtomicBool::new(false))).clone()).map_err(Failure::error)?;
            linux_backup::restore(path, *packages, *dry_run, *yes, &ctx)
        }
        #[cfg(target_os = "linux")]
        Action::Cleanup { packages, dry_run, yes } => linux_cleanup::cleanup(*packages, *dry_run, *yes, &ctx),
        #[cfg(target_os = "linux")]
        Action::Tag { tag, page } => linux_store::tag(tag, *page, &ctx),
        #[cfg(target_os = "linux")]
        Action::Pkg { command } => match command {
            PkgAction::Search { query, aur } => linux_pkg::search(validate_query(query)?, *aur, &ctx),
            PkgAction::Detail { name, aur, pkgbuild } => linux_pkg::detail(name, *aur, &ctx).map(|mut v| { v["showPkgbuild"] = json!(*pkgbuild); v }),
            PkgAction::Install { names, aur, dry_run, yes } => {
                let _guard = safety::InstallGuard::acquire(INSTALLING.get_or_init(|| Arc::new(AtomicBool::new(false))).clone()).map_err(Failure::error)?;
                linux_pkg::install(names, *aur, *dry_run, *yes, &ctx)
            }
            PkgAction::Remove { name, yes } => linux_pkg::remove(name, *yes, &ctx),
            PkgAction::List => linux_pkg::list(&ctx),
            PkgAction::Updates => linux_pkg::updates(&ctx),
            PkgAction::Upgrade { yes } => linux_pkg::upgrade(*yes, &ctx),
            PkgAction::Group { name } => linux_pkg::group(name, &ctx),
            PkgAction::Keyword { word } => linux_pkg::keyword(word, &ctx),
            PkgAction::Category { name, aur } => linux_pkg::category(name, *aur, &ctx),
            PkgAction::Launch { name } => linux_pkg::launch(name, &ctx),
            PkgAction::Status => Ok(linux_pkg::status()),
        },
        #[cfg(target_os = "linux")]
        Action::Scoop { .. } | Action::Choco { .. } => Err(Failure::error("Scoop und Chocolatey gibt es nur unter Windows. Unter Linux: pkg für CachyOS/Arch-Repos und AUR.")),
        #[cfg(not(target_os = "linux"))]
        Action::Search { query, .. } => windows_store::ops::search(query, &ctx),
        #[cfg(not(target_os = "linux"))]
        Action::Detail { id } => windows_store::ops::detail(id, &ctx),
        #[cfg(not(target_os = "linux"))]
        Action::Install(args) => install(args, &ctx),
        #[cfg(not(target_os = "linux"))]
        Action::Browse { section } => match section { Some(s) => windows_store::ops::browse(s, &ctx), None => Ok(windows_store::ops::sections()) },
        #[cfg(not(target_os = "linux"))]
        Action::List => windows_store::ops::list(&ctx),
        #[cfg(not(target_os = "linux"))]
        Action::Updates => windows_store::ops::updates(&ctx),
        #[cfg(not(target_os = "linux"))]
        Action::Update { ids, all, yes } => {
            if !*all && (ids.is_empty() || ids.len() > 50) { return Err(Failure::usage("1 bis 50 Paket-IDs oder --all angeben.")); }
            windows_store::ops::update(ids, *all, *yes, &ctx)
        }
        #[cfg(not(target_os = "linux"))]
        Action::Remove { id, yes } => windows_store::ops::remove(id, *yes, &ctx),
        #[cfg(not(target_os = "linux"))]
        Action::Tag { tag, .. } => windows_store::ops::tag(tag, &ctx),
        #[cfg(not(target_os = "linux"))]
        Action::Scoop { command } => windows_store::ops::scoop(command, &ctx),
        #[cfg(not(target_os = "linux"))]
        Action::Choco { command } => windows_store::ops::choco(command, &ctx),
        #[cfg(not(target_os = "linux"))]
        Action::Launch { .. } | Action::Setup { .. } | Action::Pkg { .. } | Action::Backup { .. } | Action::Restore { .. } | Action::Cleanup { .. } => Err(Failure::error("Dieser Befehl gehört zum Linux-Store (Flatpak/pacman). Unter Windows: WinGet (search, browse, install, list, updates, remove), scoop und choco.")),
        Action::Scan { dir, limit } => scan(dir.as_deref(), *limit),
        Action::FileInfo { path } => file_info(path),
        Action::Hash { path } => hash_file(path, &ctx),
        Action::Open { path, yes } => open_file(path, *yes, &ctx),
        Action::Start { path, yes } => start_file(path, *yes, &ctx),
        Action::Ai { command } => { let result = ai_action(command, &ctx); ctx.check()?; result }
        Action::Menu => Err(Failure::usage("Menü nur über den interaktiven Einstiegspunkt.")),
    }
}
#[cfg_attr(target_os = "linux", allow(dead_code))]
struct Captured { status: ExitStatus, stdout: String, stderr: String }
/// Visible runs (`progress`) are installs, updates and removals. Like the Linux store
/// (`run_live`) they get at least 30 minutes: the per-process `--timeout` (default 120 s,
/// 300 s from the native app) must not kill an installer halfway through.
fn time_limit(timeout: Duration, progress: bool) -> Duration { if progress { timeout.max(Duration::from_secs(1800)) } else { timeout } }
// Bounded simultaneous pipe readers prevent child-process deadlocks and unbounded capture.
fn run_command(cmd: &mut Command, ctx: &Context, progress: bool) -> Result<Captured> {
    ctx.check()?;
    let mut child = cmd.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(io_error)?;
    let (tx, rx) = mpsc::sync_channel::<(bool, Vec<u8>)>(16);
    fn pump(mut r: impl Read + Send + 'static, is_err: bool, tx: mpsc::SyncSender<(bool, Vec<u8>)>) {
        std::thread::spawn(move || {
            let mut buf = [0; 4096];
            loop {
                match r.read(&mut buf) {
                    Ok(0) => break,
                    Ok(n) => { if tx.send((is_err, buf[..n].to_vec())).is_err() { break; } }
                    Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                    Err(_) => break,
                }
            }
        });
    }
    if let Some(r) = child.stdout.take() { pump(r, false, tx.clone()) }
    if let Some(r) = child.stderr.take() { pump(r, true, tx.clone()) }
    drop(tx);
    let start = Instant::now();
    let limit = time_limit(ctx.timeout, progress);
    let mut out = Vec::new();
    let mut err = Vec::new();
    let mut status = None;
    let mut drained = false;
    loop {
        let problem = if ctx.cancel.load(Ordering::Acquire) { Some((130, "Abgebrochen; bereits gestartete Installer können weiterlaufen. Keine Rückabwicklung.")) } else if start.elapsed() > limit { Some((124, "Zeitlimit erreicht; bereits gestartete Installer können weiterlaufen. Keine Rückabwicklung.")) } else { None };
        if let Some((code, message)) = problem {
            let _ = child.kill(); let _ = child.wait();
            return Err(Failure {code,message:message.to_owned()});
        }
        match rx.recv_timeout(Duration::from_millis(40)) {
            Ok((is_err, bytes)) => {
                let full = out.len() + err.len() + bytes.len() > MAX_CAPTURE;
                // A long installer may print more progress than that; it is shown, not kept.
                if full && !progress {
                    let _ = child.kill(); let _ = child.wait();
                    return Err(Failure::error("Prozessausgabe überschreitet 2 MiB; abgebrochen."));
                }
                if progress { emit_live(&String::from_utf8_lossy(&bytes)); }
                if !full { if is_err { err.extend(bytes) } else { out.extend(bytes) } }
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => { drained = true; std::thread::sleep(Duration::from_millis(10)); }
            Err(mpsc::RecvTimeoutError::Timeout) => {}
        }
        if status.is_none() {
            match child.try_wait() { Ok(s) => status = s, Err(e) => { let _ = child.kill(); let _ = child.wait(); return Err(io_error(e)); } }
        }
        if drained && status.is_some() { break; }
    }
    Ok(Captured { status: status.ok_or_else(|| Failure::error("Prozessstatus fehlt."))?, stdout: String::from_utf8_lossy(&out).into_owned(), stderr: String::from_utf8_lossy(&err).into_owned() })
}
fn winget(args: &[String], ctx: &Context, progress: bool) -> Result<Captured> {
    let mut cmd = packages::winget_command().map_err(Failure::error)?; cmd.args(args); run_command(&mut cmd, ctx, progress)
}
#[cfg_attr(target_os = "linux", allow(dead_code))]
fn strings(args: &[&str]) -> Vec<String> { args.iter().map(|s| (*s).to_owned()).collect() }
#[cfg_attr(target_os = "linux", allow(dead_code))]
fn require_success(r: Captured, action: &str) -> Result<Captured> {
    if r.status.success() { Ok(r) } else { Err(Failure::error(format!("{action} fehlgeschlagen (Code {}). {}", r.status.code().unwrap_or(-1), terminal_text(&format!("{}\n{}", r.stderr, r.stdout)).chars().take(2000).collect::<String>()))) }
}
#[cfg(not(target_os = "linux"))]
fn information(ctx: &Context) -> Result<Value> {
    let version = if cfg!(windows) { winget(&strings(&["--version"]), ctx, false).ok().filter(|r| r.status.success()).map(|r| terminal_text(r.stdout.trim())) } else { None };
    ctx.check()?;
    let normal = safety::execution_allowed(safety::elevation());
    Ok(json!({"platform":std::env::consts::OS,"version":env!("CARGO_PKG_VERSION"),"elevation":safety::elevation(),"wingetVersion":version,"store":windows_store::ops::status(),"capabilities":{"search":version.is_some(),"browse":version.is_some(),"updates":version.is_some(),"install_user":cfg!(windows)&&normal&&version.is_some(),"open_exe":cfg!(windows)&&normal,"open_msi":false,"scripts":true,"scan":true,"hash":true,"file_info":true,"ai_local":true},"notes":["Keine Rechteerhöhung oder Richtlinienumgehung.","Linux: keine Paketinstallation oder EXE-Ausführung.","Keine Sandbox oder Schadsoftwareprüfung."]}))
}
#[cfg(target_os = "linux")]
fn information(ctx: &Context) -> Result<Value> {
    ctx.check()?;
    let store = linux_store::status(ctx);
    let ready = store["flatpak"] == true && store["flathub"] == true;
    Ok(json!({"platform":std::env::consts::OS,"version":env!("CARGO_PKG_VERSION"),"elevation":safety::elevation(),"root":safety::running_as_root(),"flatpak":store,"capabilities":{"browse":true,"search":true,"detail":true,"install_user":ready,"list":store["flatpak"],"updates":ready,"launch":store["flatpak"],"remove":store["flatpak"],"open_exe":false,"open_msi":false,"scripts":true,"scan":true,"hash":true,"file_info":true,"ai_local":true},"notes":["Linux: Apps von Flathub, nur für dein Benutzerkonto (flatpak --user), nie mit sudo.","Keine Rechteerhöhung oder beliebigen Shell-Befehle.","Keine Sandbox- oder Schadsoftwareprüfung; das Risiko beruht auf den Flatpak-Berechtigungen."]}))
}
fn validate_query(q: &str) -> Result<&str> {
    let q = q.trim();
    if q.is_empty() || q.chars().count() > 80 || q.starts_with('-') || q.chars().any(char::is_control) { Err(Failure::usage("Suche: 1 bis 80 Zeichen, keine Steuerzeichen, kein führendes Minus.")) } else { Ok(q) }
}
#[cfg_attr(target_os = "linux", allow(dead_code))]
fn detail(id: &str, ctx: &Context) -> Result<Value> {
    if !packages::valid_id(id) { return Err(Failure::usage("Ungültige exakte Paket-ID.")); }
    let args = packages::user_installer_args("show", id).into_iter().map(str::to_owned).collect::<Vec<_>>();
    let r = require_success(winget(&args, ctx, false)?, "Prüfung der Benutzerinstallation")?;
    let lines: Vec<_> = packages::clean_lines(&r.stdout).into_iter().take(45).map(|s| terminal_text(&s)).collect();
    if lines.is_empty() { return Err(Failure::error("Keine lesbaren Paketdetails.")); }
    Ok(json!({"id":id,"scope":"user","text":lines.join("\n")}))
}
#[cfg_attr(target_os = "linux", allow(dead_code))]
fn validate_ids(ids: &[String]) -> Result<()> {
    let distinct: HashSet<_> = ids.iter().map(|s| s.to_ascii_lowercase()).collect();
    if ids.is_empty() || ids.len() > 10 || !ids.iter().all(|s| packages::valid_id(s)) || distinct.len() != ids.len() { Err(Failure::usage("1 bis 10 gültige, unterschiedliche exakte Paket-IDs erforderlich.")) } else { Ok(()) }
}
fn read_input(ctx: &Context) -> Result<Option<String>> {
    let (tx, rx) = mpsc::sync_channel(1);
    std::thread::spawn(move || {
        let mut s = String::new();
        let r = io::stdin().lock().take(8193).read_line(&mut s).map(|n| (n, s));
        let _ = tx.send(r);
    });
    loop {
        ctx.check()?;
        match rx.recv_timeout(Duration::from_millis(40)) {
            Ok(Ok((0, _))) => return Ok(None),
            Ok(Ok((n, _))) if n > 8192 => return Err(Failure::usage("Eingabe zu lang.")),
            Ok(Ok((_, s))) => return Ok(Some(s.trim().to_owned())),
            Ok(Err(e)) => return Err(io_error(e)),
            Err(mpsc::RecvTimeoutError::Timeout) => {}
            Err(_) => return Err(Failure::error("Terminaleingabe unterbrochen.")),
        }
    }
}
fn confirm(message: &str, yes: bool, ctx: &Context) -> Result<()> {
    ctx.check()?;
    if yes { return Ok(()); }
    if !io::stdin().is_terminal() { return Err(Failure::usage("Nichtinteraktiv: --yes ausdrücklich setzen oder --dry-run verwenden.")); }
    eprint!("{}\nExakt JA zum Bestätigen, sonst Abbruch: ", terminal_text(message));
    io::stderr().flush().map_err(io_error)?;
    if read_input(ctx)?.as_deref() == Some("JA") { Ok(()) } else { Err(Failure { code: 130, message: "Nicht bestätigt; nichts gestartet.".into() }) }
}
#[cfg_attr(target_os = "linux", allow(dead_code))]
fn install(args: &Install, ctx: &Context) -> Result<Value> {
    validate_ids(&args.ids)?;
    safety::require_normal_process().map_err(Failure::error)?;
    let _guard = safety::InstallGuard::acquire(INSTALLING.get_or_init(|| Arc::new(AtomicBool::new(false))).clone()).map_err(Failure::error)?;
    let mut plan = Vec::new();
    for id in &args.ids { ctx.check()?; plan.push(detail(id, ctx)?); }
    let commands: Vec<Vec<String>> = args.ids.iter().map(|id| packages::user_installer_args("install", id).into_iter().chain(std::iter::once("--silent")).map(str::to_owned).collect()).collect();
    if args.dry_run { return Ok(json!({"dry_run":true,"scope":"user","plan":plan,"arguments":commands,"source_agreements_accepted":true,"package_agreements_accepted":false})); }
    eprintln!("Installationsplan:\n{}", terminal_text(&serde_json::to_string_pretty(&plan).map_err(|e| Failure::error(e.to_string()))?));
    confirm("Diese Benutzerinstallationen starten und ihre Paket-/Lizenzbedingungen annehmen? Quellenbedingungen werden bei Suche/Prüfung bereits akzeptiert.",args.yes,ctx)?;
    let mut results = Vec::new();
    for (id, command) in args.ids.iter().zip(&commands) {
        ctx.check()?;
        safety::require_normal_process().map_err(Failure::error)?;
        eprintln!("\n== {} ==", terminal_text(id));
        let r = winget(command, ctx, true)?;
        if !r.status.success() { return Err(Failure::error(format!("Installation {id} fehlgeschlagen (Code {}). Weitere Pakete werden nicht gestartet; bisherige Installationen bleiben bestehen.",r.status.code().unwrap_or(-1)))); }
        results.push(json!({"id":id,"ok":true,"code":r.status.code()}));
    }
    Ok(json!({"scope":"user","results":results}))
}
#[cfg(target_os = "linux")]
fn linux_install(args: &Install, ctx: &Context) -> Result<Value> {
    let distinct: HashSet<_> = args.ids.iter().collect();
    if args.ids.is_empty() || args.ids.len() > 10 || distinct.len() != args.ids.len() || !args.ids.iter().all(|id| flatpak::id::valid_app_id(id)) { return Err(Failure::usage("1 bis 10 unterschiedliche Flathub-App-IDs erforderlich (z. B. org.kde.krita).")); }
    let _guard = safety::InstallGuard::acquire(INSTALLING.get_or_init(|| Arc::new(AtomicBool::new(false))).clone()).map_err(Failure::error)?;
    linux_store::install(&args.ids, args.dry_run, args.yes, ctx)
}
fn resolved_file(p: &Path) -> Result<PathBuf> {
    let p = std::fs::canonicalize(p).map_err(io_error)?;
    // Files there can block forever when read (for example /proc/kmsg).
    if ["/proc", "/sys", "/dev"].iter().any(|d| p.starts_with(d)) { return Err(Failure::usage("Dateien aus /proc, /sys und /dev werden nicht gelesen.")); }
    if !std::fs::metadata(&p).map_err(io_error)?.is_file() { return Err(Failure::usage("Keine reguläre Datei.")); }
    Ok(p)
}
fn extension(p: &Path) -> String { p.extension().and_then(|s| s.to_str()).unwrap_or("").to_ascii_lowercase() }
fn scan(dir: Option<&Path>, limit: u16) -> Result<Value> {
    let dirs = if let Some(dir) = dir {
        let p = std::fs::canonicalize(dir).map_err(io_error)?;
        if !p.is_dir() { return Err(Failure::usage("--dir muss einen Ordner bezeichnen.")); }
        vec![p]
    } else {
        let p = std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).map(PathBuf::from).ok_or_else(|| Failure::error("Benutzerordner fehlt; --dir angeben."))?;
        vec![p.join("Downloads"), p.join("Desktop")]
    };
    let mut files = Vec::new();
    let mut warnings = Vec::new();
    let mut inspected = 0;
    for dir in dirs {
        let entries = match std::fs::read_dir(&dir) { Ok(e) => e, Err(e) => { warnings.push(format!("{}: {e}", dir.display())); continue; } };
        for e in entries {
            inspected += 1;
            if inspected > 20000 { return Err(Failure::error("Mehr als 20.000 Einträge; kleineren Ordner wählen.")); }
            let e = e.map_err(io_error)?;
            if !e.file_type().map_err(io_error)?.is_file() { continue; }
            let path = e.path();
            let kind = extension(&path);
            if !matches!(kind.as_str(), "exe" | "msi") { continue; }
            let m = e.metadata().map_err(io_error)?;
            files.push((m.modified().unwrap_or(SystemTime::UNIX_EPOCH),json!({"path":path.to_string_lossy(),"name":e.file_name().to_string_lossy(),"kind":kind,"size":m.len()})));
            if files.len() > limit as usize { files.sort_by_key(|x| std::cmp::Reverse(x.0)); files.truncate(limit as usize); }
        }
    }
    files.sort_by_key(|x| std::cmp::Reverse(x.0));
    Ok(json!({"files":files.into_iter().map(|x|x.1).collect::<Vec<_>>(),"warnings":warnings,"recursive":false}))
}
pub fn run_warning_text(key: &str) -> &'static str {
    match key {
        "doubleExt" => "Doppelte Dateiendung: Die Datei tarnt sich möglicherweise als anderer Typ.",
        "sudo" => "Das Skript verlangt Administratorrechte (sudo/pkexec).",
        "pipeShell" => "Das Skript lädt Code aus dem Internet und führt ihn sofort aus.",
        "deleteRoot" => "Das Skript enthält Befehle, die das System oder deine Daten löschen können.",
        "worldWritable" => "Jeder Benutzer kann diese Datei verändern. Appmenu startet sie nicht.",
        "othersCanChange" => "Andere Benutzer können diese Datei oder ihren Ordner verändern. Appmenu startet sie nicht: Verschiebe sie in einen eigenen Ordner.",
        "largeScript" => "Das Skript ist größer als 2 MiB: Nur die ersten 2 MiB wurden auf riskante Befehle geprüft.",
        "needsShebang" => "Keine Interpreterzeile (#!): Appmenu rät nicht, welches Programm dieses Skript ausführt, und startet es nicht.",
        "tempDir" => "Die Datei liegt in einem temporären Ordner.",
        "noShebang" => "Keine Interpreterzeile (#!); das Skript läuft mit der Shell.",
        "downloaded" => "Windows markiert die Datei als aus dem Internet geladen.",
        "unsupported" => "Diesen Dateityp startet Appmenu auf diesem System nicht.",
        "badChars" => "Der Pfad enthält Zeichen, die cmd.exe umdeuten würde.",
        _ => "Hinweis",
    }
}
fn start_file(path: &Path, yes: bool, ctx: &Context) -> Result<Value> {
    launcher::require_user().map_err(Failure::error)?;
    let info = launcher::inspect(path).map_err(Failure::error)?;
    if !info.kind.supported() { return Err(Failure::error(run_warning_text(if info.warnings.contains(&"needsShebang") { "needsShebang" } else { "unsupported" }))); }
    eprintln!("Datei:    {}\nTyp:      {}\nGröße:    {} Bytes\nSHA-256:  {}", terminal_text(&info.path.display().to_string()), info.kind.key(), info.size, info.sha256);
    if let Some(s) = &info.shebang { eprintln!("Interpreter: {}", terminal_text(s)); }
    for w in &info.warnings { eprintln!("Warnung:  {}", run_warning_text(w)); }
    if let Some(p) = &info.preview { eprintln!("--- Anfang des Skripts ---\n{}\n--- Ende der Vorschau ---", terminal_text(p)); }
    eprintln!("Bitte mit Bedacht nutzen: Starte nur Dateien und Skripte, die du kennst und denen du vertraust. Appmenu prüft nicht auf Schadsoftware.");
    confirm(if info.executable { "Diese Datei jetzt mit deinen normalen Rechten starten?" } else { "Diese Datei ausführbar machen (chmod u+x) und mit deinen normalen Rechten starten?" }, yes, ctx)?;
    let info = launcher::prepare(&info.path, &info.sha256).map_err(Failure::error)?;
    let made = if matches!(info.kind, launcher::Kind::Exe | launcher::Kind::WinScript) { false } else { launcher::make_executable(&info.path).map_err(Failure::error)? };
    let plan = launcher::plan(&info).map_err(Failure::error)?;
    if !plan.terminal {
        let message = launcher::spawn_direct(&info).map_err(Failure::error)?;
        return Ok(json!({"file": info.to_value(), "madeExecutable": made, "started": true, "message": message}));
    }
    // Already in a terminal: run the script here and wait for it.
    let mut argv = plan.argv.clone();
    if let Some(i) = argv.iter().position(|a| a == "/K") { argv[i] = "/C".into(); }
    argv.retain(|a| a != "-NoExit");
    let (program, args) = argv.split_first().ok_or_else(|| Failure::error("Leerer Befehl."))?;
    // The script writes to stderr: stdout stays reserved for the result (`--json`).
    let status = Command::new(program).args(args).current_dir(info.path.parent().unwrap_or(Path::new("."))).stdout(Stdio::from(io::stderr())).status().map_err(|e| Failure::error(format!("Konnte nicht gestartet werden: {e}")))?;
    Ok(json!({"file": info.to_value(), "madeExecutable": made, "started": true, "exitCode": status.code(), "ok": status.success()}))
}
/// Reasons why `start` refuses a file; the other warnings only inform.
const START_BLOCKERS: [&str; 3] = ["worldWritable", "othersCanChange", "needsShebang"];
fn file_info(path: &Path) -> Result<Value> {
    let p = resolved_file(path)?;
    let name = p.file_name().unwrap_or_default().to_string_lossy().into_owned();
    let mut head = Vec::new();
    std::fs::File::open(&p).map_err(io_error)?.take(4096).read_to_end(&mut head).map_err(io_error)?;
    let kind = launcher::classify(&name, &head);
    // The same check as `start` (type from the content, all warnings). Other files are
    // not hashed: an ISO or video should answer at once.
    let info = if kind.supported() { Some(launcher::inspect(&p).map_err(Failure::error)?) } else { None };
    let keys = info.as_ref().map(|i| i.warnings.clone()).unwrap_or_default();
    let mut warnings: Vec<&str> = keys.iter().map(|k| run_warning_text(k)).collect();
    if info.is_none() && launcher::double_extension(&name.to_lowercase()) { warnings.push(run_warning_text("doubleExt")); }
    #[cfg(windows)]
    let motw = { let mut ads = p.as_os_str().to_os_string(); ads.push(":Zone.Identifier"); std::fs::File::open(PathBuf::from(ads)).is_ok() };
    #[cfg(not(windows))]
    let motw = false;
    #[cfg(target_os = "linux")]
    let normal_user = !safety::running_as_root();
    #[cfg(not(target_os = "linux"))]
    let normal_user = safety::execution_allowed(safety::elevation());
    let can_open = normal_user && !keys.iter().any(|k| START_BLOCKERS.contains(k)) && info.as_ref().is_some_and(|i| launcher::plan(i).is_ok());
    let reason = if info.is_none() { "Diesen Dateityp startet Appmenu auf diesem System nicht." }
        else if can_open { "Startet nur nach Zustimmung (appmenu-cli start) und ohne erhöhte Rechte. Keine Sandbox, keine Prüfung auf Schadsoftware." }
        else { "Appmenu startet diese Datei so nicht; siehe Warnungen. Mit erhöhten Rechten wird nie gestartet." };
    Ok(json!({"path":p.to_string_lossy(),"name":name,"kind":extension(&p),"type":kind.key(),"size":std::fs::metadata(&p).map_err(io_error)?.len(),"warnings":warnings,"motw":motw,"can_open":can_open,"malware_checked":false,"signature_checked":false,"reason":reason}))
}
fn digest(mut reader: impl Read, ctx: &Context) -> Result<String> {
    let mut h = Sha256::new(); let mut buf = [0; 65536];
    loop { ctx.check()?; let n = reader.read(&mut buf).map_err(io_error)?; if n == 0 { break; } h.update(&buf[..n]); }
    Ok(h.finalize().iter().map(|b| format!("{b:02x}")).collect())
}
fn hash_stdin(ctx: &Context) -> Result<String> {
    let (tx, rx) = mpsc::sync_channel::<io::Result<Vec<u8>>>(4);
    std::thread::spawn(move || {
        let mut input = io::stdin().lock(); let mut buf = [0; 65536];
        loop {
            match input.read(&mut buf) {
                Ok(0) => break,
                Ok(n) => { if tx.send(Ok(buf[..n].to_vec())).is_err() { break; } }
                Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                Err(e) => { let _ = tx.send(Err(e)); break; }
            }
        }
    });
    let mut h = Sha256::new();
    loop {
        ctx.check()?;
        match rx.recv_timeout(Duration::from_millis(40)) { Ok(Ok(bytes)) => h.update(bytes), Ok(Err(e)) => return Err(io_error(e)), Err(mpsc::RecvTimeoutError::Timeout) => {}, Err(_) => break }
    }
    Ok(h.finalize().iter().map(|b| format!("{b:02x}")).collect())
}
fn hash_file(path: &Path, ctx: &Context) -> Result<Value> {
    if path == Path::new("-") {
        if io::stdin().is_terminal() { return Err(Failure::usage("hash - benötigt Daten über stdin.")); }
        return Ok(json!({"path":"-","sha256":hash_stdin(ctx)?}));
    }
    let p = resolved_file(path)?;
    Ok(json!({"path":p.to_string_lossy(),"sha256":digest(std::fs::File::open(&p).map_err(io_error)?,ctx)?}))
}
fn open_file(path: &Path, yes: bool, ctx: &Context) -> Result<Value> {
    if !cfg!(windows) { return Err(Failure::error("EXE-Start nur unter Windows. Keine Wine-/Shell-Ausführung.")); }
    safety::require_normal_process().map_err(Failure::error)?;
    let p = resolved_file(path)?;
    if extension(&p) != "exe" { return Err(Failure::usage("Nur EXE-Dateien; keine MSI oder Skripte.")); }
    let before = std::fs::metadata(&p).map_err(io_error)?;
    confirm(&format!("Ausführen: {}\nKeine Signatur-/Schadsoftwareprüfung oder Sandbox. Das Programm kann Benutzerdateien verändern.",p.display()),yes,ctx)?;
    ctx.check()?;
    safety::require_normal_process().map_err(Failure::error)?;
    let after = std::fs::metadata(&p).map_err(io_error)?;
    if before.len() != after.len() || before.modified().ok() != after.modified().ok() { return Err(Failure::error("Datei während der Bestätigung verändert; nichts gestartet.")); }
    let mut child = Command::new(&p).current_dir(p.parent().ok_or_else(|| Failure::usage("Ordner fehlt."))?).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().map_err(|e| match e.raw_os_error() { Some(740) => Failure::error("Programm verlangt Adminrechte; keine Rechteerhöhung."), Some(1260) => Failure::error("Geräterichtlinie blockiert den Start; keine Umgehung."), _ => io_error(e) })?;
    let pid = child.id();
    std::thread::spawn(move || { let _ = child.wait(); });
    Ok(json!({"started":true,"path":p.to_string_lossy(),"pid":pid,"warning":"Start angenommen; weder Sicherheit noch erfolgreiche Installation nachgewiesen."}))
}
fn bounded_text(path: &Path) -> Result<String> {
    let mut s = String::new();
    std::fs::File::open(resolved_file(path)?).map_err(io_error)?.take(MAX_TEXT + 1).read_to_string(&mut s).map_err(io_error)?;
    if s.len() as u64 > MAX_TEXT { return Err(Failure::usage("Textdatei größer als 2 MiB.")); }
    Ok(s)
}
/// Same request as the desktop app (shared in ai.rs): no proxy, no redirects, bounded answer.
fn local_models() -> Result<Vec<String>> {
    ai::installed_models().map_err(|e| Failure::error(match e.as_str() { "offline" => "Lokales Ollama nicht erreichbar.".to_string(), "status" => "Ollama meldet einen Fehler.".into(), "client" => "HTTP-Client konnte nicht erstellt werden.".into(), "read" => "Ollama-Antwort konnte nicht gelesen werden.".into(), _ => e }))
}
/// Store search results as trusted sources: Appmenu fetches them itself
/// (Flathub on Linux, WinGet on Windows); the model never supplies sources.
#[cfg(target_os = "linux")]
fn overview_sources(q: &str, n: usize, _ctx: &Context) -> Result<(Vec<ai::TrustedSource>, Vec<Value>)> {
    let hits = flatpak::catalog::search_flathub(q).map_err(Failure::error)?;
    let hits: Vec<_> = hits.into_iter().take(n).collect();
    let details: Vec<Option<flatpak::catalog::AppInfo>> = std::thread::scope(|scope| {
        let jobs: Vec<_> = hits.iter().map(|h| scope.spawn(move || flatpak::catalog::fetch_appstream(&h.id).ok())).collect();
        jobs.into_iter().map(|j| j.join().ok().flatten()).collect()
    });
    let mut trusted = Vec::new();
    let mut apps = Vec::new();
    for (i, (h, d)) in hits.iter().zip(details).enumerate() {
        let description = d.map(|d| d.description).unwrap_or_default();
        trusted.push(ai::TrustedSource { id: i as u32 + 1, title: h.name.clone(), url: format!("https://flathub.org/apps/{}", h.id), text: ai::source_text(&h.name, &h.summary, &description) });
        apps.push(h.to_json());
    }
    Ok((trusted, apps))
}
#[cfg(not(target_os = "linux"))]
fn overview_sources(q: &str, n: usize, ctx: &Context) -> Result<(Vec<ai::TrustedSource>, Vec<Value>)> {
    let found = windows_store::ops::search(q, ctx)?;
    let mut trusted = Vec::new();
    let mut apps = Vec::new();
    for item in found["items"].as_array().into_iter().flatten().take(n.min(4)) {
        let Some(id) = item["id"].as_str() else { continue };
        let Ok(d) = windows_store::ops::detail(id, ctx) else { continue };
        let s = |k: &str| d[k].as_str().unwrap_or("").to_string();
        let homepage = s("homepage");
        let url = if homepage.starts_with("https://") { homepage } else { format!("https://github.com/microsoft/winget-pkgs/tree/master/manifests/{}/{}", id.chars().next().unwrap_or('_').to_ascii_lowercase(), id.replace('.', "/")) };
        trusted.push(ai::TrustedSource { id: trusted.len() as u32 + 1, title: s("name"), url, text: ai::source_text(&s("name"), &s("summary"), &s("description")) });
        apps.push(item.clone());
    }
    Ok((trusted, apps))
}
fn ai_action(cmd: &AiAction, ctx: &Context) -> Result<Value> {
    match cmd {
        AiAction::Models => Ok(json!({"models":local_models()?})),
        AiAction::Recommend { available_ram_mb } => {
            let (models, warning) = match local_models() { Ok(m) => (m, None), Err(e) => (vec![], Some(e.message)) };
            let ram = available_ram_mb.or_else(ai::available_ram_mb);
            let mut v = ai::recommend_model(ram, &models); v["warning"] = json!(warning); v["available_ram_mb"] = json!(ram); v["ram_detected"] = json!(available_ram_mb.is_none() && ram.is_some()); Ok(v)
        }
        AiAction::Overview { question, model, sources, topic, history, history_json } => {
            let q = validate_query(question)?;
            let topic = match topic { Some(t) => validate_query(t)?, None => q };
            let history_text = match (history, history_json) {
                (Some(path), _) => Some(bounded_text(path)?),
                (None, Some(text)) if text.len() > MAX_HISTORY_JSON => return Err(Failure::usage("Ungültiger Gesprächsverlauf.")),
                (None, text) => text.clone(),
            };
            let history = match history_text {
                Some(text) => ai::parse_turns(&serde_json::from_str(&text).map_err(|e| Failure::usage(e.to_string()))?).map_err(Failure::usage)?,
                None => Vec::new(),
            };
            let (trusted, apps) = overview_sources(topic, *sources as usize, ctx)?;
            let mut v = ai::overview(q, &trusted, model.as_deref(), local_models().map_err(|e| e.message), &history);
            v["topic"] = json!(topic);
            v["follow_up"] = json!(!history.is_empty());
            v["kind"] = json!("ai-overview");
            v["query"] = json!(q);
            v["sources"] = json!(trusted.iter().zip(&apps).map(|(t, a)| { let mut a = a.clone(); a["source_id"] = json!(t.id); a["title"] = json!(t.title); a["url"] = json!(t.url); a }).collect::<Vec<_>>());
            Ok(v)
        }
        AiAction::Hardware => {
            let models = local_models().unwrap_or_default();
            let gpus = ai::detect_gpus(); let ram = ai::available_ram_mb();
            Ok(json!({"cpu_threads": std::thread::available_parallelism().map(|n| n.get()).ok(), "ram_total_mb": ai::total_ram_mb(), "ram_available_mb": ram, "gpus": gpus.iter().map(ai::Gpu::to_value).collect::<Vec<_>>(), "recommendation": ai::recommend_with_hardware(ram, &models, &gpus)}))
        }
        AiAction::Test { model } => ai::trial_model(model, &local_models()?).map_err(|e| Failure::error(if e == "model_missing" { "Modell ist nicht installiert.".to_string() } else if e == "offline" { "Lokales Ollama nicht erreichbar.".to_string() } else { e })),
        AiAction::Unload { model } => ai::unload_model(model, &local_models()?).map_err(|e| Failure::error(if e == "model_missing" { "Modell ist nicht installiert.".to_string() } else if e == "offline" { "Lokales Ollama nicht erreichbar.".to_string() } else { e })),
        AiAction::Pull { model } => {
            let size = ai::download_size_mb(model).ok_or_else(|| Failure::usage(format!(
                "Appmenu lädt nur diese Modelle: {}.",
                ai::DOWNLOADABLE.iter().map(|(m, _)| *m).collect::<Vec<_>>().join(", ")
            )))?;
            eprintln!("Lade {model} (ca. {size} MB) über das lokale Ollama …");
            let mut shown = None;
            let result = ai::pull_model(model, &ctx.cancel, |p| {
                let step = p.to_value()["percent"].as_u64().map(|v| v / 10);
                if step.is_some() && step != shown {
                    shown = step;
                    eprintln!("  {} % · {} / {} MB", p.to_value()["percent"], p.completed / 1_048_576, p.total / 1_048_576);
                }
            });
            match result {
                Ok(()) => { eprintln!("  fertig."); Ok(json!({"pulled": model, "download_mb": size})) }
                Err(e) => Err(match e.as_str() {
                    "cancelled" => Failure { code: 130, message: "Download abgebrochen; Ollama setzt beim nächsten Mal fort.".into() },
                    "offline" => Failure::error("Lokales Ollama nicht erreichbar."),
                    "stalled" => Failure::error("Ollama sendet nichts mehr; Download abgebrochen."),
                    "ended" => Failure::error("Ollama hat den Download vorzeitig beendet."),
                    "status" => Failure::error("Ollama hat einen Fehler gemeldet."),
                    _ => Failure::error(e),
                }),
            }
        }
        AiAction::Validate { response, sources } => {
            let raw = bounded_text(response)?;
            let v: Value = serde_json::from_str(&bounded_text(sources)?).map_err(|e| Failure::usage(e.to_string()))?;
            let items = v.as_array().ok_or_else(|| Failure::usage("Quellen müssen ein JSON-Array sein."))?;
            if items.len() > 16 { return Err(Failure::usage("Maximal 16 Quellen.")); }
            let mut trusted = Vec::new(); let mut ids = HashSet::new();
            for item in items {
                let id = item["id"].as_u64().and_then(|v| u32::try_from(v).ok()).ok_or_else(|| Failure::usage("Ungültige Quellen-ID."))?;
                if !ids.insert(id) { return Err(Failure::usage("Doppelte Quellen-ID.")); }
                let string = |key: &str| { item[key].as_str().map(str::to_owned).ok_or_else(|| Failure::usage(format!("Quelle ohne {key}."))) };
                let title = string("title")?; let url = string("url")?; let text = string("text")?;
                if title.chars().count() > 300 || url.chars().count() > 2000 || text.chars().count() > 30000 { return Err(Failure::usage("Quelle zu groß.")); }
                trusted.push(ai::TrustedSource { id, title, url, text });
            }
            let mut v = ai::validate_quotes(&raw, &trusted).map_err(Failure::error)?;
            v["source_origin"] = json!("user_provided_not_independently_fetched");
            v["provenance_verified"] = json!(false);
            v["warning"] = json!("Nur Textabgleich; keine unabhängige Quellen- oder Faktenprüfung.");
            Ok(v)
        }
    }
}
fn item_line(v: &Value) -> String {
    let s = |k: &str| v[k].as_str().unwrap_or("");
    let mut line = format!("{}  {}  {}", s("id"), s("ver"), s("nm")).trim_end().replace("    ", "  ");
    if !s("summary").is_empty() { line.push_str(&format!(" · {}", s("summary"))); }
    if v["verified"] == true { line.push_str(" [verifiziert]"); }
    if v.get("free").and_then(Value::as_bool) == Some(false) { line.push_str(" [proprietär]"); }
    match s("scope") { "user" => line.push_str(" [nur für mich]"), "system" => line.push_str(" [systemweit, nur lesend]"), _ => {} }
    if !s("available").is_empty() { line.push_str(&format!(" → {}", s("available"))); }
    match s("source") { "aur" => line.push_str(" [AUR]"), "scoop" => line.push_str(" [Scoop]"), "choco" => line.push_str(" [Chocolatey]"), "repo" if !s("repo").is_empty() => line.push_str(&format!(" [{}]", s("repo"))), _ => {} }
    if v["installed"] == true && !s("source").is_empty() && v["scope"].is_null() { line.push_str(" [installiert]"); }
    let also: Vec<String> = v["also"].as_array().into_iter().flatten().map(|a| match a["source"].as_str() { Some("aur") => format!("AUR {}", a["id"].as_str().unwrap_or("").trim_start_matches("aur:")), Some("repo") => a["id"].as_str().unwrap_or("").trim_start_matches("pkg:").to_string(), _ => format!("Flathub {}", a["id"].as_str().unwrap_or("")) }).collect();
    if !also.is_empty() { line.push_str(&format!("\n    auch: {}", also.join(", "))); }
    line
}
/// Linux: Flathub and the pacman repositories (optionally the AUR) in one list.
#[cfg(target_os = "linux")]
fn search_all(query: &str, aur: bool, ctx: &Context) -> Result<Value> {
    let mut items = Vec::new();
    let mut errors = Vec::new();
    match linux_store::search(query, ctx) { Ok(v) => items.extend(v["items"].as_array().cloned().unwrap_or_default()), Err(e) => errors.push(json!(e.message)) }
    ctx.check()?;
    match linux_pkg::search(query, aur, ctx) {
        Ok(v) => { items.extend(v["items"].as_array().cloned().unwrap_or_default()); errors.extend(v["errors"].as_array().cloned().unwrap_or_default()); }
        Err(e) => errors.push(json!(e.message)),
    }
    if items.is_empty() { if let Some(e) = errors.first() { return Err(Failure::error(e.as_str().unwrap_or("Suche fehlgeschlagen.").to_string())); } }
    Ok(json!({ "kind": "search-all", "items": merge::merge(&items), "errors": errors }))
}
#[cfg(target_os = "linux")]
fn detail_text(v: &Value) -> String { linux_store::detail_text(v) }
#[cfg(not(target_os = "linux"))]
fn detail_text(v: &Value) -> String { serde_json::to_string_pretty(v).unwrap_or_default() }
#[cfg(target_os = "linux")]
fn pkg_detail_text(v: &Value) -> String { linux_pkg::detail_text(v, v["showPkgbuild"] == true) }
#[cfg(not(target_os = "linux"))]
fn pkg_detail_text(v: &Value) -> String { serde_json::to_string_pretty(v).unwrap_or_default() }
/// Terminal text of an AI Overview: status, verified quotations, sources.
fn overview_text(v: &Value) -> String {
    let s = |x: &Value| x.as_str().unwrap_or("").to_string();
    let mut out = vec![format!("AI Overview · {} (experimentell)", s(&v["query"]))];
    let status = match v["ai"].as_str().unwrap_or("") {
        "ok" => format!("Modell {} · Aussagen nur mit belegender Stelle (Wortabgleich, keine inhaltliche Prüfung), Zitate wörtlich geprüft.", s(&v["model"])),
        "offline" => "Kein lokales Ollama erreichbar (http://127.0.0.1:11434). Unten die passenden Store-Treffer ohne KI.".into(),
        "no_model" => format!("Ollama läuft, aber es ist kein Modell installiert. Vorschlag: ollama pull {}", v["recommended"].as_str().unwrap_or("qwen3:1.7b")),
        "model_missing" => "Das gewählte Modell ist nicht installiert (appmenu-cli ai models).".into(),
        "no_sources" => "Keine passenden Apps gefunden.".into(),
        _ => format!("Das Modell hat keine prüfbaren Zitate geliefert. {}", s(&v["message"])).trim_end().to_string(),
    };
    out.push(status);
    let sources = v["sources"].as_array().cloned().unwrap_or_default();
    let claims = v["claims"].as_array().cloned().unwrap_or_default();
    for c in &claims {
        out.push(format!("\n  • {}\n    „{}“ — [{}] {}", s(&c["text"]), s(&c["evidence"]), c["source_id"], s(&c["title"])));
    }
    for q in v["quotes"].as_array().into_iter().flatten().filter(|q| !claims.iter().any(|c| c["evidence"] == q["quote"])) {
        out.push(format!("\n  „{}“\n  — [{}] {}", s(&q["quote"]), q["source_id"], s(&q["title"])));
    }
    if v["rejected"].as_u64().unwrap_or(0) > 0 {
        out.push(format!("\n  ({} Zitat(e) verworfen: nicht wörtlich in der Quelle.)", v["rejected"]));
    }
    if v["unsupported"].as_u64().unwrap_or(0) > 0 {
        out.push(format!("  ({} Aussage(n) verworfen: die genannte Stelle belegt sie nicht.)", v["unsupported"]));
    }
    if !sources.is_empty() {
        out.push("\nQuellen:".into());
        for src in &sources {
            out.push(format!("  [{}] {}  {}  {}", src["source_id"], s(&src["title"]), s(&src["id"]), s(&src["url"])));
        }
    }
    out.join("\n")
}
pub fn emit(v: &Value, json_mode: bool) -> Result<()> {
    let text = if json_mode { serde_json::to_string_pretty(v).map_err(|e| Failure::error(e.to_string()))? }
    else if v.get("kind").and_then(Value::as_str) == Some("flatpak-detail") { detail_text(v) }
    else if v.get("kind").and_then(Value::as_str) == Some("pkg-detail") { pkg_detail_text(v) }
    else if v.get("kind").and_then(Value::as_str) == Some("store-detail") { windows_store::detail_text(v) }
    else if v.get("kind").and_then(Value::as_str) == Some("ai-overview") { overview_text(v) }
    else if let Some(sections) = v.get("sections").and_then(Value::as_array) {
        format!("Bereiche: {}\nBeispiel: appmenu-cli browse popular", sections.iter().filter_map(Value::as_str).collect::<Vec<_>>().join(", "))
    }
    else if let Some(items) = v.get("items").and_then(Value::as_array) {
        if items.is_empty() { match v.get("kind").and_then(Value::as_str) { Some("updates") => "Alles aktuell, keine Updates verfügbar.".into(), Some("installed") => "Keine Apps installiert.".into(), _ => "Keine Pakete gefunden.".into() } }
        else { items.iter().map(item_line).collect::<Vec<_>>().join("\n") }
    }
    else if let Some(message) = v.get("message").and_then(Value::as_str) { message.into() } else if let Some(text) = v.get("text").and_then(Value::as_str) { text.into() }
    else if let Some(hash) = v.get("sha256").and_then(Value::as_str) { format!("{hash}  {}", v["path"].as_str().unwrap_or("")) }
    else if let Some(files) = v.get("files").and_then(Value::as_array) {
        let mut lines = files.iter().map(|v| format!("{}  {} Bytes  {}", v["kind"].as_str().unwrap_or(""), v["size"], v["path"].as_str().unwrap_or(""))).collect::<Vec<_>>();
        if lines.is_empty() { lines.push("Keine EXE/MSI-Dateien in diesem Ordner gefunden.".into()); }
        if let Some(w) = v.get("warnings").and_then(Value::as_array) { lines.extend(w.iter().filter_map(Value::as_str).map(|s| format!("Hinweis: {s}"))); }
        lines.join("\n")
    } else { serde_json::to_string_pretty(v).map_err(|e| Failure::error(e.to_string()))? };
    let text = if json_mode { text } else { terminal_text(&text) };
    writeln!(io::stdout().lock(), "{text}").map_err(|e| { if e.kind() == io::ErrorKind::BrokenPipe { Failure { code: 0, message: String::new() } } else { io_error(e) } })
}
pub fn menu(timeout: u64, cancel: Arc<AtomicBool>) -> Result<()> {
    if !io::stdin().is_terminal() { return Err(Failure::usage("Menü benötigt ein Terminal; für Skripte Unterbefehle verwenden.")); }
    let ctx = Context { cancel: cancel.clone(), timeout: Duration::from_secs(timeout) };
    let prompt = |label: &str| -> Result<Option<String>> { eprint!("{label} (leer = zurück): "); io::stderr().flush().map_err(io_error)?; Ok(read_input(&ctx)?.filter(|s| !s.is_empty())) };
    loop {
        ctx.check()?;
        #[cfg(target_os = "linux")]
        eprintln!("\nAppmenu · CLI · Linux-Store (Flathub)\n1 Info\n2 Store-Startseite\n3 Apps suchen\n4 App-Details und Berechtigungen\n5 Apps installieren (nur für mich)\n6 Installierte Apps\n7 Updates\n8 App starten\n9 App entfernen\n10 Dateiinformationen\n11 SHA-256\n12 Lokale KI\n13 Flathub einrichten\n14 Repo/AUR-Pakete suchen\n15 Repo/AUR-Paket installieren\n16 System aktualisieren\n17 Apps nach Tag (Kategorie)\n18 Datei starten (AppImage, Skript)\n19 App-Liste sichern\n20 App-Liste wiederherstellen\n21 Aufräumen\n0 Beenden");
        #[cfg(not(target_os = "linux"))]
        eprintln!("\nAppmenu · CLI · Windows-Store (WinGet, Scoop, Chocolatey)\n1 Info\n2 Pakete suchen\n3 Paketdetails\n4 Benutzerinstallation\n5 Dateien auflisten\n6 Dateiinformationen\n7 SHA-256\n8 Datei starten (EXE, Skript)\n9 Lokale KI\n10 Store-Startseite\n11 Installierte Apps\n12 Updates\n13 Scoop suchen\n14 Scoop installieren\n15 Chocolatey suchen\n0 Beenden");
        let choice = match prompt("Auswahl")? { Some(s) => s, None => return Ok(()) };
        #[cfg(target_os = "linux")]
        let choice = {
            let linux = match choice.as_str() {
                "2" => Some(Action::Browse { section: Some(prompt("Bereich (popular, trending, recently-updated, recently-added, Game, Graphics, …), leer = popular")?.unwrap_or_else(|| "popular".into())) }),
                "3" => match prompt("Suchbegriff (Flathub, Repos und AUR zusammen; mit + am Ende auch im AUR)")? { Some(q) => { let aur = q.ends_with('+'); Some(Action::Search { query: q.trim_end_matches('+').trim().to_string(), all: true, aur }) } None => continue },
                "4" => match prompt("Flathub-App-ID, z. B. org.kde.krita")? { Some(id) => Some(Action::Detail { id }), None => continue },
                "5" => match prompt("App-IDs, durch Leerzeichen getrennt")? { Some(s) => Some(Action::Install(Install { ids: s.split_whitespace().map(str::to_owned).collect(), dry_run: false, yes: false })), None => continue },
                "6" => Some(Action::List),
                "7" => Some(Action::Updates),
                "8" => match prompt("App-ID")? { Some(id) => Some(Action::Launch { id }), None => continue },
                "9" => match prompt("App-ID")? { Some(id) => Some(Action::Remove { id, yes: false }), None => continue },
                "13" => Some(Action::Setup { yes: false }),
                "14" => match prompt("Suchbegriff (mit + am Ende auch im AUR, z. B. spotify+)")? { Some(q) => { let aur = q.ends_with('+'); Some(Action::Pkg { command: PkgAction::Search { query: q.trim_end_matches('+').trim().to_string(), aur } }) } None => continue },
                "15" => match prompt("Paketname (AUR: aur:name)")? { Some(n) => { let aur = n.starts_with("aur:"); Some(Action::Pkg { command: PkgAction::Install { names: vec![n.trim_start_matches("aur:").to_string()], aur, dry_run: false, yes: false } }) } None => continue },
                "16" => Some(Action::Pkg { command: PkgAction::Upgrade { yes: false } }),
                "19" => match prompt("Neue Datei, z. B. appmenu-apps.json")? { Some(s) => Some(Action::Backup { path: s.into(), force: false }), None => continue },
                "20" => match prompt("Gesicherte App-Liste, ohne Anführungszeichen")? { Some(s) => Some(Action::Restore { path: s.into(), packages: true, dry_run: false, yes: false }), None => continue },
                "21" => Some(Action::Cleanup { packages: true, dry_run: false, yes: false }),
                "18" => match prompt("Datei (AppImage, Skript, .run), ohne Anführungszeichen")? { Some(s) => Some(Action::Start { path: s.into(), yes: false }), None => continue },
                "17" => match prompt("Tag, z. B. Graphics, Graphics/2DGraphics, group:kde-applications, keyword:music, cat:Graphics (Repo-Pakete)")? {
                    Some(t) => Some(if let Some(g) = t.strip_prefix("group:") { Action::Pkg { command: PkgAction::Group { name: g.into() } } } else if let Some(k) = t.strip_prefix("keyword:") { Action::Pkg { command: PkgAction::Keyword { word: k.into() } } } else if let Some(c) = t.strip_prefix("cat:") { Action::Pkg { command: PkgAction::Category { name: c.into(), aur: false } } } else { Action::Tag { tag: t, page: 1 } }),
                    None => continue,
                },
                _ => None,
            };
            if let Some(action) = linux {
                match execute(&Cli { json: false, timeout, command: Some(action) }, cancel.clone()).and_then(|v| emit(&v, false)) {
                    Ok(()) => {}
                    // A declined confirmation (also code 130) returns to the menu; only Ctrl+C ends it.
                    Err(e) if e.code == 130 && cancel.load(Ordering::Acquire) => return Err(e),
                    Err(e) => eprintln!("Fehler: {}", terminal_text(&e.message)),
                }
                continue;
            }
            match choice.as_str() { "10" => "6".to_string(), "11" => "7".to_string(), "12" => "9".to_string(), "0" | "q" | "1" => choice, _ => "x".to_string() }
        };
        let action = match choice.as_str() {
            "0" | "q" => return Ok(()),
            "1" => Action::Info,
            "2" => match prompt("Suchbegriff")? { Some(query) => Action::Search { query, all: false, aur: false }, None => continue },
            "3" => match prompt("Exakte Paket-ID")? { Some(id) => Action::Detail { id }, None => continue },
            "4" => match prompt("Exakte IDs, durch Leerzeichen getrennt")? { Some(s) => Action::Install(Install { ids: s.split_whitespace().map(str::to_owned).collect(), dry_run: false, yes: false }), None => continue },
            "5" => Action::Scan { dir: prompt("Ordner, leer = Downloads/Desktop")?.map(PathBuf::from), limit: 60 },
            "6" => match prompt("Dateipfad, ohne Anführungszeichen")? { Some(s) => Action::FileInfo { path: s.into() }, None => continue },
            "7" => match prompt("Dateipfad, ohne Anführungszeichen")? { Some(s) => Action::Hash { path: s.into() }, None => continue },
            "8" => match prompt("Datei zum Starten (AppImage, Skript, EXE), ohne Anführungszeichen")? { Some(s) => Action::Start { path: s.into(), yes: false }, None => continue },
            "9" => {
                eprintln!("1 Installierte Ollama-Modelle\n2 Modellvorschlag (freier RAM wird ermittelt)\n3 Zitate prüfen\n4 AI Overview (Frage zu Apps)\n5 Hardware prüfen\n6 Modell testen");
                let command = match prompt("KI-Auswahl")?.as_deref() {
                    Some("1") => AiAction::Models,
                    Some("2") => AiAction::Recommend { available_ram_mb: None },
                    Some("4") => match prompt("Frage, z. B. Bildbearbeitung für Fotos")? { Some(question) => AiAction::Overview { question, model: None, sources: 5, topic: None, history: None, history_json: None }, None => continue },
                    Some("5") => AiAction::Hardware,
                    Some("6") => match prompt("Installiertes Modell, z. B. qwen3:1.7b")? { Some(model) => AiAction::Test { model }, None => continue },
                    Some("3") => {
                        let response = match prompt("Antwort-JSON-Pfad")? { Some(s) => s.into(), None => continue };
                        let sources = match prompt("Quellen-JSON-Pfad")? { Some(s) => s.into(), None => continue };
                        AiAction::Validate { response, sources }
                    }
                    _ => continue,
                };
                Action::Ai { command }
            }
            "10" => Action::Browse { section: Some(prompt("Bereich (popular, browser, development, games, graphics, …), leer = popular")?.unwrap_or_else(|| "popular".into())) },
            "11" => Action::List,
            "12" => Action::Updates,
            "13" => match prompt("Suchbegriff")? { Some(query) => Action::Scoop { command: ScoopAction::Search { query } }, None => continue },
            "14" => match prompt("Scoop-Pakete (name oder bucket/name)")? { Some(s) => Action::Scoop { command: ScoopAction::Install { names: s.split_whitespace().map(str::to_owned).collect(), dry_run: false, yes: false } }, None => continue },
            "15" => match prompt("Suchbegriff")? { Some(query) => Action::Choco { command: ChocoAction::Search { query } }, None => continue },
            _ => { eprintln!("Bitte eine angezeigte Nummer wählen."); continue; }
        };
        match execute(&Cli { json: false, timeout, command: Some(action) }, cancel.clone()).and_then(|v| emit(&v, false)) {
            Ok(()) => {}
            Err(e) if e.code == 130 && cancel.load(Ordering::Acquire) => return Err(e),
            Err(e) => eprintln!("Fehler: {}", terminal_text(&e.message)),
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exit_codes_follow_the_help_text() {
        let f = |code, m: &str| Failure { code, message: m.into() };
        assert_eq!(exit_code(&f(1, "Zeitlimit überschritten."), false), 124);
        assert_eq!(exit_code(&f(1, "Abgebrochen."), true), 130);
        assert_eq!(exit_code(&f(1, "kaputt"), false), 1);
        assert_eq!(exit_code(&f(2, "Aufruf"), true), 2);
        assert!(reported_failure(&json!({"ok": false})));
        assert!(reported_failure(&json!({"results": [{"ok": true}, {"ok": false}]})));
        assert!(!reported_failure(&json!({"results": [{"ok": true}], "items": []})));
    }
    #[cfg(target_os = "linux")]
    #[test]
    fn a_cancelled_program_is_stopped() {
        let _serial = lines::PROGRAM_TESTS.lock().unwrap_or_else(|e| e.into_inner());
        let started = Instant::now();
        let t = std::thread::spawn(|| flatpak::runner::run_program(Path::new("/bin/sleep"), &["5".into()], Duration::from_secs(30), 100));
        std::thread::sleep(Duration::from_millis(300));
        lines::CANCEL.store(true, Ordering::Release);
        let r = t.join().unwrap();
        lines::CANCEL.store(false, Ordering::Release);
        assert_eq!(r.err().as_deref(), Some("Abgebrochen."));
        assert!(started.elapsed() < Duration::from_secs(3));
    }
    #[cfg(unix)]
    fn ctx(secs: u64) -> Context { Context { cancel: Arc::new(AtomicBool::new(false)), timeout: Duration::from_secs(secs) } }
    #[test]
    fn installs_are_not_cut_off_by_the_query_timeout() {
        assert_eq!(time_limit(Duration::from_secs(120), false), Duration::from_secs(120));
        assert_eq!(time_limit(Duration::from_secs(120), true), Duration::from_secs(1800));
        assert_eq!(time_limit(Duration::from_secs(7200), true), Duration::from_secs(7200));
    }
    #[cfg(unix)]
    #[test]
    fn visible_runs_outlive_the_timeout_and_may_print_more_than_the_capture_limit() {
        let mut slow = Command::new("sh");
        slow.args(["-c", "sleep 2"]);
        assert_eq!(run_command(&mut slow, &ctx(1), false).err().map(|e| e.code), Some(124));
        assert!(run_command(&mut slow, &ctx(1), true).is_ok_and(|r| r.status.success()));
        let mut loud = Command::new("sh");
        loud.args(["-c", "head -c 3000000 /dev/zero"]);
        assert!(run_command(&mut loud, &ctx(30), false).is_err());
        let r = run_command(&mut loud, &ctx(30), true).expect("progress run");
        assert!(r.status.success() && r.stdout.len() <= MAX_CAPTURE);
    }
}
