//! Settings, the first setup, and bringing over what today's app saved: what
//! `main/` does for the settings and setup pages, outside Electron. The same
//! message names and the same JSON as ipc/types.ts and ipc/woke-ops.ts, for
//! PoE 1 and PoE 2. See README.md for how to connect it.
pub mod desk;
pub mod files;
pub mod game;
pub mod game_config;
pub mod filter_again;
pub mod folds;
pub mod held;
pub mod import;
pub mod join;
pub mod looks;
mod pages;
pub mod poe_re;
pub mod prefs;
pub mod storage;
pub mod store;
pub mod catch_up;
pub mod takeover;
#[cfg(windows)]
pub mod windows;

pub use desk::{Ask, Desk, What};
pub use game::{Choice, Game};
pub use game_config::{Bind, GameConfig, Places};
pub use prefs::AppPrefs;
pub use store::End;

use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};
use woke_settings::merge::merge;
use woke_base::sync::Anyway;

/// Messages for every open page. Called from whichever thread has news, never
/// with anything of ours locked.
pub trait Events: Send + Sync {
    fn send(&self, name: &str, payload: Value);
    /// A line for the app's log.
    fn log(&self, _line: &str) {}
}
impl<F: Fn(&str, Value) + Send + Sync> Events for F {
    fn send(&self, name: &str, payload: Value) {
        self(name, payload)
    }
}

type Heard<T> = Mutex<Vec<Arc<dyn Fn(&T) + Send + Sync>>>;
fn tell<T>(to: &Heard<T>, what: &T) {
    let all = to.lock().anyway().clone();
    all.iter().for_each(|f| f(what));
}

/// Whether a save may turn "Log keys" on. It's never on at a start: see `Store`.
#[derive(Clone, Copy)]
pub enum Keys {
    AsSaid,
    /// No, and why.
    Stay(&'static str),
}

pub struct Setup {
    kept: PathBuf,
    events: Arc<dyn Events>,
    desk: Arc<dyn Desk>,
    store: Arc<store::Store>,
    prefs: prefs::Prefs,
    game_config: GameConfig,
    on_settings: Heard<Arc<Value>>,
    on_prefs: Heard<AppPrefs>,
    changing: Mutex<()>,
    run: Mutex<Run>,
    /// How many times a page has said its settings are saved.
    said_saved: Mutex<u64>,
    saved: Condvar,
}

struct Run {
    game: Game,
    gpu: bool,
    /// The game Finish was pressed on, until the window has gone.
    finished: Option<Game>,
    hotkeys_failed: Vec<String>,
    brought_over: bool,
}

impl Setup {
    /// Reads the app's preferences (one small file) and an import that a crash
    /// cut short, nothing else. No thread starts.
    /// `kept`: the app's own folder, never today's.
    pub fn new(kept: &Path, desk: Arc<dyn Desk>, events: Arc<dyn Events>) -> Arc<Setup> {
        if let Err(e) = import::finish(kept) {
            events.log(&format!("error [import] Couldn't finish bringing over the settings: {e}"));
        }
        if let Some(said) = store::settle(kept) {
            events.log(&said);
        }
        let prefs = prefs::Prefs::new(kept);
        let gpu = prefs.get().gpu_drawing;
        Arc::new(Setup {
            kept: kept.into(),
            store: Arc::new(store::Store::new(kept, events.clone())),
            game_config: GameConfig::new(events.clone()),
            prefs,
            events,
            desk,
            on_settings: Mutex::default(),
            on_prefs: Mutex::default(),
            changing: Mutex::default(),
            run: Mutex::new(Run { game: Game::Poe1, gpu, finished: None, hotkeys_failed: vec![], brought_over: false }),
            said_saved: Mutex::default(),
            saved: Condvar::new(),
        })
    }

    // ---- the game ----

    /// The game this start is for: the player's pick, else the one that runs,
    /// else the last one. Once, before any window.
    pub fn start(&self, running: &[Game]) -> Game {
        let p = self.prefs.get();
        let game = game::pick(p.game, running, p.last_game);
        self.run.lock().anyway().game = game;
        self.play(game);
        if p.last_game != Some(game) {
            let _ = self.change_prefs(&json!({ "lastGame": game::id(game) }));
        }
        game
    }
    pub fn game(&self) -> Game {
        self.run.lock().anyway().game
    }
    /// A game's window appeared: from here on the settings are read for that
    /// one, without starting again. Not on the UI thread: it writes a file.
    pub fn playing(&self, game: Game) {
        self.run.lock().anyway().game = game;
        self.play(game);
        if self.prefs.get().last_game != Some(game) {
            let _ = self.change_prefs(&json!({ "lastGame": game::id(game) }));
        }
    }

