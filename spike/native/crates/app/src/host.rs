//! What today's pages have for a main process: settings and setup, the game's
//! log, builds and the small calls, joined into one. The one owner of the
//! settings file. Nothing in here runs on the window's thread but `new`,
//! `save` and `play`, and none of those waits for a file while you play.
use crate::paths;
use crate::sight::Sight;
use crate::tab::Tabs;
use crate::updates;
use futures::channel::mpsc::UnboundedSender;
use serde_json::{Value, json};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, Weak};
use std::thread::ThreadId;
use std::time::Duration;
use woke_background::{Background, PcClock, Signed};
use woke_core::Game;
use woke_feature::log::Opened;
use woke_feature::{Features, topics};
use woke_net::Client;
use woke_setup::held::{Copied, Held};
use woke_pages::log::Goes;
use woke_pages::{Pages, Part, Said, Watched};
use woke_pob::Pob;
use woke_setup::{Ask, Setup};
use woke_web::{Browser, Event, Mouth, Options, Own, Place, page};

/// Drawn natively, so never on a page.
pub const NATIVE: [&str; 7] = ["menu", "price-check", "woke-loot-filter", "big-hit", "tree-marks", "scan-marks", "notices"];
/// The scans whose results are drawn over the game here.
const DRAWN: [&str; 4] = ["essence-scan", "runeshape-scan", "tree-overlay", "atlas-overlay"];
const SETUP: (i32, i32) = (820, 600);

/// For the overlay, from any thread.
pub enum Word {
    /// The settings changed, in another window or a tab.
    Settings,
    /// The app starts again, or ends.
    Restart,
    Quit,
    /// Picked at the icon by the clock.
    OpenSettings,
    OpenSetup,
    OpenFolder,
    ResetKey,
    /// Start again, and take over today's settings once more.
    TakeOver,
    /// A tip was shown or closed (ui/src/tips.rs).
    Tips,
    /// The page's look settings, by name.
    Look(Value),
    /// The app's own switches changed (woke-app.json).
    Prefs,
    /// The stash reader is on, or off: with it Net worth is a tool.
    Reader(bool),
    /// What became of an update, as the pages hear it.
    Update(Value),
    /// Areas entered, as the game's log has them, while you play.
    Zones(Vec<String>),
    /// The game's log was found, or another one: lines from before are in it.
    LogOpened,
    /// What a scan of the game's screen said, as the page gets it.
    Scan(Value),
    /// The last read of your character from pathofexile.com, and how it went.
    Character(Value),
    /// What a browser tab asks of the overlay.
    Page(Said),
    /// Picked at the icon: today's page in a browser tab, or a link to it for another device.
    OpenTab,
    TabLink,
    /// Something of Map mods' was set in the price check: its settings before, and now.
    MapMods(Box<(woke_price::maps::settings::MapMods, woke_price::maps::settings::MapMods)>),
    /// A feature wants that tool's window opened, there.
    Open(String, Value),
    /// The player wants the prices tried again, after a download that failed.
    PricesAgain,
    Log(String),
}

/// The pages that are open.
#[derive(Default)]
struct Mouths { tools: Mutex<Option<Mouth>>, setup: Mutex<Option<Mouth>>, tabs: Tabs }
pub(crate) fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> { m.lock().unwrap_or_else(|e| e.into_inner()) }
impl Mouths {
    fn say(&self, words: &str) { self.here(words); self.tabs.say(words) }
    /// The app's own windows on this PC, and no browser tab.
    fn here(&self, words: &str) { for m in [&self.tools, &self.setup] { if let Some(m) = &*lock(m) { m.say(words) } } }
}

pub struct Host {
    pub setup: Arc<Setup>,
    /// What works with no window open.
    pub features: Arc<Features>,
    pub chats: Arc<crate::features::Chats>,
    log: Arc<LogFor>,
    mouths: Arc<Mouths>,
    tell: UnboundedSender<Word>,
    playing: Mutex<Playing>,
    /// Where the marks of a scan are over the game: the same for each game played.
    pub marks: Arc<woke_screen::marks::Marks>,
    /// The native windows' copy of the settings.
    copied: Mutex<Copied>,
    /// And as the setup window has them, while it's open.
    setup_has: Mutex<Option<Held>>,
    /// The setup window, while it's open.
    window: Mutex<Option<Browser>>,
    /// Nothing is asked of the internet, for tests.
    offline: bool,
    /// Which alerts you heard, over a new browser and the other game.
    heard: woke_pages::Heard,
    ui: ThreadId,
}
/// What goes with the game that runs. Made when a page first asks.
#[derive(Default)]
struct Playing { poe2: bool, client: Option<Client>, desk: Option<Arc<Desk>>, sight: Option<Arc<Sight>> }
impl Playing {
    /// With no game yet, a page asks the sites all the same.
    fn connect(&mut self, offline: bool) { if !offline && self.client.is_none() && self.sight.is_none() { self.client = crate::overlay::client(self.poe2).ok() } }
}
/// One game's calls, and the settings its page starts with.
type Load = Arc<dyn Fn() -> Option<String> + Send + Sync>;
pub struct Desk { pub pages: Arc<Pages>, load: Arc<Mutex<Option<Load>>>, background: Arc<Background>, parts: Vec<Arc<dyn Part>> }

