//! The window over the game, and what a hotkey press does.
//!
//! Here: what the overlay holds, who has the keyboard, and how it goes away. By subject in `overlay/`: `events` (the game
//! and its hotkeys), `price_check`, `loot_filter`, `tool_ties` (the tools and the dock), `prefs`, `games` (a game is loaded or
//! let go), `drawn`, `start`.
//!
//! Each of these was measured or cost a bug; keep them when you change this file:
//! - `platform::calm` comes right after the window opens. Without it a hidden
//!   window keeps a whole processor core busy.
//! - `warm` draws a check nobody sees after launch, or your first real one is slow.
//! - `show` puts the window on screen only once its content is set: an old
//!   picture would flash up otherwise.
//! - On `Event::Focus` the overlay takes the focus when nothing has it. Escape
//!   does nothing on a fresh dock otherwise.
//! - The window opens with `focus: false, show: false`, and platform.rs never
//!   activates it but on `Cmd::OpenOverlay`: the game must keep the keyboard.
//! - Between the key and `show` this thread works for about 1 ms. Nothing there
//!   reads a file, waits for a lock someone holds long, or asks another thread.
//! - The loot filter goes into PoE's own folder (Guy's yes, 24 Dec): only from `main`, past `loot::plays`.
use crate::game_actions::{Lost, What, Who, Why};
use crate::lost_lines::{self, LostLines, Tell};
use crate::missed::{self, Missed};
use crate::{game_actions, loot, paths};
use crate::host::{Host, Word};
use crate::tools::{READY, Tools, ToolsEvent};
use crate::web::{Web, WebEvent};
use woke_pages::Said;
use crate::platform::{self, Cmd, Event, Hold, Rect};
use woke_dock::{Dock, DockEvent, Shared};
use woke_settings::{Settings, keys, opens::{Opens, opens}};
mod dock;
mod events;
mod prefs;
mod tool_ties;
mod games;
mod loot_filter;
mod past;
mod price_check;
mod drawn;
mod start;
mod carried;
mod checks;
mod health;
mod item_ties;
mod kept;
mod leagues;
mod looks;
mod setup;
pub(crate) mod loot_ties;
mod loot_window;
mod marks;
mod new_data;
mod notes;
mod notices;
use loot_window::LootWindow;
pub use start::{run, start};
use start::internet;
mod place;
mod play;
mod play_filter;
mod rig;
mod search;
mod sites;
mod windows;
use windows::Layer;
use futures::StreamExt;
use futures::channel::mpsc;
use gpui::prelude::FluentBuilder as _;
use gpui::*;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use std::sync::{Arc, LazyLock, Mutex};
use std::time::{Duration, Instant};
use woke_core::parser::item::ItemRarity;
use woke_core::{BaseType, Game, GameData, Namespace, ParsedItem};
use woke_filter_ui::leaving::Leaving;
use woke_filter_ui::{Back, CardEvent, Disk, Editor, EditorEvent, Filter, FilterEvent, ItemCard};
use woke_net::art::Pictures;
use woke_net::http::Transport;
use woke_net::prices::clusters::Clusters;
use woke_net::prices::store::{Last, Prices};
use woke_net::{Client, ClientOptions, Owed};
use woke_net::prices::history::History;
use woke_net::prices::trust::CardChances;
use woke_net::prices::unid::UnidPrices;
use woke_net::prices::units::PriceUnit;
use woke_panel::ninja::{About, InstantCard, NinjaEvent, Span, instant_area, instant_place};
use woke_core::parser::meta::ItemCategory;
use woke_net::trade::leagues::Leagues;
use woke_settings::played::Played;
use woke_price::maps::{settings::MapMods, shared};
use crate::map_mods::Kept;
use woke_ui::parts::{hotkey, moves};
use woke_panel::{Escape, Kit, Market, Odd, Panel, PanelEvent, SignIn, Sources, UNSUPPORTED, View, is_retired};
use woke_price::frame::Position;
use woke_ui::look;
use woke_ui::theme::*;
use woke_panel::related::{CARD_GAP, Folds, SIDE_COLUMN, SIDE_WIDTH, Side, SideEvent};

