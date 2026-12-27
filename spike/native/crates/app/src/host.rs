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
use std::sync::{Arc, Mutex, OnceLock, Weak};
use std::thread::ThreadId;
use std::time::Duration;
use woke_background::{Background, PcClock, Signed};
use woke_core::Game;
use woke_feature::log::Opened;
use woke_feature::{Features, topics};
use woke_net::Client;
use woke_setup::held::Copied;
use woke_setup::looks::Looks;
use woke_pages::log::Goes;
use woke_pages::{Pages, Part, Said};
use woke_pob::Pob;
use woke_setup::{Ask, Setup};
use woke_web::{Mouth, Own, page};

/// Drawn natively, so never on a page.
pub const NATIVE: [&str; 7] = ["menu", "price-check", "woke-loot-filter", "big-hit", "tree-marks", "scan-marks", "notices"];
/// The scans whose results are drawn over the game here.
const DRAWN: [&str; 4] = ["essence-scan", "runeshape-scan", "tree-overlay", "atlas-overlay"];
/// Those of Settings › Look that no window takes from `look.rs`.
const PAGE_LOOKS: [&str; 3] = ["woke.pinScale", "woke.sizeFineTune", "woke.perfAdvanced"];

/// How far back in the game's log its start is looked for: more than a long day of play.
const GAME_START: u64 = 16 * 1024 * 1024;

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
    /// How the windows look changed.
    Look,
    /// First setup's window: opened, or brought to the front; and shut.
    SetupWindow,
    ShutSetup,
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
    /// Signed in to pathofexile.com, or no longer, or the reader that asks for it was switched.
    Signed(bool),
    /// Whose login it is, from the stash reader.
    Account(Option<String>),
    /// What a browser tab asks of the overlay.
    Page(Said),
    /// Picked at the icon: today's page in a browser tab, or a link to it for another device.
    OpenTab,
    TabLink,
    /// Something of Map mods' was set in the price check: its settings before, and now.
    MapMods(Box<(woke_price::maps::settings::MapMods, woke_price::maps::settings::MapMods)>),
    /// A feature wants that tool's window opened, there.
    Open(String, /** Which, of one that is there twice. */ Option<i64>, Value),
    /// The same, without the overlay: it's there the next time that is up.
    Show(String),
    /// Work of the marks over the game, by its key's target.
    Marks(String),
    /// A line of a feature's own at the foot of the game, for so long.
    Note(String, std::time::Duration),
    /// A feature shows something over the game, or takes it away.
    Over(Value),
    /// The player wants the prices tried again, after a download that failed.
    PricesAgain,
    Log(String),
}

/// The pages that are open.
#[derive(Default)]
struct Mouths { tools: Mutex<Option<Mouth>>, tabs: Tabs }
pub(crate) use woke_base::lock;
impl Mouths {
    fn say(&self, words: &str) { self.here(words); self.tabs.say(words) }
    /// The app's own windows on this PC, and no browser tab.
    fn here(&self, words: &str) { if let Some(m) = &*lock(&self.tools) { m.say(words) } }
}

