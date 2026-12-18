//! Colours, spacing and fonts. Applied once (and again when the theme changes), never per frame.

use eframe::egui::{self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Margin, Shadow, Stroke, TextStyle, Vec2};
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Palette {
    pub dark: bool,
    pub bg: Color32,
    pub surface: Color32,
    pub surface2: Color32,
    pub hover: Color32,
    pub border: Color32,
    pub border_strong: Color32,
    pub text: Color32,
    pub text2: Color32,
    pub text3: Color32,
    pub accent: Color32,
    pub accent_hover: Color32,
    pub accent_soft: Color32,
    pub accent_text: Color32,
    pub on_accent: Color32,
    pub ok: Color32,
    pub ok_soft: Color32,
    pub warn: Color32,
    pub warn_soft: Color32,
    pub err: Color32,
    pub err_soft: Color32,
    pub tok_bg: Color32,
    pub tok_text: Color32,
    pub toast_bg: Color32,
}

const fn c(hex: u32) -> Color32 {
    Color32::from_rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}

pub const LIGHT: Palette = Palette {
    dark: false,
    bg: c(0xf3f2ef),
    surface: c(0xffffff),
    surface2: c(0xf9f8f6),
    hover: c(0xf0eeea),
    border: c(0xe5e2dc),
    border_strong: c(0xd2cec6),
    text: c(0x1f1d1a),
    text2: c(0x5b5751),
    text3: c(0x8d8880),
    accent: c(0xc94f1b),
    accent_hover: c(0xb2430f),
    accent_soft: c(0xfcece3),
    accent_text: c(0xad410e),
    on_accent: c(0xffffff),
    ok: c(0x2c8549),
    ok_soft: c(0xe5f3ea),
    warn: c(0xa86d0d),
    warn_soft: c(0xfcf1d9),
    err: c(0xc03535),
    err_soft: c(0xfbe8e8),
    tok_bg: c(0xe9ecfb),
    tok_text: c(0x3442a8),
    toast_bg: c(0x24221f),
};

pub const DARK: Palette = Palette {
    dark: true,
    bg: c(0x161618),
    surface: c(0x202023),
    surface2: c(0x1b1b1e),
    hover: c(0x2a2a2e),
    border: c(0x2f2f34),
    border_strong: c(0x3d3d43),
    text: c(0xececef),
    text2: c(0xa7a7ae),
    text3: c(0x74747c),
    accent: c(0xec7440),
    accent_hover: c(0xf2865a),
    accent_soft: c(0x3a2417),
    accent_text: c(0xf29a72),
    on_accent: c(0x1b120d),
    ok: c(0x5cc07c),
    ok_soft: c(0x1b3123),
    warn: c(0xe2a83c),
    warn_soft: c(0x3a2d14),
    err: c(0xf07272),
    err_soft: c(0x3d1d1d),
    tok_bg: c(0x272c4d),
    tok_text: c(0xaeb8ff),
    toast_bg: c(0x34343a),
};

pub const RADIUS: u8 = 7;
pub const CARD_RADIUS: u8 = 10;

/// Family for semi-bold text (headings, primary buttons).
pub fn bold() -> FontFamily {
    FontFamily::Name("bold".into())
}

pub fn font(size: f32) -> FontId {
    FontId::proportional(size)
}

pub fn bold_font(size: f32) -> FontId {
    FontId::new(size, bold())
}

pub fn mono(size: f32) -> FontId {
    FontId::monospace(size)
}