use std::cell::Cell;
use std::sync::atomic::Ordering::Relaxed;
use std::rc::Rc;
use woke_price::actions::Tiers;
use woke_choices::{Choices, Ticks};
use woke_price::filters::{Check, create_presets};
use woke_price::tables::Tables;

/// The mouse's side button nearest to you.
const BACK: MouseButton = MouseButton::Navigate(gpui::NavigationDirection::Back);
/// Prices come in parts: a saved filter is rewritten once they've settled.
const SETTLE: Duration = Duration::from_secs(10);
/// How long a game that runs already has to be found, before the tools start without one.
const FINDS: Duration = Duration::from_secs(2);
const FADE: Duration = Duration::from_millis(50);
/// The fade starts partly there: a first picture nobody can see is a frame lost.
const SEEN: f32 = 0.35;
/// A minute after everything is closed the app is small again.
const UNUSED: Duration = Duration::from_secs(50);
/// And no hotkey for this long.
const CALM: Duration = Duration::from_secs(10);
/// `WOKE_FADE` sets another length in ms, 0 for none, to measure with.
/// What the browsers get to end by themselves when the app does. With 3 s for what is
/// written first and a second each for three that have to be ended, it stays within what setup and the starter wait.
const BROWSERS: Duration = Duration::from_secs(4);
const _: () = assert!(BROWSERS.as_secs() + 3 + 3 < woke_install::guard::QUITS.as_secs());
static FADES: LazyLock<Duration> = LazyLock::new(|| std::env::var("WOKE_FADE").ok().and_then(|v| v.parse().ok()).map_or(FADE, Duration::from_millis));
/// Slower to draw than this, a fade has one step or two: it's not seen, only waited for.
const TOO_SLOW: Duration = Duration::from_millis(25);
/// How many checks in a row were drawn that slowly.
static SLOW: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);
fn fade_now() -> Duration { if !woke_panel::moving() || SLOW.load(Relaxed) >= 2 { Duration::ZERO } else { *FADES } }
/// Times how long the first picture of a check just opened takes to get to the screen.
fn time_drawing(window: &mut Window) {
    window.on_next_frame(|w, _| {
        let first = Instant::now();
        w.on_next_frame(move |_, _| {
            let slow = first.elapsed() > TOO_SLOW;
            SLOW.store(if slow { SLOW.load(Relaxed).saturating_add(1) } else { 0 }, Relaxed);
        });
    });
}
/// What happened when since the last check opened, kept only while logging.
static MARKS: Mutex<Option<Vec<(&'static str, Instant)>>> = Mutex::new(None);
pub fn mark(what: &'static str) { if let Some(m) = &mut *MARKS.lock().unwrap_or_else(|e| e.into_inner()) && m.len() < 40 { m.push((what, Instant::now())) } }
/// The frames after a check opens, then all marks in one line.
fn frames(left: u8, pressed: Instant, window: &mut Window) {
    window.on_next_frame(move |w, _| {
        mark("frame");
        if left > 0 { return frames(left - 1, pressed, w) }
        let all = MARKS.lock().unwrap_or_else(|e| e.into_inner()).take().unwrap_or_default();
        println!("steps: {}", all.iter().map(|(n, t)| format!("{n} {:.1}", ms(t.saturating_duration_since(pressed)))).collect::<Vec<_>>().join(", "));
    });
}
/// `Generating level 83 area "MapWorldsStrand" with seed 1` in the game's log: the area and its level.
fn area_of(line: &str) -> Option<(&str, u32)> {
    let (level, rest) = line.split_once("Generating level ")?.1.split_once(" area \"")?;
    Some((rest.split_once('"')?.0, level.parse().ok()?))
}
/// How long the key again on the card's item means "live offers".
const AGAIN: Duration = Duration::from_secs(15);
/// The game's side panel is 986 wide at 1600 high.
const SIDE_PANEL: f32 = 986. / 1600.;
/// The circle on the checked item.
const CIRCLE: f32 = 80.;

/// How long Reprice's check may take to open.
const REPRICE: Duration = Duration::from_secs(10);
/// How long a sample check of What's new may take to come.
const SAMPLE: Duration = Duration::from_secs(10);

/// One game's items and mods, read once. `root`: the "public" folder they are from.
pub struct Books { pub kit: Arc<Kit>, pub root: std::path::PathBuf, /** Newer than the app's own. */ pub set: Option<woke_live::Set> }
impl Books {
    /// The app's own.
    pub fn read(game: Game) -> Result<Books, String> { Self::read_at(paths::data(), None, game) }
    pub fn read_at(root: std::path::PathBuf, set: Option<woke_live::Set>, game: Game) -> Result<Books, String> {
        let data = GameData::load(&root, game).map_err(|e| format!("{e:?}"))?;
        let files = root.join("data");
        let tables = Tables::load(&files, game).map_err(|e| format!("{e:?}"))?;
        Ok(Books { root, set, kit: Arc::new(Kit::new(Arc::new(data), tables, &files, &paths::kept().join(if game == Game::Poe2 { "poe2" } else { "poe1" }))) })
    }
    /// The mod tiers, for the menu and the wheel. Half the reading time, so not before "ready".
    pub fn read_tiers(&self) -> Result<(), String> {
        let game = if self.kit.data.is_poe2() { Game::Poe2 } else { Game::Poe1 };
        let tiers = Tiers::load(&self.root.join("data"), game).map_err(|e| format!("{e:?}"))?;
        let _ = self.kit.tiers.set(tiers);
        self.kit.read_unid_rules();
        Ok(())
    }
    /// The item text as an open check.
    pub fn check(&self, text: &str, league: &str) -> Result<Check, String> {
        let item = woke_core::parse(&self.kit.data, text).map_err(|e| e.as_str().to_string())?;
        if item.category == Some(ItemCategory::Sentinel) && item.rarity != Some(ItemRarity::Unique) { return Err(UNSUPPORTED.into()) }
        self.check_item(item, league)
    }
    /// A check of an item known by name only. It may read a file: not on the window's thread.
    fn check_named(&self, info: &Arc<BaseType>, league: &str) -> Result<Check, String> {
        self.check_item(woke_panel::by_name::made(&self.kit.data, info).ok_or("It can't be checked by its name.")?, league)
    }
    /// What a tool or a paste asks for. Off the window's thread too.
    pub(crate) fn check_asked(&self, text: &str, item: &serde_json::Value, league: &str) -> Result<Check, String> {
        if item.is_null() { return self.check(text, league) }
        self.check_item(woke_panel::by_name::asked(&self.kit.data, text, item)?, league)
    }
    /// The same for an item made from its name.
    pub fn check_item(&self, item: ParsedItem, league: &str) -> Result<Check, String> { self.check_in(Arc::new(item), league, None) }
    /// `last`: the currency a check of the same item had, which it keeps, "any" too.
    fn check_in(&self, item: Arc<ParsedItem>, league: &str, last: Option<Option<String>>) -> Result<Check, String> {
        let mut presets = create_presets(&self.kit.data, &self.kit.tables, &item, &self.kit.choices.count_in(self.kit.player().options(league, last))).map_err(|e| e.to_string())?;
        // A Valdo map with no mods is made up ("valdo headhunter" in Ctrl + Space): with or without the Void mod.
        if item.map_completion_reward.is_some() && item.new_mods.is_empty() && !item.mods_lost {
            for s in presets.presets.iter_mut().flat_map(|p| &mut p.stats) { woke_price::maps::valdo::any_void(s) }
        }
        for p in presets.presets.iter_mut().filter(|p| p.id != "filters.preset_bulk") { self.kit.choices.apply(&mut p.stats) }
        Ok(Check { item, presets })
    }
}

/// A client for one game's trade site and leagues.
pub fn client(poe2: bool) -> Result<Client, String> {
    /// The trade site's limits, for both games and as long as the app runs.
    static OWED: LazyLock<Owed> = LazyLock::new(Owed::default);
    Ok(Client::on(ClientOptions { poe2, ..Default::default() }, crate::web::connection()?, OWED.clone()))
}
/// The trade client and price book of one game.
pub fn market(poe2: bool, kept: Option<Client>, changed: impl Fn() + Send + Sync + 'static) -> Result<Market, String> {
    let client = match kept { Some(c) => { c.clear_trade_cache(); c } None => client(poe2)? };
    let prices = Prices::new(&client, paths::kept(), paths::data().join("data"), changed);
    Ok(Market { client, prices: Arc::new(prices) })
}

/// The window and the list beside it.
#[derive(Clone)]
struct Checked {
    view: View,
    side: Option<Entity<Side>>,
    /// On that side of the screen; the list stands towards the middle.
    right: bool,
    /// Where the item was checked.
    at: (i32, i32),
}

/// Whether a new check searches the trade site.
#[derive(Clone, Copy, PartialEq)]
enum Ask {
    /// The same check again.
    No,
    /// As its kind and the settings say.
    Itself,
    /// The same, for one asked for inside the overlay: listings are wanted.
    Wanted,
    /// Live offers were asked for.
    Now,
    /// The small card's, back as the window: no new check to count. `locked`: the card was opened to be used.
    Back { locked: bool },
}

/// What stands on screen for a check.
enum Shown {
    Window(Checked),
    /// poe.ninja's price beside the mouse, for what it prices exactly.
    Card { card: Entity<InstantCard>, mouse: (i32, i32), size: Rc<Cell<Size<Pixels>>>, side: Entity<Side>, side_size: Rc<Cell<Size<Pixels>>>, tracked: Option<Rect>, text: String, focus: bool, since: Instant },
    /// What the loot filter does with the item under the mouse; right of the screen's middle or left.
    Rule { card: Entity<ItemCard>, right: bool },
    /// The overlay is ready, and the key that opens it.
    Ready,
}
/// `fade` is none for the unseen check that readies fonts and pictures.
struct Open { shown: Shown, fade: Option<Duration>, /** How it comes. */ comes: Option<gpui::Moving>, _events: Vec<Subscription> }

pub struct Overlay {
    pub(crate) books: Option<Arc<Books>>,
    market: Option<(Market, Sources)>,
    /// Each game's last prices, for when it starts again soon.
    prices: [Option<Last>; 2],
    /// The game and league: everything here that depends on them is given this.
    played: Played,
    /// The instant card's range, as last left.
    span: Span,
    /// The note about lines the game never got: over everything else, and beside any other note.
    lost: LostLines,
    keys: FocusHandle,
    /// The window stays open while you play, see-through with the mouse off it.
    pinned: bool,
    /// Unpinned by a click while you play: it goes once the mouse leaves it.
    leaves: bool,
    /// All of it was just shut, and fades: till then it's seen over the game, which has its clicks and keys already.
    fades: Option<Task<()>>,
    /// A tool's window is pinned to stay while you play.
    stays: bool,
    /// The game is in front.
    in_game: bool,
    /// A window that has the overlay to itself is up, so the check is out of sight.
    covered: bool,
    /// The overlay was asked to open for a box on the pinned window.
    boxed: bool,
    /// The overlay has the keyboard for that box alone: the mouse leaving the check gives it back. Opened by hand it stays, as today.
    lent: bool,
    /// The mouse is on the pinned window.
    hovered: bool,
    /// The window's open menu that may reach past it, on the screen in real pixels.
    check_menu: Option<Rect>,
    /// Whether it has rested there long enough for its clicks to be ours.
    rest: woke_desktop::front::Rest,
    active: bool,
    /// The last check in the window, for the key with nothing under the mouse.
    last: Option<Checked>,
    /// The list of past searches beside the check, while it's open.
    past: Option<past::PastOpen>,
    /// The next window grows out of this point.
    grows_from: Option<Point<Pixels>>,
    /// The small card came after it: its item, where, and whether it was opened to be used, for the window it comes back as.
    carded: Option<(String, (i32, i32), bool)>,
    /// The side list's groups the player keeps open or folded.
    folds: Arc<Folds>,
    /// The window's item, as copied; and as read, when it could be.
    text: String,
    item: Option<Arc<ParsedItem>>,
    /// To reach the window from work that ends later.
    win: Option<AnyWindowHandle>,
    /// Where the player dragged the window, and the drag now.
    place: Option<Position>,
    drag: Option<place::Drag>,
    drawn: Rc<Cell<Bounds<Pixels>>>,
    /// What stands beside the check, as last drawn.
    beside_drawn: Rc<Cell<Bounds<Pixels>>>,
    leagues: Option<Leagues>,
    /// The list was read this launch; it is being asked for now.
    leagues_read: bool,
    /// Names a page listed that weren't here: the list was read again for them.
    leagues_seen: Vec<String>,
    asking: bool,
    reading: Option<Task<()>>,
    pub(crate) settings: Shared,
    /// Who keeps the settings, and what the browser's pages call.
    host: Arc<Host>,
    /// The game the host has the calls of.
    hosted: Option<Game>,
    /// Which screen scans were on when the settings were last looked at, and in which game.
    scans_on: Option<(Game, [bool; 2])>,
    /// The game's window is there.
    found: bool,
    /// `--title`: a stand-in's window, whatever the settings say.
    titled: bool,
    /// Settings' own title of the game's window, as it was at the start: a changed one counts from the next, as today's.
    own_title: String,
    /// The note that it's ready is still to come: it waits for the game to be in front.
    greeting: bool,
    /// The settings hold a test's own keys: never saved.
    trial: bool,
    dock: Entity<Dock>,
    _dock: [Subscription; 2],
    /// The icons over the game while you play.
    play: play::Playing,
    /// The tooltips dragged off their rows.
    kept: kept::Keeping,
    /// What the scans found, drawn on the game.
    marks: marks::Marks,
    carried: Option<carried::Carrying>,
    /// Every panel is hidden, until the same key. Not kept.
    hidden: bool,
    /// Alt is held to see the game: only a tooltip left over it is drawn.
    peek: bool,
    /// What keeps the window over the game, as last said in the log.
    holding: std::cell::RefCell<String>,
    /// Only for `examples/acts.rs`.
    rig: Option<rig::Rig>,
    rect: Rect,
    scale: f32,
    /// The player clicked into the overlay, so the game taking focus back closes it.
    used: bool,
    open: Option<Open>,
    pub(crate) game: Game,
    /// The tools' own windows, and the order they and the check lie in.
    windows: Entity<woke_window::Windows>,
    layers: windows::Layers,
    /// The sites in those windows, as last drawn.
    sites_at: std::cell::RefCell<Vec<woke_pages::sites::Placed>>,
    /// The loot filter's window, from its first opening until the game ends.
    loot: Option<Entity<Editor>>,
    /// While it's open, which it stays beside a check and with the game in front (then unseen).
    loot_up: Option<LootWindow>,
    /// The overlay hasn't been up yet: its window may have been left open the last time.
    loot_left: bool,
    loot_place: Option<Position>,
    /// Where the steps for a new filter file were drawn.
    steps_drawn: Rc<Cell<Bounds<Pixels>>>,
    /// The last step of Stricter or Looser: one before it has nothing more to say.
    filter_step: u32,
    /// Its window closed: its pages go in a while, unless it opens again.
    loot_rest: Option<Task<()>>,
    /// When the player was last told that a key came to nothing.
    stuck: Option<Instant>,
    /// Runs since the last window closed: then unused memory goes back.
    unused: Option<Task<()>>,
    /// A window of our own was on screen since then.
    windows_used: Cell<bool>,
    /// Asks where the mouse is, after an opening.
    mouse_again: Option<Task<()>>,
    /// Cluster jewels' prices, only the filter's.
    clusters: Option<Clusters>,
    /// The filter that window, the item card and the price check's chip read.
    pub(crate) filter: Option<Entity<Filter>>,
    /// What the last switch of the strictness can go back to, and what the filter knows of the game and the build.
    undo: Option<Back>,
    /// The Undo of the last note that a tool's window left behind, and its number.
    left: (u64, Option<woke_ui::parts::On<()>>),
    /// Letters typed beside every box, until search has the keyboard.
    typed: crate::typed::Typed,
    ties: loot_ties::Ties,
    health: health::Health,
    /// The Ctrl + Space search, over all else.
    search: search::Searching,
    /// The last areas you entered, for a filter that is read later.
    areas: Vec<(String, u32)>,
    /// An area was entered since the log's end was asked for.
    moved: bool,
    rule: Option<Entity<ItemCard>>,
    pub(crate) judged: Option<crate::verdict::Judge>,
    /// The listing Net worth's Reprice asked a check for, and when.
    reprice: Option<(String, Instant)>,
    /// What's new's "Show me": the part of the sample to flash, and when it was asked.
    flash: Option<(&'static str, Instant)>,
    /// Filters of before, while a save of theirs is still on its way.
    leaving: Leaving,
    /// How many times a game's data was asked for, or its game went: what comes in for an older one is dropped.
    loads: usize,
    /// New prices on their way to the filter.
    pricing: Option<Task<()>>,
    notices: notices::Notices,
    /// Looks for newer item data while the game runs.
    newer: Option<Task<()>>,
    count: usize,
    log: bool,
    /// Never calls the trade site or poe.ninja, for tests.
    offline: bool,
    web: Entity<Web>,
    tools: Entity<Tools>,
    _tools: Subscription,
    _windows: Subscription,
    _own_key: Subscription,
    /// Whose "Sign in" door was clicked.
    signing_in: Option<WeakEntity<Panel>>,
    _web: Subscription,
}

impl Overlay {
    /// The window is over the game only while there's something to draw on it.
    /// Whatever else is drawn while you play counts here too.
    fn on_screen(&self) {
        let in_play = self.drawn_in_play();
        // Said first, or it would be gone for a moment.
        if in_play { platform::set_shown_without_focus(true) }
        platform::send(Cmd::Show(self.open.is_some() || self.active));
        if !in_play { platform::set_shown_without_focus(false) }
        self.say_holding();
    }
    /// The last of it was shut: seen till it faded.
    fn fades_out(&mut self, takes: Duration, cx: &mut Context<Self>) {
        if self.open.is_some() || self.active || cx.reduce_motion() { return }
        self.fades = Some(cx.spawn(async move |this, cx| {
            // A frame or two go by before it begins, and one without it comes after (`come_and_go`).
            cx.background_executor().timer(takes + Duration::from_millis(120)).await;
            let _ = this.update(cx, |this, _| { this.fades = None; this.on_screen() });
        }));
    }
    /// Nothing was open for a while: memory nobody uses goes back to Windows.
    fn give_back(&mut self, cx: &mut Context<Self>) {
        if self.open.is_some() || self.active { return }
        let start = Instant::now();
        // What shows while you play keeps its pictures.
        if !self.drawn_in_play() { woke_ui::art::let_go(cx) }
        gpui::spare::let_go(cx);
        // The files of the tools' page: it has read them, and asks again for what it wants again.
        let (files, bytes) = woke_web::body::let_go();
        crate::memory::let_go();
        self.say(format!("memory: spare parts given back in {:.1} ms, with {files} answers the page had read ({:.1} MB)", ms(start.elapsed()), bytes as f64 / 1048576.));
    }
    /// A price check has the overlay to itself while it's open, as today: the dock and the tools are out of
    /// sight till it closes. Pinned, it is a window like any other.
    fn check_alone(&self) -> bool {
        match &self.open {
            Some(Open { shown: Shown::Window(_), fade: Some(_), .. }) => !self.pinned,
            Some(Open { shown: Shown::Card { .. }, .. }) => true,
            // `fade`: the one that only readies the pictures isn't on screen.
            _ => false,
        }
    }
    /// So does the loot filter's card for an item. Its own window stays: the help page there opens that card.
    fn card_alone(&self) -> bool { self.check_alone() || matches!(&self.open, Some(Open { shown: Shown::Rule { .. }, .. })) }
    /// The dock shows whenever the overlay has the keyboard, but not over those.
    fn dock_up(&self) -> bool { self.active && !self.hidden && !self.search.up && !self.card_alone() }
    /// Its menus and All tools lie over every window, a pinned check too, as today. The dock itself lies under them.
    fn dock_drawn(&self, menu: bool, cx: &App) -> Option<AnyElement> {
        (self.dock_up() && self.dock.read(cx).has_popup() == menu).then(|| div().absolute().top_0().left_0().size_full().child(look::frame(1., self.dock.clone())).into_any_element())
    }
    fn is_own_key(&self, k: &gpui::Keystroke) -> bool {
        // A test types here itself.
        self.rig.as_ref().is_none_or(|r| !r.typing) && self.settings.borrow().value["overlayKey"].as_str().is_some_and(|o| hotkey::is(k, o))
    }
    /// The overlay's own key puts it away, whatever has the keyboard.
    fn own_key(&mut self, e: &KeyDownEvent, cx: &mut Context<Self>) {
        // Still held, or pressed again before the overlay is gone: the thread that has the keyboard's word tells which.
        if e.is_held || platform::own_key_waits(self.active) { platform::own_key(e.is_held) } else { platform::own_key_took(); self.leave(cx) }
    }
    /// A click beside everything, or the overlay's own key: back to the game.
    #[track_caller]
    fn leave(&mut self, cx: &mut Context<Self>) {
        // A box that asked for the keyboard, and never got it.
        if !self.active { self.boxed = false }
        if self.pinned { self.say_who("left"); platform::send(Cmd::FocusGame) } else { self.shut(cx) }
    }
    /// A note may quote a chat line, a buyer or a name the player gave: its words go to a test only, never to the log.
    fn say_note(&self, text: &str) {
        crate::faults::note("a note was shown");
        if self.log { println!("note: {text}") }
    }
    /// Which of the many ways out it was, for an overlay that goes away with nobody asking for it.
    #[track_caller]
    fn say_who(&self, what: &str) {
        if self.active { let by = std::panic::Location::caller(); self.say(format!("the overlay is {what} by {}:{}", by.file().rsplit(['/', '\\']).next().unwrap_or(""), by.line())) }
    }
    /// Shift + Space shuts the overlay, the game hears both let go, and Windows now and then never tells us:
    /// the next Escape was Shift + Escape then, and did nothing. The toolkit puts it right, and here it's said.
    fn keys_let_go(&self) {
        let keys = gpui_platform_windows::keys_let_go();
        if !keys.is_empty() { self.say(format!("keys that nobody held any more counted as down, put right: {}", keys.iter().map(|k| format!("{k:#x}")).collect::<Vec<_>>().join(", "))) }
    }
    fn say(&self, line: String) { crate::faults::note(&line) }

    /// Says that it's ready, with its key, for 3 s: the player sees that it runs.
    fn greet(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.greeting || !platform::now().focused || self.open.is_some() { return }
        self.greeting = false;
        if self.settings.borrow().value["showAttachNotification"] == false { return }
        self.show(Shown::Ready, vec![], Instant::now(), Duration::ZERO, window, cx);
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(Duration::from_secs(3)).await;
            let _ = this.update(cx, |this, cx| if matches!(&this.open, Some(Open { shown: Shown::Ready, .. })) { this.close(cx) });
        }).detach();
        cx.notify();
    }
    /// Escape: a menu in the loot filter first, then what is open.
    fn escape(&mut self, cx: &mut Context<Self>) {
        if self.play.icons.update(cx, |p, cx| p.escape(cx)) { return }
        if self.dock.read(cx).has_popup() { return self.dock.update(cx, |d, cx| d.close_popup(cx)) }
        if let Some(w) = self.loot_up.as_ref().filter(|_| self.loot_seen(cx)) && w.editor.clone().update(cx, |e, cx| e.back_out(cx)) { return }
        if let Some(Open { shown: Shown::Rule { card, .. }, .. }) = &self.open && card.clone().update(cx, |c, cx| c.back_out(cx)) { return }
        if self.shut_side_menu(cx) { return }
        // A pinned one stays: the game gets the keyboard back, as with the overlay's own key.
        self.leave(cx);
    }

    fn close(&mut self, cx: &mut Context<Self>) {
        let Some(was) = self.open.take() else { return };
        self.past = None;
        if let Some(Checked { view: View::Check(p), .. }) = &self.last { p.update(cx, |p, cx| p.past_open(false, cx)) }
        self.show_trade(false, cx);
        if let Shown::Card { card, .. } = &was.shown { let span = card.read(cx).span(); self.keep_span(span) }
        if let Shown::Rule { card, .. } = &was.shown { card.update(cx, |c, _| c.put_away()) }
        (self.used, self.drag) = (false, None);
        if let Shown::Window(Checked { view: View::Check(p), .. }) = &was.shown && p.read(cx).tour_seen() { self.tour_over() }
        let felt = std::mem::take(&mut self.leaves) | self.pinned;
        self.rest.mouse(false);
        if std::mem::take(&mut self.pinned) {
            if let Shown::Window(Checked { view, .. }) = &was.shown { view.set_pinned(false, cx) }
        }
        if felt { self.feel() }
        platform::send(Cmd::StopTrack);
        self.fades_out(if matches!(was.shown, Shown::Ready) { moves::READY_GOES } else { moves::SHUTS }, cx);
        // The dock stays while the overlay has the keyboard.
        self.on_screen();
        self.rest_soon(cx);
        cx.notify();
    }
    /// What was open is shut: unless something opens again, the memory it needed goes back.
    fn rest_soon(&mut self, cx: &mut Context<Self>) {
        self.windows_used.set(false);
        self.rest_after(UNUSED, cx)
    }
    fn rest_after(&mut self, wait: Duration, cx: &mut Context<Self>) {
        self.unused = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(wait).await;
            // It can take a third of a second, in which no thread of ours gets on: never between two keys of the player's.
            while let Some(left) = CALM.checked_sub(platform::since_key()).filter(|t| !t.is_zero()) { cx.background_executor().timer(left).await }
            let _ = this.update(cx, |this, cx| this.give_back(cx));
        }));
    }
    /// Closed by the player: the game gets the keyboard back.
    fn shut_side_menu(&mut self, cx: &mut Context<Self>) -> bool {
        let side = match self.open.as_ref().filter(|_| self.by_itself(cx).is_none()).map(|o| &o.shown) { Some(Shown::Window(c)) => c.side.clone(), Some(Shown::Card { side, .. }) => Some(side.clone()), _ => None };
        side.is_some_and(|s| s.update(cx, |s, cx| s.shut_menu(cx)))
    }
    #[track_caller]
    fn shut(&mut self, cx: &mut Context<Self>) {
        self.say_who("shut");
        self.web.update(cx, |w, _| w.close_trade());
        // Already on its way back: the dock doesn't flash up in between.
        self.shut_search(cx);
        if self.active { self.layers.turned(false, Instant::now()) }
        self.active = false;
        self.kept_opened(false, cx);
        self.filter_told_open(cx);
        self.playing(cx);
        // Before anything hides the window: one that goes while it is in front leaves that to the next by itself, and the
        // game had the keyboard before the input thread took the check's key from it (a D right after Escape, Ctrl held).
        // Opened over another program, from the menu by the clock, that one comes back instead: see `back_to_theirs`.
        platform::send(Cmd::StopTrack);
        platform::send(Cmd::FocusGame);
        if self.open.is_some() { self.close(cx) } else {
            self.fades_out(moves::SHUTS, cx);
            self.on_screen();
            // The tools' page says so of its own windows (`ToolsEvent::Quiet`), and of nobody else's.
            if self.windows_used.get() { self.rest_soon(cx) }
        }
        cx.notify();
    }
}

/// Where the prices beside the trade site's come from.
pub fn sources(market: &Market, changed: impl Fn() + Send + Sync + 'static) -> Sources {
    let weights = include_str!("../../../../../renderer/src/web/woke/stacked-decks/pl-weights.json");
    Sources {
        history: History::new(&market.client, &paths::kept()),
        unid: Arc::new(UnidPrices::new(&market.client, paths::kept(), changed)),
        chances: CardChances::read(weights).ok().map(Arc::new), league_start: None, leagues: Arc::new([]),
    }
}

fn ms(d: Duration) -> f64 { d.as_secs_f64() * 1000. }

pub(crate) fn settings_game(game: Game) -> woke_settings::Game { if game == Game::Poe2 { woke_settings::Game::Poe2 } else { woke_settings::Game::Poe1 } }

#[cfg(test)]
mod tests {
    #[test]
    fn area_lines() {
        let one = r#"2026/12/20 17:00:00 1 abc [DEBUG Client 1] Generating level 83 area "MapWorldsStrand" with seed 7"#;
        assert_eq!(super::area_of(one), Some(("MapWorldsStrand", 83)));
        assert_eq!(super::area_of("] : You have entered Strand."), None);
    }

}