pub struct Host {
    pub setup: Arc<Setup>,
    /// What works with no window open.
    pub features: Arc<Features>,
    pub chats: Arc<crate::features::Chats>,
    log: Arc<Mutex<LogFor>>,
    mouths: Arc<Mouths>,
    tell: UnboundedSender<Word>,
    playing: Mutex<Playing>,
    /// Where the marks of a scan are over the game: the same for each game played.
    pub marks: Arc<woke_screen::marks::Marks>,
    /// The native windows' copy of the settings.
    copied: Mutex<Copied>,
    /// Settings › Look.
    looks: Mutex<Looks>,
    /// The setup window is open.
    setup_up: AtomicBool,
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
/// Who the game's log is followed for. Locked while it is told to begin or stop: of two at once the later has the last word.
#[derive(Default)]
struct LogFor { page: bool, features: bool }
struct Log(Arc<Background>, UnboundedSender<Word>, Arc<Mutex<LogFor>>);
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
            let mut wants = lock(&self.2);
            wants.page = payload["wokeGameLog"] != false;
            // The features' log is the one in the settings (`follow_log`). What a page says may be older, or none at all.
            if !wants.features { self.0.config(payload) }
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
            if let Some(h) = self.host.get().and_then(Weak::upgrade) { h.tabs().changed(&h.setup) }
            return
        }
        if name == "MAIN->CLIENT::woke-event" && let Some(topic) = payload["topic"].as_str() { self.features.told(topic, &payload["data"]) }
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
        if payload["topic"] == "personal" { let d = &payload["data"]; let _ = self.tell.unbounded_send(Word::Signed(d["on"] != false && d["signedIn"] == true)); }
        if payload["topic"] == "stash-reader" { let _ = self.tell.unbounded_send(Word::Account(payload["data"]["account"].as_str().map(Into::into))); }
        if payload["topic"] == "character-sync" { let _ = self.tell.unbounded_send(Word::Character(payload["data"].clone())); }
        self.mouths.say(&woke_pages::event(name, payload))
    }
    fn log(&self, line: &str) { let _ = self.tell.unbounded_send(Word::Log(line.into())); }
    fn log_opened(&self, path: &str, id: u64, at: u64) {
        // The game says its version as it starts, which can be long before this app does.
        let (log, poe2) = (path.to_string(), self.poe2);
        std::thread::spawn(move || for (l, when) in woke_background::read_between(&log, None, at.saturating_sub(GAME_START), at) { woke_panel::game_version(&l, poe2, || when) });
        self.features.log_opened(Opened { path: path.into(), poe2: self.poe2, id, at })
    }
    fn log_lines(&self, path: &str, lines: &[String], to: u64) {
        for l in lines.iter().filter(|l| l.contains("User agent: PoE ")) { woke_panel::game_version(l, self.poe2, || woke_background::line_time(l.as_bytes())) }
        self.features.log_lines(path, lines, |l| woke_background::line_time(l.as_bytes()), to)
    }
}

