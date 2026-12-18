//! The mask engine: turns an old file name plus settings into a new name.
//!
//! Placeholders exist in an English and a German spelling ([EXT] / [TYP], [NUM] / [ZAHL] ...).
//! Both are always accepted; [`translate`] rewrites a mask into one language.

use crate::i18n::Lang;
use chrono::{DateTime, Datelike, Local, Timelike};
use std::ops::Range;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LeadChar {
    None,
    Zero,
    Space,
    Underscore,
}

impl LeadChar {
    pub const ALL: [LeadChar; 4] = [LeadChar::Zero, LeadChar::Underscore, LeadChar::Space, LeadChar::None];
    pub fn key(self) -> &'static str {
        match self {
            LeadChar::None => "keine",
            LeadChar::Zero => "Null",
            LeadChar::Space => "Leerzeichen",
            LeadChar::Underscore => "Unterstrich",
        }
    }
    pub fn from_key(s: &str) -> Self {
        Self::ALL.into_iter().find(|l| l.key().eq_ignore_ascii_case(s)).unwrap_or(LeadChar::Zero)
    }
    pub fn text(self) -> &'static str {
        match self {
            LeadChar::None => "",
            LeadChar::Zero => "0",
            LeadChar::Space => " ",
            LeadChar::Underscore => "_",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LetterCase {
    Keep,
    Upper,
    Lower,
    Title,
    Alt1,
    Alt2,
}

impl LetterCase {
    pub const ALL: [LetterCase; 6] = [LetterCase::Keep, LetterCase::Upper, LetterCase::Lower, LetterCase::Title, LetterCase::Alt1, LetterCase::Alt2];
    pub fn key(self) -> &'static str {
        match self {
            LetterCase::Keep => "beibehalten",
            LetterCase::Upper => "alles groß",
            LetterCase::Lower => "alles klein",
            LetterCase::Title => "anfangs groß",
            LetterCase::Alt1 => "alternierend-1",
            LetterCase::Alt2 => "alternierend-2",
        }
    }
    pub fn from_key(s: &str) -> Self {
        Self::ALL.into_iter().find(|l| l.key() == s).unwrap_or(LetterCase::Keep)
    }
    /// Changes the case of the whole text. Use [`Mask::apply_case`] for file names:
    /// it leaves the extension alone.
    pub fn apply(self, s: &str) -> String {
        match self {
            LetterCase::Keep => s.to_string(),
            LetterCase::Upper => s.to_uppercase(),
            LetterCase::Lower => s.to_lowercase(),
            LetterCase::Title => {
                let mut out = String::new();
                let mut start = true;
                for c in s.chars() {
                    if c.is_alphanumeric() {
                        if start {
                            out.extend(c.to_uppercase());
                        } else {
                            out.extend(c.to_lowercase());
                        }
                        start = false;
                    } else {
                        out.push(c);
                        start = true;
                    }
                }
                out
            }
            LetterCase::Alt1 | LetterCase::Alt2 => {
                let mut upper = self == LetterCase::Alt1;
                let mut out = String::new();
                for c in s.chars() {
                    if c.is_alphabetic() {
                        if upper {
                            out.extend(c.to_uppercase());
                        } else {
                            out.extend(c.to_lowercase());
                        }
                        upper = !upper;
                    } else {
                        out.push(c);
                    }
                }
                out
            }
        }
    }
}

/// One find & replace rule. Case-sensitive.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Replace {
    pub search: String,
    pub replace: String,
    /// true: search in the finished new name; false: in the old name before the mask.
    pub in_new: bool,
}

/// Everything that decides the new names (what a saved preset stores).
#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    pub mask: String,
    pub start: i64,
    pub step: i64,
    pub digits: usize,
    pub lead: LeadChar,
    pub case: LetterCase,
    pub replace_on: bool,
    pub replaces: Vec<Replace>,
    pub rnd_upper: bool,
    pub rnd_lower: bool,
    pub rnd_digits: bool,
    pub rnd_extra: bool,
    pub rnd_extra_chars: String,
}

pub const MAX_RULES: usize = 10;

pub fn default_mask(lang: Lang) -> String {
    format!("[NAME].[{}]", if lang == Lang::De { "TYP" } else { "EXT" })
}

