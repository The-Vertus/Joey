//! English and German texts. Every string of the UI lives here, both languages side by side.
//! `{}` marks a value that is filled in with [`f`], in order.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lang {
    En,
    De,
}

impl Lang {
    pub fn key(self) -> &'static str {
        match self {
            Lang::En => "en",
            Lang::De => "de",
        }
    }
    pub fn from_key(s: &str) -> Self {
        if s.trim().to_lowercase().starts_with("de") { Lang::De } else { Lang::En }
    }
}

pub fn tr(lang: Lang) -> &'static Tr {
    match lang {
        Lang::En => &EN,
        Lang::De => &DE,
    }
}

/// Fills the `{}` marks of a text in order.
pub fn f(text: &str, args: &[&dyn std::fmt::Display]) -> String {
    let mut out = String::new();
    let mut rest = text;
    let mut i = 0;
    while let Some(at) = rest.find("{}") {
        out.push_str(&rest[..at]);
        if let Some(a) = args.get(i) {
            out.push_str(&a.to_string());
        }
        i += 1;
        rest = &rest[at + 2..];
    }
    out.push_str(rest);
    out
}

/// Picks the singular or plural text for a count and fills in the count.
pub fn pl(n: usize, one: &str, many: &str) -> String {
    f(if n == 1 { one } else { many }, &[&n])
}

