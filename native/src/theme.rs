//! Appmenu themes, 1:1 from the CSS variables of the web frontend
//! (src/style.css, src/themes.css, src/glass-ui.css, src/settings.css).
use iced::border::Radius;
use iced::widget::{button, container, scrollable, svg, text_input};
use iced::{gradient, Background, Border, Color, Degrees, Shadow, Theme, Vector};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Surface {
    Glass,
    Black,
    Midnight,
    FrostedBlue,
}

impl Surface {
    pub const ALL: [Surface; 4] = [
        Surface::Glass,
        Surface::Black,
        Surface::Midnight,
        Surface::FrostedBlue,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Surface::Glass => "glass",
            Surface::Black => "black",
            Surface::Midnight => "midnight",
            Surface::FrostedBlue => "frosted-blue",
        }
    }

    pub fn from_key(key: &str) -> Self {
        match key {
            "black" => Surface::Black,
            "midnight" => Surface::Midnight,
            "frosted-blue" | "frostly" => Surface::FrostedBlue,
            _ => Surface::Glass,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Appearance {
    System,
    Light,
    Dark,
}

impl Appearance {
    pub fn key(self) -> &'static str {
        match self {
            Appearance::System => "system",
            Appearance::Light => "light",
            Appearance::Dark => "dark",
        }
    }

    pub fn from_key(key: &str) -> Self {
        match key {
            "light" => Appearance::Light,
            "dark" => Appearance::Dark,
            _ => Appearance::System,
        }
    }
}

/// Accent colours from themes.js: (key, accent, accent text on dark).
pub const ACCENTS: [(&str, &str, &str); 6] = [
    ("glas", "#0078d4", "#60cdff"),
    ("tuerkis", "#16b8a6", "#4fd8c8"),
    ("violett", "#7c5cff", "#b5a3ff"),
    ("gruen", "#2f9e44", "#7be08f"),
    ("orange", "#e95420", "#ff9a6c"),
    ("rosa", "#cf3676", "#ff9dc8"),
];

pub fn hex(s: &str) -> Color {
    let s = s.trim_start_matches('#');
    let v = |i: usize| u8::from_str_radix(s.get(i..i + 2).unwrap_or("ff"), 16).unwrap_or(255);
    let a = if s.len() >= 8 { v(6) } else { 255 };
    Color::from_rgba8(v(0), v(2), v(4), a as f32 / 255.0)
}

fn mix(a: Color, b: Color, t: f32) -> Color {
    Color {
        r: a.r + (b.r - a.r) * t,
        g: a.g + (b.g - a.g) * t,
        b: a.b + (b.b - a.b) * t,
        a: a.a + (b.a - a.a) * t,
    }
}

fn alpha(c: Color, a: f32) -> Color {
    Color { a: c.a * a, ..c }
}

/// The resolved CSS variables of one theme.
#[derive(Debug, Clone, Copy)]
pub struct Pal {
    pub bg: Color,
    pub win: Color,
    pub panel: Color,
    pub tile: Color,
    pub text: Color,
    pub mute: Color,
    pub line: Color,
    pub sel: Color,
    pub accent: Color,
    pub at: Color,
    pub asoft: Color,
    pub aline: Color,
    pub glow: Color,
    pub glow2: Color,
    pub glass: bool,
    pub light: bool,
    pub radius: f32,
    /// Corner radii from the Layout tab: window, cards, buttons, inputs.
    pub wr: f32,
    pub cr: f32,
    pub br: f32,
    pub ir: f32,
    /// See-through window: a KWin effect blurs the desktop behind it (#241).
    pub clear: bool,
}

impl Pal {
    pub fn new(surface: Surface, light: bool, accent_key: &str) -> Self {
        let (_, acc, at_dark) = ACCENTS
            .iter()
            .copied()
            .find(|a| a.0 == accent_key)
            .unwrap_or(ACCENTS[0]);
        let accent = hex(acc);
        let at = if light { accent } else { hex(at_dark) };
        // [bg, win, panel, tile, text, mute, line, sel]
        let v: [&str; 8] = match (surface, light) {
            (Surface::Glass, false) => [
                "#243744",
                "#263c4aee",
                "#ffffff12",
                "#ffffff0a",
                "#f1f7fb",
                "#c3d1dc",
                "#ffffff30",
                "#ffffff18",
            ],
            (Surface::Glass, true) => [
                "#cfe0ea",
                "#f4f8fbe6",
                "#ffffffb8",
                "#00000006",
                "#18202b",
                "#4f5e6e",
                "#0000001f",
                "#0000000f",
            ],
            (Surface::Black, false) => [
                "#000000",
                "#000000",
                "#101010",
                "#ffffff0d",
                "#ffffff",
                "#c7c7c7",
                "#ffffff52",
                "#ffffff20",
            ],
            (Surface::Black, true) => [
                "#ffffff",
                "#ffffff",
                "#f6f6f6",
                "#00000008",
                "#000000",
                "#454545",
                "#00000052",
                "#00000012",
            ],
            (Surface::Midnight, false) => [
                "#05070c",
                "#0b0e14f0",
                "#12161f",
                "#ffffff08",
                "#eef2f8",
                "#9aa7ba",
                "#ffffff1f",
                "#ffffff12",
            ],
            (Surface::Midnight, true) => [
                "#dfe4ec",
                "#f7f9fcf0",
                "#ffffff",
                "#00000006",
                "#141a24",
                "#5a6678",
                "#00000022",
                "#0000000d",
            ],
            (Surface::FrostedBlue, false) => [
                "#0c1a2b",
                "#152a3fe6",
                "#c9ecff13",
                "#ffffff0d",
                "#f2f9ff",
                "#b9d3e4",
                "#cfeaff2e",
                "#d9f2ff1f",
            ],
            (Surface::FrostedBlue, true) => [
                "#dcecf8",
                "#eef8ffe0",
                "#ffffffa8",
                "#173a5010",
                "#12293a",
                "#4d7286",
                "#2364872b",
                "#1c719318",
            ],
        };
        let c = |i: usize| hex(v[i]);
        let glass = surface != Surface::Black;
        let (glow, glow2) = match surface {
            Surface::Black => (Color::TRANSPARENT, Color::TRANSPARENT),
            Surface::Midnight => (alpha(accent, 0.14), Color::TRANSPARENT),
            _ => (hex("#56c9ef88"), hex("#2689c477")),
        };
        Pal {
            bg: c(0),
            win: c(1),
            panel: c(2),
            tile: c(3),
            text: c(4),
            mute: c(5),
            line: c(6),
            sel: c(7),
            accent,
            at,
            asoft: alpha(accent, if light { 0.16 } else { 0.22 }),
            aline: alpha(accent, 0.55),
            glow,
            glow2,
            glass,
            light,
            radius: 14.0,
            wr: 20.0,
            cr: 14.0,
            br: 10.0,
            ir: 12.0,
            clear: false,
        }
    }

    /// Own accent colour (accent "custom"); the text accent on dark themes is a
    /// lighter mix, as the web app derives it.
    pub fn with_accent(mut self, accent: Color) -> Self {
        self.accent = accent;
        self.at = if self.light {
            accent
        } else {
            mix(accent, Color::WHITE, 0.4)
        };
        self.asoft = alpha(accent, if self.light { 0.16 } else { 0.22 });
        self.aline = alpha(accent, 0.55);
        if self.glass && self.glow.a > 0.0 && self.glow2.a == 0.0 {
            self.glow = alpha(accent, 0.14);
        }
        self
    }

    /// Corners and window opacity from the Layout / Design tabs.
    pub fn shaped(mut self, look: &crate::config::Look) -> Self {
        let r = |k: &str| {
            if look.rounded {
                look.get(k) as f32
            } else {
                0.0
            }
        };
        self.wr = r("wr");
        self.cr = r("cr");
        self.br = r("br");
        self.ir = r("ir");
        self.radius = self.cr;
        // .win{background:color-mix(in srgb,var(--win) var(--ed-opacity),transparent)}
        self.win.a *= look.get("opacity") as f32 / 100.0;
        self
    }

    /// See-through window for KDE glass: no painted backdrop, the window
    /// colour keeps its opacity, and the corners follow the KWin effect.
    pub fn see_through(mut self, radius: f32) -> Self {
        if self.glass {
            self.clear = true;
            if radius > 0.0 {
                self.wr = radius;
            }
        }
        self
    }

    /// Radius of a pill (chips, tags): round unless corners are switched off.
    fn pill(&self) -> f32 {
        if self.br > 0.0 || self.cr > 0.0 {
            999.0
        } else {
            0.0
        }
    }

    /// Same palette with every colour faded; used for the page transition.
    pub fn faded(mut self, t: f32) -> Self {
        let t = t.clamp(0.0, 1.0);
        for c in [
            &mut self.panel,
            &mut self.tile,
            &mut self.text,
            &mut self.mute,
            &mut self.line,
            &mut self.sel,
            &mut self.accent,
            &mut self.at,
            &mut self.asoft,
            &mut self.aline,
        ] {
            *c = alpha(*c, t);
        }
        self
    }

    pub fn iced_theme(&self) -> Theme {
        Theme::custom(
            "Appmenu",
            iced::theme::Palette {
                background: self.bg,
                text: self.text,
                primary: self.accent,
                success: hex("#6ee7a0"),
                warning: hex("#f6c453"),
                danger: hex("#ff8a7a"),
            },
        )
    }

    fn opaque_win(&self) -> Color {
        mix(self.bg, Color { a: 1.0, ..self.win }, self.win.a)
    }
}

fn border(color: Color, width: f32, radius: f32) -> Border {
    Border {
        color,
        width,
        radius: Radius::from(radius),
    }
}

// ---- containers -------------------------------------------------------------

/// Page background: radial accent glows approximated by linear gradients.
pub fn backdrop(p: Pal) -> impl Fn(&Theme) -> container::Style {
    move |_| {
        let bg = if p.clear {
            Background::Color(Color::TRANSPARENT)
        } else if p.glass {
            Background::Gradient(
                gradient::Linear::new(Degrees(200.0))
                    .add_stop(0.0, mix(p.bg, Color { a: 1.0, ..p.glow2 }, p.glow2.a * 0.8))
                    .add_stop(0.55, p.bg)
                    .add_stop(1.0, mix(p.bg, Color { a: 1.0, ..p.glow }, p.glow.a * 0.8))
                    .into(),
            )
        } else {
            Background::Color(p.bg)
        };
        container::Style {
            background: Some(bg),
            text_color: Some(p.text),
            ..Default::default()
        }
    }
}

pub fn window(p: Pal) -> impl Fn(&Theme) -> container::Style {
    move |_| {
        // See-through: the window colour itself, with the chosen opacity.
        let base = if p.clear { p.win } else { p.opaque_win() };
        let bg = if p.glass {
            Background::Gradient(
                gradient::Linear::new(Degrees(140.0))
                    .add_stop(
                        0.0,
                        mix(base, Color::WHITE, if p.light { 0.35 } else { 0.06 }),
                    )
                    .add_stop(0.6, base)
                    .add_stop(1.0, base)
                    .into(),
            )
        } else {
            Background::Color(base)
        };
        container::Style {
            background: Some(bg),
            text_color: Some(p.text),
            border: border(p.line, 1.0, p.wr),
            // A see-through window would show its own shadow through itself.
            shadow: if p.clear {
                Shadow::default()
            } else {
                Shadow {
                    color: hex("#00000088"),
                    offset: Vector::new(0.0, 30.0),
                    blur_radius: 80.0,
                }
            },
            snap: true,
        }
    }
}

pub fn divider(p: Pal) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(p.line)),
        ..Default::default()
    }
}