impl Settings {
    pub fn default_for(lang: Lang) -> Self {
        Settings { mask: default_mask(lang), ..Default::default() }
    }
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            mask: default_mask(Lang::En),
            start: 1,
            step: 1,
            digits: 3,
            lead: LeadChar::Zero,
            case: LetterCase::Keep,
            replace_on: false,
            replaces: Vec::new(),
            rnd_upper: true,
            rnd_lower: true,
            rnd_digits: true,
            rnd_extra: false,
            rnd_extra_chars: "-_".into(),
        }
    }
}

/// Facts about one file that placeholders can use.
#[derive(Clone, Debug, Default)]
pub struct FileFacts {
    pub stem: String,
    pub ext: String,
    pub dir: String,
    pub modified: Option<DateTime<Local>>,
    pub created: Option<DateTime<Local>>,
    pub taken: Option<DateTime<Local>>,
    pub width: Option<u32>,
    pub height: Option<u32>,
}

/// A character range a..b (1-based, b inclusive, None = to the end).
pub type CharRange = (usize, Option<usize>);

#[derive(Clone, Debug, PartialEq)]
pub enum Part {
    Text(String),
    Name(Option<CharRange>),
    Dir(Option<CharRange>),
    Ext,
    Counter,
    Time(Src, TimePart),
    Width,
    Height,
    Random(usize),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Src {
    Modified,
    Created,
    Taken,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TimePart {
    Date,
    RDate,
    Time,
    Day,
    Month,
    Year,
    Hour,
    Minute,
    Second,
}

impl TimePart {
    pub const ALL: [TimePart; 9] = [TimePart::Date, TimePart::RDate, TimePart::Time, TimePart::Year, TimePart::Month, TimePart::Day, TimePart::Hour, TimePart::Minute, TimePart::Second];
    fn word(self, lang: Lang) -> &'static str {
        let (en, de) = match self {
            TimePart::Date => ("DATE", "DATUM"),
            TimePart::RDate => ("RDATE", "RDATUM"),
            TimePart::Time => ("TIME", "ZEIT"),
            TimePart::Day => ("DAY", "TAG"),
            TimePart::Month => ("MONTH", "MONAT"),
            TimePart::Year => ("YEAR", "JAHR"),
            TimePart::Hour => ("HOUR", "STUNDE"),
            TimePart::Minute => ("MINUTE", "MINUTE"),
            TimePart::Second => ("SECOND", "SEKUNDE"),
        };
        if lang == Lang::De { de } else { en }
    }
}

/// Why a mask could not be read. Turned into text by the UI (see i18n).
#[derive(Clone, Debug, PartialEq)]
pub enum MaskError {
    StrayClose,
    MissingClose,
    Forbidden,
    NumberExpected,
    NumberTooBig,
    ZeroStart,
    RangeBackwards,
    ZeroLength,
    Unknown(String),
}

/// Which facts a placeholder wanted but the file did not have.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Missing {
    pub modified: bool,
    pub created: bool,
    pub taken: bool,
    pub size: bool,
}

impl Missing {
    pub fn any(&self) -> bool {
        self.modified || self.created || self.taken || self.size
    }
}

/// A parsed mask, ready to be applied to many files.
#[derive(Clone, Debug)]
pub struct Mask {
    pub parts: Vec<Part>,
    /// The mask ends with an extension: `.[EXT]` or a typed one such as `.jpg`.
    pub has_ext: bool,
}

pub const FORBIDDEN: &[char] = &['\\', '/', ':', '*', '?', '"', '<', '>', '|'];

fn time_part(word: &str) -> Option<TimePart> {
    Some(match word {
        "DATUM" | "DATE" => TimePart::Date,
        "RDATUM" | "RDATE" => TimePart::RDate,
        "ZEIT" | "TIME" => TimePart::Time,
        "TAG" | "DAY" => TimePart::Day,
        "MONAT" | "MONTH" => TimePart::Month,
        "JAHR" | "YEAR" => TimePart::Year,
        "STUNDE" | "HOUR" | "H" => TimePart::Hour,
        "MINUTE" | "M" => TimePart::Minute,
        "SEKUNDE" | "SECOND" | "S" => TimePart::Second,
        _ => return None,
    })
}