    /// The settings have what that game's tools need: its page may not be there to see to it.
    fn play(&self, game: Game) {
        let one = self.one();
        let Some(new) = self.store.play(game).map(Arc::new) else { return };
        self.store.save_value(new.clone());
        drop(one);
        tell(&self.on_settings, &new);
    }

    // ---- settings ----

    /// The settings as they are now; a new player's defaults before any are
    /// saved. From memory after the first call.
    pub fn settings(&self) -> Arc<Value> {
        self.store.now().unwrap_or_else(|| Arc::new(woke_settings::Book::of(self.game()).default.clone()))
    }

    /// Called at once with every change, whichever window made it, on the
    /// thread that saved: hand it on to your own and return.
    pub fn on_settings(&self, f: impl Fn(&Arc<Value>) + Send + Sync + 'static) {
        self.on_settings.lock().anyway().push(Arc::new(f));
    }

    /// One change at a time. One that broke halfway saved nothing: the next goes on from what is there.
    fn one(&self) -> std::sync::MutexGuard<'_, ()> { self.changing.lock().unwrap_or_else(|e| e.into_inner()) }

    /// These settings instead of what is there: an import, a restored backup, a page that said
    /// it couldn't bring its own up to date. Never waits for the disk. `quiet`: the pages
    /// aren't told. Whoever holds a copy changes things with `held::Copied` or `save_since`, and
    /// whoever holds none with `edit`: this would take back what others changed.
    /// From an older version they are brought up to date. False: these can't be used, and what
    /// was there stays.
    pub fn replace(&self, contents: &str, temporary: bool, quiet: bool) -> bool {
        let one = self.one();
        // First what is in the file: it may be an older one to copy, or a newer one to leave alone.
        self.store.now();
        let new = files::parse(contents).unwrap_or_default();
        let newer;
        let contents = match woke_settings::upgrade::read(self.game(), new.clone(), files::now_ms()) {
            // Never into the real file.
            _ if temporary => contents,
            woke_settings::upgrade::Found::Now { value, .. } if value == new => contents,
            woke_settings::upgrade::Found::Now { value, .. } => { newer = value.to_string(); &newer }
            // Changed by a page that was given the newer file's: these are saved beside that file.
            woke_settings::upgrade::Found::Newer(_) if self.store.notice() == Some("newer") => contents,
            woke_settings::upgrade::Found::Newer(_) => { drop(one); return self.not_these("they are from a newer version") }
            woke_settings::upgrade::Found::Unusable(why) => { drop(one); return self.not_these(&why) }
        };
        self.store.save(contents, temporary);
        drop(one);
        self.saved_now(contents, quiet);
        true
    }
    fn not_these(&self, why: &str) -> bool {
        self.events.log(&format!("error [settings] Those settings can't be used: {why}. The ones here stay."));
        false
    }
    /// A save by something that holds a copy of the settings, and may not have heard of the last
    /// change: `f` gets them as they are now and says what they become. One at a time with
    /// every other, so none is lost. No page is told, `on_settings` is.
    pub fn save_with(&self, f: impl FnOnce(&Arc<Value>) -> Value) -> Arc<Value> {
        let one = self.one();
        let now = Arc::new(f(&self.settings()));
        self.store.save_value(now.clone());
        drop(one);
        tell(&self.on_settings, &now);
        now
    }
    /// Saves what a holder of a copy changed since `had`, the settings as it last had them:
    /// what others changed meanwhile stays. The settings as they are then.
    pub fn save_since(&self, had: &Arc<Value>, mine: &Value) -> Arc<Value> {
        self.save_with(|now| if Arc::ptr_eq(now, had) { mine.clone() } else { merge(had, mine, now) })
    }

    /// The same from a page that may not be allowed to turn "Log keys" on: that one setting
    /// stays off then, the rest is saved. What was saved, if it isn't what the page sent.
    /// Whole settings, an import and a restored backup all come through here.
    pub fn save_from(&self, contents: &str, temporary: bool, quiet: bool, keys: Keys) -> Option<Arc<Value>> {
        if let Some(v) = files::parse(contents).and_then(|v| self.allowed(&v, keys)) {
            return Some(if self.replace(&v.to_string(), temporary, quiet) { Arc::new(v) } else { self.settings() });
        }
        (!self.replace(contents, temporary, quiet)).then(|| self.settings())
    }
    /// What such a page may save instead. None: all of it.
    pub fn allowed(&self, said: &Value, keys: Keys) -> Option<Value> {
        let Keys::Stay(why) = keys else { return None };
        if said["logKeys"] != true || self.settings()["logKeys"] == true { return None }
        self.events.log(&format!("warn [settings] Log keys stays off: {why}. The rest was saved."));
        let mut v = said.clone();
        v["logKeys"] = false.into();
        Some(v)
    }
    fn saved_now(&self, contents: &str, quiet: bool) {
        if let Some(now) = self.store.now() {
            tell(&self.on_settings, &now);
        }
        if !quiet {
            self.events.send("MAIN->CLIENT::config-changed", json!({ "contents": contents }));
        }
    }

