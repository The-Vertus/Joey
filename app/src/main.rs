//! Joey – a smart batch file renamer (cross-platform rebuild of JOE RENAME).
//!
//! Run with `--screenshot <file.png>` to draw ~120 frames, save a picture and exit.
//! More flags for screenshots: `--lang en|de`, `--theme light|dark`, `--mask "<mask>"`,
//! `--open <pattern,counter,replace,case,random>`, `--case <title|upper|...>`, `--dialog <reference|about>`.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod i18n;
mod kit;
mod logo;
mod mask;
mod store;
mod theme;

use chrono::{DateTime, Local};
use eframe::egui::{self, Align, Align2, Color32, CornerRadius, Layout, Margin, RichText, Sense, Stroke, Vec2};
use egui_extras::{Column, TableBuilder};
use egui_phosphor::regular as ic;
use i18n::{f, pl, Lang, Tr};
use kit::{seg, Btn, Tri};
use mask::{counter_text, replace_all, FileFacts, LeadChar, LetterCase, Mask, MaskError, Missing, Part, Rng, Settings, Src, TimePart, FORBIDDEN, MAX_RULES};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use theme::{bold_font, font, mono, Palette};

// ====================================================================== data

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Issue {
    Mask,
    Empty,
    Forbidden,
    Duplicate(usize),
    Clash,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum RowState {
    Off,
    Same,
    Ok,
    Warn(Missing),
    Err(Issue),
}

impl RowState {
    fn changes(self) -> bool {
        matches!(self, RowState::Ok | RowState::Warn(_))
    }
    fn is_issue(self) -> bool {
        matches!(self, RowState::Warn(_) | RowState::Err(_))
    }
}

struct Entry {
    path: PathBuf,
    checked: bool,
    facts: FileFacts,
    size: u64,
    new_name: String,
    state: RowState,
}

impl Entry {
    fn old_name(&self) -> String {
        self.path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default()
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Filter {
    All,
    Changing,
    Issues,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ThemePref {
    System,
    Light,
    Dark,
}

impl ThemePref {
    fn key(self) -> &'static str {
        match self {
            ThemePref::System => "system",
            ThemePref::Light => "light",
            ThemePref::Dark => "dark",
        }
    }
    fn from_key(s: &str) -> Self {
        match s {
            "light" => ThemePref::Light,
            "dark" => ThemePref::Dark,
            _ => ThemePref::System,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Cat {
    File,
    Date,
    Number,
    Snippets,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Sec {
    Pattern,
    Random,
    Counter,
    Replace,
    Case,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum SortCol {
    Old,
    New,
    Dir,
    Size,
    Date,
}

enum Dialog {
    None,
    Message(String, String),
    BackupWarning,
    SavePreset(String),
    ConfirmOverwrite(String),
    ConfirmDeletePreset(String),
    Snippet(Option<usize>, String),
    ClearLog,
    About,
    Reference,
    Shortcuts,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ToastKind {
    Ok,
    Info,
    Err,
}

struct Toast {
    text: String,
    kind: ToastKind,
    undo: bool,
    born: Instant,
}

/// One file move of a rename (or undo) batch.
struct JobItem {
    entry: Option<usize>,
    from: PathBuf,
    to: PathBuf,
    temp: PathBuf,
}

/// A rename that runs a few files per frame, so the button can show progress.
/// Phase 1 moves every file to a temporary name (so names may swap), phase 2 to the final name.
struct Job {
    undo: bool,
    items: Vec<JobItem>,
    phase: u8,
    pos: usize,
    ok: Vec<usize>,
    errors: Vec<String>,
}

impl Job {
    fn progress(&self) -> f32 {
        let n = self.items.len().max(1) as f32;
        (if self.phase == 1 { 0.0 } else { 0.5 }) + self.pos as f32 / n * 0.5
    }
}

/// A finished rename, kept for the history menu and Undo. Pairs are (new path, old path).
struct Batch {
    time: String,
    pairs: Vec<(PathBuf, PathBuf)>,
}

#[derive(Default, Clone, Copy)]
struct Counts {
    checked: usize,
    ok: usize,
    same: usize,
    warn: usize,
    err: usize,
}

struct Cli {
    files: Vec<PathBuf>,
    shot: Option<PathBuf>,
    lang: Option<Lang>,
    theme: Option<ThemePref>,
    mask: Option<String>,
    open: Vec<Sec>,
    case: Option<LetterCase>,
    dialog: Option<String>,
}

struct Joey {
    files: Vec<Entry>,
    settings: Settings,
    computed_for: Option<(Settings, u64)>,
    list_changed: bool,
    mask: Result<Mask, MaskError>,
    counts: Counts,
    case_base: Option<String>,
    folders: usize,
    common_dir: Option<PathBuf>,

    lang: Lang,
    t: &'static Tr,
    theme_pref: ThemePref,
    p: Palette,
    applied: Option<Palette>,

    filter: Filter,
    date_col: Src,
    sort: Option<(SortCol, bool)>,
    open: HashSet<Sec>,
    cat: Cat,
    date_src: Src,

    snippets: Vec<String>,
    presets: store::Sections,
    preset_name: Option<String>,
    preset_base: Settings,

    tooltips: bool,
    topmost: bool,
    topmost_sent: Option<bool>,
    list_font: f32,
    warning_shown: bool,
    mask_cursor: usize,
    pending_cursor: Option<usize>,
    seed: u64,

    dialog: Dialog,
    toasts: Vec<Toast>,
    job: Option<Job>,
    history: Vec<Batch>,
    history_popup: Option<egui::Id>,
    want_popup: Option<String>,

    shot_path: Option<PathBuf>,
    shot_slot: Arc<Mutex<Option<Arc<egui::ColorImage>>>>,
    shot_requested: bool,
    frame_no: u32,
    logos: HashMap<u32, egui::TextureHandle>,
}

// ====================================================================== helpers

fn now_seed() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos() as u64).unwrap_or(42)
}

fn to_local(t: std::io::Result<std::time::SystemTime>) -> Option<DateTime<Local>> {
    t.ok().map(DateTime::<Local>::from)
}

fn is_image_ext(ext: &str) -> bool {
    matches!(ext.to_lowercase().as_str(), "jpg" | "jpeg" | "png" | "gif" | "bmp" | "tif" | "tiff" | "webp" | "heic" | "heif" | "ico" | "dng" | "cr2" | "nef" | "arw")
}

fn read_exif_date(p: &Path) -> Option<DateTime<Local>> {
    let file = std::fs::File::open(p).ok()?;
    let mut r = std::io::BufReader::new(file);
    let ex = exif::Reader::new().read_from_container(&mut r).ok()?;
    let field = ex.get_field(exif::Tag::DateTimeOriginal, exif::In::PRIMARY).or_else(|| ex.get_field(exif::Tag::DateTime, exif::In::PRIMARY))?;
    if let exif::Value::Ascii(ref v) = field.value {
        let s = String::from_utf8_lossy(v.first()?).to_string();
        let nd = chrono::NaiveDateTime::parse_from_str(s.trim(), "%Y:%m:%d %H:%M:%S").ok()?;
        return nd.and_local_timezone(Local).earliest();
    }
    None
}

fn load_entry(path: PathBuf) -> Option<Entry> {
    let md = std::fs::metadata(&path).ok()?;
    if !md.is_file() {
        return None;
    }
    let file_name = path.file_name()?.to_string_lossy().to_string();
    let (stem, ext) = match file_name.rfind('.') {
        Some(i) if i > 0 => (file_name[..i].to_string(), file_name[i + 1..].to_string()),
        _ => (file_name.clone(), String::new()),
    };
    let dir = path.parent().and_then(|d| d.file_name()).map(|d| d.to_string_lossy().to_string()).unwrap_or_default();
    let mut facts = FileFacts { stem, ext: ext.clone(), dir, modified: to_local(md.modified()), created: to_local(md.created()), ..Default::default() };
    if is_image_ext(&ext) {
        if let Ok(sz) = imagesize::size(&path) {
            facts.width = Some(sz.width as u32);
            facts.height = Some(sz.height as u32);
        }
        facts.taken = read_exif_date(&path);
    }
    Some(Entry { path, checked: true, facts, size: md.len(), new_name: String::new(), state: RowState::Off })
}

fn fmt_dt(t: &Option<DateTime<Local>>) -> String {
    t.map(|t| t.format("%Y-%m-%d %H:%M").to_string()).unwrap_or_default()
}

fn fmt_size(n: u64) -> String {
    if n < 1024 {
        format!("{n} B")
    } else if n < 1024 * 1024 {
        format!("{:.1} KB", n as f64 / 1024.0)
    } else if n < 1024 * 1024 * 1024 {
        format!("{:.1} MB", n as f64 / 1048576.0)
    } else {
        format!("{:.2} GB", n as f64 / 1073741824.0)
    }
}

fn same_name_key(s: &str) -> String {
    // Windows and macOS treat names case-insensitively, so compare that way everywhere.
    s.to_lowercase()
}

fn date_of(e: &Entry, src: Src) -> Option<DateTime<Local>> {
    match src {
        Src::Modified => e.facts.modified,
        Src::Created => e.facts.created,
        Src::Taken => e.facts.taken,
    }
}

fn mask_error_text(t: &Tr, e: &MaskError) -> String {
    match e {
        MaskError::StrayClose => t.err_stray_close.into(),
        MaskError::MissingClose => t.err_missing_close.into(),
        MaskError::Forbidden => t.err_forbidden.into(),
        MaskError::NumberExpected => t.err_number_expected.into(),
        MaskError::NumberTooBig => t.err_number_too_big.into(),
        MaskError::ZeroStart => t.err_zero_start.into(),
        MaskError::RangeBackwards => t.err_range_backwards.into(),
        MaskError::ZeroLength => t.err_zero_length.into(),
        MaskError::Unknown(tok) => f(t.err_unknown, &[&tok]),
    }
}

fn case_label(t: &Tr, c: LetterCase) -> &'static str {
    match c {
        LetterCase::Keep => t.case_keep,
        LetterCase::Upper => t.case_upper,
        LetterCase::Lower => t.case_lower,
        LetterCase::Title => t.case_title,
        LetterCase::Alt1 => t.case_alt1,
        LetterCase::Alt2 => t.case_alt2,
    }
}

fn lead_label(t: &Tr, l: LeadChar) -> &'static str {
    match l {
        LeadChar::Zero => t.lead_zero,
        LeadChar::Underscore => t.lead_underscore,
        LeadChar::Space => t.lead_space,
        LeadChar::None => t.lead_none,
    }
}

fn time_label(t: &Tr, tp: TimePart) -> &'static str {
    match tp {
        TimePart::Date => t.tp_date,
        TimePart::RDate => t.tp_rdate,
        TimePart::Time => t.tp_time,
        TimePart::Year => t.tp_year,
        TimePart::Month => t.tp_month,
        TimePart::Day => t.tp_day,
        TimePart::Hour => t.tp_hour,
        TimePart::Minute => t.tp_minute,
        TimePart::Second => t.tp_second,
    }
}

fn src_label(t: &Tr, s: Src) -> &'static str {
    match s {
        Src::Modified => t.src_modified,
        Src::Created => t.src_created,
        Src::Taken => t.src_taken,
    }
}

fn missing_text(t: &Tr, m: Missing) -> String {
    let mut parts = Vec::new();
    if m.taken {
        parts.push(t.miss_taken);
    }
    if m.created {
        parts.push(t.miss_created);
    }
    if m.modified {
        parts.push(t.miss_modified);
    }
    if m.size {
        parts.push(t.miss_size);
    }
    f(t.msg_missing, &[&parts.join(t.or_word)])
}

fn token(part: Part, lang: Lang) -> String {
    mask::token_text(&part, lang).unwrap_or_default()
}

/// One-line text painted into the remaining width of a table cell.
fn cell_text(ui: &mut egui::Ui, text: &str, font: egui::FontId, color: Color32, reserve: f32) -> egui::Response {
    let g = kit::line(ui, text, font, color, ui.available_width() - reserve);
    let (rect, resp) = ui.allocate_exact_size(g.size(), Sense::hover());
    ui.painter().galley(rect.min, g, color);
    resp
}

fn badge(ui: &mut egui::Ui, text: &str, fg: Color32, bg: Color32) {
    let w = ui.painter().layout_no_wrap(text.to_string(), bold_font(11.0), fg).size().x + 12.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 18.0), Sense::hover());
    kit::badge_at(ui, rect.left_center(), text, fg, bg);
}

// ====================================================================== logic

impl Joey {
    fn new(cli: Cli) -> Self {
        let ini = store::read_ini(store::SETTINGS_FILE);
        let cur = ini.get("Aktuell").cloned().unwrap_or_default();
        let opts = ini.get("Optionen").cloned().unwrap_or_default();
        let shot = cli.shot.is_some();
        let detected = sys_locale::get_locale().map(|l| if l.to_lowercase().starts_with("de") { Lang::De } else { Lang::En }).unwrap_or(Lang::En);
        let lang = cli.lang.or_else(|| opts.get("Language").map(|v| Lang::from_key(v))).unwrap_or(detected);
        let theme_pref = cli.theme.unwrap_or_else(|| ThemePref::from_key(opts.get("Theme").map(|s| s.as_str()).unwrap_or("system")));
        let mut settings = if shot || cur.is_empty() { Settings::default_for(lang) } else { store::settings_from_map(&cur) };
        if let Some(m) = &cli.mask {
            settings.mask = m.clone();
        }
        if let Some(c) = cli.case {
            settings.case = c;
        }
        settings.mask = mask::translate(&settings.mask, lang);
        let presets = store::read_ini(store::MASKS_FILE);
        let mut preset_name = None;
        let mut preset_base = Settings::default_for(lang);
        if let Some(name) = opts.get("Preset").filter(|n| presets.contains_key(*n) && !shot) {
            let mut base = store::settings_from_map(&presets[name]);
            base.mask = mask::translate(&base.mask, lang);
            preset_name = Some(name.clone());
            preset_base = base;
        }
        let mut open: HashSet<Sec> = [Sec::Pattern].into_iter().collect();
        open.extend(cli.open.iter().copied());
        let date_col = match opts.get("DateColumn").map(|s| s.as_str()) {
            Some("modified") => Src::Modified,
            Some("created") => Src::Created,
            _ => Src::Taken,
        };
        let mut app = Joey {
            files: Vec::new(),
            settings,
            computed_for: None,
            list_changed: true,
            mask: Err(MaskError::MissingClose),
            counts: Counts::default(),
            case_base: None,
            folders: 0,
            common_dir: None,
            lang,
            t: i18n::tr(lang),
            theme_pref,
            p: theme::LIGHT,
            applied: None,
            filter: Filter::All,
            date_col,
            sort: None,
            open,
            cat: Cat::File,
            date_src: Src::Modified,
            snippets: if shot { Vec::new() } else { store::read_snippets() },
            presets: if shot { Default::default() } else { presets },
            preset_name,
            preset_base,
            tooltips: opts.get("ToolTips").map(|v| v == "1").unwrap_or(true),
            topmost: opts.get("TopMost").map(|v| v == "1").unwrap_or(false),
            topmost_sent: None,
            list_font: opts.get("ListFontSize").and_then(|v| v.parse().ok()).unwrap_or(14.0),
            warning_shown: opts.get("ShowOnceWarning").map(|v| v == "1").unwrap_or(false),
            mask_cursor: usize::MAX,
            pending_cursor: None,
            seed: if shot { 7 } else { now_seed() },
            dialog: Dialog::None,
            toasts: Vec::new(),
            job: None,
            history: Vec::new(),
            history_popup: None,
            want_popup: cli.dialog.clone(),
            shot_path: cli.shot,
            shot_slot: Arc::new(Mutex::new(None)),
            shot_requested: false,
            frame_no: 0,
            logos: HashMap::new(),
        };
        app.dialog = match cli.dialog.as_deref() {
            Some("reference") => Dialog::Reference,
            Some("about") => Dialog::About,
            Some("shortcuts") => Dialog::Shortcuts,
            _ => Dialog::None,
        };
        app.add_paths(cli.files, false);
        app
    }

    fn save_state(&self) {
        if self.shot_path.is_some() {
            return;
        }
        let mut ini = store::Sections::new();
        ini.insert("Aktuell".into(), store::settings_to_map(&self.settings));
        let mut o = std::collections::BTreeMap::new();
        let b = |x: bool| if x { "1".to_string() } else { "0".to_string() };
        o.insert("ToolTips".into(), b(self.tooltips));
        o.insert("TopMost".into(), b(self.topmost));
        o.insert("ListFontSize".into(), self.list_font.to_string());
        o.insert("ShowOnceWarning".into(), b(self.warning_shown));
        o.insert("Language".into(), self.lang.key().into());
        o.insert("Theme".into(), self.theme_pref.key().into());
        o.insert("DateColumn".into(), match self.date_col {
            Src::Taken => "taken",
            Src::Modified => "modified",
            Src::Created => "created",
        }
        .into());
        if let Some(n) = &self.preset_name {
            o.insert("Preset".into(), n.clone());
        }
        ini.insert("Optionen".into(), o);
        store::write_ini(store::SETTINGS_FILE, &ini);
    }

    fn busy(&self) -> bool {
        self.job.is_some()
    }

    fn set_lang(&mut self, lang: Lang) {
        if lang == self.lang {
            return;
        }
        self.lang = lang;
        self.t = i18n::tr(lang);
        let was_base = self.settings == self.preset_base;
        self.settings.mask = mask::translate(&self.settings.mask, lang);
        self.preset_base.mask = mask::translate(&self.preset_base.mask, lang);
        if was_base {
            self.preset_base = self.settings.clone();
        }
        self.mask_cursor = usize::MAX;
        self.list_changed = true;
        self.save_state();
    }

    fn toast(&mut self, kind: ToastKind, text: impl Into<String>, undo: bool) {
        self.toasts.retain(|t| !t.undo || undo);
        self.toasts.push(Toast { text: text.into(), kind, undo, born: Instant::now() });
        if self.toasts.len() > 3 {
            self.toasts.remove(0);
        }
    }

    fn add_paths(&mut self, paths: Vec<PathBuf>, announce: bool) {
        let mut known: HashSet<PathBuf> = self.files.iter().map(|e| e.path.clone()).collect();
        let mut added = 0;
        let mut queue = Vec::new();
        for p in paths {
            if p.is_dir() {
                if let Ok(rd) = std::fs::read_dir(&p) {
                    let mut inner: Vec<PathBuf> = rd.filter_map(|e| e.ok().map(|e| e.path())).filter(|p| p.is_file()).collect();
                    inner.sort();
                    queue.extend(inner);
                }
            } else {
                queue.push(p);
            }
        }
        for p in queue {
            if !known.insert(p.clone()) {
                continue;
            }
            if let Some(e) = load_entry(p) {
                self.files.push(e);
                added += 1;
            }
        }
        self.list_changed = true;
        if added > 0 {
            self.apply_sort();
            if announce {
                let t = self.t;
                self.toast(ToastKind::Info, pl(added, t.toast_added_one, t.toast_added_many), false);
            }
        }
    }

    fn pick_files(&mut self) {
        if let Some(paths) = rfd::FileDialog::new().pick_files() {
            self.add_paths(paths, true);
        }
    }

    fn pick_folder(&mut self) {
        if let Some(p) = rfd::FileDialog::new().pick_folder() {
            self.add_paths(vec![p], true);
        }
    }

    fn apply_sort(&mut self) {
        let Some((col, asc)) = self.sort else { return };
        self.recompute();
        let src = self.date_col;
        self.files.sort_by(|a, b| {
            let o = match col {
                SortCol::Old => a.old_name().to_lowercase().cmp(&b.old_name().to_lowercase()),
                SortCol::New => a.new_name.to_lowercase().cmp(&b.new_name.to_lowercase()),
                SortCol::Dir => a.path.parent().cmp(&b.path.parent()),
                SortCol::Size => a.size.cmp(&b.size),
                SortCol::Date => date_of(a, src).cmp(&date_of(b, src)),
            };
            if asc { o } else { o.reverse() }
        });
        self.list_changed = true;
    }

    /// Works out every new name and its status (only when something changed).
    fn recompute(&mut self) {
        if !self.list_changed && self.computed_for.as_ref().is_some_and(|(s, seed)| *s == self.settings && *seed == self.seed) {
            return;
        }
        self.list_changed = false;
        self.computed_for = Some((self.settings.clone(), self.seed));
        let s = self.settings.clone();
        let mut rng = Rng::new(self.seed);
        self.mask = Mask::parse(&s.mask);
        self.case_base = None;
        let rules: Vec<&mask::Replace> = if s.replace_on { s.replaces.iter().filter(|r| !r.search.is_empty()).collect() } else { Vec::new() };
        let mut n = s.start;
        for e in &mut self.files {
            let old = e.old_name();
            if !e.checked {
                e.new_name = old;
                e.state = RowState::Off;
                continue;
            }
            let m = match &self.mask {
                Ok(m) => m,
                Err(_) => {
                    e.new_name = self.t.pattern_error_name.into();
                    e.state = RowState::Err(Issue::Mask);
                    continue;
                }
            };
            let mut facts = e.facts.clone();
            for r in rules.iter().filter(|r| !r.in_new) {
                facts.stem = replace_all(&facts.stem, r);
            }
            let (mut name, missing) = m.apply(&facts, &counter_text(n, &s), &mut rng, &s);
            for r in rules.iter().filter(|r| r.in_new) {
                name = replace_all(&name, r);
            }
            if self.case_base.is_none() {
                self.case_base = Some(name.clone());
            }
            e.new_name = m.apply_case(&name, s.case);
            n = n.saturating_add(s.step);
            e.state = if e.new_name == old {
                RowState::Same
            } else if missing.any() {
                RowState::Warn(missing)
            } else {
                RowState::Ok
            };
        }
        // The checks that used to run only when "Rename" was pressed, now per row and live.
        if self.mask.is_ok() {
            let old_paths: HashSet<String> = self.files.iter().filter(|e| e.checked).map(|e| same_name_key(&e.path.to_string_lossy())).collect();
            let mut seen: HashMap<String, usize> = HashMap::new();
            for e in self.files.iter().filter(|e| e.checked) {
                *seen.entry(same_name_key(&e.path.with_file_name(&e.new_name).to_string_lossy())).or_default() += 1;
            }
            for e in self.files.iter_mut().filter(|e| e.checked) {
                let target = e.path.with_file_name(&e.new_name);
                let key = same_name_key(&target.to_string_lossy());
                let issue = if e.new_name.trim().is_empty() || e.new_name.trim_matches('.').trim().is_empty() {
                    Some(Issue::Empty)
                } else if e.new_name.contains(FORBIDDEN) {
                    Some(Issue::Forbidden)
                } else if seen[&key] > 1 {
                    Some(Issue::Duplicate(seen[&key]))
                } else if e.state != RowState::Same && target != e.path && target.exists() && !old_paths.contains(&key) {
                    Some(Issue::Clash)
                } else {
                    None
                };
                if let Some(i) = issue {
                    e.state = RowState::Err(i);
                }
            }
        }
        let mut c = Counts::default();
        for e in &self.files {
            match e.state {
                RowState::Off => {}
                RowState::Same => c.same += 1,
                RowState::Ok => c.ok += 1,
                RowState::Warn(_) => c.warn += 1,
                RowState::Err(_) => c.err += 1,
            }
            if e.checked {
                c.checked += 1;
            }
        }
        self.counts = c;
        let dirs: HashSet<&Path> = self.files.iter().filter_map(|e| e.path.parent()).collect();
        self.folders = dirs.len();
        self.common_dir = if dirs.len() == 1 { dirs.into_iter().next().map(|d| d.to_path_buf()) } else { None };
    }

    fn move_checked(&mut self, up: bool) {
        let n = self.files.len();
        if up {
            for i in 1..n {
                if self.files[i].checked && !self.files[i - 1].checked {
                    self.files.swap(i, i - 1);
                }
            }
        } else {
            for i in (0..n.saturating_sub(1)).rev() {
                if self.files[i].checked && !self.files[i + 1].checked {
                    self.files.swap(i, i + 1);
                }
            }
        }
        self.sort = None;
        self.list_changed = true;
    }

    fn copy_list(&mut self, ctx: &egui::Context) {
        self.recompute();
        let t = self.t;
        let mut text = format!("{}\t{}\n", t.copy_before, t.copy_after);
        for e in &self.files {
            text.push_str(&format!("{}\t{}\n", e.old_name(), e.new_name));
        }
        ctx.copy_text(text);
        self.toast(ToastKind::Info, t.toast_copied, false);
    }

    /// The first problem that must stop a rename, as text.
    fn validate(&mut self) -> Result<(), String> {
        self.recompute();
        let t = self.t;
        if let Err(e) = &self.mask {
            return Err(mask_error_text(t, e));
        }
        if self.counts.checked == 0 {
            return Err(t.msg_none_checked.into());
        }
        if let Some(e) = self.files.iter().find(|e| matches!(e.state, RowState::Err(_))) {
            return Err(format!("{}: {}", e.new_name, self.state_text(e.state)));
        }
        Ok(())
    }

    fn state_text(&self, st: RowState) -> String {
        state_message(self.t, self.lang, st)
    }

    fn start_rename(&mut self) {
        if self.busy() {
            return;
        }
        if let Err(e) = self.validate() {
            self.toast(ToastKind::Err, e, false);
            return;
        }
        if self.counts.ok + self.counts.warn == 0 {
            return;
        }
        if !self.warning_shown {
            self.dialog = Dialog::BackupWarning;
        } else {
            self.begin_rename();
        }
    }

    fn begin_rename(&mut self) {
        let tag = now_seed() % 1_000_000;
        let items: Vec<JobItem> = self
            .files
            .iter()
            .enumerate()
            .filter(|(_, e)| e.checked && e.state.changes())
            .enumerate()
            .map(|(k, (i, e))| JobItem { entry: Some(i), from: e.path.clone(), to: e.path.with_file_name(&e.new_name), temp: e.path.with_file_name(format!(".joey-{tag}-{k}.tmp")) })
            .collect();
        if !items.is_empty() {
            self.job = Some(Job { undo: false, items, phase: 1, pos: 0, ok: Vec::new(), errors: Vec::new() });
        }
    }

    fn undo_last(&mut self) {
        if self.busy() {
            return;
        }
        let Some(batch) = self.history.last() else { return };
        let t = self.t;
        let news: HashSet<String> = batch.pairs.iter().map(|(n, _)| same_name_key(&n.to_string_lossy())).collect();
        for (new, old) in &batch.pairs {
            if !new.exists() {
                let msg = f(t.undo_missing, &[&new.display()]);
                self.dialog = Dialog::Message(t.undo_impossible.into(), msg);
                return;
            }
            if old.exists() && !news.contains(&same_name_key(&old.to_string_lossy())) && same_name_key(&old.to_string_lossy()) != same_name_key(&new.to_string_lossy()) {
                let msg = f(t.undo_taken, &[&old.display()]);
                self.dialog = Dialog::Message(t.undo_impossible.into(), msg);
                return;
            }
        }
        let tag = now_seed() % 1_000_000;
        let items = batch
            .pairs
            .iter()
            .enumerate()
            .map(|(k, (new, old))| JobItem { entry: self.files.iter().position(|e| &e.path == new), from: new.clone(), to: old.clone(), temp: new.with_file_name(format!(".joey-{tag}-{k}.tmp")) })
            .collect();
        self.job = Some(Job { undo: true, items, phase: 1, pos: 0, ok: Vec::new(), errors: Vec::new() });
        self.toasts.retain(|t| !t.undo);
    }

    /// Moves files until the time budget is used up. Returns true when the job is done.
    fn step_job(&mut self, budget: Duration) {
        let Some(job) = &mut self.job else { return };
        let started = Instant::now();
        let mut failure: Option<String> = None;
        while started.elapsed() < budget {
            if job.pos >= job.items.len() {
                if job.phase == 1 {
                    job.phase = 2;
                    job.pos = 0;
                    continue;
                }
                break;
            }
            let it = &job.items[job.pos];
            if job.phase == 1 {
                if let Err(e) = std::fs::rename(&it.from, &it.temp) {
                    failure = Some(f(self.t.rename_failed_text, &[&it.from.display(), &e]));
                    break;
                }
            } else {
                match std::fs::rename(&it.temp, &it.to) {
                    Ok(()) => job.ok.push(job.pos),
                    Err(e) => {
                        let _ = std::fs::rename(&it.temp, &it.from);
                        job.errors.push(format!("{}: {e}", it.from.display()));
                    }
                }
            }
            job.pos += 1;
        }
        if let Some(msg) = failure {
            // put everything moved so far back
            for it in job.items[..job.pos].iter().rev() {
                let _ = std::fs::rename(&it.temp, &it.from);
            }
            self.job = None;
            let t = self.t;
            self.toast(ToastKind::Err, t.toast_stopped, false);
            self.dialog = Dialog::Message(t.rename_failed_title.into(), msg);
            return;
        }
        if job.phase == 2 && job.pos >= job.items.len() {
            self.finish_job();
        }
    }

    fn finish_job(&mut self) {
        let Some(job) = self.job.take() else { return };
        let t = self.t;
        let stamp = Local::now().format("%Y.%m.%d %H:%M:%S").to_string();
        let mut log = Vec::new();
        let mut pairs = Vec::new();
        for &k in &job.ok {
            let it = &job.items[k];
            log.push(format!("{stamp}\t{}\t->\t{}{}", it.from.display(), it.to.display(), if job.undo { "\t(undo)" } else { "" }));
            pairs.push((it.to.clone(), it.from.clone()));
            if let Some(i) = it.entry.filter(|&i| i < self.files.len()) {
                if let Some(e) = load_entry(it.to.clone()) {
                    self.files[i] = Entry { checked: true, ..e };
                } else {
                    self.files[i].path = it.to.clone();
                }
            }
        }
        if self.shot_path.is_none() {
            store::append_log(&log);
        }
        self.list_changed = true;
        if job.undo {
            self.history.pop();
            self.toast(ToastKind::Ok, t.toast_undone, false);
        } else {
            self.seed = now_seed();
            if !pairs.is_empty() {
                self.history.push(Batch { time: Local::now().format("%H:%M").to_string(), pairs });
            }
            if job.errors.is_empty() {
                self.toast(ToastKind::Ok, pl(job.ok.len(), t.toast_renamed_one, t.toast_renamed_many), true);
            }
        }
        if !job.errors.is_empty() {
            self.toast(ToastKind::Err, pl(job.errors.len(), t.toast_errors_one, t.toast_errors_many), false);
            self.dialog = Dialog::Message(t.rename_failed_title.into(), format!("{}\n\n{}", t.rename_errors_text, job.errors.join("\n")));
        }
    }

    #[cfg(test)]
    fn run_job_blocking(&mut self) {
        while self.job.is_some() {
            self.step_job(Duration::from_secs(60));
        }
    }

    fn insert_into_mask(&mut self, text: &str) {
        let text = mask::translate(text, self.lang);
        let chars: Vec<char> = self.settings.mask.chars().collect();
        let at = self.mask_cursor.min(chars.len());
        let mut s: String = chars[..at].iter().collect();
        s.push_str(&text);
        s.extend(chars[at..].iter());
        self.settings.mask = s;
        self.mask_cursor = at + text.chars().count();
        self.pending_cursor = Some(self.mask_cursor);
    }

    fn preview_facts(&self) -> Option<&FileFacts> {
        self.files.iter().find(|e| e.checked).map(|e| &e.facts)
    }

    /// What a single placeholder gives for the first checked file (for the insert chips).
    fn sample(&self, part: &Part) -> Option<String> {
        let facts = self.preview_facts()?;
        let m = Mask { parts: vec![part.clone()], has_ext: false };
        let (v, miss) = m.apply(facts, &counter_text(self.settings.start, &self.settings), &mut Rng::new(self.seed), &self.settings);
        Some(if miss.any() { "—".into() } else { v })
    }

    fn load_preset(&mut self, name: &str) {
        let Some(m) = self.presets.get(name) else { return };
        let mut s = store::settings_from_map(m);
        s.mask = mask::translate(&s.mask, self.lang);
        self.settings = s.clone();
        self.preset_base = s;
        self.preset_name = Some(name.to_string());
        self.mask_cursor = usize::MAX;
        let t = self.t;
        self.toast(ToastKind::Info, f(t.toast_preset_loaded, &[&name]), false);
    }

    fn save_preset(&mut self, name: &str) {
        self.presets.insert(name.to_string(), store::settings_to_map(&self.settings));
        store::write_ini(store::MASKS_FILE, &self.presets);
        self.preset_name = Some(name.to_string());
        self.preset_base = self.settings.clone();
        let t = self.t;
        self.toast(ToastKind::Ok, f(t.toast_preset_saved, &[&name]), false);
    }

    fn preset_label(&self) -> String {
        if self.settings != self.preset_base {
            return self.t.unsaved_changes.into();
        }
        let n = self.preset_name.clone().unwrap_or_else(|| self.t.default_preset.into());
        if n.chars().count() > 22 { n.chars().take(21).collect::<String>() + "…" } else { n }
    }

    fn visible_rows(&self) -> Vec<usize> {
        (0..self.files.len())
            .filter(|&i| {
                let st = self.files[i].state;
                match self.filter {
                    Filter::All => true,
                    Filter::Changing => st.changes(),
                    Filter::Issues => st.is_issue(),
                }
            })
            .collect()
    }
}

// ====================================================================== UI

impl Joey {
    /// The logo as a texture with exactly as many pixels as `size` points need on this screen.
    fn logo_texture(&mut self, ctx: &egui::Context, size: f32) -> egui::TextureHandle {
        let px = (size * ctx.pixels_per_point()).round().max(1.0) as u32;
        self.logos
            .entry(px)
            .or_insert_with(|| {
                let img = egui::ColorImage::from_rgba_unmultiplied([px as usize, px as usize], &logo::rgba(px));
                ctx.load_texture(format!("joey-logo-{px}"), img, egui::TextureOptions::LINEAR)
            })
            .clone()
    }

    fn apply_theme(&mut self, ctx: &egui::Context) {
        let dark = match self.theme_pref {
            ThemePref::Light => false,
            ThemePref::Dark => true,
            ThemePref::System => ctx.system_theme() == Some(egui::Theme::Dark),
        };
        self.p = if dark { theme::DARK } else { theme::LIGHT };
        if self.applied != Some(self.p) {
            theme::apply(ctx, &self.p);
            self.applied = Some(self.p);
        }
    }

    fn shortcuts(&mut self, ctx: &egui::Context) {
        use egui::{Key, Modifiers};
        let typing = ctx.memory(|m| m.focused().is_some());
        let (folder, files, enter, f1, z) = ctx.input_mut(|i| {
            let folder = i.consume_key(Modifiers::COMMAND | Modifiers::SHIFT, Key::O);
            let files = i.consume_key(Modifiers::COMMAND, Key::O);
            (folder, files, i.consume_key(Modifiers::COMMAND, Key::Enter), i.consume_key(Modifiers::NONE, Key::F1), !typing && i.consume_key(Modifiers::COMMAND, Key::Z))
        });
        if self.busy() || !matches!(self.dialog, Dialog::None) {
            return;
        }
        if folder {
            self.pick_folder();
        } else if files {
            self.pick_files();
        }
        if enter {
            self.start_rename();
        }
        if f1 {
            self.dialog = Dialog::Reference;
        }
        if z {
            self.undo_last();
        }
    }

    // ------------------------------------------------------------------ header

    /// Opens a menu by name once (used by `--dialog settings` and friends for screenshots).
    fn maybe_open(&mut self, r: &egui::Response, name: &str) {
        if self.frame_no >= 3 && self.want_popup.as_deref() == Some(name) {
            self.want_popup = None;
            egui::Popup::open_id(&r.ctx, egui::Popup::default_response_id(r));
        }
    }

    fn header(&mut self, ui: &mut egui::Ui) {
        let p = self.p;
        let t = self.t;
        let busy = self.busy();
        ui.horizontal_centered(|ui| {
            let tex = self.logo_texture(ui.ctx(), 30.0);
            logo_image(ui, &tex, 30.0);
            ui.label(RichText::new("Joey").font(bold_font(16.0)).color(p.text));
            ui.add_space(14.0);
            let r = ui.add(Btn::new(&p, t.add_files).icon(ic::PLUS).enabled(!busy));
            if kit::tip(r, self.tooltips, t.tip_add_files).clicked() {
                self.pick_files();
            }
            let r = ui.add(Btn::new(&p, t.add_folder).icon(ic::FOLDER_PLUS).enabled(!busy));
            if kit::tip(r, self.tooltips, t.tip_add_folder).clicked() {
                self.pick_folder();
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let r = ui.add(Btn::icon_only(&p, ic::GEAR_SIX));
                let r = kit::tip(r, self.tooltips, t.tip_settings);
                self.maybe_open(&r, "settings");
                egui::Popup::menu(&r).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).width(320.0).show(|ui| self.settings_menu(ui));
                let r = ui.add(Btn::icon_only(&p, ic::QUESTION));
                let r = kit::tip(r, self.tooltips, t.tip_help);
                self.maybe_open(&r, "help");
                egui::Popup::menu(&r).width(300.0).show(|ui| self.help_menu(ui));
                let r = ui.add(Btn::icon_only(&p, ic::CLOCK_COUNTER_CLOCKWISE));
                let r = kit::tip(r, self.tooltips, t.tip_history);
                self.maybe_open(&r, "history");
                self.history_popup = Some(egui::Popup::default_response_id(&r));
                egui::Popup::menu(&r).width(300.0).show(|ui| self.history_menu(ui));
            });
        });
    }

    fn settings_menu(&mut self, ui: &mut egui::Ui) {
        let p = self.p;
        let t = self.t;
        kit::menu_heading(ui, &p, t.settings);
        let row = |ui: &mut egui::Ui, label: &str, add: &mut dyn FnMut(&mut egui::Ui)| {
            ui.horizontal(|ui| {
                ui.set_min_height(34.0);
                ui.add_space(10.0);
                ui.label(RichText::new(label).color(p.text));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.add_space(6.0);
                    add(ui);
                });
            });
        };
        let mut lang = self.lang;
        row(ui, t.language, &mut |ui| {
            kit::segmented(ui, &p, &[seg(Lang::De, "Deutsch"), seg(Lang::En, "English")], &mut lang, true);
        });
        if lang != self.lang {
            self.set_lang(lang);
        }
        let mut th = self.theme_pref;
        row(ui, t.appearance, &mut |ui| {
            kit::segmented(ui, &p, &[seg(ThemePref::Dark, t.theme_dark), seg(ThemePref::Light, t.theme_light), seg(ThemePref::System, t.theme_system)], &mut th, true);
        });
        if th != self.theme_pref {
            self.theme_pref = th;
            self.save_state();
        }
        // nearest of the four list sizes (older settings may hold any value)
        let mut size = LIST_SIZES.iter().rev().copied().min_by_key(|s| (*s as f32 - self.list_font).abs() as u32).unwrap_or(14);
        row(ui, t.list_text_size, &mut |ui| {
            let items: Vec<_> = LIST_SIZES.iter().rev().zip([17.0, 15.0, 13.0, 11.0]).map(|(&s, glyph)| seg(s, "A").size(glyph)).collect();
            // right-to-left row: give the items largest first so they read small → large
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                let items: Vec<_> = items.into_iter().rev().collect();
                kit::segmented(ui, &p, &items, &mut size, true);
            });
        });
        self.list_font = size as f32;
        let mut tips = self.tooltips;
        row(ui, t.show_tooltips, &mut |ui| {
            kit::switch(ui, &p, &mut tips);
        });
        self.tooltips = tips;
        let mut top = self.topmost;
        row(ui, t.keep_on_top, &mut |ui| {
            kit::switch(ui, &p, &mut top);
        });
        self.topmost = top;
        kit::hsep(ui, &p);
        if kit::menu_item(ui, &p, Some(ic::FOLDER_OPEN), t.open_data_folder, None, None).clicked() {
            store::open_with_system(&store::data_dir());
            ui.close();
        }
        if kit::menu_item(ui, &p, Some(ic::FILE_TEXT), t.open_log, None, None).clicked() {
            self.open_log();
            ui.close();
        }
        if kit::menu_item(ui, &p, Some(ic::TRASH), t.clear_log, None, Some(p.err)).clicked() {
            self.dialog = Dialog::ClearLog;
            ui.close();
        }
    }

    fn open_log(&mut self) {
        let path = store::path(store::LOG_FILE);
        if path.exists() {
            store::open_with_system(&path);
        } else {
            let t = self.t;
            self.toast(ToastKind::Info, t.toast_no_log, false);
        }
    }

    fn help_menu(&mut self, ui: &mut egui::Ui) {
        let p = self.p;
        let t = self.t;
        kit::menu_heading(ui, &p, t.how_it_works);
        for (i, s) in [t.step1, t.step2, t.step3].iter().enumerate() {
            ui.horizontal(|ui| {
                ui.add_space(10.0);
                ui.label(RichText::new(format!("{}.", i + 1)).font(bold_font(13.5)).color(p.accent_text));
                ui.add(egui::Label::new(RichText::new(*s).color(p.text)).wrap());
            });
        }
        kit::hsep(ui, &p);
        if kit::menu_item(ui, &p, Some(ic::BRACKETS_SQUARE), t.placeholder_reference, Some("F1"), None).clicked() {
            self.dialog = Dialog::Reference;
            ui.close();
        }
        if kit::menu_item(ui, &p, Some(ic::KEYBOARD), t.keyboard_shortcuts, None, None).clicked() {
            self.dialog = Dialog::Shortcuts;
            ui.close();
        }
        kit::hsep(ui, &p);
        if kit::menu_item(ui, &p, Some(ic::INFO), t.about_joey, Some(concat!("v", env!("CARGO_PKG_VERSION"))), None).clicked() {
            self.dialog = Dialog::About;
            ui.close();
        }
    }

    fn history_menu(&mut self, ui: &mut egui::Ui) {
        let p = self.p;
        let t = self.t;
        kit::menu_heading(ui, &p, t.rename_history);
        if self.history.is_empty() {
            ui.horizontal(|ui| {
                ui.add_space(10.0);
                ui.add(egui::Label::new(RichText::new(t.history_empty).color(p.text3)).wrap());
            });
        }
        let last = self.history.len().saturating_sub(1);
        let mut undo = false;
        for (i, b) in self.history.iter().enumerate().rev() {
            ui.horizontal(|ui| {
                ui.set_min_height(38.0);
                ui.add_space(10.0);
                ui.vertical(|ui| {
                    ui.label(RichText::new(f(t.history_time, &[&b.time])).color(p.text));
                    ui.label(RichText::new(pl(b.pairs.len(), t.history_one, t.history_many)).font(font(12.0)).color(p.text3));
                });
                if i == last {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.add_space(6.0);
                        if ui.add(Btn::new(&p, t.undo).icon(ic::ARROW_COUNTER_CLOCKWISE).small().enabled(!self.job.is_some())).clicked() {
                            undo = true;
                        }
                    });
                }
            });
        }
        if undo {
            self.undo_last();
            ui.close();
        }
        kit::hsep(ui, &p);
        if kit::menu_item(ui, &p, Some(ic::FILE_TEXT), t.open_full_log, None, None).clicked() {
            self.open_log();
            ui.close();
        }
    }

    // ------------------------------------------------------------------ file list

    fn list_card(&mut self, ui: &mut egui::Ui, hovering: bool) {
        let p = self.p;
        let r = kit::card(&p).show(ui, |ui| {
            ui.set_min_size(ui.available_size());
            if self.files.is_empty() {
                self.empty_state(ui, hovering);
                return;
            }
            egui::Panel::top("list_bar")
                .resizable(false)
                .show_separator_line(true)
                .frame(egui::Frame::NONE.inner_margin(Margin { left: 14, right: 10, top: 8, bottom: 8 }))
                .show(ui, |ui| self.list_bar(ui));
            egui::CentralPanel::default().frame(egui::Frame::NONE).show(ui, |ui| self.file_table(ui));
        });
        if hovering && !self.files.is_empty() {
            let rect = r.response.rect;
            let pt = ui.painter();
            pt.rect(rect, CornerRadius::same(10), p.accent_soft.gamma_multiply(0.85), Stroke::new(2.0, p.accent), egui::StrokeKind::Inside);
            pt.text(rect.center(), Align2::CENTER_CENTER, format!("{}  {}", ic::UPLOAD_SIMPLE, self.t.drop_overlay), bold_font(18.0), p.accent_text);
        }
    }

    fn list_bar(&mut self, ui: &mut egui::Ui) {
        let p = self.p;
        let t = self.t;
        let c = self.counts;
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                let files = pl(self.files.len(), t.files_one, t.files_many);
                ui.label(RichText::new(format!("{files} · {}", f(t.checked_count, &[&c.checked]))).font(bold_font(14.0)).color(p.text));
                let sub = match &self.common_dir {
                    Some(d) => f(t.in_folder, &[&d.display()]),
                    None => f(t.in_folders, &[&self.folders]),
                };
                let g = kit::line(ui, &sub, font(12.0), p.text3, 300.0);
                let (r, _) = ui.allocate_exact_size(g.size(), Sense::hover());
                ui.painter().galley(r.min, g, p.text3);
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let tips = self.tooltips;
                let r = ui.add(Btn::icon_only(&p, ic::TRASH).small());
                if kit::tip(r, tips, t.tip_clear).clicked() {
                    self.files.clear();
                    self.list_changed = true;
                    self.toast(ToastKind::Info, t.toast_cleared, false);
                }
                let r = ui.add(Btn::icon_only(&p, ic::COPY).small());
                if kit::tip(r, tips, t.tip_copy).clicked() {
                    let ctx = ui.ctx().clone();
                    self.copy_list(&ctx);
                }
                let r = ui.add(Btn::icon_only(&p, ic::ARROW_DOWN).small());
                if kit::tip(r, tips, t.tip_down).clicked() {
                    self.move_checked(false);
                }
                let r = ui.add(Btn::icon_only(&p, ic::ARROW_UP).small());
                if kit::tip(r, tips, t.tip_up).clicked() {
                    self.move_checked(true);
                }
                let (sr, _) = ui.allocate_exact_size(Vec2::new(9.0, 20.0), Sense::hover());
                ui.painter().vline(sr.center().x, sr.y_range(), Stroke::new(1.0, p.border));
                let items = [
                    seg(Filter::Issues, t.filter_issues).count(c.warn + c.err, c.err > 0),
                    seg(Filter::Changing, t.filter_changing).count(c.ok + c.warn, false),
                    seg(Filter::All, t.filter_all).count(self.files.len(), false),
                ];
                // right-to-left layout: give the items in reverse so they read left to right
                let mut fl = self.filter;
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                    let items: Vec<_> = items.into_iter().rev().collect();
                    kit::segmented(ui, &p, &items, &mut fl, true);
                });
                self.filter = fl;
            });
        });
    }

    fn file_table(&mut self, ui: &mut egui::Ui) {
        let p = self.p;
        let t = self.t;
        let visible = self.visible_rows();
        let row_h = (self.list_font + 19.0).max(30.0);
        let lf = font(self.list_font);
        let show_dir = self.folders > 1;
        let mut clicked_sort = None;
        let mut toggle: Option<usize> = None;
        let mut all_click: Option<Tri> = None;
        let mut invert = false;
        let tips = self.tooltips;
        let lang = self.lang;
        let nc = self.counts.checked;
        let all_state = if nc == 0 { Tri::Off } else if nc == self.files.len() { Tri::On } else { Tri::Mixed };
        let mut date_pick = None;

        let mut tb = TableBuilder::new(ui)
            .id_salt("files")
            .striped(false)
            .sense(Sense::click())
            .auto_shrink([false, false])
            .cell_layout(Layout::left_to_right(Align::Center))
            .column(Column::exact(36.0))
            .column(Column::exact(30.0))
            .column(Column::remainder().at_least(120.0).clip(true))
            .column(Column::exact(24.0))
            .column(Column::remainder().at_least(150.0).clip(true));
        if show_dir {
            tb = tb.column(Column::initial(170.0).at_least(60.0).clip(true).resizable(true));
        }
        tb = tb.column(Column::exact(84.0)).column(Column::exact(150.0));
        let files = &mut self.files;
        let date_col = self.date_col;
        let me_sort = self.sort;
        tb.header(34.0, |mut h| {
            h.col(|ui| {
                ui.add_space(8.0);
                let r = kit::check(ui, &p, all_state);
                let r = kit::tip(r, tips, t.tip_check_all);
                if r.clicked() {
                    all_click = Some(all_state);
                }
                r.context_menu(|ui| {
                    if kit::menu_item(ui, &p, None, t.check_all, None, None).clicked() {
                        all_click = Some(Tri::Off);
                        ui.close();
                    }
                    if kit::menu_item(ui, &p, None, t.check_none, None, None).clicked() {
                        all_click = Some(Tri::On);
                        ui.close();
                    }
                    if kit::menu_item(ui, &p, None, t.invert_selection, None, None).clicked() {
                        invert = true;
                        ui.close();
                    }
                });
            });
            h.col(|_| {});
            let hc = |ui: &mut egui::Ui, title: &str, col: SortCol, right: bool, out: &mut Option<SortCol>| {
                let arrow = match me_sort {
                    Some((c, true)) if c == col => format!(" {}", ic::CARET_UP),
                    Some((c, false)) if c == col => format!(" {}", ic::CARET_DOWN),
                    _ => String::new(),
                };
                let text = format!("{}{arrow}", title.to_uppercase());
                let layout = if right { Layout::right_to_left(Align::Center) } else { Layout::left_to_right(Align::Center) };
                ui.with_layout(layout, |ui| {
                    let r = ui.add(egui::Label::new(RichText::new(text).font(bold_font(11.5)).color(p.text2)).sense(Sense::click()).selectable(false));
                    if r.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                        *out = Some(col);
                    }
                });
            };
            h.col(|ui| hc(ui, t.col_original, SortCol::Old, false, &mut clicked_sort));
            h.col(|_| {});
            h.col(|ui| hc(ui, t.col_new, SortCol::New, false, &mut clicked_sort));
            if show_dir {
                h.col(|ui| hc(ui, t.col_folder, SortCol::Dir, false, &mut clicked_sort));
            }
            h.col(|ui| hc(ui, t.col_size, SortCol::Size, true, &mut clicked_sort));
            h.col(|ui| {
                let arrow = match me_sort {
                    Some((SortCol::Date, true)) => format!(" {}", ic::CARET_UP),
                    Some((SortCol::Date, false)) => format!(" {}", ic::CARET_DOWN),
                    _ => String::new(),
                };
                let text = format!("{}{arrow} {}", src_label(t, date_col).to_uppercase(), ic::CARET_DOWN);
                let r = ui.add(egui::Label::new(RichText::new(text).font(bold_font(11.5)).color(p.text2)).sense(Sense::click()).selectable(false));
                let r = kit::tip(r.on_hover_cursor(egui::CursorIcon::PointingHand), tips, t.tip_date_col);
                egui::Popup::menu(&r).width(200.0).show(|ui| {
                    kit::menu_heading(ui, &p, t.date_column);
                    for s in [Src::Taken, Src::Modified, Src::Created] {
                        let mark = if s == date_col { Some(ic::CHECK) } else { None };
                        if kit::menu_item(ui, &p, mark.or(Some(" ")), src_label(t, s), None, None).clicked() {
                            date_pick = Some(s);
                            ui.close();
                        }
                    }
                    kit::hsep(ui, &p);
                    if kit::menu_item(ui, &p, Some(ic::SORT_ASCENDING), t.sort_by_date, None, None).clicked() {
                        clicked_sort = Some(SortCol::Date);
                        ui.close();
                    }
                });
            });
        })
        .body(|body| {
            body.rows(row_h, visible.len(), |mut row| {
                let i = visible[row.index()];
                let e = &files[i];
                let st = e.state;
                let off = st == RowState::Off;
                let mut cb_clicked = false;
                row.col(|ui| {
                    ui.add_space(8.0);
                    if kit::check(ui, &p, if e.checked { Tri::On } else { Tri::Off }).clicked() {
                        cb_clicked = true;
                    }
                });
                row.col(|ui| {
                    let (fg, bg, icon) = match st {
                        RowState::Off => (p.text3, Color32::TRANSPARENT, ""),
                        RowState::Same => (p.text3, p.bg, ic::EQUALS),
                        RowState::Ok => (p.ok, p.ok_soft, ic::CHECK),
                        RowState::Warn(_) => (p.warn, p.warn_soft, ic::WARNING),
                        RowState::Err(_) => (p.err, p.err_soft, ic::X),
                    };
                    if !off {
                        let r = kit::status_dot(ui, fg, bg, icon);
                        let msg = state_message(t, lang, st);
                        r.on_hover_text(msg);
                    }
                });
                let old = e.old_name();
                row.col(|ui| {
                    ui.label(RichText::new(kit::file_icon(&e.facts.ext)).font(font(lf.size + 1.0)).color(p.text3));
                    cell_text(ui, &old, lf.clone(), if off { p.text3 } else { p.text2 }, 0.0).on_hover_text(&old);
                });
                row.col(|ui| {
                    ui.label(RichText::new(ic::ARROW_RIGHT).font(font(13.0)).color(p.text3));
                });
                row.col(|ui| {
                    let (txt, color, b) = match st {
                        RowState::Off => (old.as_str(), p.text3, Some((t.badge_skipped, p.text3, p.bg))),
                        RowState::Same => (e.new_name.as_str(), p.text3, Some((t.badge_unchanged, p.text3, p.bg))),
                        RowState::Ok => (e.new_name.as_str(), p.text, None),
                        RowState::Warn(_) => (e.new_name.as_str(), p.text, Some((t.badge_missing, p.warn, p.warn_soft))),
                        RowState::Err(Issue::Mask) => (e.new_name.as_str(), p.err, None),
                        RowState::Err(_) => (e.new_name.as_str(), p.err, Some((t.badge_conflict, p.err, p.err_soft))),
                    };
                    let reserve = b.map(|(bt, _, _)| ui.painter().layout_no_wrap(bt.to_string(), bold_font(11.0), p.text).size().x + 22.0).unwrap_or(0.0);
                    let fnt = if matches!(st, RowState::Ok | RowState::Warn(_) | RowState::Err(_)) { egui::FontId::new(lf.size, theme::bold()) } else { lf.clone() };
                    cell_text(ui, txt, fnt, color, reserve).on_hover_text(txt);
                    if let Some((bt, fg, bg)) = b {
                        badge(ui, bt, fg, bg);
                    }
                });
                if show_dir {
                    row.col(|ui| {
                        let d = e.path.parent().map(|p| p.display().to_string()).unwrap_or_default();
                        cell_text(ui, &d, lf.clone(), p.text2, 0.0).on_hover_text(&d);
                    });
                }
                row.col(|ui| {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(RichText::new(fmt_size(e.size)).font(lf.clone()).color(if off { p.text3 } else { p.text2 }));
                    });
                });
                row.col(|ui| {
                    let d = date_of(e, date_col);
                    match d {
                        Some(_) => ui.label(RichText::new(fmt_dt(&d)).font(lf.clone()).color(if off { p.text3 } else { p.text2 })),
                        None => ui.label(RichText::new("—").font(lf.clone()).color(p.text3)),
                    };
                });
                if cb_clicked || row.response().clicked() {
                    toggle = Some(i);
                }
            });
        });
        if visible.is_empty() {
            let rect = ui.max_rect();
            ui.painter().text(rect.center(), Align2::CENTER_CENTER, t.nothing_for_filter, font(14.0), p.text3);
        }
        if let Some(i) = toggle {
            self.files[i].checked = !self.files[i].checked;
            self.list_changed = true;
        }
        if let Some(prev) = all_click {
            let to = prev != Tri::On;
            self.files.iter_mut().for_each(|e| e.checked = to);
            self.list_changed = true;
        }
        if invert {
            self.files.iter_mut().for_each(|e| e.checked = !e.checked);
            self.list_changed = true;
        }
        if let Some(s) = date_pick {
            self.date_col = s;
            if matches!(self.sort, Some((SortCol::Date, _))) {
                self.apply_sort();
            }
        }
        if let Some(c) = clicked_sort {
            self.sort = match self.sort {
                Some((old, asc)) if old == c => Some((c, !asc)),
                _ => Some((c, true)),
            };
            self.apply_sort();
        }
    }

    fn empty_state(&mut self, ui: &mut egui::Ui, hovering: bool) {
        let p = self.p;
        let t = self.t;
        let rect = ui.available_rect_before_wrap().shrink(22.0);
        ui.painter().rect_filled(rect, CornerRadius::same(12), if hovering { p.accent_soft } else { p.surface2 });
        let stroke = if hovering { Stroke::new(2.0, p.accent) } else { Stroke::new(1.5, p.border_strong) };
        kit::dashed_rect(ui, rect, stroke);
        let busy = self.busy();
        let mut add_files = false;
        let mut add_folder = false;
        ui.scope_builder(egui::UiBuilder::new().max_rect(rect).layout(Layout::top_down(Align::Center)), |ui| {
            ui.add_space((rect.height() - 210.0).max(0.0) / 2.0);
            let (r, _) = ui.allocate_exact_size(Vec2::splat(60.0), Sense::hover());
            ui.painter().circle_filled(r.center(), 30.0, p.accent_soft);
            ui.painter().text(r.center(), Align2::CENTER_CENTER, ic::UPLOAD_SIMPLE, font(28.0), p.accent);
            ui.add_space(8.0);
            ui.label(RichText::new(t.drop_title).font(bold_font(18.0)).color(p.text));
            ui.add_space(2.0);
            ui.add(egui::Label::new(RichText::new(t.drop_text).color(p.text2)).wrap());
            ui.add_space(12.0);
            let b1 = Btn::new(&p, t.add_files).icon(ic::PLUS).primary().enabled(!busy);
            let b2 = Btn::new(&p, t.add_folder).icon(ic::FOLDER_PLUS).enabled(!busy);
            let w = b1.size(ui).x + b2.size(ui).x + 8.0;
            ui.horizontal(|ui| {
                ui.add_space((ui.available_width() - w).max(0.0) / 2.0);
                add_files = ui.add(b1).clicked();
                add_folder = ui.add(b2).clicked();
            });
        });
        if add_files {
            self.pick_files();
        }
        if add_folder {
            self.pick_folder();
        }
    }

    // ------------------------------------------------------------------ rules panel

    fn rules_card(&mut self, ui: &mut egui::Ui) {
        let p = self.p;
        kit::card(&p).show(ui, |ui| {
            ui.set_min_size(ui.available_size());
            egui::Panel::top("rules_head")
                .resizable(false)
                .show_separator_line(true)
                .frame(egui::Frame::NONE.inner_margin(Margin { left: 16, right: 10, top: 9, bottom: 9 }))
                .show(ui, |ui| self.rules_head(ui));
            egui::Panel::bottom("rules_foot")
                .resizable(false)
                .show_separator_line(true)
                .frame(egui::Frame::new().fill(p.surface2).inner_margin(Margin::same(12)).corner_radius(CornerRadius { nw: 0, ne: 0, sw: 9, se: 9 }))
                .show(ui, |ui| self.footer(ui));
            egui::CentralPanel::default().frame(egui::Frame::NONE).show(ui, |ui| {
                egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                    egui::Frame::NONE.inner_margin(Margin::same(10)).show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 8.0;
                        let busy = self.busy();
                        ui.add_enabled_ui(!busy, |ui| self.sections(ui));
                    });
                });
            });
        });
    }

    fn rules_head(&mut self, ui: &mut egui::Ui) {
        let p = self.p;
        let t = self.t;
        ui.horizontal(|ui| {
            ui.set_min_height(30.0);
            ui.label(RichText::new(t.rename_rules).font(bold_font(15.0)).color(p.text));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let label = format!("{}  {}", self.preset_label(), ic::CARET_DOWN);
                let r = ui.add(Btn::new(&p, &label).icon(ic::BOOKMARK_SIMPLE).small().enabled(!self.busy()));
                let r = kit::tip(r, self.tooltips, t.tip_presets);
                self.maybe_open(&r, "presets");
                egui::Popup::menu(&r).width(280.0).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).show(|ui| self.presets_menu(ui));
            });
        });
    }

    fn presets_menu(&mut self, ui: &mut egui::Ui) {
        let p = self.p;
        let t = self.t;
        kit::menu_heading(ui, &p, t.presets);
        let def_mask = mask::default_mask(self.lang);
        if kit::menu_item(ui, &p, Some(if self.preset_name.is_none() { ic::CHECK } else { " " }), t.default_preset, Some(&def_mask), None).clicked() {
            self.settings = Settings::default_for(self.lang);
            self.preset_base = self.settings.clone();
            self.preset_name = None;
            self.mask_cursor = usize::MAX;
            ui.close();
        }
        let names: Vec<String> = self.presets.keys().cloned().collect();
        let mut load = None;
        let mut delete = None;
        for n in &names {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                let cur = self.preset_name.as_deref() == Some(n.as_str());
                let w = ui.available_width() - 30.0;
                ui.allocate_ui(Vec2::new(w, 30.0), |ui| {
                    if kit::menu_item(ui, &p, Some(if cur { ic::CHECK } else { " " }), n, None, None).clicked() {
                        load = Some(n.clone());
                    }
                });
                let r = ui.add(Btn::icon_only(&p, ic::TRASH).small().color(p.text3));
                if kit::tip(r, self.tooltips, t.delete).clicked() {
                    delete = Some(n.clone());
                }
            });
        }
        if let Some(n) = load {
            self.load_preset(&n);
            ui.close();
        }
        if let Some(n) = delete {
            self.dialog = Dialog::ConfirmDeletePreset(n);
            ui.close();
        }
        kit::hsep(ui, &p);
        if kit::menu_item(ui, &p, Some(ic::FLOPPY_DISK), t.save_rules_as, None, None).clicked() {
            self.dialog = Dialog::SavePreset(self.preset_name.clone().unwrap_or_default());
            ui.close();
        }
    }

    fn sections(&mut self, ui: &mut egui::Ui) {
        let t = self.t;
        let (uses_num, uses_rnd, mask_ok) = match &self.mask {
            Ok(m) => (m.uses_counter(), m.uses_random(), true),
            Err(_) => (false, false, false),
        };
        let lang = self.lang;
        // Pattern
        let sum = self.settings.mask.clone();
        self.section(ui, Sec::Pattern, ic::BRACKETS_SQUARE, t.sec_pattern, sum, true, true, None, Self::pattern_body);
        if uses_rnd {
            let s = &self.settings;
            let sum = [s.rnd_upper.then_some("A–Z"), s.rnd_lower.then_some("a–z"), s.rnd_digits.then_some("0–9"), s.rnd_extra.then_some(s.rnd_extra_chars.as_str())].into_iter().flatten().collect::<Vec<_>>().join(" · ");
            self.section(ui, Sec::Random, ic::DICE_FIVE, t.sec_random, sum, false, true, None, Self::random_body);
        }
        let seq = self.counter_sequence();
        let sum = if uses_num || !mask_ok { seq } else { f(t.not_in_pattern, &[&token(Part::Counter, lang)]) };
        self.section(ui, Sec::Counter, ic::HASH, t.sec_counter, sum, true, uses_num, None, Self::counter_body);
        let nr = self.settings.replaces.iter().filter(|r| !r.search.is_empty()).count();
        let sum = if !self.settings.replace_on { t.off.to_string() } else if nr == 0 { t.no_rules_yet.to_string() } else { pl(nr, t.rules_one, t.rules_many) };
        let on = self.settings.replace_on;
        self.section(ui, Sec::Replace, ic::ARROWS_LEFT_RIGHT, t.sec_replace, sum, false, on && nr > 0, Some(on), Self::replace_body);
        let sum = case_label(t, self.settings.case).to_string();
        self.section(ui, Sec::Case, ic::TEXT_AA, t.sec_case, sum, false, self.settings.case != LetterCase::Keep, None, Self::case_body);
    }

    fn counter_sequence(&self) -> String {
        let s = &self.settings;
        (0..3).map(|i| counter_text(s.start + i * s.step, s).replace(' ', "␣")).collect::<Vec<_>>().join(", ") + " …"
    }

    /// One rule section: a header (icon, title, summary, optional switch, chevron) and a body.
    #[allow(clippy::too_many_arguments)]
    fn section(&mut self, ui: &mut egui::Ui, sec: Sec, icon: &str, title: &str, summary: String, summary_mono: bool, active: bool, switch: Option<bool>, body: fn(&mut Self, &mut egui::Ui)) {
        let p = self.p;
        let open = self.open.contains(&sec);
        egui::Frame::new().fill(p.surface).stroke(Stroke::new(1.0, p.border)).corner_radius(CornerRadius::same(9)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            let w = ui.available_width();
            let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 46.0), Sense::click());
            if resp.hovered() {
                ui.painter().rect_filled(rect, CornerRadius::same(9), p.hover);
            }
            let pt = ui.painter();
            let tile = egui::Rect::from_min_size(rect.left_center() + Vec2::new(10.0, -13.0), Vec2::splat(26.0));
            pt.rect_filled(tile, CornerRadius::same(7), if active { p.accent_soft } else { p.bg });
            pt.text(tile.center(), Align2::CENTER_CENTER, icon, font(15.0), if active { p.accent_text } else { p.text2 });
            let tg = pt.layout_no_wrap(title.to_string(), bold_font(14.0), p.text);
            let tx = tile.right() + 10.0;
            let title_w = tg.size().x;
            pt.galley(egui::pos2(tx, rect.center().y - tg.size().y / 2.0), tg, p.text);
            let mut right = rect.right() - 10.0;
            pt.text(egui::pos2(right, rect.center().y), Align2::RIGHT_CENTER, if open { ic::CARET_UP } else { ic::CARET_DOWN }, font(14.0), p.text3);
            right -= 24.0;
            let mut switched = None;
            if let Some(mut on) = switch {
                let sr = egui::Rect::from_min_size(egui::pos2(right - 32.0, rect.center().y - 9.0), Vec2::new(32.0, 18.0));
                let r = kit::switch_at(ui, &p, sr, ui.scope_id().with(("sec-switch", sec)), &mut on);
                let r = kit::tip(r, self.tooltips, self.t.tip_replace_switch);
                if r.clicked() {
                    switched = Some(on);
                }
                right = sr.left() - 10.0;
            }
            if !open {
                let max_w = right - (tx + title_w + 16.0);
                if max_w > 20.0 {
                    let fnt = if summary_mono { mono(12.0) } else { font(12.5) };
                    let g = kit::line(ui, &summary, fnt, p.text3, max_w);
                    ui.painter().galley(egui::pos2(right - g.size().x, rect.center().y - g.size().y / 2.0), g, p.text3);
                }
            }
            if let Some(on) = switched {
                if sec == Sec::Replace {
                    self.settings.replace_on = on;
                    if on {
                        self.open.insert(sec);
                        if self.settings.replaces.is_empty() {
                            self.settings.replaces.push(Default::default());
                        }
                    }
                }
            } else if resp.clicked() {
                if open {
                    self.open.remove(&sec);
                } else {
                    self.open.insert(sec);
                }
            }
            if self.open.contains(&sec) {
                egui::Frame::NONE.inner_margin(Margin { left: 12, right: 12, top: 0, bottom: 12 }).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    body(self, ui);
                });
            }
        });
    }

    fn pattern_body(&mut self, ui: &mut egui::Ui) {
        let p = self.p;
        let t = self.t;
        let lang = self.lang;
        let id = egui::Id::unique("joey_mask");
        let mut layouter = move |ui: &egui::Ui, buf: &dyn egui::TextBuffer, w: f32| {
            let mut job = kit::mask_job(buf.as_str(), &p, 14.0);
            job.wrap.max_width = w;
            ui.painter().layout_job(job)
        };
        let resp = ui.add(
            egui::TextEdit::multiline(&mut self.settings.mask)
                .desired_rows(1)
                .return_key(None)
                .id(id)
                .font(mono(14.0))
                .desired_width(f32::INFINITY)
                .margin(Vec2::new(10.0, 9.0))
                .layouter(&mut layouter),
        );
        if let Some(mut st) = egui::TextEdit::load_state(ui.ctx(), id) {
            if let Some(c) = self.pending_cursor.take() {
                st.cursor.set_char_range(Some(egui::text::CCursorRange::one(egui::text::CCursor::new(c))));
                st.store(ui.ctx(), id);
                resp.request_focus();
            } else if let Some(r) = st.cursor.char_range()
                && (resp.has_focus() || resp.lost_focus()) {
                    self.mask_cursor = r.primary.index.0;
                }
        } else if self.pending_cursor.take().is_some() {
            resp.request_focus();
        }
        if self.settings.mask.contains(['\n', '\r']) {
            self.settings.mask = self.settings.mask.replace(['\n', '\r'], "");
        }
        if resp.changed()
            && let Some(r) = egui::TextEdit::load_state(ui.ctx(), id).and_then(|s| s.cursor.char_range()) {
                self.mask_cursor = r.primary.index.0;
            }
        // validation
        ui.add_space(2.0);
        let ext_tok = token(Part::Ext, lang);
        let mut fix_ext = false;
        ui.horizontal(|ui| {
            let (icon, color, text) = match &self.mask {
                Err(e) => (ic::X, p.err, mask_error_text(t, e)),
                Ok(m) if !m.has_ext => (ic::WARNING, p.warn, f(t.valid_noext, &[&ext_tok])),
                Ok(_) => (ic::CHECK, p.ok, t.valid_ok.to_string()),
            };
            ui.label(RichText::new(icon).font(font(14.0)).color(color));
            let noext = matches!(&self.mask, Ok(m) if !m.has_ext);
            let w = ui.available_width() - if noext { 92.0 } else { 0.0 };
            ui.allocate_ui(Vec2::new(w, 20.0), |ui| {
                ui.add(egui::Label::new(RichText::new(text).font(font(13.0)).color(color)).wrap());
            });
            if noext {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    fix_ext = ui.add(Btn::new(&p, &f(t.add_ext_btn, &[&ext_tok])).small()).clicked();
                });
            }
        });
        if fix_ext {
            let m = self.settings.mask.trim_end_matches('.').to_string();
            self.settings.mask = format!("{m}.{ext_tok}");
            self.mask_cursor = usize::MAX;
        }
        // example
        if let Some(e) = self.files.iter().find(|e| e.checked) {
            let old = e.old_name();
            let new = e.new_name.clone();
            egui::Frame::new().fill(p.surface2).stroke(Stroke::new(1.0, p.border)).corner_radius(CornerRadius::same(7)).inner_margin(Margin::symmetric(10, 7)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    let half = (ui.available_width() - 30.0) / 2.0;
                    let g = kit::line(ui, &old, mono(12.5), p.text2, half);
                    let (r, _) = ui.allocate_exact_size(g.size(), Sense::hover());
                    ui.painter().galley(r.min, g, p.text2);
                    ui.label(RichText::new(ic::ARROW_RIGHT).color(p.text3));
                    let w = ui.available_width();
                    let g = kit::line(ui, &new, egui::FontId::new(12.5, egui::FontFamily::Monospace), p.text, w);
                    let (r, _) = ui.allocate_exact_size(g.size(), Sense::hover());
                    ui.painter().galley(r.min, g, p.text);
                });
            });
        }
        // insert picker
        ui.add_space(4.0);
        kit::field_label(ui, &p, t.insert_at_cursor);
        let mut cat = self.cat;
        kit::segmented(ui, &p, &[seg(Cat::File, t.cat_file), seg(Cat::Date, t.cat_date), seg(Cat::Number, t.cat_number), seg(Cat::Snippets, t.cat_snippets)], &mut cat, true);
        self.cat = cat;
        if cat == Cat::Date {
            let mut src = self.date_src;
            kit::segmented(ui, &p, &[seg(Src::Modified, t.src_modified), seg(Src::Created, t.src_created), seg(Src::Taken, t.src_taken)], &mut src, true);
            self.date_src = src;
        }
        let parts: Vec<(&str, Part)> = match cat {
            Cat::File => vec![(t.tok_name, Part::Name(None)), (t.tok_ext, Part::Ext), (t.tok_dir, Part::Dir(None)), (t.tok_name_part, Part::Name(Some((1, Some(4)))))],
            Cat::Date => TimePart::ALL.iter().map(|&tp| (time_label(t, tp), Part::Time(self.date_src, tp))).collect(),
            Cat::Number => vec![(t.tok_counter, Part::Counter), (t.tok_width, Part::Width), (t.tok_height, Part::Height), (t.tok_random, Part::Random(8))],
            Cat::Snippets => Vec::new(),
        };
        let mut insert: Option<String> = None;
        let mut snippet_action: Option<Dialog> = None;
        let mut delete_snippet = None;
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
            for (label, part) in &parts {
                let tok = token(part.clone(), lang);
                let v = self.sample(part);
                let r = kit::chip(ui, &p, label, v.as_deref(), false);
                let tip = f(t.tip_insert, &[&tok]);
                if kit::tip(r, true, tip).clicked() {
                    insert = Some(tok);
                }
            }
            if cat == Cat::Snippets {
                for (i, s) in self.snippets.iter().enumerate() {
                    let shown = mask::translate(s, lang);
                    let r = kit::chip(ui, &p, &shown, None, false);
                    let r = kit::tip(r, self.tooltips, f(t.tip_snippet, &[&shown]));
                    if r.clicked() {
                        insert = Some(s.clone());
                    }
                    r.context_menu(|ui| {
                        if kit::menu_item(ui, &p, Some(ic::PENCIL_SIMPLE), t.edit, None, None).clicked() {
                            snippet_action = Some(Dialog::Snippet(Some(i), s.clone()));
                            ui.close();
                        }
                        if kit::menu_item(ui, &p, Some(ic::TRASH), t.delete, None, Some(p.err)).clicked() {
                            delete_snippet = Some(i);
                            ui.close();
                        }
                    });
                }
                let r = kit::chip(ui, &p, &format!("{} {}", ic::PLUS, t.new_snippet), None, true);
                if kit::tip(r, self.tooltips, t.tip_new_snippet).clicked() {
                    snippet_action = Some(Dialog::Snippet(None, String::new()));
                }
            }
        });
        if let Some(s) = insert {
            self.insert_into_mask(&s);
        }
        if let Some(d) = snippet_action {
            self.dialog = d;
        }
        if let Some(i) = delete_snippet {
            self.snippets.remove(i);
            store::write_snippets(&self.snippets);
        }
    }

    fn random_body(&mut self, ui: &mut egui::Ui) {
        let p = self.p;
        let t = self.t;
        kit::helper(ui, &p, &f(t.random_shown, &[&token(Part::Random(8), self.lang).replace("8]", "n]")]));
        ui.add_space(2.0);
        ui.horizontal_wrapped(|ui| {
            let s = &mut self.settings;
            kit::check_label(ui, &p, &mut s.rnd_upper, "A–Z");
            kit::check_label(ui, &p, &mut s.rnd_lower, "a–z");
            kit::check_label(ui, &p, &mut s.rnd_digits, "0–9");
            kit::check_label(ui, &p, &mut s.rnd_extra, t.rnd_extra);
            ui.add_enabled(s.rnd_extra, egui::TextEdit::singleline(&mut s.rnd_extra_chars).font(mono(13.0)).desired_width(70.0).margin(Vec2::new(6.0, 4.0)));
        });
        ui.add_space(4.0);
        if ui.add(Btn::new(&p, t.new_random).icon(ic::SHUFFLE).small()).clicked() {
            self.seed = now_seed();
        }
    }

    fn counter_body(&mut self, ui: &mut egui::Ui) {
        let p = self.p;
        let t = self.t;
        let lang = self.lang;
        let w = (ui.available_width() - 10.0) / 2.0;
        let field = |ui: &mut egui::Ui, label: &str, add: &mut dyn FnMut(&mut egui::Ui)| {
            ui.allocate_ui_with_layout(Vec2::new(w, 56.0), Layout::top_down(Align::Min), |ui| {
                ui.set_width(w);
                kit::field_label(ui, &p, label);
                add(ui);
            });
        };
        let s = &mut self.settings;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            field(ui, t.start_at, &mut |ui| {
                ui.add_sized([w, 30.0], egui::DragValue::new(&mut s.start).speed(1));
            });
            field(ui, t.step, &mut |ui| {
                ui.add_sized([w, 30.0], egui::DragValue::new(&mut s.step).speed(1));
            });
        });
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            field(ui, t.digits, &mut |ui| {
                ui.add_sized([w, 30.0], egui::DragValue::new(&mut s.digits).speed(0.1).range(1..=12));
            });
            field(ui, t.pad_with, &mut |ui| {
                egui::ComboBox::from_id_salt("lead").width(w - 8.0).selected_text(lead_label(t, s.lead)).show_ui(ui, |ui| {
                    for l in LeadChar::ALL {
                        ui.selectable_value(&mut s.lead, l, lead_label(t, l));
                    }
                });
            });
        });
        ui.add_space(4.0);
        let uses = matches!(&self.mask, Ok(m) if m.uses_counter());
        if uses || self.mask.is_err() {
            kit::helper(ui, &p, &f(t.counter_hint, &[&self.counter_sequence()]));
        } else {
            let num = token(Part::Counter, lang);
            kit::helper(ui, &p, &f(t.counter_unused, &[&num]));
            if ui.add(Btn::new(&p, t.add_counter).icon(ic::PLUS).small()).clicked() {
                let m = &self.settings.mask;
                let ext = token(Part::Ext, lang);
                let suffix = format!(".{ext}");
                self.settings.mask = match m.strip_suffix(&suffix) {
                    Some(stem) => format!("{stem}_{num}{suffix}"),
                    None => format!("{m}_{num}"),
                };
            }
        }
    }

    fn replace_body(&mut self, ui: &mut egui::Ui) {
        let p = self.p;
        let t = self.t;
        let mut remove = None;
        let mut typed = false;
        let n = self.settings.replaces.len();
        for (i, r) in self.settings.replaces.iter_mut().enumerate() {
            if i > 0 {
                kit::hsep(ui, &p);
            }
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                let fw = (ui.available_width() - 16.0 - 28.0 - 18.0) / 2.0;
                typed |= ui.add(egui::TextEdit::singleline(&mut r.search).hint_text(t.find).font(mono(13.0)).desired_width(fw).margin(Vec2::new(8.0, 6.0))).changed();
                ui.label(RichText::new(ic::ARROW_RIGHT).color(p.text3));
                ui.add(egui::TextEdit::singleline(&mut r.replace).hint_text(t.replace_with).font(mono(13.0)).desired_width(fw).margin(Vec2::new(8.0, 6.0)));
                let b = ui.add(Btn::icon_only(&p, ic::X).small());
                if kit::tip(b, self.tooltips, t.tip_remove_rule).clicked() {
                    remove = Some(i);
                }
            });
            let mut scope = r.in_new;
            kit::segmented(ui, &p, &[seg(false, t.before_pattern), seg(true, t.after_pattern)], &mut scope, true);
            r.in_new = scope;
        }
        if typed && !self.settings.replace_on {
            self.settings.replace_on = true;
        }
        if let Some(i) = remove {
            self.settings.replaces.remove(i);
        }
        ui.add_space(2.0);
        if ui.add(Btn::new(&p, t.add_rule).icon(ic::PLUS).small().ghost().enabled(n < MAX_RULES)).clicked() {
            self.settings.replaces.push(Default::default());
            self.settings.replace_on = true;
        }
        kit::helper(ui, &p, &f(t.replace_help, &[&token(Part::Name(None), self.lang)]));
    }

    fn case_body(&mut self, ui: &mut egui::Ui) {
        let p = self.p;
        let t = self.t;
        let base = self.case_base.clone().unwrap_or_else(|| "Holiday photo.jpg".into());
        let m = self.mask.as_ref().ok().cloned().unwrap_or(Mask { parts: Vec::new(), has_ext: true });
        let w = (ui.available_width() - 6.0) / 2.0;
        for pair in LetterCase::ALL.chunks(2) {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                for &c in pair {
                    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 46.0), Sense::click());
                    let on = self.settings.case == c;
                    let fill = if on { p.accent_soft } else if resp.hovered() { p.hover } else { p.surface };
                    let stroke = Stroke::new(1.0, if on { p.accent } else { p.border });
                    ui.painter().rect(rect, CornerRadius::same(7), fill, stroke, egui::StrokeKind::Inside);
                    ui.painter().text(rect.left_top() + Vec2::new(10.0, 7.0), Align2::LEFT_TOP, case_label(t, c), bold_font(13.0), p.text);
                    let g = kit::line(ui, &m.apply_case(&base, c), mono(11.5), p.text3, w - 20.0);
                    ui.painter().galley(rect.left_top() + Vec2::new(10.0, 26.0), g, p.text3);
                    if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                        self.settings.case = c;
                    }
                }
            });
        }
        ui.add_space(2.0);
        kit::helper(ui, &p, t.case_help);
    }

    fn footer(&mut self, ui: &mut egui::Ui) {
        let p = self.p;
        let t = self.t;
        let c = self.counts;
        let mut goto_issues = false;
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
            if self.files.is_empty() {
                kit::pill(ui, &p, p.text2, p.bg, None, t.no_files_yet);
                return;
            }
            kit::pill(ui, &p, p.ok, p.ok_soft, Some(ic::CHECK), &f(t.will_change, &[&(c.ok + c.warn)]));
            if c.same > 0 {
                kit::pill(ui, &p, p.text2, p.bg, None, &f(t.unchanged, &[&c.same]));
            }
            if c.warn > 0 {
                goto_issues |= kit::pill(ui, &p, p.warn, p.warn_soft, Some(ic::WARNING), &f(t.missing_data, &[&c.warn])).on_hover_cursor(egui::CursorIcon::PointingHand).clicked();
            }
            if c.err > 0 && self.mask.is_ok() {
                goto_issues |= kit::pill(ui, &p, p.err, p.err_soft, Some(ic::X), &pl(c.err, t.conflicts_one, t.conflicts_many)).on_hover_cursor(egui::CursorIcon::PointingHand).clicked();
            }
            if matches!(&self.mask, Ok(m) if !m.has_ext) && c.ok + c.warn > 0 {
                kit::pill(ui, &p, p.warn, p.warn_soft, Some(ic::WARNING), t.ext_removed);
            }
        });
        if goto_issues {
            self.filter = Filter::Issues;
        }
        ui.add_space(4.0);
        let will = c.ok + c.warn;
        let (label, enabled, progress) = if let Some(job) = &self.job {
            let done = ((job.progress() * job.items.len() as f32).round() as usize).min(job.items.len());
            (f(if job.undo { t.btn_undoing } else { t.btn_renaming }, &[&done, &job.items.len()]), false, Some(job.progress()))
        } else if self.files.is_empty() {
            (t.btn_add_files_first.to_string(), false, None)
        } else if self.mask.is_err() {
            (t.btn_fix_pattern.to_string(), false, None)
        } else if c.err > 0 {
            (pl(c.err, t.btn_fix_one, t.btn_fix_many), false, None)
        } else if will == 0 {
            (t.btn_nothing.to_string(), false, None)
        } else {
            (pl(will, t.btn_rename_one, t.btn_rename_many), true, None)
        };
        let r = ui.add(Btn::new(&p, &label).primary().full_width().height(42.0).enabled(enabled).progress(progress));
        if kit::tip(r, self.tooltips && enabled, t.tip_rename).clicked() {
            self.start_rename();
        }
        ui.add_space(2.0);
        ui.horizontal(|ui| {
            let note = t.footnote;
            let link = t.history_link;
            let w = ui.painter().layout_no_wrap(format!("{note} · {link}"), font(12.0), p.text3).size().x;
            ui.add_space(((ui.available_width() - w) / 2.0).max(0.0));
            ui.spacing_mut().item_spacing.x = 0.0;
            ui.label(RichText::new(format!("{note} · ")).font(font(12.0)).color(p.text3));
            let r = ui.add(egui::Label::new(RichText::new(link).font(font(12.0)).color(p.text2).underline()).sense(Sense::click()).selectable(false));
            if r.on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
                && let Some(id) = self.history_popup {
                    egui::Popup::open_id(ui.ctx(), id);
                }
        });
    }

    // ------------------------------------------------------------------ overlays

    fn toasts_ui(&mut self, ctx: &egui::Context) {
        self.toasts.retain(|t| t.born.elapsed() < Duration::from_secs(if t.kind == ToastKind::Err { 10 } else { 7 }));
        if self.toasts.is_empty() {
            return;
        }
        ctx.request_repaint_after(Duration::from_millis(500));
        let p = self.p;
        let t = self.t;
        let mut close = None;
        let mut undo = false;
        egui::Area::new(egui::Id::unique("toasts")).anchor(Align2::LEFT_BOTTOM, Vec2::new(26.0, -26.0)).order(egui::Order::Foreground).show(ctx, |ui| {
            for (i, toast) in self.toasts.iter().enumerate() {
                egui::Frame::new().fill(p.toast_bg).corner_radius(CornerRadius::same(10)).inner_margin(Margin { left: 14, right: 8, top: 8, bottom: 8 }).shadow(ctx.global_style().visuals.popup_shadow).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let (icon, color) = match toast.kind {
                            ToastKind::Ok => (ic::CHECK, Color32::from_rgb(0x7a, 0xd6, 0x9a)),
                            ToastKind::Info => (ic::INFO, Color32::from_rgb(0xb8, 0xc2, 0xff)),
                            ToastKind::Err => (ic::WARNING, Color32::from_rgb(0xff, 0x9a, 0x8a)),
                        };
                        ui.label(RichText::new(icon).font(font(16.0)).color(color));
                        ui.label(RichText::new(&toast.text).color(Color32::WHITE));
                        ui.add_space(6.0);
                        let dark_btn = |ui: &mut egui::Ui, text: &str| {
                            let g = ui.painter().layout_no_wrap(text.to_string(), bold_font(13.0), Color32::WHITE);
                            let (r, resp) = ui.allocate_exact_size(g.size() + Vec2::new(20.0, 10.0), Sense::click());
                            ui.painter().rect_filled(r, CornerRadius::same(6), Color32::from_white_alpha(if resp.hovered() { 50 } else { 28 }));
                            ui.painter().galley(r.center() - g.size() / 2.0, g, Color32::WHITE);
                            resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
                        };
                        if toast.undo && !self.history.is_empty() && dark_btn(ui, t.undo) {
                            undo = true;
                        }
                        if dark_btn(ui, ic::X) {
                            close = Some(i);
                        }
                    });
                });
                ui.add_space(6.0);
            }
        });
        if let Some(i) = close {
            self.toasts.remove(i);
        }
        if undo {
            self.undo_last();
        }
    }

    fn dialog_buttons(&self, ui: &mut egui::Ui, primary: &str, secondary: Option<&str>) -> (bool, bool) {
        let p = self.p;
        let mut a = false;
        let mut b = false;
        ui.add_space(10.0);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            a = ui.add(Btn::new(&p, primary).primary()).clicked();
            if let Some(s) = secondary {
                b = ui.add(Btn::new(&p, s)).clicked();
            }
        });
        (a, b)
    }

    fn dialog_title(&self, ui: &mut egui::Ui, title: &str) {
        ui.label(RichText::new(title).font(bold_font(18.0)).color(self.p.text));
        ui.add_space(6.0);
    }

    fn dialog_text(&self, ui: &mut egui::Ui, text: &str) {
        ui.add(egui::Label::new(RichText::new(text).color(self.p.text2)).wrap());
    }

    fn dialogs(&mut self, ctx: &egui::Context) {
        let t = self.t;
        let p = self.p;
        let mut next: Option<Dialog> = None;
        let mut close = false;
        let mut dialog = std::mem::replace(&mut self.dialog, Dialog::None);
        let about_logo = matches!(dialog, Dialog::About).then(|| self.logo_texture(ctx, 48.0));
        let modal = |id: &str| egui::Modal::new(egui::Id::unique(id)).frame(egui::Frame::popup(&ctx.global_style()).inner_margin(Margin::same(20)).corner_radius(CornerRadius::same(12)));
        match &mut dialog {
            Dialog::None => {}
            Dialog::Message(title, body) => {
                let r = modal("msg").show(ctx, |ui| {
                    ui.set_width(460.0);
                    self.dialog_title(ui, title);
                    self.dialog_text(ui, body);
                    self.dialog_buttons(ui, t.ok, None).0
                });
                close = r.inner || r.should_close();
            }
            Dialog::BackupWarning => {
                let r = modal("backup").show(ctx, |ui| {
                    ui.set_width(480.0);
                    self.dialog_title(ui, t.backup_title);
                    self.dialog_text(ui, t.backup_text);
                    self.dialog_buttons(ui, t.continue_btn, Some(t.cancel))
                });
                if r.inner.0 {
                    self.warning_shown = true;
                    close = true;
                    self.begin_rename();
                } else if r.inner.1 || r.should_close() {
                    close = true;
                }
            }
            Dialog::SavePreset(name) => {
                let r = modal("save").show(ctx, |ui| {
                    ui.set_width(420.0);
                    self.dialog_title(ui, t.save_preset_title);
                    self.dialog_text(ui, t.save_preset_text);
                    ui.add_space(8.0);
                    let r = ui.add(egui::TextEdit::singleline(name).desired_width(f32::INFINITY).margin(Vec2::new(10.0, 8.0)));
                    r.request_focus();
                    let enter = r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                    let (ok, cancel) = self.dialog_buttons(ui, t.save, Some(t.cancel));
                    (ok || enter, cancel)
                });
                let n = name.trim().to_string();
                if r.inner.1 || r.should_close() {
                    close = true;
                } else if r.inner.0 && !n.is_empty() {
                    if self.presets.contains_key(&n) {
                        next = Some(Dialog::ConfirmOverwrite(n));
                    } else {
                        self.save_preset(&n);
                        close = true;
                    }
                }
            }
            Dialog::ConfirmOverwrite(name) => {
                let name = name.clone();
                let r = modal("over").show(ctx, |ui| {
                    ui.set_width(420.0);
                    self.dialog_title(ui, t.overwrite_title);
                    self.dialog_text(ui, &f(t.overwrite_text, &[&name]));
                    self.dialog_buttons(ui, t.overwrite_btn, Some(t.cancel))
                });
                if r.inner.0 {
                    self.save_preset(&name);
                    close = true;
                } else if r.inner.1 || r.should_close() {
                    close = true;
                }
            }
            Dialog::ConfirmDeletePreset(name) => {
                let name = name.clone();
                let r = modal("del").show(ctx, |ui| {
                    ui.set_width(420.0);
                    self.dialog_title(ui, t.delete_preset_title);
                    self.dialog_text(ui, &f(t.delete_preset_text, &[&name]));
                    self.dialog_buttons(ui, t.delete, Some(t.cancel))
                });
                if r.inner.0 {
                    self.presets.remove(&name);
                    store::write_ini(store::MASKS_FILE, &self.presets);
                    if self.preset_name.as_deref() == Some(name.as_str()) {
                        self.preset_name = None;
                        self.preset_base = Settings::default_for(self.lang);
                    }
                    close = true;
                } else if r.inner.1 || r.should_close() {
                    close = true;
                }
            }
            Dialog::Snippet(index, text) => {
                let index = *index;
                let r = modal("snippet").show(ctx, |ui| {
                    ui.set_width(420.0);
                    self.dialog_title(ui, if index.is_some() { t.snippet_title_edit } else { t.snippet_title_new });
                    self.dialog_text(ui, t.snippet_text);
                    ui.add_space(8.0);
                    let r = ui.add(egui::TextEdit::singleline(text).font(mono(14.0)).desired_width(f32::INFINITY).margin(Vec2::new(10.0, 8.0)));
                    r.request_focus();
                    let enter = r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                    let (ok, cancel) = self.dialog_buttons(ui, t.save, Some(t.cancel));
                    (ok || enter, cancel)
                });
                if r.inner.0 {
                    let v = text.clone();
                    match (index, v.trim().is_empty()) {
                        (Some(i), true) => {
                            self.snippets.remove(i);
                        }
                        (Some(i), false) => self.snippets[i] = v,
                        (None, false) => self.snippets.push(v),
                        (None, true) => {}
                    }
                    store::write_snippets(&self.snippets);
                    close = true;
                } else if r.inner.1 || r.should_close() {
                    close = true;
                }
            }
            Dialog::ClearLog => {
                let r = modal("dellog").show(ctx, |ui| {
                    ui.set_width(420.0);
                    self.dialog_title(ui, t.clear_log_title);
                    self.dialog_text(ui, t.clear_log_text);
                    self.dialog_buttons(ui, t.delete, Some(t.cancel))
                });
                if r.inner.0 {
                    let _ = std::fs::remove_file(store::path(store::LOG_FILE));
                    self.toast(ToastKind::Info, t.toast_log_deleted, false);
                    close = true;
                } else if r.inner.1 || r.should_close() {
                    close = true;
                }
            }
            Dialog::About => {
                let r = modal("about").show(ctx, |ui| {
                    ui.set_width(420.0);
                    ui.horizontal(|ui| {
                        if let Some(tex) = &about_logo {
                            logo_image(ui, tex, 48.0);
                        }
                        ui.vertical(|ui| {
                            ui.label(RichText::new("Joey").font(bold_font(20.0)).color(p.text));
                            ui.label(RichText::new(f(t.version, &[&env!("CARGO_PKG_VERSION")])).color(p.text3));
                        });
                    });
                    ui.add_space(8.0);
                    self.dialog_text(ui, t.about_text);
                    ui.add_space(6.0);
                    self.dialog_text(ui, &f(t.data_folder, &[&store::data_dir().display()]));
                    self.dialog_buttons(ui, t.close, None).0
                });
                close = r.inner || r.should_close();
            }
            Dialog::Shortcuts => {
                let r = modal("keys").show(ctx, |ui| {
                    ui.set_width(420.0);
                    self.dialog_title(ui, t.keyboard_shortcuts);
                    let cmd = if cfg!(target_os = "macos") { "⌘" } else { "Ctrl" };
                    let rows = [
                        (format!("{cmd}+O"), t.sc_add_files),
                        (format!("{cmd}+Shift+O"), t.sc_add_folder),
                        (format!("{cmd}+Enter"), t.sc_rename),
                        (format!("{cmd}+Z"), t.sc_undo),
                        ("F1".to_string(), t.sc_help),
                    ];
                    egui::Grid::new("keys").num_columns(2).spacing([24.0, 10.0]).show(ui, |ui| {
                        for (k, d) in rows {
                            ui.label(RichText::new(k).font(mono(13.0)).color(p.tok_text).background_color(p.tok_bg));
                            ui.label(RichText::new(d).color(p.text));
                            ui.end_row();
                        }
                    });
                    self.dialog_buttons(ui, t.close, None).0
                });
                close = r.inner || r.should_close();
            }
            Dialog::Reference => {
                let r = modal("reference").show(ctx, |ui| {
                    ui.set_width(560.0);
                    self.dialog_title(ui, t.placeholder_reference);
                    self.dialog_text(ui, t.ref_intro);
                    ui.add_space(6.0);
                    egui::ScrollArea::vertical().max_height((ctx.content_rect().height() - 260.0).max(200.0)).show(ui, |ui| self.reference_table(ui));
                    self.dialog_buttons(ui, t.close, None).0
                });
                close = r.inner || r.should_close();
            }
        }
        if let Some(d) = next {
            self.dialog = d;
        } else if !close {
            self.dialog = dialog;
        }
    }

    fn reference_table(&self, ui: &mut egui::Ui) {
        let p = self.p;
        let t = self.t;
        let lang = self.lang;
        let other = if lang == Lang::De { Lang::En } else { Lang::De };
        let dates: Vec<(Part, &str)> = TimePart::ALL.iter().map(|&tp| (Part::Time(Src::Modified, tp), time_label(t, tp))).collect();
        let groups: [(&str, Vec<(Part, &str)>); 3] = [
            (t.cat_file, vec![(Part::Name(None), t.d_name), (Part::Ext, t.d_ext), (Part::Dir(None), t.d_dir), (Part::Name(Some((1, Some(4)))), t.d_name_range), (Part::Name(Some((5, None))), t.d_name_from)]),
            (t.cat_number, vec![(Part::Counter, t.d_counter), (Part::Width, t.d_width), (Part::Height, t.d_height), (Part::Random(8), t.d_random)]),
            (t.cat_date, dates),
        ];
        egui::Grid::new("reference").num_columns(3).spacing([16.0, 7.0]).show(ui, |ui| {
            for (title, items) in &groups {
                ui.label(RichText::new(format!("\n{}", title.to_uppercase())).font(bold_font(11.5)).color(p.text3));
                ui.end_row();
                for (part, desc) in items {
                    ui.label(RichText::new(token(part.clone(), lang)).font(mono(13.0)).color(p.tok_text).background_color(p.tok_bg));
                    ui.label(RichText::new(*desc).color(p.text));
                    ui.label(RichText::new(token(part.clone(), other)).font(mono(12.0)).color(p.text3));
                    ui.end_row();
                }
            }
        });
        ui.add_space(6.0);
        let created = token(Part::Time(Src::Created, TimePart::Date), lang);
        let taken = token(Part::Time(Src::Taken, TimePart::Date), lang);
        ui.add(egui::Label::new(RichText::new(f(t.d_sources, &[&created, &taken])).color(p.text2)).wrap());
        ui.add_space(6.0);
        ui.add(egui::Label::new(RichText::new(t.d_other_lang).color(p.text3)).wrap());
    }

    fn screenshot_step(&mut self, ctx: &egui::Context) {
        let Some(path) = self.shot_path.clone() else { return };
        self.frame_no += 1;
        if self.frame_no == 3 && self.want_popup.as_deref() == Some("rename") {
            self.want_popup = Some("history".into());
            self.warning_shown = true;
            self.start_rename();
        }
        ctx.request_repaint();
        let shot = self.shot_slot.lock().unwrap().take();
        if let Some(img) = shot {
            let [w, h] = img.resolution();
            let bytes: Vec<u8> = img.pixels().iter().flat_map(|c| c.to_array()).collect();
            if let Some(dir) = path.parent() {
                let _ = std::fs::create_dir_all(dir);
            }
            if let Err(e) = image::save_buffer(&path, &bytes, w as u32, h as u32, image::ExtendedColorType::Rgba8) {
                eprintln!("could not save screenshot: {e}");
            }
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        } else if self.frame_no >= 120 && !self.shot_requested {
            self.shot_requested = true;
            let slot = self.shot_slot.clone();
            let c2 = ctx.clone();
            ctx.request_screenshot(move |img| {
                *slot.lock().unwrap() = Some(img);
                c2.request_repaint();
            });
        } else if self.frame_no > 600 {
            eprintln!("screenshot never arrived");
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }
}