fn parse_range(rest: &str) -> Result<Option<CharRange>, MaskError> {
    if rest.is_empty() {
        return Ok(None);
    }
    let num = |s: &str| -> Result<usize, MaskError> {
        if s.is_empty() || !s.chars().all(|c| c.is_ascii_digit()) {
            return Err(MaskError::NumberExpected);
        }
        s.parse::<usize>().map_err(|_| MaskError::NumberTooBig).and_then(|n| if n > 9999 { Err(MaskError::NumberTooBig) } else { Ok(n) })
    };
    let (a, b) = match rest.split_once('-') {
        Some((a, b)) => (num(a)?, if b.is_empty() { None } else { Some(num(b)?) }),
        None => {
            let a = num(rest)?;
            (a, Some(a))
        }
    };
    if a == 0 {
        return Err(MaskError::ZeroStart);
    }
    if let Some(b) = b
        && b < a {
            return Err(MaskError::RangeBackwards);
        }
    Ok(Some((a, b)))
}

/// Reads the inside of one `[...]` placeholder.
pub fn parse_token(tok: &str) -> Result<Part, MaskError> {
    let up = tok.trim().to_uppercase();
    let unknown = || MaskError::Unknown(tok.to_string());
    Ok(if let Some(rest) = up.strip_prefix("NAME") {
        Part::Name(parse_range(rest)?)
    } else if let Some(rest) = up.strip_prefix("DIR") {
        Part::Dir(parse_range(rest)?)
    } else if up == "TYP" || up == "EXT" || up == "TYPE" {
        Part::Ext
    } else if up == "ZAHL" || up == "NUM" || up == "C" {
        Part::Counter
    } else if up == "BREITE" || up == "WIDTH" {
        Part::Width
    } else if up == "HÖHE" || up == "HOEHE" || up == "HEIGHT" {
        Part::Height
    } else if let Some(rest) = up.strip_prefix("ZUFALLSKETTE").or_else(|| up.strip_prefix("RANDOM")) {
        let rest = rest.trim_start_matches([':', ' ']);
        if rest.is_empty() {
            Part::Random(8)
        } else if rest.chars().all(|c| c.is_ascii_digit()) {
            let n: usize = rest.parse().map_err(|_| MaskError::NumberTooBig)?;
            if n == 0 {
                return Err(MaskError::ZeroLength);
            }
            if n > 200 {
                return Err(MaskError::NumberTooBig);
            }
            Part::Random(n)
        } else {
            return Err(MaskError::NumberExpected);
        }
    } else if let Some(rest) = up.strip_prefix("ERSTELL").or_else(|| up.strip_prefix("CREATED-")) {
        Part::Time(Src::Created, time_part(rest).ok_or_else(unknown)?)
    } else if let Some(rest) = up.strip_prefix("AUFNAHME").or_else(|| up.strip_prefix("TAKEN-")) {
        Part::Time(Src::Taken, time_part(rest).ok_or_else(unknown)?)
    } else if let Some(tp) = time_part(&up) {
        Part::Time(Src::Modified, tp)
    } else {
        return Err(unknown());
    })
}

fn range_suffix(r: &Option<CharRange>) -> String {
    match r {
        None => String::new(),
        Some((a, Some(b))) if a == b => a.to_string(),
        Some((a, Some(b))) => format!("{a}-{b}"),
        Some((a, None)) => format!("{a}-"),
    }
}

