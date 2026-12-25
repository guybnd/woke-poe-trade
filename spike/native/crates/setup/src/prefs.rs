//! The app's own preferences, `apt-data/woke-app.json`: the page asks for them
//! and changes them by message. Ported from main/src/woke/app-prefs.ts.
use crate::files::{Fail, SHORT_WAITS, read_strict, read_text, write_atomic};
use crate::game::{self, Choice, Game};
use serde::{Serialize, Serializer};
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Duration;
use woke_base::sync::Anyway;

/// In the order of the file.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppPrefs {
    /// The setup window has been shown once (finished or closed).
    pub wizard_shown: bool,
    pub auto_update: bool,
    pub update_while_playing: bool,
    /// After a crash, offer to report it at the next start.
    pub crash_prompt: bool,
    pub experimental: bool,
    pub stash_reader: bool,
    /// The player flipped it. Older files saved every key, so an off there is
    /// an old default, unless Net worth was once on.
    pub stash_reader_chosen: bool,
    pub stash_signed_in: bool,
    pub poe2_stash_sync: bool,
    pub poe2_stash_exclude: Vec<String>,
    pub poe2_stash_exclude_chosen: bool,
    pub gpu_drawing: bool,
    pub gpu_drawing_chosen: bool,
    pub always_admin: bool,
    #[serde(serialize_with = "choice")]
    pub game: Choice,
    pub game_chosen: bool,
    #[serde(serialize_with = "last")]
    pub last_game: Option<Game>,
}
fn choice<S: Serializer>(c: &Choice, s: S) -> Result<S::Ok, S::Error> {
    s.serialize_str(c.id())
}
fn last<S: Serializer>(g: &Option<Game>, s: S) -> Result<S::Ok, S::Error> {
    g.map(game::id).serialize(s)
}

impl Default for AppPrefs {
    fn default() -> Self {
        AppPrefs {
            wizard_shown: false,
            auto_update: true,
            update_while_playing: false,
            crash_prompt: true,
            experimental: false,
            stash_reader: true,
            stash_reader_chosen: false,
            stash_signed_in: false,
            poe2_stash_sync: false,
            poe2_stash_exclude: vec!["nonunique".into()],
            poe2_stash_exclude_chosen: false,
            gpu_drawing: false,
            gpu_drawing_chosen: false,
            always_admin: false,
            game: Choice::Auto,
            game_chosen: false,
            last_game: None,
        }
    }
}

fn strings(v: &Value) -> Option<Vec<String>> {
    Some(v.as_array()?.iter().filter_map(|x| x.as_str().map(str::to_string)).collect())
}

/// Turning the stash reader on put Net worth's window in config.json, and
/// turning it off left it there. None: config.json can't be read now.
fn off_on_purpose(config: &Path) -> Option<bool> {
    match read_text(config) {
        // /"wmType":\s*"woke-net-worth"/
        Ok(t) => Some(t.split("\"wmType\":").skip(1).any(|rest| crate::files::trim_start(rest).starts_with("\"woke-net-worth\""))),
        Err(e) if e.missing() => Some(false),
        Err(_) => None,
    }
}

impl AppPrefs {
    /// Booleans only: a hand-edited "false" would read as on.
    fn take_flags(&mut self, v: &Value) {
        for (key, at) in [
            ("wizardShown", &mut self.wizard_shown),
            ("autoUpdate", &mut self.auto_update),
            ("updateWhilePlaying", &mut self.update_while_playing),
            ("crashPrompt", &mut self.crash_prompt),
            ("experimental", &mut self.experimental),
            ("stashReader", &mut self.stash_reader),
            ("stashReaderChosen", &mut self.stash_reader_chosen),
            ("stashSignedIn", &mut self.stash_signed_in),
            ("poe2StashSync", &mut self.poe2_stash_sync),
            ("poe2StashExcludeChosen", &mut self.poe2_stash_exclude_chosen),
            ("gpuDrawing", &mut self.gpu_drawing),
            ("gpuDrawingChosen", &mut self.gpu_drawing_chosen),
            ("alwaysAdmin", &mut self.always_admin),
            ("gameChosen", &mut self.game_chosen),
        ] {
            if let Some(b) = v[key].as_bool() {
                *at = b;
            }
        }
    }
    fn take_games(&mut self, v: &Value) {
        if let Some(c) = v["game"].as_str().and_then(Choice::of_id) {
            self.game = c;
        }
        if let Some(g) = v["lastGame"].as_str().and_then(game::of_id) {
            self.last_game = Some(g);
        }
    }

