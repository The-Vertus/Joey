# Joey

Joey renames many files at once. You build a name pattern from placeholders such as the old name,
a counter, the photo's capture date or the picture size; Joey shows every new name before anything
is changed, flags problems per file, and renames with one click. The last rename can be undone.

Joey is a cross-platform rebuild of the Windows program **JOE RENAME**, written in Rust with
[egui](https://github.com/emilk/egui). The interface is in English and German.

## Contents

- [Using Joey](#using-joey)
- [How renaming works](#how-renaming-works)
  - [Placeholders](#placeholders)
  - [Counter](#counter)
  - [Random text](#random-text)
  - [Find & replace](#find--replace)
  - [Letter case](#letter-case)
  - [Checks](#checks)
  - [Renaming, undo and the log](#renaming-undo-and-the-log)
- [Settings and data files](#settings-and-data-files)
- [Building](#building)
- [Project layout](#project-layout)
- [Differences from JOE RENAME](#differences-from-joe-rename)

## Using Joey

1. **Add files.** Drop files or folders onto the window, or use *Add files* / *Add folder*.
   A folder adds the files directly inside it (not its subfolders). Files and folders given on
   the command line are added at start.
2. **Build the pattern** in the *Rename rules* panel on the right. The list shows each new name
   as you type. Click a chip under the pattern to insert a placeholder at the cursor; each chip
   shows what it gives for the first checked file.
3. **Fix anything marked red**, then press **Rename N files**.

The list:

- Only checked files are renamed. Click a row to check or uncheck it; the header checkbox checks
  all or none, and right-clicking it offers *Invert selection*.
- Each row has a status: will change (green), unchanged, skipped (unchecked), missing data
  (amber) or conflict (red). Hover the status dot for the reason.
- *All / Will change / Issues* filters the rows. Click a column header to sort. The last column
  shows the photo's capture date, the modified date or the created date – click its header to choose.
- The arrow buttons move the checked files up or down by one (this changes the counter order).
  The copy button puts a tab-separated *Before / After* list on the clipboard. The bin button
  empties the list; the files themselves are not touched.

Presets: the button at the top of the rules panel saves all rules under a name, loads them again,
deletes them, or goes back to the default (`[NAME].[EXT]`). It reads *Unsaved changes* when the
rules differ from the loaded preset.

Keyboard shortcuts (⌘ instead of Ctrl on macOS):

| Keys | Action |
|---|---|
| Ctrl+O | Add files |
| Ctrl+Shift+O | Add folder |
| Ctrl+Enter | Rename the checked files |
| Ctrl+Z | Undo the last rename (when no text field is active) |
| F1 | Placeholder reference |

## How renaming works

Each new name is made in four steps:

1. **Find & replace "before pattern"** changes the old name (without extension), i.e. what `[NAME]` gives.
2. **The pattern** is filled in for the file.
3. **Find & replace "after pattern"** changes the finished name.
4. **Letter case** is applied – never to the extension (see [Letter case](#letter-case)).

### Placeholders

Placeholders are written in square brackets and are not case-sensitive. Every placeholder has an
English and a German spelling; **both are always accepted**. The pattern field and the insert
chips use the spelling of the current interface language, and switching the language rewrites the
pattern.

| English | German | Gives |
|---|---|---|
| `[NAME]` | `[NAME]` | old name without extension |
| `[EXT]` (also `[TYPE]`) | `[TYP]` | old extension, without the dot |
| `[DIR]` | `[DIR]` | name of the folder the file is in |
| `[NUM]` (also `[C]`) | `[ZAHL]` | the counter |
| `[WIDTH]` | `[BREITE]` | picture width in pixels |
| `[HEIGHT]` | `[HÖHE]` (also `[HOEHE]`) | picture height in pixels |
| `[RANDOMn]` | `[ZUFALLSKETTEn]` | random text of *n* characters (1–200; without *n*: 8) |

Parts of a name: `[NAMEa-b]` gives characters *a* to *b* (counted from 1), `[NAMEa-]` from
character *a* to the end, `[NAMEa]` only character *a*. The same works for `[DIR]`.

Dates and times. Without a prefix they come from the file's last change:

| English | German | Format |
|---|---|---|
| `[DATE]` | `[DATUM]` | DD.MM.YYYY |
| `[RDATE]` | `[RDATUM]` | YYYY.MM.DD |
| `[TIME]` | `[ZEIT]` | HH.MM.SS (`:` is not allowed in file names) |
| `[YEAR]` `[MONTH]` `[DAY]` | `[JAHR]` `[MONAT]` `[TAG]` | YYYY, MM, DD |
| `[HOUR]` `[MINUTE]` `[SECOND]` | `[STUNDE]` `[MINUTE]` `[SEKUNDE]` | HH, MM, SS (short: `[H]` `[M]` `[S]`) |

Put a prefix in front for another source:

| Source | English | German | Example |
|---|---|---|---|
| creation time | `CREATED-` | `ERSTELL` | `[CREATED-YEAR]` / `[ERSTELLJAHR]` |
| photo capture time (Exif) | `TAKEN-` | `AUFNAHME` | `[TAKEN-DATE]` / `[AUFNAHMEDATUM]` |

The capture time is read from the Exif tag *DateTimeOriginal* (or *DateTime* if that is missing);
picture sizes are read from the file header. Both only for image types (jpg, png, gif, bmp, tif,
webp, heic, raw formats and a few more).

If a file lacks something a placeholder needs – no Exif date, no picture size – that part stays
empty and the row is marked *missing data*. Such files can still be renamed.

Any other text in the pattern is copied as it is.

### Counter

The counter goes up once for every checked file, in list order. Settings: *Start at* (default 1),
*Step* (1), *Digits* (3, from 1 to 12) and *Pad with* zeros (`007`, default), underscores (`__7`),
spaces or nothing (`7`). The section summary shows the first values (`001, 002, 003 …`), or says
when the pattern has no counter.

### Random text

The section appears only when the pattern contains a random placeholder. Random text is built from
upper-case letters, lower-case letters and digits (all on by default) and optional extra
characters (default `-_`). Each file gets its own text. *New random texts* rolls new ones, and they
are also renewed after every rename, so the preview always matches what will be written.

### Find & replace

Up to 10 rules, each *find → replace*, applied in order. The search is case-sensitive. Each rule
works either **before the pattern** (on the old name without extension, so it changes what
`[NAME]` gives) or **after the pattern** (on the finished new name, extension included). The
switch in the section header turns all rules on or off; typing a rule turns it on.

### Letter case

*Keep as is* (default), *UPPER CASE*, *lower case*, *Title Case* (first letter of every word upper
case, the rest lower; a word starts after any character that is not a letter or digit),
*Alternate 1* (letters alternate starting upper case) and *Alternate 2* (starting lower case).

The letter case is **never applied to the extension**. When the pattern ends with `.[EXT]`, the
extension keeps the file's own spelling (`Photo.JPG` → `photo.JPG`). When it ends with a typed
extension such as `.jpg`, that stays exactly as typed. In every other case the whole name is
changed.

### Checks

Joey checks every row while you type, and the Rename button stays disabled until all checked rows
are fine:

- **Pattern errors** – unknown placeholder, missing `]` or stray `]`, characters not allowed in
  file names (`\ / : * ? " < > |`), bad ranges (zero start, end before start, number too big),
  random length 0. The message under the pattern says what is wrong.
- **Conflicts** (red) – the new name is empty, contains a forbidden character, is the same for
  several files, or another file in the folder already has it. Names are compared without regard
  to case, because Windows and macOS treat `A.jpg` and `a.jpg` as the same file. Renaming two
  files into each other's names is fine.
- **No extension** – if the pattern does not end with an extension, the files lose theirs. Joey
  warns under the pattern (with an *Add .[EXT]* button) and in the footer, but allows it.

### Renaming, undo and the log

Before the very first rename Joey shows a one-time note recommending a backup.

Renaming happens in two passes: every file first gets a temporary name (`.joey-…tmp`), then its
new name. This makes swaps and rotations of names possible. If a file cannot be moved during the
first pass, all files get their old names back and nothing changes. Progress is shown in the
Rename button.

After a rename, a message with an **Undo** button appears; the *History* menu lists this
session's renames and can undo the latest. Undo is refused if a renamed file no longer exists or
another file has taken an old name in the meantime. The history ends when Joey is closed.

Every rename (and every undo) is appended to the log `Joey-Protokoll.txt`, one line per file:
`2026.08.14 09:12:33 <tab> old path <tab> -> <tab> new path`, with `(undo)` at the end for undos.
The settings menu opens or clears the log.

## Settings and data files

Settings menu: language (English / Deutsch – the default follows the system), appearance (system
/ light / dark), list text size, tooltips, keep window on top, open data folder, open or clear the log.

All files live in the data folder – `%APPDATA%\Joey` on Windows, `~/Library/Application
Support/Joey` on macOS, `~/.config/Joey` on Linux:

| File | Contents |
|---|---|
| `Joey.ini` | the current rules (section `Aktuell`) and the options (section `Optionen`) |
| `Joey-Masken.ini` | saved presets, one section per name |
| `Joey-Tasten.ini` | saved snippets (section `Tasten`) |
| `Joey-Protokoll.txt` | the rename log |

The file names, section names and most keys are those of JOE RENAME, and settings saved in its
older format (three fixed replace rows with an *Aktiv* flag each) are read and converted.

## Building

Requirements: Rust 1.88 or later (edition 2024).

```sh
cd app
cargo run --release            # build and start
cargo test                     # run the tests
cargo build --release          # app/target/release/joey(.exe)
```

On Windows with the MSVC toolchain, `build.rs` draws the app icon, turns it into an `.ico` and
embeds it into `joey.exe` using `rc.exe` from the Windows SDK. Without the SDK the build still
works, only without the file icon. The window icon is set at run time on every platform.

So far Joey has only been built and tested on Windows.

Command-line options, mainly for making screenshots:

| Option | Effect |
|---|---|
| `<files or folders>` | add them to the list |
| `--screenshot <file.png>` | draw the window for about 120 frames, save it as PNG, exit (no settings are saved) |
| `--lang en\|de`, `--theme light\|dark` | language and appearance |
| `--mask "<pattern>"`, `--case upper\|lower\|title\|alt1\|alt2` | rules to start with |
| `--open counter,replace,case,random` | open these rule sections |
| `--dialog <name>` | open `settings`, `help`, `history`, `presets`, `reference`, `about` or `shortcuts`; `rename` really renames the given files |

## Project layout

```
app/
  Cargo.toml
  build.rs          .exe icon (Windows)
  src/
    main.rs         window, file list, rules panel, dialogs, rename and undo
    mask.rs         pattern parser and name engine, counter, letter case, find & replace
    store.rs        INI files, log, data folder
    i18n.rs         every English and German text of the interface
    theme.rs        colours, fonts, widget style (light and dark)
    kit.rs          shared widgets: buttons, segmented controls, switches, chips, badges
    logo.rs         the app icon, drawn from design/icon/Joey-icon.svg
design/
  icon/             app icon (Joey-icon.svg; .af is the Affinity source)
  joey-ui-mockup.html   interactive mockup and review of the redesign
```

`logo.rs` holds the SVG's shapes as drawing code. After changing `Joey-icon.svg`, update
`logo.rs` to match.

## Differences from JOE RENAME

What Joey does differently from the program it rebuilds:

- **Undo** of the last rename, and a history for the session. The original had none.
- **Live checks per row** instead of checks when *Rename* is pressed. A pattern without an
  extension is a warning in the panel instead of a yes/no question.
- **English placeholders** next to the German ones, and an English interface.
- **Letter case leaves the extension alone.** The original changed the whole name.
- **Up to 10 find & replace rules**, each before or after the pattern, instead of three fixed rows.
- **One window without tabs**: rules in collapsible sections, presets, snippets and options in menus.
- **The rename is safe against name swaps** (two passes with temporary names) and is undone
  completely if a file cannot be moved.
- **Runs on Windows, macOS and Linux.**

For anyone comparing with the original binary: its pattern routine is at `0x464a90`, and its
placeholder strings are at `0x43a234`–`0x43a5e0`.