/// Font sizes the list can use (Settings → List text size).
const LIST_SIZES: [u8; 4] = [12, 14, 16, 18];

/// Draws the app logo at `size` points.
fn logo_image(ui: &mut egui::Ui, tex: &egui::TextureHandle, size: f32) {
    let (r, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    ui.painter().image(tex.id(), r, egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), Color32::WHITE);
}

fn state_message(t: &Tr, lang: Lang, st: RowState) -> String {
    match st {
        RowState::Off => t.badge_skipped.into(),
        RowState::Same => t.st_same.into(),
        RowState::Ok => t.st_ok.into(),
        RowState::Warn(m) => missing_text(t, m),
        RowState::Err(Issue::Mask) => t.msg_mask.into(),
        RowState::Err(Issue::Empty) => t.msg_empty.into(),
        RowState::Err(Issue::Forbidden) => t.msg_forbidden.into(),
        RowState::Err(Issue::Duplicate(n)) => f(t.msg_duplicate, &[&n, &token(Part::Counter, lang)]),
        RowState::Err(Issue::Clash) => t.msg_clash.into(),
    }
}

impl eframe::App for Joey {
    fn ui(&mut self, root: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = root.ctx().clone();
        self.apply_theme(&ctx);
        self.screenshot_step(&ctx);

        if self.topmost_sent != Some(self.topmost) && self.shot_path.is_none() {
            self.topmost_sent = Some(self.topmost);
            ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(if self.topmost { egui::WindowLevel::AlwaysOnTop } else { egui::WindowLevel::Normal }));
        }

