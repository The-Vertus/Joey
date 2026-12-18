//! Small set of hand-painted widgets so every part of the app looks the same:
//! buttons, segmented controls, switches, checkboxes, chips, pills and menu rows.

use crate::mask::{spans, SpanKind};
use crate::theme::{bold_font, font, mono, Palette, RADIUS};
use eframe::egui::{
    self, text::LayoutJob, Align, Align2, Color32, CornerRadius, FontId, Galley, Rect, Response, Sense, Shape, Stroke, StrokeKind, TextFormat, Ui, Vec2, Widget, WidgetText,
};
use egui_phosphor::regular as ic;
use std::sync::Arc;

pub fn tip(r: Response, on: bool, text: impl Into<WidgetText>) -> Response {
    if on { r.on_hover_text(text) } else { r }
}

/// A one-line galley that ends in "…" when it does not fit.
pub fn line(ui: &Ui, text: &str, font: FontId, color: Color32, max_w: f32) -> Arc<Galley> {
    let mut job = LayoutJob::simple_singleline(text.to_string(), font, color);
    job.wrap.max_width = max_w.max(8.0);
    job.wrap.max_rows = 1;
    job.wrap.break_anywhere = true;
    job.wrap.overflow_character = Some('…');
    ui.painter().layout_job(job)
}

pub fn card(p: &Palette) -> egui::Frame {
    egui::Frame::new().fill(p.surface).stroke(Stroke::new(1.0, p.border)).corner_radius(CornerRadius::same(crate::theme::CARD_RADIUS))
}

// ------------------------------------------------------------------ buttons

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Primary,
    Secondary,
    Ghost,
}

pub struct Btn<'a> {
    p: Palette,
    kind: Kind,
    icon: Option<&'a str>,
    text: &'a str,
    small: bool,
    enabled: bool,
    full_width: bool,
    height: Option<f32>,
    progress: Option<f32>,
    color: Option<Color32>,
}

impl<'a> Btn<'a> {
    pub fn new(p: &Palette, text: &'a str) -> Self {
        Btn { p: *p, kind: Kind::Secondary, icon: None, text, small: false, enabled: true, full_width: false, height: None, progress: None, color: None }
    }
    pub fn icon_only(p: &Palette, icon: &'a str) -> Self {
        Btn::new(p, "").icon(icon).ghost()
    }
    pub fn primary(mut self) -> Self {
        self.kind = Kind::Primary;
        self
    }
    pub fn ghost(mut self) -> Self {
        self.kind = Kind::Ghost;
        self
    }
    pub fn icon(mut self, icon: &'a str) -> Self {
        self.icon = Some(icon);
        self
    }
    pub fn small(mut self) -> Self {
        self.small = true;
        self
    }
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }
    pub fn full_width(mut self) -> Self {
        self.full_width = true;
        self
    }
    pub fn height(mut self, h: f32) -> Self {
        self.height = Some(h);
        self
    }
    pub fn progress(mut self, p: Option<f32>) -> Self {
        self.progress = p;
        self
    }
    /// Text colour override (e.g. red for a destructive ghost button).
    pub fn color(mut self, c: Color32) -> Self {
        self.color = Some(c);
        self
    }

    fn label(&self) -> String {
        match (self.icon, self.text.is_empty()) {
            (Some(i), true) => i.to_string(),
            (Some(i), false) => format!("{i}  {}", self.text),
            (None, _) => self.text.to_string(),
        }
    }

    fn font(&self) -> FontId {
        let size = if self.small { 13.0 } else { 14.0 };
        if self.kind == Kind::Primary { bold_font(size) } else { font(size) }
    }

    fn text_color(&self) -> Color32 {
        if let Some(c) = self.color {
            return c;
        }
        match self.kind {
            Kind::Primary => self.p.on_accent,
            _ => self.p.text,
        }
    }

    pub fn size(&self, ui: &Ui) -> Vec2 {
        let h = self.height.unwrap_or(if self.small { 28.0 } else { 32.0 });
        let galley = ui.painter().layout_no_wrap(self.label(), self.font(), self.text_color());
        let only_icon = self.text.is_empty() && self.icon.is_some();
        let w = if only_icon { h } else { galley.size().x + if self.small { 18.0 } else { 24.0 } };
        Vec2::new(if self.full_width { ui.available_width() } else { w }, h)
    }
}