/// The placeholder for a part, written in the given language, with brackets.
/// Returns None for plain text.
pub fn token_text(p: &Part, lang: Lang) -> Option<String> {
    let de = lang == Lang::De;
    let inner = match p {
        Part::Text(_) => return None,
        Part::Name(r) => format!("NAME{}", range_suffix(r)),
        Part::Dir(r) => format!("DIR{}", range_suffix(r)),
        Part::Ext => (if de { "TYP" } else { "EXT" }).to_string(),
        Part::Counter => (if de { "ZAHL" } else { "NUM" }).to_string(),
        Part::Width => (if de { "BREITE" } else { "WIDTH" }).to_string(),
        Part::Height => (if de { "HÖHE" } else { "HEIGHT" }).to_string(),
        Part::Random(n) => format!("{}{n}", if de { "ZUFALLSKETTE" } else { "RANDOM" }),
        Part::Time(src, tp) => {
            let prefix = match (src, de) {
                (Src::Modified, _) => "",
                (Src::Created, true) => "ERSTELL",
                (Src::Created, false) => "CREATED-",
                (Src::Taken, true) => "AUFNAHME",
                (Src::Taken, false) => "TAKEN-",
            };
            format!("{prefix}{}", tp.word(lang))
        }
    };
    Some(format!("[{inner}]"))
}

/// Kinds of text in a mask, for syntax highlighting.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpanKind {
    Text,
    Token,
    BadToken,
}

/// Splits a mask into text and placeholder spans (byte ranges).
pub fn spans(src: &str) -> Vec<(Range<usize>, SpanKind)> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < src.len() {
        match src[i..].find('[') {
            None => {
                out.push((i..src.len(), SpanKind::Text));
                break;
            }
            Some(off) => {
                let open = i + off;
                if open > i {
                    out.push((i..open, SpanKind::Text));
                }
                match src[open..].find(']') {
                    None => {
                        out.push((open..src.len(), SpanKind::BadToken));
                        break;
                    }
                    Some(c) => {
                        let close = open + c + 1;
                        let inner = &src[open + 1..close - 1];
                        let ok = !inner.contains('[') && parse_token(inner).is_ok();
                        out.push((open..close, if ok { SpanKind::Token } else { SpanKind::BadToken }));
                        i = close;
                    }
                }
            }
        }
    }
    out
}

/// Rewrites every readable placeholder of a mask (or snippet) in the given language.
pub fn translate(src: &str, lang: Lang) -> String {
    let mut out = String::new();
    for (r, kind) in spans(src) {
        let piece = &src[r];
        if kind == SpanKind::Token
            && let Some(t) = parse_token(&piece[1..piece.len() - 1]).ok().and_then(|p| token_text(&p, lang)) {
                out.push_str(&t);
                continue;
            }
        out.push_str(piece);
    }
    out
}

impl Mask {
    pub fn parse(src: &str) -> Result<Mask, MaskError> {
        let mut parts = Vec::new();
        let mut text = String::new();
        let mut chars = src.chars().peekable();
        while let Some(c) = chars.next() {
            if c == ']' {
                return Err(MaskError::StrayClose);
            }
            if c != '[' {
                if FORBIDDEN.contains(&c) {
                    return Err(MaskError::Forbidden);
                }
                text.push(c);
                continue;
            }
            let mut tok = String::new();
            let mut closed = false;
            for c in chars.by_ref() {
                if c == ']' {
                    closed = true;
                    break;
                }
                tok.push(c);
            }
            if !closed {
                return Err(MaskError::MissingClose);
            }
            if !text.is_empty() {
                parts.push(Part::Text(std::mem::take(&mut text)));
            }
            parts.push(parse_token(&tok)?);
        }
        if !text.is_empty() {
            parts.push(Part::Text(text));
        }
        let has_ext = match parts.as_slice() {
            [.., Part::Text(t), Part::Ext] => t.ends_with('.'),
            [.., Part::Text(t)] => t.rsplit_once('.').is_some_and(|(_, e)| !e.is_empty() && !e.contains(' ')),
            _ => false,
        };
        Ok(Mask { parts, has_ext })
    }

    pub fn uses_counter(&self) -> bool {
        self.parts.contains(&Part::Counter)
    }

    pub fn uses_random(&self) -> bool {
        self.parts.iter().any(|p| matches!(p, Part::Random(_)))
    }