struct Settings(Arc<Setup>);
impl Part for Settings {
    fn answer(&self, op: &str, args: &Value) -> Option<Result<Value, String>> { self.0.answer(op, args) }
    /// A save is put together with what the native windows changed first
    /// (`tools.rs`), and "saved" is said after that.
    fn event(&self, name: &str, payload: &Value) -> bool {
        if name == "CLIENT->MAIN::update-host-config" { self.0.event(name, payload); }
        false
    }
}
/// poe.ninja's pages of a category, for the features.
struct Ninja(Client);
impl Part for Ninja {
    fn answer(&self, op: &str, args: &Value) -> Option<Result<Value, String>> { self.answer_text(op, args).map(|r| r.and_then(|t| serde_json::from_str(&t).map_err(|e| e.to_string()))) }
    fn answer_text(&self, op: &str, args: &Value) -> Option<Result<String, String>> {
        use woke_net::prices::overview::{OP, PAUSED};
        match op { OP => Some(self.0.overview_text(args)), PAUSED => Some(Ok(self.0.pause_text())), _ => None }
    }
}
struct Builds(Pob);
impl Part for Builds {
    fn answer(&self, op: &str, args: &Value) -> Option<Result<Value, String>> { self.0.answer(op, args) }
}
/// Who the game's log is followed for.
#[derive(Default)]
struct LogFor { page: AtomicBool, features: AtomicBool }
struct Log(Arc<Background>, UnboundedSender<Word>, Arc<LogFor>);
impl Part for Log {
    fn answer(&self, op: &str, args: &Value) -> Option<Result<Value, String>> {
        let said = self.0.answer(op, args);
        if matches!(op, "personal-set" | "experimental-set") && let Some(Ok(now)) = &said { let _ = self.1.unbounded_send(Word::Reader(now["on"] == true)); }
        said
    }
    fn answer_text(&self, op: &str, args: &Value) -> Option<Result<String, String>> { self.0.answer_text(op, args) }
    fn flush(&self, within: Duration) -> bool { self.0.flush(within) }
    fn event(&self, name: &str, payload: &Value) -> bool {
        if name == "CLIENT->MAIN::update-host-config" {
            // The page may need no log any more, but features do.
            self.2.page.store(payload["wokeGameLog"] != false, Relaxed);
            if self.2.features.load(Relaxed) { self.0.follow_log(payload["clientLog"].as_str()) } else { self.0.config(payload) }
        }
        false
    }
}

/// The parts of the game that is played now, whichever it was when the setup
/// window opened: that window stays open over a change of games.
pub(crate) struct Present(pub(crate) Weak<Host>);
impl Present {
    fn parts(&self) -> Vec<Arc<dyn Part>> { self.0.upgrade().map(|h| h.desk().parts.clone()).unwrap_or_default() }
}
impl Part for Present {
    fn answer(&self, op: &str, args: &Value) -> Option<Result<Value, String>> { self.parts().iter().find_map(|p| p.answer(op, args)) }
    fn answer_text(&self, op: &str, args: &Value) -> Option<Result<String, String>> { self.parts().iter().find_map(|p| p.answer_text(op, args)) }
    fn event(&self, name: &str, payload: &Value) -> bool { self.parts().iter().fold(false, |t, p| p.event(name, payload) || t) }
    fn flush(&self, within: Duration) -> bool { self.parts().iter().all(|p| p.flush(within)) }
}

/// The PoE 2 stash sync waits for a price check's calls, and counts them.
struct Counted(Arc<Background>);
impl woke_net::client::Watch for Counted {
    fn started(&self) -> u64 { self.0.trade_started() }
    fn ended(&self, token: u64, reply: Option<(woke_net::client::Trade, u16, &woke_net::http::Headers)>, price_check: bool, item: Option<&str>) {
        use woke_background::{Tool, TradeKind};
        use woke_net::client::Trade;
        // The site counts bulk searches apart, and the card leaves them out, as today.
        let kind = |t| match t { Trade::Search => TradeKind::Search, Trade::Fetch => TradeKind::Fetch, Trade::Exchange => TradeKind::Other };
        self.0.trade_ended(token, reply.map(|(t, status, headers)| (kind(t), status, headers)), if price_check { Tool::PriceCheck } else { Tool::Other }, item)
    }
}