/// What only the app can do for the settings and the setup window.
struct Ours { host: Arc<OnceLock<Weak<Host>>>, tell: UnboundedSender<Word> }
impl Ours { fn host(&self) -> Option<Arc<Host>> { self.host.get()?.upgrade() } }
impl woke_setup::Desk for Ours {
    fn pick(&self, ask: &Ask) -> Option<PathBuf> { woke_setup::windows::pick(ask, None) }
    fn places(&self) -> woke_setup::Places { woke_setup::windows::places() }
    /// None too for one that is waited for: the Toolkit then says that it isn't found.
    fn game_log(&self) -> Option<String> { self.host()?.desk().background.log_path().filter(|p| std::path::Path::new(p).is_file()) }
    fn open_setup(&self) -> bool { self.host().is_some_and(|h| h.open_setup()) }
    fn close_setup(&self) { let _ = self.tell.unbounded_send(Word::ShutSetup); }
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
            woke_install::guard::works(|| today(&setup, &tell));
            for said in woke_setup::poe_re::once(&paths::kept(), woke_setup::windows::source) { let _ = tell.unbounded_send(Word::Log(said)); }
        }
        if bring_over { woke_setup::folds::once(&setup, &paths::kept()) }
        woke_panel::open_game_versions(&paths::kept());
        if let Some(script) = woke_setup::poe_re::script(&paths::kept()) { woke_pages::sites::start_with(script) }
        // Until a game's window is there: the one picked, else the last one played. Setup is for it.
        let poe2 = setup.start(&[]) == woke_setup::Game::Poe2;
        let (prefs, open) = (setup.prefs(), mouths.clone());
        woke_web::use_card(prefs.gpu_drawing);
        let read = setup.clone();
        let switches = move || { read.wait_for_prefs(); let p = read.prefs(); (p.auto_update, p.update_while_playing) };
        let told = features.clone();
        let hear = move |name: &str, payload: Value| {
            match name { "MAIN->CLIENT::updater-state" => told.told("updater-state", &payload), _ => if let Some(topic) = payload["topic"].as_str() { told.told(topic, &payload["data"]) } }
            open.say(&woke_pages::event(name, payload))
        };
        updates::start((prefs.auto_update, prefs.update_while_playing), switches, hear, tell.clone());
        crate::next::watch(tell.clone());
        let looks = Looks::open(&paths::kept(), [&woke_ui::look::KEYS[..], &PAGE_LOOKS].concat());
        let host = Arc::new(Host { setup, features, chats, log: Arc::default(), mouths, tell, playing: Mutex::new(Playing { poe2, ..Default::default() }), marks: Arc::default(), copied: Mutex::default(), looks: Mutex::new(looks), setup_up: AtomicBool::new(false), offline, heard: woke_pages::Heard::new(), ui });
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
    /// The tabs hold copies of their own.
    fn tell_copies(&self) { self.mouths.tabs.changed(&self.setup) }
    /// The settings as they are now, with what the native windows changed and haven't saved.
    pub fn take_settings(&self, mine: &Value) -> Value { lock(&self.copied).take(&self.setup, mine) }
    pub fn with_looks<R>(&self, f: impl FnOnce(&Looks) -> R) -> R { f(&lock(&self.looks)) }
    /// Settings › Look, changed here: by name, null for one put back. On any thread.
    pub fn change_looks(&self, patch: &Value) {
        let mut looks = lock(&self.looks);
        if !looks.change(patch) { return }
        // Held while it's said, so that the page hears of two changes in their order.
        let all = looks.to_page(patch);
        if let Some(m) = &*lock(&self.mouths.tools) { m.say(woke_pages::tell::look(&all)) }
        self.looks_told(&looks);
    }
    /// To a page that listens from here on: what changed after its start was written.
    pub fn looks_again(&self) {
        let mut looks = lock(&self.looks);
        let Some(all) = looks.again() else { return };
        if let Some(m) = &*lock(&self.mouths.tools) { m.say(woke_pages::tell::look(&all)) }
    }
    /// And as the page has them.
    pub fn page_looks(&self, all: &Value, heard: u64) { let mut looks = lock(&self.looks); if looks.page_said(all, heard) { self.looks_told(&looks) } }
    fn looks_told(&self, looks: &Looks) {
        self.features.told("looks", &looks.all());
        self.tell(Word::Look);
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
        if lock(&self.mouths.tools).is_some() { return }
        let mut now = lock(&self.playing);
        if now.sight.is_some() { return }
        let gone = (now.desk.take(), now.client.take());
        drop(now);
        // It waits for threads of its own.
        woke_base::spawn("last game ends", move || drop(gone));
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
        #[cfg(any(feature = "test-build", feature = "wine-build"))]
        crate::made_up::plays(game);
        // Its page was there before it, or stayed: the log is read from here on.
        if let Some(desk) = self.take_up(poe2, client) { desk.background.game_started() }
        let setup = self.setup.clone();
        let game = if game == Game::Poe2 { woke_setup::Game::Poe2 } else { woke_setup::Game::Poe1 };
        // The game's own keys, from its settings file.
        woke_base::spawn("game settings", move || {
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
        woke_base::spawn("game settings", move || { setup.playing(game); setup.read_game_config() });
    }
    /// The same game again, and its page is there: both go on with the calls they have.
    fn take_up(&self, poe2: bool, client: Option<Client>) -> Option<Arc<Desk>> {
        crate::faults::playing(poe2);
        let mut now = lock(&self.playing);
        if now.sight.is_some() && now.poe2 == poe2 && now.client.is_some() == client.is_some() && now.desk.is_some() { return now.desk.clone() }
        let web = client.as_ref().and_then(|_| woke_net::saved::plain().ok());
        let (mouths, tell) = (self.mouths.clone(), self.tell.clone());
        let features = self.features.clone();
        let sight = Sight::new(Arc::new(move |name: &str, payload: Value| {
            if let Some(topic) = payload["topic"].as_str().filter(|t| DRAWN.contains(t)) {
                features.told(topic, &payload["data"]);
                let _ = tell.unbounded_send(Word::Scan(payload.clone()));
            }
            // A right-click on a rune is answered where the rune is drawn.
            if payload["topic"] != "runeshape-scan" || payload["data"]["type"] != "right-click" { mouths.say(&woke_pages::event(name, payload)) }
        }), web, self.marks.clone());
        let was = std::mem::replace(&mut *now, Playing { poe2, client, desk: None, sight: Some(sight) });
        // A tab connects anew, to this game's calls.
        let mouths = self.mouths.clone();
        woke_base::spawn("last game ends", move || {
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
        let mut wants = lock(&self.log);
        wants.page = false;
        if !wants.features { desk.background.stop_log() }
    }
    /// The features need the game's log, page or no page. Not on the window's
    /// thread: it may make the game's calls. Again after every change of the
    /// settings or the game: following the same one goes on.
    pub fn follow_log(&self) {
        let any = self.wants_log();
        // The game with its own calls: one path must not go to the other game's.
        let (poe2, desk) = {
            let mut now = lock(&self.playing);
            (now.poe2, if any { Some(self.desk_of(&mut now)) } else { now.desk.clone() })
        };
        let mut wants = lock(&self.log);
        if any {
            wants.features = true;
            let all = self.setup.settings();
            if let Some(d) = desk { d.background.follow_log(if poe2 { &all["woke"]["poe2"]["clientLog"] } else { &all["clientLog"] }.as_str()) }
        } else if std::mem::take(&mut wants.features) && !wants.page && let Some(d) = desk { d.background.stop_log() }
    }
    /// The features do, and the loot filter: its strictness goes by the map you are in.
    fn wants_log(&self) -> bool {
        let game = if lock(&self.playing).poe2 { woke_settings::Game::Poe2 } else { woke_settings::Game::Poe1 };
        self.features.any() || woke_settings::is_on(game, &self.setup.settings(), "woke-loot-filter")
    }
    /// Nothing for `follow_log` to do: nobody but a page wants it, now or before.
    pub fn log_is_the_pages(&self) -> bool { !self.wants_log() && !lock(&self.log).features }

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
            if op == "doc-put" && said.is_ok() { self.doc_changed(&args["collection"], &args["key"]) }
            return said.map(|v| v.to_string())
        }
        if let Some(said) = self.own_answer(op, args) { return said.map(|v| v.to_string()) }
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
    /// What only Settings and setup ask, that is the app's own.
    fn own_answer(&self, op: &str, args: &Value) -> Option<Result<Value, String>> {
        let done = Ok(Value::Bool(true));
        Some(match op {
            "looks" => Ok(self.with_looks(Looks::all)),
            "looks-set" => { self.change_looks(args); Ok(self.with_looks(Looks::all)) }
            "leagues-of" => self.leagues_of(args["game"] == "poe2"),
            "updater" => Ok(updates::state()),
            "app-log" => Ok(crate::faults::log().last(2000).into()),
            "licences" => std::fs::read_to_string(paths::page().join("THIRD_PARTY_NOTICES.txt")).map(Value::from).map_err(|e| e.to_string()),
            "update-install" => if updates::install_now() { done } else { Err("No update is waiting any more".into()) },
            "app-quit" => { self.tell(Word::Quit); done }
            _ => return None,
        })
    }
    fn leagues_of(&self, poe2: bool) -> Result<Value, String> {
        let (now, client) = self.played();
        if self.offline { return Err("offline".into()) }
        let client = match client.filter(|_| now == poe2) { Some(c) => c, None => crate::overlay::client(poe2)? };
        futures::executor::block_on(client.leagues()).and_then(|l| serde_json::to_value(l).map_err(|e| e.to_string()))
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

    /// The setup window, drawn on the window's thread (overlay/setup.rs). True: a new one.
    pub fn open_setup(&self) -> bool {
        self.tell(Word::SetupWindow);
        !self.setup_up.swap(true, Relaxed)
    }
    /// It's gone, by whatever way.
    pub fn setup_shut(&self) { if self.setup_up.swap(false, Relaxed) { self.setup.setup_closed(false); self.tell(Word::Log("setup shut".into())) } }

    /// A page's files and calls, answered away from its window's thread.
    fn own(&self, pages: &Arc<Pages>, key: Option<&str>) -> Own {
        let answers = pages.clone();
        let desk = move |a: page::Ask| {
            let got = answers.ask(&woke_pages::Ask { method: a.method, path: a.path, headers: a.headers, body: a.body });
            page::Answer { status: got.status, headers: got.headers, body: got.body }
        };
        // The looks brought over from today's app go in before the page reads them.
        let brought = self.setup.page_script().unwrap_or_default();
        let ours = lock(&self.looks).script();
        let names = [&woke_ui::look::KEYS[..], &PAGE_LOOKS].concat();
        Own { desk: Arc::new(desk), script: format!("{brought}\n{ours}\n{}", pages.script(key, &[&NATIVE, woke_settings::opens::drawn()].concat(), woke_settings::opens::alone(), &names)), alone: false }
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