impl Widget for Btn<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let size = self.size(ui);
        let (rect, resp) = ui.allocate_exact_size(size, if self.enabled { Sense::click() } else { Sense::hover() });
        if !ui.is_rect_visible(rect) {
            return resp;
        }
        let p = &self.p;
        let enabled = self.enabled && ui.is_enabled();
        let hot = enabled && resp.hovered();
        let down = enabled && resp.is_pointer_button_down_on();
        let (mut fill, stroke) = match self.kind {
            Kind::Primary => (if hot { p.accent_hover } else { p.accent }, Stroke::NONE),
            Kind::Secondary => (if down { p.border } else if hot { p.hover } else { p.surface }, Stroke::new(1.0, p.border_strong)),
            Kind::Ghost => (if down { p.border } else if hot { p.hover } else { Color32::TRANSPARENT }, Stroke::NONE),
        };
        let mut tc = self.text_color();
        if !enabled {
            fill = fill.gamma_multiply(0.45);
            tc = tc.gamma_multiply(0.5);
        }
        let r = CornerRadius::same(if size.y >= 40.0 { 8 } else { RADIUS });
        ui.painter().rect(rect, r, fill, stroke, StrokeKind::Inside);
        if let Some(pr) = self.progress {
            let mut done = rect;
            done.set_width(rect.width() * pr.clamp(0.0, 1.0));
            ui.painter().rect_filled(done, r, Color32::from_white_alpha(if p.dark { 30 } else { 55 }));
        }
        let galley = ui.painter().layout_no_wrap(self.label(), self.font(), tc);
        let pos = rect.center() - galley.size() / 2.0;
        ui.painter().galley(pos, galley, tc);
        if enabled {
            resp.on_hover_cursor(egui::CursorIcon::PointingHand)
        } else {
            resp
        }
    }
}

/// A full-width row in a popup menu.
pub fn menu_item(ui: &mut Ui, p: &Palette, icon: Option<&str>, text: &str, right: Option<&str>, color: Option<Color32>) -> Response {
    let w = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 30.0), Sense::click());
    if resp.hovered() {
        ui.painter().rect_filled(rect, CornerRadius::same(6), p.hover);
    }
    let tc = color.unwrap_or(p.text);
    let mut x = rect.left() + 10.0;
    if let Some(i) = icon {
        ui.painter().text(egui::pos2(x, rect.center().y), Align2::LEFT_CENTER, i, font(15.0), color.unwrap_or(p.text2));
        x += 24.0;
    }
    let right_w = right.map(|r| ui.painter().layout_no_wrap(r.to_string(), font(12.0), p.text3).size().x + 16.0).unwrap_or(0.0);
    let g = line(ui, text, font(14.0), tc, rect.right() - x - right_w - 8.0);
    ui.painter().galley(egui::pos2(x, rect.center().y - g.size().y / 2.0), g, tc);
    if let Some(r) = right {
        ui.painter().text(egui::pos2(rect.right() - 10.0, rect.center().y), Align2::RIGHT_CENTER, r, font(12.0), p.text3);
    }
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Small grey caps heading inside a menu.
pub fn menu_heading(ui: &mut Ui, p: &Palette, text: &str) {
    ui.add_space(2.0);
    ui.horizontal(|ui| {
        ui.add_space(10.0);
        ui.label(egui::RichText::new(text.to_uppercase()).font(bold_font(11.0)).color(p.text3));
    });
    ui.add_space(2.0);
}

// ------------------------------------------------------------------ segmented control

pub struct Seg<T> {
    pub value: T,
    pub label: String,
    pub count: Option<String>,
    pub danger: bool,
    /// Draws the label at this font size instead of the control's own.
    pub size: Option<f32>,
}

pub fn seg<T>(value: T, label: impl Into<String>) -> Seg<T> {
    Seg { value, label: label.into(), count: None, danger: false, size: None }
}

impl<T> Seg<T> {
    pub fn count(mut self, n: usize, danger: bool) -> Self {
        self.count = Some(n.to_string());
        self.danger = danger && n > 0;
        self
    }
    pub fn size(mut self, px: f32) -> Self {
        self.size = Some(px);
        self
    }
}