pub fn card(p: Pal, selected: bool) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(if selected { p.asoft } else { p.tile })),
        border: border(if selected { p.aline } else { p.line }, 1.0, p.cr + 2.0),
        text_color: Some(p.text),
        ..Default::default()
    }
}

#[allow(dead_code)]
pub fn panel(p: Pal) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(p.panel)),
        border: border(p.line, 1.0, p.radius),
        text_color: Some(p.text),
        ..Default::default()
    }
}

pub fn icon_box(p: Pal, radius: f32) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(if p.light {
            Color::WHITE
        } else {
            p.panel
        })),
        border: border(Color::TRANSPARENT, 0.0, radius),
        ..Default::default()
    }
}

/// Info / warning / ok / bad boxes (.info .warn .ok .bad).
pub fn note(p: Pal, kind: &'static str) -> impl Fn(&Theme) -> container::Style {
    move |_| {
        let (line, fill) = match kind {
            "warn" => (hex("#f6c45355"), hex("#f6c4531a")),
            "ok" => (hex("#6ee7a044"), hex("#6ee7a014")),
            "bad" => (hex("#ff8a7a55"), hex("#ff8a7a18")),
            _ => (p.aline, p.asoft),
        };
        container::Style {
            background: Some(Background::Color(fill)),
            border: border(line, 1.0, (p.cr - 2.0).max(0.0)),
            text_color: Some(p.text),
            ..Default::default()
        }
    }
}

