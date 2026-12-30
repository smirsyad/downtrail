use super::anim::lerp_color;
use crate::model::ThemeId;
use egui::epaint::Shadow;
use egui::{Color32, Context, CornerRadius, Stroke, Visuals};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Palette {
    pub bg: Color32,
    pub sidebar: Color32,
    pub surface: Color32,
    pub surface2: Color32,
    pub input: Color32,
    pub border: Color32,
    pub text: Color32,
    pub text_dim: Color32,
    pub text_faint: Color32,
    /// The accent where it is a line, stripe or dot: moved just far enough from the accent to
    /// show at 3:1 on every surface and row.
    pub accent: Color32,
    /// The accent as picked; the shades above and the fills are made from it.
    pub accent_base: Color32,
    /// The accent where it is text (links, the Downloading pill, search matches): moved just
    /// far enough from the accent to read at 4.5:1 on every surface and row.
    pub accent_text: Color32,
    /// The accent behind `on_accent` text (primary buttons, the selected segment): deepened
    /// just enough for that text to read at 4.5:1, hovered or not.
    pub accent_fill: Color32,
    pub accent_soft: Color32,
    pub on_accent: Color32,
    pub success: Color32,
    pub warning: Color32,
    pub danger: Color32,
    /// Status colours for bars and other shapes (not text): only 3:1 against the track and
    /// surfaces, so they stay bright where the text versions have to be deeper.
    pub success_bar: Color32,
    pub warning_bar: Color32,
    pub danger_bar: Color32,
    pub row_hover: Color32,
    pub row_sel: Color32,
    pub track: Color32,
    pub shadow: Color32,
}

/// (translation key, colour). Settings store the index, so new ones go at the end. The first is
/// the default: a quiet line blue, the colour of a wayfinding sign that has weathered a little.
pub const ACCENTS: [(&str, Color32); 7] = [
    ("accent.byterush", Color32::from_rgb(47, 101, 144)),
    ("accent.violet", Color32::from_rgb(139, 92, 246)),
    ("accent.emerald", Color32::from_rgb(16, 185, 129)),
    ("accent.sunset", Color32::from_rgb(249, 115, 22)),
    ("accent.rose", Color32::from_rgb(236, 72, 153)),
    ("accent.cyan", Color32::from_rgb(6, 182, 212)),
    ("accent.indigo", Color32::from_rgb(98, 112, 255)),
];

/// The line colour of a queue, as routes have on a transit map: the main queue is the accent
/// line, the others take muted colours by id (always shown with the queue's name).
/// The station-sign band behind dialog headers and the app's name: dark in every theme.
pub const SIGN_BAND: Color32 = Color32::from_rgb(18, 22, 29);

/// The palette for what is written on the sign band, whatever the theme.
pub fn on_sign(pal: &Palette) -> Palette {
    let mut sign = *pal;
    sign.sidebar = SIGN_BAND;
    sign.text = Color32::WHITE;
    sign.text_dim = Color32::from_rgb(170, 178, 191);
    sign.danger = Color32::from_rgb(230, 130, 121);
    let light = |c: u8| (f32::from(c) + (255.0 - f32::from(c)) * 0.5) as u8;
    sign.accent_text = Color32::from_rgb(light(pal.accent.r()), light(pal.accent.g()), light(pal.accent.b()));
    // The band is dark in light themes too, where the line shade was deepened.
    sign.accent = ensure_contrast(pal.accent_base, &[SIGN_BAND], 3.0, true);
    sign
}

pub fn queue_color(pal: &Palette, id: u64) -> Color32 {
    if id == crate::model::MAIN_QUEUE {
        return pal.accent_text;
    }
    let lines: [u32; 5] = if pal.is_dark() {
        [0x5FAAA0, 0xC9A05A, 0xA587BE, 0xC8826E, 0x8CAA64]
    } else {
        [0x2A7A70, 0x8A621E, 0x71528C, 0x9B4D39, 0x54702D]
    };
    rgb(lines[(id % lines.len() as u64) as usize])
}