/// A row of mutually exclusive options. Returns true when the value changed.
pub fn segmented<T: PartialEq + Copy>(ui: &mut Ui, p: &Palette, items: &[Seg<T>], cur: &mut T, small: bool) -> bool {
    let h = if small { 26.0 } else { 30.0 };
    let pad = if small { 9.0 } else { 11.0 };
    let f = font(if small { 12.5 } else { 13.0 });
    let bf = bold_font(if small { 12.5 } else { 13.0 });
    let cf = bold_font(11.0);
    let mut widths = Vec::new();
    for it in items {
        let sel = it.value == *cur;
        let fnt = match it.size {
            Some(s) => if sel { bold_font(s) } else { font(s) },
            None => if sel { bf.clone() } else { f.clone() },
        };
        let mut w = ui.painter().layout_no_wrap(it.label.clone(), fnt, p.text).size().x.max(if it.size.is_some() { 12.0 } else { 0.0 });
        if let Some(c) = &it.count {
            w += 6.0 + ui.painter().layout_no_wrap(c.clone(), cf.clone(), p.text).size().x;
        }
        widths.push(w + 2.0 * pad);
    }
    let total: f32 = widths.iter().sum::<f32>() + 4.0 + 2.0 * (items.len().saturating_sub(1)) as f32;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(total, h), Sense::hover());
    ui.painter().rect(rect, CornerRadius::same(8), p.bg, Stroke::new(1.0, p.border), StrokeKind::Inside);
    let mut x = rect.left() + 2.0;
    let mut changed = false;
    for (i, it) in items.iter().enumerate() {
        let r = Rect::from_min_size(egui::pos2(x, rect.top() + 2.0), Vec2::new(widths[i], h - 4.0));
        x += widths[i] + 2.0;
        let resp = ui.interact(r, ui.scope_id().with(("seg", rect.min.x as i32, rect.min.y as i32, i)), Sense::click());
        let sel = it.value == *cur;
        if sel {
            ui.painter().rect(r, CornerRadius::same(6), p.surface, Stroke::new(1.0, p.border), StrokeKind::Inside);
        } else if resp.hovered() {
            ui.painter().rect_filled(r, CornerRadius::same(6), p.hover);
        }
        let tc = if sel { p.text } else { p.text2 };
        let fnt = match it.size {
            Some(s) => if sel { bold_font(s) } else { font(s) },
            None => if sel { bf.clone() } else { f.clone() },
        };
        let g = ui.painter().layout_no_wrap(it.label.clone(), fnt, tc);
        let gw = g.size().x;
        let cw = it.count.as_ref().map(|c| ui.painter().layout_no_wrap(c.clone(), cf.clone(), tc).size().x + 6.0).unwrap_or(0.0);
        let start = r.center().x - (gw + cw) / 2.0;
        ui.painter().galley(egui::pos2(start, r.center().y - g.size().y / 2.0), g, tc);
        if let Some(c) = &it.count {
            let cc = if it.danger { p.err } else { p.text3 };
            ui.painter().text(egui::pos2(start + gw + 6.0, r.center().y), Align2::LEFT_CENTER, c, cf.clone(), cc);
        }
        if resp.clicked() && !sel {
            *cur = it.value;
            changed = true;
        }
        let _ = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    }
    changed
}

// ------------------------------------------------------------------ switch, checkbox