    /// A saved file as this version reads it, and whether it is one from before
    /// `stashReaderChosen` that has been decided and should be saved so.
    /// `config`: the settings file beside it.
    pub fn of_file(saved: &Value, config: &Path) -> (AppPrefs, bool) {
        let d = AppPrefs::default();
        let mut p = d.clone();
        p.take_flags(saved);
        p.take_games(saved);
        if let Some(list) = strings(&saved["poe2StashExclude"]) {
            p.poe2_stash_exclude = list;
        }
        if !p.gpu_drawing_chosen {
            p.gpu_drawing = d.gpu_drawing;
        }
        if !p.poe2_stash_exclude_chosen {
            // Before the flag, a list with something in it was a choice.
            if !saved["poe2StashExcludeChosen"].is_boolean() && !p.poe2_stash_exclude.is_empty() {
                p.poe2_stash_exclude_chosen = true;
            } else {
                p.poe2_stash_exclude = d.poe2_stash_exclude;
            }
        }
        let mut old = !saved["stashReaderChosen"].is_boolean();
        if old {
            // On was never the default before, and those players could be read already.
            p.stash_signed_in = saved["stashReader"] == true;
            let off = if saved["stashReader"] == false { off_on_purpose(config) } else { Some(false) };
            p.stash_reader_chosen = p.stash_signed_in || off != Some(false);
            // Off for this run, and asked again at the next start.
            old = off.is_some();
        }
        if !p.stash_reader_chosen {
            p.stash_reader = d.stash_reader;
        }
        // PoE 2 was never the default, so a saved one is a pick.
        if p.game == Choice::Fixed(Game::Poe2) {
            p.game_chosen = true;
        }
        if !p.game_chosen {
            p.game = d.game;
        }
        (p, old)
    }

    fn patched(&self, patch: &Value) -> AppPrefs {
        let mut p = self.clone();
        p.take_flags(patch);
        p.take_games(patch);
        if let Some(list) = strings(&patch["poe2StashExclude"]) {
            p.poe2_stash_exclude = list;
            p.poe2_stash_exclude_chosen = true;
        }
        p.stash_reader_chosen |= patch["stashReader"].is_boolean();
        p.gpu_drawing_chosen |= patch["gpuDrawing"].is_boolean();
        p.game_chosen |= patch["game"].as_str().is_some_and(|g| Choice::of_id(g).is_some());
        p
    }

    /// What the player picked in `own`, this app's file, and whether they are signed in here.
    pub(crate) fn with_picks_of(&mut self, own: &AppPrefs) {
        self.stash_signed_in = own.stash_signed_in;
        if own.stash_reader_chosen {
            (self.stash_reader, self.stash_reader_chosen) = (own.stash_reader, true);
        }
        if own.poe2_stash_exclude_chosen {
            (self.poe2_stash_exclude, self.poe2_stash_exclude_chosen) = (own.poe2_stash_exclude.clone(), true);
        }
        if own.gpu_drawing_chosen {
            (self.gpu_drawing, self.gpu_drawing_chosen) = (own.gpu_drawing, true);
        }
        if own.game_chosen {
            (self.game, self.game_chosen) = (own.game, true);
        }
    }

    /// The stash reader's own switches as `from` has them: crates/background
    /// changes those in the file by itself.
    fn with_reader_of(&mut self, from: AppPrefs) {
        self.experimental = from.experimental;
        self.stash_reader = from.stash_reader;
        self.stash_reader_chosen = from.stash_reader_chosen;
        self.stash_signed_in = from.stash_signed_in;
        self.poe2_stash_sync = from.poe2_stash_sync;
        self.poe2_stash_exclude = from.poe2_stash_exclude;
        self.poe2_stash_exclude_chosen = from.poe2_stash_exclude_chosen;
    }
}

#[derive(Default)]
struct State {
    now: Option<AppPrefs>,
    /// Changes made while the file couldn't be read. This run then plays on the
    /// defaults, which must never replace the player's choices: each change
    /// tries the file again, and they all go on top of it once it reads.
    unsaved: Option<Vec<Value>>,
}

pub struct Prefs {
    file: PathBuf,
    state: Mutex<State>,
}

impl Prefs {
    pub fn new(kept: &Path) -> Self {
        Prefs { file: kept.join("apt-data/woke-app.json"), state: Mutex::default() }
    }

    fn read(&self, waits: &[u64]) -> Result<(AppPrefs, bool), Fail> {
        let saved = read_strict(&self.file, waits)?;
        // null, false, 0 and "" are nothing too, as JavaScript sees them.
        let nothing = |v: &Value| v.is_null() || v == false || v == "" || v.as_f64() == Some(0.);
        Ok(match saved.filter(|v| !nothing(v)) {
            None => (AppPrefs::default(), false),
            Some(v) => AppPrefs::of_file(&v, &self.file.with_file_name("config.json")),
        })
    }