/// Messages for every open page.
struct Events { mouths: Arc<Mouths>, tell: UnboundedSender<Word>, host: Arc<OnceLock<Weak<Host>>>, features: Arc<Features>, /** Whose log it is, for a game's own. */ poe2: bool }
impl woke_setup::Events for Events {
    fn send(&self, name: &str, payload: Value) {
        // Nobody holds anything back: no wait for an answer that can't come.
        if name == "MAIN->CLIENT::config-flush" && lock(&self.mouths.tools).is_none() {
            if let Some(h) = self.host.get().and_then(Weak::upgrade) { h.flushed() }
            return
        }
        // The tools' page gets them from the overlay, once what it holds itself is in (`Tools::told`).
        if name == "MAIN->CLIENT::config-changed" {
            if let Some(h) = self.host.get().and_then(Weak::upgrade) { h.tabs().changed(&h.setup); h.tell_setup() }
            return
        }
        self.mouths.say(&woke_pages::event(name, payload));
    }
    fn log(&self, line: &str) { let _ = self.tell.unbounded_send(Word::Log(line.into())); }
}
impl woke_background::Events for Events {
    fn send(&self, name: &str, payload: Value) {
        if name == "MAIN->CLIENT::game-log" {
            // Which area is entered, for the dock and the loot filter.
            let zones: Vec<String> = payload["lines"].as_array().into_iter().flatten().filter_map(Value::as_str).filter(|l| l.contains("Generating level ") || l.contains("] : You have entered ") || l.contains("[SCENE] Set Source [")).map(Into::into).collect();
            if !zones.is_empty() { let _ = self.tell.unbounded_send(Word::Zones(zones)); }
        }
        if name == "MAIN->CLIENT::game-log-opened" { let _ = self.tell.unbounded_send(Word::LogOpened); }
        if name == "MAIN->CLIENT::woke-event" && let Some(topic) = payload["topic"].as_str() { self.features.told(topic, &payload["data"]) }
        if payload["topic"] == "character-sync" { let _ = self.tell.unbounded_send(Word::Character(payload["data"].clone())); }
        self.mouths.say(&woke_pages::event(name, payload))
    }
    fn log(&self, line: &str) { let _ = self.tell.unbounded_send(Word::Log(line.into())); }
    fn log_opened(&self, path: &str, id: u64, at: u64) { self.features.log_opened(Opened { path: path.into(), poe2: self.poe2, id, at }) }
    fn log_lines(&self, path: &str, lines: &[String], to: u64) { self.features.log_lines(path, lines, |l| woke_background::line_time(l.as_bytes()), to) }
}

/// What only the app can do for the settings and the setup window.
struct Ours { host: Arc<OnceLock<Weak<Host>>>, tell: UnboundedSender<Word> }
impl Ours { fn host(&self) -> Option<Arc<Host>> { self.host.get()?.upgrade() } }
impl woke_setup::Desk for Ours {
    fn pick(&self, ask: &Ask) -> Option<PathBuf> { woke_setup::windows::pick(ask, None) }
    fn places(&self) -> woke_setup::Places { woke_setup::windows::places() }
    fn game_log(&self) -> Option<String> { self.host()?.desk().background.log_path() }
    fn open_setup(&self) -> bool { self.host().is_some_and(|h| h.open_setup()) }
    fn close_setup(&self) { if let Some(h) = self.host() { if let Some(w) = &*lock(&h.window) { w.close() } } }
    fn can_restart(&self) -> bool { true }
    fn restart(&self) { let _ = self.tell.unbounded_send(Word::Restart); }
    fn version(&self) -> String { updates::version() }
    fn can_update(&self) -> bool { updates::can() }
    fn auto_update(&self, on: bool) { updates::set_auto(on) }
    fn update_while_playing(&self, on: bool) { updates::set_while_playing(on) }
    fn opens_at_login(&self) -> Option<bool> { updates::opens_at_login() }
    fn set_opens_at_login(&self, on: bool) { updates::set_opens_at_login(on) }
}