pub fn switch_at(ui: &mut Ui, p: &Palette, rect: Rect, id: egui::Id, on: &mut bool) -> Response {
    let mut resp = ui.interact(rect, id, Sense::click());
    if resp.clicked() {
        *on = !*on;
        resp.mark_changed();
    }
    let t = ui.ctx().animate_bool_responsive(id, *on);
    let bg = if *on { p.accent } else { p.border_strong };
    ui.painter().rect_filled(rect, CornerRadius::same((rect.height() / 2.0) as u8), bg);
    let r = rect.height() / 2.0 - 2.0;
    let x = egui::lerp(rect.left() + r + 2.0..=rect.right() - r - 2.0, t);
    ui.painter().circle_filled(egui::pos2(x, rect.center().y), r, Color32::WHITE);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

pub fn switch(ui: &mut Ui, p: &Palette, on: &mut bool) -> Response {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(32.0, 18.0), Sense::hover());
    let id = ui.scope_id().with(("switch", rect.min.x as i32, rect.min.y as i32));
    switch_at(ui, p, rect, id, on)
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tri {
    Off,
    On,
    Mixed,
}

pub fn paint_check(ui: &Ui, p: &Palette, rect: Rect, state: Tri, hovered: bool) {
    let r = Rect::from_center_size(rect.center(), Vec2::splat(16.0));
    let pt = ui.painter();
    match state {
        Tri::Off => {
            pt.rect(r, CornerRadius::same(4), p.surface, Stroke::new(1.5, if hovered { p.text3 } else { p.border_strong }), StrokeKind::Inside);
        }
        Tri::On | Tri::Mixed => {
            pt.rect_filled(r, CornerRadius::same(4), p.accent);
            let s = Stroke::new(2.0, p.on_accent);
            if state == Tri::On {
                let c = r.center();
                pt.line(vec![c + Vec2::new(-4.0, 0.2), c + Vec2::new(-1.2, 3.0), c + Vec2::new(4.2, -2.8)], s);
            } else {
                pt.line_segment([r.center() - Vec2::new(4.0, 0.0), r.center() + Vec2::new(4.0, 0.0)], s);
            }
        }
    }
}

/// A checkbox without label. The caller decides what a click means.
pub fn check(ui: &mut Ui, p: &Palette, state: Tri) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(20.0), Sense::click());
    paint_check(ui, p, rect, state, resp.hovered());
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

pub fn check_label(ui: &mut Ui, p: &Palette, value: &mut bool, text: &str) -> Response {
    let g = ui.painter().layout_no_wrap(text.to_string(), font(13.5), p.text);
    let (rect, mut resp) = ui.allocate_exact_size(Vec2::new(24.0 + g.size().x, 24.0), Sense::click());
    let box_rect = Rect::from_min_size(rect.min, Vec2::new(20.0, 24.0));
    paint_check(ui, p, box_rect, if *value { Tri::On } else { Tri::Off }, resp.hovered());
    ui.painter().galley(egui::pos2(rect.left() + 24.0, rect.center().y - g.size().y / 2.0), g, p.text);
    if resp.clicked() {
        *value = !*value;
        resp.mark_changed();
    }
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

// ------------------------------------------------------------------ chips, pills, badges

/// An insert chip: friendly label plus a live sample value.
pub fn chip(ui: &mut Ui, p: &Palette, label: &str, value: Option<&str>, dashed: bool) -> Response {
    let g = ui.painter().layout_no_wrap(label.to_string(), font(13.0), if dashed { p.text2 } else { p.text });
    let vg = value.filter(|v| !v.is_empty()).map(|v| line(ui, v, mono(11.5), p.text3, 120.0));
    let w = 16.0 + g.size().x + vg.as_ref().map(|v| 7.0 + v.size().x).unwrap_or(0.0);
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 28.0), Sense::click());
    let hot = resp.hovered();
    let (fill, stroke) = if dashed {
        (if hot { p.hover } else { Color32::TRANSPARENT }, Stroke::new(1.0, p.border_strong))
    } else if hot {
        (p.tok_bg, Stroke::new(1.0, p.tok_text))
    } else {
        (p.surface2, Stroke::new(1.0, p.border))
    };
    ui.painter().rect(rect, CornerRadius::same(6), fill, if dashed { Stroke::NONE } else { stroke }, StrokeKind::Inside);
    if dashed {
        dashed_rect(ui, rect.shrink(0.5), stroke);
    }
    let y = rect.center().y;
    let gx = rect.left() + 8.0;
    let gs = g.size();
    ui.painter().galley(egui::pos2(gx, y - gs.y / 2.0), g, p.text);
    if let Some(v) = vg {
        ui.painter().galley(egui::pos2(gx + gs.x + 7.0, y - v.size().y / 2.0 + 0.5), v, p.text3);
    }
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

pub fn dashed_rect(ui: &Ui, r: Rect, stroke: Stroke) {
    let pts = [r.left_top(), r.right_top(), r.right_bottom(), r.left_bottom(), r.left_top()];
    for w in pts.windows(2) {
        ui.painter().extend(Shape::dashed_line(&[w[0], w[1]], stroke, 5.0, 4.0));
    }
}