        let dropped: Vec<PathBuf> = ctx.input(|i| i.raw.dropped_files.iter().map(|f| f.path().to_path_buf()).collect());
        if !dropped.is_empty() && !self.busy() {
            self.add_paths(dropped, true);
        }
        let hovering = ctx.input(|i| !i.raw.hovered_files.is_empty());

        self.shortcuts(&ctx);
        if self.job.is_some() {
            self.step_job(Duration::from_millis(12));
            ctx.request_repaint();
        }
        self.recompute();

        let p = self.p;
        egui::Panel::top("header")
            .exact_size(56.0)
            .resizable(false)
            .show_separator_line(true)
            .frame(egui::Frame::new().fill(p.surface).inner_margin(Margin::symmetric(14, 0)))
            .show(root, |ui| self.header(ui));
        egui::Panel::right("rules")
            .exact_size(392.0)
            .resizable(false)
            .show_separator_line(false)
            .frame(egui::Frame::new().fill(p.bg).inner_margin(Margin { left: 0, right: 12, top: 12, bottom: 12 }))
            .show(root, |ui| self.rules_card(ui));
        egui::CentralPanel::default().frame(egui::Frame::new().fill(p.bg).inner_margin(Margin::same(12))).show(root, |ui| {
            let busy = self.busy();
            ui.add_enabled_ui(!busy, |ui| self.list_card(ui, hovering));
        });