    pub fn apply(&self, f: &FileFacts, counter: &str, rng: &mut Rng, s: &Settings) -> (String, Missing) {
        let mut out = String::new();
        let mut missing = Missing::default();
        for p in &self.parts {
            match p {
                Part::Text(t) => out.push_str(t),
                Part::Name(r) => out.push_str(&slice(&f.stem, *r)),
                Part::Dir(r) => out.push_str(&slice(&f.dir, *r)),
                Part::Ext => out.push_str(&f.ext),
                Part::Counter => out.push_str(counter),
                Part::Width => match f.width {
                    Some(w) => out.push_str(&w.to_string()),
                    None => missing.size = true,
                },
                Part::Height => match f.height {
                    Some(h) => out.push_str(&h.to_string()),
                    None => missing.size = true,
                },
                Part::Random(n) => out.push_str(&rng.string(*n, s)),
                Part::Time(src, tp) => {
                    let t = match src {
                        Src::Modified => f.modified,
                        Src::Created => f.created,
                        Src::Taken => f.taken,
                    };
                    match t {
                        Some(t) => out.push_str(&fmt_time(&t, *tp)),
                        None => match src {
                            Src::Modified => missing.modified = true,
                            Src::Created => missing.created = true,
                            Src::Taken => missing.taken = true,
                        },
                    }
                }
            }
        }
        (out, missing)
    }

    /// Applies the letter case to a finished name, but never to its extension:
    /// the extension keeps the file's own case, or exactly what was typed into the mask.
    pub fn apply_case(&self, name: &str, case: LetterCase) -> String {
        if self.has_ext
            && let Some((stem, ext)) = name.rsplit_once('.') {
                return format!("{}.{ext}", case.apply(stem));
            }
        case.apply(name)
    }
}

fn slice(s: &str, r: Option<CharRange>) -> String {
    match r {
        None => s.to_string(),
        Some((a, b)) => {
            let chars: Vec<char> = s.chars().collect();
            let start = (a - 1).min(chars.len());
            let end = b.unwrap_or(chars.len()).min(chars.len()).max(start);
            chars[start..end].iter().collect()
        }
    }
}

pub fn fmt_time(t: &DateTime<Local>, p: TimePart) -> String {
    match p {
        TimePart::Date => format!("{:02}.{:02}.{:04}", t.day(), t.month(), t.year()),
        TimePart::RDate => format!("{:04}.{:02}.{:02}", t.year(), t.month(), t.day()),
        TimePart::Time => format!("{:02}.{:02}.{:02}", t.hour(), t.minute(), t.second()),
        TimePart::Day => format!("{:02}", t.day()),
        TimePart::Month => format!("{:02}", t.month()),
        TimePart::Year => format!("{:04}", t.year()),
        TimePart::Hour => format!("{:02}", t.hour()),
        TimePart::Minute => format!("{:02}", t.minute()),
        TimePart::Second => format!("{:02}", t.second()),
    }
}

/// Formats the counter value with its width and lead character.
pub fn counter_text(value: i64, s: &Settings) -> String {
    let neg = value < 0;
    let digits = value.unsigned_abs().to_string();
    let width = s.digits.max(1);
    let pad = width.saturating_sub(digits.len() + neg as usize);
    let mut out = String::new();
    if neg {
        out.push('-');
    }
    out.push_str(&s.lead.text().repeat(pad));
    out.push_str(&digits);
    out
}

/// Replaces every occurrence (case-sensitive) of `search`.
pub fn replace_all(s: &str, r: &Replace) -> String {
    if r.search.is_empty() {
        return s.to_string();
    }
    s.replace(&r.search, &r.replace)
}

