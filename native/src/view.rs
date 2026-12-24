//! All screens, 1:1 after the web layout (header, sidebar, main, footer).
use crate::config::{Nav, CORNERS, DENSITY, NUMBERS};
use crate::model::{AppItem, Source};
use crate::theme::{self as th, Pal, Surface, ACCENTS};
use crate::{
    dock_message, is_main_category, sections, Message, Modal, Page, SettingsTab, State, TagKind,
    DOCK, DOCK_ID, LIMIT, LINUX, MAIN_ID, SEARCH_ID, SECTIONS, TABS_ID,
};
use iced::widget::{
    button, center, column, container, image, mouse_area, opaque, progress_bar, row, scrollable,
    slider, space, stack, svg, text, text_input, toggler, tooltip, Column, Row,
};
use iced::{font, Alignment, Color, Element, Fill, Font, Length, Padding};
use serde_json::Value;
use std::cell::RefCell;
use std::collections::HashMap;

type El<'a> = Element<'a, Message>;

const BOLD: Font = Font {
    weight: font::Weight::Bold,
    ..Font::DEFAULT
};
const SEMI: Font = Font {
    weight: font::Weight::Semibold,
    ..Font::DEFAULT
};

thread_local! {
    static SVGS: RefCell<HashMap<&'static str, svg::Handle>> = RefCell::new(HashMap::new());
}

fn handle(name: &'static str) -> svg::Handle {
    SVGS.with(|m| {
        m.borrow_mut()
            .entry(name)
            .or_insert_with(|| {
                let doc = format!(
                    r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">{}</svg>"#,
                    crate::icons::path(name)
                );
                svg::Handle::from_memory(doc.into_bytes())
            })
            .clone()
    })
}

fn ico<'a>(name: &'static str, size: f32, color: Color) -> El<'a> {
    svg(handle(name))
        .width(size)
        .height(size)
        .style(th::tint(color))
        .into()
}

fn label<'a>(s: impl text::IntoFragment<'a>, size: f32, color: Color) -> text::Text<'a> {
    text(s).size(size).color(color)
}

fn clip(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        format!(
            "{}…",
            s.chars()
                .take(max.saturating_sub(1))
                .collect::<String>()
                .trim_end()
        )
    }
}

fn kbd<'a>(p: Pal, s: &'a str) -> El<'a> {
    container(label(s, 12.0, p.mute).font(Font::MONOSPACE))
        .padding([2, 7])
        .style(move |_: &iced::Theme| container::Style {
            border: iced::Border {
                color: p.line,
                width: 1.0,
                radius: 6.0.into(),
            },
            ..Default::default()
        })
        .into()
}

fn h1<'a>(p: Pal, s: String) -> El<'a> {
    label(s, 30.0, p.text).font(BOLD).into()
}

fn h2<'a>(p: Pal, s: String) -> El<'a> {
    label(s, 16.0, p.text).font(BOLD).into()
}

fn mute<'a>(p: Pal, s: String) -> El<'a> {
    label(s, 14.5, p.mute).into()
}

fn eye<'a>(p: Pal, s: String) -> El<'a> {
    label(s.to_uppercase(), 11.5, p.mute).into()
}

fn note<'a>(p: Pal, kind: &'static str, s: String) -> El<'a> {
    container(label(s, 13.5, p.text))
        .padding([12, 14])
        .width(Fill)
        .style(th::note(p, kind))
        .into()
}

fn chip_tag<'a>(p: Pal, kind: &'static str, icon: Option<&'static str>, s: String) -> El<'a> {
    let fg = match kind {
        "ok" => p.at,
        "warn" => th::hex("#e0a43a"),
        "repo" => th::hex("#7cb7ff"),
        "aur" => th::hex("#f6c453"),
        _ => p.mute,
    };
    let mut r = row![].spacing(3).align_y(Alignment::Center);
    if let Some(i) = icon {
        r = r.push(ico(i, 11.0, fg));
    }
    // Fixed height with centered content: chips with and without an icon stay level.
    container(r.push(label(s, 11.0, fg).line_height(1.0)))
        .height(20)
        .padding([0, 8])
        .align_y(Alignment::Center)
        .style(th::tag(p, kind))
        .into()
}

fn spinner_text<'a>(p: Pal, s: String) -> El<'a> {
    row![ico("circ", 14.0, p.at), label(s, 14.0, p.mute)]
        .spacing(8)
        .align_y(Alignment::Center)
        .into()
}

fn primary<'a>(p: Pal, s: String, msg: Option<Message>) -> El<'a> {
    button(label(s, 14.0, Color::WHITE).font(SEMI))
        .padding([10, 18])
        .style(th::primary(p))
        .on_press_maybe(msg)
        .into()
}

fn secondary<'a>(p: Pal, s: String, msg: Option<Message>) -> El<'a> {
    button(label(s, 14.0, p.text))
        .padding([10, 18])
        .style(th::secondary(p))
        .on_press_maybe(msg)
        .into()
}

// ---- frame ---------------------------------------------------------------

pub fn view(s: &State) -> El<'_> {
    let p = s.pal();
    let t_page = s.page_anim.interpolate(0.0f32, 1.0, s.now);
    let middle: El<'_> = match s.cfg.nav {
        Nav::Dock => {
            // Keep the last content clear of the floating dock.
            stack![
                container(main(s, p, t_page)).height(Fill).padding(Padding {
                    bottom: DOCK_SPACE,
                    ..Padding::ZERO
                }),
                container(dock(s, p))
                    .width(Fill)
                    .height(Fill)
                    .align_x(Alignment::Center)
                    .align_y(Alignment::End)
                    .padding(Padding {
                        bottom: 14.0,
                        left: 12.0,
                        right: 12.0,
                        ..Padding::ZERO
                    })
            ]
            .height(Fill)
            .into()
        }
        Nav::Sidebar | Nav::Rail => row![sidebar(s, p), vline(p), main(s, p, t_page)]
            .height(Fill)
            .into(),
        // Tab bar above or below the content (themes.css data-tabs=bar/bottom).
        Nav::Bar => column![tab_bar(s, p), hline(p), main(s, p, t_page)]
            .height(Fill)
            .into(),
        Nav::Bottom => column![main(s, p, t_page), hline(p), tab_bar(s, p)]
            .height(Fill)
            .into(),
    };
    let mut content = column![header(s, p), hline(p), middle];
    if s.cfg.look.footer {
        content = content.push(hline(p)).push(footer(s, p));
    }
    let win = container(content)
        .width(Fill)
        .height(Fill)
        .style(th::window(p));
    let base = container(win)
        .width(Fill)
        .height(Fill)
        .style(th::backdrop(p));
    let mut layers = stack![base].width(Fill).height(Fill);
    if let Some(m) = &s.modal {
        layers = layers.push(modal(s, p, m));
    }
    if let Some(msg) = &s.toast {
        let t = s.toast_anim.interpolate(0.0f32, 1.0, s.now);
        let toast = container(label(msg.clone(), 13.5, p.text).color(Color { a: t, ..p.text }))
            .padding([11, 18])
            .max_width(560)
            .style(th::toast(p, t));
        layers = layers.push(
            container(toast)
                .width(Fill)
                .height(Fill)
                .align_x(Alignment::Center)
                .align_y(Alignment::End)
                .padding(Padding {
                    bottom: 50.0 - 16.0 * (1.0 - t)
                        + if s.cfg.nav == Nav::Dock {
                            DOCK_SPACE
                        } else {
                            0.0
                        },
                    ..Padding::ZERO
                }),
        );
    }
    layers.into()
}

/// Settings → Design: KDE glass (#241). A switch when a KWin blur effect
/// covers Appmenu, otherwise what is missing.
fn kde_glass(s: &State, p: Pal) -> El<'_> {
    use crate::blur::Blur;
    let note = |key: &str, effect: &str| label(s.trf(key, &[("effect", effect)]), 12.5, p.mute);
    match &s.blur {
        Blur::Effect {
            name, covers: true, ..
        } => {
            let mut c = column![
                toggler(s.cfg.blur)
                    .label(s.tr("design.blur"))
                    .on_toggle(Message::SetBlur),
                note("design.blurOn", name),
            ]
            .spacing(8);
            if s.cfg.blur && !p.glass {
                c = c.push(label(s.tr("design.blurOpaque"), 12.5, p.mute));
            }
            c.into()
        }
        Blur::Effect { name, .. } => note("design.blurNotCovered", name).into(),
        Blur::NoEffect => note("design.blurNoEffect", "").into(),
        Blur::NotKde => note("design.blurOther", "").into(),
    }
}

/// Height kept free below the content while the dock is shown.
const DOCK_SPACE: f32 = 92.0;

/// The labelled dock: icons with short, always visible labels.
fn dock(s: &State, p: Pal) -> El<'_> {
    let current = s.page.nav_key();
    // Narrow windows: tighter entries so long labels still fit.
    let pad: u16 = if s.width < 900.0 { 6 } else { 12 };
    let item = |index: usize| -> El<'_> {
        let (key, icon, label_key) = DOCK[index];
        let on = current == key;
        let focused = s.dock_focus == Some(index);
        button(
            column![
                ico(icon, 20.0, if on { p.text } else { p.mute }),
                label(s.tr(label_key), 11.5, p.text)
            ]
            .spacing(4)
            .align_x(Alignment::Center),
        )
        .width(Length::Shrink)
        .padding([8, pad])
        .style(th::dock_item(p, on, focused))
        .on_press(dock_message(key))
        .into()
    };
    let bar = Row::with_children((0..DOCK.len()).map(item))
        .spacing(4)
        .align_y(Alignment::Center);
    // Long translations or small windows: scroll sideways instead of cutting
    // entries off. Labels stay visible either way.
    let bar = scrollable(bar)
        .direction(scrollable::Direction::Horizontal(
            scrollable::Scrollbar::new().width(3).scroller_width(3),
        ))
        .id(DOCK_ID)
        .width(Length::Shrink);
    // A vertical wheel does not move a sideways list by itself; translate it.
    let bar = mouse_area(bar).on_scroll(|delta| {
        Message::DockWheel(match delta {
            iced::mouse::ScrollDelta::Lines { y, .. } => -y * 60.0,
            iced::mouse::ScrollDelta::Pixels { y, .. } => -y,
        })
    });
    container(bar).padding(6).style(th::dock(p)).into()
}

fn hline<'a>(p: Pal) -> El<'a> {
    container(space())
        .width(Fill)
        .height(1)
        .style(th::divider(p))
        .into()
}

fn vline<'a>(p: Pal) -> El<'a> {
    container(space())
        .width(1)
        .height(Fill)
        .style(th::divider(p))
        .into()
}

fn header(s: &State, p: Pal) -> El<'_> {
    // Layout → Areas: the logo icon and the platform subtitle can be hidden.
    let mut logo = row![].spacing(10).align_y(Alignment::Center);
    if s.cfg.look.logo {
        logo = logo.push(ico("grid", 26.0, p.at));
    }
    let logo = logo.push(label("appmenu", 17.0, p.text).font(BOLD));
    let sub = row![
        container(space()).width(1).height(20).style(th::divider(p)),
        label(if LINUX { "Linux" } else { "Windows" }, 13.0, p.mute)
    ]
    .spacing(14)
    .align_y(Alignment::Center);
    let loc = row![
        ico("lap", 15.0, p.mute),
        label(s.trf("status.local", &[("user", &s.user)]), 12.5, p.mute)
    ]
    .spacing(8)
    .align_y(Alignment::Center);
    let ib = |icon: &'static str, msg: Message| {
        button(center(ico(icon, 20.0, p.mute)))
            .width(36)
            .height(36)
            .padding(0)
            .style(th::icon_button(p))
            .on_press(msg)
    };
    let sub: El<'_> = if s.cfg.look.subtitle {
        sub.into()
    } else {
        space().width(0).into()
    };
    // Linux: open the bundled CLI in a terminal, as in the desktop app.
    let cli: El<'_> = if LINUX {
        button(center(label("CLI", 12.5, p.mute).font(BOLD)))
            .width(42)
            .height(36)
            .padding(0)
            .style(th::icon_button(p))
            .on_press(Message::OpenCli)
            .into()
    } else {
        space().width(0).into()
    };
    let bar = row![
        logo,
        sub,
        space::horizontal(),
        loc,
        ib(if s.light() { "circ" } else { "sun" }, Message::ToggleLight),
        cli,
        ib("sl", Message::Nav(Page::Settings)),
    ]
    .spacing(14)
    .align_y(Alignment::Center)
    .padding([0, 24]);
    container(bar)
        .height(s.cfg.look.get("hh") as f32)
        .align_y(Alignment::Center)
        .into()
}

fn footer(s: &State, p: Pal) -> El<'_> {
    let theme = s.tr(&format!("theme.{}", s.cfg.surface.key()));
    container(
        row![
            container(label(s.tr("foot.left"), 12.5, p.mute)).width(Fill),
            label(s.tr("foot.mid"), 12.5, p.mute),
            container(label(theme, 12.5, p.mute))
                .width(Fill)
                .align_x(Alignment::End),
        ]
        .align_y(Alignment::Center),
    )
    .height(36)
    .padding([0, 22])
    .align_y(Alignment::Center)
    .into()
}

/// One entry of the navigation, shared by the sidebar, the icon rail and the
/// tab bars (same order as the web app's nav). Built per frame and used at
/// once, so the size of the Message inside does not matter.
#[allow(clippy::large_enum_variant)]
enum NavEntry {
    Item {
        key: &'static str,
        icon: &'static str,
        name: String,
        count: Option<usize>,
        hint: Option<&'static str>,
        msg: Message,
    },
    Label(String),
    Grow,
}

fn nav_entries(s: &State) -> Vec<NavEntry> {
    let item = |key, icon, name: String, count: Option<usize>, page: Page| NavEntry::Item {
        key,
        icon,
        name,
        count,
        hint: None,
        msg: Message::Nav(page),
    };
    let inst = s.installed.apps.len() + s.installed.pkgs.len();
    let upd = s.updates.apps.len() + s.updates.pkgs.len();
    vec![
        item("store", "store", s.tr("nav.store"), None, Page::Store),
        NavEntry::Item {
            key: "search",
            icon: "search",
            name: s.tr("nav.search"),
            count: None,
            hint: Some("Ctrl K"),
            msg: Message::OpenSearch,
        },
        item(
            "installed",
            "box",
            s.tr("nav.installed"),
            Some(inst),
            Page::Installed,
        ),
        item(
            "updates",
            "up",
            s.tr("nav.updates"),
            Some(upd),
            Page::Updates,
        ),
        item("ai", "spark", s.tr("nav.ai"), None, Page::Ai),
        item("run", "play", s.tr("run.nav"), None, Page::Run),
        NavEntry::Label(s.tr("nav.home")),
        item("home", "home", s.tr("nav.home"), None, Page::Home),
        item(
            "all",
            "grid",
            s.tr("nav.all"),
            Some(FEATURES.len()),
            Page::All,
        ),
        item(
            "fav",
            "star",
            s.tr("nav.favorites"),
            Some(PINNED.len()),
            Page::Favorites,
        ),
        NavEntry::Label(s.tr("nav.categories")),
        item(
            "cat:inst",
            "box",
            s.tr("cat.inst"),
            None,
            Page::Category("inst"),
        ),
        item(
            "cat:dat",
            "file",
            s.tr("cat.dat"),
            None,
            Page::Category("dat"),
        ),
        item(
            "cat:pruef",
            "shield",
            s.tr("cat.pruef"),
            None,
            Page::Category("pruef"),
        ),
        item(
            "cat:sys",
            "lock",
            s.tr("cat.sys"),
            None,
            Page::Category("sys"),
        ),
        NavEntry::Grow,
        item("settings", "sl", s.tr("nav.settings"), None, Page::Settings),
        NavEntry::Item {
            key: "keys",
            icon: "kb",
            name: s.tr("nav.shortcuts"),
            count: None,
            hint: Some("?"),
            msg: Message::ShowKeys,
        },
    ]
}