impl Host {
    /// For what else has news for the overlay.
    pub fn teller(&self) -> UnboundedSender<Word> { self.tell.clone() }
    /// On the window's thread. Reads the app's own switches, one small file.
    /// `bring_over`: the first start takes a copy of what today's app saved.
    pub fn new(tell: UnboundedSender<Word>, bring_over: bool, offline: bool) -> Arc<Host> {
        let own: Arc<OnceLock<Weak<Host>>> = Arc::default();
        let mouths: Arc<Mouths> = Arc::default();
        let (features, chats) = crate::features::new(own.clone(), tell.clone());
        let events = Arc::new(Events { mouths: mouths.clone(), tell: tell.clone(), host: own.clone(), features: features.clone(), poe2: false });
        let setup = Setup::new(&paths::kept(), Arc::new(Ours { host: own.clone(), tell: tell.clone() }), events);
        let ui = std::thread::current().id();
        let to = tell.clone();
        setup.on_settings(move |_| {
            // The overlay's own save: it knows.
            if std::thread::current().id() != ui { let _ = to.unbounded_send(Word::Settings); }
        });
        let to = tell.clone();
        setup.on_prefs(move |p| { updates::set_auto(p.auto_update); updates::set_while_playing(p.update_while_playing); let _ = to.unbounded_send(Word::Prefs); });
        let open = mouths.clone();
        crate::faults::heard_by(move |words, goes| {
            open.here(&words);
            match goes { Goes::Anywhere => open.tabs.say(&words), Goes::ThisPc => open.tabs.say_here(&words), Goes::ScreenOnly => {} }
        });
        crate::performance::watch();
        if bring_over {
            today(&setup, &tell);
            for said in woke_setup::poe_re::once(&paths::kept(), woke_setup::windows::source) { let _ = tell.unbounded_send(Word::Log(said)); }
        }
        if let Some(script) = woke_setup::poe_re::script(&paths::kept()) { woke_pages::sites::start_with(script) }
        // Until a game's window is there: the one picked, else the last one played. Setup is for it.
        let poe2 = setup.start(&[]) == woke_setup::Game::Poe2;
        let (prefs, open) = (setup.prefs(), mouths.clone());
        woke_web::use_card(prefs.gpu_drawing);
        let read = setup.clone();
        let switches = move || { read.wait_for_prefs(); let p = read.prefs(); (p.auto_update, p.update_while_playing) };
        updates::start((prefs.auto_update, prefs.update_while_playing), switches, move |name, payload| open.say(&woke_pages::event(name, payload)), tell.clone());
        let host = Arc::new(Host { setup, features, chats, log: Arc::default(), mouths, tell, playing: Mutex::new(Playing { poe2, ..Default::default() }), marks: Arc::default(), copied: Mutex::default(), setup_has: Mutex::default(), window: Mutex::default(), offline, heard: woke_pages::Heard::new(), ui });
        let _ = own.set(Arc::downgrade(&host));
        host
    }

    /// The settings, for the native windows: they hold a copy from here on.
    pub fn start_settings(&self) -> Value { lock(&self.copied).start(&self.setup) }
    /// The settings as the native windows and the page have them together. What
    /// changed in them is saved: a change of the setup window's or a tab's that
    /// they haven't heard of yet stays, and reaches them as `Word::Settings`.
    /// Never waits for the disk. The page was told already.
    pub fn save(&self, mine: &Value) {
        debug_assert_eq!(std::thread::current().id(), self.ui);
        lock(&self.copied).save(&self.setup, mine);
        self.tell_copies();
    }
    /// A change by something that holds no copy, on any thread. The overlay and its page hear
    /// of it as `Word::Settings`.
    pub fn change(&self, f: impl FnOnce(&mut Value)) -> bool {
        let changed = self.setup.edit(f);
        if changed { self.tell_copies() }
        changed
    }
    /// The setup window and the tabs hold copies of their own.
    fn tell_copies(&self) {
        self.tell_setup();
        self.mouths.tabs.changed(&self.setup);
    }
    /// The settings as they are now, with what the native windows changed and haven't saved.
    pub fn take_settings(&self, mine: &Value) -> Value { lock(&self.copied).take(&self.setup, mine) }
    /// The setup window hears of the settings as they are now, unless it has them.
    pub(crate) fn tell_setup(&self) {
        // Held while it's said, so that it hears of two changes in their order.
        let mut held = lock(&self.setup_has);
        let Some(has) = held.as_mut() else { return };
        if let Some(now) = has.news(&self.setup.settings()) { self.say_setup(&now) }
    }
    fn say_setup(&self, contents: &str) { if let Some(m) = &*lock(&self.mouths.setup) { m.say(woke_pages::tell::changed(contents)) } }
    /// The setup window saved.
    fn setup_saved(&self, value: Value, text: &str, quiet: bool) {
        let mut held = lock(&self.setup_has);
        if let Some(back) = held.get_or_insert_with(|| Held::new(self.setup.settings())).saved(&self.setup, value, text, quiet) { self.say_setup(&back) }
        drop(held);
        if !quiet { self.mouths.tabs.changed(&self.setup) }
    }
    pub(crate) fn tabs(&self) -> &Tabs { &self.mouths.tabs }
    pub(crate) fn tell(&self, word: Word) { let _ = self.tell.unbounded_send(word); }
    /// The game that runs, or the last one that did, and what asks the sites for it.
    pub(crate) fn played(&self) -> (bool, Option<Client>) {
        let mut now = lock(&self.playing);
        now.connect(self.offline);
        (now.poe2, now.client.clone())
    }
    /// No tab is left. What only they needed goes too: no game made it, and no other page is open.
    pub(crate) fn tabs_gone(&self) {
        if lock(&self.mouths.tools).is_some() || lock(&self.mouths.setup).is_some() { return }
        let mut now = lock(&self.playing);
        if now.sight.is_some() { return }
        let gone = (now.desk.take(), now.client.take());
        drop(now);
        // It waits for threads of its own.
        std::thread::spawn(move || drop(gone));
    }
    /// The stash reader is on. personal.flag keeps it on, whatever the switch says.
    pub fn reader(&self) -> bool { self.setup.prefs().stash_reader || paths::kept().join("personal.flag").is_file() }
    /// The page's settings are in, and saved.
    pub fn flushed(&self) { self.setup.event("CLIENT->MAIN::config-flushed", &Value::Null); }