pub fn tag(p: Pal, kind: &'static str) -> impl Fn(&Theme) -> container::Style {
    move |_| {
        let (fg, line) = match kind {
            "ok" => (p.at, p.aline),
            "warn" => (hex("#e0a43a"), hex("#e0a43a66")),
            "repo" => (hex("#7cb7ff"), hex("#7cb7ff44")),
            "aur" => (hex("#f6c453"), hex("#f6c45344")),
            _ => (p.mute, p.line),
        };
        container::Style {
            text_color: Some(fg),
            border: border(line, 1.0, p.pill()),
            ..Default::default()
        }
    }
}

pub fn toast(p: Pal, t: f32) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(alpha(
            Color {
                a: 1.0,
                ..mix(p.opaque_win(), p.panel, 0.5)
            },
            t,
        ))),
        border: border(alpha(p.aline, t), 1.0, (p.cr - 2.0).max(0.0)),
        text_color: Some(alpha(p.text, t)),
        shadow: Shadow {
            color: alpha(hex("#00000055"), t),
            offset: Vector::new(0.0, 8.0),
            blur_radius: 24.0,
        },
        snap: true,
    }
}

/// Floating labelled dock: calm, half-transparent bar with a thin border.
pub fn dock(p: Pal) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(alpha(p.opaque_win(), 0.82))),
        border: border(p.line, 1.0, p.wr),
        text_color: Some(p.text),
        shadow: Shadow {
            color: hex("#00000040"),
            offset: Vector::new(0.0, 6.0),
            blur_radius: 22.0,
        },
        snap: true,
    }
}