/// Highlight strength of an entry (animated for pages, none for actions).
fn nav_on(s: &State, key: &str) -> f32 {
    s.nav_anim
        .get(key)
        .map(|a| a.interpolate(0.0f32, 1.0, s.now))
        .unwrap_or(0.0)
}

/// Sidebar with labels and counts, or (Nav::Rail) a 64 px rail with icons only
/// and the name as a tooltip (themes.css .ed-icons).
fn sidebar(s: &State, p: Pal) -> El<'_> {
    let rail = s.cfg.nav == Nav::Rail;
    let current = s.page.nav_key();
    // Entries above the spacer scroll when they do not fit (small window,
    // long labels); the ones below it (settings, shortcuts) stay at the bottom.
    let mut top: Vec<El<'_>> = Vec::new();
    let mut bottom: Vec<El<'_>> = Vec::new();
    let mut below = false;
    for e in nav_entries(s) {
        let col = if below { &mut bottom } else { &mut top };
        match e {
            NavEntry::Item {
                key,
                icon,
                name,
                count,
                hint,
                msg,
            } => {
                let selected = current == key;
                let glyph = ico(icon, 20.0, if selected { p.text } else { p.mute });
                if rail {
                    let b = button(center(glyph).height(22))
                        .width(Fill)
                        .padding([12, 0])
                        .style(th::nav(p, nav_on(s, key)))
                        .on_press(msg);
                    let tip = container(label(name, 13.0, p.text))
                        .padding([6, 10])
                        .style(th::toast(p, 1.0));
                    col.push(tooltip(b, tip, tooltip::Position::Right).gap(8).into());
                    continue;
                }
                let mut r = row![glyph, label(name, 14.5, p.text)]
                    .spacing(12)
                    .align_y(Alignment::Center);
                if let Some(n) = count.filter(|n| *n > 0) {
                    r = r
                        .push(space::horizontal())
                        .push(label(n.to_string(), 12.5, p.mute));
                } else if let Some(h) = hint {
                    r = r.push(space::horizontal()).push(label(h, 12.5, p.mute));
                }
                col.push(
                    button(r)
                        .width(Fill)
                        .padding([11, 12])
                        .style(th::nav(p, nav_on(s, key)))
                        .on_press(msg)
                        .into(),
                );
            }
            NavEntry::Label(text) if !rail => {
                col.push(
                    container(label(text, 12.5, p.mute))
                        .padding(Padding {
                            top: 22.0,
                            bottom: 8.0,
                            left: 12.0,
                            right: 12.0,
                        })
                        .into(),
                );
            }
            NavEntry::Label(_) => col.push(space().height(14).into()),
            NavEntry::Grow => below = true,
        }
    }
    let col = column![
        scrollable(Column::with_children(top).spacing(4))
            .height(Fill)
            .direction(scrollable::Direction::Vertical(
                scrollable::Scrollbar::new()
                    .width(3)
                    .scroller_width(3)
                    .spacing(2),
            ))
            .style(th::scroll(p)),
        Column::with_children(bottom).spacing(4)
    ]
    .spacing(4)
    .height(Fill);
    let pad = if rail { 8.0 } else { 12.0 };
    let width = if rail {
        64.0
    } else {
        s.cfg.look.get("side") as f32
    };
    container(col.padding(Padding {
        top: 20.0,
        right: pad,
        bottom: 12.0,
        left: pad,
    }))
    .width(width)
    .height(Fill)
    .into()
}

/// Navigation as a row of tabs above or below the content: every entry with
/// icon and name, no group labels or counts; scrolls sideways when narrow.
fn tab_bar(s: &State, p: Pal) -> El<'_> {
    let current = s.page.nav_key();
    let mut r = Row::new().spacing(6).align_y(Alignment::Center);
    for e in nav_entries(s) {
        if let NavEntry::Item {
            key,
            icon,
            name,
            msg,
            ..
        } = e
        {
            let selected = current == key;
            r = r.push(
                button(
                    row![
                        ico(icon, 18.0, if selected { p.text } else { p.mute }),
                        label(name, 13.5, p.text)
                    ]
                    .spacing(8)
                    .align_y(Alignment::Center),
                )
                .padding([8, 12])
                .style(th::nav(p, nav_on(s, key)))
                .on_press(msg),
            );
        }
    }
    let bar = scrollable(container(r).padding([8, 10]))
        .direction(scrollable::Direction::Horizontal(
            scrollable::Scrollbar::new()
                .width(3)
                .scroller_width(3)
                .spacing(2),
        ))
        .id(TABS_ID)
        .style(th::scroll(p))
        .width(Fill);
    // The mouse wheel moves the tabs sideways, as in the dock.
    mouse_area(bar)
        .on_scroll(|delta| {
            Message::TabWheel(match delta {
                iced::mouse::ScrollDelta::Lines { y, .. } => -y * 60.0,
                iced::mouse::ScrollDelta::Pixels { y, .. } => -y,
            })
        })
        .into()
}

fn main(s: &State, base: Pal, t: f32) -> El<'_> {
    let p = base.faded(t);
    let body: El<'_> = match &s.page {
        Page::Store => store(s, p),
        Page::App(a) => detail(s, p, a),
        Page::Tag(kind, name) => tag_page(s, p, *kind, name),
        Page::Installed => installed(s, p),
        Page::Updates => updates(s, p),
        Page::Ai => ai(s, p),
        Page::Run => run_page(s, p),
        Page::Home => home(s, p),
        Page::All => features(s, p, s.tr("nav.all"), FEATURES.iter().collect()),
        Page::Favorites => features(
            s,
            p,
            s.tr("nav.favorites"),
            FEATURES.iter().filter(|f| PINNED.contains(&f.0)).collect(),
        ),
        Page::Category(c) => features(
            s,
            p,
            s.tr(&format!("cat.{c}")),
            FEATURES.iter().filter(|f| f.2 == *c).collect(),
        ),
        Page::Rights => rights(s, p),
        Page::Settings => settings(s, p),
    };
    let offset = 6.0 * (1.0 - t);
    let pad = s.cfg.look.get("pad") as f32;
    let scroll = scrollable(container(body).width(Fill).padding(Padding {
        top: pad + offset,
        right: pad,
        bottom: pad,
        left: pad,
    }))
    .id(MAIN_ID)
    .height(Fill)
    .width(Fill)
    .style(th::scroll(base));
    let mut col = column![scroll].width(Fill).height(Fill);
    if matches!(s.page, Page::Store) && (LINUX || !s.store.selected.is_empty()) {
        let n = s.store.selected.len();
        let bar = row![
            label(
                s.trf("store.selected", &[("n", &n.to_string())]),
                15.0,
                base.mute
            ),
            space::horizontal(),
            primary(
                base,
                s.tr("store.installSelected"),
                (n > 0).then_some(Message::InstallSelected)
            ),
        ]
        .align_y(Alignment::Center)
        .padding([12.0, pad]);
        col = col.push(hline(base)).push(bar);
    }
    container(col).width(Fill).height(Fill).into()
}

// ---- store ---------------------------------------------------------------

/// Card columns: as many as fit (about 330 px each), at most Layout → Columns.
fn columns(s: &State) -> usize {
    let l = &s.cfg.look;
    let nav = match s.cfg.nav {
        Nav::Sidebar => l.get("side") as f32 + 1.0,
        Nav::Rail => 65.0,
        _ => 0.0,
    };
    let gap = l.get("gap") as f32;
    let w = (s.width - nav - 2.0 * l.get("pad") as f32).max(300.0);
    ((w + gap) / (330.0 + gap))
        .floor()
        .clamp(1.0, l.get("cols") as f32) as usize
}

fn grid<'a>(s: &'a State, p: Pal, items: Vec<AppItem>, installed_view: bool) -> El<'a> {
    let cols = columns(s);
    let gap = s.cfg.look.get("gap") as f32;
    let mut grid = Column::new().spacing(gap);
    let mut cards: Vec<El<'a>> = items
        .into_iter()
        .map(|a| card(s, p, a, installed_view))
        .collect();
    while !cards.is_empty() {
        let rest = cards.split_off(cards.len().min(cols));
        let mut r = Row::new().spacing(gap);
        let n = cards.len();
        for c in cards {
            r = r.push(container(c).width(Length::FillPortion(1)));
        }
        for _ in n..cols {
            r = r.push(space().width(Length::FillPortion(1)));
        }
        grid = grid.push(r);
        cards = rest;
    }
    grid.into()
}

fn app_icon<'a>(s: &'a State, p: Pal, a: &AppItem, size: f32) -> El<'a> {
    let inner: El<'a> = match a
        .icon
        .as_ref()
        .and_then(|u| s.icons.get(u))
        .and_then(|h| h.clone())
    {
        Some(h) => image(h).width(size).height(size).into(),
        None => ico(
            if a.source.is_pkg() { "box" } else { "plus" },
            size * 0.42,
            p.mute,
        ),
    };
    container(center(inner))
        .width(size)
        .height(size)
        .style(th::icon_box(p, size * 0.27))
        .into()
}

fn tags<'a>(s: &State, p: Pal, a: &AppItem) -> El<'a> {
    let mut r = Row::new().spacing(6).align_y(Alignment::Center);
    match a.source {
        Source::Repo => {
            r = r.push(chip_tag(
                p,
                "repo",
                None,
                if a.cachyos {
                    s.tr("tag.cachyos")
                } else {
                    format!("Repo · {}", a.repo)
                },
            ))
        }
        Source::Aur => r = r.push(chip_tag(p, "aur", None, s.tr("src.aur"))),
        Source::Winget => r = r.push(chip_tag(p, "repo", None, s.tr("src.winget"))),
        Source::Scoop => {
            let name = s.tr("src.scoop");
            r = r.push(chip_tag(
                p,
                "repo",
                None,
                if a.repo.is_empty() {
                    name
                } else {
                    format!("{name} · {}", a.repo)
                },
            ))
        }
        Source::Choco => r = r.push(chip_tag(p, "warn", None, s.tr("src.choco"))),
        Source::Flathub => {}
    }
    if a.verified {
        r = r.push(chip_tag(p, "ok", Some("check"), s.tr("tag.verified")));
    }
    match a.free {
        Some(true) => r = r.push(chip_tag(p, "", None, s.tr("tag.free"))),
        Some(false) => r = r.push(chip_tag(p, "warn", None, s.tr("tag.proprietary"))),
        None => {}
    }
    if a.installed {
        r = r.push(chip_tag(p, "ok", None, s.tr("tag.installed")));
    }
    r.wrap().into()
}

fn checkbox<'a>(p: Pal, on: bool, msg: Message) -> El<'a> {
    let inner: El<'a> = if on {
        ico("check", 14.0, Color::WHITE)
    } else {
        space().into()
    };
    button(center(inner))
        .width(20)
        .height(20)
        .padding(0)
        .style(move |_: &iced::Theme, _| button::Style {
            background: on.then_some(iced::Background::Color(p.accent)),
            border: iced::Border {
                color: if on { p.accent } else { p.mute },
                width: 1.5,
                radius: 6.0.into(),
            },
            ..Default::default()
        })
        .on_press(msg)
        .into()
}

fn card<'a>(s: &'a State, p: Pal, a: AppItem, installed_view: bool) -> El<'a> {
    let selected = s.store.selected.iter().any(|x| x.id == a.id);
    let selectable = !installed_view && !a.installed && !a.source.is_pkg();
    let mut meta = column![label(clip(&a.title, 40), 14.5, p.text).font(SEMI)].spacing(2);
    if !a.developer.is_empty() {
        meta = meta.push(label(clip(&a.developer, 44), 12.0, p.mute));
    } else if !a.available.is_empty() {
        let v = format!("{} → {}", a.version, a.available);
        meta = meta.push(label(clip(&v, 44), 12.0, p.mute));
    } else if !a.version.is_empty() {
        meta = meta.push(label(clip(&a.version, 44), 12.0, p.mute));
    }
    if !a.summary.is_empty() {
        meta = meta.push(label(clip(&a.summary, 90), 12.5, p.mute));
    }
    meta = meta.push(container(tags(s, p, &a)).padding(Padding {
        top: 4.0,
        ..Padding::ZERO
    }));
    if !a.also.is_empty() {
        let list: Vec<String> = a.also.iter().map(source_label).collect();
        meta = meta.push(label(
            format!("{} {}", s.tr("store.alsoIn"), list.join(" · ")),
            11.5,
            p.at,
        ));
    }
    let mut r = row![].spacing(14).align_y(Alignment::Center);
    if selectable {
        r = r.push(checkbox(p, selected, Message::Toggle(a.id.clone())));
    } else {
        r = r.push(space().width(if installed_view { 0 } else { 20 }));
    }
    r = r
        .push(app_icon(s, p, &a, 52.0))
        .push(container(meta).width(Fill));
    let action = if !LINUX && !a.available.is_empty() {
        Some(("dl", Message::AskUpdate(vec![a.clone()])))
    } else if a.installed || installed_view {
        // `launch` only exists for Flatpak/pacman; Windows apps start from
        // the Start menu.
        LINUX.then(|| ("play", Message::Launch(a.clone())))
    } else if a.source.is_pkg() {
        Some(("dl", Message::Open(Box::new(a.clone()))))
    } else {
        Some(("dl", Message::AskInstall(vec![a.clone()])))
    };
    if let Some((icon, msg)) = action {
        r = r.push(
            button(center(ico(icon, 18.0, p.at)))
                .width(38)
                .height(38)
                .padding(0)
                .style(th::round(p))
                .on_press(msg),
        );
    }
    button(r)
        .width(Fill)
        .padding(14)
        .style(th::card_button(p, selected))
        .on_press(Message::Open(Box::new(a)))
        .into()
}

/// Short source name for "Also in": Flathub, the repository name or AUR.
fn source_label(a: &AppItem) -> String {
    match a.source {
        Source::Aur => "AUR".into(),
        Source::Repo if !a.repo.is_empty() && a.repo != "local" => a.repo.clone(),
        Source::Repo => "Repo".into(),
        _ => "Flathub".into(),
    }
}

fn search_bar<'a>(s: &'a State, p: Pal) -> El<'a> {
    let input = text_input(&s.tr("store.placeholder"), &s.store.query)
        .id(SEARCH_ID)
        .on_input(Message::Query)
        .on_submit(Message::Submit)
        .size(15)
        .padding(0)
        .style(th::search(p));
    container(
        row![ico("search", 22.0, p.mute), input, kbd(p, "Enter")]
            .spacing(12)
            .align_y(Alignment::Center),
    )
    .height(50)
    .padding([0, 18])
    .align_y(Alignment::Center)
    .style(th::search_box(p, false))
    .into()
}

