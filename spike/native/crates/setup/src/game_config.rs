//! The game's own settings file (production_Config.ini): its keys, to warn when
//! a hotkey here takes one of them, and whether it runs in true fullscreen.
//! Ported from main/src/host-files/GameConfig.ts and the `ini` package it uses.
use crate::Events;
use crate::files::{read_text, trim, trim_start};
use crate::game::{self, Game};
use serde::Serialize;
use serde_json::{Map, Value, json};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use woke_base::sync::Anyway;

/// ipc/KeyToCode.ts, as the game numbers its keys.
const KEYS: &[(u16, &str)] = &[
    (8, "Backspace"), (9, "Tab"), (13, "Enter"), (16, "Shift"), (17, "Ctrl"), (18, "Alt"),
    (20, "CapsLock"), (27, "Escape"), (32, "Space"), (33, "PageUp"), (34, "PageDown"), (35, "End"),
    (36, "Home"), (37, "ArrowLeft"), (38, "ArrowUp"), (39, "ArrowRight"), (40, "ArrowDown"), (45, "Insert"),
    (46, "Delete"), (48, "0"), (49, "1"), (50, "2"), (51, "3"), (52, "4"),
    (53, "5"), (54, "6"), (55, "7"), (56, "8"), (57, "9"), (65, "A"),
    (66, "B"), (67, "C"), (68, "D"), (69, "E"), (70, "F"), (71, "G"),
    (72, "H"), (73, "I"), (74, "J"), (75, "K"), (76, "L"), (77, "M"),
    (78, "N"), (79, "O"), (80, "P"), (81, "Q"), (82, "R"), (83, "S"),
    (84, "T"), (85, "U"), (86, "V"), (87, "W"), (88, "X"), (89, "Y"),
    (90, "Z"), (96, "Numpad0"), (97, "Numpad1"), (98, "Numpad2"), (99, "Numpad3"), (100, "Numpad4"),
    (101, "Numpad5"), (102, "Numpad6"), (103, "Numpad7"), (104, "Numpad8"), (105, "Numpad9"), (106, "NumpadMultiply"),
    (107, "NumpadAdd"), (109, "NumpadSubtract"), (110, "NumpadDecimal"), (111, "NumpadDivide"), (112, "F1"), (113, "F2"),
    (114, "F3"), (115, "F4"), (116, "F5"), (117, "F6"), (118, "F7"), (119, "F8"),
    (120, "F9"), (121, "F10"), (122, "F11"), (123, "F12"), (124, "F13"), (125, "F14"),
    (126, "F15"), (127, "F16"), (128, "F17"), (129, "F18"), (130, "F19"), (131, "F20"),
    (132, "F21"), (133, "F22"), (134, "F23"), (135, "F24"), (186, "Semicolon"), (187, "Equal"),
    (188, "Comma"), (189, "Minus"), (190, "Period"), (191, "Slash"), (192, "Backquote"), (219, "BracketLeft"),
    (220, "Backslash"), (221, "BracketRight"), (222, "Quote"),
];
fn key_of(code: &str) -> Option<&'static str> {
    KEYS.iter().find(|(c, _)| c.to_string() == code).map(|(_, k)| *k)
}

fn hotkey(key: &str, modifier: &str) -> String {
    // A key that is itself Ctrl, Shift or Alt joins the one held with it.
    let is = |name: &str, n: &str| key == name || modifier == n;
    let held: Vec<&str> = [("Ctrl", "2"), ("Shift", "1"), ("Alt", "3")].into_iter().filter(|(name, n)| is(name, n)).map(|(name, _)| name).collect();
    let mut out = held.join(" + ");
    if !matches!(key, "Ctrl" | "Shift" | "Alt") {
        if !out.is_empty() {
            out.push_str(" + ");
        }
        out.push_str(key);
    }
    out
}

// ---- the file ----

fn is_quoted(v: &str) -> bool {
    (v.starts_with('"') && v.ends_with('"')) || (v.starts_with('\'') && v.ends_with('\''))
}

/// A key or a value without its quotes, escapes and comment.
fn plain(v: &str) -> Value {
    let v = trim(v);
    if is_quoted(v) {
        let inside = if v.starts_with('\'') { v.get(1..v.len().max(2) - 1).unwrap_or("") } else { v };
        return crate::files::parse(inside).unwrap_or_else(|| inside.into());
    }
    let (mut out, mut escaped) = (String::new(), false);
    for c in v.chars() {
        if escaped {
            if !matches!(c, '\\' | ';' | '#') {
                out.push('\\');
            }
            out.push(c);
            escaped = false;
        } else if matches!(c, ';' | '#') {
            break;
        } else if c == '\\' {
            escaped = true;
        } else {
            out.push(c);
        }
    }
    if escaped {
        out.push('\\');
    }
    trim(&out).into()
}