    /// A change to the settings as they are now, by something that holds no copy: "this is now
    /// that". One at a time with every other. False: it changed nothing, so nothing is saved
    /// and nobody hears. No page is told, `on_settings` is.
    pub fn edit(&self, f: impl FnOnce(&mut Value)) -> bool {
        let one = self.one();
        let had = self.settings();
        let mut v = (*had).clone();
        f(&mut v);
        if v == *had { return false }
        let now = Arc::new(v);
        self.store.save_value(now.clone());
        drop(one);
        tell(&self.on_settings, &now);
        true
    }
    /// The same, and the pages are told.
    pub fn change(&self, f: impl FnOnce(&mut Value)) {
        if self.edit(f) { self.events.send("MAIN->CLIENT::config-changed", json!({ "contents": self.settings().to_string() })) }
    }

    /// Why the settings aren't simply the file's, for the page's banner:
    /// "restored", "reset", "unreadable", "newer" or "upgrade-failed".
    pub fn notice(&self) -> Option<&'static str> {
        self.store.notice()
    }

    /// What `/config` answers.
    pub fn host_state(&self, updater: Value) -> Value {
        let contents = self.store.load();
        json!({ "version": self.desk.version(), "updater": updater, "contents": contents, "configNotice": self.notice() })
    }

    /// The settings with what the open pages hold saved first. Waits for a
    /// page's answer at most `wait`.
    pub fn fresh(&self, wait: Duration) -> Option<String> {
        self.ask_pages(wait);
        self.store.flushed(None);
        self.store.load()
    }

    /// Every save asked for so far is on disk.
    pub fn store_flushed(&self) {
        self.store.flushed(None);
    }

    fn ask_pages(&self, wait: Duration) {
        let from = *self.said_saved.lock().anyway();
        self.events.send("MAIN->CLIENT::config-flush", Value::Null);
        let until = Instant::now() + wait;
        let mut said = self.said_saved.lock().anyway();
        while *said == from {
            let left = until.saturating_duration_since(Instant::now());
            if left.is_zero() {
                break;
            }
            said = self.saved.wait_timeout(said, left).anyway().0;
        }
    }

    /// Before the app quits: the pages save what they haven't yet, and the
    /// write finishes. 2.5 s at most.
    pub fn before_quit(&self) -> End {
        self.ask_pages(Duration::from_millis(500));
        self.last_try(Duration::from_secs(2))
    }
    /// The last saves, tried for as long as `within` while the file can't be written.
    pub fn last_try(&self, within: Duration) -> End {
        let end = self.store.last_try(within);
        match end {
            End::Saved => {}
            End::Beside => self.events.log("warn [ConfigStore] The settings file couldn't be written before the end. The next start puts them in."),
            End::Lost => self.events.log("error [ConfigStore] The last settings couldn't be saved before the end."),
        }
        end
    }

    // ---- the app's preferences ----

    pub fn prefs(&self) -> AppPrefs {
        self.prefs.get()
    }
    pub fn on_prefs(&self, f: impl Fn(&AppPrefs) + Send + Sync + 'static) {
        self.on_prefs.lock().anyway().push(Arc::new(f));
    }
    /// By their names in the file. An error, for the player: nothing changed.
    pub fn change_prefs(&self, patch: &Value) -> Result<AppPrefs, String> {
        let p = self.prefs.set(patch).inspect_err(|e| self.events.log(&format!("warn [app-prefs] {e}")))?;
        tell(&self.on_prefs, &p);
        Ok(p)
    }
    /// Waits up to 3 s for preferences that another program held at the start.
    pub fn wait_for_prefs(&self) {
        if self.prefs.wait() {
            tell(&self.on_prefs, &self.prefs.get());
        }
    }