fn store(s: &State, p: Pal) -> El<'_> {
    let mut col = column![
        eye(
            p,
            s.tr(if LINUX {
                "store.eye.linux"
            } else {
                "store.eye.windows"
            })
        ),
        h1(p, s.tr("store.title")),
        mute(
            p,
            s.tr(if LINUX {
                "store.mute.linux"
            } else {
                "store.mute.windows"
            })
        ),
        space().height(6),
        search_bar(s, p),
        row![
            kbd(p, "Enter"),
            label(s.tr("keys.search"), 12.5, p.mute),
            kbd(p, "Tab"),
            label(s.tr("keys.tab"), 12.5, p.mute),
            kbd(p, "Ctrl K")
        ]
        .spacing(6)
        .align_y(Alignment::Center),
    ]
    .spacing(10);
    if let Some(b) = system_banner(s, p) {
        col = col.push(b);
    }
    let mut chips = Row::new().spacing(8);
    for &sec in sections() {
        let on = s.store.results.is_none() && s.store.section == sec;
        chips = chips.push(
            button(label(s.tr(&format!("sec.{sec}")), 13.0, p.text))
                .padding([7, 13])
                .style(th::chip(p, on))
                .on_press(Message::Section(sec.to_string())),
        );
    }
    col = col.push(container(chips.wrap().vertical_spacing(8)).padding([8, 0]));
    if let Some(e) = &s.store.error {
        col = col.push(note(p, "bad", crate::i18n::backend(s.cfg.lang, e)));
    }
    let (head, busy) = match &s.store.results {
        Some((q, _)) => (s.trf("store.results", &[("q", q)]), s.store.searching),
        None => (s.tr(&format!("sec.{}", s.store.section)), s.store.loading),
    };
    let items = s.visible_items();
    let mut head_row = row![h2(p, head)].spacing(10).align_y(Alignment::Center);
    let tag_link = if LINUX {
        SECTIONS[4..].contains(&s.store.section.as_str())
    } else {
        s.store.section != "popular"
    };
    if s.store.results.is_none() && tag_link {
        head_row = head_row.push(
            button(
                row![
                    ico("tag", 11.0, p.mute),
                    label(s.tr("tag.all"), 12.5, p.mute)
                ]
                .spacing(4)
                .align_y(Alignment::Center),
            )
            .style(th::link(p))
            .on_press(Message::OpenTag(TagKind::Flathub, s.store.section.clone())),
        );
    }
    head_row = head_row.push(space::horizontal()).push(label(
        s.trf("store.apps", &[("n", &items.len().to_string())]),
        12.5,
        p.mute,
    ));
    col = col.push(container(head_row).padding(Padding {
        top: 12.0,
        ..Padding::ZERO
    }));
    if let Some((_, all)) = &s.store.results {
        let count = |src: Option<Source>| match src {
            None => s.store.merged.len(),
            Some(x) => all.iter().filter(|a| a.source == x).count(),
        };
        let mut f = Row::new().spacing(8);
        let filters = if LINUX {
            [
                (None, "src.all"),
                (Some(Source::Flathub), "src.flathub"),
                (Some(Source::Repo), "src.repo"),
                (Some(Source::Aur), "src.aur"),
            ]
        } else {
            [
                (None, "src.all"),
                (Some(Source::Winget), "src.winget"),
                (Some(Source::Scoop), "src.scoop"),
                (Some(Source::Choco), "src.choco"),
            ]
        };
        for (src, key) in filters {
            let off = (src == Some(Source::Aur) && !s.cfg.aur)
                || (src == Some(Source::Choco) && !s.cfg.choco);
            let n = if off {
                "–".to_string()
            } else {
                count(src).to_string()
            };
            f = f.push(
                button(row![label(s.tr(key), 13.0, p.text), label(n, 12.0, p.mute)].spacing(6))
                    .padding([7, 13])
                    .style(th::chip(p, s.store.src == src))
                    .on_press(Message::Src(src)),
            );
        }
        col = col.push(f.wrap());
    }
    if busy {
        col = col.push(spinner_text(
            p,
            s.tr(if s.store.searching {
                "store.searching"
            } else {
                "store.loading"
            }),
        ));
    } else if items.is_empty() {
        col = col.push(container(mute(p, s.tr("store.none"))).padding([28, 0]));
    } else {
        col = col.push(grid(s, p, items, false));
    }
    col.into()
}

fn back<'a>(s: &State, p: Pal) -> El<'a> {
    button(
        row![
            ico("chevl", 16.0, p.mute),
            label(s.tr("act.back"), 13.0, p.mute)
        ]
        .spacing(6)
        .align_y(Alignment::Center),
    )
    .padding(0)
    .style(th::link(p))
    .on_press(Message::Back)
    .into()
}

fn fact<'a>(p: Pal, k: String, v: String) -> El<'a> {
    row![
        container(label(k, 13.0, p.mute)).width(110),
        label(v, 13.0, p.text)
    ]
    .spacing(14)
    .into()
}

fn detail<'a>(s: &'a State, p: Pal, a: &'a AppItem) -> El<'a> {
    let v = s.detail.as_ref().and_then(|r| r.as_ref().ok());
    let str_of = |k: &str| {
        v.and_then(|v| v.get(k))
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string()
    };
    let installed = v
        .and_then(|v| v.get("installed"))
        .and_then(Value::as_bool)
        .unwrap_or(a.installed);
    let protected = v
        .and_then(|v| v.get("protected"))
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let mut item = a.clone();
    item.installed = installed;
    if let Some(v) = v {
        if let Some(full) = AppItem::from_value(v, a.source) {
            item.verified = full.verified || item.verified;
            item.free = full.free.or(item.free);
            if item.icon.is_none() {
                item.icon = full.icon;
            }
        }
    }
    let title = Some(str_of("name"))
        .filter(|n| !n.is_empty() && !a.source.is_pkg())
        .unwrap_or_else(|| a.title.clone());
    let dev = Some(str_of("developer"))
        .filter(|d| !d.is_empty())
        .unwrap_or_else(|| a.developer.clone());
    let mut actions = Row::new().spacing(8);
    if a.source.is_pkg() {
        if installed {
            actions = actions.push(primary(
                p,
                s.tr("act.launch"),
                Some(Message::Launch(item.clone())),
            ));
            if !protected {
                actions = actions.push(secondary(
                    p,
                    s.tr("act.remove"),
                    Some(Message::Terminal(item.clone())),
                ));
            }
        } else {
            actions = actions.push(primary(
                p,
                s.tr("act.installTerminal"),
                Some(Message::Terminal(item.clone())),
            ));
        }
    } else if installed {
        if LINUX {
            actions = actions.push(primary(
                p,
                s.tr("act.launch"),
                Some(Message::Launch(item.clone())),
            ));
        }
        actions = actions.push(secondary(
            p,
            s.tr("act.remove"),
            Some(Message::AskRemove(item.clone())),
        ));
    } else {
        actions = actions.push(primary(
            p,
            s.tr("act.install"),
            Some(Message::AskInstall(vec![item.clone()])),
        ));
    }
    let head = row![
        app_icon(s, p, &item, 96.0),
        column![
            label(title, 30.0, p.text).font(BOLD),
            label(dev, 14.0, p.mute),
            tags(s, p, &item)
        ]
        .spacing(6)
        .width(Fill),
        actions,
    ]
    .spacing(20)
    .align_y(Alignment::Center);
    let mut col = column![back(s, p), head].spacing(18);
    if !a.also.is_empty() {
        let mut r = Row::new().spacing(8).align_y(Alignment::Center).push(label(
            s.tr("detail.alsoFrom"),
            13.0,
            p.mute,
        ));
        for o in &a.also {
            r = r.push(
                button(label(
                    format!("{} · {}", source_label(o), o.title),
                    13.0,
                    p.text,
                ))
                .padding([6, 12])
                .style(th::chip(p, false))
                .on_press(Message::Open(Box::new(o.clone()))),
            );
        }
        col = col.push(r.wrap());
    }
    match &s.detail {
        None => return col.push(spinner_text(p, s.tr("store.loading"))).into(),
        Some(Err(e)) => return col.push(note(p, "bad", e.clone())).into(),
        Some(Ok(_)) => {}
    }
    if a.source == Source::Aur {
        col = col.push(note(p, "warn", s.tr("detail.aurWarn")));
    } else if a.source == Source::Repo && !installed {
        col = col.push(note(p, "info", s.tr("detail.pkgNote")));
    } else if a.source == Source::Scoop {
        col = col.push(note(p, "info", s.tr("detail.scoopNote")));
    } else if a.source == Source::Choco {
        col = col.push(note(p, "warn", s.tr("detail.chocoNote")));
    }
    if v.and_then(|v| v.get("eol")).and_then(Value::as_bool) == Some(true) {
        col = col.push(note(p, "warn", s.tr("detail.eol")));
    }
    if !s.shots.is_empty() {
        col = col.push(screenshots(s, p));
    }
    // Left column: description, tags, dependencies.
    let mut left = column![].spacing(12).width(Fill);
    let desc = [str_of("description"), str_of("summary")]
        .into_iter()
        .find(|d| !d.is_empty())
        .unwrap_or_default();
    if !desc.is_empty() {
        left = left
            .push(h2(p, s.tr("detail.description")))
            .push(label(reflow(&desc), 14.0, p.text).line_height(1.55));
    }
    let list = |k: &str| -> Vec<String> {
        v.and_then(|v| v.get(k))
            .and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .filter_map(Value::as_str)
                    .map(str::to_string)
                    .collect()
            })
            .unwrap_or_default()
    };
    let with = |l: Vec<String>, k: TagKind| l.into_iter().map(move |t| (t, k));
    // Repo and AUR packages also carry the shared main categories (AppStream, groups, keywords).
    let shared = with(list("categories"), TagKind::Flathub)
        .filter(|(c, _)| a.source.is_pkg() && is_main_category(c));
    let tag_list: Vec<(String, TagKind)> = match a.source {
        Source::Flathub => with(list("categories"), TagKind::Flathub).collect(),
        Source::Aur => shared
            .chain(with(list("keywords"), TagKind::Keyword))
            .collect(),
        // WinGet tags; Chocolatey tags are searched in WinGet as well.
        Source::Winget | Source::Choco => with(list("tags"), TagKind::Flathub).collect(),
        Source::Scoop => Vec::new(),
        Source::Repo => shared.chain(with(list("groups"), TagKind::Group)).collect(),
    };
    if !tag_list.is_empty() {
        let mut r = Row::new().spacing(8).align_y(Alignment::Center);
        for (tg, kind) in tag_list {
            r = r.push(
                button(
                    row![ico("tag", 11.0, p.mute), label(tg.clone(), 13.0, p.text)]
                        .spacing(5)
                        .align_y(Alignment::Center),
                )
                .padding([6, 12])
                .style(th::chip(p, false))
                .on_press(Message::OpenTag(kind, tg)),
            );
        }
        left = left
            .push(h2(p, s.tr("detail.tags")))
            .push(r.wrap().vertical_spacing(8));
    }
    let deps = list("depends");
    if !deps.is_empty() {
        let mut r = Row::new().spacing(6).align_y(Alignment::Center);
        for d in deps.into_iter().filter(|d| !d.contains(".so")).take(40) {
            r = r.push(chip_tag(p, "", None, d));
        }
        left = left
            .push(h2(p, s.tr("detail.depends")))
            .push(r.wrap().vertical_spacing(6));
    }
    for (key, field, max) in [
        ("detail.makedepends", "makedepends", 30),
        ("detail.optional", "optional", 20),
    ] {
        let l = list(field);
        if l.is_empty() {
            continue;
        }
        let mut r = Row::new().spacing(6).align_y(Alignment::Center);
        for d in l.into_iter().take(max) {
            r = r.push(chip_tag(p, "", None, d));
        }
        left = left
            .push(h2(p, s.tr(key)))
            .push(r.wrap().vertical_spacing(6));
    }
    if a.source == Source::Aur {
        left = left.push(pkgbuild_panel(s, p, v));
    }
    // Right column: permissions (Flatpak) and facts.
    let mut right = column![].spacing(12).width(320);
    if a.source == Source::Flathub && LINUX {
        let risk = v
            .and_then(|v| v.get("risk"))
            .and_then(Value::as_u64)
            .unwrap_or(0)
            .min(2);
        let dot_color = |r: u64| th::hex(["#2fa36b", "#e0a43a", "#e05264"][r.min(2) as usize]);
        let mut perms = column![
            label(s.tr("detail.permissions"), 14.0, p.text).font(BOLD),
            row![
                container(space())
                    .width(10)
                    .height(10)
                    .style(th::dot(dot_color(risk))),
                label(s.tr(&format!("risk.{risk}")), 14.0, p.text).font(SEMI)
            ]
            .spacing(10)
            .align_y(Alignment::Center),
        ]
        .spacing(8);
        let items = v
            .and_then(|v| v.get("permissions"))
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        if items.is_empty() {
            perms = perms.push(label(s.tr("detail.none"), 13.0, p.mute));
        }
        for it in items.iter().take(24) {
            let key = it.get("key").and_then(Value::as_str).unwrap_or("?");
            let r = it.get("risk").and_then(Value::as_u64).unwrap_or(0);
            let name = s.tr(&format!("perm.{key}"));
            let name = if name.starts_with("perm.") {
                key.to_string()
            } else {
                name
            };
            perms = perms.push(
                row![
                    container(space())
                        .width(10)
                        .height(10)
                        .style(th::dot(dot_color(r))),
                    label(name, 13.0, p.text)
                ]
                .spacing(10)
                .align_y(Alignment::Center),
            );
        }
        perms = perms.push(label(s.tr("detail.riskNote"), 12.0, p.mute));
        right = right.push(
            container(perms)
                .padding(16)
                .width(Fill)
                .style(th::card(p, false)),
        );
    }
    let mut facts = column![label(s.tr("detail.facts"), 14.0, p.text).font(BOLD)].spacing(6);
    for (k, key) in [
        ("detail.version", "version"),
        ("detail.license", "license"),
        ("detail.size", "downloadSize"),
    ] {
        let val = str_of(key);
        if !val.is_empty() {
            facts = facts.push(fact(p, s.tr(k), val));
        }
    }
    let src = match a.source {
        Source::Flathub => "Flathub".to_string(),
        Source::Repo => format!("pacman · {}", str_of("repo")),
        Source::Aur => "AUR".into(),
        Source::Winget => "WinGet".into(),
        Source::Scoop => format!("Scoop · {}", a.repo),
        Source::Choco => "Chocolatey".into(),
    };
    let num = |k: &str| v.and_then(|v| v.get(k)).and_then(Value::as_f64);
    if a.source == Source::Aur {
        let orphan = v.and_then(|v| v.get("orphan")).and_then(Value::as_bool) == Some(true);
        let m = if orphan {
            s.tr("detail.orphan")
        } else {
            str_of("maintainer")
        };
        if !m.is_empty() {
            facts = facts.push(fact(p, s.tr("detail.maintainer"), m));
        }
        if let Some(n) = num("votes") {
            facts = facts.push(fact(p, s.tr("detail.votes"), format!("{n:.0}")));
        }
        if let Some(n) = num("popularity") {
            let txt = format!("{n:.2}");
            let txt = if s.cfg.lang == crate::i18n::Lang::En {
                txt
            } else {
                txt.replace('.', ",")
            };
            facts = facts.push(fact(p, s.tr("detail.popularity"), txt));
        }
    }
    for (k, key) in [
        ("detail.installedSize", "installedSize"),
        ("detail.packager", "packager"),
        ("detail.buildDate", "buildDate"),
    ] {
        let val = str_of(key);
        if !val.is_empty() && a.source == Source::Repo {
            facts = facts.push(fact(p, s.tr(k), val));
        }
    }
    let hosts = list("downloadHosts");
    if !hosts.is_empty() {
        facts = facts.push(fact(p, s.tr("detail.hosts"), hosts.join(", ")));
    }
    facts =
        facts
            .push(fact(p, s.tr("detail.source"), src))
            .push(fact(p, "ID".into(), a.id.clone()));
    // Original links (Linux: opened with xdg-open, https only).
    let link_keys: &[(&str, &str)] = match a.source {
        Source::Flathub => &[
            ("detail.flathubPage", "flathubPage"),
            ("detail.homepage", "homepage"),
            ("detail.bugtracker", "bugtracker"),
            ("detail.help", "help"),
            ("detail.donation", "donation"),
        ],
        Source::Aur => &[
            ("detail.homepage", "homepage"),
            ("detail.aurPage", "aurPage"),
        ],
        Source::Repo => &[("detail.homepage", "homepage")],
        _ => &[],
    };
    let links: Vec<(String, String)> = link_keys
        .iter()
        .map(|(k, f)| (s.tr(k), str_of(f)))
        .filter(|(_, u)| LINUX && u.starts_with("https://"))
        .collect();
    if !links.is_empty() {
        facts = facts.push(
            container(label(s.tr("detail.links"), 14.0, p.text).font(BOLD)).padding(Padding {
                top: 8.0,
                ..Padding::ZERO
            }),
        );
        let mut r = Row::new().spacing(8);
        for (name, url) in links {
            r = r.push(
                button(
                    row![ico("ext", 12.0, p.text), label(name, 13.0, p.text)]
                        .spacing(5)
                        .align_y(Alignment::Center),
                )
                .padding([6, 12])
                .style(th::chip(p, false))
                .on_press(Message::OpenLink(url)),
            );
        }
        facts = facts.push(r.wrap().vertical_spacing(8));
    }
    if a.source == Source::Flathub && LINUX {
        facts = facts.push(label(s.tr("detail.licenseNote"), 12.0, p.mute));
    }
    right = right.push(
        container(facts)
            .padding(16)
            .width(Fill)
            .style(th::card(p, false)),
    );
    let cols: El<'a> = if s.width > 1050.0 {
        row![left, right].spacing(24).into()
    } else {
        column![left, right.width(Fill)].spacing(24).into()
    };
    col.push(cols).into()
}