/// Small random generator (xorshift) so no extra library is needed.
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng(seed | 1)
    }
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
    pub fn string(&mut self, n: usize, s: &Settings) -> String {
        let mut pool: Vec<char> = Vec::new();
        if s.rnd_upper {
            pool.extend('A'..='Z');
        }
        if s.rnd_lower {
            pool.extend('a'..='z');
        }
        if s.rnd_digits {
            pool.extend('0'..='9');
        }
        if s.rnd_extra {
            pool.extend(s.rnd_extra_chars.chars().filter(|c| !FORBIDDEN.contains(c) && !c.is_control()));
        }
        if pool.is_empty() {
            pool.extend('0'..='9');
        }
        (0..n).map(|_| pool[(self.next() % pool.len() as u64) as usize]).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn facts() -> FileFacts {
        FileFacts { stem: "Holiday photo".into(), ext: "jpg".into(), dir: "Pictures".into(), ..Default::default() }
    }

    #[test]
    fn basic() {
        let s = Settings { mask: "[DIR]_[ZAHL]_[NAME1-7].[TYP]".into(), ..Default::default() };
        let m = Mask::parse(&s.mask).unwrap();
        assert!(m.has_ext);
        let c = counter_text(7, &s);
        assert_eq!(m.apply(&facts(), &c, &mut Rng::new(1), &s).0, "Pictures_007_Holiday.jpg");
        let m = Mask::parse("[DIR]_[NUM]_[NAME1-7].[EXT]").unwrap();
        assert_eq!(m.apply(&facts(), &c, &mut Rng::new(1), &s).0, "Pictures_007_Holiday.jpg");
    }

    #[test]
    fn errors() {
        assert_eq!(Mask::parse("[NAME0-3]").unwrap_err(), MaskError::ZeroStart);
        assert_eq!(Mask::parse("[NAME5-3]").unwrap_err(), MaskError::RangeBackwards);
        assert_eq!(Mask::parse("[NAME").unwrap_err(), MaskError::MissingClose);
        assert_eq!(Mask::parse("a:b").unwrap_err(), MaskError::Forbidden);
        assert!(matches!(Mask::parse("[FOO]").unwrap_err(), MaskError::Unknown(_)));
        assert!(!Mask::parse("[NAME]").unwrap().has_ext);
        assert!(Mask::parse("[NAME].jpg").unwrap().has_ext);
        assert!(!Mask::parse("[NAME].[EXT]_x").unwrap().has_ext);
    }

    #[test]
    fn cases() {
        assert_eq!(LetterCase::Title.apply("hello big world"), "Hello Big World");
        assert_eq!(LetterCase::Alt1.apply("abcd"), "AbCd");
        assert_eq!(LetterCase::Alt2.apply("abcd"), "aBcD");
    }

    #[test]
    fn case_keeps_extension() {
        let m = Mask::parse("[NAME].[EXT]").unwrap();
        assert_eq!(m.apply_case("hello big world.jpg", LetterCase::Title), "Hello Big World.jpg");
        assert_eq!(m.apply_case("Photo.JPG", LetterCase::Lower), "photo.JPG");
        assert_eq!(m.apply_case("photo.jpg", LetterCase::Upper), "PHOTO.jpg");
        // a typed extension stays exactly as typed
        let m = Mask::parse("[NAME].Jpeg").unwrap();
        assert_eq!(m.apply_case("photo.Jpeg", LetterCase::Upper), "PHOTO.Jpeg");
        // without an extension the whole name changes
        let m = Mask::parse("[NAME]").unwrap();
        assert_eq!(m.apply_case("v1.final", LetterCase::Upper), "V1.FINAL");
    }

    #[test]
    fn translation() {
        let de = "[DATUM]_[ZAHL]_[AUFNAHMEJAHR]-[ERSTELLZEIT]_[ZUFALLSKETTE5]_[NAME2-]_[HÖHE].[TYP]";
        let en = "[DATE]_[NUM]_[TAKEN-YEAR]-[CREATED-TIME]_[RANDOM5]_[NAME2-]_[HEIGHT].[EXT]";
        assert_eq!(translate(de, Lang::En), en);
        assert_eq!(translate(en, Lang::De), de);
        // broken tokens and plain text are left alone
        assert_eq!(translate("a [FOO] [NAME", Lang::De), "a [FOO] [NAME");
        assert_eq!(translate("[c]", Lang::De), "[ZAHL]");
    }

    #[test]
    fn highlight_spans() {
        let s = spans("x[NAME]y[BAD][EXT");
        let kinds: Vec<SpanKind> = s.iter().map(|(_, k)| *k).collect();
        assert_eq!(kinds, vec![SpanKind::Text, SpanKind::Token, SpanKind::Text, SpanKind::BadToken, SpanKind::BadToken]);
    }

    #[test]
    fn missing_data() {
        let s = Settings::default();
        let m = Mask::parse("[TAKEN-DATE]_[WIDTH]").unwrap();
        let (_, miss) = m.apply(&facts(), "1", &mut Rng::new(1), &s);
        assert!(miss.taken && miss.size && !miss.modified);
    }
}
