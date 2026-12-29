//! Appmenu: the app, written in pure Rust with iced, without a WebView.
//! All store functions use the same backend as the CLI.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod backend;
mod blur;
mod config;
mod i18n;
mod icons;
mod model;
mod run;
mod selfcheck;
mod theme;
mod view;

use backend::{args, call, call_all, overview_args};
use config::Config;
use i18n::{t, tf, Lang};
use iced::animation::{Animation, Easing};
use iced::time::{Duration, Instant};
use iced::widget::{image, operation};
use iced::{keyboard, system, window, Size, Subscription, Task, Theme};
use model::{AppItem, Source};
use serde_json::Value;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use theme::{Appearance, Pal, Surface};

pub const LINUX: bool = cfg!(target_os = "linux");
pub const SECTIONS: [&str; 14] = [
    "popular",
    "trending",
    "recently-updated",
    "recently-added",
    "AudioVideo",
    "Development",
    "Education",
    "Game",
    "Graphics",
    "Network",
    "Office",
    "Science",
    "System",
    "Utility",
];
/// Store sections on Windows (WinGet tags, see `appmenu-cli browse`).
pub const WIN_SECTIONS: [&str; 11] = [
    "popular",
    "browser",
    "development",
    "games",
    "graphics",
    "video",
    "music",
    "office",
    "communication",
    "security",
    "utilities",
];

/// Store sections of this platform.
pub fn sections() -> &'static [&'static str] {
    if LINUX {
        &SECTIONS
    } else {
        &WIN_SECTIONS
    }
}

/// Source of browse, tag and search rows that do not name one.
pub fn default_source() -> Source {
    if LINUX {
        Source::Flathub
    } else {
        Source::Winget
    }
}

pub const SEARCH_ID: &str = "store-search";
pub const MAIN_ID: &str = "main-scroll";
pub const DOCK_ID: &str = "dock-scroll";
pub const TABS_ID: &str = "tabs-scroll";

/// Dock entries in display order: nav key, icon, catalog key. Shared by the
/// view and the keyboard (Tab/Shift+Tab, Enter), so both always agree.
pub const DOCK: [(&str, &str, &str); 11] = [
    ("store", "store", "nav.store"),
    ("search", "search", "nav.search"),
    ("installed", "box", "nav.installed"),
    ("updates", "up", "nav.updates"),
    ("ai", "spark", "nav.ai"),
    ("run", "play", "run.nav"),
    ("home", "home", "nav.home"),
    ("fav", "star", "nav.favorites"),
    ("all", "grid", "nav.all"),
    ("settings", "sl", "nav.settings"),
    ("keys", "kb", "nav.shortcuts"),
];

/// What activating a dock entry does.
pub fn dock_message(key: &str) -> Message {
    match key {
        "search" => Message::OpenSearch,
        "installed" => Message::Nav(Page::Installed),
        "updates" => Message::Nav(Page::Updates),
        "ai" => Message::Nav(Page::Ai),
        "run" => Message::Nav(Page::Run),
        "home" => Message::Nav(Page::Home),
        "fav" => Message::Nav(Page::Favorites),
        "all" => Message::Nav(Page::All),
        "settings" => Message::Nav(Page::Settings),
        "keys" => Message::ShowKeys,
        _ => Message::Nav(Page::Store),
    }
}

/// Next dock entry for Tab (forward) or Shift+Tab, wrapping around.
pub fn dock_step(current: Option<usize>, back: bool) -> usize {
    let n = DOCK.len();
    match (current, back) {
        (None, false) => 0,
        (None, true) => n - 1,
        (Some(i), false) => (i + 1) % n,
        (Some(i), true) => (i + n - 1) % n,
    }
}
pub const LIMIT: usize = 5;

/// The freedesktop main categories shared by Flathub, the repos and the AUR.
#[cfg(target_os = "linux")]
pub fn is_main_category(name: &str) -> bool {
    appmenu_cli::categories::is_main(name)
}
#[cfg(not(target_os = "linux"))]
pub fn is_main_category(_: &str) -> bool {
    false
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TagKind {
    Flathub,
    Group,
    Keyword,
}

/// Tabs of the settings page.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SettingsTab {
    #[default]
    Design,
    Layout,
    System,
    Language,
}

impl SettingsTab {
    pub const ALL: [SettingsTab; 4] = [
        SettingsTab::Design,
        SettingsTab::Layout,
        SettingsTab::System,
        SettingsTab::Language,
    ];