/// Install dialog: publisher, version and license of one WinGet program
/// from its manifest (the desktop app's install plan).
fn winget_check<'a>(s: &'a State, p: Pal, info: Option<&'a Result<Value, String>>) -> El<'a> {
    let body: El<'a> = match info {
        None => spinner_text(p, s.tr("store.loading")),
        Some(Err(e)) => label(
            s.trf(
                "plan.detailsError",
                &[("error", &crate::i18n::backend(s.cfg.lang, e))],
            ),
            12.5,
            th::hex("#e0a43a"),
        )
        .into(),
        Some(Ok(v)) => {
            let f = |k: &str| v.get(k).and_then(Value::as_str).unwrap_or_default();
            let parts: Vec<&str> = [f("developer"), f("version"), f("license")]
                .into_iter()
                .filter(|x| !x.is_empty())
                .collect();
            let mut c = column![label(parts.join(" · "), 12.5, p.mute)].spacing(3);
            if v.get("userScope").and_then(Value::as_bool) == Some(false) {
                c = c.push(label(s.tr("plan.scope"), 12.0, th::hex("#e0a43a")));
            }
            c.into()
        }
    };
    container(body)
        .padding(Padding {
            left: 42.0,
            ..Padding::ZERO
        })
        .into()
}

/// Install dialog: risk, license and the riskier permissions of one Flathub app.
fn install_check<'a>(
    s: &'a State,
    p: Pal,
    a: &AppItem,
    info: Option<&'a Result<Value, String>>,
) -> El<'a> {
    if a.source == Source::Winget {
        return winget_check(s, p, info);
    }
    let dot = |r: u64| {
        container(space()).width(9).height(9).style(th::dot(th::hex(
            ["#2fa36b", "#e0a43a", "#e05264"][r.min(2) as usize],
        )))
    };
    let v = match info {
        None => {
            return container(spinner_text(p, s.tr("store.loading")))
                .padding([0, 42])
                .into()
        }
        Some(Err(_)) => {
            return container(chip_tag(p, "warn", None, s.tr("modal.permsUnknown")))
                .padding([0, 42])
                .into()
        }
        Some(Ok(v)) => v,
    };
    let risk = v.get("risk").and_then(Value::as_u64).unwrap_or(0).min(2);
    let license = v.get("license").and_then(Value::as_str).unwrap_or("?");
    let free = v.get("free").and_then(Value::as_bool).unwrap_or(false);
    let mut col = column![row![
        dot(risk),
        label(s.tr(&format!("risk.{risk}")), 12.5, p.text),
        if free {
            chip_tag(p, "", None, license.to_string())
        } else {
            chip_tag(
                p,
                "warn",
                None,
                format!("{} · {license}", s.tr("tag.proprietary")),
            )
        }
    ]
    .spacing(8)
    .align_y(Alignment::Center)]
    .spacing(4);
    let perms = v
        .get("permissions")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or_default();
    for it in perms
        .iter()
        .filter(|it| it.get("risk").and_then(Value::as_u64).unwrap_or(0) > 0)
        .take(4)
    {
        let key = it.get("key").and_then(Value::as_str).unwrap_or("?");
        let r = it.get("risk").and_then(Value::as_u64).unwrap_or(0);
        let name = s.tr(&format!("perm.{key}"));
        let name = if name.starts_with("perm.") {
            key.to_string()
        } else {
            name
        };
        col = col.push(
            row![dot(r), label(name, 12.5, p.mute)]
                .spacing(8)
                .align_y(Alignment::Center),
        );
    }
    container(col).padding([0, 42]).into()
}

/// Store banner about the system, as in the desktop app: root, missing
/// Flatpak (with a button for the repo package), Flathub setup.
fn system_banner<'a>(s: &'a State, p: Pal) -> Option<El<'a>> {
    if s.is_root() {
        return Some(note(p, "bad", s.tr("store.root")));
    }
    if s.flatpak_missing() {
        let pacman = s
            .pkg_tools
            .as_ref()
            .and_then(|v| v.get("pacman"))
            .and_then(Value::as_bool)
            == Some(true);
        if !pacman {
            return Some(note(p, "warn", s.tr("store.noFlatpak")));
        }
        return Some(
            container(
                row![
                    label(s.tr("store.flatpakMissing"), 13.5, p.text).width(Fill),
                    primary(
                        p,
                        s.tr("store.installFlatpak"),
                        Some(Message::InstallFlatpak)
                    )
                ]
                .spacing(12)
                .align_y(Alignment::Center),
            )
            .padding([10, 14])
            .width(Fill)
            .style(th::note(p, "warn"))
            .into(),
        );
    }
    match &s.flathub_setup {
        crate::FlathubSetup::Busy => Some(
            container(spinner_text(p, s.tr("store.flathubBusy")))
                .padding([12, 14])
                .width(Fill)
                .style(th::note(p, "info"))
                .into(),
        ),
        crate::FlathubSetup::Failed(e) => Some(
            container(
                row![
                    label(
                        format!(
                            "{} {}",
                            s.tr("store.flathubFailed"),
                            crate::i18n::backend(s.cfg.lang, e)
                        ),
                        13.5,
                        p.text
                    )
                    .width(Fill),
                    secondary(p, s.tr("act.retry"), Some(Message::FlathubSetup))
                ]
                .spacing(12)
                .align_y(Alignment::Center),
            )
            .padding([10, 14])
            .width(Fill)
            .style(th::note(p, "bad"))
            .into(),
        ),
        crate::FlathubSetup::Idle => None,
    }
}

/// Flathub screenshots in a sideways strip; a card with a spinner while one loads.
fn screenshots<'a>(s: &'a State, p: Pal) -> El<'a> {
    const H: f32 = 240.0;
    let mut r = Row::new().spacing(12).align_y(Alignment::Center);
    for url in &s.shots {
        let cell: El<'a> = match s.icons.get(url) {
            Some(Some(h)) => image(h.clone()).height(H).into(),
            _ => container(spinner_text(p, String::new()))
                .width(H * 16.0 / 10.0)
                .height(H)
                .center_x(H * 16.0 / 10.0)
                .center_y(H)
                .style(th::card(p, false))
                .into(),
        };
        r = r.push(cell);
    }
    scrollable(container(r).padding(Padding {
        bottom: 10.0,
        ..Padding::ZERO
    }))
    .direction(scrollable::Direction::Horizontal(
        scrollable::Scrollbar::new().width(4).scroller_width(4),
    ))
    .width(Fill)
    .into()
}

/// AUR: notes on the PKGBUILD, plus the text itself behind a toggle.
fn pkgbuild_panel<'a>(s: &'a State, p: Pal, v: Option<&'a Value>) -> El<'a> {
    let get = |k: &str| v.and_then(|v| v.get(k));
    let head = h2(p, s.tr("detail.pkgbuild"));
    if let Some(e) = get("pkgbuildError").and_then(Value::as_str) {
        let msg = s
            .tr("detail.pkgbuildError")
            .replace("{e}", &crate::i18n::backend(s.cfg.lang, e));
        return column![head, note(p, "warn", msg)].spacing(12).into();
    }
    let notes: Vec<String> = get("notes")
        .and_then(Value::as_array)
        .map(|l| {
            l.iter()
                .filter_map(Value::as_str)
                .map(|n| crate::i18n::backend(s.cfg.lang, n))
                .collect()
        })
        .unwrap_or_default();
    let mut panel =
        column![label(s.tr("detail.pkgbuildNotes"), 13.5, p.text).font(BOLD)].spacing(8);
    if notes.is_empty() {
        panel = panel.push(label(s.tr("detail.pkgbuildNone"), 13.0, p.mute));
    }
    for n in notes {
        panel = panel.push(
            row![
                container(space())
                    .width(10)
                    .height(10)
                    .style(th::dot(th::hex("#e05264"))),
                label(n, 13.0, p.text)
            ]
            .spacing(10)
            .align_y(Alignment::Center),
        );
    }
    let text = get("pkgbuild").and_then(Value::as_str).unwrap_or_default();
    if !text.is_empty() {
        let toggle = button(
            row![
                ico(if s.pkgbuild_open { "chevd" } else { "chev" }, 12.0, p.mute),
                label(s.tr("detail.pkgbuildShow"), 13.0, p.text).font(SEMI)
            ]
            .spacing(6)
            .align_y(Alignment::Center),
        )
        .padding([4, 0])
        .style(th::link(p))
        .on_press(Message::TogglePkgbuild);
        panel = panel.push(toggle);
        if s.pkgbuild_open {
            panel = panel.push(
                container(
                    scrollable(label(text, 12.5, p.text).font(Font::MONOSPACE))
                        .height(iced::Length::Shrink),
                )
                .max_height(420)
                .padding(12)
                .width(Fill)
                .style(th::card(p, true)),
            );
        }
    }
    column![
        head,
        container(panel)
            .padding(16)
            .width(Fill)
            .style(th::card(p, false))
    ]
    .spacing(12)
    .into()
}

fn tag_page<'a>(s: &'a State, p: Pal, kind: TagKind, name: &'a str) -> El<'a> {
    let eye_key = match kind {
        TagKind::Flathub if !LINUX => "tag.winget",
        TagKind::Flathub => "tag.flathub",
        TagKind::Group => "tag.group",
        TagKind::Keyword => "tag.keyword",
    };
    let shown = if kind == TagKind::Flathub && SECTIONS.contains(&name) {
        s.tr(&format!("sec.{name}"))
    } else {
        name.to_string()
    };
    let mut col = column![
        back(s, p),
        eye(p, s.tr(eye_key)),
        h1(p, shown),
        mute(p, s.tr("tag.mute"))
    ]
    .spacing(10);
    if let Some(e) = &s.tag.error {
        col = col.push(note(p, "bad", crate::i18n::backend(s.cfg.lang, e)));
    }
    if s.tag.items.is_empty() && s.tag.loading {
        return col.push(spinner_text(p, s.tr("store.loading"))).into();
    }
    // Shared main category: Flathub apps and repo/AUR packages, same app merged.
    let items = if s.tag.pkgs.is_empty() {
        s.tag.items.clone()
    } else {
        let mut all = s.tag.items.clone();
        all.extend(s.tag.pkgs.iter().cloned());
        AppItem::merged(&all)
    };
    col = col.push(label(
        s.trf("store.apps", &[("n", &items.len().to_string())]),
        12.5,
        p.mute,
    ));
    if !s.tag.via.is_empty() {
        col = col.push(label(
            s.tr(if s.tag.via == "appstream" {
                "tag.viaAppstream"
            } else {
                "tag.viaGroups"
            }),
            12.0,
            p.mute,
        ));
    }
    col = col.push(grid(s, p, items, false));
    if s.tag.page < s.tag.pages {
        col = col.push(
            container(secondary(
                p,
                s.tr(if s.tag.loading {
                    "store.loading"
                } else {
                    "tag.more"
                }),
                (!s.tag.loading).then_some(Message::TagMore),
            ))
            .center_x(Fill),
        );
    }
    col.into()
}

fn pkg_rows<'a>(p: Pal, items: &[&AppItem]) -> El<'a> {
    let mut col = column![].spacing(8);
    for a in items.iter().take(300) {
        let mut r = row![
            container(ico("box", 20.0, p.at))
                .width(38)
                .height(38)
                .center_x(38)
                .center_y(38)
                .style(th::icon_box(p, 10.0)),
            column![
                label(a.title.clone(), 14.5, p.text).font(SEMI),
                label(a.version.clone(), 12.5, p.mute)
            ]
            .spacing(2)
            .width(Fill),
        ]
        .spacing(14)
        .align_y(Alignment::Center);
        if a.source == Source::Aur || a.repo == "aur" {
            r = r.push(chip_tag(p, "aur", None, "AUR".into()));
        }
        col = col.push(
            button(r)
                .width(Fill)
                .padding([10, 16])
                .style(th::card_button(p, false))
                .on_press(Message::Open(Box::new(AppItem {
                    installed: true,
                    ..(*a).clone()
                }))),
        );
    }
    if items.len() > 300 {
        col = col.push(label(format!("+ {}", items.len() - 300), 12.5, p.mute));
    }
    col.into()
}

/// Platform text: `key` on Linux, `key` + "Win" on Windows.
fn tr_os(s: &State, key: &str) -> String {
    s.tr(&if LINUX {
        key.to_string()
    } else {
        format!("{key}Win")
    })
}

fn notes<'a>(p: Pal, mut col: Column<'a, Message>, list: &[String]) -> Column<'a, Message> {
    for n in list {
        col = col.push(note(p, "info", n.clone()));
    }
    col
}