    fn prefs_view(&self) -> Value {
        let mut v = serde_json::to_value(self.prefs.fresh()).expect("preferences are JSON");
        let login = self.desk.opens_at_login();
        let run = self.run.lock().anyway();
        let (gpu, game, brought) = (run.gpu, run.game, run.brought_over);
        drop(run);
        for (key, value) in [
            // What this run started with; gpuDrawing is what the next start uses.
            ("gpuDrawingNow", json!(gpu)),
            ("gameNow", json!(game::id(game))),
            ("canRestart", json!(self.desk.can_restart())),
            ("openAtLogin", json!(login == Some(true))),
            ("canOpenAtLogin", json!(login.is_some())),
            ("canAutoUpdate", json!(self.desk.can_update())),
            ("version", json!(self.desk.version())),
            ("platform", json!(desk::platform())),
            ("migration", json!(if brought { "toolkit" } else { "none" })),
        ] {
            v[key] = value;
        }
        v
    }

    fn change_from_page(&self, patch: &Value) -> Result<Value, String> {
        let mut rest = patch.clone();
        if let Some(o) = rest.as_object_mut() {
            // The stash reader's switches only through personal-set, which
            // starts and stops it too. Starting as admin only from its own popup.
            for k in ["experimental", "stashReader", "stashReaderChosen", "stashSignedIn", "poe2StashSync", "poe2StashExclude", "poe2StashExcludeChosen", "alwaysAdmin", "lastGame"] {
                o.remove(k);
            }
        }
        self.change_prefs(&rest)?;
        if let Some(on) = patch["autoUpdate"].as_bool() {
            self.desk.auto_update(on);
        }
        if let Some(on) = patch["updateWhilePlaying"].as_bool() {
            self.desk.update_while_playing(on);
        }
        if let Some(on) = patch["openAtLogin"].as_bool()
            && self.desk.opens_at_login().is_some()
        {
            self.desk.set_opens_at_login(on);
        }
        Ok(self.prefs_view())
    }

    // ---- the setup window ----

    /// Whether setup opens by itself at this start. `forced`: started with `--setup`.
    pub fn wants_setup(&self, forced: bool) -> bool {
        forced || (!self.prefs.get().wizard_shown && self.store.now().is_none_or(|c| c["woke"]["setupDone"] != true))
    }
    pub fn open_setup(&self) {
        if self.desk.open_setup() {
            let _ = self.change_prefs(&json!({ "wizardShown": true }));
        }
    }
    /// The setup window has gone. The game to start again for: this has asked
    /// for the restart, when the app can.
    pub fn setup_closed(&self, quitting: bool) -> Option<Game> {
        let choice = self.prefs.get().game;
        let mut run = self.run.lock().anyway();
        let next = game::after_setup(run.finished.take(), choice, run.game).filter(|_| !quitting);
        drop(run);
        if next.is_some() && self.desk.can_restart() {
            self.desk.restart();
        }
        next
    }

    fn finish_setup(self: &Arc<Self>, args: &Value) {
        let mut run = self.run.lock().anyway();
        // The game setup was for. When the app runs for the other one it starts
        // again once the window closes; lastGame has Automatic pick it too.
        let done = args["game"].as_str().and_then(game::of_id).unwrap_or(run.game);
        run.finished = Some(done);
        drop(run);
        let _ = self.change_prefs(&json!({ "wizardShown": true, "lastGame": game::id(done) }));
        // Let the answer reach the page before it goes away.
        let desk = self.desk.clone();
        woke_base::spawn("setup closes", move || {
            std::thread::sleep(Duration::from_millis(50));
            desk.close_setup();
        });
    }

    // ---- the game's own settings ----

    pub fn game_config(&self) -> &GameConfig {
        &self.game_config
    }
    /// Reads the game's settings file, from where the settings say it is. At
    /// start and after a change; the same path again costs nothing.
    pub fn read_game_config(&self) {
        let settings = self.settings();
        let saved = match self.game() {
            Game::Poe1 => &settings["gameConfig"],
            Game::Poe2 => &settings["woke"]["poe2"]["gameConfig"],
        };
        self.read_game_config_at(saved.as_str());
    }
    fn read_game_config_at(&self, path: Option<&str>) {
        let game = self.game();
        let path = path.filter(|p| woke_made_up::may(Path::new(p)));
        self.game_config.read(game::path_for(path, game), &self.desk.places(), game);
    }
    /// The game's window appeared.
    pub fn game_started(&self) {
        self.game_config.refresh(&self.desk.places(), self.game());
    }