    pub fn key(self) -> &'static str {
        match self {
            SettingsTab::Design => "set.tab.design",
            SettingsTab::Layout => "set.tab.layout",
            SettingsTab::System => "set.tab.system",
            SettingsTab::Language => "set.language",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Page {
    Store,
    App(Box<AppItem>),
    Tag(TagKind, String),
    Installed,
    Updates,
    Ai,
    Run,
    Home,
    All,
    Favorites,
    Category(&'static str),
    /// What Appmenu may do here and the rules it always follows.
    Rights,
    Settings,
}

impl PartialEq for AppItem {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

impl Page {
    /// Sidebar entry that is highlighted for this page.
    pub fn nav_key(&self) -> &'static str {
        match self {
            Page::Store | Page::App(_) | Page::Tag(..) => "store",
            Page::Installed => "installed",
            Page::Updates => "updates",
            Page::Ai => "ai",
            Page::Run => "run",
            Page::Home => "home",
            Page::All => "all",
            Page::Favorites => "fav",
            Page::Category("inst") => "cat:inst",
            Page::Category("dat") => "cat:dat",
            Page::Category("pruef") => "cat:pruef",
            Page::Category(_) | Page::Rights => "cat:sys",
            Page::Settings => "settings",
        }
    }
}

/// Flathub is added for the user account automatically, as in the desktop app.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FlathubSetup {
    Idle,
    Busy,
    Failed(String),
}

#[derive(Debug, Clone)]
pub enum Modal {
    Install(Vec<AppItem>),
    Update(Vec<AppItem>),
    Remove(AppItem),
    Job {
        title: String,
        done: Option<Result<String, String>>,
    },
    Keys,
    /// Pending system updates: a single repo install would be a partial upgrade.
    Partial,
    /// Building an AUR package: confirm having read the PKGBUILD first.
    Aur {
        item: AppItem,
        ok: bool,
    },
}

#[derive(Debug, Clone)]
pub enum Message {
    Nav(Page),
    Back,
    Section(String),
    Query(String),
    Submit,
    Src(Option<Source>),
    Browse(String, Result<Value, String>),
    Searched(String, Vec<Result<Value, String>>),
    Icon(String, Option<Vec<u8>>),
    Open(Box<AppItem>),
    Detail(String, Result<Value, String>),
    TogglePkgbuild,
    AurConfirmToggle,
    InstallConfirmToggle,
    SysInfo(Result<Value, String>),
    PkgTools(Result<Value, String>),
    FlathubSetup,
    FlathubSetupDone(Result<Value, String>),
    InstallFlatpak,
    JobEvent(backend::JobEvent),
    /// Open the bundled appmenu-cli in a terminal (Linux).
    OpenCli,
    /// Text of the filter on the Installed page.
    InstFilter(String),
    /// Installed page (Linux): save the app list, restore one, clean up.
    AppsBackup,
    AppsBackupTo(Option<std::path::PathBuf>),
    AppsBackedUp(Result<Value, String>),
    AppsRestore,
    AppsRestoreFrom(Option<std::path::PathBuf>),
    AppsCleanup,
    /// Close the finished install job and start the app.
    JobLaunch,
    InstallInfo(String, Result<Value, String>),
    /// Close the AUR dialog and show the PKGBUILD on the detail page.
    AurShowPkgbuild,
    /// An https link from the detail data, opened in the browser.
    OpenLink(String),
    LinkOpened(Result<(), String>),
    OpenTag(TagKind, String),
    /// Request number, append, result. Answers to an older request are dropped.
    TagLoaded(u64, bool, Result<Value, String>),
    /// Repo (and AUR) packages for a shared main category.
    TagPkgs(String, Result<Value, String>),
    TagMore,
    Toggle(String),
    AskInstall(Vec<AppItem>),
    InstallSelected,
    AskRemove(AppItem),
    AskUpdate(Vec<AppItem>),
    Confirm,
    CloseModal,
    JobDone(Result<Value, String>),
    Launch(AppItem),
    Launched(String, Result<Value, String>),
    Terminal(AppItem),
    /// Package to install (repo or AUR), whether the system has pending updates;
    /// an error when that could not be checked.
    PkgChecked(AppItem, Result<bool, String>),
    SystemUpdate,
    Installed(Vec<Result<Value, String>>),
    Updates(Vec<Result<Value, String>>),
    Ai(Vec<Result<Value, String>>),
    AiQuery(String),
    AiAsk,
    AiNewChat,
    AiDone(u64, Result<Value, String>),
    AiOpen(u64),
    AiCancel,
    AiUnload(String),
    AiUnloaded(String, Result<Value, String>),
    /// Shows (or hides, with `None`) the question before a model download.
    AiPullAsk(Option<String>),
    AiPull(String),
    AiPullEvent(backend::PullEvent),
    AiPullCancel,
    /// "Check my hardware": CPU, RAM, graphics, and the recommendation they give.
    AiHardware,
    AiHardwareDone(Result<Value, String>),
    /// Short trial answer of an installed model.
    AiTest(String),
    AiTestDone(String, Result<Value, String>),
    RunScan,
    RunScanned(Vec<(std::path::PathBuf, appmenu_cli::launcher::Kind)>),
    RunPick,
    RunPicked(Option<std::path::PathBuf>),
    RunOpen(std::path::PathBuf),
    RunInspected(Box<Result<appmenu_cli::launcher::Info, String>>),
    RunConfirm(bool),
    RunTrust(bool),
    RunStart,
    RunStarted(String, Result<(String, bool), String>),
    RunClose,
    RunUntrust(String),
    SetSurface(Surface),
    SetAppearance(Appearance),
    SetAccent(String),
    SetLang(Lang),
    SetAur(bool),
    SetChoco(bool),
    SetMotion(bool),
    SetBlur(bool),
    SettingsTab(SettingsTab),
    SetNav(config::Nav),
    /// Layout tab: density preset, one number, corner preset, an on/off area.
    SetDensity(&'static str),
    SetNumber(&'static str, u16),
    SetCorners(&'static str),
    SetArea(&'static str, bool),
    /// Slider released: write the settings once instead of on every step.
    SaveConfig,
    /// Typing in the own accent colour field (#rrggbb).
    AccentHex(String),
    LayoutExport,
    LayoutExported(Result<Option<std::path::PathBuf>, String>),
    LayoutImport,
    LayoutImported(Option<Result<Value, ()>>),
    LayoutReset,
    OpenSearch,
    ToggleLight,
    SystemMode(iced::theme::Mode),
    Frame(Instant),
    Resized(Size),
    /// Plain mouse wheel over the dock: scroll it sideways.
    DockWheel(f32),
    /// Same for the tab bar (Nav::Bar / Nav::Bottom).
    TabWheel(f32),
    Key(keyboard::Key, keyboard::Modifiers),
    /// Tab after checking the search field: (Shift held, search field focused).
    TabKey(bool, bool),
    /// Tab in the store search: the text goes to the AI Overview as a new conversation.
    AskAiFromSearch,
    ShowKeys,
}

#[derive(Default)]
pub struct StoreState {
    pub section: String,
    pub browse: HashMap<String, Vec<AppItem>>,
    pub loading: bool,
    pub query: String,
    pub results: Option<(String, Vec<AppItem>)>,
    /// Search results with the same app from several sources merged (filter "All").
    pub merged: Vec<AppItem>,
    pub searching: bool,
    /// The query whose results are awaited; answers to older searches are dropped.
    pub pending: Option<String>,
    pub src: Option<Source>,
    pub selected: Vec<AppItem>,
    pub error: Option<String>,
}

#[derive(Default)]
pub struct TagState {
    pub items: Vec<AppItem>,
    /// Repo/AUR packages of a shared main category (Linux).
    pub pkgs: Vec<AppItem>,
    /// Where the repo packages came from: `appstream` or `groups`.
    pub via: String,
    pub page: u32,
    pub pages: u32,
    pub loading: bool,
    pub error: Option<String>,
}

#[derive(Default)]
pub struct Lists {
    pub apps: Vec<AppItem>,
    pub pkgs: Vec<AppItem>,
    pub loaded: bool,
    pub loading: bool,
    pub error: Option<String>,
    /// Problems of optional sources (e.g. Scoop not installed).
    pub notes: Vec<String>,
}

pub struct State {
    pub cfg: Config,
    /// KDE glass: which KWin blur effect is active and whether it covers Appmenu.
    pub blur: blur::Blur,
    pub system_dark: bool,
    pub page: Page,
    history: Vec<Page>,
    pub now: Instant,
    pub page_anim: Animation<bool>,
    pub nav_anim: HashMap<&'static str, Animation<bool>>,
    pub toast: Option<String>,
    pub toast_anim: Animation<bool>,
    toast_until: Instant,
    pub modal: Option<Modal>,
    pub modal_anim: Animation<bool>,
    pub store: StoreState,
    pub detail: Option<Result<Value, String>>,
    /// The PKGBUILD text in an AUR detail view is shown.
    pub pkgbuild_open: bool,
    /// Install dialog: permission and license data per Flathub app (None while loading).
    pub install_info: HashMap<String, Option<Result<Value, String>>>,
    /// Install dialog: "I have checked the permissions and licenses."
    pub install_ok: bool,
    /// The one Flathub app the running install job is for: offered to open when it is done.
    pub job_launch: Option<AppItem>,
    /// Live output of the running job (last lines only).
    pub job_log: Vec<String>,
    /// `appmenu-cli info`: Flatpak/Flathub, root (Linux), elevation (Windows).
    pub sys: Option<Value>,
    /// `appmenu-cli pkg status`: pacman, pkexec, AUR helper (Linux).
    pub pkg_tools: Option<Value>,
    /// Automatic Flathub setup for the user account.
    pub flathub_setup: FlathubSetup,
    pub tag: TagState,
    /// Counts tag requests so a late answer for another tag or page is ignored.
    pub tag_req: u64,
    pub installed: Lists,
    pub inst_filter: String,
    pub updates: Lists,
    pub ai: Option<Vec<Result<Value, String>>>,
    pub ai_q: String,
    pub ai_busy: bool,
    pub ai_res: Option<Result<Value, String>>,
    /// Earlier rounds of the conversation (question, checked answer); only in memory.
    pub ai_turns: Vec<(String, Value)>,
    /// Question of the answer on screen (or the one running).
    pub ai_last_q: String,
    ai_seq: u64,
    /// Model whose download question is open.
    pub ai_pull_ask: Option<String>,
    /// The running download: model, latest progress, cancel flag.
    pub ai_pull: Option<(String, Value, Arc<AtomicBool>)>,
    /// Result of "Check my hardware"; `ai_hw_busy` while it runs.
    pub ai_hw: Option<Result<Value, String>>,
    pub ai_hw_busy: bool,
    /// Trial answer: model and, once done, its result (`None` while running).
    pub ai_test: Option<(String, Option<Result<Value, String>>)>,
    pub run_files: Option<Vec<(std::path::PathBuf, appmenu_cli::launcher::Kind)>>,
    pub run_busy: bool,
    pub run_info: Option<Result<appmenu_cli::launcher::Info, String>>,
    pub run_ok: bool,
    pub run_trust: bool,
    /// Last start: file name and the backend message or error.
    pub run_last: Option<(String, Result<String, String>)>,
    pub settings_tab: SettingsTab,
    pub icons: HashMap<String, Option<image::Handle>>,
    /// Screenshot URLs of the open detail page (their images live in `icons`).
    pub shots: Vec<String>,
    pub width: f32,
    pub user: String,
    /// Dock entry selected with the keyboard (iced buttons take no focus).
    pub dock_focus: Option<usize>,
    /// Content of the own-accent field while it is edited.
    pub accent_draft: String,
}

fn hostname() -> String {
    std::fs::read_to_string("/etc/hostname")
        .ok()
        .or_else(|| std::env::var("COMPUTERNAME").ok())
        .map(|s| s.trim().to_string())
        .unwrap_or_else(|| "PC".into())
}

impl State {
    fn boot() -> (Self, Task<Message>) {
        let cfg = Config::load();
        let now = Instant::now();
        let mut nav_anim = HashMap::new();
        nav_anim.insert("store", Animation::new(true));
        let user = std::env::var("USER")
            .or_else(|_| std::env::var("USERNAME"))
            .unwrap_or_else(|_| "user".into());
        let mut s = Self {
            cfg,
            blur: blur::detect(),
            system_dark: true,
            page: Page::Store,
            history: Vec::new(),
            now,
            page_anim: Animation::new(true),
            nav_anim,
            toast: None,
            toast_anim: Animation::new(false),
            toast_until: now,
            modal: None,
            modal_anim: Animation::new(false),
            store: StoreState {
                section: "popular".into(),
                ..Default::default()
            },
            detail: None,
            pkgbuild_open: false,
            install_info: HashMap::new(),
            install_ok: false,
            job_launch: None,
            job_log: Vec::new(),
            sys: None,
            pkg_tools: None,
            flathub_setup: FlathubSetup::Idle,
            tag: TagState::default(),
            tag_req: 0,
            installed: Lists::default(),
            inst_filter: String::new(),
            updates: Lists::default(),
            ai: None,
            ai_q: String::new(),
            ai_busy: false,
            ai_res: None,
            ai_turns: Vec::new(),
            ai_last_q: String::new(),
            ai_seq: 0,
            ai_pull_ask: None,
            ai_pull: None,
            ai_hw: None,
            ai_hw_busy: false,
            ai_test: None,
            run_files: None,
            run_busy: false,
            run_info: None,
            run_ok: false,
            run_trust: false,
            run_last: None,
            settings_tab: SettingsTab::default(),
            icons: HashMap::new(),
            shots: Vec::new(),
            width: 1190.0,
            user: format!("{user} @ {}", hostname()),
            dock_focus: None,
            accent_draft: String::new(),
        };
        s.accent_draft = s.cfg.accent_color.clone();
        let first = s.load_section("popular".into());
        let mut tasks = vec![
            first,
            system::theme().map(Message::SystemMode),
            Task::perform(call(args(&["info"])), Message::SysInfo),
        ];
        if LINUX {
            tasks.push(Task::perform(
                call(args(&["pkg", "status"])),
                Message::PkgTools,
            ));
        }
        (s, Task::batch(tasks))
    }

    pub fn light(&self) -> bool {
        match self.cfg.appearance {
            Appearance::Light => true,
            Appearance::Dark => false,
            Appearance::System => !self.system_dark,
        }
    }

    pub fn pal(&self) -> Pal {
        let p = self.pal_for(self.cfg.surface);
        match self.blur {
            blur::Blur::Effect { radius, .. } if self.see_through() => p.see_through(radius),
            _ => p,
        }
    }

    /// The window was opened see-through and the user wants KDE glass.
    pub fn see_through(&self) -> bool {
        CLEAR_WINDOW.load(Ordering::Relaxed) && self.cfg.blur
    }

    /// Palette of a theme with this window's accent, corners and opacity
    /// (also used for the theme previews in the settings).
    pub fn pal_for(&self, surface: Surface) -> Pal {
        let p = Pal::new(surface, self.light(), &self.cfg.accent);
        let p = if self.cfg.accent == "custom" {
            p.with_accent(theme::hex(&self.cfg.accent_color))
        } else {
            p
        };
        p.shaped(&self.cfg.look)
    }

    pub fn tr(&self, key: &str) -> String {
        t(self.cfg.lang, key)
    }

    pub fn trf(&self, key: &str, vars: &[(&str, &str)]) -> String {
        tf(self.cfg.lang, key, vars)
    }

    fn anim(&self, a: Animation<bool>) -> Animation<bool> {
        if self.cfg.motion {
            a
        } else {
            a.duration(Duration::from_millis(1))
        }
    }

    fn toast(&mut self, msg: impl Into<String>) {
        self.now = Instant::now();
        self.toast = Some(i18n::backend(self.cfg.lang, &msg.into()));
        self.toast_anim = self
            .anim(
                Animation::new(false)
                    .duration(Duration::from_millis(250))
                    .easing(Easing::EaseOut),
            )
            .go(true, self.now);
        self.toast_until = self.now + Duration::from_millis(3600);
    }

    fn open_modal(&mut self, m: Modal) {
        self.now = Instant::now();
        if self.modal.is_none() {
            self.modal_anim = self
                .anim(
                    Animation::new(false)
                        .duration(Duration::from_millis(200))
                        .easing(Easing::EaseOut),
                )
                .go(true, self.now);
        }
        self.modal = Some(m);
    }

    fn go(&mut self, page: Page, remember: bool) -> Task<Message> {
        self.now = Instant::now();
        let old = self.page.nav_key();
        if remember && page != self.page {
            self.history
                .push(std::mem::replace(&mut self.page, page.clone()));
            if self.history.len() > 30 {
                self.history.remove(0);
            }
        } else {
            self.page = page.clone();
        }
        let new = self.page.nav_key();
        if old != new {
            let fresh = |on: bool| {
                Animation::new(!on)
                    .duration(Duration::from_millis(180))
                    .easing(Easing::EaseOut)
            };
            let a = self.anim(fresh(false)).go(false, self.now);
            self.nav_anim.insert(old, a);
            let b = self.anim(fresh(true)).go(true, self.now);
            self.nav_anim.insert(new, b);
        }
        // .fade{animation:f .2s} from{opacity:0;transform:translateY(6px)}
        self.page_anim = self
            .anim(
                Animation::new(false)
                    .duration(Duration::from_millis(220))
                    .easing(Easing::EaseOut),
            )
            .go(true, self.now);
        let scroll = operation::snap_to(MAIN_ID, operation::RelativeOffset::START);
        let load = match &page {
            Page::Installed if !self.installed.loading => self.load_installed(),
            Page::Updates if !self.updates.loading => self.load_updates(),
            Page::Ai => self.load_ai(),
            Page::Run if self.run_files.is_none() => self.update(Message::RunScan),
            _ => Task::none(),
        };
        Task::batch([scroll, load])
    }

    fn sys_flag(&self, path: &[&str]) -> Option<bool> {
        let mut v = self.sys.as_ref()?;
        for k in path {
            v = v.get(*k)?;
        }
        v.as_bool()
    }

    /// Started as root (Linux): installing is blocked.
    pub fn is_root(&self) -> bool {
        self.sys_flag(&["root"]) == Some(true)
    }

    /// Flatpak works, but Flathub is not set up for the user yet.
    pub fn flathub_missing(&self) -> bool {
        LINUX
            && !self.is_root()
            && self.sys_flag(&["flatpak", "flatpak"]) == Some(true)
            && self.sys_flag(&["flatpak", "flathub"]) == Some(false)
    }

    /// Flatpak itself is missing (Linux).
    pub fn flatpak_missing(&self) -> bool {
        LINUX && self.sys_flag(&["flatpak", "flatpak"]) == Some(false)
    }

    /// Windows: Appmenu runs elevated (installs may land in the admin profile).
    pub fn elevated(&self) -> bool {
        !LINUX
            && self
                .sys
                .as_ref()
                .and_then(|v| v.get("elevation"))
                .and_then(Value::as_str)
                == Some("elevated")
    }

    /// Install dialog with Flathub apps: their data is loaded and the box is ticked.
    pub fn install_needs_check(&self) -> bool {
        !self.install_info.is_empty()
    }

    pub fn install_ready(&self) -> bool {
        !self.install_needs_check()
            || (self.install_ok && self.install_info.values().all(Option::is_some))
    }

    /// Loads the Flathub screenshots of a detail answer (at most 8, https from dl.flathub.org).
    fn shot_tasks(&mut self, r: &Result<Value, String>) -> Task<Message> {
        let urls: Vec<String> = r
            .as_ref()
            .ok()
            .and_then(|v| v.get("screenshots"))
            .and_then(Value::as_array)
            .map(|l| {
                l.iter()
                    .filter_map(Value::as_str)
                    .filter(|u| u.starts_with("https://dl.flathub.org/"))
                    .take(8)
                    .map(str::to_string)
                    .collect()
            })
            .unwrap_or_default();
        let mut tasks = Vec::new();
        for url in urls {
            if self.shots.contains(&url) {
                continue;
            }
            self.shots.push(url.clone());
            self.icons.insert(url.clone(), None);
            let key = url.clone();
            tasks.push(Task::perform(backend::screenshot(url), move |r| {
                Message::Icon(key.clone(), r.ok())
            }));
        }
        Task::batch(tasks)
    }

    fn icon_tasks<'a>(&mut self, items: impl IntoIterator<Item = &'a AppItem>) -> Task<Message> {
        let mut tasks = Vec::new();
        for url in items.into_iter().filter_map(|a| a.icon.clone()) {
            if self.icons.contains_key(&url) {
                continue;
            }
            self.icons.insert(url.clone(), None);
            let key = url.clone();
            tasks.push(Task::perform(backend::icon(url), move |r| {
                Message::Icon(key.clone(), r.ok())
            }));
        }
        Task::batch(tasks)
    }

    fn load_section(&mut self, section: String) -> Task<Message> {
        self.store.section = section.clone();
        self.store.error = None;
        if self.store.browse.contains_key(&section) {
            return Task::none();
        }
        self.store.loading = true;
        let s2 = section.clone();
        Task::perform(call(args(&["browse", &section])), move |r| {
            Message::Browse(s2.clone(), r)
        })
    }

    /// The same query for every source of this platform: Flatpak + pacman on
    /// Linux; WinGet + Scoop (+ Chocolatey when enabled) on Windows.
    fn per_source(&self, verb: &str) -> Vec<Vec<String>> {
        if LINUX {
            return vec![args(&[verb]), args(&["pkg", verb])];
        }
        let mut cmds = vec![args(&[verb]), args(&["scoop", verb])];
        if self.cfg.choco {
            cmds.push(args(&["choco", verb]));
        }
        cmds
    }

    fn load_installed(&mut self) -> Task<Message> {
        self.installed.loading = true;
        Task::perform(call_all(self.per_source("list")), Message::Installed)
    }

    fn load_updates(&mut self) -> Task<Message> {
        self.updates.loading = true;
        Task::perform(call_all(self.per_source("updates")), Message::Updates)
    }

    fn load_ai(&mut self) -> Task<Message> {
        Task::perform(
            call_all(vec![args(&["ai", "models"]), args(&["ai", "recommend"])]),
            Message::Ai,
        )
    }

    fn detail_args(a: &AppItem) -> Vec<String> {
        match a.source {
            Source::Repo => {
                let full = a.id.strip_prefix("pkg:").unwrap_or(&a.name);
                args(&["pkg", "detail", full])
            }
            Source::Aur => args(&["pkg", "detail", &a.name, "--aur"]),
            Source::Scoop => args(&["scoop", "detail", scoop_spec(a)]),
            Source::Choco => args(&["choco", "detail", &a.name]),
            Source::Flathub | Source::Winget => args(&["detail", &a.id]),
        }
    }

    fn update(&mut self, msg: Message) -> Task<Message> {
        match msg {
            Message::Nav(p) => return self.go(p, true),
            Message::Back => {
                if self.modal.is_some() {
                    self.modal = None;
                } else if let Some(p) = self.history.pop() {
                    return self.go(p, false);
                }
            }
            Message::Section(s) => {
                self.store.pending = None;
                self.store.searching = false;
                self.store.results = None;
                self.store.query.clear();
                let t = self.load_section(s);
                return Task::batch([t, self.go(Page::Store, false)]);
            }
            Message::Query(q) => self.store.query = q,
            Message::Submit => {
                let q = self.store.query.trim().to_string();
                if q.chars().count() < 2 {
                    self.toast(self.tr("store.min"));
                    return Task::none();
                }
                self.store.searching = true;
                self.store.pending = Some(q.clone());
                self.store.error = None;
                let mut cmds = vec![args(&["search", &q])];
                if LINUX {
                    let mut p = args(&["pkg", "search", &q]);
                    if self.cfg.aur {
                        p.push("--aur".into());
                    }
                    cmds.push(p);
                } else {
                    cmds.push(args(&["scoop", "search", &q]));
                    if self.cfg.choco {
                        cmds.push(args(&["choco", "search", &q]));
                    }
                }
                let q2 = q.clone();
                return Task::perform(call_all(cmds), move |r| Message::Searched(q2.clone(), r));
            }
            Message::Src(s) => self.store.src = s,
            Message::Browse(section, r) => {
                self.store.loading = false;
                match r {
                    Ok(v) => {
                        let items = AppItem::list(&v, default_source());
                        let t = self.icon_tasks(&items);
                        self.store.browse.insert(section, items);
                        return t;
                    }
                    Err(e) => self.store.error = Some(e),
                }
            }
            Message::Searched(q, results) => {
                // A slower, older search must not replace the newer results.
                if self.store.pending.as_deref() != Some(q.as_str()) {
                    return Task::none();
                }
                self.store.pending = None;
                self.store.searching = false;
                let mut items = Vec::new();
                let mut values = Vec::new();
                let mut errors = Vec::new();
                for (i, r) in results.into_iter().enumerate() {
                    match r {
                        Ok(v) => {
                            let src = if LINUX && i > 0 {
                                Source::Repo
                            } else {
                                default_source()
                            };
                            for mut x in v["items"].as_array().cloned().unwrap_or_default() {
                                if x.get("source").and_then(Value::as_str).is_none() {
                                    x["source"] = Value::from(src.key());
                                }
                                values.push(x);
                            }
                            items.extend(AppItem::list(&v, src));
                        }
                        Err(e) => errors.push(e),
                    }
                }
                self.store.merged = if LINUX {
                    appmenu_cli::merge::merge(&values)
                        .iter()
                        .filter_map(|v| AppItem::from_value(v, Source::Flathub))
                        .collect()
                } else {
                    items.clone()
                };
                if items.is_empty() && !errors.is_empty() {
                    self.store.error = Some(errors.join(" · "));
                }
                let t = self.icon_tasks(&items);
                self.store.results = Some((q, items));
                self.store.src = None;
                return Task::batch([t, self.go(Page::Store, false)]);
            }
            Message::Icon(url, bytes) => {
                // Only answers that are still wanted: screenshots of a page
                // that was left in the meantime are dropped.
                if bytes.is_none() && self.shots.contains(&url) {
                    // A screenshot that failed leaves no empty card behind.
                    self.shots.retain(|u| *u != url);
                    self.icons.remove(&url);
                } else if let Some(slot) = self.icons.get_mut(&url) {
                    *slot = bytes.map(image::Handle::from_bytes);
                }
            }
            Message::Open(a) => {
                self.detail = None;
                self.pkgbuild_open = false;
                for url in self.shots.drain(..) {
                    self.icons.remove(&url);
                }
                let id = a.id.clone();
                let cmd = Self::detail_args(&a);
                let t = self.go(Page::App(a), true);
                return Task::batch([
                    t,
                    Task::perform(call(cmd), move |r| Message::Detail(id.clone(), r)),
                ]);
            }
            Message::Detail(id, r) => {
                if matches!(&self.page, Page::App(a) if a.id == id) {
                    let shots = self.shot_tasks(&r);
                    if let Ok(v) = &r {
                        if let Some(u) = v.get("icon").and_then(Value::as_str) {
                            let a = AppItem::from_value(
                                &serde_json::json!({"id": id, "icon": u}),
                                Source::Flathub,
                            );
                            let t = self.icon_tasks(a.iter());
                            self.detail = Some(r);
                            return Task::batch([t, shots]);
                        }
                    }
                    self.detail = Some(r);
                    return shots;
                }
            }
            Message::TogglePkgbuild => self.pkgbuild_open = !self.pkgbuild_open,
            Message::AurConfirmToggle => {
                if let Some(Modal::Aur { ok, .. }) = &mut self.modal {
                    *ok = !*ok;
                }
            }
            Message::AurShowPkgbuild => {
                self.modal = None;
                self.pkgbuild_open = true;
            }
            Message::OpenLink(url) => {
                return Task::perform(backend::open_link(url), Message::LinkOpened);
            }
            Message::LinkOpened(r) => match r {
                Ok(()) => self.toast(self.tr("toast.linkOpened")),
                Err(e) => self.toast(i18n::backend(self.cfg.lang, &e)),
            },
            Message::OpenTag(kind, name) => {
                self.tag = TagState {
                    loading: true,
                    page: 1,
                    ..Default::default()
                };
                let cmd = Self::tag_args(kind, &name, 1);
                self.tag_req += 1;
                let req = self.tag_req;
                let shared = LINUX && kind == TagKind::Flathub && is_main_category(&name);
                let mut pkg = args(&["pkg", "category", &name]);
                if self.cfg.aur {
                    pkg.push("--aur".into());
                }
                let n2 = name.clone();
                let t = self.go(Page::Tag(kind, name), true);
                let mut tasks = vec![
                    t,
                    Task::perform(call(cmd), move |r| Message::TagLoaded(req, false, r)),
                ];
                if shared {
                    tasks.push(Task::perform(call(pkg), move |r| {
                        Message::TagPkgs(n2.clone(), r)
                    }));
                }
                return Task::batch(tasks);
            }
            Message::TagPkgs(name, r) => {
                if matches!(&self.page, Page::Tag(TagKind::Flathub, n) if *n == name) {
                    if let Ok(v) = r {
                        self.tag.pkgs = AppItem::list(&v, Source::Repo);
                        self.tag.via = v["via"].as_str().unwrap_or("").to_string();
                    }
                }
            }
            Message::TagMore => {
                if let Page::Tag(kind, name) = self.page.clone() {
                    if self.tag.loading || self.tag.page >= self.tag.pages {
                        return Task::none();
                    }
                    self.tag.loading = true;
                    self.tag_req += 1;
                    let req = self.tag_req;
                    let cmd = Self::tag_args(kind, &name, self.tag.page + 1);
                    return Task::perform(call(cmd), move |r| Message::TagLoaded(req, true, r));
                }
            }
            Message::TagLoaded(req, append, r) => {
                if req != self.tag_req {
                    return Task::none();
                }
                self.tag.loading = false;
                match r {
                    Ok(v) => {
                        let def = if matches!(self.page, Page::Tag(TagKind::Flathub, _)) {
                            default_source()
                        } else {
                            Source::Repo
                        };
                        let items = AppItem::list(&v, def);
                        let t = self.icon_tasks(&items);
                        if append {
                            self.tag.items.extend(items);
                        } else {
                            self.tag.items = items;
                        }
                        self.tag.page = v.get("page").and_then(Value::as_u64).unwrap_or(1) as u32;
                        self.tag.pages = v.get("pages").and_then(Value::as_u64).unwrap_or(1) as u32;
                        return t;
                    }
                    Err(e) => self.tag.error = Some(e),
                }
            }
            Message::Toggle(id) => {
                if let Some(i) = self.store.selected.iter().position(|a| a.id == id) {
                    self.store.selected.remove(i);
                } else if self.store.selected.len() >= LIMIT {
                    self.toast(self.tr("store.limit"));
                } else if let Some(a) = self.visible_items().into_iter().find(|a| a.id == id) {
                    self.store.selected.push(a);
                }
            }
            Message::InstallSelected => {
                if self.store.selected.is_empty() {
                    self.toast(self.tr("toast.selectFirst"));
                } else {
                    self.open_modal(Modal::Install(self.store.selected.clone()));
                }
            }
            Message::AskInstall(list) => {
                if self.is_root() {
                    self.toast(self.tr("store.root"));
                    return Task::none();
                }
                // Flathub apps (permissions, license) and WinGet programs (publisher,
                // license, manifest): load the details for the dialog, as in the desktop app.
                self.install_ok = false;
                self.install_info.clear();
                let mut tasks = Vec::new();
                for a in list.iter().filter(|a| {
                    (a.source == Source::Flathub && LINUX) || a.source == Source::Winget
                }) {
                    if self.install_info.contains_key(&a.id) {
                        continue;
                    }
                    self.install_info.insert(a.id.clone(), None);
                    let id = a.id.clone();
                    tasks.push(Task::perform(call(args(&["detail", &a.id])), move |r| {
                        Message::InstallInfo(id.clone(), r)
                    }));
                }
                self.open_modal(Modal::Install(list));
                return Task::batch(tasks);
            }
            Message::InstallInfo(id, r) => {
                if let Some(slot) = self.install_info.get_mut(&id) {
                    *slot = Some(r);
                }
            }
            Message::InstallConfirmToggle => self.install_ok = !self.install_ok,
            Message::SysInfo(r) => {
                self.sys = r.ok();
                if self.flathub_missing() && self.flathub_setup == FlathubSetup::Idle {
                    return self.update(Message::FlathubSetup);
                }
            }
            Message::PkgTools(r) => self.pkg_tools = r.ok(),
            Message::FlathubSetup => {
                if self.flathub_setup != FlathubSetup::Busy && self.flathub_missing() {
                    self.flathub_setup = FlathubSetup::Busy;
                    return Task::perform(
                        call(args(&["setup", "--yes"])),
                        Message::FlathubSetupDone,
                    );
                }
            }
            Message::FlathubSetupDone(r) => match r {
                Ok(_) => {
                    self.flathub_setup = FlathubSetup::Idle;
                    if let Some(sys) = &mut self.sys {
                        sys["flatpak"]["flathub"] = Value::Bool(true);
                    }
                    self.store.browse.clear();
                    let sec = self.store.section.clone();
                    return self.load_section(sec);
                }
                Err(e) => self.flathub_setup = FlathubSetup::Failed(e),
            },
            Message::InstFilter(q) => self.inst_filter = q,
            Message::AppsBackup => {
                return Task::perform(run::pick_backup_target(), Message::AppsBackupTo)
            }
            Message::AppsBackupTo(path) => {
                if let Some(cmd) = path.and_then(|p| backup_args(&p)) {
                    return Task::perform(call(cmd), Message::AppsBackedUp);
                }
            }
            Message::AppsBackedUp(r) => {
                let text = match r {
                    Ok(v) => self.backup_text(&v),
                    Err(e) => i18n::backend(self.cfg.lang, &e),
                };
                self.toast(text);
            }
            Message::AppsRestore => {
                return Task::perform(run::pick_backup(), Message::AppsRestoreFrom)
            }
            Message::AppsRestoreFrom(path) => {
                if let Some(cmd) = path.and_then(|p| restore_args(&p)) {
                    self.cli_terminal(cmd);
                }
            }
            Message::AppsCleanup => self.cli_terminal(args(&["cleanup", "--packages"])),
            Message::OpenCli => {
                self.cli_terminal(Vec::new());
            }
            Message::JobEvent(backend::JobEvent::Out(chunk)) => push_log(&mut self.job_log, &chunk),
            Message::JobEvent(backend::JobEvent::Done(r)) => {
                return self.update(Message::JobDone(r))
            }
            Message::InstallFlatpak => {
                if let Some(a) = AppItem::from_value(
                    &serde_json::json!({"id": "pkg:extra/flatpak", "nm": "flatpak"}),
                    Source::Repo,
                ) {
                    return self.terminal_pkg(a);
                }
            }
            Message::JobLaunch => {
                if let Some(mut a) = self.job_launch.take() {
                    self.modal = None;
                    a.installed = true;
                    return self.update(Message::Launch(a));
                }
            }
            Message::AskRemove(a) => self.open_modal(Modal::Remove(a)),
            Message::AskUpdate(list) => {
                if !list.is_empty() {
                    self.open_modal(Modal::Update(list));
                }
            }
            Message::Confirm => match self.modal.clone() {
                Some(Modal::Install(_)) if !self.install_ready() => {}
                Some(Modal::Install(list)) => {
                    let title = if list.len() == 1 {
                        self.trf("modal.installOne", &[("name", &list[0].title)])
                    } else {
                        self.trf("modal.installTitle", &[("n", &list.len().to_string())])
                    };
                    self.job_launch = match list.as_slice() {
                        [one] if one.source == Source::Flathub && LINUX => Some(one.clone()),
                        _ => None,
                    };
                    self.open_modal(Modal::Job { title, done: None });
                    self.job_log.clear();
                    return Task::run(backend::chain_live(install_cmds(&list)), Message::JobEvent);
                }
                Some(Modal::Update(list)) => {
                    let title = self.trf("modal.updateTitle", &[("n", &list.len().to_string())]);
                    self.job_launch = None;
                    self.open_modal(Modal::Job { title, done: None });
                    self.job_log.clear();
                    return Task::run(backend::chain_live(update_cmds(&list)), Message::JobEvent);
                }
                Some(Modal::Aur { item, ok: true }) => {
                    self.modal = None;
                    return self.terminal_pkg(item);
                }
                Some(Modal::Aur { ok: false, .. }) => {}
                Some(Modal::Remove(a)) => {
                    let title = self.trf("modal.removeTitle", &[("name", &a.title)]);
                    self.job_launch = None;
                    self.open_modal(Modal::Job { title, done: None });
                    self.job_log.clear();
                    return Task::run(
                        backend::chain_live(vec![remove_args(&a)]),
                        Message::JobEvent,
                    );
                }
                _ => self.modal = None,
            },
            Message::CloseModal => {
                if !matches!(self.modal, Some(Modal::Job { done: None, .. })) {
                    self.modal = None;
                }
            }
            Message::JobDone(r) => {
                let ok = r.is_ok();
                if let Some(Modal::Job { done, .. }) = &mut self.modal {
                    *done = Some(r.map(|v| summarize(&v)));
                }
                if ok {
                    self.store.selected.clear();
                    self.installed.loaded = false;
                    self.updates.loaded = false;
                    self.store.browse.clear();
                    let sec = self.store.section.clone();
                    let mut tasks = vec![self.load_section(sec)];
                    match self.page {
                        Page::Installed => tasks.push(self.load_installed()),
                        Page::Updates => tasks.push(self.load_updates()),
                        _ => {}
                    }
                    if let Page::App(a) = self.page.clone() {
                        tasks.push(Task::perform(call(Self::detail_args(&a)), {
                            let id = a.id.clone();
                            move |r| Message::Detail(id.clone(), r)
                        }));
                    }
                    return Task::batch(tasks);
                }
            }
            Message::Launch(a) => {
                let cmd = if a.source.is_pkg() {
                    args(&["pkg", "launch", &a.name])
                } else {
                    args(&["launch", &a.id])
                };
                let name = a.title.clone();
                return Task::perform(call(cmd), move |r| Message::Launched(name.clone(), r));
            }
            Message::Launched(name, r) => match r {
                Ok(_) => self.toast(self.trf("toast.launched", &[("name", &name)])),
                Err(e) => self.toast(e),
            },
            Message::Terminal(a) => {
                if self.is_root() {
                    self.toast(self.tr("store.root"));
                    return Task::none();
                }
                if a.source == Source::Aur && !a.installed {
                    self.open_modal(Modal::Aur { item: a, ok: false });
                } else {
                    return self.terminal_pkg(a);
                }
            }
            Message::PkgChecked(a, pending) => match pending {
                Ok(true) => self.open_modal(Modal::Partial),
                // Fail closed: without a working check nothing is installed.
                Err(e) => self.toast(self.trf("partial.checkFailed", &[("error", &e)])),
                Ok(false) => match install_cmd(&a, backend::PkgTools::get()) {
                    Some(cmd) => self.terminal(&cmd),
                    None => self.toast(self.tr("err.pkgTools")),
                },
            },
            Message::SystemUpdate => {
                if matches!(self.modal, Some(Modal::Partial)) {
                    self.modal = None;
                }
                match backend::PkgTools::get().system_update_cmd() {
                    Some(cmd) => self.terminal(&cmd),
                    None => self.toast(self.tr("err.pkgTools")),
                }
            }
            Message::Installed(r) => {
                self.installed = lists(r);
            }
            Message::Updates(r) => {
                self.updates = lists(r);
            }
            Message::Ai(r) => self.ai = Some(r),
            Message::AiQuery(q) => self.ai_q = q,
            Message::AiAsk => {
                let q = self.ai_q.trim().to_string();
                if q.chars().count() < 2 {
                    self.toast(self.tr("store.min"));
                    return Task::none();
                }
                // A checked answer on screen makes this a follow-up in the same conversation.
                if let Some(Ok(v)) = &self.ai_res {
                    if v["ai"] == "ok" && !self.ai_last_q.is_empty() {
                        self.ai_turns
                            .push((std::mem::take(&mut self.ai_last_q), v.clone()));
                    }
                }
                self.ai_seq += 1;
                self.ai_busy = true;
                self.ai_res = None;
                self.ai_last_q = q.clone();
                self.ai_q.clear();
                let seq = self.ai_seq;
                return Task::perform(call(overview_args(&q, &self.ai_turns)), move |r| {
                    Message::AiDone(seq, r)
                });
            }
            Message::AiNewChat => {
                self.ai_seq += 1;
                self.ai_busy = false;
                self.ai_res = None;
                self.ai_turns.clear();
                self.ai_last_q.clear();
                self.ai_q.clear();
            }
            Message::AiCancel => {
                // The answer is discarded; the local request ends on its own.
                if self.ai_busy {
                    self.ai_seq += 1;
                    self.ai_busy = false;
                    self.ai_res = None;
                    self.toast(self.tr("ai.cancelled"));
                }
            }
            Message::AiUnload(model) => {
                return Task::perform(call(args(&["ai", "unload", &model])), move |r| {
                    Message::AiUnloaded(model.clone(), r)
                });
            }
            Message::RunScan => {
                self.run_busy = true;
                return Task::perform(run::scan(), Message::RunScanned);
            }
            Message::RunScanned(files) => {
                self.run_busy = false;
                self.run_files = Some(files);
            }
            Message::RunPick => return Task::perform(run::pick(), Message::RunPicked),
            Message::RunPicked(Some(path)) => return self.update(Message::RunOpen(path)),
            Message::RunPicked(None) => {}
            Message::RunOpen(path) => {
                return Task::perform(run::inspect(path), |r| Message::RunInspected(Box::new(r)));
            }
            Message::RunInspected(r) => {
                let r = *r;
                self.run_ok = false;
                self.run_trust = false;
                if let Ok(info) = &r {
                    let key = info.path.display().to_string();
                    let trusted = self
                        .cfg
                        .run_trust
                        .iter()
                        .any(|(p, h)| *p == key && *h == info.sha256);
                    if trusted && info.kind.supported() {
                        let name = info.name.clone();
                        self.run_info = None;
                        return Task::perform(
                            run::start(info.path.clone(), info.sha256.clone()),
                            move |r| Message::RunStarted(name.clone(), r),
                        );
                    }
                }
                self.run_info = Some(r);
            }
            Message::RunConfirm(on) => self.run_ok = on,
            Message::RunTrust(on) => self.run_trust = on,
            Message::RunClose => self.run_info = None,
            Message::RunStart => {
                let Some(Ok(info)) = &self.run_info else {
                    return Task::none();
                };
                if !self.run_ok {
                    return Task::none();
                }
                if self.run_trust {
                    let key = info.path.display().to_string();
                    self.cfg.run_trust.retain(|(p, _)| *p != key);
                    self.cfg.run_trust.push((key, info.sha256.clone()));
                    self.cfg.save();
                }
                let name = info.name.clone();
                let task = Task::perform(
                    run::start(info.path.clone(), info.sha256.clone()),
                    move |r| Message::RunStarted(name.clone(), r),
                );
                self.run_info = None;
                return task;
            }
            Message::RunStarted(name, r) => {
                let r = r.map(|(msg, made)| {
                    let mut text = i18n::backend(self.cfg.lang, &msg);
                    if made {
                        text.push(' ');
                        text.push_str(&self.tr("run.madeExec"));
                    }
                    text
                });
                match &r {
                    Ok(text) | Err(text) => self.toast(text.clone()),
                }
                self.run_last = Some((name, r));
            }
            Message::RunUntrust(path) => {
                self.cfg.run_trust.retain(|(p, _)| *p != path);
                self.cfg.save();
            }
            Message::AiPullAsk(model) => self.ai_pull_ask = model,
            Message::AiPull(model) => {
                self.ai_pull_ask = None;
                if self.ai_pull.is_some() {
                    return Task::none();
                }
                let cancel = Arc::new(AtomicBool::new(false));
                self.ai_pull = Some((model.clone(), Value::Null, cancel.clone()));
                return Task::run(backend::pull(model, cancel), Message::AiPullEvent);
            }
            Message::AiPullEvent(backend::PullEvent::Progress(v)) => {
                if let Some(pull) = self.ai_pull.as_mut() {
                    pull.1 = v;
                }
            }
            Message::AiPullEvent(backend::PullEvent::Done(r)) => {
                let Some((model, _, cancel)) = self.ai_pull.take() else {
                    return Task::none();
                };
                match r {
                    Ok(()) => {
                        self.toast(self.trf("ai.downloadDone", &[("model", &model)]));
                        return self.load_ai();
                    }
                    Err(_) if cancel.load(Ordering::Acquire) => {
                        self.toast(self.tr("ai.downloadCancelled"))
                    }
                    Err(e) => {
                        let e = i18n::backend(self.cfg.lang, &e);
                        self.toast(self.trf("ai.downloadFailed", &[("error", &e)]));
                    }
                }
            }
            Message::AiHardware => {
                if self.ai_hw_busy {
                    return Task::none();
                }
                self.ai_hw_busy = true;
                return Task::perform(call(args(&["ai", "hardware"])), Message::AiHardwareDone);
            }
            Message::AiHardwareDone(r) => {
                self.ai_hw_busy = false;
                if let Ok(v) = &r {
                    apply_hardware(&mut self.ai, v);
                }
                if let Err(e) = &r {
                    self.toast(i18n::backend(self.cfg.lang, e));
                }
                self.ai_hw = Some(r);
            }
            Message::AiTest(model) => {
                if matches!(self.ai_test, Some((_, None))) {
                    return Task::none();
                }
                self.ai_test = Some((model.clone(), None));
                return Task::perform(call(args(&["ai", "test", &model])), move |r| {
                    Message::AiTestDone(model.clone(), r)
                });
            }
            Message::AiTestDone(model, r) => self.ai_test = Some((model, Some(r))),
            Message::AiPullCancel => {
                if let Some((_, _, cancel)) = &self.ai_pull {
                    cancel.store(true, Ordering::Release);
                }
            }
            Message::AiUnloaded(model, r) => {
                let text = match r {
                    Ok(_) => self.trf("ai.unloaded", &[("model", &model)]),
                    Err(e) => self.trf("ai.unloadFailed", &[("e", &e)]),
                };
                self.toast(text);
            }
            Message::AiDone(seq, r) => {
                if seq == self.ai_seq {
                    self.ai_busy = false;
                    self.ai_res = Some(r);
                }
            }
            Message::AiOpen(n) => {
                // Every round of a conversation uses the sources of its first question.
                let src = self
                    .ai_res
                    .as_ref()
                    .and_then(|r| r.as_ref().ok())
                    .into_iter()
                    .chain(self.ai_turns.iter().rev().map(|(_, v)| v))
                    .filter_map(|v| v.get("sources").and_then(Value::as_array))
                    .find_map(|l| l.iter().find(|s| s["source_id"].as_u64() == Some(n)))
                    .and_then(|s| AppItem::from_value(s, default_source()));
                if let Some(a) = src {
                    return self.update(Message::Open(Box::new(a)));
                }
            }
            Message::SetSurface(s) => {
                self.cfg.surface = s;
                self.cfg.save();
            }
            Message::SetAppearance(a) => {
                self.cfg.appearance = a;
                self.cfg.save();
            }
            Message::SetAccent(a) => {
                self.cfg.accent = a;
                if self.cfg.accent == "custom" {
                    self.accent_draft = self.cfg.accent_color.clone();
                }
                self.cfg.save();
            }
            Message::SetLang(l) => {
                self.cfg.lang = l;
                self.cfg.save();
            }
            Message::SetAur(on) => {
                self.cfg.aur = on;
                self.cfg.save();
            }
            Message::SetChoco(on) => {
                self.cfg.choco = on;
                self.cfg.save();
                self.installed.loaded = false;
                self.updates.loaded = false;
            }
            Message::SetMotion(on) => {
                self.cfg.motion = on;
                self.cfg.save();
            }
            Message::SetBlur(on) => {
                self.cfg.blur = on;
                self.cfg.save();
            }
            Message::SettingsTab(tab) => self.settings_tab = tab,
            Message::SetNav(n) => {
                self.cfg.nav = n;
                self.dock_focus = None;
                self.cfg.save();
            }
            Message::SetDensity(name) => {
                self.cfg.look.density(name);
                self.cfg.save();
            }
            Message::SetNumber(key, v) => self.cfg.look.set(key, v),
            Message::SaveConfig => self.cfg.save(),
            Message::SetCorners(name) => {
                self.cfg.look.corners(name);
                self.cfg.save();
            }
            Message::SetArea(key, on) => {
                let l = &mut self.cfg.look;
                match key {
                    "rounded" => l.rounded = on,
                    "logo" => l.logo = on,
                    "subtitle" => l.subtitle = on,
                    "footer" => l.footer = on,
                    _ => {}
                }
                self.cfg.save();
            }
            Message::AccentHex(v) => {
                let v: String = v.trim().chars().take(7).collect();
                let v = if v.starts_with('#') {
                    v
                } else {
                    format!("#{v}")
                };
                if v.len() == 7 && v[1..].chars().all(|c| c.is_ascii_hexdigit()) {
                    self.cfg.accent = "custom".into();
                    self.cfg.accent_color = v.to_lowercase();
                    self.cfg.save();
                }
                self.accent_draft = v;
            }
            Message::LayoutExport => {
                let json =
                    serde_json::to_string_pretty(&self.cfg.layout_export()).unwrap_or_default();
                return Task::perform(run::export_layout(json), Message::LayoutExported);
            }
            Message::LayoutExported(r) => match r {
                Ok(Some(path)) => {
                    let name = path
                        .file_name()
                        .map(|n| n.to_string_lossy().into_owned())
                        .unwrap_or_default();
                    self.toast(self.trf("layout.exported", &[("file", &name)]));
                }
                Ok(None) => {}
                Err(e) => self.toast(e),
            },
            Message::LayoutImport => {
                return Task::perform(run::import_layout(), Message::LayoutImported)
            }
            Message::LayoutImported(r) => match r {
                None => {}
                Some(Ok(v)) if self.cfg.layout_import(&v) => {
                    self.accent_draft = self.cfg.accent_color.clone();
                    self.dock_focus = None;
                    self.cfg.save();
                    self.toast(self.tr("layout.imported"));
                }
                Some(_) => self.toast(self.tr("toast.invalidLayout")),
            },
            Message::LayoutReset => {
                self.cfg.layout_reset();
                self.accent_draft = self.cfg.accent_color.clone();
                self.dock_focus = None;
                self.cfg.save();
            }
            Message::ToggleLight => {
                self.cfg.appearance = if self.light() {
                    Appearance::Dark
                } else {
                    Appearance::Light
                };
                self.cfg.save();
            }
            Message::SystemMode(m) => self.system_dark = !matches!(m, iced::theme::Mode::Light),
            Message::Frame(now) => {
                self.now = now;
                if self.toast.is_some() && now >= self.toast_until && self.toast_anim.value() {
                    self.toast_anim = self.toast_anim.clone().go(false, now);
                }
                if self.toast.is_some()
                    && !self.toast_anim.value()
                    && !self.toast_anim.is_animating(now)
                {
                    self.toast = None;
                }
            }
            Message::Resized(size) => self.width = size.width,
            Message::DockWheel(dx) => {
                return operation::scroll_by(DOCK_ID, operation::AbsoluteOffset { x: dx, y: 0.0 });
            }
            Message::TabWheel(dx) => {
                return operation::scroll_by(TABS_ID, operation::AbsoluteOffset { x: dx, y: 0.0 });
            }
            Message::Key(key, mods) => {
                use keyboard::key::Named;
                if key == keyboard::Key::Named(Named::Tab) && self.modal.is_none() {
                    // Tab in the store search asks the AI; elsewhere it moves through the dock.
                    let shift = mods.shift();
                    return operation::is_focused(SEARCH_ID)
                        .map(move |f| Message::TabKey(shift, f));
                }
                if self.cfg.nav == config::Nav::Dock && self.modal.is_none() {
                    match key.as_ref() {
                        keyboard::Key::Named(Named::Enter | Named::Space)
                            if self.dock_focus.is_some() =>
                        {
                            let i = self.dock_focus.take().unwrap_or(0);
                            return self.update(dock_message(DOCK[i].0));
                        }
                        keyboard::Key::Named(Named::Escape) if self.dock_focus.is_some() => {
                            self.dock_focus = None;
                            return Task::none();
                        }
                        _ => {}
                    }
                }
                match key.as_ref() {
                    keyboard::Key::Named(Named::Escape) => return self.update(Message::Back),
                    keyboard::Key::Character("k") if mods.command() => {
                        return self.update(Message::OpenSearch);
                    }
                    keyboard::Key::Character("?") => self.open_modal(Modal::Keys),
                    _ => {}
                }
            }
            Message::TabKey(shift, search_focused) => {
                if search_focused && !shift && !self.store.query.trim().is_empty() {
                    return self.update(Message::AskAiFromSearch);
                }
                if self.cfg.nav == config::Nav::Dock && self.modal.is_none() {
                    let i = dock_step(self.dock_focus, shift);
                    self.dock_focus = Some(i);
                    // Keep the selected entry visible in a scrolled dock.
                    let x = i as f32 / (DOCK.len() - 1) as f32;
                    return operation::snap_to(DOCK_ID, operation::RelativeOffset { x, y: 0.0 });
                }
            }
            Message::AskAiFromSearch => {
                // Like the desktop app: a question from the store search starts a new conversation.
                self.ai_q = self.store.query.trim().to_string();
                self.ai_turns.clear();
                self.ai_res = None;
                self.ai_last_q.clear();
                let open = self.go(Page::Ai, true);
                let ask = self.update(Message::AiAsk);
                return Task::batch([open, ask]);
            }
            Message::ShowKeys => self.open_modal(Modal::Keys),
            Message::OpenSearch => {
                // Search has its own navigation entry: the store with the
                // search field focused, keyboard access unchanged (Ctrl+K).
                let t = self.go(Page::Store, true);
                return Task::batch([t, operation::focus(SEARCH_ID)]);
            }
        }
        Task::none()
    }

    fn tag_args(kind: TagKind, name: &str, page: u32) -> Vec<String> {
        match kind {
            TagKind::Flathub => args(&["tag", name, "--page", &page.to_string()]),
            TagKind::Group => args(&["pkg", "group", name]),
            TagKind::Keyword => args(&["pkg", "keyword", name]),
        }
    }

    fn terminal(&mut self, argv: &[String]) {
        #[cfg(target_os = "linux")]
        {
            match backend::run_in_terminal(argv) {
                Ok(_) => self.toast(self.tr("toast.terminal")),
                Err(_) => self.toast(self.tr("toast.noTerminal")),
            }
        }
        #[cfg(not(target_os = "linux"))]
        {
            let _ = argv;
        }
    }

    /// Runs the bundled appmenu-cli visibly; every change is confirmed there.
    fn cli_terminal(&mut self, rest: Vec<String>) {
        #[cfg(target_os = "linux")]
        {
            if self.is_root() {
                self.toast(self.tr("store.root"));
                return;
            }
            match backend::cli_binary() {
                Some(cli) => {
                    let mut argv = vec![cli.to_string_lossy().into_owned()];
                    argv.extend(rest);
                    self.terminal(&argv);
                }
                None => self.toast(self.tr("err.cliMissing")),
            }
        }
        #[cfg(not(target_os = "linux"))]
        {
            let _ = rest;
        }
    }

    /// Toast after saving the app list; problems of one source are added.
    fn backup_text(&self, v: &Value) -> String {
        let n = |k: &str| v[k].as_u64().unwrap_or(0);
        let file = v["path"].as_str().unwrap_or_default();
        let file = file.rsplit('/').next().unwrap_or(file);
        let mut text = self.trf(
            "inst.saved",
            &[
                ("file", file),
                ("apps", &n("flatpak").to_string()),
                ("pkgs", &(n("repo") + n("aur")).to_string()),
            ],
        );
        for note in v["notes"].as_array().into_iter().flatten() {
            text.push_str(&format!(" · {}", note.as_str().unwrap_or_default()));
        }
        text
    }

    fn terminal_pkg(&mut self, a: AppItem) -> Task<Message> {
        if !backend::valid_pkg_name(&a.name) {
            return Task::none();
        }
        if a.installed {
            // Checked again right here: the detail page hides the button for system
            // packages, but that flag alone must not decide a removal.
            if backend::protected_pkg(&a.name) {
                self.toast(self.trf("store.protected", &[("name", &a.name)]));
            } else {
                match backend::PkgTools::get().pacman_cmd(&["-Rs"], Some(&a.name)) {
                    Some(cmd) => self.terminal(&cmd),
                    None => self.toast(self.tr("err.pkgTools")),
                }
            }
            return Task::none();
        }
        // Repo and AUR installs: check for pending updates first (no partial
        // upgrades; paru/yay install repo dependencies as well).
        pending_check(a)
    }

    /// Items currently shown on the store page, after the source filter.
    pub fn visible_items(&self) -> Vec<AppItem> {
        let all = match &self.store.results {
            Some(_) if self.store.src.is_none() => return self.store.merged.clone(),
            Some((_, items)) => items.clone(),
            None => self
                .store
                .browse
                .get(&self.store.section)
                .cloned()
                .unwrap_or_default(),
        };
        all.into_iter()
            .filter(|a| self.store.src.is_none_or(|s| a.source == s))
            .collect()
    }

    fn animating(&self) -> bool {
        let now = Instant::now();
        self.page_anim.is_animating(now)
            || self.toast_anim.is_animating(now)
            || self.modal_anim.is_animating(now)
            || self.toast.is_some()
            || self.nav_anim.values().any(|a| a.is_animating(now))
    }

    fn subscription(&self) -> Subscription<Message> {
        let mut subs = vec![
            keyboard::listen().filter_map(|e| match e {
                keyboard::Event::KeyPressed { key, modifiers, .. } => {
                    Some(Message::Key(key, modifiers))
                }
                _ => None,
            }),
            window::resize_events().map(|(_, s)| Message::Resized(s)),
            system::theme_changes().map(Message::SystemMode),
        ];
        if self.animating() {
            subs.push(window::frames().map(Message::Frame));
        }
        Subscription::batch(subs)
    }

    fn theme(&self) -> Theme {
        self.pal().iced_theme()
    }
}

/// Checks for pending system updates, then answers with `PkgChecked`.
#[cfg(target_os = "linux")]
fn pending_check(a: AppItem) -> Task<Message> {
    Task::perform(backend::pending_updates(), move |p| {
        Message::PkgChecked(a.clone(), p)
    })
}

/// pacman and the AUR only exist on Linux.
#[cfg(not(target_os = "linux"))]
fn pending_check(_a: AppItem) -> Task<Message> {
    Task::none()
}

/// The visible terminal command that installs a package once the pending-update
/// check passed: pacman for repo packages, paru/yay for the AUR. Programs are
/// absolute paths; `None` when one is missing.
fn install_cmd(a: &AppItem, tools: &backend::PkgTools) -> Option<Vec<String>> {
    match a.source {
        Source::Repo => tools.pacman_cmd(&["-S", "--needed"], Some(&a.name)),
        Source::Aur => tools.aur_install_cmd(&a.name),
        _ => None,
    }
}

/// Installed/updates lists. Linux: Flatpak apps and pacman packages.
/// Windows: WinGet, Scoop and Chocolatey all show as app cards; a missing
/// optional source (Scoop, Chocolatey) only adds a note.
fn lists(r: Vec<Result<Value, String>>) -> Lists {
    let mut l = Lists {
        loaded: true,
        ..Default::default()
    };
    for (i, res) in r.into_iter().enumerate() {
        match (res, i) {
            (Ok(v), 0) => l.apps = AppItem::list(&v, default_source()),
            (Ok(v), _) if LINUX => l.pkgs = AppItem::list(&v, Source::Repo),
            (Ok(v), _) => l.apps.extend(AppItem::list(&v, default_source())),
            (Err(e), 0) => l.error = Some(e),
            (Err(e), _) if !LINUX => l.notes.push(e),
            (Err(_), _) => {}
        }
    }
    l
}

/// `bucket/name` for Scoop, so the right manifest is used.
fn scoop_spec(a: &AppItem) -> &str {
    a.id.strip_prefix("scoop:").unwrap_or(&a.name)
}

/// `backup <path> --force`: the save dialog already asked before replacing a file.
/// None for a path that is not valid UTF-8 (it could not be passed on unchanged).
fn backup_args(path: &std::path::Path) -> Option<Vec<String>> {
    Some(args(&["backup", "--force", "--", path.to_str()?]))
}

/// `restore <path> --packages`, always without `--yes`: the terminal asks.
fn restore_args(path: &std::path::Path) -> Option<Vec<String>> {
    Some(args(&["restore", "--packages", "--", path.to_str()?]))
}

/// Installed apps that match every word of the filter (title, name, id, developer).
pub fn filter_apps<'a>(list: &'a [AppItem], query: &str) -> Vec<&'a AppItem> {
    let words: Vec<String> = query.split_whitespace().map(str::to_lowercase).collect();
    list.iter()
        .filter(|a| {
            let hay = format!("{} {} {} {}", a.title, a.name, a.id, a.developer).to_lowercase();
            words.iter().all(|w| hay.contains(w))
        })
        .collect()
}

/// Splits a selection by backend, keeping the order of first appearance.
fn by_source(list: &[AppItem]) -> Vec<(Source, Vec<&AppItem>)> {
    let mut groups: Vec<(Source, Vec<&AppItem>)> = Vec::new();
    for a in list {
        match groups.iter_mut().find(|g| g.0 == a.source) {
            Some(g) => g.1.push(a),
            None => groups.push((a.source, vec![a])),
        }
    }
    groups
}

/// One backend call per source. `--yes` is the confirmation the user just
/// gave in the dialog; Chocolatey still shows the Windows UAC prompt.
fn batch_cmds(list: &[AppItem], verb: &str) -> Vec<Vec<String>> {
    by_source(list)
        .into_iter()
        .filter_map(|(src, items)| {
            let (mut cmd, names): (Vec<String>, Vec<String>) = match src {
                Source::Scoop => (
                    args(&["scoop", verb]),
                    items
                        .iter()
                        .map(|a| {
                            if verb == "install" {
                                scoop_spec(a).to_string()
                            } else {
                                a.name.clone()
                            }
                        })
                        .collect(),
                ),
                Source::Choco => (
                    args(&["choco", verb]),
                    items.iter().map(|a| a.name.clone()).collect(),
                ),
                Source::Flathub | Source::Winget => {
                    (args(&[verb]), items.iter().map(|a| a.id.clone()).collect())
                }
                // pacman/AUR only ever run in a visible terminal.
                Source::Repo | Source::Aur => return None,
            };
            cmd.extend(names);
            cmd.push("--yes".into());
            Some(cmd)
        })
        .collect()
}

fn install_cmds(list: &[AppItem]) -> Vec<Vec<String>> {
    batch_cmds(list, "install")
}

fn update_cmds(list: &[AppItem]) -> Vec<Vec<String>> {
    batch_cmds(list, "update")
}

fn remove_args(a: &AppItem) -> Vec<String> {
    match a.source {
        Source::Scoop => args(&["scoop", "remove", &a.name, "--yes"]),
        Source::Choco => args(&["choco", "remove", &a.name, "--yes"]),
        _ => args(&["remove", &a.id, "--yes"]),
    }
}

/// Short human summary of a finished backend job.
fn summarize(v: &Value) -> String {
    if let Some(m) = v.get("message").and_then(Value::as_str) {
        return m.to_string();
    }
    if let Some(a) = v.get("installed").and_then(Value::as_array) {
        let names: Vec<_> = a.iter().filter_map(Value::as_str).collect();
        if !names.is_empty() {
            return names.join(", ");
        }
    }
    String::new()
}

/// Set once at start: the window is see-through because a KWin effect blurs
/// what lies behind it (#241). Transparency cannot change after the window opened.
static CLEAR_WINDOW: AtomicBool = AtomicBool::new(false);

fn main() -> iced::Result {
    if let Some(cmd) = selfcheck::parse(std::env::args()) {
        std::process::exit(selfcheck::run(cmd));
    }
    let clear = blur::detect().covers();
    CLEAR_WINDOW.store(clear, Ordering::Relaxed);
    iced::application(State::boot, State::update, view::view)
        .title(|_: &State| "Appmenu".to_string())
        .theme(State::theme)
        // The backdrop paints the background; a see-through window needs a clear base.
        .style(move |_: &State, theme: &Theme| iced::theme::Style {
            background_color: if clear {
                iced::Color::TRANSPARENT
            } else {
                theme.palette().background
            },
            text_color: theme.palette().text,
        })
        .subscription(State::subscription)
        .window_size(Size::new(1190.0, 840.0))
        .window(window::Settings {
            min_size: Some(Size::new(760.0, 520.0)),
            transparent: clear,
            size: Size::new(1190.0, 840.0),
            icon: window::icon::from_file_data(include_bytes!("../assets/appmenu-256.png"), None)
                .ok(),
            // Wayland app id / X11 class: matches appmenu.desktop and KWin window lists.
            #[cfg(target_os = "linux")]
            platform_specific: window::settings::PlatformSpecific {
                application_id: "appmenu".into(),
                ..Default::default()
            },
            ..Default::default()
        })
        .antialiasing(true)
        .run()
}

/// Adds tool output to the job log: carriage returns (progress bars) start a
/// new line, empty lines are dropped, only the last 200 lines are kept.
fn push_log(log: &mut Vec<String>, chunk: &str) {
    for line in chunk.split(['\n', '\r']) {
        let line = line.trim_end();
        if !line.trim().is_empty() {
            log.push(line.chars().take(300).collect());
        }
    }
    let extra = log.len().saturating_sub(200);
    log.drain(..extra);
}

/// The hardware check refines the recommendation (VRAM, the optional larger
/// model). It replaces the plain RAM recommendation shown so far, keeping the
/// free memory, as the desktop app does.
fn apply_hardware(ai: &mut Option<Vec<Result<Value, String>>>, hw: &Value) {
    let Some(rec) = hw.get("recommendation").filter(|r| r.is_object()) else {
        return;
    };
    let mut rec = rec.clone();
    rec["available_ram_mb"] = hw["ram_available_mb"].clone();
    // The button only shows once the AI page has loaded.
    if let Some(list) = ai {
        if list.len() >= 2 {
            list[1] = Ok(rec);
        } else {
            list.push(Ok(rec));
        }
    }
}
#[cfg(test)]
mod tests {
    fn test_tools() -> super::backend::PkgTools {
        super::backend::PkgTools {
            sudo: Some("/usr/bin/sudo".into()),
            pacman: Some("/usr/bin/pacman".into()),
            helper: Some("/usr/bin/paru".into()),
        }
    }

    #[test]
    fn package_commands_use_absolute_programs_only() {
        let t = test_tools();
        assert_eq!(
            t.pacman_cmd(&["-Rs"], Some("gimp")).unwrap(),
            ["/usr/bin/sudo", "/usr/bin/pacman", "-Rs", "--", "gimp"]
        );
        assert_eq!(t.system_update_cmd().unwrap(), ["/usr/bin/paru", "-Syu"]);
        assert_eq!(t.helper_name(), "paru");
        // Names that could become options or shell syntax are refused.
        assert!(t.pacman_cmd(&["-S"], Some("-Syu")).is_none());
        assert!(t.aur_install_cmd("x; rm -rf ~").is_none());
        // Without sudo/pacman/helper there is no command, never a PATH fallback.
        let none = super::backend::PkgTools::default();
        assert!(none.pacman_cmd(&["-S"], Some("gimp")).is_none());
        assert!(none.aur_install_cmd("spotify").is_none());
        assert!(none.system_update_cmd().is_none());
        let no_helper = super::backend::PkgTools {
            helper: None,
            ..test_tools()
        };
        assert_eq!(
            no_helper.system_update_cmd().unwrap(),
            ["/usr/bin/sudo", "/usr/bin/pacman", "-Syu"]
        );
    }

    #[test]
    fn dock_keyboard_cycles_and_maps_every_entry() {
        assert_eq!(dock_step(None, false), 0);
        assert_eq!(dock_step(None, true), DOCK.len() - 1);
        assert_eq!(dock_step(Some(DOCK.len() - 1), false), 0);
        assert_eq!(dock_step(Some(0), true), DOCK.len() - 1);
        assert!(matches!(dock_message("search"), Message::OpenSearch));
        assert!(matches!(dock_message("keys"), Message::ShowKeys));
        assert!(matches!(dock_message("store"), Message::Nav(Page::Store)));
        for (key, _, _) in DOCK.iter().skip(2) {
            if *key != "keys" {
                assert!(matches!(dock_message(key), Message::Nav(_)), "{key}");
            }
        }
    }

    use super::*;

    #[test]
    fn aur_detail_shows_the_pkgbuild_on_request() {
        let (mut s, _) = State::boot();
        let a = AppItem::from_value(
            &serde_json::json!({"id": "aur:spotify", "nm": "spotify"}),
            Source::Aur,
        )
        .unwrap();
        let _ = s.update(Message::Open(Box::new(a.clone())));
        let _ = crate::view::view(&s);
        let detail = serde_json::json!({
            "name": "spotify",
            "notes": ["ruft sudo auf", "prüft mindestens eine Quelle nicht per Prüfsumme (SKIP)"],
            "pkgbuild": "pkgname=spotify\nsha256sums=('SKIP')",
            "orphan": true, "votes": 4000, "popularity": 9.5,
            "makedepends": ["git"], "optional": ["ffmpeg"],
            "homepage": "https://www.spotify.com", "aurPage": "https://aur.archlinux.org/packages/spotify"
        });
        let _ = s.update(Message::Detail(a.id.clone(), Ok(detail)));
        assert!(!s.pkgbuild_open);
        let _ = crate::view::view(&s);
        let _ = s.update(Message::TogglePkgbuild);
        assert!(s.pkgbuild_open);
        let _ = crate::view::view(&s);
        let failed = serde_json::json!({"name": "spotify", "pkgbuildError": "Das AUR ist nicht erreichbar."});
        let _ = s.update(Message::Detail(a.id.clone(), Ok(failed)));
        let _ = crate::view::view(&s);
        let _ = s.update(Message::Open(Box::new(a)));
        assert!(!s.pkgbuild_open, "another detail page starts closed");
        assert_eq!(
            crate::i18n::backend(i18n::Lang::En, "ruft sudo auf"),
            "calls sudo"
        );
    }

    #[test]
    fn flathub_detail_shows_links_facts_and_end_of_life() {
        let (mut s, _) = State::boot();
        let a = AppItem::from_value(
            &serde_json::json!({"id": "org.gimp.GIMP", "nm": "GIMP"}),
            Source::Flathub,
        )
        .unwrap();
        let _ = s.update(Message::Open(Box::new(a.clone())));
        let detail = serde_json::json!({
            "name": "GIMP", "eol": true, "risk": 1, "permissions": [],
            "flathubPage": "https://flathub.org/apps/org.gimp.GIMP",
            "homepage": "https://www.gimp.org", "bugtracker": "http://not-https.example",
            "donation": ""
        });
        let _ = s.update(Message::Detail(a.id, Ok(detail)));
        for lang in i18n::Lang::ALL {
            s.cfg.lang = lang;
            let _ = crate::view::view(&s);
        }
        let _ = s.update(Message::LinkOpened(Err("Ungültiger Link.".into())));
        assert_eq!(s.toast.as_deref(), Some("Ungültiger Link."));
        let _ = s.update(Message::LinkOpened(Ok(())));
        assert_eq!(s.toast.as_deref(), Some(s.tr("toast.linkOpened").as_str()));
    }

    #[test]
    fn screenshots_load_once_and_are_dropped_with_the_page() {
        let (mut s, _) = State::boot();
        let a = AppItem::from_value(
            &serde_json::json!({"id": "org.gimp.GIMP", "nm": "GIMP"}),
            Source::Flathub,
        )
        .unwrap();
        let _ = s.update(Message::Open(Box::new(a.clone())));
        let detail = serde_json::json!({"name": "GIMP", "screenshots": [
            "https://dl.flathub.org/media/a.png",
            "https://dl.flathub.org/media/b.png",
            "https://evil.example/c.png"
        ]});
        let _ = s.update(Message::Detail(a.id.clone(), Ok(detail)));
        assert_eq!(s.shots.len(), 2, "only Flathub media hosts");
        let _ = crate::view::view(&s);
        let png = {
            // 1x1 PNG
            vec![
                0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0, 0, 0, 0x0d, 0x49, 0x48, 0x44,
                0x52, 0, 0, 0, 1, 0, 0, 0, 1, 8, 6, 0, 0, 0, 0x1f, 0x15, 0xc4, 0x89, 0, 0, 0, 0x0a,
                0x49, 0x44, 0x41, 0x54, 0x78, 0x9c, 0x63, 0, 1, 0, 0, 5, 0, 1, 0x0d, 0x0a, 0x2d,
                0xb4, 0, 0, 0, 0, 0x49, 0x45, 0x4e, 0x44, 0xae, 0x42, 0x60, 0x82,
            ]
        };
        let _ = s.update(Message::Icon(
            "https://dl.flathub.org/media/a.png".into(),
            Some(png),
        ));
        let _ = s.update(Message::Icon(
            "https://dl.flathub.org/media/b.png".into(),
            None,
        ));
        assert_eq!(
            s.shots,
            vec!["https://dl.flathub.org/media/a.png".to_string()]
        );
        let _ = crate::view::view(&s);
        let other = AppItem::from_value(
            &serde_json::json!({"id": "org.kde.krita", "nm": "Krita"}),
            Source::Flathub,
        )
        .unwrap();
        let _ = s.update(Message::Open(Box::new(other)));
        assert!(s.shots.is_empty());
        assert!(!s.icons.contains_key("https://dl.flathub.org/media/a.png"));
        let _ = s.update(Message::Icon(
            "https://dl.flathub.org/media/a.png".into(),
            Some(vec![1]),
        ));
        assert!(
            !s.icons.contains_key("https://dl.flathub.org/media/a.png"),
            "a late answer for a left page is dropped"
        );
    }

    #[test]
    fn installed_filter_matches_every_word() {
        let (mut s, _) = State::boot();
        let app = |id: &str, nm: &str, src| {
            AppItem::from_value(&serde_json::json!({"id": id, "nm": nm}), src).unwrap()
        };
        s.page = Page::Installed;
        s.installed.loaded = true;
        s.installed.apps = vec![
            app("org.kde.krita", "Krita", Source::Flathub),
            app("org.kde.kate", "Kate", Source::Flathub),
        ];
        s.installed.pkgs = (0..400)
            .map(|i| app(&format!("pkg{i}"), "", Source::Repo))
            .collect();
        let hits = |s: &State, q: &str| {
            filter_apps(&s.installed.apps, q).len() + filter_apps(&s.installed.pkgs, q).len()
        };
        assert_eq!(hits(&s, ""), 402);
        assert_eq!(hits(&s, "  KRITA "), 1);
        assert_eq!(hits(&s, "kde kat"), 1);
        assert_eq!(hits(&s, "kde pkg1"), 0);
        // Packages past the 300 shown rows are found as well.
        assert_eq!(hits(&s, "pkg399"), 1);
        for q in ["", "krita", "pkg399", "nothing-matches", "{q} 'x' ß"] {
            let _ = s.update(Message::InstFilter(q.into()));
            assert_eq!(s.inst_filter, q);
            for lang in i18n::Lang::ALL {
                s.cfg.lang = lang;
                let _ = crate::view::view(&s);
            }
        }
    }

    #[test]
    fn app_list_commands_never_confirm_for_the_user() {
        let p = std::path::Path::new("/home/a b/--yes.json");
        assert_eq!(
            backup_args(p).unwrap(),
            ["backup", "--force", "--", "/home/a b/--yes.json"]
        );
        let r = restore_args(p).unwrap();
        assert_eq!(r, ["restore", "--packages", "--", "/home/a b/--yes.json"]);
        let (mut s, _) = State::boot();
        // A cancelled dialog does nothing.
        let _ = s.update(Message::AppsBackupTo(None));
        let _ = s.update(Message::AppsRestoreFrom(None));
        assert!(s.toast.is_none());
        let _ = s.update(Message::AppsBackedUp(Ok(serde_json::json!({
            "path": "/home/me/apps.json", "flatpak": 3, "repo": 10, "aur": 2,
            "notes": ["Flatpak: x"]
        }))));
        let t = s.toast.clone().unwrap();
        assert!(
            t.contains("apps.json") && t.contains('3') && t.contains("12"),
            "{t}"
        );
        assert!(
            t.ends_with(" · Flatpak: x") && !t.contains("/home/me"),
            "{t}"
        );
    }

    #[test]
    fn aur_install_asks_to_confirm_the_pkgbuild_first() {
        let (mut s, _) = State::boot();
        let a = AppItem::from_value(
            &serde_json::json!({"id": "aur:spotify", "nm": "spotify"}),
            Source::Aur,
        )
        .unwrap();
        let _ = s.update(Message::Open(Box::new(a.clone())));
        let detail =
            serde_json::json!({"name": "spotify", "notes": ["ruft sudo auf"], "pkgbuild": "x"});
        let _ = s.update(Message::Detail(a.id.clone(), Ok(detail)));
        let _ = s.update(Message::Terminal(a.clone()));
        assert!(matches!(s.modal, Some(Modal::Aur { ok: false, .. })));
        for lang in i18n::Lang::ALL {
            s.cfg.lang = lang;
            let _ = crate::view::view(&s);
        }
        let _ = s.update(Message::Confirm);
        assert!(
            matches!(s.modal, Some(Modal::Aur { ok: false, .. })),
            "nothing runs before the box is ticked"
        );
        let _ = s.update(Message::AurConfirmToggle);
        assert!(matches!(s.modal, Some(Modal::Aur { ok: true, .. })));
        let _ = crate::view::view(&s);
        let _ = s.update(Message::AurShowPkgbuild);
        assert!(s.modal.is_none() && s.pkgbuild_open);
    }

    #[test]
    fn flathub_install_needs_checked_permissions() {
        let (mut s, _) = State::boot();
        let gimp = AppItem::from_value(
            &serde_json::json!({"id": "org.gimp.GIMP", "nm": "GIMP"}),
            Source::Flathub,
        )
        .unwrap();
        let _ = s.update(Message::AskInstall(vec![gimp.clone()]));
        assert!(matches!(s.modal, Some(Modal::Install(_))));
        if !LINUX {
            assert!(s.install_ready(), "no Flathub check on Windows");
            return;
        }
        assert!(!s.install_ready());
        let _ = crate::view::view(&s);
        let _ = s.update(Message::InstallConfirmToggle);
        let _ = s.update(Message::Confirm);
        assert!(
            matches!(s.modal, Some(Modal::Install(_))),
            "data still loading: nothing starts"
        );
        let info = serde_json::json!({"risk": 2, "license": "LicenseRef-proprietary", "free": false,
            "permissions": [{"key": "home", "risk": 2}, {"key": "network", "risk": 0}]});
        let _ = s.update(Message::InstallInfo(gimp.id.clone(), Ok(info)));
        let _ = s.update(Message::InstallInfo(
            "late.other.App".into(),
            Ok(serde_json::json!({})),
        ));
        assert_eq!(
            s.install_info.len(),
            1,
            "answers for other apps are dropped"
        );
        for lang in i18n::Lang::ALL {
            s.cfg.lang = lang;
            let _ = crate::view::view(&s);
        }
        assert!(s.install_ready());
        let _ = s.update(Message::InstallConfirmToggle);
        assert!(!s.install_ready());
        let _ = s.update(Message::AskInstall(vec![gimp.clone()]));
        assert!(!s.install_ok, "a new dialog starts unticked");
        let _ = s.update(Message::InstallInfo(
            gimp.id.clone(),
            Ok(serde_json::json!({"risk": 0})),
        ));
        let _ = s.update(Message::InstallConfirmToggle);
        let _ = s.update(Message::Confirm);
        assert!(matches!(s.modal, Some(Modal::Job { done: None, .. })));
        assert_eq!(
            s.job_launch.as_ref().map(|a| a.id.as_str()),
            Some("org.gimp.GIMP")
        );
        let _ = s.update(Message::JobDone(Ok(serde_json::json!({}))));
        let _ = crate::view::view(&s);
        let _ = s.update(Message::JobLaunch);
        assert!(s.modal.is_none() && s.job_launch.is_none());
    }

    #[test]
    fn system_status_drives_the_store_banner_and_flathub_setup() {
        use serde_json::json;
        let (mut s, _) = State::boot();
        let _ = s.update(Message::SysInfo(Ok(
            json!({"root": false, "flatpak": {"flatpak": true, "flathub": false}, "elevation": "unknown"}),
        )));
        if LINUX {
            assert_eq!(s.flathub_setup, FlathubSetup::Busy, "set up on its own");
            let _ = crate::view::view(&s);
            let _ = s.update(Message::FlathubSetupDone(Err("flatpak: error".into())));
            assert!(matches!(s.flathub_setup, FlathubSetup::Failed(_)));
            let _ = crate::view::view(&s);
            let _ = s.update(Message::FlathubSetup);
            assert_eq!(s.flathub_setup, FlathubSetup::Busy, "try again");
            let _ = s.update(Message::FlathubSetupDone(Ok(json!({}))));
            assert_eq!(s.flathub_setup, FlathubSetup::Idle);
            assert!(!s.flathub_missing());

            let _ = s.update(Message::SysInfo(Ok(json!({"flatpak": {"flatpak": false}}))));
            assert!(s.flatpak_missing());
            let _ = s.update(Message::PkgTools(Ok(json!({"pacman": true}))));
            let _ = crate::view::view(&s);

            let _ = s.update(Message::SysInfo(Ok(
                json!({"root": true, "flatpak": {"flatpak": true, "flathub": false}}),
            )));
            assert!(s.is_root());
            assert_eq!(s.flathub_setup, FlathubSetup::Idle, "never as root");
            let gimp = AppItem::from_value(
                &json!({"id": "org.gimp.GIMP", "nm": "GIMP"}),
                Source::Flathub,
            )
            .unwrap();
            let _ = s.update(Message::AskInstall(vec![gimp]));
            assert!(s.modal.is_none(), "installing is blocked as root");
            let _ = crate::view::view(&s);
        } else {
            let _ = s.update(Message::SysInfo(Ok(json!({"elevation": "elevated"}))));
            assert!(s.elevated());
        }
    }

    #[test]
    fn winget_install_shows_the_manifest_and_needs_a_confirmation() {
        let (mut s, _) = State::boot();
        let a = AppItem::from_value(
            &serde_json::json!({"id": "Mozilla.Firefox", "nm": "Firefox"}),
            Source::Winget,
        )
        .unwrap();
        let _ = s.update(Message::AskInstall(vec![a.clone()]));
        if s.is_root() {
            return;
        }
        assert!(!s.install_ready());
        let _ = crate::view::view(&s);
        let _ = s.update(Message::InstallInfo(
            a.id.clone(),
            Ok(serde_json::json!({"developer": "Mozilla", "version": "133.0", "license": "MPL-2.0", "userScope": false})),
        ));
        for lang in i18n::Lang::ALL {
            s.cfg.lang = lang;
            let _ = crate::view::view(&s);
        }
        let _ = s.update(Message::InstallConfirmToggle);
        assert!(s.install_ready());
        // A failed lookup still lets the user continue after ticking, as in the desktop app.
        let _ = s.update(Message::AskInstall(vec![a.clone()]));
        let _ = s.update(Message::InstallInfo(a.id, Err("winget: timeout".into())));
        let _ = crate::view::view(&s);
        let _ = s.update(Message::InstallConfirmToggle);
        assert!(s.install_ready());
    }

    #[test]
    fn job_output_keeps_the_last_lines() {
        let mut log = Vec::new();
        push_log(&mut log, "Installing 1/2…\r 10%\r 55%\n\nDone.\n");
        assert_eq!(log, ["Installing 1/2…", " 10%", " 55%", "Done."]);
        for i in 0..300 {
            push_log(&mut log, &format!("line {i}\n"));
        }
        assert_eq!(log.len(), 200);
        assert_eq!(log.last().map(String::as_str), Some("line 299"));

        let (mut s, _) = State::boot();
        s.modal = Some(Modal::Job {
            title: "x".into(),
            done: None,
        });
        let _ = s.update(Message::JobEvent(backend::JobEvent::Out(
            "Downloading runtime …\n".into(),
        )));
        assert_eq!(s.job_log, ["Downloading runtime …"]);
        let _ = crate::view::view(&s);
        let _ = s.update(Message::JobEvent(backend::JobEvent::Done(Ok(
            serde_json::json!({}),
        ))));
        assert!(matches!(
            s.modal,
            Some(Modal::Job {
                done: Some(Ok(_)),
                ..
            })
        ));
        let _ = crate::view::view(&s);
    }

    #[test]
    fn a_live_chain_reports_cli_output_and_the_result() {
        use iced::futures::{executor::block_on, StreamExt};
        // `sections` needs no network; the stream must end with Done.
        let events: Vec<_> = block_on(backend::chain_live(vec![args(&["sections"])]).collect());
        assert!(matches!(events.last(), Some(backend::JobEvent::Done(_))));
    }

    #[test]
    fn nav_keys_cover_all_pages() {
        assert_eq!(
            Page::Tag(TagKind::Flathub, "Game".into()).nav_key(),
            "store"
        );
        assert_eq!(Page::Category("dat").nav_key(), "cat:dat");
        assert_eq!(Page::Settings.nav_key(), "settings");
    }

    #[test]
    fn older_search_results_do_not_replace_newer_ones() {
        let (mut s, _) = State::boot();
        let found = |id: &str| vec![Ok(serde_json::json!({"items": [{"id": id, "nm": id}]}))];
        for q in ["gimp", "krita"] {
            s.store.query = q.into();
            let _ = s.update(Message::Submit);
        }
        let _ = s.update(Message::Searched("krita".into(), found("org.kde.krita")));
        let _ = s.update(Message::Searched("gimp".into(), found("org.gimp.GIMP")));
        let (q, items) = s.store.results.as_ref().expect("results");
        assert_eq!(q, "krita");
        assert_eq!(items[0].id, "org.kde.krita");
        assert!(!s.store.searching);
    }

    #[test]
    fn pending_updates_block_a_single_repo_install() {
        let (mut s, _) = State::boot();
        let a = AppItem::from_value(
            &serde_json::json!({"id": "pkg:extra/gimp", "nm": "gimp"}),
            Source::Repo,
        )
        .unwrap();
        assert_eq!(
            install_cmd(&a, &test_tools()).unwrap(),
            [
                "/usr/bin/sudo",
                "/usr/bin/pacman",
                "-S",
                "--needed",
                "--",
                "gimp"
            ]
        );
        let _ = s.update(Message::PkgChecked(a.clone(), Ok(true)));
        assert!(matches!(s.modal, Some(Modal::Partial)));
        let _ = s.update(Message::CloseModal);
        assert!(s.modal.is_none());
        // A failed check never counts as "no pending updates".
        let _ = s.update(Message::PkgChecked(a, Err("pacman failed".into())));
        assert!(s.modal.is_none());
        let toast = s.toast.clone().expect("the failed check is reported");
        assert!(toast.contains("pacman failed"), "{toast}");
    }

    #[test]
    fn pending_updates_block_an_aur_install_too() {
        let (mut s, _) = State::boot();
        let a = AppItem::from_value(
            &serde_json::json!({"id": "aur:spotify", "nm": "spotify"}),
            Source::Aur,
        )
        .unwrap();
        let cmd = install_cmd(&a, &test_tools()).unwrap();
        assert_eq!(cmd, ["/usr/bin/paru", "-S", "--needed", "--", "spotify"]);
        let _ = s.update(Message::PkgChecked(a, Ok(true)));
        assert!(matches!(s.modal, Some(Modal::Partial)));
    }

    #[test]
    fn protected_packages_are_checked_again_before_removal() {
        let (mut s, _) = State::boot();
        if s.is_root() {
            return;
        }
        let mut a = AppItem::from_value(
            &serde_json::json!({"id": "pkg:core/linux", "nm": "linux"}),
            Source::Repo,
        )
        .unwrap();
        a.installed = true;
        // No detail data with a "protected" flag: the list itself decides.
        let _ = s.update(Message::Terminal(a));
        let toast = s.toast.clone().expect("removal is refused");
        assert!(toast.contains("linux"), "{toast}");
    }

    #[test]
    fn hardware_check_refines_the_recommendation() {
        use serde_json::json;
        let (mut s, _) = State::boot();
        let rec = json!({"model": "qwen3:1.7b", "installed": true, "available_ram_mb": 900});
        s.ai = Some(vec![
            Ok(json!({"models": [{"name": "qwen3:1.7b"}]})),
            Ok(rec.clone()),
        ]);
        let _ = s.update(Message::AiHardware);
        assert!(s.ai_hw_busy);
        let hw = json!({
            "cpu_threads": 16, "ram_total_mb": 32000, "ram_available_mb": 20000,
            "gpus": [{"name": "AMD", "driver": "amdgpu", "vram_mb": 8176}],
            "recommendation": {"model": "qwen3:1.7b", "installed": true, "gpu_verified": true,
                "alternatives": [{"model": "phi4-mini:3.8b", "installed": false, "download_mb": 2500}]}
        });
        let _ = s.update(Message::AiHardwareDone(Ok(hw)));
        assert!(!s.ai_hw_busy);
        let shown = s.ai.as_ref().unwrap()[1].as_ref().unwrap();
        assert_eq!(shown["available_ram_mb"], 20000, "free RAM from the check");
        assert_eq!(shown["alternatives"][0]["model"], "phi4-mini:3.8b");

        // A failed check keeps the recommendation and only reports the error.
        let before = s.ai.clone();
        let _ = s.update(Message::AiHardwareDone(Err("Interner Fehler.".into())));
        assert_eq!(format!("{:?}", s.ai), format!("{before:?}"));

        // Every state of the page can be built: hardware, alternative offer,
        // a running and a finished trial.
        s.page = Page::Ai;
        let _ = s.update(Message::AiHardwareDone(Ok(json!({"gpus": []}))));
        let _ = crate::view::view(&s);
        let _ = s.update(Message::AiPullAsk(Some("phi4-mini:3.8b".into())));
        let _ = crate::view::view(&s);
        let _ = s.update(Message::AiTest("qwen3:1.7b".into()));
        let _ = crate::view::view(&s);
        let _ = s.update(Message::AiTestDone(
            "qwen3:1.7b".into(),
            Ok(json!({"ok": true, "ms": 1840})),
        ));
        let _ = crate::view::view(&s);
        let _ = s.update(Message::AiTestDone("qwen3:1.7b".into(), Err("x".into())));
        let _ = crate::view::view(&s);
    }

    #[test]
    fn only_one_trial_runs_at_a_time() {
        let (mut s, _) = State::boot();
        let _ = s.update(Message::AiTest("qwen3:1.7b".into()));
        let _ = s.update(Message::AiTest("qwen3:4b".into()));
        assert!(matches!(&s.ai_test, Some((m, None)) if m == "qwen3:1.7b"));
        let _ = s.update(Message::AiTestDone(
            "qwen3:1.7b".into(),
            Ok(serde_json::json!({"ok": false, "ms": 5})),
        ));
        assert!(matches!(&s.ai_test, Some((_, Some(Ok(_))))));
        // Once done, another model can be tried.
        let _ = s.update(Message::AiTest("qwen3:4b".into()));
        assert!(matches!(&s.ai_test, Some((m, None)) if m == "qwen3:4b"));
    }

    #[test]
    fn tab_in_the_store_search_asks_the_ai() {
        let (mut s, _) = State::boot();
        s.cfg.nav = config::Nav::Dock;
        // An earlier conversation is replaced, as in the desktop app.
        s.ai_turns
            .push(("old".into(), serde_json::json!({"ai": "ok"})));
        s.store.query = "  photo editor ".into();
        let _ = s.update(Message::TabKey(false, true));
        assert!(matches!(s.page, Page::Ai));
        assert!(s.ai_busy);
        assert_eq!(s.ai_last_q, "photo editor");
        assert!(s.ai_turns.is_empty());
        assert!(s.dock_focus.is_none());

        // Shift+Tab, an empty search or another focused field: the dock as before.
        let _ = s.update(Message::TabKey(true, true));
        assert_eq!(s.dock_focus, Some(DOCK.len() - 1));
        s.dock_focus = None;
        let _ = s.update(Message::TabKey(false, false));
        assert_eq!(s.dock_focus, Some(0));
        s.dock_focus = None;
        s.store.query.clear();
        let _ = s.update(Message::TabKey(false, true));
        assert_eq!(s.dock_focus, Some(0));
    }

    #[test]
    fn a_late_answer_for_another_tag_is_dropped() {
        let (mut s, _) = State::boot();
        let page = |id: &str| {
            Ok(serde_json::json!({"items": [{"id": id, "nm": id}], "page": 1, "pages": 2}))
        };
        let _ = s.update(Message::OpenTag(TagKind::Flathub, "Game".into()));
        let _ = s.update(Message::OpenTag(TagKind::Flathub, "Graphics".into()));
        let _ = s.update(Message::TagLoaded(
            1,
            false,
            page("com.valvesoftware.Steam"),
        ));
        assert!(s.tag.items.is_empty() && s.tag.loading);
        let _ = s.update(Message::TagLoaded(2, false, page("org.gimp.GIMP")));
        assert_eq!(s.tag.items[0].id, "org.gimp.GIMP");
        let _ = s.update(Message::TagMore);
        let _ = s.update(Message::TagMore);
        assert_eq!(s.tag_req, 3, "a second click while loading sends nothing");
    }

    fn item(v: serde_json::Value) -> AppItem {
        AppItem::from_value(&v, Source::Winget).unwrap()
    }

    #[test]
    fn commands_are_split_by_source() {
        let list = vec![
            item(serde_json::json!({"id": "Mozilla.Firefox", "source": "winget"})),
            item(
                serde_json::json!({"id": "scoop:extras/everything", "name": "everything", "source": "scoop"}),
            ),
            item(serde_json::json!({"id": "choco:git", "name": "git", "source": "choco"})),
            item(serde_json::json!({"id": "VideoLAN.VLC", "source": "winget"})),
            item(serde_json::json!({"id": "pkg:extra/gimp", "name": "gimp", "source": "repo"})),
        ];
        let s = |v: &[&str]| args(v);
        assert_eq!(
            install_cmds(&list),
            vec![
                s(&["install", "Mozilla.Firefox", "VideoLAN.VLC", "--yes"]),
                s(&["scoop", "install", "extras/everything", "--yes"]),
                s(&["choco", "install", "git", "--yes"]),
            ]
        );
        assert_eq!(
            update_cmds(&list[1..2]),
            vec![s(&["scoop", "update", "everything", "--yes"])]
        );
        assert_eq!(
            remove_args(&list[2]),
            s(&["choco", "remove", "git", "--yes"])
        );
        assert_eq!(
            remove_args(&list[0]),
            s(&["remove", "Mozilla.Firefox", "--yes"])
        );
        assert_eq!(
            State::detail_args(&list[1]),
            s(&["scoop", "detail", "extras/everything"])
        );
    }

    #[test]
    fn optional_sources_only_add_notes() {
        let l = lists(vec![
            Ok(serde_json::json!({"items": [{"id": "A.B", "source": "winget"}]})),
            Err("Scoop ist nicht installiert.".into()),
        ]);
        assert_eq!(l.apps.len(), 1);
        assert!(l.error.is_none());
        if !LINUX {
            assert_eq!(l.notes.len(), 1);
        }
    }

    #[test]
    fn summary_prefers_message() {
        assert_eq!(summarize(&serde_json::json!({"message": "ok"})), "ok");
        assert_eq!(
            summarize(&serde_json::json!({"installed": ["a", "b"]})),
            "a, b"
        );
    }
}