fn installed(s: &State, p: Pal) -> El<'_> {
    let col = column![h1(p, s.tr("inst.title")), mute(p, tr_os(s, "inst.mute"))].spacing(10);
    let l = &s.installed;
    let mut tools = row![].spacing(8);
    if LINUX {
        tools = tools
            .push(secondary(p, s.tr("inst.backup"), Some(Message::AppsBackup)))
            .push(secondary(
                p,
                s.tr("inst.restore"),
                Some(Message::AppsRestore),
            ))
            .push(secondary(
                p,
                s.tr("inst.cleanup"),
                Some(Message::AppsCleanup),
            ));
    }
    let mut col = col.push(
        tools
            .push(secondary(
                p,
                s.tr("act.refresh"),
                Some(Message::Nav(Page::Installed)),
            ))
            .wrap(),
    );
    if LINUX {
        col = col.push(mute(p, s.tr("inst.toolsNote")));
    }
    if l.loading && !l.loaded {
        return col.push(spinner_text(p, s.tr("store.loading"))).into();
    }
    if let Some(e) = &l.error {
        col = col.push(note(p, "bad", crate::i18n::backend(s.cfg.lang, e)));
    }
    col = notes(p, col, &l.notes);
    if l.apps.is_empty() && l.pkgs.is_empty() {
        return col.push(mute(p, s.tr("inst.none"))).into();
    }
    let query = s.inst_filter.trim();
    col = col.push(
        container(
            row![
                ico("search", 18.0, p.mute),
                text_input(&s.tr("inst.filter"), &s.inst_filter)
                    .on_input(Message::InstFilter)
                    .size(14)
                    .padding(0)
                    .style(th::search(p)),
            ]
            .spacing(10)
            .align_y(Alignment::Center),
        )
        .height(42)
        .padding([0, 16])
        .align_y(Alignment::Center)
        .style(th::search_box(p, false)),
    );
    let apps = crate::filter_apps(&l.apps, query);
    let pkgs = crate::filter_apps(&l.pkgs, query);
    if apps.is_empty() && pkgs.is_empty() {
        return col
            .push(mute(p, s.trf("inst.noMatch", &[("q", &clip(query, 60))])))
            .into();
    }
    if !apps.is_empty() || query.is_empty() {
        let shown = apps.into_iter().cloned().collect::<Vec<_>>();
        col = col
            .push(h2(p, format!("{} · {}", s.tr("inst.apps"), shown.len())))
            .push(grid(s, p, shown, true));
    }
    if !pkgs.is_empty() {
        col = col
            .push(h2(p, format!("{} · {}", s.tr("inst.pkgs"), pkgs.len())))
            .push(pkg_rows(p, &pkgs));
    }
    col.into()
}

fn updates(s: &State, p: Pal) -> El<'_> {
    let col = column![h1(p, s.tr("upd.title")), mute(p, tr_os(s, "upd.mute"))].spacing(10);
    let l = &s.updates;
    let main_action = if LINUX {
        primary(p, s.tr("act.systemUpdate"), Some(Message::SystemUpdate))
    } else {
        primary(
            p,
            s.tr("act.updateApps"),
            (!l.apps.is_empty()).then(|| Message::AskUpdate(l.apps.clone())),
        )
    };
    let mut col = col.push(
        row![
            main_action,
            secondary(p, s.tr("act.refresh"), Some(Message::Nav(Page::Updates))),
        ]
        .spacing(8),
    );
    if l.loading && !l.loaded {
        return col.push(spinner_text(p, s.tr("store.loading"))).into();
    }
    if let Some(e) = &l.error {
        col = col.push(note(p, "bad", crate::i18n::backend(s.cfg.lang, e)));
    }
    col = notes(p, col, &l.notes);
    if l.apps.is_empty() && l.pkgs.is_empty() {
        return col.push(note(p, "ok", s.tr("upd.none"))).into();
    }
    if !l.apps.is_empty() {
        col = col
            .push(h2(p, format!("{} · {}", s.tr("inst.apps"), l.apps.len())))
            .push(grid(s, p, l.apps.clone(), true));
    }
    if !l.pkgs.is_empty() {
        col = col
            .push(h2(p, format!("{} · {}", s.tr("inst.pkgs"), l.pkgs.len())))
            .push(pkg_rows(p, &l.pkgs.iter().collect::<Vec<_>>()));
    }
    col.into()
}

fn ai(s: &State, p: Pal) -> El<'_> {
    let mut col = column![
        eye(p, "Ollama".into()),
        h1(p, s.tr("ai.title")),
        mute(p, s.tr("ai.mute")),
        note(p, "warn", s.tr("ai.experimental"))
    ]
    .spacing(10);
    // A checked answer on screen (or earlier rounds) turns the box into a follow-up.
    let ok = |r: &Option<Result<Value, String>>| matches!(r, Some(Ok(v)) if v["ai"] == "ok");
    let chat = !s.ai_turns.is_empty() || ok(&s.ai_res);
    let topic = s
        .ai_turns
        .first()
        .map_or(s.ai_last_q.as_str(), |(q, _)| q.as_str());
    let hint = if chat {
        s.trf("ai.followUpPlaceholder", &[("topic", topic)])
    } else {
        s.tr("ai.placeholder")
    };
    let ask = s.tr(if chat { "ai.followUp" } else { "ai.ask" });
    let input = text_input(&hint, &s.ai_q)
        .on_input(Message::AiQuery)
        .on_submit(Message::AiAsk)
        .size(15)
        .padding(0)
        .style(th::search(p));
    col = col.push(
        container(
            row![
                ico("spark", 22.0, p.mute),
                input,
                primary(p, ask, (!s.ai_busy).then_some(Message::AiAsk))
            ]
            .spacing(12)
            .align_y(Alignment::Center),
        )
        .height(54)
        .padding([0, 10])
        .align_y(Alignment::Center)
        .style(th::search_box(p, false)),
    );
    if chat {
        col = col.push(
            row![
                secondary(p, s.tr("ai.newChat"), Some(Message::AiNewChat)),
                label(s.tr("ai.chatNote"), 12.5, p.mute).width(Fill)
            ]
            .spacing(12)
            .align_y(Alignment::Center),
        );
    }
    // Earlier rounds, then the current question with its answer.
    for (q, v) in &s.ai_turns {
        col = col.push(eye(p, q.clone())).push(ai_answer(s, p, v));
    }
    // The question above its answer (also when it came from the store search
    // with Tab and so never stood in the field), as in the desktop app.
    let current = !s.ai_turns.is_empty() || s.ai_busy || s.ai_res.is_some();
    if current && !s.ai_last_q.is_empty() {
        col = col.push(eye(p, s.ai_last_q.clone()));
    }
    col = col.push(ai_result(s, p));
    let Some(res) = &s.ai else {
        return col.push(spinner_text(p, s.tr("store.loading"))).into();
    };
    let mut models = column![label(s.tr("ai.models"), 14.0, p.text).font(BOLD)].spacing(8);
    match res.first() {
        Some(Ok(v)) => {
            let list = v
                .get("models")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            if list.is_empty() {
                models = models.push(label(s.tr("ai.noModels"), 13.0, p.mute));
            }
            for m in list {
                let name = m
                    .get("name")
                    .and_then(Value::as_str)
                    .or_else(|| m.as_str())
                    .unwrap_or("?")
                    .to_string();
                let unload = secondary(
                    p,
                    s.trf("ai.unload", &[("model", &name)]),
                    Some(Message::AiUnload(name.clone())),
                );
                models = models.push(
                    row![
                        ico("spark", 16.0, p.at),
                        label(name, 13.5, p.text).width(Fill),
                        unload
                    ]
                    .spacing(10)
                    .align_y(Alignment::Center),
                );
            }
        }
        _ => models = models.push(label(s.tr("ai.offline"), 13.0, p.mute)),
    }
    col = col.push(
        container(models)
            .padding(16)
            .width(Fill)
            .style(th::card(p, false)),
    );
    if let Some(Ok(v)) = res.get(1) {
        let g = |k: &str| {
            v.get(k)
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string()
        };
        let mut rec = column![label(s.tr("ai.recommend"), 14.0, p.text).font(BOLD)].spacing(6);
        let model = g("model");
        if !model.is_empty() {
            rec = rec.push(label(model.clone(), 20.0, p.at).font(BOLD));
        }
        if let Some(ram) = v.get("available_ram_mb").and_then(Value::as_u64) {
            rec = rec.push(label(
                s.trf("ai.freeRam", &[("ram", &ram.to_string())]),
                13.0,
                p.text,
            ));
        }
        let missing =
            !model.is_empty() && v.get("installed").and_then(Value::as_bool) != Some(true);
        if missing {
            rec = rec.push(label(
                s.trf("ai.download", &[("model", &model)]),
                13.0,
                p.text,
            ));
        }
        let ollama = matches!(res.first(), Some(Ok(_)));
        if let Some((name, progress, _)) = &s.ai_pull {
            rec = rec.push(pull_progress(s, p, name, progress));
        } else if let Some(offer) = pull_offer(s, p, v, ollama) {
            rec = rec.push(offer);
        }
        // The backend's reason is a fixed English sentence; show it in the UI language.
        if !g("reason").is_empty() {
            rec = rec.push(label(s.tr("ai.recReason"), 13.0, p.mute));
        }
        // The optional larger model, offered on strong devices after the hardware check.
        let alternatives = v
            .get("alternatives")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        for alt in &alternatives {
            let name = alt.get("model").and_then(Value::as_str).unwrap_or_default();
            if name.is_empty() {
                continue;
            }
            rec = rec.push(label(
                s.trf("ai.alternative", &[("model", name)]),
                13.0,
                p.mute,
            ));
            if s.ai_pull.is_none() {
                if let Some(offer) = pull_offer(s, p, alt, ollama) {
                    rec = rec.push(offer);
                }
            }
        }
        if let Some(hw) = &s.ai_hw {
            rec = rec.push(hardware_info(s, p, hw));
        }
        // Trial answer for the model of the last answer, else the recommendation
        // if installed, else the first installed model.
        let installed: Vec<String> = match res.first() {
            Some(Ok(m)) => m
                .get("models")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(|m| m.get("name").and_then(Value::as_str).or_else(|| m.as_str()))
                .map(str::to_string)
                .collect(),
            _ => Vec::new(),
        };
        let used = match &s.ai_res {
            Some(Ok(r)) => r.get("model").and_then(Value::as_str).map(str::to_string),
            _ => None,
        };
        let testable = used
            .filter(|m| installed.contains(m))
            .or_else(|| (!model.is_empty() && installed.contains(&model)).then(|| model.clone()))
            .or_else(|| installed.first().cloned());
        let testing = matches!(s.ai_test, Some((_, None)));
        let mut bar = row![secondary(
            p,
            s.tr("ai.checkHw"),
            (!s.ai_hw_busy).then_some(Message::AiHardware)
        )]
        .spacing(10);
        if let Some(t) = &testable {
            bar = bar.push(secondary(
                p,
                s.trf("ai.test", &[("model", t)]),
                (!testing).then(|| Message::AiTest(t.clone())),
            ));
        }
        rec = rec.push(bar);
        if s.ai_hw_busy {
            rec = rec.push(spinner_text(p, s.tr("ai.checkHw")));
        }
        if let Some(t) = test_result(s, p) {
            rec = rec.push(t);
        }
        col = col.push(
            container(rec)
                .padding(16)
                .width(Fill)
                .style(th::card(p, false)),
        );
    }
    col.into()
}

/// "Download …" for a recommended model that is not installed, then the
/// question with its size. Needs a running Ollama and a size the backend
/// offers (`download_mb`), so only models Appmenu allows can be pulled.
fn pull_offer<'a>(s: &State, p: Pal, m: &Value, ollama: bool) -> Option<El<'a>> {
    let model = m.get("model").and_then(Value::as_str).unwrap_or_default();
    let installed = m.get("installed").and_then(Value::as_bool) == Some(true);
    let mb = m.get("download_mb").and_then(Value::as_u64)?;
    if model.is_empty() || installed || !ollama {
        return None;
    }
    let size = download_size(mb, s.cfg.lang);
    let vars = [("model", model), ("size", size.as_str())];
    if s.ai_pull_ask.as_deref() == Some(model) {
        return Some(
            column![
                label(s.trf("ai.downloadConfirm", &vars), 13.0, p.text),
                row![
                    primary(
                        p,
                        s.tr("ai.downloadStart"),
                        Some(Message::AiPull(model.to_string()))
                    ),
                    secondary(p, s.tr("act.cancel"), Some(Message::AiPullAsk(None))),
                ]
                .spacing(10)
            ]
            .spacing(8)
            .into(),
        );
    }
    Some(secondary(
        p,
        s.trf("ai.downloadBtn", &vars),
        Some(Message::AiPullAsk(Some(model.to_string()))),
    ))
}

/// What "Check my hardware" found: CPU threads, RAM, each graphics adapter.
fn hardware_info<'a>(s: &State, p: Pal, hw: &Result<Value, String>) -> El<'a> {
    let Ok(hw) = hw else {
        return column![].into();
    };
    let n = |k: &str| hw.get(k).and_then(Value::as_u64);
    let mut c = column![label(s.tr("ai.hwTitle"), 13.5, p.text).font(BOLD)].spacing(4);
    if let Some(t) = n("cpu_threads") {
        c = c.push(label(
            s.trf("ai.hwCpu", &[("n", &t.to_string())]),
            13.0,
            p.text,
        ));
    }
    if let (Some(free), Some(total)) = (n("ram_available_mb"), n("ram_total_mb")) {
        c = c.push(label(
            s.trf(
                "ai.hwRam",
                &[("free", &free.to_string()), ("total", &total.to_string())],
            ),
            13.0,
            p.text,
        ));
    }
    let gpus = hw
        .get("gpus")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    if gpus.is_empty() {
        c = c.push(label(s.tr("ai.hwNoGpu"), 13.0, p.text));
    }
    for g in &gpus {
        let name = g.get("name").and_then(Value::as_str).unwrap_or("?");
        let mut line = name.to_string();
        if let Some(d) = g
            .get("driver")
            .and_then(Value::as_str)
            .filter(|d| !d.is_empty())
        {
            line.push_str(&format!(" · {d}"));
        }
        let vram = match g.get("vram_mb").and_then(Value::as_u64) {
            Some(mb) => s.trf("ai.hwVram", &[("mb", &mb.to_string())]),
            None => s.tr("ai.hwVramUnknown"),
        };
        c = c.push(label(format!("{line} · {vram}"), 13.0, p.text));
    }
    c.push(label(s.tr("ai.hwNote"), 12.5, p.mute)).into()
}

/// The trial answer: running, answered in n seconds, empty, or failed.
fn test_result<'a>(s: &State, p: Pal) -> Option<El<'a>> {
    let (model, result) = s.ai_test.as_ref()?;
    Some(match result {
        None => spinner_text(p, s.trf("ai.testing", &[("model", model)])),
        Some(Ok(v)) => {
            let ms = v.get("ms").and_then(Value::as_u64).unwrap_or(0);
            let secs = format!("{:.1}", ms as f64 / 1000.0);
            let secs = if s.cfg.lang.key() == "en" {
                secs
            } else {
                secs.replace('.', ",")
            };
            let ok = v.get("ok").and_then(Value::as_bool) == Some(true);
            let (kind, key) = if ok {
                ("ok", "ai.testOk")
            } else {
                ("warn", "ai.testEmpty")
            };
            note(p, kind, s.trf(key, &[("model", model), ("s", &secs)]))
        }
        Some(Err(e)) => note(
            p,
            "bad",
            s.trf(
                "ai.testFailed",
                &[("error", &crate::i18n::backend(s.cfg.lang, e))],
            ),
        ),
    })
}

/// "1.4 GB" / "1,4 GB" from the approximate size in MB.
fn download_size(mb: u64, lang: crate::i18n::Lang) -> String {
    if mb < 1000 {
        return format!("{mb} MB");
    }
    let text = format!("{:.1} GB", mb as f64 / 1000.0);
    if lang.key() == "en" {
        text
    } else {
        text.replace('.', ",")
    }
}