/// `String(v)`.
fn text(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Array(l) => l.iter().map(|v| if v.is_null() { String::new() } else { text(v) }).collect::<Vec<_>>().join(","),
        Value::Object(_) => "[object Object]".into(),
        v => v.to_string(),
    }
}

/// `ini.parse`, for sections with a plain name.
fn parse(file: &str) -> Map<String, Value> {
    let mut out = Map::new();
    // None: at the top, or in a section that is not kept.
    let mut section: Option<String> = None;
    for line in file.split(['\r', '\n']) {
        let start = trim_start(line);
        if start.is_empty() || start.starts_with([';', '#']) {
            continue;
        }
        if let Some((name, rest)) = line.strip_prefix('[').and_then(|l| l.split_once(']'))
            && trim(rest).is_empty()
        {
            let name = text(&plain(name));
            section = (name != "__proto__").then_some(name);
            if let Some(name) = &section {
                out.entry(name.clone()).or_insert_with(|| json!({}));
            }
            continue;
        }
        let (key, value) = match line.split_once('=') {
            Some(("", _)) => continue,
            // A dot in the pattern stops at these two.
            Some((_, v)) if v.contains(['\u{2028}', '\u{2029}']) => continue,
            Some((k, v)) => (k, plain(v)),
            None => (line, true.into()),
        };
        let key = text(&plain(key));
        let list = key.len() > 2 && key.ends_with("[]");
        let key = if list { &key[..key.len() - 2] } else { &key[..] };
        let value = match value.as_str() {
            Some("true") => true.into(),
            Some("false") => false.into(),
            Some("null") => Value::Null,
            _ => value,
        };
        let Some(Value::Object(at)) = section.as_ref().and_then(|s| out.get_mut(s)) else { continue };
        if key == "__proto__" {
            continue;
        }
        match at.get_mut(key) {
            Some(Value::Array(l)) => l.push(value),
            Some(was) if list => *was = json!([was.take(), value]),
            Some(was) => *was = value,
            None => {
                at.insert(key.into(), if list { json!([value]) } else { value });
            }
        }
    }
    out
}

/// A key of the game's, as Settings shows it beside a hotkey it clashes with.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Bind {
    pub hotkey: String,
    pub action: String,
}

/// None for a file whose key has no name, which today's app can't read either.
fn binds(parsed: &Map<String, Value>) -> Option<Vec<Bind>> {
    let mut out = vec![];
    for (name, value) in parsed.get("ACTION_KEYS").and_then(Value::as_object).into_iter().flatten() {
        let value = text(value);
        let mut parts = value.split(' ');
        // Mouse buttons and keys with no name here can't clash with a hotkey.
        let Some(key) = parts.next().and_then(key_of) else { continue };
        let modifier = parts.next().unwrap_or("");
        if !matches!(modifier, "" | "1" | "2" | "3") {
            continue;
        }
        let action = name.replace('_', " ");
        let first = action.chars().next()?;
        out.push(Bind { hotkey: hotkey(key, modifier), action: first.to_uppercase().chain(action[first.len_utf8()..].chars()).collect() });
    }
    Some(out)
}

const SHOW_MODS: &str = "show_advanced_item_descriptions";

#[derive(Clone, Debug, Default)]
struct State {
    /// The game all of it is of.
    game: Option<Game>,
    wanted: Option<String>,
    actual: Option<String>,
    show_mods: Option<String>,
    binds: Vec<Bind>,
    fullscreen: bool,
}

pub struct GameConfig {
    events: Arc<dyn Events>,
    state: Mutex<State>,
    /// One read at a time.
    reading: Mutex<()>,
}

impl GameConfig {
    pub fn new(events: Arc<dyn Events>) -> Self {
        GameConfig { events, state: Mutex::default(), reading: Mutex::default() }
    }

    /// The file in use. None: not found, or it couldn't be read.
    pub fn path(&self) -> Option<String> {
        self.state.lock().anyway().actual.clone()
    }
    pub fn binds(&self) -> Vec<Bind> {
        self.state.lock().anyway().binds.clone()
    }
    /// The key that shows an item's advanced descriptions, None when unknown
    /// (then it is the game's own default, Alt).
    pub fn show_mods_key(&self) -> Option<String> {
        self.state.lock().anyway().show_mods.clone()
    }
    /// True fullscreen, where no window can draw over the game.
    pub fn is_exclusive_fullscreen(&self) -> bool {
        self.state.lock().anyway().fullscreen
    }

    fn log(&self, text: &str) {
        self.events.log(&format!("error [GameConfig] {text}"));
    }