    /// Hotkeys that another program holds.
    pub fn hotkeys_failed(&self, keys: Vec<String>) {
        let mut run = self.run.lock().anyway();
        if run.hotkeys_failed == keys {
            return;
        }
        run.hotkeys_failed = keys.clone();
        drop(run);
        self.events.send("MAIN->CLIENT::woke-event", json!({ "topic": "hotkeys", "data": { "failed": keys } }));
    }

    // ---- today's app's settings ----

    /// Copies what today's app saved in `from` into this app's folder. Only
    /// before anything has read or saved the settings in this run.
    pub fn bring_over(&self, from: &Path) -> Result<import::Brought, String> {
        if self.store.started() {
            return Err("The settings are already in use. Start the app again first.".into());
        }
        let out = import::run(from, &self.kept);
        // Also when it stopped half way: what is in memory must not go over what came.
        self.prefs.forget();
        let out = out?;
        let mut run = self.run.lock().anyway();
        run.brought_over = true;
        run.gpu = self.prefs.get().gpu_drawing;
        drop(run);
        tell(&self.on_prefs, &self.prefs.get());
        Ok(out)
    }

    /// The looks and small state brought over for the pages, as they keep them:
    /// name and text. Empty when there are none.
    pub fn page_storage(&self) -> serde_json::Map<String, Value> {
        self.page_file()["values"].as_object().cloned().unwrap_or_default()
    }
    /// JavaScript that puts them into a page's own storage the first time. Run
    /// it before the page's own code, in every window that shares the storage.
    pub fn page_script(&self) -> Option<String> {
        let mut file = self.page_file();
        // Days of prices are of no use later, and too long to hand to each page for good.
        if file["at"].as_i64().is_some_and(|at| at < files::now_ms() as i64 - storage::DAYS_LAST)
            && let Some(v) = file["values"].as_object_mut()
        {
            v.retain(|k, _| !k.starts_with(storage::DAYS));
        }
        storage::script(&file)
    }
    fn page_file(&self) -> Value {
        files::read_text(&self.kept.join(import::LOOKS)).ok().and_then(|t| files::parse(&t)).unwrap_or_default()
    }

    // ---- messages ----

    /// A page's own event. False when it isn't one of ours.
    pub fn event(&self, name: &str, payload: &Value) -> bool {
        match name {
            "CLIENT->MAIN::save-config" => {
                if let Some(contents) = payload["contents"].as_str() {
                    self.replace(contents, payload["isTemporary"] == true, payload["quiet"] == true);
                }
            }
            "CLIENT->MAIN::config-flushed" => {
                *self.said_saved.lock().anyway() += 1;
                self.saved.notify_all();
            }
            // The rest of it (hotkeys, the log, the window) is the app's: pass it on.
            "CLIENT->MAIN::update-host-config" => {
                self.read_game_config_at(payload["gameConfig"].as_str());
                return false;
            }
            _ => return false,
        }
        true
    }

    /// A page's request (`CLIENT->MAIN::woke-request`). None: not one of ours.
    /// From any thread but the UI's: it may wait for the disk, a dialog or a page.
    pub fn answer(self: &Arc<Self>, op: &str, args: &Value) -> Option<Result<Value, String>> {
        let desk = &*self.desk;
        Some(match op {
            "config-fresh" => {
                let ms = args["waitMs"].as_f64().unwrap_or(3000.).clamp(0., 10_000.);
                Ok(json!(self.fresh(Duration::from_secs_f64(ms / 1000.))))
            }
            "setup-prefs" => Ok(self.prefs_view()),
            "setup-prefs-set" => self.change_from_page(args),
            "setup-browse-log" => Ok(pages::browse_log(desk)),
            "setup-open" => {
                self.open_setup();
                Ok(true.into())
            }
            "setup-finish" => {
                self.finish_setup(args);
                Ok(true.into())
            }
            "app-restart" => {
                if desk.can_restart() {
                    desk.restart();
                }
                Ok(true.into())
            }
            "draw-mode" => Ok(json!({ "gpu": cfg!(target_os = "macos") || self.run.lock().anyway().gpu })),
            "path-stat" => Ok(pages::path_stat(args)),
            "browse-path" => Ok(pages::browse(desk, args)),
            "text-file-save" => pages::save_text(desk, args),
            "text-file-open" => pages::open_text(desk, args),
            "game" => Ok(json!({ "game": game::id(self.game()), "choice": self.prefs.get().game.id() })),
            "game-files" => Ok(json!({ "log": desk.game_log(), "config": self.game_config.path() })),
            "game-binds" => Ok(json!(self.game_config.binds())),
            "hotkey-failures" => Ok(json!({ "failed": self.run.lock().anyway().hotkeys_failed })),
            _ => return None,
        })
    }
}