/// Progress of the running model download, with a cancel button.
fn pull_progress<'a>(s: &State, p: Pal, model: &str, v: &Value) -> El<'a> {
    let percent = v.get("percent").and_then(Value::as_u64);
    let mut head = s.trf("ai.downloading", &[("model", model)]);
    if let Some(pc) = percent {
        head.push_str(&format!(" {pc} %"));
    }
    if let (Some(done), Some(total)) = (
        v.get("completed_mb").and_then(Value::as_u64),
        v.get("total_mb").and_then(Value::as_u64).filter(|t| *t > 0),
    ) {
        let amount = s.trf(
            "ai.downloadProgress",
            &[("done", &done.to_string()), ("total", &total.to_string())],
        );
        head.push_str(&format!(" · {amount}"));
    }
    column![
        label(head, 13.0, p.text),
        progress_bar(0.0..=100.0, percent.unwrap_or(0) as f32).girth(6),
        secondary(p, s.tr("act.cancel"), Some(Message::AiPullCancel)),
    ]
    .spacing(8)
    .into()
}

// ---- run files ---------------------------------------------------------

fn size_text(n: u64) -> String {
    match n {
        n if n >= 1 << 30 => format!("{:.1} GB", n as f64 / (1u64 << 30) as f64),
        n if n >= 1 << 20 => format!("{:.1} MB", n as f64 / (1u64 << 20) as f64),
        n if n >= 1024 => format!("{} KB", n / 1024),
        n => format!("{n} B"),
    }
}

fn check_row<'a>(p: Pal, on: bool, text: String, msg: Message) -> El<'a> {
    button(
        row![
            checkbox(p, on, msg.clone()),
            label(text, 13.5, p.text).width(Fill)
        ]
        .spacing(10)
        .align_y(Alignment::Center),
    )
    .padding([4, 0])
    .style(th::link(p))
    .on_press(msg)
    .into()
}

/// What the file is, warnings, script preview and the two confirmations.
fn run_review<'a>(s: &'a State, p: Pal, info: &'a appmenu_cli::launcher::Info) -> El<'a> {
    let mut col = column![label(info.name.clone(), 18.0, p.text).font(BOLD)].spacing(10);
    if !info.warnings.is_empty() {
        let mut w = column![label(s.tr("run.warnings"), 13.5, p.text).font(BOLD)].spacing(4);
        for key in &info.warnings {
            w = w.push(label(
                format!("• {}", s.tr(&format!("run.warn.{key}"))),
                13.0,
                p.text,
            ));
        }
        col = col.push(
            container(w)
                .padding([12, 14])
                .width(Fill)
                .style(th::note(p, "warn")),
        );
    }
    let how = if info.kind.in_terminal() {
        s.tr("run.howTerminal")
    } else {
        s.tr("run.howDirect")
    };
    let exec = if info.executable {
        s.tr("run.execYes")
    } else {
        s.tr("run.execAuto")
    };
    col = col
        .push(fact(
            p,
            s.tr("run.type"),
            s.tr(&format!("run.kind.{}", info.kind.key())),
        ))
        .push(fact(
            p,
            s.tr("run.where"),
            info.path
                .parent()
                .map(|d| d.display().to_string())
                .unwrap_or_default(),
        ))
        .push(fact(p, s.tr("run.size"), size_text(info.size)))
        .push(fact(p, s.tr("run.how"), how))
        .push(fact(p, s.tr("run.exec"), exec));
    if let Some(sb) = &info.shebang {
        col = col.push(fact(p, s.tr("run.interpreter"), sb.clone()));
    }
    col = col.push(fact(p, "SHA-256".into(), info.sha256.clone()));
    if let Some(pre) = &info.preview {
        col = col.push(label(s.tr("run.preview"), 13.5, p.text).font(BOLD));
        col = col.push(
            container(
                scrollable(label(pre.clone(), 12.5, p.text).font(iced::Font::MONOSPACE))
                    .height(iced::Length::Shrink),
            )
            .max_height(260)
            .padding(12)
            .width(Fill)
            .style(th::card(p, false)),
        );
    }
    if info.kind.supported() {
        col = col
            .push(check_row(
                p,
                s.run_ok,
                s.tr("run.confirm"),
                Message::RunConfirm(!s.run_ok),
            ))
            .push(check_row(
                p,
                s.run_trust,
                s.tr("run.trust"),
                Message::RunTrust(!s.run_trust),
            ));
    } else {
        col = col.push(note(p, "warn", s.tr("run.warn.unsupported")));
    }
    col = col.push(
        row![
            secondary(p, s.tr("run.cancel"), Some(Message::RunClose)),
            primary(
                p,
                s.tr("run.start"),
                (info.kind.supported() && s.run_ok).then_some(Message::RunStart)
            )
        ]
        .spacing(10),
    );
    container(col)
        .padding(18)
        .width(Fill)
        .style(th::card(p, true))
        .into()
}

fn run_page(s: &State, p: Pal) -> El<'_> {
    let mut col = column![
        eye(p, s.tr("run.eyebrow")),
        h1(p, s.tr("run.title")),
        mute(p, s.tr("run.intro")),
        note(
            p,
            "warn",
            format!("{} {}", s.tr("run.carefulTitle"), s.tr("run.careful"))
        )
    ]
    .spacing(10);
    if let Some((name, r)) = &s.run_last {
        let (kind, text) = match r {
            Ok(t) => ("ok", t.clone()),
            Err(e) => ("bad", crate::i18n::backend(s.cfg.lang, e)),
        };
        col = col.push(note(p, kind, format!("{name}: {text}")));
    }
    match &s.run_info {
        Some(Ok(info)) => col = col.push(run_review(s, p, info)),
        Some(Err(e)) => col = col.push(note(p, "bad", crate::i18n::backend(s.cfg.lang, e))),
        None => {}
    }
    col = col.push(
        row![
            primary(p, s.tr("run.pick"), Some(Message::RunPick)),
            secondary(
                p,
                s.tr("run.refresh"),
                (!s.run_busy).then_some(Message::RunScan)
            )
        ]
        .spacing(10),
    );
    col = col
        .push(h2(p, s.tr("run.found")))
        .push(mute(p, s.tr("run.foundNote")));
    match &s.run_files {
        None => col = col.push(spinner_text(p, s.tr("run.scanning"))),
        Some(files) if files.is_empty() => col = col.push(mute(p, s.tr("run.none"))),
        Some(files) => {
            for (path, kind) in files {
                let name = path
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_default();
                let dir = path
                    .parent()
                    .map(|d| d.display().to_string())
                    .unwrap_or_default();
                let icon = match kind {
                    appmenu_cli::launcher::Kind::AppImage => "box",
                    _ => "file",
                };
                col = col.push(
                    button(
                        row![
                            ico(icon, 20.0, p.at),
                            column![
                                label(name, 14.0, p.text).font(SEMI),
                                label(dir, 12.0, p.mute)
                            ]
                            .spacing(2)
                            .width(Fill),
                            chip_tag(p, "", None, s.tr(&format!("run.kind.{}", kind.key())))
                        ]
                        .spacing(12)
                        .align_y(Alignment::Center),
                    )
                    .width(Fill)
                    .padding([10, 14])
                    .style(th::nav(p, 0.0))
                    .on_press(Message::RunOpen(path.clone())),
                );
            }
        }
    }
    if !s.cfg.run_trust.is_empty() {
        col = col
            .push(h2(p, s.tr("run.trustedTitle")))
            .push(mute(p, s.tr("run.trustedNote")));
        for (path, _) in &s.cfg.run_trust {
            col = col.push(
                row![
                    label(path.clone(), 13.0, p.text).width(Fill),
                    secondary(
                        p,
                        s.tr("run.untrust"),
                        Some(Message::RunUntrust(path.clone()))
                    )
                ]
                .spacing(10)
                .align_y(Alignment::Center),
            );
        }
    }
    col.into()
}

/// Result of an AI Overview question: status, verified quotes, sources.
/// One answer: its status line, the checked statements with their passages,
/// and quotes that back none of them. Used for the current and earlier rounds.
fn ai_answer<'a>(s: &'a State, p: Pal, v: &Value) -> Column<'a, Message> {
    let str_of = |x: &Value| x.as_str().unwrap_or_default().to_string();
    let (kind, text) = match v["ai"].as_str().unwrap_or("") {
        "ok" => ("ok", s.trf("ai.ok", &[("model", &str_of(&v["model"]))])),
        "offline" => ("info", s.tr("ai.offlineHits")),
        "no_model" => (
            "warn",
            s.trf(
                "ai.noModel",
                &[("model", v["recommended"].as_str().unwrap_or("qwen3:1.7b"))],
            ),
        ),
        "model_missing" => ("warn", s.tr("ai.modelMissing")),
        "no_sources" => ("info", s.tr("ai.noSources")),
        _ => ("warn", s.tr("ai.failed")),
    };
    let mut col = column![note(p, kind, text)].spacing(10);
    // Statements first, each with the passage that backs it.
    let claims = v["claims"].as_array().cloned().unwrap_or_default();
    for c in &claims {
        let n = c["source_id"].as_u64().unwrap_or(0);
        col = col.push(
            button(
                column![
                    label(str_of(&c["text"]), 15.0, p.text)
                        .font(SEMI)
                        .line_height(1.5),
                    label(
                        format!(
                            "“{}” — [{n}] {}",
                            str_of(&c["evidence"]),
                            str_of(&c["title"])
                        ),
                        12.5,
                        p.mute
                    )
                ]
                .spacing(6),
            )
            .width(Fill)
            .padding(14)
            .style(th::card_button(p, false))
            .on_press(Message::AiOpen(n)),
        );
    }
    let backing = |q: &Value| claims.iter().any(|c| c["evidence"] == q["quote"]);
    for q in v["quotes"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|q| !backing(q))
    {
        let n = q["source_id"].as_u64().unwrap_or(0);
        col = col.push(
            button(
                column![
                    label(format!("“{}”", str_of(&q["quote"])), 15.0, p.text).line_height(1.5),
                    label(format!("— [{n}] {}", str_of(&q["title"])), 12.5, p.mute)
                ]
                .spacing(6),
            )
            .width(Fill)
            .padding(14)
            .style(th::card_button(p, false))
            .on_press(Message::AiOpen(n)),
        );
    }
    if let Some(n) = v["rejected"].as_u64().filter(|n| *n > 0) {
        col = col.push(label(
            s.trf("ai.rejected", &[("n", &n.to_string())]),
            12.5,
            p.mute,
        ));
    }
    if let Some(n) = v["unsupported"].as_u64().filter(|n| *n > 0) {
        col = col.push(label(
            s.trf("ai.unsupported", &[("n", &n.to_string())]),
            12.5,
            p.mute,
        ));
    }
    col
}

fn ai_result<'a>(s: &'a State, p: Pal) -> El<'a> {
    if s.ai_busy {
        return row![
            spinner_text(p, s.tr("ai.running")),
            secondary(p, s.tr("act.cancel"), Some(Message::AiCancel))
        ]
        .spacing(14)
        .align_y(Alignment::Center)
        .into();
    }
    let v = match &s.ai_res {
        None => return space().height(0).into(),
        Some(Err(e)) => return note(p, "bad", e.clone()),
        Some(Ok(v)) => v,
    };
    let mut col = ai_answer(s, p, v);
    let str_of = |x: &Value| x.as_str().unwrap_or_default().to_string();
    let sources = v["sources"].as_array().cloned().unwrap_or_default();
    if !sources.is_empty() {
        col = col.push(h2(p, s.tr("ai.sources")));
        for src in sources {
            let n = src["source_id"].as_u64().unwrap_or(0);
            col = col.push(
                button(
                    row![
                        container(label(n.to_string(), 14.0, p.at).font(BOLD))
                            .width(38)
                            .height(38)
                            .center_x(38)
                            .center_y(38)
                            .style(th::icon_box(p, 10.0)),
                        column![
                            label(str_of(&src["title"]), 14.5, p.text).font(SEMI),
                            label(clip(&str_of(&src["summary"]), 90), 12.5, p.mute)
                        ]
                        .spacing(2)
                        .width(Fill),
                        label(str_of(&src["id"]), 12.0, p.mute)
                    ]
                    .spacing(14)
                    .align_y(Alignment::Center),
                )
                .width(Fill)
                .padding([10, 16])
                .style(th::card_button(p, false))
                .on_press(Message::AiOpen(n)),
            );
        }
    }
    col.push(label(s.tr("ai.experimental"), 12.5, p.mute))
        .push(label(s.tr("ai.footer"), 12.5, p.mute))
        .into()
}

// ---- overview ------------------------------------------------------------

/// (id, i18n key, category, icon)
pub const FEATURES: [(&str, &str, &str, &str); 7] = [
    ("store", "feat.store", "inst", "store"),
    ("installed", "feat.installed", "inst", "box"),
    ("updates", "feat.updates", "inst", "up"),
    ("files", "feat.files", "dat", "file"),
    ("ai", "feat.ai", "pruef", "spark"),
    ("rights", "feat.rights", "sys", "lock"),
    ("settings", "feat.settings", "sys", "sl"),
];
pub const PINNED: [&str; 5] = ["store", "installed", "updates", "ai", "settings"];

fn feature_target(id: &str) -> Option<Page> {
    Some(match id {
        "store" => Page::Store,
        "installed" => Page::Installed,
        "updates" => Page::Updates,
        "ai" => Page::Ai,
        "settings" => Page::Settings,
        "files" => Page::Run,
        "rights" => Page::Rights,
        _ => return None,
    })
}

fn feature_msg(id: &str) -> Message {
    feature_target(id)
        .map(Message::Nav)
        .unwrap_or(Message::Nav(Page::Category(match id {
            "files" => "dat",
            _ => "sys",
        })))
}

