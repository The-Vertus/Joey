//! Simple INI-style storage for settings, saved presets, snippets and the rename log.

use crate::mask::{LeadChar, LetterCase, Replace, Settings, MAX_RULES};
use std::collections::BTreeMap;
use std::path::PathBuf;

pub fn data_dir() -> PathBuf {
    let base = dirs::config_dir().or_else(dirs::home_dir).unwrap_or_else(|| PathBuf::from("."));
    let d = base.join("Joey");
    let _ = std::fs::create_dir_all(&d);
    d
}

pub fn path(name: &str) -> PathBuf {
    data_dir().join(name)
}

pub type Sections = BTreeMap<String, BTreeMap<String, String>>;

fn esc(v: &str) -> String {
    v.replace('\\', "\\\\").replace('\n', "\\n")
}
fn unesc(v: &str) -> String {
    let mut out = String::new();
    let mut it = v.chars();
    while let Some(c) = it.next() {
        if c == '\\' {
            match it.next() {
                Some('n') => out.push('\n'),
                Some(o) => out.push(o),
                None => {}
            }
        } else {
            out.push(c);
        }
    }
    out
}

pub fn read_ini(name: &str) -> Sections {
    let mut out = Sections::new();
    let Ok(text) = std::fs::read_to_string(path(name)) else { return out };
    let mut cur = String::new();
    for line in text.lines() {
        let l = line.trim_end_matches('\r');
        if let Some(s) = l.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
            cur = unesc(s);
            out.entry(cur.clone()).or_default();
        } else if let Some((k, v)) = l.split_once('=') {
            out.entry(cur.clone()).or_default().insert(k.trim().to_string(), unesc(v));
        }
    }
    out
}

pub fn write_ini(name: &str, s: &Sections) {
    let mut text = String::new();
    for (sec, kv) in s {
        text.push_str(&format!("[{}]\n", esc(sec)));
        for (k, v) in kv {
            text.push_str(&format!("{}={}\n", k, esc(v)));
        }
        text.push('\n');
    }
    let _ = std::fs::write(path(name), text);
}

pub fn settings_to_map(s: &Settings) -> BTreeMap<String, String> {
    let mut m = BTreeMap::new();
    let b = |x: bool| if x { "1".to_string() } else { "0".to_string() };
    m.insert("Maske".into(), s.mask.clone());
    m.insert("Start".into(), s.start.to_string());
    m.insert("Step".into(), s.step.to_string());
    m.insert("Digits".into(), s.digits.to_string());
    m.insert("LeadZeros".into(), s.lead.key().into());
    m.insert("LetterCase".into(), s.case.key().into());
    m.insert("ReplaceOn".into(), b(s.replace_on));
    m.insert("ReplaceCount".into(), s.replaces.len().to_string());
    for (i, r) in s.replaces.iter().enumerate() {
        m.insert(format!("Search{}", i + 1), r.search.clone());
        m.insert(format!("Replace{}", i + 1), r.replace.clone());
        m.insert(format!("SearchInNeu{}", i + 1), b(r.in_new));
    }
    m.insert("ZufallGross".into(), b(s.rnd_upper));
    m.insert("ZufallKlein".into(), b(s.rnd_lower));
    m.insert("ZufallZahl".into(), b(s.rnd_digits));
    m.insert("ZufallExtra".into(), b(s.rnd_extra));
    m.insert("ZufallExtraChars".into(), s.rnd_extra_chars.clone());
    m
}

