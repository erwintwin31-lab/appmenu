//! Appmenu native beta: the Appmenu design rebuilt in pure Rust with iced,
//! without a WebView. All store functions use the same backend as the CLI and
//! the desktop app.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod backend;
mod config;
mod i18n;
mod icons;
mod model;
mod theme;
mod view;

use backend::{args, call, call_all};
use config::Config;
use i18n::{t, tf, Lang};
use iced::animation::{Animation, Easing};
use iced::time::{Duration, Instant};
use iced::widget::{image, operation};
use iced::{keyboard, system, window, Size, Subscription, Task, Theme};
use model::{AppItem, Source};
use serde_json::Value;
use std::collections::HashMap;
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
pub const SEARCH_ID: &str = "store-search";
pub const MAIN_ID: &str = "main-scroll";
pub const LIMIT: usize = 5;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TagKind {
    Flathub,
    Group,
    Keyword,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Page {
    Store,
    App(Box<AppItem>),
    Tag(TagKind, String),
    Installed,
    Updates,
    Ai,
    Home,
    All,
    Favorites,
    Category(&'static str),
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
            Page::Home => "home",
            Page::All => "all",
            Page::Favorites => "fav",
            Page::Category("inst") => "cat:inst",
            Page::Category("dat") => "cat:dat",
            Page::Category("pruef") => "cat:pruef",
            Page::Category(_) => "cat:sys",
            Page::Settings => "settings",
        }
    }
}

#[derive(Debug, Clone)]
pub enum Modal {
    Install(Vec<AppItem>),
    Remove(AppItem),
    Job {
        title: String,
        done: Option<Result<String, String>>,
    },
    Keys,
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
    OpenTag(TagKind, String),
    TagLoaded(bool, Result<Value, String>),
    TagMore,
    Toggle(String),
    AskInstall(Vec<AppItem>),
    InstallSelected,
    AskRemove(AppItem),
    Confirm,
    CloseModal,
    JobDone(Result<Value, String>),
    Launch(AppItem),
    Launched(String, Result<Value, String>),
    Terminal(AppItem),
    SystemUpdate,
    Installed(Vec<Result<Value, String>>),
    Updates(Vec<Result<Value, String>>),
    Ai(Vec<Result<Value, String>>),
    SetSurface(Surface),
    SetAppearance(Appearance),
    SetAccent(String),
    SetLang(Lang),
    SetAur(bool),
    SetMotion(bool),
    ToggleLight,
    SystemMode(iced::theme::Mode),
    Frame(Instant),
    Resized(Size),
    Key(keyboard::Key, keyboard::Modifiers),
    ShowKeys,
}

#[derive(Default)]
pub struct StoreState {
    pub section: String,
    pub browse: HashMap<String, Vec<AppItem>>,
    pub loading: bool,
    pub query: String,
    pub results: Option<(String, Vec<AppItem>)>,
    pub searching: bool,
    pub src: Option<Source>,
    pub selected: Vec<AppItem>,
    pub error: Option<String>,
}

#[derive(Default)]
pub struct TagState {
    pub items: Vec<AppItem>,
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
}