    /// A game's window is there. `client`: the price check's own, so the trade
    /// calls of every window are counted together.
    pub fn play(&self, game: Game, client: Option<Client>) {
        let poe2 = game == Game::Poe2;
        updates::playing(poe2);
        #[cfg(feature = "test-build")]
        crate::made_up::plays(game);
        // Its page was there before it, or stayed: the log is read from here on.
        if let Some(desk) = self.take_up(poe2, client) { desk.background.game_started() }
        let setup = self.setup.clone();
        let game = if game == Game::Poe2 { woke_setup::Game::Poe2 } else { woke_setup::Game::Poe1 };
        // The game's own keys, from its settings file.
        std::thread::spawn(move || {
            setup.playing(game);
            setup.read_game_config();
            setup.game_started();
            // Once a run, as today: only the player can change it, and nothing here can be seen till then.
            static WARNED: AtomicBool = AtomicBool::new(false);
            if setup.game_config().is_exclusive_fullscreen() && !WARNED.swap(true, Relaxed) {
                crate::tray::say("The overlay can't show over this game", "Path of Exile is in Fullscreen. Switch to Windowed Fullscreen in its Options, under Graphics.");
            }
        });
    }
    /// No game's window yet: its page works all the same.
    pub fn before_play(&self, game: Game, client: Option<Client>) {
        self.take_up(game == Game::Poe2, client);
        let setup = self.setup.clone();
        let game = if game == Game::Poe2 { woke_setup::Game::Poe2 } else { woke_setup::Game::Poe1 };
        std::thread::spawn(move || { setup.playing(game); setup.read_game_config() });
    }
    /// The same game again, and its page is there: both go on with the calls they have.
    fn take_up(&self, poe2: bool, client: Option<Client>) -> Option<Arc<Desk>> {
        crate::faults::playing(poe2);
        let mut now = lock(&self.playing);
        if now.sight.is_some() && now.poe2 == poe2 && now.client.is_some() == client.is_some() && now.desk.is_some() { return now.desk.clone() }
        let web = client.as_ref().and_then(|_| woke_net::saved::plain().ok());
        let (mouths, tell) = (self.mouths.clone(), self.tell.clone());
        let sight = Sight::new(Arc::new(move |name: &str, payload: Value| {
            if payload["topic"].as_str().is_some_and(|t| DRAWN.contains(&t)) { let _ = tell.unbounded_send(Word::Scan(payload.clone())); }
            // A right-click on a rune is answered where the rune is drawn.
            if payload["topic"] != "runeshape-scan" || payload["data"]["type"] != "right-click" { mouths.say(&woke_pages::event(name, payload)) }
        }), web, self.marks.clone());
        let was = std::mem::replace(&mut *now, Playing { poe2, client, desk: None, sight: Some(sight) });
        // A tab connects anew, to this game's calls.
        let mouths = self.mouths.clone();
        std::thread::spawn(move || {
            mouths.tabs.renew();
            // It waits for threads of its own.
            drop(was);
        });
        None
    }
    /// The trade client of the page that stayed when this game closed.
    pub fn client(&self, game: Game) -> Option<Client> {
        let now = lock(&self.playing);
        now.client.clone().filter(|_| now.sight.is_some() && now.desk.is_some() && now.poe2 == (game == Game::Poe2))
    }
    /// The browser is gone: nothing to follow the game's log for. `desk`: its own,
    /// which is the other game's when the player changed games.
    pub fn rest(&self, desk: &Desk) {
        *lock(&self.mouths.tools) = None;
        self.log.page.store(false, Relaxed);
        if !self.log.features.load(Relaxed) { desk.background.stop_log() }
    }
    /// The features need the game's log, page or no page. Not on the window's
    /// thread: it may make the game's calls. Again after every change of the
    /// settings or the game: following the same one goes on.
    pub fn follow_log(&self) {
        if self.wants_log() {
            self.log.features.store(true, Relaxed);
            self.desk().background.follow_log(self.setup.settings()["clientLog"].as_str());
        } else if self.log.features.swap(false, Relaxed) && !self.log.page.load(Relaxed) {
            let desk = lock(&self.playing).desk.clone();
            if let Some(d) = desk { d.background.stop_log() }
        }
    }
    /// The features do, and the loot filter: its strictness goes by the map you are in.
    fn wants_log(&self) -> bool {
        let game = if lock(&self.playing).poe2 { woke_settings::Game::Poe2 } else { woke_settings::Game::Poe1 };
        self.features.any() || woke_settings::is_on(game, &self.setup.settings(), "woke-loot-filter")
    }
    /// Nothing for `follow_log` to do: nobody but a page wants it, now or before.
    pub fn log_is_the_pages(&self) -> bool { !self.wants_log() && !self.log.features.load(Relaxed) }