/// Sets every style value from the palette.
pub fn apply(ctx: &egui::Context, p: &Palette) {
    ctx.set_theme(if p.dark { egui::Theme::Dark } else { egui::Theme::Light });
    let p = *p;
    ctx.all_styles_mut(move |s| {
        s.text_styles = [
            (TextStyle::Small, font(12.0)),
            (TextStyle::Body, font(14.0)),
            (TextStyle::Button, font(14.0)),
            (TextStyle::Heading, bold_font(18.0)),
            (TextStyle::Monospace, mono(13.5)),
        ]
        .into();
        let sp = &mut s.spacing;
        sp.item_spacing = Vec2::new(8.0, 6.0);
        sp.button_padding = Vec2::new(10.0, 5.0);
        sp.interact_size = Vec2::new(40.0, 28.0);
        sp.menu_margin = Margin::same(6);
        sp.window_margin = Margin::same(18);
        sp.combo_height = 300.0;
        s.interaction.tooltip_delay = 0.35;

        let v = &mut s.visuals;
        v.dark_mode = p.dark;
        v.panel_fill = p.bg;
        v.window_fill = p.surface;
        v.window_stroke = Stroke::new(1.0, p.border);
        v.window_corner_radius = CornerRadius::same(12);
        v.menu_corner_radius = CornerRadius::same(9);
        let shadow_alpha = if p.dark { 140 } else { 40 };
        v.window_shadow = Shadow { offset: [0, 10], blur: 34, spread: 0, color: Color32::from_black_alpha(shadow_alpha) };
        v.popup_shadow = Shadow { offset: [0, 8], blur: 26, spread: 0, color: Color32::from_black_alpha(shadow_alpha) };
        v.extreme_bg_color = p.surface;
        v.text_edit_bg_color = Some(p.surface);
        v.faint_bg_color = p.surface2;
        v.hyperlink_color = p.accent_text;
        v.warn_fg_color = p.warn;
        v.error_fg_color = p.err;
        v.selection.bg_fill = if p.dark { Color32::from_rgb(0x3a, 0x44, 0x7a) } else { Color32::from_rgb(0xc9, 0xd3, 0xfb) };
        v.selection.stroke = Stroke::new(1.0, p.text);
        v.text_cursor.stroke = Stroke::new(2.0, p.accent);
        v.grid.striped = false;
        v.indent_has_left_vline = false;
        v.slider_trailing_fill = true;
        v.handle_shape = egui::style::HandleShape::Circle;
        v.interact_cursor = Some(egui::CursorIcon::PointingHand);

        let r = CornerRadius::same(RADIUS);
        let w = &mut v.widgets;
        w.noninteractive.bg_fill = p.surface;
        w.noninteractive.weak_bg_fill = p.surface;
        w.noninteractive.bg_stroke = Stroke::new(1.0, p.border);
        w.noninteractive.fg_stroke = Stroke::new(1.0, p.text);
        w.noninteractive.corner_radius = r;
        w.inactive.bg_fill = p.border_strong;
        w.inactive.weak_bg_fill = p.surface;
        w.inactive.bg_stroke = Stroke::new(1.0, p.border_strong);
        w.inactive.fg_stroke = Stroke::new(1.0, p.text);
        w.inactive.corner_radius = r;
        w.hovered.bg_fill = p.accent_hover;
        w.hovered.weak_bg_fill = p.hover;
        w.hovered.bg_stroke = Stroke::new(1.0, p.text3);
        w.hovered.fg_stroke = Stroke::new(1.5, p.text);
        w.hovered.corner_radius = r;
        w.hovered.expansion = 0.0;
        w.active.bg_fill = p.accent;
        w.active.weak_bg_fill = p.border;
        w.active.bg_stroke = Stroke::new(1.0, p.accent);
        w.active.fg_stroke = Stroke::new(1.5, p.text);
        w.active.corner_radius = r;
        w.active.expansion = 0.0;
        w.open = w.hovered;
        w.open.bg_stroke = Stroke::new(1.0, p.accent);

        let t = &mut v.table;
        t.striped = false;
        t.header_fill = p.surface2;
        t.hovered_row_fill = Some(p.hover);
        t.selected_row_fill = Some(p.accent_soft);
        t.outer_stroke = Stroke::NONE;
        t.corner_radius = CornerRadius::ZERO;
        t.header_stroke = Stroke::new(1.0, p.border);
        t.row_stroke = Stroke::new(1.0, p.border);
        t.column_stroke = Stroke::NONE;
        t.resize_stroke = Some(Stroke::NONE);
        t.cell_margin = Margin::symmetric(6, 0);
    });
}

fn read_first(paths: &[&str]) -> Option<(Vec<u8>, u32)> {
    for p in paths {
        // "file.ttc#1" selects a face inside a collection
        let (file, index) = match p.split_once('#') {
            Some((f, i)) => (f, i.parse().unwrap_or(0)),
            None => (*p, 0),
        };
        if let Ok(bytes) = std::fs::read(file) {
            return Some((bytes, index));
        }
    }
    None
}

/// Uses the system's UI font where one is found (Segoe UI, San Francisco, Noto/DejaVu),
/// adds a semi-bold family and the Phosphor icon font.
pub fn install_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    let regular: &[&str] = &[
        "C:\\Windows\\Fonts\\segoeui.ttf",
        "/System/Library/Fonts/SFNS.ttf",
        "/System/Library/Fonts/Helvetica.ttc#0",
        "/usr/share/fonts/truetype/noto/NotoSans-Regular.ttf",
        "/usr/share/fonts/noto/NotoSans-Regular.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        "/usr/share/fonts/TTF/DejaVuSans.ttf",
    ];
    let semibold: &[&str] = &[
        "C:\\Windows\\Fonts\\seguisb.ttf",
        "/System/Library/Fonts/Helvetica.ttc#1",
        "/usr/share/fonts/truetype/noto/NotoSans-SemiBold.ttf",
        "/usr/share/fonts/noto/NotoSans-SemiBold.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",
        "/usr/share/fonts/TTF/DejaVuSans-Bold.ttf",
    ];
    let monos: &[&str] = &[
        "C:\\Windows\\Fonts\\CascadiaMono.ttf",
        "C:\\Windows\\Fonts\\consola.ttf",
        "/System/Library/Fonts/SFNSMono.ttf",
        "/System/Library/Fonts/Menlo.ttc#0",
        "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf",
        "/usr/share/fonts/TTF/DejaVuSansMono.ttf",
    ];
    let add = |fonts: &mut FontDefinitions, name: &str, found: Option<(Vec<u8>, u32)>| -> bool {
        let Some((bytes, index)) = found else { return false };
        let mut data = FontData::from_owned(bytes);
        data.index = index;
        fonts.font_data.insert(name.into(), Arc::new(data));
        true
    };
    if add(&mut fonts, "ui", read_first(regular)) {
        fonts.families.entry(FontFamily::Proportional).or_default().insert(0, "ui".into());
    }
    if add(&mut fonts, "mono", read_first(monos)) {
        fonts.families.entry(FontFamily::Monospace).or_default().insert(0, "mono".into());
    }
    egui_phosphor::add_to_fonts(&mut fonts, egui_phosphor::Variant::Regular);
    let mut bold_list = fonts.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
    if add(&mut fonts, "ui-bold", read_first(semibold)) {
        bold_list.insert(0, "ui-bold".into());
    }
    fonts.families.insert(bold(), bold_list);
    // icons inside monospace text (e.g. the pattern field) as well
    fonts.families.entry(FontFamily::Monospace).or_default().push("phosphor".into());
    ctx.set_fonts(fonts);
}