    /// The key the game shows, or an error for a line that is no key at all.
    fn hotkey_of(&self, v: Option<&Value>) -> Result<Option<String>, ()> {
        let v = match v {
            None | Some(Value::Null | Value::Bool(false)) => return Ok(None),
            Some(Value::String(s)) if s.is_empty() => return Ok(None),
            Some(Value::String(s)) => s,
            Some(_) => return Err(()),
        };
        let mut parts = v.split(' ');
        let Some(key) = parts.next().and_then(key_of) else {
            self.log(&format!("Failed to read key: {v}."));
            return Ok(None);
        };
        let modifier = parts.next().unwrap_or("");
        if !matches!(modifier, "" | "1" | "2" | "3") {
            self.log(&format!("Failed to read modifier key: {v}."));
            return Ok(None);
        }
        Ok(Some(hotkey(key, modifier)))
    }

    fn take(&self, parsed: &Map<String, Value>) -> Result<(), ()> {
        let binds = binds(parsed).ok_or(())?;
        self.state.lock().anyway().binds = binds.clone();
        let show_mods = self.hotkey_of(parsed.get("ACTION_KEYS").and_then(|k| k.get(SHOW_MODS)))?;
        let on = |key: &str| parsed.get("DISPLAY").is_some_and(|d| d[key] == true);
        let mut s = self.state.lock().anyway();
        s.show_mods = show_mods;
        s.fullscreen = on("fullscreen") && !on("borderless_windowed_fullscreen");
        drop(s);
        // The page asks before the first read has finished, so it's told as well.
        self.events.send("MAIN->CLIENT::woke-event", json!({ "topic": "game-binds", "data": binds }));
        Ok(())
    }

    /// Reads the file saved in settings; an empty path finds it. The same path
    /// again does nothing.
    pub fn read(&self, path: &str, at: &Places, game: Game) {
        let _one = self.reading.lock().anyway();
        self.read_now(path, at, game);
    }

    fn read_now(&self, path: &str, at: &Places, game: Game) {
        {
            let mut s = self.state.lock().anyway();
            if s.game == Some(game) && s.wanted.as_deref() == Some(path) {
                return;
            }
            // The other game's keys are never taken for this one's.
            if s.game != Some(game) { *s = State { game: Some(game), ..State::default() } }
            s.wanted = Some(path.into());
            s.actual = None;
        }
        if !path.is_empty() { woke_home::allow("the game's settings file", Path::new(path)) }
        let file = if path.is_empty() { guess(&at.candidates(game)) } else { Some(path.into()) };
        let Some(file) = file else { return self.log("Failed to find game configuration file in the default location.") };
        match read_text(&file).map_err(|_| ()).and_then(|t| self.take(&parse(trim_start(&t)))) {
            Ok(()) => self.state.lock().anyway().actual = Some(file.to_string_lossy().into_owned()),
            Err(()) => self.log("Failed to read game configuration file."),
        }
    }

    /// The game rewrites its file while it runs: call when it starts.
    pub fn refresh(&self, at: &Places, game: Game) {
        let _one = self.reading.lock().anyway();
        let s = self.state.lock().anyway().clone();
        // The other game's: its own is read by `read`, which knows the path.
        if s.game.is_some_and(|g| g != game) { return }
        let Some(file) = s.actual else {
            // Not there at the start (the game's first run): look again.
            let Some(wanted) = s.wanted else { return };
            self.state.lock().anyway().wanted = None;
            return self.read_now(&wanted, at, game);
        };
        let done = read_text(Path::new(&file)).map_err(|_| ()).and_then(|t| {
            let parsed = parse(trim_start(&t));
            // The game is writing it right now (empty, or cut off before the
            // keys): what was read before stands.
            let Some(keys) = parsed.get("ACTION_KEYS") else { return Ok(()) };
            self.take(&parsed)?;
            if keys[SHOW_MODS].is_null() {
                self.state.lock().anyway().show_mods = s.show_mods;
            }
            Ok(())
        });
        if done.is_err() {
            self.log("Failed to read game configuration file.");
        }
    }
}

/// Where Windows keeps the user's things.
#[derive(Clone, Debug, Default)]
pub struct Places {
    pub documents: PathBuf,
    pub home: PathBuf,
}
impl Places {
    fn candidates(&self, game: Game) -> Vec<PathBuf> {
        let folder = game::folder(game);
        let mut dirs = vec![self.documents.join("My Games").join(folder)];
        if cfg!(not(windows)) {
            dirs.push(self.home.join(format!(".local/share/Steam/steamapps/compatdata/{}/pfx/drive_c/users/steamuser/Documents/My Games/{folder}", game::steam_id(game))));
        }
        dirs.iter().flat_map(|d| game::config_files(game).iter().map(move |f| d.join(f))).collect()
    }
}

/// The one that is there. None when there are more: standalone and Steam.
fn guess(files: &[PathBuf]) -> Option<PathBuf> {
    let there = |f: &&PathBuf| if cfg!(windows) { f.exists() } else { std::fs::File::open(f).is_ok() };
    let mut found = files.iter().filter(there);
    let one = found.next()?;
    found.next().is_none().then(|| one.clone())
}