    /// What reads the game's screen.
    pub fn sight(&self) -> Option<Arc<Sight>> { lock(&self.playing).sight.clone() }
    /// What the page would be told, for a native window. It may take long.
    pub fn ask(&self, op: &str, args: &Value) -> Option<Result<String, String>> {
        Some(self.desk().pages.answer(op, args))
    }

    /// The same for a feature, about the files of `game`: the player may have
    /// changed games since it wanted that. Of the game not played now there are
    /// only its files.
    pub fn ask_in(&self, game: Option<woke_settings::Game>, op: &str, args: &Value) -> Result<String, String> {
        // Kept documents are the same in both games.
        if let Some(said) = woke_pages::doc_answer(&paths::kept(), op, args) {
            if op == "doc-put" && said.is_ok() { self.tell_pages("MAIN->CLIENT::woke-event", changed(&args["collection"], &args["key"])) }
            return said.map(|v| v.to_string())
        }
        let poe2 = game.map(|g| g == woke_settings::Game::Poe2);
        let desk = {
            let mut now = lock(&self.playing);
            if poe2.is_none_or(|p| p == now.poe2) { Some(self.desk_of(&mut now)) } else { None }
        };
        let Some(desk) = desk else {
            let game = if poe2 == Some(true) { woke_background::Game::Poe2 } else { woke_background::Game::Poe1 };
            return woke_background::files_of(&paths::kept(), game, op, args).unwrap_or_else(|| Err(format!("{op}: the other game is played now")));
        };
        desk.pages.answer(op, args)
    }
    pub fn tell_pages(&self, name: &str, payload: Value) { self.mouths.say(&woke_pages::event(name, payload)) }

    fn desk(&self) -> Arc<Desk> { self.desk_of(&mut lock(&self.playing)) }
    fn desk_of(&self, now: &mut Playing) -> Arc<Desk> {
        if let Some(d) = &now.desk { return d.clone() }
        now.connect(self.offline);
        let made = Arc::new(self.make_desk(now.poe2, now.client.clone(), now.sight.clone()));
        now.desk = Some(made.clone());
        made
    }
    fn make_desk(&self, poe2: bool, client: Option<Client>, sight: Option<Arc<Sight>>) -> Desk {
        let events: Arc<dyn woke_background::Events> = Arc::new(Events { mouths: self.mouths.clone(), tell: self.tell.clone(), host: Arc::default(), features: self.features.clone(), poe2 });
        let background = Background::new(paths::kept(), if poe2 { woke_background::Game::Poe2 } else { woke_background::Game::Poe1 }, events);
        // Stash, sales and your character, on the app's one login.
        let login = client.as_ref().and_then(|_| crate::web::login().ok());
        let background = Arc::new(match &login {
            Some(l) => background.signed(Signed { transport: l.transport(), login: Arc::new(l.clone()), clock: Arc::new(PcClock) }),
            None => background,
        });
        if let Some(l) = &login { l.follow(&background) }
        background.start();
        if let Some(c) = &client { c.watch(Arc::new(Counted(background.clone()))) }
        // Links to builds lead to other sites, and never with the login.
        let web = client.as_ref().and_then(|_| woke_net::saved::plain().ok());
        let mut parts: Vec<Arc<dyn Part>> = vec![Arc::new(updates::Updates), Arc::new(Settings(self.setup.clone())), Arc::new(Builds(Pob::new(poe2, Arc::new(woke_pob::launch::Windows), web))), Arc::new(Log(background.clone(), self.tell.clone(), self.log.clone()))];
        if let Some(c) = &client { parts.push(Arc::new(Ninja(c.clone()))) }
        if let Some(s) = sight { parts.push(s) }
        let mouths = self.mouths.clone();
        let load: Arc<Mutex<Option<Load>>> = Arc::default();
        let (ask, kept) = (load.clone(), self.setup.clone());
        let contents = move || { let ask = lock(&ask).clone(); ask.and_then(|ask| ask()).unwrap_or_else(|| kept.settings().to_string()) };
        let pages = self.pages(poe2, client, contents, &parts, move |words| if let Some(m) = &*lock(&mouths.tools) { m.say(words) });
        Desk { pages, load, background, parts }
    }
    pub(crate) fn pages(&self, poe2: bool, client: Option<Client>, contents: impl Fn() -> String + Send + Sync + 'static, parts: &[Arc<dyn Part>], say: impl Fn(String) + Send + Sync + 'static) -> Arc<Pages> {
        let (setup, prefs) = (self.setup.clone(), self.setup.clone());
        let config = move || {
            json!({ "version": updates::version(), "updater": updates::state(), "contents": contents(), "configNotice": setup.notice() })
        };
        let pages = Pages::new(woke_pages::Options {
            page: paths::page(), kept: paths::kept(), poe2, version: updates::version(), http: client, desk: Arc::new(woke_pages::desk::Windows),
            config: Arc::new(config), ask_about_crashes: Box::new(move || prefs.prefs().crash_prompt), log: Some(crate::faults::log()), perf: Some(crate::performance::all()), heard: self.heard.clone(),
        }, Arc::new(say));
        for p in parts { pages.join(p.clone()) }
        pages
    }