/// Text colour for content on an accent fill: white, or near-black on light accents (a
/// Windows accent can be any colour), whichever has the higher WCAG contrast.
pub fn on_color(fill: Color32) -> Color32 {
    let lin = |c: u8| {
        let c = c as f32 / 255.0;
        if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
    };
    let l = 0.2126 * lin(fill.r()) + 0.7152 * lin(fill.g()) + 0.0722 * lin(fill.b());
    let dark = Color32::from_rgb(24, 24, 27);
    // Contrast with white is 1.05 / (l + 0.05); with the dark text, (l + 0.05) / ~0.059.
    if 1.05 / (l + 0.05) >= (l + 0.05) / 0.059 { Color32::WHITE } else { dark }
}

/// Text colour on accent fills for a `Settings::accent` value. The Windows accent can be any
/// colour, so it gets whichever contrasts more. The built-in accents keep white text unless
/// white falls below 3:1 (emerald, sunset, cyan), where dark text reads much better.
pub fn on_accent_for(index: usize, accent: Color32) -> Color32 {
    if index == ACCENT_SYSTEM || white_contrast(accent) < 3.0 {
        on_color(accent)
    } else {
        Color32::WHITE
    }
}

fn luminance(c: Color32) -> f32 {
    let lin = |c: u8| {
        let c = c as f32 / 255.0;
        if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
    };
    0.2126 * lin(c.r()) + 0.7152 * lin(c.g()) + 0.0722 * lin(c.b())
}