        // settings changed through the UI this frame are picked up next frame
        self.recompute();
        self.toasts_ui(&ctx);
        self.dialogs(&ctx);

        if ctx.input(|i| i.viewport().close_requested()) {
            self.save_state();
        }
    }
}

// ====================================================================== tests

#[cfg(test)]
mod tests {
    use super::*;

    fn cli(files: Vec<PathBuf>, shot: PathBuf) -> Cli {
        Cli { files, shot: Some(shot), lang: Some(Lang::En), theme: None, mask: None, open: Vec::new(), case: None, dialog: None }
    }

    #[test]
    fn renames_swaps_and_undoes_on_disk() {
        let dir = std::env::temp_dir().join(format!("joey-test-{}", now_seed()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("a.txt"), "A").unwrap();
        std::fs::write(dir.join("b.txt"), "B").unwrap();
        let mut app = Joey::new(cli(vec![dir.join("a.txt"), dir.join("b.txt")], dir.join("unused.png")));
        app.warning_shown = true;
        // swap: a -> b, b -> a via search & replace in the new name
        app.settings.mask = "[NAME].[EXT]".into();
        app.settings.replace_on = true;
        app.settings.replaces = vec![
            mask::Replace { search: "a".into(), replace: "#".into(), in_new: true },
            mask::Replace { search: "b".into(), replace: "a".into(), in_new: true },
            mask::Replace { search: "#".into(), replace: "b".into(), in_new: true },
        ];
        app.start_rename();
        app.run_job_blocking();
        assert!(matches!(app.dialog, Dialog::None));
        assert_eq!(std::fs::read_to_string(dir.join("b.txt")).unwrap(), "A");
        assert_eq!(std::fs::read_to_string(dir.join("a.txt")).unwrap(), "B");
        // undo swaps back
        app.undo_last();
        app.run_job_blocking();
        assert_eq!(std::fs::read_to_string(dir.join("a.txt")).unwrap(), "A");
        assert_eq!(std::fs::read_to_string(dir.join("b.txt")).unwrap(), "B");
        // duplicate names are marked per row and refused
        app.settings.replace_on = false;
        app.settings.mask = "same.[EXT]".into();
        app.recompute();
        assert!(app.files.iter().all(|e| e.state == RowState::Err(Issue::Duplicate(2))));
        app.start_rename();
        assert!(app.job.is_none());
        assert!(dir.join("a.txt").exists() && dir.join("b.txt").exists());
        // counter, German placeholders
        app.settings.mask = "file_[ZAHL].[TYP]".into();
        app.start_rename();
        app.run_job_blocking();
        assert!(dir.join("file_001.txt").exists() && dir.join("file_002.txt").exists());
        // letter case never touches the extension
        std::fs::write(dir.join("Photo.JPG"), "P").unwrap();
        app.files.clear();
        app.add_paths(vec![dir.join("Photo.JPG")], false);
        app.settings.mask = "[NAME].[EXT]".into();
        app.settings.case = LetterCase::Lower;
        app.recompute();
        assert_eq!(app.files[0].new_name, "photo.JPG");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn missing_data_and_clash() {
        let dir = std::env::temp_dir().join(format!("joey-test2-{}", now_seed()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("x.txt"), "X").unwrap();
        std::fs::write(dir.join("taken.txt"), "T").unwrap();
        let mut app = Joey::new(cli(vec![dir.join("x.txt")], dir.join("unused.png")));
        app.settings.mask = "[TAKEN-YEAR]_[NAME].[EXT]".into();
        app.recompute();
        assert!(matches!(app.files[0].state, RowState::Warn(m) if m.taken));
        app.settings.mask = "taken.[EXT]".into();
        app.recompute();
        assert_eq!(app.files[0].state, RowState::Err(Issue::Clash));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn language_switch_translates_the_mask() {
        let dir = std::env::temp_dir();
        let mut app = Joey::new(cli(Vec::new(), dir.join("unused.png")));
        app.settings.mask = "[NAME]_[NUM].[EXT]".into();
        app.set_lang(Lang::De);
        assert_eq!(app.settings.mask, "[NAME]_[ZAHL].[TYP]");
        app.insert_into_mask("[TAKEN-YEAR]");
        assert!(app.settings.mask.contains("[AUFNAHMEJAHR]"));
    }
}

// ====================================================================== start

fn main() -> eframe::Result<()> {
    let mut args = std::env::args().skip(1);
    let mut cli = Cli { files: Vec::new(), shot: None, lang: None, theme: None, mask: None, open: Vec::new(), case: None, dialog: None };
    while let Some(a) = args.next() {
        match a.as_str() {
            "--screenshot" => cli.shot = args.next().map(PathBuf::from),
            "--lang" => cli.lang = args.next().map(|v| Lang::from_key(&v)),
            "--theme" => cli.theme = args.next().map(|v| ThemePref::from_key(&v)),
            "--mask" => cli.mask = args.next(),
            "--dialog" => cli.dialog = args.next(),
            "--case" => {
                cli.case = args.next().map(|v| match v.as_str() {
                    "upper" => LetterCase::Upper,
                    "lower" => LetterCase::Lower,
                    "title" => LetterCase::Title,
                    "alt1" => LetterCase::Alt1,
                    "alt2" => LetterCase::Alt2,
                    _ => LetterCase::Keep,
                })
            }
            "--open" => {
                for s in args.next().unwrap_or_default().split(',') {
                    cli.open.push(match s {
                        "random" => Sec::Random,
                        "counter" => Sec::Counter,
                        "replace" => Sec::Replace,
                        "case" => Sec::Case,
                        _ => Sec::Pattern,
                    });
                }
            }
            _ => cli.files.push(PathBuf::from(a)),
        }
    }

    let shot = cli.shot.is_some();
    let mut viewport = egui::ViewportBuilder::default().with_title("Joey").with_inner_size([1240.0, 780.0]).with_min_inner_size([900.0, 560.0]).with_drag_and_drop(true).with_icon(Arc::new(egui::IconData { rgba: logo::rgba(256), width: 256, height: 256 }));
    let mut options = eframe::NativeOptions::default();
    if shot {
        viewport = viewport.with_active(false);
        #[cfg(target_os = "windows")]
        {
            viewport = viewport.with_window_level(egui::WindowLevel::AlwaysOnBottom);
        }
        #[cfg(target_os = "macos")]
        {
            options.event_loop_builder = Some(Box::new(|builder| {
                use eframe::egui_winit::winit::platform::macos::EventLoopBuilderExtMacOS;
                builder.with_activate_ignoring_other_apps(false);
            }));
        }
        options.run_and_return = true;
    }
    options.viewport = viewport;
    eframe::run_native(
        "Joey",
        options,
        Box::new(move |cc| {
            theme::install_fonts(&cc.egui_ctx);
            Ok(Box::new(Joey::new(cli)))
        }),
    )
}