/// Dock entry: a quiet accent surface when active, no zoom on hover; an accent
/// ring when selected with the keyboard.
pub fn dock_item(
    p: Pal,
    on: bool,
    focused: bool,
) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| {
        let hover = matches!(status, button::Status::Hovered | button::Status::Pressed);
        let bg = if on {
            p.asoft
        } else if hover {
            p.tile
        } else {
            Color::TRANSPARENT
        };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color: p.text,
            border: if focused {
                border(p.accent, 2.0, p.cr)
            } else {
                border(if on { p.aline } else { Color::TRANSPARENT }, 1.0, p.cr)
            },
            ..Default::default()
        }
    }
}

pub fn scrim(t: f32) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(hex("#00000099").scale_alpha(t))),
        ..Default::default()
    }
}

pub fn modal_box(p: Pal) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(Color {
            a: 1.0,
            ..mix(p.opaque_win(), p.panel, 0.35)
        })),
        border: border(p.line, 1.0, p.cr + 4.0),
        text_color: Some(p.text),
        shadow: Shadow {
            color: hex("#00000066"),
            offset: Vector::new(0.0, 20.0),
            blur_radius: 60.0,
        },
        snap: true,
    }
}

pub fn code_box(p: Pal) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(hex("#00000077"))),
        border: border(p.line, 1.0, (p.cr - 2.0).max(0.0)),
        text_color: Some(hex("#d6e2f0")),
        ..Default::default()
    }
}