fn home(s: &State, p: Pal) -> El<'_> {
    let bar = button(
        container(
            row![
                ico("search", 22.0, p.mute),
                label(s.tr("store.placeholder"), 15.0, p.mute),
                space::horizontal(),
                kbd(p, "Ctrl K")
            ]
            .spacing(12)
            .align_y(Alignment::Center),
        )
        .height(50)
        .padding([0, 18])
        .align_y(Alignment::Center)
        .style(th::search_box(p, false)),
    )
    .padding(0)
    .style(|_: &iced::Theme, _| button::Style::default())
    .on_press(Message::Nav(Page::Store));
    let l = &s.cfg.look;
    let (gap, ps, pp) = (l.get("gap") as f32, l.get("ps") as f32, l.get("pp") as f32);
    let mut pins = Row::new().spacing(gap.min(16.0));
    for id in PINNED {
        let f = FEATURES.iter().find(|f| f.0 == id).expect("pinned feature");
        pins = pins.push(
            button(
                column![
                    ico(f.3, ps, p.at),
                    label(s.tr(f.1), 13.0, p.text).font(SEMI)
                ]
                .spacing(12)
                .align_x(Alignment::Center),
            )
            .width(Length::FillPortion(1))
            .padding([pp, 6.0])
            .style(th::card_button(p, false))
            .on_press(feature_msg(f.0)),
        );
    }
    // Discover groups: Layout → Columns per row (at most the four groups).
    let per_row = (l.get("cols") as usize).clamp(1, 4);
    let mut groups = Column::new().spacing(gap);
    let mut line = Row::new().spacing(gap);
    let mut in_line = 0;
    for cat in ["inst", "dat", "pruef", "sys"] {
        let mut g = Column::new().spacing(8).align_x(Alignment::Center);
        for f in FEATURES.iter().filter(|f| f.2 == cat).take(3) {
            g = g.push(
                button(
                    column![ico(f.3, 22.0, p.at), label(s.tr(f.1), 13.0, p.text)]
                        .spacing(10)
                        .align_x(Alignment::Center),
                )
                .width(Fill)
                .padding([8, 2])
                .style(th::nav(p, 0.0))
                .on_press(feature_msg(f.0)),
            );
        }
        let panel = container(g)
            .width(Fill)
            .height(168)
            .padding([20, 8])
            .center_y(168)
            .style(th::card(p, false));
        let link = button(
            row![
                label(s.tr(&format!("cat.{cat}")), 13.0, p.text),
                ico("chev", 11.0, p.text)
            ]
            .spacing(8)
            .align_y(Alignment::Center),
        )
        .style(th::link(p))
        .on_press(Message::Nav(Page::Category(cat)));
        line = line.push(
            column![panel, link]
                .spacing(20)
                .align_x(Alignment::Center)
                .width(Length::FillPortion(1)),
        );
        in_line += 1;
        if in_line == per_row {
            groups = groups.push(line);
            line = Row::new().spacing(gap);
            in_line = 0;
        }
    }
    if in_line > 0 {
        for _ in in_line..per_row {
            line = line.push(space().width(Length::FillPortion(1)));
        }
        groups = groups.push(line);
    }
    let show_all = button(
        row![
            label(s.tr("home.showAll"), 12.5, p.mute),
            ico("ext", 12.0, p.mute)
        ]
        .spacing(8),
    )
    .style(th::link(p))
    .on_press(Message::Nav(Page::All));
    column![
        bar,
        space().height(24),
        eye(p, s.tr("home.tagline")),
        h1(p, s.tr("home.title")),
        mute(p, s.tr("home.mute")),
        space().height(20),
        h2(p, s.tr("home.pinned")),
        pins,
        space().height(20),
        row![h2(p, s.tr("home.discover")), space::horizontal(), show_all]
            .align_y(Alignment::Center),
        groups,
    ]
    .spacing(10)
    .into()
}

fn features<'a>(
    s: &'a State,
    p: Pal,
    title: String,
    list: Vec<&'a (&'static str, &'static str, &'static str, &'static str)>,
) -> El<'a> {
    let mut col = column![
        h1(p, title),
        mute(
            p,
            s.trf("store.apps", &[("n", &list.len().to_string())])
                .replace("Apps", "")
                .replace("apps", "")
                .trim()
                .to_string()
        ),
        space().height(8)
    ]
    .spacing(8);
    for f in list {
        let soon = feature_target(f.0).is_none();
        let row_ = row![
            container(ico(f.3, 20.0, p.at))
                .width(38)
                .height(38)
                .center_x(38)
                .center_y(38)
                .style(move |_: &iced::Theme| container::Style {
                    background: Some(iced::Background::Color(p.asoft)),
                    border: iced::Border {
                        radius: 10.0.into(),
                        ..Default::default()
                    },
                    ..Default::default()
                }),
            column![
                label(s.tr(f.1), 14.5, p.text).font(SEMI),
                label(s.tr(&format!("{}.desc", f.1)), 12.5, p.mute)
            ]
            .spacing(2)
            .width(Fill),
            ico(
                "star",
                20.0,
                if PINNED.contains(&f.0) { p.at } else { p.mute }
            ),
        ]
        .spacing(14)
        .align_y(Alignment::Center);
        col = col.push(
            button(row_)
                .width(Fill)
                .padding([13, 16])
                .style(th::card_button(p, false))
                .on_press(feature_msg(f.0)),
        );
        if soon && f.2 != "sys" {
            col = col.push(note(p, "info", s.tr("feat.soon")));
        }
    }
    col.into()
}

// ---- rights & policies ---------------------------------------------------

/// Capabilities shown on the rights page, in this order. Keys the backend
/// does not report on this platform are left out.
const CAPS: [&str; 13] = [
    "search",
    "browse",
    "detail",
    "install_user",
    "list",
    "updates",
    "launch",
    "remove",
    "scan",
    "hash",
    "file_info",
    "open_exe",
    "ai_local",
];

/// One line with a check or a dash: `on` true, false or unknown (None).
fn status_line<'a>(p: Pal, text: String, on: Option<bool>, state: String) -> El<'a> {
    let (icon, color) = match on {
        Some(true) => ("check", p.at),
        Some(false) => ("circ", p.mute),
        None => ("circ", p.mute),
    };
    row![
        ico(icon, 16.0, color),
        label(text, 14.0, p.text).width(Fill),
        label(state, 12.5, p.mute),
    ]
    .spacing(10)
    .align_y(Alignment::Center)
    .into()
}

/// Settings → System → Rights & policies: the session, what works on this
/// computer (from `appmenu-cli info`) and the fixed rules.
fn rights(s: &State, p: Pal) -> El<'_> {
    let mut col = column![
        eye(p, s.tr("cat.sys")),
        h1(p, s.tr("feat.rights")),
        mute(p, s.tr("rights.intro")),
        h2(p, s.tr("rights.session")),
        label(s.user.clone(), 14.0, p.text),
    ]
    .spacing(10);
    let Some(sys) = &s.sys else {
        return col.push(spinner_text(p, s.tr("rights.loading"))).into();
    };
    col = col.push(if s.is_root() {
        note(p, "warn", s.tr("store.root"))
    } else if s.elevated() {
        note(p, "warn", s.tr("rights.elevated"))
    } else {
        note(p, "ok", s.tr("rights.normal"))
    });

    let yes = s.tr("rights.available");
    let no = s.tr("rights.unavailable");
    let state = |on: bool| if on { yes.clone() } else { no.clone() };
    col = col.push(h2(p, s.tr("rights.can")));
    let caps = sys.get("capabilities");
    for key in CAPS {
        if let Some(on) = caps.and_then(|c| c.get(key)).and_then(Value::as_bool) {
            col = col.push(status_line(
                p,
                s.tr(&format!("rights.cap.{key}")),
                Some(on),
                state(on),
            ));
        }
    }

    if LINUX {
        col = col.push(h2(p, s.tr("rights.tools")));
        let flag = |v: Option<&Value>, k: &str| v.and_then(|v| v.get(k)).and_then(Value::as_bool);
        let fp = sys.get("flatpak");
        let tools = s.pkg_tools.as_ref();
        for (name, on) in [
            ("Flatpak".to_string(), flag(fp, "flatpak")),
            (s.tr("rights.flathubUser"), flag(fp, "flathub")),
            ("pacman".to_string(), flag(tools, "pacman")),
            (s.tr("rights.polkit"), flag(tools, "pkexec")),
            ("checkupdates".to_string(), flag(tools, "checkupdates")),
        ] {
            let st = on.map(state).unwrap_or_default();
            col = col.push(status_line(p, name, on, st));
        }
        let helper = tools
            .and_then(|t| t.get("helper"))
            .and_then(Value::as_str)
            .map(str::to_string);
        let st = helper.clone().unwrap_or_else(|| s.tr("rights.none"));
        col = col.push(status_line(
            p,
            s.tr("rights.aurHelper"),
            tools.map(|_| helper.is_some()),
            st,
        ));
    } else if let Some(v) = sys.get("wingetVersion") {
        col = col.push(h2(p, s.tr("rights.tools")));
        let ver = v.as_str().map(str::to_string);
        let st = ver.clone().unwrap_or_else(|| no.clone());
        col = col.push(status_line(p, "WinGet".into(), Some(ver.is_some()), st));
    }

    col = col.push(h2(p, s.tr("rights.rules")));
    let install = if LINUX {
        "rights.rule.installLinux"
    } else {
        "rights.rule.installWindows"
    };
    for key in [
        "rights.rule.noElevation",
        install,
        "rights.rule.confirm",
        "rights.rule.noShell",
        "rights.rule.ai",
        "rights.rule.noMalware",
    ] {
        col = col.push(
            row![
                label("•", 14.0, p.at),
                label(s.tr(key), 14.0, p.text).width(Fill)
            ]
            .spacing(10),
        );
    }
    col.into()
}

// ---- settings ------------------------------------------------------------

fn settings(s: &State, p: Pal) -> El<'_> {
    let mut themes = Row::new().spacing(12);
    for surf in Surface::ALL {
        let prev = s.pal_for(surf);
        let selected = s.cfg.surface == surf;
        let swatch = |c: Color, w: f32| {
            container(space())
                .width(w)
                .height(40)
                .style(move |_: &iced::Theme| container::Style {
                    background: Some(iced::Background::Color(c)),
                    ..Default::default()
                })
        };
        let preview = container(row![
            swatch(Color { a: 1.0, ..prev.bg }, 40.0),
            swatch(Color { a: 1.0, ..prev.win }, 40.0),
            swatch(prev.accent, 16.0)
        ])
        .clip(true)
        .style(move |_: &iced::Theme| container::Style {
            border: iced::Border {
                color: p.line,
                width: 1.0,
                radius: 10.0.into(),
            },
            ..Default::default()
        });
        let mut head = row![
            label(s.tr(&format!("theme.{}", surf.key())), 14.5, p.text).font(BOLD),
            space::horizontal()
        ]
        .align_y(Alignment::Center);
        if selected {
            head = head.push(ico("check", 16.0, p.at));
        }
        themes = themes.push(
            button(
                column![
                    preview,
                    head,
                    label(s.tr(&format!("theme.{}.desc", surf.key())), 12.5, p.mute)
                ]
                .spacing(10),
            )
            .width(Length::FillPortion(1))
            .padding(14)
            .style(th::theme_card(p, selected))
            .on_press(crate::Message::SetSurface(surf)),
        );
    }
    let mut modes = Row::new().spacing(8);
    for (m, key) in [
        (th::Appearance::System, "mode.system"),
        (th::Appearance::Light, "mode.light"),
        (th::Appearance::Dark, "mode.dark"),
    ] {
        modes = modes.push(
            button(label(s.tr(key), 14.0, p.text))
                .padding([9, 16])
                .style(th::chip(p, s.cfg.appearance == m))
                .on_press(Message::SetAppearance(m)),
        );
    }
    let mut accents = Row::new().spacing(12).align_y(Alignment::Center);
    for (key, c, _) in ACCENTS {
        accents = accents.push(
            button(space())
                .width(32)
                .height(32)
                .style(th::swatch(th::hex(c), s.cfg.accent == key, p.text))
                .on_press(Message::SetAccent(key.to_string())),
        );
    }
    // Own colour (themes.js edColor): a swatch plus a #rrggbb field.
    let custom = s.cfg.accent == "custom";
    accents = accents.push(space().width(8)).push(
        button(space())
            .width(32)
            .height(32)
            .style(th::swatch(th::hex(&s.cfg.accent_color), custom, p.text))
            .on_press(Message::SetAccent("custom".into())),
    );
    accents = accents.push(
        row![
            label(s.tr("accent.custom"), 13.5, p.mute),
            text_input("#0078d4", &s.accent_draft)
                .on_input(Message::AccentHex)
                .width(110)
                .padding([7, 10])
                .size(14)
        ]
        .spacing(10)
        .align_y(Alignment::Center),
    );
    let mut langs = Row::new().spacing(8);
    for l in crate::i18n::Lang::ALL {
        langs = langs.push(
            button(label(l.name(), 14.0, p.text))
                .padding([9, 16])
                .style(th::chip(p, s.cfg.lang == l))
                .on_press(Message::SetLang(l)),
        );
    }
    let mut tabs = Row::new().spacing(8);
    for tab in SettingsTab::ALL {
        tabs = tabs.push(
            button(label(s.tr(tab.key()), 14.0, p.text))
                .padding([9, 16])
                .style(th::chip(p, s.settings_tab == tab))
                .on_press(Message::SettingsTab(tab)),
        );
    }
    let head = column![h1(p, s.tr("set.title")), tabs, space().height(4)].spacing(12);
    let body: Column<'_, Message> = match s.settings_tab {
        SettingsTab::Design => column![
            h2(p, s.tr("set.theme")),
            themes,
            space().height(8),
            h2(p, s.tr("set.mode")),
            modes,
            space().height(8),
            h2(p, s.tr("set.accent")),
            accents.wrap().vertical_spacing(10),
            space().height(8),
            h2(p, s.tr("design.glass")),
            number(s, p, "opacity", "design.opacity"),
            label(s.tr("design.glass.native"), 12.5, p.mute),
            kde_glass(s, p),
        ],
        SettingsTab::Layout => layout_tab(s, p),
        SettingsTab::System => {
            let store = if LINUX {
                column![
                    h2(p, s.tr("set.store")),
                    toggler(s.cfg.aur)
                        .label(s.tr("set.aur"))
                        .on_toggle(Message::SetAur),
                    label(s.tr("set.aurNote"), 12.5, p.mute)
                ]
            } else {
                column![
                    h2(p, s.tr("set.store")),
                    toggler(s.cfg.choco)
                        .label(s.tr("set.choco"))
                        .on_toggle(Message::SetChoco),
                    label(s.tr("set.chocoNote"), 12.5, p.mute)
                ]
            };
            column![store.spacing(12)]
        }
        SettingsTab::Language => {
            let mut c = column![h2(p, s.tr("set.language")), langs].spacing(12);
            // The English notice always, plus the same notice in the chosen
            // language when that is not English.
            c = c.push(note(
                p,
                "info",
                crate::i18n::t(crate::i18n::Lang::En, "lang.notice"),
            ));
            if s.cfg.lang != crate::i18n::Lang::En {
                c = c.push(note(p, "info", s.tr("lang.notice")));
            }
            c
        }
    };
    head.push(body.spacing(12)).into()
}

/// One number of the Layout tab as a slider (range from config::NUMBERS);
/// the settings are written when the slider is released.
fn number<'a>(s: &'a State, p: Pal, key: &'static str, name: &str) -> El<'a> {
    let (lo, hi) = NUMBERS
        .iter()
        .find(|x| x.0 == key)
        .map(|x| (x.1, x.2))
        .unwrap_or((0, 100));
    let v = s.cfg.look.get(key);
    let r = row![
        container(label(s.tr(name), 13.5, p.text)).width(170),
        slider(lo..=hi, v, move |x| Message::SetNumber(key, x))
            .on_release(Message::SaveConfig)
            .width(Fill),
        container(label(v.to_string(), 13.0, p.mute))
            .width(36)
            .align_x(Alignment::End),
    ]
    .spacing(12)
    .align_y(Alignment::Center);
    container(r).max_width(640).into()
}