    /// The tools' page: what it's served with, and who hears it. `key` opens and closes the overlay.
    pub fn serve(&self, key: Option<&str>) -> (Arc<Desk>, Own) {
        let desk = self.desk();
        crate::performance::mark("overlay page requested");
        let own = self.own(&desk.pages, key);
        (desk, own)
    }
    /// Every load of the tools' page starts with what `load` says: a reload must
    /// not bring back the settings from its first start.
    pub fn serves(&self, load: impl Fn() -> Option<String> + Send + Sync + 'static) { *lock(&self.desk().load) = Some(Arc::new(load)) }
    /// A native window wrote a file the pages keep too.
    pub fn doc_changed(&self, collection: &Value, key: &Value) {
        let said = changed(collection, key);
        self.features.told(topics::DOC, &said["data"]);
        self.tell_pages("MAIN->CLIENT::woke-event", said);
    }
    /// What the loot filter does with the items a page asked about.
    pub fn filter_takes(&self, all: Value) { self.mouths.say(&woke_pages::event("MAIN->CLIENT::woke-event", json!({ "topic": "loot-filter-takes", "data": all }))) }
    pub fn speaks(&self, mouth: Mouth) { *lock(&self.mouths.tools) = Some(mouth) }

    /// The setup window: today's page in a window like any program's. True: a new one.
    pub fn open_setup(self: &Arc<Self>) -> bool {
        let mut window = lock(&self.window);
        if let Some(w) = &*window { w.focus(); return false }
        let kept = self.setup.clone();
        let mouths = self.mouths.clone();
        let (poe2, client) = { let now = lock(&self.playing); (now.poe2, now.client.clone()) };
        // Its league list. The first setup is before any game, so there may be no client yet.
        let client = client.or_else(|| if self.offline { None } else { crate::overlay::client(poe2).inspect_err(|e| { let _ = self.tell.unbounded_send(Word::Log(format!("setup: {e}"))); }).ok() });
        let own = Arc::downgrade(self);
        let saves = {
            let own = own.clone();
            move |answer: Option<&Value>| if let Some(host) = own.upgrade() && let Some(has) = lock(&host.setup_has).as_mut() { has.begins(answer) }
        };
        let parts: [Arc<dyn Part>; 1] = [Arc::new(Watched { part: Present(own.clone()), op: "config-fresh", look: saves })];
        let contents = move || {
            let Some(host) = own.upgrade() else { return kept.settings().to_string() };
            let mut held = lock(&host.setup_has);
            let now = kept.settings();
            *held = Some(Held::new(now.clone()));
            now.to_string()
        };
        let pages = self.pages(poe2, client, contents, &parts, move |words| if let Some(m) = &*lock(&mouths.setup) { m.say(words) });
        let options = Options {
            title: "Woke PoE Trade · Setup".into(), url: format!("{}/index.html#setup", woke_pages::SITE), place: Place::Window { w: SETUP.0, h: SETUP.1 },
            data: paths::kept().join("tools"), new_windows_here: false, login: None, own: Some(self.own(&pages, None)),
        };
        let this = Arc::downgrade(self);
        let made = Browser::open(options, move |e| {
            let Some(this) = this.upgrade() else { return };
            match e {
                Event::Said(words) => match pages.hear(&words) {
                    Said::Save { text, temporary: true, quiet, .. } => this.setup.replace(&text, true, quiet),
                    Said::Save { value, text, quiet, .. } => this.setup_saved(value, &text, quiet),
                    Said::Restart => { let _ = this.tell.unbounded_send(Word::Restart); }
                    Said::Quit => { let _ = this.tell.unbounded_send(Word::Quit); }
                    Said::Look(all) => { let _ = this.tell.unbounded_send(Word::Look(all)); }
                    _ => {}
                },
                Event::Link(url) => { let _ = woke_pages::desk::Desk::open_link(&woke_pages::desk::Windows, &url); }
                Event::Failed(why) => { let _ = this.tell.unbounded_send(Word::Log(format!("setup: {why}"))); }
                Event::Closed { .. } => {
                    (*lock(&this.mouths.setup), *lock(&this.window)) = (None, None);
                    *lock(&this.setup_has) = None;
                    this.setup.setup_closed(false);
                }
                _ => {}
            }
        });
        match made {
            Ok(w) => { *lock(&self.mouths.setup) = Some(w.mouth()); *window = Some(w); true }
            Err(e) => { let _ = self.tell.unbounded_send(Word::Log(format!("setup: {e}"))); false }
        }
    }

    /// A page's files and calls, answered away from its window's thread.
    fn own(&self, pages: &Arc<Pages>, key: Option<&str>) -> Own {
        let answers = pages.clone();
        let desk = move |a: page::Ask| {
            let got = answers.ask(&woke_pages::Ask { method: a.method, path: a.path, headers: a.headers, body: a.body });
            page::Answer { status: got.status, headers: got.headers, body: got.body }
        };
        // The looks brought over from today's app go in before the page reads them.
        let looks = self.setup.page_script().unwrap_or_default();
        Own { desk: Arc::new(desk), script: format!("{looks}\n{}", pages.script(key, &[&NATIVE, woke_settings::opens::drawn()].concat(), woke_settings::opens::alone(), &woke_ui::look::KEYS)) }
    }

    /// Before the app ends: what the features and the pages hold is written. 3 s at most.
    pub fn before_quit(&self) {
        updates::end();
        let desk = lock(&self.playing).desk.clone();
        // Side by side: a page that hangs costs the features none of their time.
        std::thread::scope(|s| {
            if let Some(d) = &desk { s.spawn(|| d.pages.flush(Duration::from_millis(500))); }
            if !self.features.stop(Duration::from_secs(1)) { crate::faults::note("something was still being written as the app ended") }
        });
        self.setup.before_quit();
    }
}

fn changed(collection: &Value, key: &Value) -> Value { json!({ "topic": topics::DOC, "data": { "collection": collection, "key": key } }) }

/// The first start: everything today's app saved on this PC is copied over, or
/// once more when you asked for it. Its own folder is only read. Before
/// anything here has read its settings.
fn today(setup: &Setup, tell: &UnboundedSender<Word>) {
    use woke_net::prices::poe2::DaysStore;
    let kept = paths::kept();
    // The price check keeps PoE 2's days of prices in files of its own.
    let days = |all: &serde_json::Map<String, Value>| DaysStore(&kept).take_over(all.iter().filter_map(|(k, v)| Some((k.strip_prefix(woke_setup::storage::DAYS)?, v.as_str()?))));
    let first = woke_setup::takeover::at_start(setup, &kept, woke_setup::windows::source);
    // What a build from before the settings pages had set, also after a start that was cut short.
    woke_setup::catch_up::older(&kept);
    let note = || if let Some(n) = woke_setup::catch_up::note(&kept) { let _ = tell.unbounded_send(Word::Log(format!("{} {}", n.short, n.long.replace('\n', " ")))); };
    // A filter from before today's could come over, or with a new player's settings gone wrong.
    let filters = || {
        let tables = |g| woke_loot::GameTables::load(paths::data().parent()?, g).ok();
        for said in woke_setup::filter_again::once(&kept, woke_setup::windows::source, tables) { let _ = tell.unbounded_send(Word::Log(said)); }
    };
    let Some((said, over)) = first else {
        // Used before it could take everything over: once, what is missing here.
        let Some(added) = woke_setup::catch_up::once(&kept, woke_setup::windows::source) else {
            filters();
            return;
        };
        let leagues = days(&added.days);
        let left = if added.left.is_empty() { String::new() } else { format!("; couldn't read or write now: {}", added.left.join(", ")) };
        let _ = tell.unbounded_send(Word::Log(format!("Added from the app you had: {} files, {} entries, {leagues} leagues' daily prices{left}", added.files, added.entries)));
        filters();
        note();
        return;
    };
    if over {
        days(&setup.page_storage());
        woke_setup::catch_up::done(&kept);
    }
    let _ = tell.unbounded_send(Word::Log(said));
    filters();
    note();
}