    /// With `woke_prefs_lock` held.
    fn loaded(&self, s: &mut State) -> AppPrefs {
        if let Some(p) = &s.now {
            return p.clone();
        }
        let p = match self.read(SHORT_WAITS) {
            Ok((p, old)) => {
                // Decided once: Net worth's window can join config.json from here on.
                if old {
                    self.save(&p);
                }
                p
            }
            Err(_) => {
                s.unsaved = Some(vec![]);
                AppPrefs::default()
            }
        };
        s.now = Some(p.clone());
        p
    }

    fn save(&self, p: &AppPrefs) {
        let _ = write_atomic(&self.file, &serde_json::to_string_pretty(p).expect("preferences are JSON"));
    }

    /// As the file has them now: the stash reader's switches change there
    /// without us. An error when it is there and can't be read, or isn't whole,
    /// after `waits` too: what we knew may be old, so nothing is saved from it.
    /// A file that is gone has nothing newer.
    fn reader_now(&self, p: &mut AppPrefs, waits: &[u64]) -> Result<(), String> {
        let read = || match read_text(&self.file) {
            Ok(t) => crate::files::parse(&t).ok_or_else(|| "it is damaged".to_string()),
            Err(e) if e.missing() => Ok(Value::Null),
            Err(e) => Err(e.said),
        };
        let mut saved = read();
        for ms in waits {
            if saved.is_ok() {
                break;
            }
            std::thread::sleep(Duration::from_millis(*ms));
            saved = read();
        }
        let saved = saved.map_err(|why| format!("Nothing was changed: the app's own settings file (woke-app.json) can't be read right now. Try again. ({why})"))?;
        if saved["stashReaderChosen"].is_boolean() {
            p.with_reader_of(AppPrefs::of_file(&saved, &self.file.with_file_name("config.json")).0);
        }
        Ok(())
    }

    /// The file is another one now: read it again.
    pub fn forget(&self) {
        *self.state.lock().anyway() = State::default();
    }

    pub fn get(&self) -> AppPrefs {
        let mut s = self.state.lock().anyway();
        if let Some(p) = &s.now {
            return p.clone();
        }
        let _file = woke_prefs_lock::hold();
        self.loaded(&mut s)
    }

    /// With the stash reader's switches as they are this moment.
    pub fn fresh(&self) -> AppPrefs {
        let mut s = self.state.lock().anyway();
        let _file = woke_prefs_lock::hold();
        let mut p = self.loaded(&mut s);
        if s.unsaved.is_none() {
            // Only shown: as last known, when it can't be read.
            let _ = self.reader_now(&mut p, &[]);
            s.now = Some(p.clone());
        }
        p
    }

    fn again(&self, s: &mut State) -> Option<AppPrefs> {
        let held = s.unsaved.as_ref()?;
        let (p, _) = self.read(&[]).ok()?;
        let p = held.iter().fold(p, |p, patch| p.patched(patch));
        s.unsaved = None;
        Some(p)
    }

    /// Changes some of them, by their names in the file. Anything else in
    /// `patch`, or of the wrong kind, is left out. An error: nothing changed.
    pub fn set(&self, patch: &Value) -> Result<AppPrefs, String> {
        let mut s = self.state.lock().anyway();
        let _file = woke_prefs_lock::hold();
        let mut from = self.loaded(&mut s);
        if s.unsaved.is_none() {
            self.reader_now(&mut from, SHORT_WAITS)?;
        }
        let mut next = from.patched(patch);
        if let Some(held) = &mut s.unsaved {
            // The last game was picked without the player's choices: not one to keep.
            let mut patch = patch.clone();
            if let Some(o) = patch.as_object_mut() {
                o.remove("lastGame");
            }
            held.push(patch);
        }
        if let Some(p) = self.again(&mut s) {
            next = p;
        }
        s.now = Some(next.clone());
        if s.unsaved.is_none() {
            self.save(&next);
        }
        Ok(next)
    }

    /// Waits a little for a file that couldn't be read at the start (about 3 s
    /// at most). True when that changed what `get` says.
    pub fn wait(&self) -> bool {
        self.get();
        for ms in [100, 250, 500, 1000, 1000] {
            if self.state.lock().anyway().unsaved.is_none() {
                return false;
            }
            std::thread::sleep(Duration::from_millis(ms));
            let mut s = self.state.lock().anyway();
            let _file = woke_prefs_lock::hold();
            if let Some(p) = self.again(&mut s) {
                self.save(&p);
                s.now = Some(p);
                return true;
            }
        }
        false
    }
}