/// Settings → Layout, the same groups as the web app (src/themes.js layoutView).
fn layout_tab(s: &State, p: Pal) -> Column<'_, Message> {
    let l = &s.cfg.look;
    let mut cards = Row::new().spacing(12);
    for nav in Nav::ALL {
        let (icon, name, desc) = match nav {
            Nav::Sidebar => ("grid", "layout.card.sidebar", "layout.card.sidebar.desc"),
            Nav::Rail => ("store", "layout.card.rail", "layout.card.rail.desc"),
            Nav::Bar => ("up", "layout.card.bar", "layout.card.bar.desc"),
            Nav::Bottom => ("down", "layout.card.bottom", "layout.card.bottom.desc"),
            Nav::Dock => ("home", "layout.card.dock", "set.navDockDesc"),
        };
        let selected = s.cfg.nav == nav;
        let mut head = row![
            ico(icon, 18.0, p.at),
            label(s.tr(name), 14.5, p.text).font(BOLD),
            space::horizontal()
        ]
        .spacing(10)
        .align_y(Alignment::Center);
        if selected {
            head = head.push(ico("check", 16.0, p.at));
        }
        cards = cards.push(
            button(column![head, label(s.tr(desc), 12.5, p.mute)].spacing(8))
                .width(220)
                .padding(14)
                .style(th::theme_card(p, selected))
                .on_press(Message::SetNav(nav)),
        );
    }
    let chips = |items: Vec<(&'static str, String, bool, Message)>| -> El<'_> {
        let mut r = Row::new().spacing(8);
        for (_, name, on, msg) in items {
            r = r.push(
                button(label(name, 14.0, p.text))
                    .padding([9, 16])
                    .style(th::chip(p, on))
                    .on_press(msg),
            );
        }
        r.wrap().vertical_spacing(8).into()
    };
    let density = chips(
        DENSITY
            .iter()
            .map(|d| {
                (
                    d.0,
                    s.tr(&format!("layout.{}", d.0)),
                    l.density == d.0,
                    Message::SetDensity(d.0),
                )
            })
            .collect(),
    );
    let corner_names = [
        "corner.square",
        "corner.small",
        "corner.medium",
        "corner.large",
        "corner.round",
    ];
    let corners = chips(
        CORNERS
            .iter()
            .zip(corner_names)
            .map(|(c, name)| {
                let on = l.rounded
                    && [c.1, c.2, c.3, c.4] == [l.get("wr"), l.get("cr"), l.get("br"), l.get("ir")];
                (c.0, s.tr(name), on, Message::SetCorners(c.0))
            })
            .collect(),
    );
    let area = |key: &'static str, on: bool, name: &str| -> El<'_> {
        toggler(on)
            .label(s.tr(name))
            .on_toggle(move |v| Message::SetArea(key, v))
            .into()
    };
    let mut c = column![
        h2(p, s.tr("layout.navigation")),
        cards.wrap().vertical_spacing(12),
    ];
    if s.cfg.nav == Nav::Dock {
        c = c.push(label(s.tr("layout.dockNote"), 12.5, p.mute));
    }
    c.push(space().height(8))
        .push(h2(p, s.tr("layout.density")))
        .push(density)
        .push(label(s.tr("layout.note"), 12.5, p.mute))
        .push(number(s, p, "side", "layout.sidebar"))
        .push(number(s, p, "hh", "layout.header"))
        .push(number(s, p, "pad", "layout.contentPadding"))
        .push(number(s, p, "gap", "layout.cardGap"))
        .push(space().height(8))
        .push(h2(p, s.tr("layout.tiles")))
        .push(number(s, p, "cols", "layout.cardColumns"))
        .push(number(s, p, "ps", "layout.iconSize"))
        .push(number(s, p, "pp", "layout.tileGap"))
        .push(space().height(8))
        .push(h2(p, s.tr("layout.corners")))
        .push(area("rounded", l.rounded, "layout.rounded"))
        .push(corners)
        .push(number(s, p, "wr", "layout.window"))
        .push(number(s, p, "cr", "layout.cards"))
        .push(number(s, p, "br", "layout.buttons"))
        .push(number(s, p, "ir", "layout.inputs"))
        .push(space().height(8))
        .push(h2(p, s.tr("layout.areas")))
        .push(area("logo", l.logo, "layout.logo"))
        .push(area("subtitle", l.subtitle, "layout.subtitle"))
        .push(area("footer", l.footer, "layout.footer"))
        .push(
            toggler(s.cfg.motion)
                .label(s.tr("set.motionOn"))
                .on_toggle(Message::SetMotion),
        )
        .push(space().height(8))
        .push(
            row![
                secondary(p, s.tr("layout.export"), Some(Message::LayoutExport)),
                secondary(p, s.tr("layout.import"), Some(Message::LayoutImport)),
                secondary(p, s.tr("layout.reset"), Some(Message::LayoutReset)),
            ]
            .spacing(8),
        )
        .push(label(s.tr("layout.fileNote"), 12.5, p.mute))
}

// ---- modal ---------------------------------------------------------------

fn modal<'a>(s: &'a State, p: Pal, m: &'a Modal) -> El<'a> {
    let t = s.modal_anim.interpolate(0.0f32, 1.0, s.now);
    let close = Message::CloseModal;
    let body: Column<'a, Message> = match m {
        Modal::Install(list) | Modal::Update(list) => {
            let update = matches!(m, Modal::Update(_));
            let title = if update {
                s.trf("modal.updateTitle", &[("n", &list.len().to_string())])
            } else if list.len() == 1 {
                s.trf("modal.installOne", &[("name", &list[0].title)])
            } else {
                s.trf("modal.installTitle", &[("n", &list.len().to_string())])
            };
            let mut c = column![label(title, 17.0, p.text).font(BOLD)].spacing(12);
            // One line per backend that will run, so every scope is visible.
            let has = |src: Source| list.iter().any(|a| a.source == src);
            for (src, key) in [
                (Source::Flathub, "modal.installText"),
                (Source::Winget, "modal.installWin"),
                (Source::Scoop, "modal.installScoop"),
            ] {
                if has(src) {
                    c = c.push(label(s.tr(key), 13.5, p.mute));
                }
            }
            if has(Source::Choco) {
                c = c.push(note(p, "warn", s.tr("modal.installChoco")));
            }
            if s.elevated() {
                c = c.push(note(p, "warn", s.tr("modal.elevated")));
            }
            let shown = if update { 12 } else { LIMIT };
            for a in list.iter().take(shown) {
                let right = if a.available.is_empty() {
                    a.id.clone()
                } else {
                    format!("{} → {}", a.version, a.available)
                };
                c = c.push(
                    row![
                        app_icon(s, p, a, 32.0),
                        label(a.title.clone(), 14.0, p.text),
                        space::horizontal(),
                        label(right, 12.0, p.mute)
                    ]
                    .spacing(10)
                    .align_y(Alignment::Center),
                );
                if !update {
                    if let Some(info) = s.install_info.get(&a.id) {
                        c = c.push(install_check(s, p, a, info.as_ref()));
                    }
                }
            }
            let check = !update && s.install_needs_check();
            if check {
                if !LINUX {
                    c = c.push(label(s.tr("plan.source"), 12.0, p.mute)).push(label(
                        s.tr("plan.accept"),
                        12.0,
                        p.mute,
                    ));
                }
                let confirm = if LINUX {
                    "modal.confirmPerms"
                } else {
                    "plan.confirm"
                };
                c = c.push(
                    row![
                        checkbox(p, s.install_ok, Message::InstallConfirmToggle),
                        button(label(s.tr(confirm), 13.5, p.text))
                            .padding(0)
                            .style(th::link(p))
                            .on_press(Message::InstallConfirmToggle)
                    ]
                    .spacing(10)
                    .align_y(Alignment::Center),
                );
                if LINUX {
                    c = c.push(label(s.tr("detail.licenseNote"), 12.0, p.mute));
                }
            }
            let go = (update || s.install_ready()).then_some(Message::Confirm);
            c.push(
                row![
                    space::horizontal(),
                    secondary(p, s.tr("act.cancel"), Some(close)),
                    primary(
                        p,
                        s.tr(if update { "act.update" } else { "act.install" }),
                        go
                    )
                ]
                .spacing(10),
            )
        }
        Modal::Remove(a) => column![
            label(
                s.trf("modal.removeTitle", &[("name", &a.title)]),
                17.0,
                p.text
            )
            .font(BOLD),
            if a.source == Source::Choco {
                note(p, "warn", s.tr("modal.removeChoco"))
            } else {
                label(s.tr("modal.removeText"), 13.5, p.mute).into()
            },
            row![
                space::horizontal(),
                secondary(p, s.tr("act.cancel"), Some(close)),
                primary(p, s.tr("act.remove"), Some(Message::Confirm))
            ]
            .spacing(10),
        ]
        .spacing(12),
        Modal::Job { title, done } => {
            let mut c = column![label(title.clone(), 17.0, p.text).font(BOLD)].spacing(12);
            if done.is_none() && LINUX {
                c = c.push(label(s.tr("job.hint"), 13.0, p.mute));
            }
            // The last lines of the tool output, as in the desktop app.
            if !s.job_log.is_empty() {
                let tail = s.job_log[s.job_log.len().saturating_sub(12)..].join("\n");
                c = c.push(label(s.tr("job.output"), 12.5, p.mute)).push(
                    container(label(tail, 11.5, p.text).font(Font::MONOSPACE))
                        .padding(10)
                        .width(Fill)
                        .style(th::card(p, true)),
                );
            }
            match done {
                None => c = c.push(spinner_text(p, s.tr("job.running"))),
                Some(Ok(sum)) => {
                    c = c.push(note(
                        p,
                        "ok",
                        if sum.is_empty() {
                            s.tr("job.done")
                        } else {
                            format!("{} {}", s.tr("job.done"), sum)
                        },
                    ));
                    let mut r = row![space::horizontal()].spacing(10);
                    if let Some(a) = &s.job_launch {
                        r = r
                            .push(secondary(p, s.tr("act.done"), Some(close)))
                            .push(primary(
                                p,
                                s.trf("job.openNow", &[("name", &a.title)]),
                                Some(Message::JobLaunch),
                            ));
                    } else {
                        r = r.push(primary(p, s.tr("act.done"), Some(close)));
                    }
                    c = c.push(r);
                }
                Some(Err(e)) => {
                    c = c.push(note(p, "bad", s.tr("job.failed")));
                    c = c.push(
                        container(label(e.clone(), 12.5, th::hex("#d6e2f0")).font(Font::MONOSPACE))
                            .padding(14)
                            .width(Fill)
                            .style(th::code_box(p)),
                    );
                    c = c.push(row![
                        space::horizontal(),
                        secondary(p, s.tr("act.close"), Some(close))
                    ]);
                }
            }
            c
        }
        Modal::Aur { item, ok } => {
            let helper = if crate::which("paru") { "paru" } else { "yay" };
            let mut c = column![
                label(
                    s.trf("modal.aurTitle", &[("name", &item.name)]),
                    17.0,
                    p.text
                )
                .font(BOLD),
                label(s.trf("modal.aurText", &[("helper", helper)]), 13.5, p.mute),
            ]
            .spacing(12);
            // Notes on the PKGBUILD from the open detail page, in the interface language.
            let notes: Vec<String> = s
                .detail
                .as_ref()
                .and_then(|r| r.as_ref().ok())
                .and_then(|v| v.get("notes"))
                .and_then(Value::as_array)
                .map(|l| {
                    l.iter()
                        .filter_map(Value::as_str)
                        .take(5)
                        .map(|n| crate::i18n::backend(s.cfg.lang, n))
                        .collect()
                })
                .unwrap_or_default();
            for n in notes {
                c = c.push(
                    row![
                        container(space())
                            .width(10)
                            .height(10)
                            .style(th::dot(th::hex("#e05264"))),
                        label(n, 13.0, p.text)
                    ]
                    .spacing(10)
                    .align_y(Alignment::Center),
                );
            }
            c.push(note(p, "warn", s.tr("detail.aurWarn")))
                .push(
                    row![
                        checkbox(p, *ok, Message::AurConfirmToggle),
                        button(label(s.tr("modal.aurConfirm"), 13.5, p.text))
                            .padding(0)
                            .style(th::link(p))
                            .on_press(Message::AurConfirmToggle)
                    ]
                    .spacing(10)
                    .align_y(Alignment::Center),
                )
                .push(
                    row![
                        secondary(p, s.tr("act.cancel"), Some(close.clone())),
                        space::horizontal(),
                        secondary(
                            p,
                            s.tr("detail.pkgbuildShow"),
                            Some(Message::AurShowPkgbuild)
                        ),
                        primary(p, s.tr("act.openTerminal"), ok.then_some(Message::Confirm))
                    ]
                    .spacing(10),
                )
        }
        Modal::Partial => column![
            label(s.tr("partial.title"), 17.0, p.text).font(BOLD),
            label(s.tr("partial.text"), 13.5, p.mute),
            row![
                space::horizontal(),
                secondary(p, s.tr("act.cancel"), Some(close)),
                primary(p, s.tr("act.systemUpdate"), Some(Message::SystemUpdate))
            ]
            .spacing(10),
        ]
        .spacing(12),
        Modal::Keys => {
            let line = |k: &'a str, d: String| {
                row![container(kbd(p, k)).width(80), label(d, 14.0, p.text)]
                    .align_y(Alignment::Center)
            };
            column![
                label(s.tr("keys.title"), 17.0, p.text).font(BOLD),
                line("Ctrl K", s.tr("keys.search")),
                line("Enter", s.tr("keys.search")),
                line("Esc", s.tr("keys.back")),
                line("?", s.tr("keys.help")),
                line("Tab", s.tr("keys.tabAi")),
                line("Tab", s.tr("keys.dock")),
                row![
                    space::horizontal(),
                    secondary(p, s.tr("act.close"), Some(close))
                ],
            ]
            .spacing(12)
        }
    };
    let boxed = container(body)
        .padding(22)
        .width(480)
        .style(th::modal_box(p));
    let shifted = container(boxed).padding(Padding {
        top: 12.0 * (1.0 - t),
        ..Padding::ZERO
    });
    let scrim = mouse_area(
        container(center(opaque(shifted)))
            .width(Fill)
            .height(Fill)
            .style(th::scrim(t)),
    )
    .on_press(Message::CloseModal);
    opaque(scrim)
}

/// Flathub descriptions contain hard line breaks inside paragraphs. The web
/// version collapses them like HTML does; keep only paragraph breaks.
fn reflow(text: &str) -> String {
    text.split("\n\n")
        .map(|para| para.split_whitespace().collect::<Vec<_>>().join(" "))
        .filter(|para| !para.is_empty())
        .collect::<Vec<_>>()
        .join("\n\n")
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_feature_opens_a_page_and_rights_have_texts() {
        use crate::i18n::{t, Lang};
        for f in super::FEATURES {
            assert!(
                super::feature_target(f.0).is_some(),
                "{} still says soon",
                f.0
            );
        }
        let keys = super::CAPS.iter().map(|k| format!("rights.cap.{k}"));
        for key in keys.chain(
            [
                "rights.rule.installLinux",
                "rights.rule.installWindows",
                "rights.normal",
                "rights.elevated",
            ]
            .map(String::from),
        ) {
            for lang in Lang::ALL {
                assert_ne!(t(lang, &key), key, "{lang:?} misses {key}");
            }
        }
        assert_ne!(
            t(Lang::De, "rights.cap.search"),
            t(Lang::En, "rights.cap.search")
        );
    }

    #[test]
    fn download_size_uses_the_local_decimal_mark() {
        use crate::i18n::Lang;
        assert_eq!(super::download_size(523, Lang::De), "523 MB");
        assert_eq!(super::download_size(1400, Lang::En), "1.4 GB");
        assert_eq!(super::download_size(2500, Lang::De), "2,5 GB");
        assert_eq!(super::download_size(2500, Lang::Fr), "2,5 GB");
    }

    use super::reflow;

    #[test]
    fn reflow_keeps_paragraphs_only() {
        assert_eq!(reflow("a b\nc\n\n d  e "), "a b c\n\nd e");
    }
}