pub fn settings_from_map(m: &BTreeMap<String, String>) -> Settings {
    let mut s = Settings::default();
    let get = |k: &str| m.get(k).cloned();
    let flag = |k: &str, d: bool| m.get(k).map(|v| v == "1").unwrap_or(d);
    if let Some(v) = get("Maske") {
        s.mask = v;
    }
    if let Some(v) = get("Start").and_then(|v| v.parse().ok()) {
        s.start = v;
    }
    if let Some(v) = get("Step").and_then(|v| v.parse().ok()) {
        s.step = v;
    }
    if let Some(v) = get("Digits").and_then(|v| v.parse::<usize>().ok()) {
        s.digits = v.clamp(1, 12);
    }
    if let Some(v) = get("LeadZeros") {
        s.lead = LeadChar::from_key(&v);
    }
    if let Some(v) = get("LetterCase") {
        s.case = LetterCase::from_key(&v);
    }
    let rule = |i: usize| Replace {
        search: get(&format!("Search{i}")).unwrap_or_default(),
        replace: get(&format!("Replace{i}")).unwrap_or_default(),
        in_new: flag(&format!("SearchInNeu{i}"), false),
    };
    if m.contains_key("ReplaceOn") {
        s.replace_on = flag("ReplaceOn", false);
        let n = get("ReplaceCount").and_then(|v| v.parse::<usize>().ok()).unwrap_or(0).min(MAX_RULES);
        s.replaces = (1..=n).map(rule).collect();
    } else {
        // Older files: three fixed rows, each with its own "active" box.
        for i in 1..=3 {
            let r = rule(i);
            if flag(&format!("SearchAktiv{i}"), false) && !r.search.is_empty() {
                s.replaces.push(r);
            }
        }
        s.replace_on = !s.replaces.is_empty();
    }
    s.rnd_upper = flag("ZufallGross", s.rnd_upper);
    s.rnd_lower = flag("ZufallKlein", s.rnd_lower);
    s.rnd_digits = flag("ZufallZahl", s.rnd_digits);
    s.rnd_extra = flag("ZufallExtra", s.rnd_extra);
    if let Some(v) = get("ZufallExtraChars") {
        s.rnd_extra_chars = v;
    }
    s
}

/// Snippets (formerly "user keys"): pieces of text the user inserts often.
pub fn read_snippets() -> Vec<String> {
    let ini = read_ini(KEYS_FILE);
    let Some(m) = ini.get("Tasten") else { return Vec::new() };
    let mut keyed: Vec<(usize, String)> = m
        .iter()
        .filter_map(|(k, v)| k.strip_prefix("Taste").and_then(|n| n.parse::<usize>().ok()).map(|n| (n, v.clone())))
        .filter(|(_, v)| !v.trim().is_empty())
        .collect();
    keyed.sort();
    keyed.into_iter().map(|(_, v)| v).collect()
}

pub fn write_snippets(list: &[String]) {
    let mut m = BTreeMap::new();
    for (i, k) in list.iter().enumerate() {
        m.insert(format!("Taste{}", i + 1), k.clone());
    }
    let mut ini = Sections::new();
    ini.insert("Tasten".into(), m);
    write_ini(KEYS_FILE, &ini);
}

pub fn append_log(lines: &[String]) {
    use std::io::Write;
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path(LOG_FILE)) {
        for l in lines {
            let _ = writeln!(f, "{l}");
        }
    }
}

pub const SETTINGS_FILE: &str = "Joey.ini";
pub const MASKS_FILE: &str = "Joey-Masken.ini";
pub const KEYS_FILE: &str = "Joey-Tasten.ini";
pub const LOG_FILE: &str = "Joey-Protokoll.txt";

/// Opens a file or folder with the system's default program.
pub fn open_with_system(p: &std::path::Path) {
    #[cfg(target_os = "windows")]
    let r = std::process::Command::new("explorer").arg(p).spawn();
    #[cfg(target_os = "macos")]
    let r = std::process::Command::new("open").arg(p).spawn();
    #[cfg(all(unix, not(target_os = "macos")))]
    let r = std::process::Command::new("xdg-open").arg(p).spawn();
    let _ = r;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_round_trip() {
        let mut s = Settings::default();
        s.mask = "[NAME]_x.[EXT]".into();
        s.replace_on = true;
        s.replaces = vec![Replace { search: "a".into(), replace: "b".into(), in_new: true }, Replace { search: "c".into(), replace: String::new(), in_new: false }];
        s.case = LetterCase::Title;
        assert_eq!(settings_from_map(&settings_to_map(&s)), s);
    }

    #[test]
    fn reads_old_format() {
        let mut m = BTreeMap::new();
        m.insert("Maske".to_string(), "[NAME].[TYP]".to_string());
        m.insert("SearchAktiv1".to_string(), "1".to_string());
        m.insert("Search1".to_string(), "x".to_string());
        m.insert("Replace1".to_string(), "y".to_string());
        m.insert("SearchAktiv2".to_string(), "0".to_string());
        m.insert("Search2".to_string(), "unused".to_string());
        let s = settings_from_map(&m);
        assert!(s.replace_on);
        assert_eq!(s.replaces.len(), 1);
        assert_eq!(s.replaces[0].search, "x");
    }
}