pub struct State {
    pub cfg: Config,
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
    pub tag: TagState,
    pub installed: Lists,
    pub updates: Lists,
    pub ai: Option<Vec<Result<Value, String>>>,
    pub icons: HashMap<String, Option<image::Handle>>,
    pub width: f32,
    pub user: String,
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
            tag: TagState::default(),
            installed: Lists::default(),
            updates: Lists::default(),
            ai: None,
            icons: HashMap::new(),
            width: 1190.0,
            user: format!("{user} @ {}", hostname()),
        };
        let first = s.load_section("popular".into());
        (
            s,
            Task::batch([first, system::theme().map(Message::SystemMode)]),
        )
    }

    pub fn light(&self) -> bool {
        match self.cfg.appearance {
            Appearance::Light => true,
            Appearance::Dark => false,
            Appearance::System => !self.system_dark,
        }
    }

    pub fn pal(&self) -> Pal {
        Pal::new(self.cfg.surface, self.light(), &self.cfg.accent)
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
        self.toast = Some(msg.into());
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
            _ => Task::none(),
        };
        Task::batch([scroll, load])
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
        if !LINUX || self.store.browse.contains_key(&section) {
            return Task::none();
        }
        self.store.loading = true;
        let s2 = section.clone();
        Task::perform(call(args(&["browse", &section])), move |r| {
            Message::Browse(s2.clone(), r)
        })
    }

    fn load_installed(&mut self) -> Task<Message> {
        if !LINUX {
            return Task::none();
        }
        self.installed.loading = true;
        Task::perform(
            call_all(vec![args(&["list"]), args(&["pkg", "list"])]),
            Message::Installed,
        )
    }

    fn load_updates(&mut self) -> Task<Message> {
        if !LINUX {
            return Task::none();
        }
        self.updates.loading = true;
        Task::perform(
            call_all(vec![args(&["updates"]), args(&["pkg", "updates"])]),
            Message::Updates,
        )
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
            _ => args(&["detail", &a.id]),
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
                self.store.error = None;
                let mut cmds = vec![args(&["search", &q])];
                if LINUX {
                    let mut p = args(&["pkg", "search", &q]);
                    if self.cfg.aur {
                        p.push("--aur".into());
                    }
                    cmds.push(p);
                }
                let q2 = q.clone();
                return Task::perform(call_all(cmds), move |r| Message::Searched(q2.clone(), r));
            }
            Message::Src(s) => self.store.src = s,
            Message::Browse(section, r) => {
                self.store.loading = false;
                match r {
                    Ok(v) => {
                        let items = AppItem::list(&v, Source::Flathub);
                        let t = self.icon_tasks(&items);
                        self.store.browse.insert(section, items);
                        return t;
                    }
                    Err(e) => self.store.error = Some(e),
                }
            }
            Message::Searched(q, results) => {
                self.store.searching = false;
                let mut items = Vec::new();
                let mut errors = Vec::new();
                for (i, r) in results.into_iter().enumerate() {
                    match r {
                        Ok(v) => items.extend(AppItem::list(
                            &v,
                            if LINUX && i == 0 {
                                Source::Flathub
                            } else if LINUX {
                                Source::Repo
                            } else {
                                Source::Winget
                            },
                        )),
                        Err(e) => errors.push(e),
                    }
                }
                if items.is_empty() && !errors.is_empty() {
                    self.store.error = Some(errors.join(" · "));
                }
                let t = self.icon_tasks(&items);
                self.store.results = Some((q, items));
                self.store.src = None;
                return Task::batch([t, self.go(Page::Store, false)]);
            }
            Message::Icon(url, bytes) => {
                self.icons.insert(url, bytes.map(image::Handle::from_bytes));
            }
            Message::Open(a) => {
                self.detail = None;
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
                    if let Ok(v) = &r {
                        if let Some(u) = v.get("icon").and_then(Value::as_str) {
                            let a = AppItem::from_value(
                                &serde_json::json!({"id": id, "icon": u}),
                                Source::Flathub,
                            );
                            let t = self.icon_tasks(a.iter());
                            self.detail = Some(r);
                            return t;
                        }
                    }
                    self.detail = Some(r);
                }
            }
            Message::OpenTag(kind, name) => {
                self.tag = TagState {
                    loading: true,
                    page: 1,
                    ..Default::default()
                };
                let cmd = Self::tag_args(kind, &name, 1);
                let t = self.go(Page::Tag(kind, name), true);
                return Task::batch([
                    t,
                    Task::perform(call(cmd), |r| Message::TagLoaded(false, r)),
                ]);
            }
            Message::TagMore => {
                if let Page::Tag(kind, name) = self.page.clone() {
                    self.tag.loading = true;
                    let cmd = Self::tag_args(kind, &name, self.tag.page + 1);
                    return Task::perform(call(cmd), |r| Message::TagLoaded(true, r));
                }
            }
            Message::TagLoaded(append, r) => {
                self.tag.loading = false;
                match r {
                    Ok(v) => {
                        let def = if matches!(self.page, Page::Tag(TagKind::Flathub, _)) {
                            Source::Flathub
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
            Message::AskInstall(list) => self.open_modal(Modal::Install(list)),
            Message::AskRemove(a) => self.open_modal(Modal::Remove(a)),
            Message::Confirm => match self.modal.clone() {
                Some(Modal::Install(list)) => {
                    let title = if list.len() == 1 {
                        self.trf("modal.installOne", &[("name", &list[0].title)])
                    } else {
                        self.trf("modal.installTitle", &[("n", &list.len().to_string())])
                    };
                    let mut cmd = args(&["install"]);
                    cmd.extend(list.iter().map(|a| a.id.clone()));
                    cmd.push("--yes".into());
                    self.open_modal(Modal::Job { title, done: None });
                    return Task::perform(call(cmd), Message::JobDone);
                }
                Some(Modal::Remove(a)) => {
                    let title = self.trf("modal.removeTitle", &[("name", &a.title)]);
                    self.open_modal(Modal::Job { title, done: None });
                    return Task::perform(
                        call(args(&["remove", &a.id, "--yes"])),
                        Message::JobDone,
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
                    self.store.browse.clear();
                    let sec = self.store.section.clone();
                    let mut tasks = vec![self.load_section(sec)];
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
            Message::Terminal(a) => self.terminal_pkg(&a),
            Message::SystemUpdate => {
                let cmd = if which("paru") {
                    args(&["paru", "-Syu"])
                } else {
                    args(&["sudo", "pacman", "-Syu"])
                };
                self.terminal(&cmd);
            }
            Message::Installed(r) => {
                self.installed = lists(r);
            }
            Message::Updates(r) => {
                self.updates = lists(r);
            }
            Message::Ai(r) => self.ai = Some(r),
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
            Message::SetMotion(on) => {
                self.cfg.motion = on;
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
            Message::Key(key, mods) => {
                use keyboard::key::Named;
                match key.as_ref() {
                    keyboard::Key::Named(Named::Escape) => return self.update(Message::Back),
                    keyboard::Key::Character("k") if mods.command() => {
                        let t = self.go(Page::Store, true);
                        return Task::batch([t, operation::focus(SEARCH_ID)]);
                    }
                    keyboard::Key::Character("?") => self.open_modal(Modal::Keys),
                    _ => {}
                }
            }
            Message::ShowKeys => self.open_modal(Modal::Keys),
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

    fn terminal_pkg(&mut self, a: &AppItem) {
        if !backend::valid_pkg_name(&a.name) {
            return;
        }
        let cmd = match (a.source, a.installed) {
            (_, true) => args(&["sudo", "pacman", "-Rs", "--", &a.name]),
            (Source::Aur, false) => {
                let helper = if which("paru") { "paru" } else { "yay" };
                args(&[helper, "-S", "--", &a.name])
            }
            _ => args(&["sudo", "pacman", "-S", "--needed", "--", &a.name]),
        };
        self.terminal(&cmd);
    }

    /// Items currently shown on the store page, after the source filter.
    pub fn visible_items(&self) -> Vec<AppItem> {
        let all = match &self.store.results {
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

fn which(bin: &str) -> bool {
    std::env::var_os("PATH")
        .map(|p| std::env::split_paths(&p).any(|d| d.join(bin).is_file()))
        .unwrap_or(false)
}

fn lists(r: Vec<Result<Value, String>>) -> Lists {
    let mut l = Lists {
        loaded: true,
        ..Default::default()
    };
    let mut it = r.into_iter();
    match it.next() {
        Some(Ok(v)) => l.apps = AppItem::list(&v, Source::Flathub),
        Some(Err(e)) => l.error = Some(e),
        None => {}
    }
    if let Some(Ok(v)) = it.next() {
        l.pkgs = AppItem::list(&v, Source::Repo);
    }
    l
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

fn main() -> iced::Result {
    iced::application(State::boot, State::update, view::view)
        .title(|_: &State| "Appmenu (Native Beta)".to_string())
        .theme(State::theme)
        .subscription(State::subscription)
        .window_size(Size::new(1190.0, 840.0))
        .window(window::Settings {
            min_size: Some(Size::new(760.0, 520.0)),
            size: Size::new(1190.0, 840.0),
            ..Default::default()
        })
        .antialiasing(true)
        .run()
}

#[cfg(test)]
mod tests {
    use super::*;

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
    fn summary_prefers_message() {
        assert_eq!(summarize(&serde_json::json!({"message": "ok"})), "ok");
        assert_eq!(
            summarize(&serde_json::json!({"installed": ["a", "b"]})),
            "a, b"
        );
    }
}