pub fn dot(c: Color) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(c)),
        border: border(Color::TRANSPARENT, 0.0, 5.0),
        ..Default::default()
    }
}

// ---- buttons ----------------------------------------------------------------

/// Sidebar entry (.nv / .nv.on) with an animated highlight strength.
pub fn nav(p: Pal, on: f32) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| {
        let hover = matches!(status, button::Status::Hovered | button::Status::Pressed);
        let base = if hover {
            mix(p.tile, p.sel, on)
        } else {
            alpha(p.sel, on)
        };
        let fill = if hover && on < 0.01 { p.tile } else { base };
        button::Style {
            background: Some(Background::Color(fill)),
            text_color: p.text,
            border: border(Color::TRANSPARENT, 0.0, p.br + 2.0),
            ..Default::default()
        }
    }
}

/// Icon button in the header (.ib).
pub fn icon_button(p: Pal) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| {
        let hover = matches!(status, button::Status::Hovered | button::Status::Pressed);
        button::Style {
            background: hover.then_some(Background::Color(p.sel)),
            text_color: if hover { p.text } else { p.mute },
            border: border(Color::TRANSPARENT, 0.0, p.br),
            ..Default::default()
        }
    }
}

/// Filter chip (.ls-chip / .ls-chip.on).
pub fn chip(p: Pal, on: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| {
        let hover = matches!(status, button::Status::Hovered | button::Status::Pressed);
        button::Style {
            background: Some(Background::Color(if on { p.asoft } else { p.tile })),
            text_color: p.text,
            border: border(if on || hover { p.aline } else { p.line }, 1.0, p.pill()),
            ..Default::default()
        }
    }
}

/// Primary button (.btn).
pub fn primary(p: Pal) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| {
        let c = match status {
            button::Status::Hovered => mix(p.accent, Color::WHITE, 0.1),
            button::Status::Pressed => mix(p.accent, Color::BLACK, 0.1),
            button::Status::Disabled => alpha(p.accent, 0.35),
            button::Status::Active => p.accent,
        };
        button::Style {
            background: Some(Background::Color(c)),
            text_color: if status == button::Status::Disabled {
                alpha(Color::WHITE, 0.6)
            } else {
                Color::WHITE
            },
            border: border(Color::TRANSPARENT, 0.0, p.br + 1.0),
            ..Default::default()
        }
    }
}

/// Secondary button (.btn.g2).
pub fn secondary(p: Pal) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| {
        let hover = matches!(status, button::Status::Hovered | button::Status::Pressed);
        button::Style {
            background: Some(Background::Color(p.panel)),
            text_color: if status == button::Status::Disabled {
                p.mute
            } else {
                p.text
            },
            border: border(if hover { p.aline } else { p.line }, 1.0, p.br + 1.0),
            ..Default::default()
        }
    }
}

/// Clickable app card (.ls-card).
pub fn card_button(p: Pal, selected: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| {
        let hover = matches!(status, button::Status::Hovered | button::Status::Pressed);
        button::Style {
            background: Some(Background::Color(if selected { p.asoft } else { p.tile })),
            text_color: p.text,
            border: border(
                if selected || hover { p.aline } else { p.line },
                1.0,
                p.cr + 2.0,
            ),
            shadow: if hover && !selected {
                Shadow {
                    color: hex("#0000002a"),
                    offset: Vector::new(0.0, 6.0),
                    blur_radius: 18.0,
                }
            } else {
                Shadow::default()
            },
            snap: true,
        }
    }
}

/// Round download / launch button (.ls-dl).
pub fn round(p: Pal) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| {
        let hover = matches!(status, button::Status::Hovered | button::Status::Pressed);
        button::Style {
            background: Some(Background::Color(if hover { p.accent } else { p.panel })),
            text_color: if hover { Color::WHITE } else { p.at },
            border: border(if hover { Color::TRANSPARENT } else { p.line }, 1.0, 19.0),
            ..Default::default()
        }
    }
}