/// WCAG contrast ratio of two colours (1..21).
pub fn contrast(a: Color32, b: Color32) -> f32 {
    let (la, lb) = (luminance(a), luminance(b));
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

/// `c`, moved towards white (dark themes) or black (light themes) just enough to reach
/// `target` contrast against every one of `bgs`. Colours that already pass are unchanged.
fn ensure_contrast(c: Color32, bgs: &[Color32], target: f32, dark: bool) -> Color32 {
    let toward = if dark { Color32::WHITE } else { Color32::BLACK };
    for i in 0..=50 {
        let x = lerp_color(c, toward, i as f32 / 50.0);
        if bgs.iter().all(|b| contrast(x, *b) >= target) {
            return x;
        }
    }
    toward
}

fn white_contrast(c: Color32) -> f32 {
    1.05 / (luminance(c) + 0.05)
}

/// `Settings::accent` value that follows the Windows accent colour.
pub const ACCENT_SYSTEM: usize = 99;

/// Whether a theme is dark (`System` resolved with the OS setting).
pub fn is_dark(id: ThemeId, system_dark: bool) -> bool {
    let id = match id {
        ThemeId::System if system_dark => ThemeId::Graphite,
        ThemeId::System => ThemeId::Daylight,
        other => other,
    };
    base(id).dark
}

/// The accent colour for a `Settings::accent` value. The Windows accent uses the shade WinUI
/// apps use: a lighter one on dark themes, a darker one on light themes.
pub fn accent_color(index: usize, dark: bool) -> Color32 {
    if index == ACCENT_SYSTEM {
        if let Some(p) = crate::win32::accent_palette() {
            let c = if dark { p[1] } else { p[4] };
            return Color32::from_rgb(c[0], c[1], c[2]);
        }
        return ACCENTS[0].1;
    }
    ACCENTS[index % ACCENTS.len()].1
}

macro_rules! for_fields {
    ($m:ident) => {
        $m!(bg, sidebar, surface, surface2, input, border, text, text_dim, text_faint, accent,
            accent_base, accent_text, accent_fill, accent_soft, on_accent, success, warning, danger, success_bar,
            warning_bar, danger_bar, row_hover, row_sel, track, shadow)
    };
}

const fn rgb(hex: u32) -> Color32 {
    Color32::from_rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}

/// The neutral colours that make up a theme; the rest is derived.
struct Base {
    dark: bool,
    bg: u32,
    sidebar: u32,
    surface: u32,
    surface2: u32,
    input: u32,
    border: u32,
    text: u32,
    dim: u32,
    faint: u32,
    track: u32,
}

#[rustfmt::skip]
fn base(id: ThemeId) -> Base {
    let b = |dark, bg, sidebar, surface, surface2, input, border, text, dim, faint, track| Base {
        dark, bg, sidebar, surface, surface2, input, border, text, dim, faint, track,
    };
    match id {
        ThemeId::System | ThemeId::Graphite =>
            b(true, 0x14171C, 0x1A1E24, 0x1B1F26, 0x222730, 0x101318, 0x2D333D, 0xDEE2E8, 0x969DA9, 0x656D7A, 0x2A303A),
        ThemeId::Midnight =>
            b(true, 0x000000, 0x060709, 0x0B0C0F, 0x14161B, 0x000000, 0x1E2128, 0xECEEF3, 0x9AA0AD, 0x5D6370, 0x191C22),
        ThemeId::Abyss =>
            b(true, 0x0B1220, 0x0E1628, 0x111B30, 0x17233D, 0x08101D, 0x22314F, 0xE3E9F5, 0x8FA0BF, 0x5A6A8A, 0x1B2945),
        ThemeId::Ember =>
            b(true, 0x17120F, 0x1C1613, 0x221B17, 0x2C231E, 0x120E0C, 0x3A2F28, 0xF1E9E2, 0xB3A395, 0x7A6B5F, 0x33291F),
        ThemeId::Contrast =>
            b(true, 0x000000, 0x000000, 0x0A0A0A, 0x161616, 0x000000, 0x8A8A8A, 0xFFFFFF, 0xE6E6E6, 0xB8B8B8, 0x3A3A3A),
        ThemeId::Daylight =>
            b(false, 0xF3F4F5, 0xDEE2E7, 0xFCFCFC, 0xEFF1F3, 0xFCFCFC, 0xD7DBE0, 0x20262E, 0x59626E, 0x929AA4, 0xDFE3E7),
        ThemeId::Paper =>
            b(false, 0xF6F1E7, 0xEAE1CF, 0xFFFDF8, 0xF3ECDF, 0xFFFDF8, 0xE2D7C4, 0x2B2520, 0x6E6255, 0xA3968A, 0xE8DFCF),
        ThemeId::Frost =>
            b(false, 0xEEF3F8, 0xDCE7F3, 0xFBFDFF, 0xE9F0F7, 0xFFFFFF, 0xD3DEEA, 0x142033, 0x52627A, 0x8A9AB0, 0xDBE5F0),
    }
}

impl Palette {
    /// Builds the palette for a theme. `system_dark` decides what `System` means.
    pub fn for_theme(id: ThemeId, accent: Color32, system_dark: bool) -> Self {
        let id = match id {
            ThemeId::System if system_dark => ThemeId::Graphite,
            ThemeId::System => ThemeId::Daylight,
            other => other,
        };
        let b = base(id);
        let (bg, surface, text) = (rgb(b.bg), rgb(b.surface), rgb(b.text));
        let contrast = id == ThemeId::Contrast;
        let row_hover = lerp_color(bg, text, if contrast { 0.12 } else if b.dark { 0.05 } else { 0.04 });
        let row_sel = lerp_color(bg, accent, if contrast { 0.3 } else if b.dark { 0.16 } else { 0.13 });
        let accent_soft = lerp_color(surface, accent, if b.dark { 0.22 } else { 0.14 });
        // Text and status colours must stay readable on every surface and row they're drawn
        // on (secondary text 5.5:1, the rest 4.5:1, WCAG AA for small text), and in a status
        // pill, whose fill is a 15% tint of the text's own colour over the row.
        // Text fields too: their placeholders are faint text.
        let backs = [bg, rgb(b.sidebar), surface, rgb(b.surface2), rgb(b.input), row_hover, row_sel];
        let fit = |c: Color32, target: f32| {
            let mut x = ensure_contrast(c, &backs, target, b.dark);
            for _ in 0..4 {
                let mut all = backs.to_vec();
                all.extend([bg, row_hover, row_sel].map(|r| lerp_color(r, x, 0.15)));
                x = ensure_contrast(x, &all, 4.5, b.dark);
            }
            x
        };
        let accent_text = {
            let mut x = accent;
            for _ in 0..4 {
                let mut all = backs.to_vec();
                all.push(accent_soft);
                all.extend([bg, row_hover, row_sel].map(|r| lerp_color(r, x, 0.2)));
                x = ensure_contrast(x, &all, 4.5, b.dark);
            }
            x
        };
        let line = {
            let mut all = backs.to_vec();
            all.extend([rgb(b.track), accent_soft]);
            ensure_contrast(accent, &all, 3.0, b.dark)
        };
        // Route colours, muted: clear apart from each other without shouting.
        let (success, warning, danger) = if contrast {
            (rgb(0x22C55E), rgb(0xEAB308), rgb(0xEF4444))
        } else if b.dark {
            (rgb(0x5BA97C), rgb(0xCBA24C), rgb(0xD86C63))
        } else {
            (rgb(0x2E7D58), rgb(0x9A7418), rgb(0xB4453D))
        };
        let bar = |c: Color32| ensure_contrast(c, &[rgb(b.track), bg, surface, row_hover, row_sel], 3.0, b.dark);
        Self {
            bg,
            sidebar: rgb(b.sidebar),
            surface,
            surface2: rgb(b.surface2),
            input: rgb(b.input),
            border: rgb(b.border),
            text,
            text_dim: fit(rgb(b.dim), 5.5),
            text_faint: fit(rgb(b.faint), 4.5),
            accent: line,
            accent_base: accent,
            accent_text,
            accent_fill: accent,
            accent_soft,
            on_accent: Color32::WHITE,
            success: fit(success, 4.5),
            warning: fit(warning, 4.5),
            danger: fit(danger, 4.5),
            success_bar: bar(success),
            warning_bar: bar(warning),
            danger_bar: bar(danger),
            row_hover,
            row_sel,
            track: rgb(b.track),
            shadow: Color32::from_black_alpha(if b.dark { 140 } else { 45 }),
        }
        .with_on_accent(Color32::WHITE)
    }

    /// The palette of a Windows contrast theme: its own background, text, link and highlight
    /// colours in place of the app's theme and accent. See `win32::contrast_colors` for the order.
    pub fn from_contrast(colors: [[u8; 3]; 5]) -> Self {
        let [window, text, link, highlight, highlight_text] = colors.map(|[r, g, b]| Color32::from_rgb(r, g, b));
        let dark = luminance(text) > luminance(window);
        let row_hover = lerp_color(window, text, 0.12);
        let row_sel = lerp_color(window, highlight, 0.3);
        let track = lerp_color(window, text, 0.2);
        // Windows has no status colours: the usual hues, moved until they read on these.
        let status = |c: u32| {
            let mut x = ensure_contrast(rgb(c), &[window, row_hover, row_sel], 4.5, dark);
            for _ in 0..4 {
                let tinted = [window, row_hover, row_sel].map(|r| lerp_color(r, x, 0.15));
                x = ensure_contrast(x, &tinted, 4.5, dark);
            }
            x
        };
        let bar = |c: u32| ensure_contrast(rgb(c), &[track, window, row_hover, row_sel], 3.0, dark);
        let (success, warning, danger) = if dark { (0x22C55E, 0xEAB308, 0xEF4444) } else { (0x2E7D58, 0x9A7418, 0xB4453D) };
        Self {
            bg: window,
            sidebar: window,
            surface: window,
            surface2: window,
            input: window,
            border: text,
            text,
            text_dim: text,
            text_faint: text,
            accent: link,
            accent_base: highlight,
            accent_text: link,
            accent_fill: highlight,
            accent_soft: window,
            on_accent: highlight_text,
            success: status(success),
            warning: status(warning),
            danger: status(danger),
            success_bar: bar(success),
            warning_bar: bar(warning),
            danger_bar: bar(danger),
            row_hover,
            row_sel,
            track,
            shadow: Color32::TRANSPARENT,
        }
    }

    /// Sets the text colour on accent fills, and deepens (or, under dark text, lightens) the
    /// fill until that text reads at 4.5:1, including on hover.
    pub fn with_on_accent(mut self, on: Color32) -> Self {
        self.on_accent = on;
        self.accent_fill = fill_under(self.accent_base, on);
        self
    }

    /// A primary button's fill under the pointer: further from its text colour, so hovering
    /// never makes the label harder to read.
    pub fn accent_fill_hover(&self) -> Color32 {
        fill_hover(self.accent_fill, self.on_accent)
    }
}

/// `fill` deepened (under light text) or lightened (under dark text) just enough for `text`
/// on it to read at 4.5:1.
pub fn fill_under(fill: Color32, text: Color32) -> Color32 {
    let toward = if luminance(text) > 0.5 { Color32::BLACK } else { Color32::WHITE };
    (0..=50)
        .map(|i| lerp_color(fill, toward, i as f32 / 50.0))
        .find(|f| contrast(text, *f) >= 4.5)
        .unwrap_or(toward)
}

/// A filled button under the pointer: moved away from its text colour, never towards it.
pub fn fill_hover(fill: Color32, text: Color32) -> Color32 {
    let toward = if luminance(text) > 0.5 { Color32::BLACK } else { Color32::WHITE };
    lerp_color(fill, toward, 0.12)
}

impl Palette {

    /// A resting line: the rails beside headings and under controls. Between the track and
    /// faint text, so it shows on a dark theme without competing with words.
    pub fn rail(&self) -> Color32 {
        lerp_color(self.track, self.text_faint, 0.45)
    }

    pub fn is_dark(&self) -> bool {
        let [r, g, b, _] = self.bg.to_array();
        (r as u32 * 299 + g as u32 * 587 + b as u32 * 114) / 1000 < 128
    }

    pub fn lerp(a: &Self, b: &Self, t: f32) -> Self {
        macro_rules! go {
            ($($f:ident),*) => { Palette { $($f: lerp_color(a.$f, b.$f, t)),* } };
        }
        for_fields!(go)
    }

}

/// Seconds a theme or accent change takes at normal animation speed.
pub const THEME_FADE: f32 = 0.5;

/// A change of colours in progress. Timed, so it ends where the curve ends at any frame rate:
/// easing a fraction of the remaining distance each frame stalls on 8-bit colours while there
/// are still steps to go, and finishing from there showed as a snap.
#[derive(Clone, Copy)]
pub struct ThemeFade {
    from: Palette,
    to: Palette,
    p: f32,
}

impl ThemeFade {
    pub fn new(from: Palette, to: Palette) -> Self {
        Self { from, to, p: 0.0 }
    }

    pub fn target(&self) -> Palette {
        self.to
    }

    /// Advances by `step` (a fraction of the fade) and returns the colours to show.
    pub fn advance(&mut self, step: f32) -> Palette {
        self.p = (self.p + step).min(1.0);
        if self.done() {
            self.to
        } else {
            Palette::lerp(&self.from, &self.to, crate::ui::anim::ease_out_cubic(self.p))
        }
    }

    pub fn done(&self) -> bool {
        self.p >= 1.0
    }
}

pub fn apply(ctx: &Context, p: &Palette) {
    let dark = p.is_dark();
    let mut v = if dark { Visuals::dark() } else { Visuals::light() };
    v.override_text_color = Some(p.text);
    v.panel_fill = p.bg;
    v.window_fill = p.surface;
    v.extreme_bg_color = p.input;
    v.faint_bg_color = p.surface2;
    v.code_bg_color = p.surface2;
    v.window_stroke = Stroke::new(2.0f32, p.border);
    v.window_corner_radius = CornerRadius::same(6);
    v.menu_corner_radius = CornerRadius::same(super::widgets::RADIUS as u8);
    v.window_shadow = Shadow { offset: [0, 10], blur: 28, spread: 0, color: p.shadow };
    v.popup_shadow = Shadow { offset: [0, 6], blur: 18, spread: 0, color: p.shadow };
    v.selection.bg_fill = lerp_color(p.input, p.accent, 0.45);
    v.selection.stroke = Stroke::new(1.0f32, p.text);
    v.hyperlink_color = p.accent;
    // Menu items that delete, and egui's own error text: the theme's red, not egui's.
    v.error_fg_color = p.danger;
    v.warn_fg_color = p.warning;
    v.text_cursor.stroke = Stroke::new(2.0f32, p.accent);

    let r = CornerRadius::same(super::widgets::RADIUS as u8);
    let w = &mut v.widgets;
    w.noninteractive.bg_fill = p.surface;
    w.noninteractive.weak_bg_fill = p.surface;
    w.noninteractive.bg_stroke = Stroke::new(1.0f32, p.border);
    w.noninteractive.fg_stroke = Stroke::new(1.0f32, p.text_dim);
    w.noninteractive.corner_radius = r;

    w.inactive.bg_fill = p.surface2;
    w.inactive.weak_bg_fill = p.surface2;
    w.inactive.bg_stroke = Stroke::new(2.0f32, p.border);
    w.inactive.fg_stroke = Stroke::new(1.0f32, p.text);
    w.inactive.corner_radius = r;

    w.hovered.bg_fill = lerp_color(p.surface2, p.accent, 0.2);
    w.hovered.weak_bg_fill = lerp_color(p.surface2, p.accent, 0.14);
    w.hovered.bg_stroke = Stroke::new(2.0f32, lerp_color(p.border, p.accent, 0.6));
    w.hovered.fg_stroke = Stroke::new(1.5f32, p.text);
    w.hovered.corner_radius = r;

    w.active.bg_fill = lerp_color(p.surface2, p.accent, 0.35);
    w.active.weak_bg_fill = lerp_color(p.surface2, p.accent, 0.25);
    w.active.bg_stroke = Stroke::new(2.0f32, p.accent);
    w.active.fg_stroke = Stroke::new(2.0f32, p.text);
    w.active.corner_radius = r;

    w.open = w.hovered;
    ctx.set_visuals(v);
}

#[cfg(test)]
mod contrast_tests {
    use super::*;

    #[test]
    fn every_theme_is_readable() {
        let themes = [
            ThemeId::Graphite, ThemeId::Midnight, ThemeId::Abyss, ThemeId::Ember, ThemeId::Contrast,
            ThemeId::Daylight, ThemeId::Paper, ThemeId::Frost,
        ];
        for id in themes {
            let p = Palette::for_theme(id, ACCENTS[0].1, true);
            for (name, bg) in [("bg", p.bg), ("sidebar", p.sidebar), ("surface", p.surface), ("surface2", p.surface2), ("input", p.input)] {
                for (what, c, min) in [
                    ("text", p.text, 7.0),
                    ("text_dim", p.text_dim, 5.5),
                    ("text_faint", p.text_faint, 4.5),
                    ("success", p.success, 4.5),
                    ("warning", p.warning, 4.5),
                    ("danger", p.danger, 4.5),
                ] {
                    let r = contrast(c, bg);
                    assert!(r >= min - 0.01, "{id:?}: {what} on {name} is {r:.2}:1, needs {min}:1");
                }
            }
        }
    }

    /// The four contrast themes Windows 11 comes with.
    #[test]
    fn windows_contrast_themes_are_readable() {
        let themes: [(&str, [u32; 5]); 4] = [
            ("Aquatic", [0x202020, 0xFFFFFF, 0x75E9FC, 0x8EE3F0, 0x263B50]),
            ("Desert", [0xFFFAEF, 0x3D3D3D, 0x1C5E75, 0x903909, 0xFFF5E3]),
            ("Dusk", [0x2D3236, 0xFFFFFF, 0x70EBDE, 0xA1BFDE, 0x212D3B]),
            ("Night sky", [0x000000, 0xFFFFFF, 0x8080FF, 0xD6B4FD, 0x2B2B2B]),
        ];
        let mut fails = Vec::new();
        for (name, colors) in themes {
            let p = Palette::from_contrast(colors.map(|c| [(c >> 16) as u8, (c >> 8) as u8, c as u8]));
            let mut check = |what: String, c: Color32, bg: Color32, min: f32| {
                let r = contrast(c, bg);
                if r < min - 0.01 {
                    fails.push(format!("{name}: {what} {r:.2}:1 < {min}"));
                }
            };
            for (rn, row) in [("bg", p.bg), ("row_hover", p.row_hover), ("row_sel", p.row_sel)] {
                check(format!("text on {rn}"), p.text, row, 4.5);
                for (cn, c) in [("success", p.success), ("warning", p.warning), ("danger", p.danger)] {
                    check(format!("{cn} pill on {rn}"), c, lerp_color(row, c, 0.15), 4.5);
                }
            }
            check("link on bg".into(), p.accent_text, p.bg, 4.5);
            check("accent line on track".into(), p.accent, p.track, 3.0);
            check("button label".into(), p.on_accent, p.accent_fill, 4.5);
            check("hovered button label".into(), p.on_accent, p.accent_fill_hover(), 4.5);
            check("text on track".into(), p.text_faint, p.track, 4.5);
            for (cn, c) in [("success_bar", p.success_bar), ("warning_bar", p.warning_bar), ("danger_bar", p.danger_bar)] {
                check(format!("{cn} on track"), c, p.track, 3.0);
            }
        }
        assert!(fails.is_empty(), "{}", fails.join("\n"));
    }

    /// Text on rows (hovered, selected), in status pills, accent-coloured text, and labels on
    /// accent fills, for every theme and built-in accent.
    #[test]
    fn rows_pills_and_accents_are_readable() {
        let themes = [
            ThemeId::Graphite, ThemeId::Midnight, ThemeId::Abyss, ThemeId::Ember, ThemeId::Contrast,
            ThemeId::Daylight, ThemeId::Paper, ThemeId::Frost,
        ];
        let mut fails = Vec::new();
        for id in themes {
            for (ai, (aname, accent)) in ACCENTS.iter().enumerate() {
                let p = Palette::for_theme(id, *accent, true).with_on_accent(on_accent_for(ai, *accent));
                let connecting = lerp_color(p.accent_text, p.text_dim, 0.35);
                let rows = [("bg", p.bg), ("row_hover", p.row_hover), ("row_sel", p.row_sel)];
                let mut check = |what: String, c: Color32, bg: Color32, min: f32| {
                    let r = contrast(c, bg);
                    if r < min - 0.01 {
                        fails.push(format!("{id:?}/{aname}: {what} {r:.2}:1 < {min}"));
                    }
                };
                for (rn, rb) in rows {
                    for (cn, c) in [("success", p.success), ("warning", p.warning), ("danger", p.danger), ("text_dim", p.text_dim), ("accent_text", p.accent_text), ("connecting", connecting)] {
                        check(format!("pill {cn} on {rn}"), c, lerp_color(rb, c, 0.15), 4.5);
                    }
                    check(format!("search match on {rn}"), p.accent_text, lerp_color(rb, p.accent_text, 0.2), 4.5);
                    for (cn, c) in [("text_dim", p.text_dim), ("text_faint", p.text_faint), ("danger", p.danger)] {
                        check(format!("{cn} on {rn}"), c, rb, 4.5);
                    }
                }
                for (bn, b) in [("bg", p.bg), ("sidebar", p.sidebar), ("surface", p.surface), ("surface2", p.surface2), ("accent_soft", p.accent_soft)] {
                    check(format!("accent_text on {bn}"), p.accent_text, b, 4.5);
                }
                for (cn, c) in [("success_bar", p.success_bar), ("warning_bar", p.warning_bar), ("danger_bar", p.danger_bar)] {
                    check(format!("{cn} on track"), c, p.track, 3.0);
                    check(format!("{cn} on row_sel"), c, p.row_sel, 3.0);
                }
                check("text_faint on track (empty parts map)".into(), p.text_faint, p.track, 4.5);
                let danger_fill = fill_under(p.danger, Color32::WHITE);
                check("white on danger button".into(), Color32::WHITE, danger_fill, 4.5);
                check("white on hovered danger button".into(), Color32::WHITE, fill_hover(danger_fill, Color32::WHITE), 4.5);
                // Queue lines and their stations are graphics: 3:1 where they are drawn.
                for q in 1..=5 {
                    for (bn, b) in [("bg", p.bg), ("sidebar", p.sidebar), ("surface", p.surface)] {
                        check(format!("queue {q} line on {bn}"), queue_color(&p, q + 1), b, 3.0);
                    }
                }
                check("focus ring (accent_text) on bg".into(), p.accent_text, p.bg, 3.0);
                // Stripes, rails and dots: they have to show on whatever they run across.
                for (bn, b) in [("bg", p.bg), ("sidebar", p.sidebar), ("surface", p.surface), ("surface2", p.surface2), ("input", p.input), ("track", p.track), ("row_sel", p.row_sel), ("accent_soft", p.accent_soft)] {
                    check(format!("accent line on {bn}"), p.accent, b, 3.0);
                }
                check("accent line on the sign band".into(), on_sign(&p).accent, SIGN_BAND, 3.0);
                check("on_accent on accent_fill".into(), p.on_accent, p.accent_fill, 4.5);
                check("on_accent on hovered accent_fill".into(), p.on_accent, p.accent_fill_hover(), 4.5);
            }
        }
        assert!(fails.is_empty(), "{} pairs below WCAG AA:\n{}", fails.len(), fails.join("\n"));
    }
}

#[cfg(test)]
mod fade_tests {
    use super::*;

    /// However fast the frames come, the last step is as small as the ones before it.
    #[test]
    fn a_theme_fade_ends_without_a_snap() {
        let dark = Palette::for_theme(ThemeId::Graphite, ACCENTS[0].1, true);
        let light = Palette::for_theme(ThemeId::Daylight, ACCENTS[0].1, true);
        for hz in [30.0, 60.0, 144.0, 240.0, 1000.0] {
            let mut fade = ThemeFade::new(dark, light);
            let mut seen = vec![dark.bg.r()];
            while !fade.done() {
                seen.push(fade.advance(1.0 / hz / THEME_FADE).bg.r());
            }
            assert_eq!(seen.last(), Some(&light.bg.r()));
            let steps: Vec<i32> = seen.windows(2).map(|w| i32::from(w[1]) - i32::from(w[0])).collect();
            assert!(steps.iter().all(|s| *s >= 0), "{hz} Hz: went back");
            let last = steps.iter().rev().find(|s| **s != 0).copied().unwrap_or(0);
            assert!(last <= 2, "{hz} Hz: ended on a step of {last}");
        }
    }
}