/// Rounded label with icon, e.g. "✓ 12 will change". Clickable.
pub fn pill(ui: &mut Ui, p: &Palette, fg: Color32, bg: Color32, icon: Option<&str>, text: &str) -> Response {
    let label = match icon {
        Some(i) => format!("{i} {text}"),
        None => text.to_string(),
    };
    let g = ui.painter().layout_no_wrap(label, bold_font(12.0), fg);
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(g.size().x + 18.0, 22.0), Sense::click());
    ui.painter().rect_filled(rect, CornerRadius::same(11), bg);
    ui.painter().galley(rect.center() - g.size() / 2.0, g, fg);
    let _ = p;
    resp
}

/// Small rounded tag painted at a position; returns its width.
pub fn badge_at(ui: &Ui, pos: egui::Pos2, text: &str, fg: Color32, bg: Color32) -> f32 {
    let g = ui.painter().layout_no_wrap(text.to_string(), bold_font(11.0), fg);
    let rect = Rect::from_min_size(egui::pos2(pos.x, pos.y - 9.0), Vec2::new(g.size().x + 12.0, 18.0));
    ui.painter().rect_filled(rect, CornerRadius::same(9), bg);
    ui.painter().galley(rect.center() - g.size() / 2.0, g, fg);
    rect.width()
}

/// Round status icon used in the file list.
pub fn status_dot(ui: &mut Ui, fg: Color32, bg: Color32, icon: &str) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(22.0), Sense::hover());
    ui.painter().circle_filled(rect.center(), 10.0, bg);
    ui.painter().text(rect.center(), Align2::CENTER_CENTER, icon, font(12.0), fg);
    resp
}

/// Little grey label above a form field.
pub fn field_label(ui: &mut Ui, p: &Palette, text: &str) {
    ui.add_space(4.0);
    ui.label(egui::RichText::new(text).font(bold_font(12.0)).color(p.text2));
}

/// Helper text under a section.
pub fn helper(ui: &mut Ui, p: &Palette, text: &str) {
    ui.add(egui::Label::new(egui::RichText::new(text).font(font(12.5)).color(p.text3)).wrap());
}

pub fn hsep(ui: &mut Ui, p: &Palette) {
    let w = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 9.0), Sense::hover());
    ui.painter().hline(rect.x_range(), rect.center().y, Stroke::new(1.0, p.border));
}

/// The coloured layout of the pattern field: placeholders get a tinted background,
/// unreadable ones a red one.
pub fn mask_job(text: &str, p: &Palette, size: f32) -> LayoutJob {
    let mut job = LayoutJob::default();
    for (r, kind) in spans(text) {
        let (color, background) = match kind {
            SpanKind::Text => (p.text, Color32::TRANSPARENT),
            SpanKind::Token => (p.tok_text, p.tok_bg),
            SpanKind::BadToken => (p.err, p.err_soft),
        };
        job.append(&text[r], 0.0, TextFormat { font_id: mono(size), color, background, valign: Align::Center, ..Default::default() });
    }
    if text.is_empty() {
        job.append("", 0.0, TextFormat { font_id: mono(size), color: p.text, ..Default::default() });
    }
    job
}

pub fn file_icon(ext: &str) -> &'static str {
    match ext.to_lowercase().as_str() {
        "jpg" | "jpeg" | "png" | "gif" | "bmp" | "tif" | "tiff" | "webp" | "heic" | "heif" | "ico" | "dng" | "cr2" | "nef" | "arw" | "svg" => ic::IMAGE,
        "mp4" | "mov" | "avi" | "mkv" | "wmv" | "m4v" | "webm" => ic::FILM_STRIP,
        "mp3" | "wav" | "flac" | "ogg" | "m4a" | "aac" => ic::MUSIC_NOTES,
        "zip" | "7z" | "rar" | "tar" | "gz" => ic::FILE_ARCHIVE,
        "txt" | "md" | "doc" | "docx" | "pdf" | "rtf" | "odt" => ic::FILE_TEXT,
        _ => ic::FILE,
    }
}