/// Plain text link (h2 a, .ls-back).
pub fn link(p: Pal) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| {
        let hover = matches!(status, button::Status::Hovered | button::Status::Pressed);
        button::Style {
            background: None,
            text_color: if hover { p.at } else { p.mute },
            ..Default::default()
        }
    }
}

/// Theme preview card in the settings.
pub fn theme_card(p: Pal, selected: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| {
        let hover = matches!(status, button::Status::Hovered | button::Status::Pressed);
        button::Style {
            background: Some(Background::Color(if selected { p.asoft } else { p.panel })),
            text_color: p.text,
            border: border(
                if selected {
                    p.accent
                } else if hover {
                    p.aline
                } else {
                    p.line
                },
                if selected { 2.0 } else { 1.0 },
                p.cr + 2.0,
            ),
            ..Default::default()
        }
    }
}

pub fn swatch(
    c: Color,
    selected: bool,
    ring: Color,
) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, _| button::Style {
        background: Some(Background::Color(c)),
        text_color: Color::WHITE,
        border: border(if selected { ring } else { Color::TRANSPARENT }, 3.0, 999.0),
        ..Default::default()
    }
}

// ---- inputs, scrolling, icons -------------------------------------------------

pub fn search(p: Pal) -> impl Fn(&Theme, text_input::Status) -> text_input::Style {
    move |_, status| {
        let focus = matches!(status, text_input::Status::Focused { .. });
        text_input::Style {
            background: Background::Color(Color::TRANSPARENT),
            border: border(Color::TRANSPARENT, 0.0, 0.0),
            icon: p.mute,
            placeholder: p.mute,
            value: p.text,
            selection: if focus { p.aline } else { p.asoft },
        }
    }
}

pub fn search_box(p: Pal, focused: bool) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(if p.light {
            Color::WHITE
        } else {
            p.panel
        })),
        border: border(if focused { p.aline } else { p.line }, 1.0, p.ir + 2.0),
        shadow: if focused {
            Shadow {
                color: p.asoft,
                offset: Vector::ZERO,
                blur_radius: 8.0,
            }
        } else {
            Shadow::default()
        },
        text_color: Some(p.mute),
        snap: true,
    }
}

pub fn scroll(p: Pal) -> impl Fn(&Theme, scrollable::Status) -> scrollable::Style {
    move |theme, status| {
        let mut s = scrollable::default(theme, status);
        let rail = scrollable::Rail {
            background: None,
            border: border(Color::TRANSPARENT, 0.0, 4.0),
            scroller: scrollable::Scroller {
                background: Background::Color(p.line),
                border: border(Color::TRANSPARENT, 0.0, 4.0),
            },
        };
        s.vertical_rail = rail;
        s.horizontal_rail = rail;
        s
    }
}

pub fn tint(c: Color) -> impl Fn(&Theme, svg::Status) -> svg::Style {
    move |_, _| svg::Style { color: Some(c) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_parses_alpha() {
        let c = hex("#ffffff80");
        assert!((c.a - 128.0 / 255.0).abs() < 1e-3);
        assert_eq!(hex("#000000").a, 1.0);
    }

    #[test]
    fn every_theme_has_readable_text() {
        for s in Surface::ALL {
            for light in [false, true] {
                let p = Pal::new(s, light, "glas");
                let lum = |c: Color| 0.2126 * c.r + 0.7152 * c.g + 0.0722 * c.b;
                assert!(
                    (lum(p.text) - lum(p.opaque_win())).abs() > 0.5,
                    "{s:?} light={light}"
                );
            }
        }
    }

    #[test]
    fn surface_keys_round_trip() {
        for s in Surface::ALL {
            assert_eq!(Surface::from_key(s.key()), s);
        }
        assert_eq!(Surface::from_key("frostly"), Surface::FrostedBlue);
    }
}