macro_rules! texts {
    ($($key:ident: $en:expr, $de:expr;)*) => {
        pub struct Tr { $(pub $key: &'static str,)* }
        pub const EN: Tr = Tr { $($key: $en,)* };
        pub const DE: Tr = Tr { $($key: $de,)* };
    };
}

texts! {
    // header
    add_files: "Add files", "Dateien hinzufügen";
    add_folder: "Add folder", "Ordner hinzufügen";
    tip_add_files: "Choose files to add to the list (or drop them onto the window)", "Dateien für die Liste auswählen (oder einfach ins Fenster ziehen)";
    tip_add_folder: "Adds every file of a folder", "Fügt alle Dateien eines Ordners hinzu";
    tip_history: "Rename history and Undo", "Verlauf und Rückgängig";
    tip_help: "Help, placeholder reference and About (F1)", "Hilfe, Platzhalter-Übersicht und Info (F1)";
    tip_settings: "Settings", "Einstellungen";

    // settings menu
    settings: "Settings", "Einstellungen";
    language: "Language", "Sprache";
    appearance: "Appearance", "Darstellung";
    theme_system: "System", "System";
    theme_light: "Light", "Hell";
    theme_dark: "Dark", "Dunkel";
    list_text_size: "List text size", "Schriftgröße der Liste";
    show_tooltips: "Show tooltips", "Tooltips anzeigen";
    keep_on_top: "Keep window on top", "Fenster immer im Vordergrund";
    open_data_folder: "Open data folder", "Datenordner öffnen";
    open_log: "Open rename log", "Protokoll öffnen";
    clear_log: "Clear rename log…", "Protokoll löschen…";

    // help menu
    how_it_works: "How it works", "So funktioniert's";
    step1: "Drop files or folders into the list.", "Dateien oder Ordner in die Liste ziehen.";
    step2: "Build the name pattern on the right; the list previews every new name.", "Rechts das Namensmuster bauen – die Liste zeigt jeden neuen Namen vorab.";
    step3: "Fix anything marked red, then press Rename.", "Rot markierte Probleme beheben, dann auf Umbenennen klicken.";
    placeholder_reference: "Placeholder reference", "Platzhalter-Übersicht";
    keyboard_shortcuts: "Keyboard shortcuts", "Tastenkürzel";
    about_joey: "About Joey", "Über Joey";

    // history menu
    rename_history: "Rename history", "Verlauf";
    history_empty: "Nothing renamed in this session yet.", "In dieser Sitzung wurde noch nichts umbenannt.";
    history_time: "Today, {}", "Heute, {}";
    history_one: "{} file renamed", "{} Datei umbenannt";
    history_many: "{} files renamed", "{} Dateien umbenannt";
    undo: "Undo", "Rückgängig";
    open_full_log: "Open full log", "Ganzes Protokoll öffnen";

    // list
    files_one: "{} file", "{} Datei";
    files_many: "{} files", "{} Dateien";
    checked_count: "{} checked", "{} markiert";
    in_folder: "in {}", "in {}";
    in_folders: "in {} folders", "in {} Ordnern";
    filter_all: "All", "Alle";
    filter_changing: "Will change", "Ändern sich";
    filter_issues: "Issues", "Probleme";
    tip_up: "Move checked files up by one (changes the counter order)", "Markierte Dateien eine Position nach oben (ändert die Zählerfolge)";
    tip_down: "Move checked files down by one", "Markierte Dateien eine Position nach unten";
    tip_copy: "Copy the list of old → new names to the clipboard", "Liste alter → neuer Namen in die Zwischenablage kopieren";
    tip_clear: "Remove all files from the list (files on disk are not touched)", "Alle Dateien aus der Liste entfernen (die Dateien selbst bleiben unverändert)";
    tip_check_all: "Check all / none. Right-click for more", "Alle / keine markieren. Rechtsklick für mehr";
    check_all: "Check all", "Alle markieren";
    check_none: "Check none", "Keine markieren";
    invert_selection: "Invert selection", "Auswahl umkehren";
    col_original: "Original name", "Alter Name";
    col_new: "New name", "Neuer Name";
    col_folder: "Folder", "Ordner";
    col_size: "Size", "Größe";
    date_column: "Date column", "Datumsspalte";
    tip_date_col: "Choose which date this column shows", "Wählen, welches Datum diese Spalte zeigt";
    sort_by_date: "Sort by this date", "Nach diesem Datum sortieren";
    badge_skipped: "skipped", "übersprungen";
    badge_unchanged: "unchanged", "unverändert";
    badge_conflict: "conflict", "Konflikt";
    badge_missing: "missing data", "Daten fehlen";
    nothing_for_filter: "Nothing to show for this filter.", "Für diesen Filter gibt es nichts anzuzeigen.";
    st_ok: "Will be renamed", "Wird umbenannt";
    st_same: "The name stays the same", "Der Name bleibt gleich";
    msg_mask: "The pattern has an error", "Das Muster enthält einen Fehler";
    msg_empty: "The new name is empty", "Der neue Name ist leer";
    msg_forbidden: "Contains a character that is not allowed in file names (\\ / : * ? \" < > |)", "Enthält ein Zeichen, das in Dateinamen nicht erlaubt ist (\\ / : * ? \" < > |)";
    msg_duplicate: "{} files would get this name. Add {} or a time to the pattern.", "{} Dateien bekämen diesen Namen. Fügen Sie {} oder eine Uhrzeit ins Muster ein.";
    msg_clash: "Another file already has this name", "Eine andere Datei heißt bereits so";
    msg_missing: "This file has no {}; that part is left empty", "Diese Datei hat kein {} – dieser Teil bleibt leer";
    msg_none_checked: "There are no checked files in the list.", "In der Liste sind keine Dateien markiert.";
    miss_taken: "photo date (Exif)", "Aufnahmedatum (Exif)";
    miss_created: "creation date", "Erstelldatum";
    miss_modified: "change date", "Änderungsdatum";
    miss_size: "picture size", "Bildgröße";
    or_word: " or ", " oder ";
    pattern_error_name: "‹ pattern error ›", "‹ Maskenfehler ›";
    drop_title: "Drop files or folders here", "Dateien oder Ordner hierher ziehen";
    drop_text: "Joey reads names, dates, Exif capture dates and picture sizes, then shows every new name before anything is changed.", "Joey liest Namen, Datumsangaben, Exif-Aufnahmedaten und Bildgrößen und zeigt jeden neuen Namen, bevor etwas geändert wird.";
    drop_overlay: "Drop to add", "Loslassen zum Hinzufügen";
    copy_before: "Before", "Vorher";
    copy_after: "After", "Nachher";

    // rules panel
    rename_rules: "Rename rules", "Umbenennungsregeln";
    presets: "Presets", "Vorlagen";
    tip_presets: "Load, save or reset a preset (all rules together)", "Vorlage laden, speichern oder zurücksetzen (alle Regeln zusammen)";
    default_preset: "Default", "Standard";
    unsaved_changes: "Unsaved changes", "Nicht gespeichert";
    save_rules_as: "Save current rules as…", "Aktuelle Regeln speichern als…";
    sec_pattern: "Name pattern", "Namensmuster";
    sec_random: "Random text", "Zufallstext";
    sec_counter: "Counter", "Zähler";
    sec_replace: "Find & replace", "Suchen & Ersetzen";
    sec_case: "Letter case", "Schreibweise";
    not_in_pattern: "{} not in pattern", "{} nicht im Muster";
    off: "Off", "Aus";
    no_rules_yet: "no rules yet", "noch keine Regeln";
    rules_one: "{} rule", "{} Regel";
    rules_many: "{} rules", "{} Regeln";
    tip_replace_switch: "Turn all find & replace rules on or off", "Alle Such- und Ersetzungsregeln ein- oder ausschalten";

    // pattern
    valid_ok: "Pattern is valid and keeps the file extension.", "Muster ist gültig und behält die Dateiendung.";
    valid_noext: "No .{} at the end, so the files lose their extension.", "Kein .{} am Ende – die Dateien verlieren ihre Endung.";
    add_ext_btn: "Add .{}", ".{} anfügen";
    insert_at_cursor: "Insert at cursor", "An der Cursorposition einfügen";
    cat_file: "File", "Datei";
    cat_date: "Date", "Datum";
    cat_number: "Number", "Zahl";
    cat_snippets: "Snippets", "Bausteine";
    src_modified: "Modified", "Geändert";
    src_created: "Created", "Erstellt";
    src_taken: "Photo taken", "Aufnahme";
    tok_name: "Name", "Name";
    tok_ext: "Extension", "Endung";
    tok_dir: "Folder", "Ordner";
    tok_name_part: "First 4 letters", "Erste 4 Zeichen";
    tok_counter: "Counter", "Zähler";
    tok_width: "Width", "Breite";
    tok_height: "Height", "Höhe";
    tok_random: "Random text", "Zufallstext";
    tp_date: "Date", "Datum";
    tp_rdate: "Date (Y.M.D)", "Datum (J.M.T)";
    tp_time: "Time", "Uhrzeit";
    tp_year: "Year", "Jahr";
    tp_month: "Month", "Monat";
    tp_day: "Day", "Tag";
    tp_hour: "Hour", "Stunde";
    tp_minute: "Minute", "Minute";
    tp_second: "Second", "Sekunde";
    tip_insert: "Inserts {}", "Fügt {} ein";
    tip_snippet: "Inserts “{}”. Right-click to edit or delete.", "Fügt „{}“ ein. Rechtsklick zum Bearbeiten oder Löschen.";
    new_snippet: "New snippet", "Neuer Baustein";
    tip_new_snippet: "Save a piece of text you use often", "Einen oft benutzten Text speichern";
    edit: "Edit…", "Bearbeiten…";
    delete: "Delete", "Löschen";
    err_stray_close: "“]” without a matching “[”", "„]“ ohne passendes „[“";
    err_missing_close: "The closing bracket “]” is missing", "Die schließende Klammer „]“ fehlt";
    err_forbidden: "The characters \\ / : * ? \" < > | are not allowed in file names", "Die Zeichen \\ / : * ? \" < > | sind in Dateinamen nicht erlaubt";
    err_number_expected: "A number was expected", "Es wurde eine Zahl erwartet";
    err_number_too_big: "The number is too big", "Die Zahl ist zu groß";
    err_zero_start: "Zero is not allowed as the start of a range", "Null ist als Bereichsbeginn nicht zulässig";
    err_range_backwards: "The end of the range is smaller than its start", "Das Bereichsende ist kleiner als der Bereichsanfang";
    err_zero_length: "Zero is not allowed as a length", "Null ist als Länge nicht zulässig";
    err_unknown: "Unknown placeholder [{}]", "Unbekannter Platzhalter [{}]";

    // random
    random_shown: "Shown because the pattern uses {}. Build it from:", "Erscheint, weil das Muster {} enthält. Zusammensetzen aus:";
    rnd_extra: "Extra", "Extra";
    new_random: "New random texts", "Neue Zufallstexte";

    // counter
    start_at: "Start at", "Beginnen bei";
    step: "Step", "Schrittweite";
    digits: "Digits", "Stellen";
    pad_with: "Pad with", "Auffüllen mit";
    lead_zero: "Zeros (007)", "Nullen (007)";
    lead_underscore: "Underscores (__7)", "Unterstrichen (__7)";
    lead_space: "Spaces (␣␣7)", "Leerzeichen (␣␣7)";
    lead_none: "Nothing (7)", "Nichts (7)";
    counter_hint: "Gives {} in list order. Sort or move files to change the order.", "Ergibt {} in Listenreihenfolge. Sortieren oder Verschieben ändert die Reihenfolge.";
    counter_unused: "The pattern has no {}, so these settings have no effect.", "Das Muster enthält kein {} – diese Einstellungen wirken nicht.";
    add_counter: "Add a counter", "Zähler einfügen";

    // find & replace
    find: "Find", "Suchen";
    replace_with: "Replace with", "Ersetzen durch";
    before_pattern: "Before pattern (original name)", "Vor dem Muster (alter Name)";
    after_pattern: "After pattern", "Nach dem Muster";
    add_rule: "Add rule", "Regel hinzufügen";
    tip_remove_rule: "Remove rule", "Regel entfernen";
    replace_help: "Case-sensitive. “Before pattern” changes what {} gives; “after pattern” changes the finished name.", "Groß-/Kleinschreibung zählt. „Vor dem Muster“ ändert, was {} liefert; „nach dem Muster“ ändert den fertigen Namen.";

    // letter case
    case_keep: "Keep as is", "Beibehalten";
    case_upper: "UPPER CASE", "GROSSBUCHSTABEN";
    case_lower: "lower case", "kleinbuchstaben";
    case_title: "Title Case", "Wortanfänge Groß";
    case_alt1: "AlTeRnAtE 1", "WeChSeLnD 1";
    case_alt2: "aLtErNaTe 2", "wEcHsElNd 2";
    case_help: "The file extension always keeps its case.", "Die Dateiendung behält immer ihre Schreibweise.";

    // footer
    no_files_yet: "No files yet", "Noch keine Dateien";
    will_change: "{} will change", "{} ändern sich";
    unchanged: "{} unchanged", "{} unverändert";
    missing_data: "{} missing data", "{} mit fehlenden Daten";
    conflicts_one: "{} conflict", "{} Konflikt";
    conflicts_many: "{} conflicts", "{} Konflikte";
    ext_removed: "extension will be removed", "Endung wird entfernt";
    btn_rename_one: "Rename {} file", "{} Datei umbenennen";
    btn_rename_many: "Rename {} files", "{} Dateien umbenennen";
    btn_add_files_first: "Add files to start", "Zuerst Dateien hinzufügen";
    btn_fix_pattern: "Fix the pattern first", "Zuerst das Muster korrigieren";
    btn_fix_one: "Fix {} conflict first", "Zuerst {} Konflikt beheben";
    btn_fix_many: "Fix {} conflicts first", "Zuerst {} Konflikte beheben";
    btn_nothing: "Nothing to rename", "Nichts umzubenennen";
    btn_renaming: "Renaming… {} / {}", "Umbenennen… {} / {}";
    btn_undoing: "Undoing… {} / {}", "Rückgängig… {} / {}";
    tip_rename: "Renames all checked files (Ctrl+Enter)", "Benennt alle markierten Dateien um (Strg+Enter)";
    footnote: "Every rename is logged", "Jede Umbenennung wird protokolliert";
    history_link: "History", "Verlauf";

    // toasts
    toast_renamed_one: "{} file renamed", "{} Datei umbenannt";
    toast_renamed_many: "{} files renamed", "{} Dateien umbenannt";
    toast_undone: "Undone. The original names are back.", "Rückgängig gemacht – die alten Namen sind zurück.";
    toast_copied: "Copied the list of old and new names", "Liste der alten und neuen Namen kopiert";
    toast_cleared: "List cleared (files on disk are untouched)", "Liste geleert (die Dateien selbst bleiben unverändert)";
    toast_added_one: "{} file added", "{} Datei hinzugefügt";
    toast_added_many: "{} files added", "{} Dateien hinzugefügt";
    toast_preset_loaded: "Preset “{}” loaded", "Vorlage „{}“ geladen";
    toast_preset_saved: "Preset “{}” saved", "Vorlage „{}“ gespeichert";
    toast_log_deleted: "The rename log was deleted", "Das Protokoll wurde gelöscht";
    toast_no_log: "Nothing has been renamed yet, so there is no log", "Es wurde noch nichts umbenannt, daher gibt es kein Protokoll";
    toast_errors_one: "Renaming finished with {} error", "Umbenennen mit {} Fehler beendet";
    toast_errors_many: "Renaming finished with {} errors", "Umbenennen mit {} Fehlern beendet";
    toast_stopped: "Renaming stopped – nothing was changed", "Umbenennen abgebrochen – nichts wurde geändert";

    // dialogs
    ok: "OK", "OK";
    cancel: "Cancel", "Abbrechen";
    close: "Close", "Schließen";
    save: "Save", "Speichern";
    continue_btn: "Rename now", "Jetzt umbenennen";
    backup_title: "Before the first rename", "Vor dem ersten Umbenennen";
    backup_text: "Joey renames files directly on disk. You can undo the last rename from the toast or the history, and every rename is written to the log.\n\nFor your first tries, a backup of the files is still a good idea. This note is shown only once.", "Joey benennt Dateien direkt auf der Festplatte um. Die letzte Umbenennung lässt sich über die Meldung oder den Verlauf rückgängig machen, und jede Umbenennung steht im Protokoll.\n\nFür die ersten Versuche ist eine Sicherungskopie trotzdem eine gute Idee. Dieser Hinweis erscheint nur einmal.";
    save_preset_title: "Save rules as preset", "Regeln als Vorlage speichern";
    save_preset_text: "Saves the pattern and all other rules under a name of your choice.", "Speichert das Muster und alle anderen Regeln unter einem Namen Ihrer Wahl.";
    overwrite_title: "Overwrite preset?", "Vorlage überschreiben?";
    overwrite_text: "A preset named “{}” already exists. Do you want to overwrite it?", "Eine Vorlage namens „{}“ gibt es bereits. Möchten Sie sie überschreiben?";
    overwrite_btn: "Overwrite", "Überschreiben";
    delete_preset_title: "Delete preset?", "Vorlage löschen?";
    delete_preset_text: "Do you really want to delete the preset “{}”?", "Möchten Sie die Vorlage „{}“ wirklich löschen?";
    snippet_title_new: "New snippet", "Neuer Baustein";
    snippet_title_edit: "Edit snippet", "Baustein bearbeiten";
    snippet_text: "Text (and placeholders) to insert into the pattern. Leave it empty to delete the snippet.", "Text (auch mit Platzhaltern), der ins Muster eingefügt wird. Leer lassen, um den Baustein zu löschen.";
    clear_log_title: "Clear rename log?", "Protokoll löschen?";
    clear_log_text: "This deletes the record of every rename so far. It cannot be undone.", "Damit wird die Aufzeichnung aller bisherigen Umbenennungen gelöscht. Das lässt sich nicht rückgängig machen.";
    about_text: "Easy renaming of countless files – on Windows, macOS and Linux.", "Einfaches Umbenennen unzähliger Dateien – unter Windows, macOS und Linux.";
    version: "Version {}", "Version {}";
    data_folder: "Data folder: {}", "Datenordner: {}";
    rename_failed_title: "Renaming stopped", "Umbenennen abgebrochen";
    rename_failed_text: "The following file could not be renamed:\n{}\n\n{}\n\nAll files keep their old names.", "Folgende Datei konnte nicht umbenannt werden:\n{}\n\n{}\n\nAlle Dateien behalten ihre alten Namen.";
    rename_errors_text: "The following file(s) could not be renamed:", "Folgende Datei(en) konnten nicht umbenannt werden:";
    undo_impossible: "Undo is not possible", "Rückgängig nicht möglich";
    undo_missing: "This file no longer exists under its new name:\n{}", "Diese Datei gibt es unter ihrem neuen Namen nicht mehr:\n{}";
    undo_taken: "Another file now uses this old name:\n{}", "Eine andere Datei verwendet jetzt diesen alten Namen:\n{}";
    sc_add_files: "Add files", "Dateien hinzufügen";
    sc_add_folder: "Add folder", "Ordner hinzufügen";
    sc_rename: "Rename the checked files", "Markierte Dateien umbenennen";
    sc_undo: "Undo the last rename (when no text field is active)", "Letzte Umbenennung rückgängig machen (wenn kein Textfeld aktiv ist)";
    sc_help: "Placeholder reference", "Platzhalter-Übersicht";

    // placeholder reference
    ref_intro: "Placeholders in square brackets are replaced for every file. Click a chip under the pattern to insert one.", "Platzhalter in eckigen Klammern werden für jede Datei ersetzt. Ein Klick auf einen Baustein unter dem Muster fügt ihn ein.";
    d_name: "old name without extension", "alter Name ohne Endung";
    d_ext: "old extension (without dot)", "alte Endung (ohne Punkt)";
    d_dir: "name of the file's folder", "Name des Ordners der Datei";
    d_name_range: "characters 1 to 4 of the name", "Zeichen 1 bis 4 des Namens";
    d_name_from: "the name from character 5 on (works for [DIR] too)", "der Name ab Zeichen 5 (geht auch mit [DIR])";
    d_counter: "counter (see the Counter section)", "Zähler (siehe Abschnitt Zähler)";
    d_width: "picture width in pixels", "Bildbreite in Pixeln";
    d_height: "picture height in pixels", "Bildhöhe in Pixeln";
    d_random: "random text of 8 characters (any length)", "Zufallstext aus 8 Zeichen (beliebige Länge)";
    d_sources: "Dates and times above use the last change. For the creation time write {}, for the photo's Exif capture time {} – the same works for every date and time part.", "Die Datumsangaben oben beziehen sich auf die letzte Änderung. Für die Erstellung schreiben Sie {}, für das Exif-Aufnahmedatum eines Fotos {} – das gilt für alle Datums- und Zeitteile.";
    d_other_lang: "The grey column shows the same placeholder in the other language. Both spellings always work.", "Die graue Spalte zeigt denselben Platzhalter in der anderen Sprache. Beide Schreibweisen funktionieren immer.";
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fills_values() {
        assert_eq!(f("{} of {}", &[&1, &"x"]), "1 of x");
        assert_eq!(pl(1, "{} file", "{} files"), "1 file");
        assert_eq!(pl(3, "{} file", "{} files"), "3 files");
    }

    #[test]
    fn same_number_of_marks_in_both_languages() {
        // A cheap guard against translations that drop or add a value.
        let pairs = [
            (EN.msg_duplicate, DE.msg_duplicate),
            (EN.counter_hint, DE.counter_hint),
            (EN.rename_failed_text, DE.rename_failed_text),
            (EN.btn_renaming, DE.btn_renaming),
            (EN.d_sources, DE.d_sources),
        ];
        for (en, de) in pairs {
            assert_eq!(en.matches("{}").count(), de.matches("{}").count(), "{en}");
        }
    }
}
