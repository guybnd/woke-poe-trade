//! The window over the game, and what a hotkey press does.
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
    fn heard(&mut self, e: Event, window: &mut Window, cx: &mut Context<Self>) {
        self.rig_heard(&e);
        match e {
            Event::GameFound { title } => {
                self.say(format!("game: {title}"));
                self.found = true;
                self.game_run(true, cx);
                self.load(self.game_of(&title), window, cx);
            }
            Event::GameRect { rect, scale } => { self.tools.update(cx, |t, _| t.placed(rect)); self.rect = rect; self.scale = scale; cx.notify() }
            Event::GameGone => { woke_ui::places::away(true); self.search_away(cx); self.game_run(false, cx); (self.found, self.active, self.in_game, self.greeting) = (false, false, false, false); self.filter_told_open(cx); self.see_tools(window.viewport_size(), cx); crate::features::overlay_is(false); self.see_played(); self.see_tray(); self.web.update(cx, |w, _| w.game_gone()); self.tools.update(cx, |t, cx| t.leave(cx)); self.close(cx); (self.last, self.carded) = (None, None); self.books = None; self.windows.update(cx, |w, cx| w.use_data(None, cx)); self.newer = None; self.loads += 1; self.forget_filter(cx); self.marks_clear(cx);
                // Prices go on, as today, and into the saved loot filter: what its open window was still waiting for, too.
                self.loot_prices(cx);
                self.price_dock(cx);
                self.marks_know(cx);
            }
            Event::Focus { game, overlay } => {
                if overlay { self.host.tabs().overlay_used(); self.want_prices() }
                // Gone from the overlay, the search goes with it; on its way there it stays.
                if !overlay && self.active { self.shut_search(cx) }
                if overlay != self.active { self.layers.turned(overlay, Instant::now()) }
                (self.active, self.in_game) = (overlay, game);
                woke_ui::places::away(!game && !overlay);
                self.keys_let_go();
                crate::features::overlay_is(overlay);
                self.host.features.told(woke_feature::topics::OVERLAY, &overlay.into());
                // Once it's drawn, and once more when the icons that only an open overlay has have moved the rest.
                if overlay { platform::knows_open() }
                self.mouse_again = overlay.then(|| cx.spawn(async move |this, cx| {
                    let mut was = None;
                    for wait in [40, 260] {
                        cx.background_executor().timer(Duration::from_millis(wait)).await;
                        let Ok(now) = this.update(cx, |this, cx| this.play.icons.read(cx).names()) else { return };
                        platform::mouse_again(was.as_ref().is_some_and(|was| *was != now));
                        was = Some(now);
                    }
                }));
                self.kept_opened(overlay, cx);
                self.filter_told_open(cx);
                crate::performance::in_game(game);
                self.marks_front(game || overlay, overlay, cx);
                self.tools.update(cx, |t, _| t.near(game || overlay));
                if self.lost.front(game || overlay, Instant::now()) { self.lost_note(cx) }
                if !overlay { self.shut_with_overlay(cx); self.drop_window(cx); self.dock.update(cx, |d, cx| d.rest(cx)) }
                // Nothing on it was clicked yet: Escape and the overlay's key work all the same.
                if overlay && self.search.up { self.search_focus(window, cx) } else if overlay && window.focused(cx).is_none() { window.focus(&self.keys, cx) }
                // A box on a pinned check lets go: only a click there asks for the keyboard again.
                if game && self.pinned { window.focus(&self.keys, cx) }
                // The mouse left the window while the overlay was on its way: nothing else would give the keyboard back.
                self.lent = std::mem::take(&mut self.boxed) && overlay || self.lent && overlay;
                if self.lent && self.pinned && !self.hovered { platform::send(Cmd::FocusGame) }
                // Opened by hand, one just unpinned stays as any other check does.
                if overlay && std::mem::take(&mut self.leaves) { self.feel() }
                // PoB may have saved it since.
                if overlay { crate::updates::used(); self.loot_build(true, cx) }
                if overlay { self.used = true } else if game && std::mem::take(&mut self.used) && !self.pinned { self.close(cx) }
                // Off to another program, a check goes too, unless it's pinned or has the trade site
                // beside it. The one that only readies the pictures isn't on screen.
                else if !game && !overlay && !self.pinned && !self.web.read(cx).has_trade() && matches!(&self.open, Some(Open { shown: Shown::Window(_) | Shown::Card { .. } | Shown::Rule { .. }, fade: Some(_), .. })) { self.close(cx) }
                // Only the dock was up: with the game in front there's nothing to show.
                self.playing(cx);
                if game { self.on_screen() }
                if game { self.greet(window, cx) }
                if game { self.show_trade(false, cx) } else if overlay && self.open.is_some() { self.show_trade(self.trade_seen(cx), cx) }
                self.see_tools(window.viewport_size(), cx);
                cx.notify();
            }
            // It came while this thread was stuck: `NotOpened` tells the player, and the game goes on.
            Event::ItemText { target, came, .. } | Event::Trigger { target, came, .. } | Event::ItemFailed { target, came, .. } if !platform::wanted(came) => {
                self.say(format!("the key for {target} came too late, so it does nothing"));
                if came.opening.is_none() { self.was_stuck(cx) }
            }
            Event::Busy(ms) => std::thread::sleep(Duration::from_millis(ms as u64)),
            Event::LetGo(n) => {
                if !self.active { self.shut_search(cx) }
                platform::heard_let_go(n)
            }
            Event::NotOpened { late } => {
                // What was made ready for it goes too, unless it's open as it was.
                if !self.active && !self.pinned && self.open.is_some() { self.close(cx) }
                if !self.active { self.shut_search(cx) }
                self.boxed = false;
                if late { self.was_stuck(cx) }
            }
            Event::ItemText { target, focus_overlay, text, at, pressed, .. } => {
                self.rig_hangs();
                // As in today's app, the page used last gets it: you check an item in a tab beside the game.
                if self.host.tabs().takes(|| game_actions::item_for_tab(&target, &text, at, focus_overlay, pressed)) { return }
                let corner = (self.rect.x, self.rect.y);
                self.item_copied(&target, &text, (at.0 - corner.0, at.1 - corner.1));
                let copy = |text: &str| game_actions::item(&target, text, at, corner, focus_overlay, pressed);
                match target.as_str() {
                    keys::PRICE_CHECK => { self.check(&text, at, focus_overlay, pressed, window, cx); game_actions::hand(copy(&text)); }
                    keys::FILTER_RULE => { game_actions::hand(copy(&text)); self.open_rule(text, at, pressed, window, cx) }
                    t if woke_item_info::press::is_ours(t) => {
                        game_actions::hand(copy(&text));
                        let opens = self.item_info(t, &text, (at.0 - corner.0, at.1 - corner.1), cx);
                        // The overlay came up for a window that isn't coming.
                        if focus_overlay { if !opens { self.leave(cx) } else if !self.pinned { self.close(cx) } }
                    }
                    // A price check in the way closes: the tools don't show under one.
                    t if game_actions::drawn_here(t) => { game_actions::hand(copy(&text)); if focus_overlay && !self.pinned { self.close(cx) } }
                    _ => if !game_actions::hand(copy(&text)) { self.other(&target, cx) } else if focus_overlay && !self.pinned { self.close(cx) },
                }
            }
            Event::ItemFailed { target, at, .. } if self.host.tabs().takes(|| game_actions::no_item_for_tab(&target, at)) => {}
            Event::ItemFailed { target, held, .. } => {
                self.say(format!("no item text for {target}"));
                match missed::missed(&target, self.last_seen(), self.open.is_some(), held) {
                    Missed::Note(words) => { self.say_note(words); self.note(words, cx) }
                    Missed::Last => self.reopen(window, cx),
                    Missed::Nothing => {}
                }
            }
            Event::Trigger { target, focus_overlay, .. } => self.key_used(&target, focus_overlay, window, cx),
            Event::HideExclusive => if !self.pinned { self.close(cx) },
            Event::InZone(on) => self.hover(on, cx),
            // The dock's, once it asks for them (platform::set_hit_areas).
            Event::MouseOver(ids) => { self.carried_over(&ids, cx); self.play.icons.update(cx, |p, cx| p.mouse_over(&ids, cx)) }
            // A card of the dock may show prices.
            Event::Pressed { id, right } => { self.want_prices(); self.play.icons.update(cx, |p, cx| p.pressed(id, right, cx)) }
            Event::SiteKey => self.leave(cx),
            Event::KeyboardLost => self.play.icons.update(cx, |p, cx| p.keyboard_lost(cx)),
            // A tooltip left over the game takes the mouse while it's held. With the overlay open it hears the key itself.
            Event::Alt(on) => self.kept_alt(on, cx),
            Event::Peek(on) => { self.peek = on; cx.notify() }
            // For whoever asked with `platform::type_line`: Lost says it for everyone.
            Event::Line { number, sent: Ok(()) } => if self.host.chats.take(number) { self.host.features.sent(number, Ok(())) },
            Event::Line { .. } => {}
            Event::Lost(l) => self.line_lost(l, cx),
            Event::Log(line, at) => {
                let ago = at.elapsed();
                self.say(if ago >= platform::SLOW { format!("{line} (said {} ms ago)", ago.as_millis()) } else { line }); if self.notices.keys { cx.notify() } }
            Event::Key(line) => {
                crate::faults::log().key(&format!("info [app] {line}"));
                if self.log { println!("{line}") }
                if self.notices.keys { cx.notify() }
            }
            Event::KeyElsewhere(line) => { crate::faults::log().show(&line); if self.notices.keys { cx.notify() } }
            Event::HotkeysFailed(keys) => {
                self.host.setup.hotkeys_failed(keys.clone());
                self.keys_failed(keys, cx);
            }
        }
        self.playing(cx);
    }
    /// A tool's key, or the search's row for one.
    fn key_used(&mut self, target: &str, focus_overlay: bool, window: &mut Window, cx: &mut Context<Self>) {
        woke_mechanics::ui::key_used(target);
        match target {
            keys::HIDE_ALL => self.hide_all(!self.hidden, cx),
            keys::PRICE_PIN => self.pin_pressed(window, cx),
            keys::SEARCH => self.toggle_search(window, cx),
            keys::BOOKMARKS => self.saved_pages(cx),
            keys::TREE => if let Some(h) = self.host.features.get::<woke_on_tree::feature::OnTree>() { h.act(woke_on_tree::feature::Do::Press) },
            t if t.strip_prefix("woke-loot-filter:").is_some_and(|id| id.parse::<i64>().is_ok()) => self.open_loot_at(None, window, cx),
            t if t.starts_with("woke-loot-filter:") => self.filter_key(t.rsplit(':').next().unwrap_or_default(), window, cx),
            t => match keys::window_key(t, focus_overlay).filter(|(kind, _)| READY.contains(kind)) {
                Some((kind, id)) if opens(kind) == Opens::Native => self.toggle_own(id, kind, window, cx),
                Some((_, id)) => self.toggle_tool(id, cx),
                None if self.marks_key(t, cx) || self.host.features.key(t) => {}
                None => if !game_actions::hand(game_actions::action(target, focus_overlay || self.active)) { self.other(target, cx) },
            },
        }
    }
    /// Once for all keys of one hang: they are all heard in one go.
    fn was_stuck(&mut self, cx: &mut Context<Self>) {
        if self.stuck.replace(Instant::now()).is_none_or(|t| t.elapsed() > Duration::from_secs(2)) { self.note("Woke was stuck for a moment, so that key did nothing. Press it again.", cx) }
    }
    /// The page tells the player of the lines it named, and the note of all others: never both.
    fn line_lost(&mut self, l: Lost, cx: &mut Context<Self>) {
        // Features say it of their own lines themselves.
        let theirs = l.asks.iter().filter(|w| matches!(w, Who::App(Some(n)) if {
            let theirs = self.host.chats.take(*n);
            if theirs { self.host.features.sent(*n, Err(match l.why() { Why::Away => woke_feature::Unsent::Away, Why::Busy => woke_feature::Unsent::Busy, Why::Held => woke_feature::Unsent::Held })) }
            theirs
        })).count();
        if theirs == l.asks.len() { return }
        // The native filter's own reload goes back to waiting, unless another filter was picked meanwhile.
        if l.asks.iter().any(|w| matches!(w, Who::App(_))) && let Some(f) = &self.filter {
            f.update(cx, |f, cx| if l.what.text() == loot::reload_line(&f.file()) { f.reload_dropped(cx) });
        }
        if let Some(Checked { view: View::Check(p), .. }) = &self.last { p.update(cx, |p, cx| p.line_lost(l.what.text(), cx)) }
        match lost_lines::who_tells(&l.asks, self.tools.read(cx).hears()) {
            Tell::Page(ids) => for id in ids { game_actions::hand(game_actions::chat_dropped(&l, &id)); },
            Tell::Note => if self.lost.lose(matches!(l.what, What::Stash(_)), l.what.text(), l.why(), Instant::now()) { self.lost_note(cx) },
        }
    }
    fn lost_note(&mut self, cx: &mut Context<Self>) {
        let Some(n) = self.lost.note().map(str::to_owned) else { return };
        self.say_note(&n);
        self.note_at(n, lost_lines::SHOWN, woke_dock::play::notes::Place::Foot, None, cx);
    }
    /// A key of a tool that has no native window yet.
    fn other(&mut self, target: &str, cx: &mut Context<Self>) {
        self.say(format!("no native window yet: {target}"));
        self.note("This tool isn't in the native app yet.", cx);
    }
    /// A window with a title of the player's own is the game picked in Settings.
    fn game_of(&self, title: &str) -> Game {
        let prefs = self.host.setup.prefs();
        let two = match (woke_setup::game::of_title(title), prefs.game) {
            _ if self.titled => title.contains('2'),
            (Some(g), _) | (None, woke_setup::game::Choice::Fixed(g)) => g == woke_setup::Game::Poe2,
            _ => prefs.last_game == Some(woke_setup::Game::Poe2),
        };
        if two { Game::Poe2 } else { Game::Poe1 }
    }
    /// What the app's own switches decide.
    fn apply_prefs(&self, cx: &mut Context<Self>) {
        let (prefs, s) = (self.host.setup.prefs(), self.settings.borrow());
        let price = s.widget("price-check");
        let now = crate::web::Settings { builtin_browser: price["builtinBrowser"] == true, circle: price["showCursor"] != false, stash_reader: prefs.stash_reader };
        self.web.update(cx, |w, _| w.settings = now);
        if !self.titled { platform::send(Cmd::Titles(woke_setup::game::titles(&self.own_title, prefs.game, prefs.last_game))) }
    }
    /// What the Price check page says, for the next checks and the trade client.
    fn apply_choices(&self, cx: &mut Context<Self>) {
        let c = Choices::read(&self.settings.borrow().value, self.game == Game::Poe2);
        if let Some((m, _)) = &self.market { m.client.set_options(ClientOptions { api_latency_seconds: c.latency, account_name: c.account.clone(), ..m.client.options() }) }
        if let Some(b) = &self.books { b.kit.set_player(c); b.kit.choices.know(Ticks::read(&self.settings.borrow().value)); b.kit.set_unit(woke_choices::unit(&self.settings.borrow().value, self.game == Game::Poe2)) }
        self.know_maps(cx);
        self.lend(cx);
        self.marks_know(cx);
    }
    /// Map mods' settings, for its strips, and which tools have a part in the check.
    fn know_maps(&self, cx: &mut Context<Self>) {
        let Some(b) = &self.books else { return };
        let tell = self.host.teller();
        b.kit.maps.on_change(move |was, now| { let _ = tell.unbounded_send(Word::MapMods(Box::new((was, now)))); });
        let (on, kept, off) = {
            let s = self.settings.borrow();
            (s.module_on("map-mods"), shared::read(s.widget(shared::KIND)), woke_panel::TOOLS.into_iter().filter(|t| !s.module_on(t)).collect())
        };
        // Ratings an older version kept beside the settings: once, and only where these have none.
        if on && !self.trial && let Some(old) = b.kit.maps.old() {
            let was = kept.clone().unwrap_or_default();
            let now = shared::bring(&was, &old, self.game == Game::Poe2);
            if now != was { let _ = self.host.teller().unbounded_send(Word::MapMods(Box::new((was, now)))); }
            b.kit.maps.brought();
        }
        let redraw = woke_panel::set_off(off);
        if let Some(Shown::Window(Checked { view: View::Check(p), .. })) = self.open.as_ref().map(|o| &o.shown) {
            p.clone().update(cx, |p, cx| { p.know_maps(on, kept.clone(), cx); if redraw { cx.notify() } });
        }
        b.kit.maps.know(on, kept);
    }
    /// A rating or the like from the price check: into the one set the Map mods page has too.
    fn keep_maps(&mut self, was: &MapMods, now: &MapMods, cx: &mut Context<Self>) {
        let kept = crate::map_mods::keep(&mut self.settings.borrow_mut(), was, now);
        if matches!(kept, Kept::No) { return }
        self.save_settings();
        // New: its hotkeys go on.
        if matches!(kept, Kept::SetUp) { self.apply_settings(cx) } else { self.know_maps(cx) }
        self.tools.read(cx).told();
    }
    /// Always or Never from a mod's menu. Settings and today's pages have the same ones.
    fn keep_tick(&mut self, row: &woke_price::StatFilter, choice: Option<bool>, cx: &mut Context<Self>) {
        {
            let value = &mut self.settings.borrow_mut().value;
            Ticks::read(value).set(value, row, choice);
        }
        self.save_settings();
        self.tools.read(cx).told();
    }
    /// The hotkeys and what else the game side needs, from the settings as they are now.
    fn apply_settings(&mut self, cx: &mut Context<Self>) {
        let filled = self.fill_entries(cx);
        if self.keep_tips() || filled { self.save_settings() }
        if filled { self.tools.read(cx).told() }
        self.apply_prefs(cx);
        self.follow_unit(cx);
        self.apply_choices(cx);
        self.loot_settings(cx);
        self.follow_league(cx);
        self.search_anew(cx);
        let s = self.settings.borrow();
        let on = |k: &str| s.value[k] == true;
        let moves = s.value["animations"] != false && platform::windows_moves();
        woke_panel::set_moving(moves);
        cx.set_reduce_motion(!moves);
        platform::send(Cmd::RestoreClipboard(on("restoreClipboard")));
        platform::send(Cmd::StashScroll(on("stashScroll")));
        platform::send(Cmd::Hotkeys(s.shortcuts()));
        let keys = on("logKeys");
        drop(s);
        self.tools.update(cx, |t, cx| t.needs(cx));
        self.see_features(cx);
        self.play.icons.update(cx, |p, cx| p.settings(cx));
        self.see_health(cx);
        self.see_tray();
        self.follow_windows(cx);
        // Another settings file of the game may have been picked.
        let host = self.host.clone();
        cx.background_spawn(async move { host.setup.read_game_config() }).detach();
        if std::mem::replace(&mut self.notices.keys, keys) != keys { platform::send(Cmd::LogKeys(keys)); self.on_screen(); cx.notify() }
    }
    /// What is played, from the one list of leagues there is. The league list of the game before
    /// says nothing about this one.
    fn now_played(&self) -> Played {
        let l = self.leagues.as_ref().filter(|l| l.poe2 == (self.game == Game::Poe2));
        // With nothing asked of the internet there is no list, and a check still needs a league.
        let none = if self.offline { "Standard" } else { "" };
        Played {
            game: settings_game(self.game), league: l.and_then(|l| l.selected()).unwrap_or(none).into(), priced: l.and_then(|l| l.popular()).map(Into::into),
            league_start: l.and_then(|l| l.started_at()).map(|t| t as i64), running: self.found,
        }
    }
    /// The features work for what is played now: the game, its league, and whether it runs.
    fn see_played(&mut self) {
        if self.hosted != Some(self.game) { return }
        self.played = self.now_played();
        self.host.features.played(self.played.clone());
        if let Some((m, _)) = self.market.as_ref().filter(|_| self.leagues.as_ref().is_some_and(|l| l.poe2 == self.played.poe2())) { self.host.features.prices(m.prices.book()) }
    }
    /// The settings, for the features. Not before the host has this game too:
    /// one that starts asks for its files at once.
    fn see_features(&self, cx: &mut Context<Self>) {
        if self.hosted != Some(self.game) { return }
        self.features_settings();
        if self.host.log_is_the_pages() { return }
        let host = self.host.clone();
        cx.background_spawn(async move { host.follow_log() }).detach();
    }
    fn features_settings(&self) { if self.hosted == Some(self.game) { let s = self.settings.borrow(); self.host.features.settings(&|kind| s.widget_on(kind)) } }
    fn see_tray(&self) {
        let s = self.settings.borrow();
        let text = |k: &str| s.value[k].as_str().unwrap_or("").to_string();
        crate::tray::set(crate::tray::Now { found: self.found, key: text("overlayKey"), icon: text("appIcon") });
    }
    /// Craft's key as the player set it, "" for none. None: Craft is off.
    fn craft_key(&self) -> Option<String> {
        let s = self.settings.borrow();
        let key = match &s.widget("woke-craft")["hotkey"] { serde_json::Value::Null if s.widget("woke-craft").is_null() => "Alt + C", k => k.as_str().unwrap_or("") };
        s.widget_on("woke-craft").then(|| key.into())
    }
    /// The price check's hammer.
    fn craft_help(&self) -> Option<SharedString> {
        self.craft_key().map(|key| if key.is_empty() { "Craft this item: try currency on it".into() } else { format!("Craft this item: try currency on it ({key} on an item in game)").into() })
    }
    /// The key that keeps a check under the mouse open.
    fn hold(&self) -> Hold { if self.settings.borrow().widget("price-check")["hotkeyHold"] == "Alt" { Hold::Alt } else { Hold::Ctrl } }
    fn pin_key(&self) -> Option<String> { self.settings.borrow().widget("price-check")["wokePinKey"].as_str().filter(|k| !k.is_empty()).map(Into::into) }
    fn docked(&mut self, e: &DockEvent, window: &mut Window, cx: &mut Context<Self>) {
        match e {
            DockEvent::Changed => {
                self.save_settings();
                self.apply_settings(cx);
                self.tools.read(cx).told();
            }
            DockEvent::Open { id, kind } => self.open_tool(Some(*id), kind, &serde_json::Value::Null, window, cx),
            DockEvent::Close { id, kind } if opens(kind) == Opens::Native => self.shut_from_dock(*id, cx),
            DockEvent::Close { id, kind } if READY.contains(&kind.as_str()) => self.tools.update(cx, |t, cx| t.set(*id, false, cx)),
            DockEvent::Close { kind, .. } => if kind == "woke-loot-filter" { self.shut_loot(cx) },
            DockEvent::Settings(kind) => self.open_settings(kind, cx),
            DockEvent::Search(text) => self.search_for(text, cx),
            DockEvent::Near(kind) => if kind == "woke-loot-filter" { self.filter_from_play("near", "", window, cx) },
            DockEvent::Peek { id, kind } => self.next_time(*id, kind, cx),
            DockEvent::Page(what) => self.dock_page(what, cx),
            DockEvent::Paste(text) => {
                let at = self.beside_dock(window, cx);
                self.check_asked(text.clone(), serde_json::Value::Null, at, window, cx);
            }
        }
        cx.notify();
    }
    /// The place of a check that no item on the screen is for.
    fn beside_dock(&self, window: &Window, cx: &App) -> (i32, i32) { (self.rect.x + if self.dock.read(cx).stands_right(window) { self.rect.w } else { 0 }, self.rect.y) }
    /// Every way to open a tool ends here: `id` is its window's, when it has one saved.
    /// `to`: where in it, for a window of ours.
    fn open_tool(&mut self, id: Option<i64>, kind: &str, to: &serde_json::Value, window: &mut Window, cx: &mut Context<Self>) {
        let id = id.or_else(|| self.settings.borrow().widget(kind)["wmId"].as_i64());
        match (opens(kind), id) {
            (Opens::Native, Some(id)) => return self.open_own(id, to, window, cx),
            (Opens::Search, _) => { if self.search.up { self.search_focus(window, cx) } else { self.open_search("", woke_search_box::By::Click, window, cx) } return }
            (Opens::Native, None) => { let id = self.new_own(kind, cx); return self.open_own(id, to, window, cx) }
            (Opens::Page, Some(id)) => return self.open_page_tool(id, cx),
            (Opens::Filter, _) => { self.open_loot_at(None, window, cx); return self.keys_here(cx) }
            _ => {}
        }
        // It has no window that could be open.
        if let Some(id) = id { self.settings.borrow_mut().set_open(id, false); self.save_settings() }
        if opens(kind) == Opens::Settings { self.open_settings(kind, cx) } else { self.other(kind, cx) }
    }
    /// The settings window, on the page of a tool that has no window of its own.
    fn open_settings(&mut self, kind: &str, cx: &mut Context<Self>) {
        let page = self.settings.borrow().book().modules.iter().find(|m| m.widgets.iter().any(|w| w == kind)).map(|m| m.id.clone());
        self.settings_page(page.as_deref(), cx);
    }
    fn settings_page(&mut self, page: Option<&str>, cx: &mut Context<Self>) { self.settings_at(serde_json::json!({ "page": page }), cx) }
    /// The settings window, at `{ "page" }`, `{ "page", "find" }` (a row on it) or `{ "widget" }` (the page of
    /// that tool). Once what is running now is done: the window can't be reached from here.
    fn settings_at(&mut self, at: serde_json::Value, cx: &mut Context<Self>) {
        let (Some(win), Some(id)) = (self.win, self.settings.borrow().widget("settings")["wmId"].as_i64()) else { return };
        let me = cx.weak_entity();
        cx.defer(move |cx| { let _ = win.update(cx, |_, w, cx| me.update(cx, |this, cx| this.open_own(id, &at, w, cx))); });
    }
    /// What a page asks of the overlay.
    fn asked(&mut self, said: &Said, window: &mut Window, cx: &mut Context<Self>) {
        if platform::page_asked(said) { return }
        match said {
            Said::OpenOverlay => platform::open_overlay_now(),
            Said::ShowMe { kind, spot, .. } if kind == "woke-loot-filter" => {
                self.open_loot_at(None, window, cx);
                if let Some(e) = &self.loot { e.update(cx, |e, cx| e.show_me(spot, cx)) }
            }
            Said::Search { text, typed: true } => self.search_letters(text, window, cx),
            Said::Search { text, .. } => self.open_search(text, woke_search_box::By::Click, window, cx),
            Said::FilterKey(what) => self.filter_key(what, window, cx),
            Said::ToolKey(target) => if !self.host.features.key(target) { self.other(target, cx) },
            Said::FilterTakes(items) => self.filter_takes(items.clone(), cx),
            Said::ShowMe { kind, id, tab, spot, saved } => self.open_tool(self.own_id(*id, kind), kind, &serde_json::json!({ "tab": tab, "spot": spot, "saved": saved }), window, cx),
            Said::Lookup { site, item, right } => self.page_of(site, item, *right, cx),
            Said::OpenNative { kind, id, to } => self.open_tool(self.own_id(*id, kind), kind, to, window, cx),
            Said::PriceCheck { clipboard, item, at, listing, .. } => {
                self.reprice = listing.clone().map(|id| (id, Instant::now()));
                let at = (self.rect.x + at[0] as i32, self.rect.y + at[1] as i32);
                self.check_asked(clipboard.clone(), item.clone(), at, window, cx);
            }
            Said::PickedFile => self.notices.left_open.pick(),
            Said::Look(all, heard) => self.host.page_looks(all, *heard),
            Said::Alert { title, body } => { self.say(format!("price alert: {title}: {body}")); crate::tray::say(title, body) }
            Said::Quit => self.end(false, cx),
            Said::Restart => self.end(true, cx),
            // Only which: it may hold what the player typed or copied.
            said => self.say(format!("not in the native app yet: {}", format!("{said:?}").split(|c: char| !c.is_alphanumeric()).next().unwrap_or_default())),
        }
    }
    /// The app ends, or starts again: only once its browsers are gone, so nobody swaps files under them. The pages' last changes are written first, 2.5 s at most.
    fn end(&mut self, again: bool, cx: &mut Context<Self>) {
        platform::send(Cmd::Show(false));
        let host = self.host.clone();
        let written = cx.background_spawn(async move { host.before_quit() });
        cx.spawn(async move |this, cx| {
            written.await;
            // The page's answer came through here.
            let shut = this.update(cx, |this, cx| {
                this.save_settings();
                // However long a slow disk takes. Only one that refuses is given up on.
                this.host.setup.store_flushed();
                if this.host.setup.last_try(Duration::from_secs(1)) == woke_setup::End::Lost {
                    crate::tray::say("Your last settings weren't saved", "The settings file couldn't be written. Look whether the disk is full.");
                }
                crate::tray::end();
                // Its window's end is no fault now, and nobody waits to hear of it.
                this.tools.update(cx, |t, cx| t.shut(cx));
                this.web.update(cx, |w, _| w.close_trade());
                // Most are gone within a second. One left behind would keep the login's folder.
                cx.background_spawn(async { woke_web::end_all(BROWSERS) })
            });
            let Ok(shut) = shut else { return };
            let ended = shut.await;
            if ended > 0 { crate::faults::note(&format!("{ended} browser processes had to be ended")) }
            let _ = this.update(cx, |_, cx| {
                if again { crate::again::start() }
                cx.quit();
            });
        }).detach();
    }
    /// News from the settings' keeper.
    fn told(&mut self, word: Word, cx: &mut Context<Self>) {
        match word {
            Word::Settings => {
                {
                    let mut s = self.settings.borrow_mut();
                    // The setup window doesn't know which windows are open here.
                    let open: Vec<i64> = s.widgets().iter().filter(|w| w["wmWants"] == "show").filter_map(|w| w["wmId"].as_i64()).collect();
                    // As they are now: another save may have followed the one this is about.
                    s.value = self.host.take_settings(&s.value);
                    let all: Vec<i64> = s.widgets().iter().filter_map(|w| w["wmId"].as_i64()).collect();
                    for id in all { s.set_open(id, open.contains(&id)) }
                }
                self.apply_settings(cx);
                // "Price check window size" is one of them.
                self.stand(cx);
                self.tools.read(cx).told();
                self.dock.update(cx, |_, cx| cx.notify());
            }
            Word::Restart => self.end(true, cx),
            Word::Quit => self.end(false, cx),
            Word::OpenSettings => { platform::send(Cmd::OpenFromMenu); self.open_settings("settings", cx) }
            // It reads files and starts a browser.
            Word::OpenSetup => { let host = self.host.clone(); cx.background_spawn(async move { host.setup.open_setup() }).detach() }
            Word::Page(said) => match said {
                Said::Quit => self.end(false, cx),
                Said::Restart => self.end(true, cx),
                said => { platform::page_asked(&said); }
            },
            Word::OpenTab => { let host = self.host.clone(); cx.background_spawn(async move { host.open_tab() }).detach() }
            Word::TabLink => { let host = self.host.clone(); cx.background_spawn(async move { host.copy_tab_link() }).detach() }
            Word::OpenFolder => {
                use woke_pages::desk::Desk as _;
                // The settings are in its apt-data, the log beside that.
                if let Err(e) = woke_pages::desk::Windows.open_folder(&paths::kept()) { self.say(e) }
            }
            Word::ResetKey => {
                self.settings.borrow_mut().value["overlayKey"] = crate::tray::FIRST_KEY.into();
                self.save_settings();
                self.apply_settings(cx);
                self.tools.read(cx).told();
                crate::tray::say("Overlay key reset", &format!("Press {} in game to open the overlay.", crate::tray::FIRST_KEY));
            }
            Word::TakeOver => { woke_setup::takeover::ask(&paths::kept()); self.end(true, cx) }
            Word::Tips => if self.keep_tips() { self.save_settings(); self.tools.read(cx).told() },
            Word::Look => self.looks_changed(cx),
            Word::SetupWindow => setup::open(&self.host, cx),
            Word::ShutSetup => setup::shut(cx),
            Word::Prefs => { self.apply_prefs(cx); self.before_game(cx) }
            Word::Reader(on) => if std::mem::replace(&mut self.settings.borrow_mut().reader, on) != on {
                self.look_for_character(cx);
                self.apply_settings(cx);
                self.dock.update(cx, |_, cx| cx.notify());
            }
            Word::Update(state) => {
                let (fetching, waits) = (woke_install::update::fetching(&state), woke_install::update::waiting(&state));
                // Further along is its icon's alone: nothing else draws again for each percent.
                let only_further = fetching.as_ref().is_some_and(|f| f.1.is_some());
                let update = fetching.map(|(version, part)| serde_json::json!({ "version": version, "part": part })).or(waits.map(|(version, _)| serde_json::json!({ "version": version, "ready": true })));
                self.play.icons.update(cx, |p, cx| p.tell("update", "state", &update.unwrap_or_default(), cx));
                if only_further { return }
                self.notices.update = woke_install::update::waiting(&state).map(|(version, when)| notices::Update { version, when });
                self.notices.there_is = woke_install::update::there_is(&state).map(|(there, then)| (there.into(), then.into()));
                self.stand(cx);
                cx.notify();
            }
            Word::LogOpened => self.read_back(cx),
            Word::Zones(lines) => { self.moved = true; self.zones(&lines, cx); self.play.icons.update(cx, |p, cx| p.log(&lines, cx)) }
            Word::Scan(said) => self.marks_heard(&said, cx),
            Word::Signed(is) => self.signed(is, cx),
            Word::Character(status) => self.loot_character(&status, cx),
            Word::MapMods(c) => self.keep_maps(&c.0, &c.1, cx),
            Word::Over(what) => self.marks_told(&what, cx),
            // `to` is for a window of ours: a page opens as it was.
            Word::Open(kind, id, to) => self.open_later(self.own_id(id, &kind), &kind, to, cx),
            Word::Show(kind) => self.show_later(&kind, cx),
            Word::Marks(target) => { self.marks_key(&target, cx); }
            Word::Note(text, stays) => self.note_at(text, stays, woke_dock::play::notes::Place::Foot, None, cx),
            Word::PricesAgain => if let Some((m, _)) = &self.market { m.prices.again() },
            Word::Log(line) => self.say(line),
        }
    }
    /// A tool's own key: over the game it opens, and shuts again.
    fn toggle_tool(&mut self, id: i64, cx: &mut Context<Self>) {
        let open = self.active && self.settings.borrow_mut().widget_by_id(id).is_some_and(|w| w["wmWants"] == "show") && self.windows_seen() && self.by_itself(cx).is_none();
        if open { self.tools.update(cx, |t, cx| t.set(id, false, cx)) } else { self.open_page_tool(id, cx) }
        if !open { platform::open_overlay_now() }
    }
    /// The other tools show beside the dock: not over a price check, unless that is pinned.
    fn see_tools(&self, screen: Size<Pixels>, cx: &mut Context<Self>) {
        let on = self.dock_up();
        let loot = self.loot_up.as_ref().filter(|_| self.loot_seen(cx)).map(|_| self.loot_standing(screen));
        let menu = self.loot_up.as_ref().filter(|_| self.loot_seen(cx)).and_then(|w| w.editor.read(cx).popup_at(cx));
        let seen = self.windows_seen();
        let play = self.stays_seen();
        let aside = self.put_aside();
        let own = self.windows.update(cx, |w, cx| { w.put_aside(aside, cx); w.see_or_play(seen, play, cx); if seen { w.cover(cx) } else { vec![] } });
        if !own.is_empty() { self.windows_used.set(true) }
        // The page's windows make way for the scan area's box, all of them: it's moved anywhere.
        let area = self.area_drawn(cx).map(|_| Bounds::new(Point::default(), screen));
        let front = loot.into_iter().chain(area).chain(menu).chain(own).chain(self.dock.read(cx).popup_at().filter(|_| !self.hidden));
        let real = |b: Bounds<Pixels>| [b.origin.x, b.origin.y, b.size.width, b.size.height].map(|v| (f32::from(v) * self.scale).round() as i32);
        let (front, over) = (front.map(real).collect(), self.steps_at(cx).into_iter().chain(self.play.icons.read(cx).front().iter().copied()).map(real).collect());
        // Out of sight nothing draws that would say so. Opened again they are where they get drawn, not before.
        if !seen { woke_window::site::place(&[], cx); self.sites_at.borrow_mut().clear() }
        let sites = if seen { self.sites_at.borrow().clone() } else { vec![] };
        self.tools.update(cx, |t, cx| { t.under(front); t.under_always(over); let any = !sites.is_empty(); t.own(sites, !on); t.show(on || any, cx) });
    }
    fn tool_said(&mut self, e: &ToolsEvent, window: &mut Window, cx: &mut Context<Self>) {
        match e {
            ToolsEvent::ToGame => self.leave(cx),
            // As in a site.
            ToolsEvent::Escape => if !self.window_back_out(window, cx) { self.escape(cx) },
            ToolsEvent::Changed => { self.see_typed(); self.save_settings(); self.apply_settings(cx); self.stand(cx); self.dock.update(cx, |_, cx| cx.notify()) }
            ToolsEvent::Saved => self.host.flushed(),
            ToolsEvent::Asked(said) => self.asked(said, window, cx),
            ToolsEvent::SitesReady => { self.page_is_up(cx); woke_window::site::ready(cx); cx.notify() }
            ToolsEvent::Site(id, heard) => self.site_said(*id, heard, window, cx),
            ToolsEvent::Link(url) => if woke_pages::desk::is_web(url) { woke_ui::open_link(url, cx) },
            ToolsEvent::Slow(name) => self.opening(name.as_deref(), cx),
            ToolsEvent::Dock(icons) => {
                if icons["kind"] == "notes" { return self.page_notes(icons, cx) }
                self.marks_told(icons, cx);
                // Not about the icons.
                if icons["kind"].is_string() { return self.playing(cx) }
                self.play.icons.update(cx, |p, cx| p.from_page(icons.clone(), cx));
            }
            ToolsEvent::Quiet => self.rest_after(Duration::ZERO, cx),
            ToolsEvent::Log(line) => self.say(line.clone()),
        }
        self.playing(cx);
    }
    fn save_settings(&self) {
        self.keep_prices();
        if self.trial { return }
        self.keep_order();
        let s = self.settings.borrow();
        // One that has the overlay to itself (Settings) doesn't open with the next start.
        // What of ours is alone (Item info, the map check) isn't opened by the settings at all.
        let alone = |w: &serde_json::Value| w["wmZorder"] == "exclusive" && w["wmWants"] == "show";
        if !s.widgets().iter().any(alone) {
            self.host.save(&s.value);
            drop(s);
            return self.features_settings()
        }
        let mut shut = s.value.clone();
        for w in shut["widgets"].as_array_mut().into_iter().flatten().filter(|w| alone(w)) { w["wmWants"] = "hide".into() }
        self.host.save(&shut);
        drop(s);
        self.features_settings();
    }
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

    fn load(&mut self, game: Game, window: &mut Window, cx: &mut Context<Self>) {
        let window = Window::window_handle(window);
        self.win = Some(window);
        if self.game != game {
            self.forget_filter(cx);
            self.marks_clear(cx);
            self.kept_clear(cx);
            // Nothing of the other game's is used for this one until its own data is in.
            self.search_away(cx);
            (self.last, self.carded, self.books, self.newer) = (None, None, None, None);
            // Its page is the other game's; a kept one starts again below.
            self.tools.update(cx, |t, cx| t.other_game(cx));
        }
        self.game = game;
        crate::performance::mark(if game == Game::Poe2 { "game poe2" } else { "game poe1" });
        self.settings.borrow_mut().game = settings_game(game);
        self.play.icons.update(cx, |p, cx| p.game(settings_game(game), cx));
        self.health_anew(cx);
        self.apply_settings(cx);
        self.connect(game == Game::Poe2, cx);
        self.read_back(cx);
        self.loads += 1;
        let load = self.loads;
        let books = cx.background_spawn(async move { let start = Instant::now(); (new_data::read(game), ms(start.elapsed())) });
        cx.spawn(async move |this, cx| {
            let (books, took) = books.await;
            // Its game closed meanwhile, or another one is loading.
            let late = move |this: &gpui::WeakEntity<Self>, cx: &mut gpui::AsyncApp| this.update(cx, |this, _| this.loads != load).unwrap_or(true);
            if late(&this, cx) {
                // The tools' page works on with no game. Another load starts it itself.
                let _ = this.update(cx, |this, cx| if !this.found { this.tools.update(cx, |t, cx| t.warm(cx)) });
                return
            }
            let warm = this.update(cx, |this, cx| match books {
                Ok(b) => { this.say(format!("data: read in {took:.1} ms")); crate::memory::step("item data"); this.use_books(b, cx); this.price_dock(cx); let warm = this.warm(game, cx); crate::memory::step("the first check made"); warm }
                Err(e) => { this.say(format!("data: {e}")); false }
            });
            if !warm.unwrap_or(false) {
                let _ = this.update(cx, |this, cx| this.saved_filter(cx));
                return
            }
            let _ = window.update(cx, |_, w, cx| w.draw(cx).clear(cx));
            crate::memory::step("the first check drawn");
            if late(&this, cx) { return }
            let _ = this.update(cx, |this, cx| {
                // A real check may have come first.
                if this.open.as_ref().is_some_and(|o| o.fade.is_none()) { this.open = None }
                this.say("ready".into());
                this.greeting = !this.titled;
                this.tools.update(cx, |t, cx| t.warm(cx));
                // What every tool's window is drawn with, read while nothing goes on, so the first one to open doesn't wait for it.
                cx.spawn(async move |this, cx| {
                    let mut wait = 10;
                    loop {
                        cx.background_executor().timer(Duration::from_secs(wait)).await;
                        if late(&this, cx) { return }
                        if !this.update(cx, |this, _| this.open.is_some() || this.active).unwrap_or(true) { break }
                        wait = 5;
                    }
                    let took = cx.background_spawn(async move { let start = Instant::now(); woke_ui::art::read_ahead(woke_ui::look::art(game == Game::Poe2)); ms(start.elapsed()) }).await;
                    let _ = this.update(cx, |this, _| this.say(format!("a window's pictures: read ahead in {took:.1} ms")));
                }).detach();
                cx.spawn(async move |this, cx| {
                    cx.background_executor().timer(Duration::from_secs(40)).await;
                    while let Some(left) = CALM.checked_sub(platform::since_key()).filter(|t| !t.is_zero()) { cx.background_executor().timer(left).await }
                    // What reading the item data and starting up left behind.
                    let _ = this.update(cx, |this, cx| this.give_back(cx));
                    cx.background_executor().timer(Duration::from_secs(20)).await;
                    let memory = cx.background_spawn(async { crate::memory::weigh_known() }).await;
                    let _ = this.update(cx, |this, _| this.say(format!("memory a minute after launch: {memory}")));
                }).detach();
                cx.notify();
                this.saved_filter(cx);
                this.look_for_data(cx);
                this.look_for_crash(cx);
                if let Some(b) = this.books.clone() {
                    let tiers = cx.background_spawn(async move { b.read_tiers() });
                    cx.spawn(async move |this, cx| if let Err(e) = tiers.await { let _ = this.update(cx, |this, _| this.say(format!("tiers: {e}"))); }).detach();
                }
            });
            let _ = window.update(cx, |_, w, cx| this.update(cx, |this, cx| this.greet(w, cx)));
        }).detach();
    }

    /// Someone looks at prices, or is about to: they are brought up to date, if it's time.
    fn want_prices(&self) { if let Some((m, _)) = &self.market { m.prices.want() } }
    /// Prices stay fresh with no window open, while a tool that follows them is on.
    fn keep_prices(&self) {
        let Some((market, _)) = &self.market else { return };
        let s = self.settings.borrow();
        // Today's widgets that ask for prices while they are hidden.
        let tools: &[&str] = if self.game == Game::Poe2 { &["woke-market-tracker", "woke-loot-filter", "woke-trade"] } else { &["woke-market-tracker", "woke-loot-filter", "woke-lab-gems", "woke-scarab-flip"] };
        market.prices.keep(tools.iter().any(|t| s.widget_on(t)));
    }
    fn drop_market(&mut self) {
        let Some((market, _)) = self.market.take() else { return };
        // Windows and running work may hold it a while longer.
        market.prices.stop();
        if let Some(last) = market.prices.last() { let game = usize::from(last.poe2); self.prices[game] = Some(last) }
    }

    fn host_game(&mut self, game: Game, client: Option<Client>, cx: &mut Context<Self>) {
        if self.found { self.host.play(game, client) } else { self.host.before_play(game, client) }
        self.hosted = Some(game);
        self.see_played();
        self.see_features(cx);
        if self.fill_entries(cx) { self.save_settings(); self.tools.read(cx).told(); self.apply_settings(cx) } else { self.follow_windows(cx) }
    }
    /// No game runs yet: the page and the prices start all the same, for the
    /// game today's app would pick, the one set in Settings or else the last
    /// played. Again when setup or Settings picks the other one.
    fn before_game(&mut self, cx: &mut Context<Self>) {
        let setup = &self.host.setup;
        if self.found || self.titled || !setup.prefs().wizard_shown { return }
        let game = if setup.start(&[]) == woke_setup::Game::Poe2 { Game::Poe2 } else { Game::Poe1 };
        if self.market.is_some() && self.game == game { return }
        self.say(format!("no game yet: the tools start for {}", if game == Game::Poe2 { "PoE 2" } else { "PoE 1" }));
        if self.game != game {
            self.forget_filter(cx);
            self.search_away(cx);
            self.tools.update(cx, |t, cx| t.other_game(cx));
        }
        self.game = game;
        self.settings.borrow_mut().game = settings_game(game);
        self.play.icons.update(cx, |p, cx| p.game(settings_game(game), cx));
        self.health_anew(cx);
        self.apply_settings(cx);
        self.connect(game == Game::Poe2, cx);
        self.tools.update(cx, |t, cx| t.before_game(cx));
    }

    /// The league list, then prices in the league a new player starts in.
    fn connect(&mut self, poe2: bool, cx: &mut Context<Self>) {
        self.drop_market();
        let game = self.game;
        if self.offline { return self.host_game(game, None, cx) }
        let (tell, mut heard) = mpsc::unbounded();
        let (told, clusters) = (tell.clone(), tell.clone());
        let market = match market(poe2, self.host.client(game), move || { let _ = tell.unbounded_send(()); }) { Ok(m) => m, Err(e) => { self.say(format!("trade: {e}")); return self.host_game(game, None, cx) } };
        let host = self.host.clone();
        let sources = sources(&market, move || { crate::boss_runs::looked_up(&host.features); let _ = told.unbounded_send(()); });
        crate::boss_runs::market_is(&market.client, &sources.unid, &market.prices);
        crate::scrying::market_is(&market.client, &self.host);
        self.web.update(cx, |w, _| w.connected(&market.client));
        self.host_game(game, Some(market.client.clone()), cx);
        self.clusters = Some(Clusters::new(&market.client, move || { let _ = clusters.unbounded_send(()); }));
        market.prices.go_on(self.prices[usize::from(poe2)].take());
        self.market = Some((market.clone(), sources));
        self.apply_choices(cx);
        self.keep_prices();
        cx.spawn(async move |this, cx| while heard.next().await.is_some() {
            while heard.try_recv().is_ok() {}
            let told = this.update(cx, |this: &mut Overlay, cx| {
                match this.open.as_ref().map(|o| &o.shown) {
                    Some(Shown::Window(Checked { view, side, .. })) => {
                        let side = side.clone();
                        view.clone().prices_changed(cx);
                        if let Some(s) = side { s.update(cx, |s, cx| s.refresh(cx)) }
                    }
                    Some(Shown::Card { card, side, .. }) => {
                        let side = side.clone();
                        card.clone().update(cx, |c, cx| c.prices_changed(cx));
                        side.update(cx, |s, cx| s.refresh(cx));
                    }
                    Some(Shown::Rule { .. } | Shown::Ready) | None => {}
                }
                this.loot_prices(cx);
                this.price_dock(cx);
                this.marks_know(cx);
                this.see_played();
                this.search_anew(cx);
            });
            if told.is_err() { break }
        }).detach();
        self.start_leagues(poe2, cx);
    }

    /// New prices for the filter: at once into its open window, else into the
    /// file it was last saved to, once they've settled.
    fn loot_prices(&mut self, cx: &mut Context<Self>) {
        let Some((market, sources)) = self.market.clone() else { return };
        if self.loot_off() { return }
        let clusters = self.clusters.clone();
        let (league, game, filter, root) = (self.played.league.to_string(), self.game, self.filter.clone(), self.root());
        let folder = self.loot_folder();
        let (build, data) = (self.build_in_use(), self.books.as_ref().map(|b| b.kit.data.clone()));
        let wait = if filter.is_some() { Duration::from_millis(500) } else { SETTLE };
        self.pricing = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(wait).await;
            let saved = filter.is_none();
            // One that is still being saved has the newest settings.
            while saved && this.update(cx, |this, cx| this.leaving.has(loot::game_of(game), cx)).unwrap_or(false) { cx.background_executor().timer(Duration::from_millis(200)).await }
            let made = cx.background_spawn(async move {
                let disk = loot::disk(game, Some(&folder));
                // Nothing saved: nothing to keep, and nothing read.
                if saved && !disk.dir.join("settings.json").exists() { return Ok(None) }
                let mut m = loot::market_of(&market.prices.book(), clusters.as_ref(), &league, sources.league_start);
                if !saved { return Ok(Some(m)) }
                // Without the build it was saved with, a filter isn't written.
                let data = data.or_else(|| build.as_ref().and_then(|_| new_data::read(game).ok()).map(|b| b.kit.data.clone()));
                m.build = match (build, data) { (None, _) => Some(None), (Some(b), Some(d)) => Some(woke_filter_ui::my_build::read(&b, &d, game == Game::Poe2).map(Arc::new)), _ => None };
                woke_filter_ui::keep_written(&root, &disk, loot::game_of(game), &m).map(|_| None)
            }).await;
            match (made, filter) {
                (Ok(Some(m)), Some(f)) => f.update(cx, |f, cx| f.set_market(m, cx)),
                (Err(e), _) => { let _ = this.update(cx, |this, _| this.say(format!("loot filter: {e}"))); }
                _ => {}
            }
        }));
    }
    fn forget_filter(&mut self, cx: &mut Context<Self>) {
        if self.loot_up.take().is_some() { self.loot_open(false) }
        // The dock hears of the next one.
        self.play.filter = None;
        // A save that isn't written yet still is.
        self.search_forget_loot();
        if let Some(f) = self.filter.take() { self.leaving.let_go(f, cx) }
        (self.loot, self.rule, self.judged, self.pricing) = (None, None, None, None);
        self.areas.clear();
    }
    pub(crate) fn disk(&self) -> Disk { loot::disk(self.game, Some(&self.loot_folder())) }
    /// The loot filter, read when something first asks for it.
    pub(crate) fn filter(&mut self, cx: &mut Context<Self>) -> Entity<Filter> {
        if let Some(f) = &self.filter { return f.clone() }
        if let Some(f) = self.leaving.take(loot::game_of(self.game), cx) {
            self.filter = Some(f.clone());
            self.watch_filter(&f, cx);
            self.loot_prices(cx);
            self.loot_opened(&f, cx);
            f.update(cx, |f, cx| for (id, level) in &self.areas { f.entered(id, *level, cx) });
            return f
        }
        let f = loot::filter(self.root(), self.disk(), self.game, self.books.as_ref().map(|b| b.kit.data.clone()), cx);
        if let Some(b) = &self.books { let unit = b.kit.unit(); f.update(cx, |f, cx| f.show_in(unit, cx)) }
        self.filter = Some(f.clone());
        self.watch_filter(&f, cx);
        self.loot_prices(cx);
        // With its window in sight they show in there, with their Undo.
        cx.subscribe(&f, |this, f, e: &FilterEvent, cx| {
            // One that only finishes its last save, for a game that closed.
            if this.filter.as_ref() != Some(&f) { return }
            let (words, back) = match e { FilterEvent::Toast(w) | FilterEvent::Steps(w) => (w, None), FilterEvent::Switched(w, b) => (w, Some(*b)), _ => return };
            if this.active && this.loot_seen(cx) && this.loot_up.as_ref().is_some_and(|w| w.small.is_none()) { return }
            this.say(words.to_string());
            if matches!(e, FilterEvent::Steps(_)) { return this.note_at(words.clone(), woke_filter_ui::STEPS_STAY, woke_dock::play::notes::Place::Foot, None, cx) }
            this.note_back(words.clone(), back, cx);
        }).detach();
        self.loot_opened(&f, cx);
        // Where you've been since the start.
        f.update(cx, |f, cx| for (id, level) in &self.areas { f.entered(id, *level, cx) });
        f
    }
    /// Started in the middle of an area: the log's end says which.
    fn read_back(&mut self, cx: &mut Context<Self>) {
        self.moved = false;
        let host = self.host.clone();
        let tail = cx.background_spawn(async move {
            let said: serde_json::Value = serde_json::from_str(&host.ask("game-log-tail", &serde_json::json!({}))?.ok()?).ok()?;
            Some(said["lines"].as_array()?.iter().filter_map(|l| l.as_str().map(String::from)).collect::<Vec<_>>())
        });
        cx.spawn(async move |this, cx| if let Some(lines) = tail.await {
            let _ = this.update(cx, |this, cx| if !this.moved { this.play.icons.update(cx, |p, cx| p.read_back(&lines, cx)) });
        }).detach();
    }
    /// A filter you saved is read at the start: its icon says when it needs you.
    fn saved_filter(&mut self, cx: &mut Context<Self>) {
        if !self.loot_off() && self.disk().dir.join("settings.json").exists() { self.filter(cx); }
    }
    /// Lines of the game's log that name an area: the filter follows your maps.
    fn zones(&mut self, lines: &[String], cx: &mut Context<Self>) {
        for (id, level) in lines.iter().filter_map(|l| area_of(l)) {
            // Your last three maps decide, and towns lie between them.
            if self.areas.len() == 12 { self.areas.remove(0); }
            self.areas.push((id.into(), level));
            match &self.filter {
                Some(f) => f.update(cx, |f, cx| f.entered(id, level, cx)),
                // It hears of this one as it opens.
                None => self.saved_filter(cx),
            }
        }
    }
    /// The item card's hotkey: what the filter does with the item under the mouse.
    fn open_rule(&mut self, text: String, at: (i32, i32), pressed: Instant, window: &mut Window, cx: &mut Context<Self>) {
        let copied = pressed.elapsed();
        self.close(cx);
        let parsed = self.books.as_ref().and_then(|b| woke_core::parse(&b.kit.data, &text).ok()).map(Arc::new);
        let filter = self.filter(cx);
        let card = self.rule.get_or_insert_with(|| loot::card(filter, cx)).clone();
        let right = at.0 > self.rect.x + self.rect.w / 2;
        card.update(cx, |c, cx| { c.right = right; c.show(text, parsed, cx) });
        window.focus(&card.focus_handle(cx), cx);
        let events = cx.subscribe_in(&card, window, |this: &mut Overlay, _, e: &CardEvent, w, cx| match e {
            CardEvent::Close => this.shut(cx),
            CardEvent::Open(to) => this.open_loot_at(to.clone(), w, cx),
        });
        self.show(Shown::Rule { card, right }, vec![events], pressed, copied, window, cx);
        platform::open_overlay_now();
        cx.notify();
    }
    /// Tips stay away from a fight.
    fn tips_here(&self, cx: &App) {
        use woke_dock::play::zone::Kind;
        let zone = self.play.icons.read(cx).core().world.zone.kind;
        woke_ui::tips::place(self.active, matches!(zone, None | Some(Kind::Town | Kind::Hideout)));
    }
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
    /// The item card's key pressed here, where no item is under the mouse: what to do instead.
    fn filter_hint(&self, pressed: &gpui::Keystroke, window: &Window, cx: &mut Context<Self>) {
        let Some(f) = self.filter.clone() else { return };
        // A box being typed in keeps its keys.
        let here = |h: gpui::FocusHandle| h.is_focused(window);
        let typing = window.context_stack().iter().any(|c| c.contains("Field"));
        let in_ = |h: gpui::FocusHandle| !typing && h.contains_focused(window, cx);
        let in_editor = self.loot_up.as_ref().is_some_and(|w| here(self.keys.clone()) || in_(w.editor.focus_handle(cx)));
        let on_card = matches!(&self.open, Some(Open { shown: Shown::Rule { card, .. }, .. }) if in_(card.focus_handle(cx)));
        if !in_editor && !on_card { return }
        f.update(cx, |f, cx| {
            let Some(k) = f.hotkey("sampleHotkey").filter(|k| hotkey::is(pressed, k)).map(str::to_owned) else { return };
            cx.emit(woke_filter_ui::FilterEvent::Toast(format!("Click into the game first, hover the item, then press {k}.").into()));
        });
    }
    /// The filter's keys that open nothing: stricter, looser, and load it again.
    fn filter_key(&mut self, what: &str, window: &mut Window, cx: &mut Context<Self>) {
        let by = match what {
            "stricter" => 1,
            "looser" => -1,
            _ if loot::in_game() => return self.reload_key(window, cx),
            _ => return self.note("The native app's loot filters aren't in the game's folder yet.", cx),
        };
        let filter = self.filter(cx);
        cx.spawn_in(window, async move |this, cx| {
            let tick = Duration::from_millis(50);
            // The first press reads the filter; one being saved goes first.
            for _ in 0..200 {
                if filter.update(cx, |f, _| f.ready() && !f.saving) { break }
                cx.background_executor().timer(tick).await;
            }
            let Some((words, back)) = filter.update(cx, |f, cx| (f.ready() && !f.saving).then(|| f.step(by, cx))) else { return };
            let _ = this.update(cx, |this, _| this.say(words.clone()));
            let undo = back.map(|(level, paused)| Back { level, paused });
            let said = words.clone();
            let _ = this.update(cx, |this, cx| this.note_back(words.into(), undo, cx));
            let Some(back) = back else { return };
            let Ok(mine) = this.update(cx, |this, _| { this.filter_step += 1; this.filter_step }) else { return };
            while filter.update(cx, |f, _| f.saving) { cx.background_executor().timer(tick).await }
            if this.update(cx, |this, _| this.filter_step != mine).unwrap_or(true) { return }
            let failed = filter.update(cx, |f, cx| f.error.is_some().then(|| f.step_back(back, cx)));
            if let Some(words) = failed { let _ = this.update(cx, |this, cx| this.note(words, cx)); return }
            // The step made a new file, or the game still can't see one: how to use it.
            let Some(hint) = filter.update(cx, |f, _| f.new_file_hint()) else { return };
            let dot = if said.ends_with('.') { "" } else { "." };
            let _ = this.update(cx, |this, cx| this.note_back(format!("{said}{dot} {hint}").into(), undo, cx));
        }).detach();
    }
    /// Lights the loot filter's icon on the dock, or puts it out.
    fn loot_open(&self, open: bool) {
        let mut s = self.settings.borrow_mut();
        if let Some(id) = s.widget("woke-loot-filter")["wmId"].as_i64() { s.set_open(id, open) }
    }
    /// How it lies among the others, by its entry in the settings: while that says it's open, and the tool is on.
    fn loot_lies(&self) -> Option<i64> {
        let s = self.settings.borrow();
        let w = s.widget("woke-loot-filter");
        (w["wmWants"] == "show" && s.widget_on("woke-loot-filter")).then(|| w["wmZorder"].as_i64().unwrap_or(0))
    }
    /// Its window was left open when the app last ended: it is there again as the overlay first comes, between the
    /// others as it lay (`Settings::lie_so`).
    pub(super) fn loot_back(&mut self, cx: &mut Context<Self>) {
        // With a tool picked while you played it waits for the next time.
        if self.layers.aside(Layer::Loot) { return }
        let Some(win) = self.win.filter(|_| std::mem::take(&mut self.loot_left) && self.loot_up.is_none()) else { return };
        // Switched off since, or shut: its icon counts it as shut too.
        if self.loot_lies().is_none() { return self.loot_open(false) }
        let me = cx.weak_entity();
        cx.defer(move |cx| { let _ = win.update(cx, |_, w, cx| me.update(cx, |this, cx| {
            let Some(z) = this.loot_lies().filter(|_| this.loot_up.is_none()) else { return };
            let over = this.layers.over_the_filter(|l| matches!(l, Layer::Tool(id) if this.settings.borrow_mut().widget_by_id(id).and_then(|w| w["wmZorder"].as_i64()).unwrap_or(0) > z));
            this.open_loot_at(None, w, cx);
            for l in &over { this.raise(*l, cx) }
            if !over.is_empty() && let Some(to) = this.front_focus(cx) { w.focus(&to, cx) }
        })); });
    }
    /// The loot filter's window: as it was left, or on a rule's own page.
    pub(crate) fn open_loot_at(&mut self, to: Option<(woke_filter_ui::altf::Rule, Option<woke_loot::rows::Row>)>, window: &mut Window, cx: &mut Context<Self>) {
        self.lent = false;
        // A pinned check stays beside it. One that isn't has the overlay to itself, so it goes, as today.
        if !self.pinned { self.close(cx) }
        let editor = match self.loot.clone() {
            Some(e) => e,
            None => {
                let filter = self.filter(cx);
                let e = loot::editor(filter, window, cx);
                // The help page's sample: the item card on a Chaos Orb.
                let this = cx.weak_entity();
                e.update(cx, |e, cx| e.show_samples(Rc::new(move |text, w, cx| { let _ = this.update(cx, |this, cx| { let at = (this.rect.x, this.rect.y); this.open_rule(text.to_string(), at, Instant::now(), w, cx) }); }), cx));
                self.loot = Some(e.clone());
                e
            }
        };
        self.loot_open(true);
        if let Some((rule, row)) = &to { editor.update(cx, |e, cx| e.go_to(rule, row.as_ref(), cx)) }
        window.focus(&editor.focus_handle(cx), cx);
        let _events = cx.subscribe(&editor, |this: &mut Overlay, _, e, cx| match e {
            EditorEvent::Close => this.shut_loot(cx),
            EditorEvent::Small => { let small = this.loot_up.as_ref().is_some_and(|w| w.small.is_none()); this.small_loot(small, cx) }
            EditorEvent::OwnSize => this.own_size_loot(cx),
            EditorEvent::Bar(e) => { let z = this.panel_zoom(); this.grab_loot(None, &MouseDownEvent { position: e.position * z, ..e.clone() }, cx) } // heard in its own pixels
        });
        // Already on screen: it doesn't fade in again.
        // Asked for on purpose: a title bar alone isn't what was asked for.
        self.small_loot(false, cx);
        self.loot_rest = None;
        let _showing = self.filter(cx).update(cx, |f, cx| f.show(cx));
        self.shut_alone(None, cx);
        self.layers.raise(Layer::Loot);
        self.loot_up = Some(LootWindow { editor, next_time: None, small: None, _showing, _events });
        self.loot_told(cx);
        platform::open_overlay_now();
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

    /// A menu or list open over the check goes before the check itself.
    fn check_back_out(&mut self, w: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(Open { shown: Shown::Window(c), .. }) = self.open.as_ref().filter(|_| !self.hidden && self.by_itself(cx).is_none() && !self.dock.read(cx).has_popup()) else { return false };
        c.view.back_out(w, cx)
    }

    /// Draws a sample item unseen, so the first real check is as quick as the next.
    fn warm(&mut self, game: Game, cx: &mut Context<Self>) -> bool {
        let Some(books) = self.books.clone().filter(|_| self.open.is_none()) else { return false };
        let text = if game == Game::Poe2 { include_str!("warm-poe2.txt") } else { include_str!("warm-poe1.txt") }.replace('\r', "");
        let Ok(check) = books.check(&text, &self.played.league) else { return false };
        let panel = cx.new(|cx| Panel::new(books.kit.clone(), check, self.played.league.to_string(), cx));
        let events = cx.subscribe(&panel, |_, _, _, _| ());
        self.open = Some(Open { shown: Shown::Window(Checked { view: View::Check(panel), side: None, right: false, at: (0, 0) }), fade: None, comes: None, _events: vec![events] });
        cx.notify();
        true
    }

    fn check(&mut self, text: &str, at: (i32, i32), focus: bool, pressed: Instant, window: &mut Window, cx: &mut Context<Self>) {
        let copied = pressed.elapsed();
        let Some(books) = self.books.clone() else { return };
        // The key again on the card's own item asks for live offers.
        let again = matches!(&self.open, Some(Open { shown: Shown::Card { text: t, since, .. }, .. }) if t == text && since.elapsed() < AGAIN);
        let made = books.check(text, &self.played.league);
        if let Err(e) = &made { self.say(format!("not priced: {e}")) }
        window.focus(&self.keys, cx);
        if !again && !self.pinned && let Ok(check) = &made && let Some(about) = self.instant(&books, check) {
            return self.open_card(about, text, at, focus, pressed, copied, window, cx);
        }
        self.text = text.into();
        self.open_window(made, at, focus, if again { Ask::Now } else { Ask::Itself }, pressed, copied, window, cx);
    }

    pub(crate) fn about(&self, books: &Books, item: &Arc<ParsedItem>) -> Option<About> {
        let (market, sources) = self.market.clone()?;
        Some(About {
            item: item.clone(), data: books.kit.data.clone(), market, league: self.played.league.to_string(), unit: books.kit.unit(), league_start: sources.league_start, chances: sources.chances, own: Default::default(),
        })
    }
    /// The list beside a check, and what its clicks do.
    fn side(&self, about: About, card: bool, window: &mut Window, cx: &mut Context<Self>) -> (Entity<Side>, Subscription) {
        let folds = self.folds.clone();
        let side = cx.new(|cx| Side::new(about, folds, card, cx));
        let events = self.hear_side(&side, window, cx);
        (side, events)
    }
    fn hear_side(&self, side: &Entity<Side>, window: &mut Window, cx: &mut Context<Self>) -> Subscription {
        cx.subscribe_in(side, window, |this: &mut Overlay, side, e: &SideEvent, w, cx| match e {
            SideEvent::Check(item) => this.check_related(item, w, cx),
            SideEvent::Keystone(id) => if let Some(Open { shown: Shown::Window(c), .. }) = &this.open {
                if let View::Check(p) = c.view.clone() { p.update(cx, |p, cx| p.pick_keystone(id, cx)) }
            },
            SideEvent::Open(url) => this.open_link(url, cx),
            SideEvent::Laid => { this.placed(w.viewport_size(), cx); cx.notify() }
            SideEvent::GoToRule => this.go_to_rule(w, cx),
            SideEvent::Unit(unit) => this.show_in(*unit, cx),
            SideEvent::Say(words, undo) => if let Some(Open { shown: Shown::Window(Checked { view: View::Check(p), .. }), .. }) = &this.open { p.clone().update(cx, |p, cx| p.say_with(words.clone(), undo.clone(), cx)) } else { side.update(cx, |s, cx| s.say(words.clone(), undo.clone(), cx)) },
        })
    }
    /// "Prices in", from the list: the window or the card, and the list with it.
    fn show_in(&mut self, unit: PriceUnit, cx: &mut Context<Self>) {
        self.wear_unit(unit, cx);
        self.keep_unit(unit, cx);
    }
    fn keep_unit(&mut self, unit: PriceUnit, cx: &mut Context<Self>) {
        self.marks_know(cx);
        if !woke_choices::keep_unit(&mut self.settings.borrow_mut().value, self.game == Game::Poe2, unit) { return }
        self.save_settings();
        self.tools.read(cx).told();
    }
    /// It was picked in Settings, or on a page.
    fn follow_unit(&mut self, cx: &mut Context<Self>) {
        let unit = woke_choices::unit(&self.settings.borrow().value, self.game == Game::Poe2);
        if self.books.as_ref().is_some_and(|b| b.kit.unit() != unit) { self.wear_unit(unit, cx) }
    }
    fn wear_unit(&mut self, unit: PriceUnit, cx: &mut Context<Self>) {
        if let Some(b) = &self.books { b.kit.set_unit(unit) }
        if let Some(f) = &self.filter { f.update(cx, |f, cx| f.show_in(unit, cx)) }
        match self.open.as_ref().map(|o| &o.shown) {
            Some(Shown::Window(Checked { view: View::Check(p), .. })) => p.clone().update(cx, |p, cx| p.pick_unit(unit, cx)),
            Some(Shown::Card { card, side, .. }) => {
                let (card, side) = (card.clone(), side.clone());
                card.update(cx, |c, cx| c.set_unit(unit, cx));
                side.update(cx, |s, cx| s.set_unit(unit, cx));
            }
            _ => {}
        }
    }
    /// A related item in the window, with a search, where the first was checked.
    fn check_related(&mut self, item: &ParsedItem, window: &mut Window, cx: &mut Context<Self>) {
        let at = match self.open.as_ref().map(|o| &o.shown) {
            Some(Shown::Window(c)) => c.at,
            Some(Shown::Card { mouse, card, .. }) => { let at = *mouse; let span = card.read(cx).span(); self.keep_span(span); at }
            Some(Shown::Rule { .. } | Shown::Ready) | None => return,
        };
        let Some(books) = self.books.clone() else { return };
        match books.check_item(item.clone(), &self.played.league) {
            Ok(check) => self.open_window(Ok(check), at, true, Ask::Wanted, Instant::now(), Duration::ZERO, window, cx),
            Err(e) => self.say(format!("not priced: {e}")),
        }
    }

    /// Whether poe.ninja's price beside the mouse is the whole answer.
    fn instant(&self, books: &Books, check: &Check) -> Option<About> {
        let about = self.about(books, &check.item)?;
        if !books.kit.player().ninja_card || is_retired(&check.item, &about.data, &self.played.league) { return None }
        if !InstantCard::answers(&about) { return None }
        // A card nobody prices yet still says what its set gives.
        let card = check.item.info.namespace == Namespace::DivinationCard && !about.market.prices.book().is_empty();
        (card || about.found().is_some()).then_some(about)
    }

    #[allow(clippy::too_many_arguments)]
    fn open_card(&mut self, about: About, text: &str, at: (i32, i32), focus: bool, pressed: Instant, copied: Duration, window: &mut Window, cx: &mut Context<Self>) {
        let span = self.span;
        let (side, side_events) = self.side(about.clone(), true, window, cx);
        self.judge(about.item.clone(), None, Some(&side), window, cx);
        let day = checks::saved_prices(&self.host);
        let card = cx.new(|cx| { let c = InstantCard::new(about, span, vec![]); c.load(cx); c.read_day(day, cx); c });
        let events = cx.subscribe_in(&card, window, |this: &mut Overlay, _, e: &NinjaEvent, w, cx| match e {
            NinjaEvent::Search => this.live(false, w, cx),
            NinjaEvent::Check(item) => {
                let Some(Open { shown: Shown::Card { mouse, .. }, .. }) = &this.open else { return };
                this.check_named(item, *mouse, w, cx);
            }
            NinjaEvent::ItemMenu { name, at, units } => if let Some(Open { shown: Shown::Card { side, .. }, .. }) = &this.open { side.clone().update(cx, |s, cx| s.menu_of(name, *at, *units, cx)) },
            NinjaEvent::UnitMenu(_) => {}
        });
        self.carded = Some((text.into(), at, focus));
        let shown = Shown::Card { card, mouse: at, size: Default::default(), side, side_size: Default::default(), tracked: None, text: text.into(), focus, since: Instant::now() };
        self.show(shown, vec![events, side_events], pressed, copied, window, cx);
        if focus { platform::open_overlay_now() }
        cx.notify();
    }

    fn keep_span(&mut self, span: Span) {
        if self.span != span { self.span = span; place::save(checks::SPAN, &span.word()) }
    }
    fn listen(&self, view: &View, cx: &mut Context<Self>) -> Subscription {
        view.listen(cx, |this: &mut Overlay, e, cx| match e {
            PanelEvent::Grab { edge, at } => this.grab(*edge, *at, cx),
            PanelEvent::Dock => this.dock(cx),
            PanelEvent::League(id) => this.pick_league(id, cx),
            PanelEvent::Leagues(act) => this.league_act(*act, cx),
            PanelEvent::TourOver => this.tour_over(),
            PanelEvent::Unit(unit) => {
                if let Some(f) = &this.filter { f.update(cx, |f, cx| f.show_in(*unit, cx)) }
                this.keep_unit(*unit, cx)
            }
            PanelEvent::Art(art) => this.keep_art(*art, cx),
            PanelEvent::Tick(row, choice) => this.keep_tick(row, *choice, cx),
            PanelEvent::Size(font) => this.size_check(*font, cx),
            PanelEvent::Close => this.shut(cx),
            PanelEvent::Craft { text, at } => this.craft(text, *at, cx),
            // `hear` has the window it needs.
            PanelEvent::Check(_) | PanelEvent::Uniques(_) | PanelEvent::MapMods => {}
            PanelEvent::Pin => this.set_pinned(!this.pinned, cx),
            PanelEvent::Browse(url) => this.open_link(url, cx),
            PanelEvent::SignIn => { this.signing_in = this.last.as_ref().and_then(|c| if let View::Check(p) = &c.view { Some(p.downgrade()) } else { None }); this.web.update(cx, |w, cx| w.sign_in(cx)); cx.notify() }
            PanelEvent::Chat { text } => platform::send_chat(text, None),
            PanelEvent::MenuMoved => this.menu_moved(cx),
        })
    }

    /// For the features: an item was copied, by the key of `target`. `at`: from the game's corner, on a `screen` of that size.
    fn item_copied(&self, target: &str, text: &str, at: (i32, i32)) {
        self.host.features.told(woke_feature::topics::ITEM, &serde_json::json!({ "target": target, "text": text, "position": { "x": at.0, "y": at.1 }, "screen": { "w": self.rect.w, "h": self.rect.h } }));
    }
    /// Craft on the checked item, as its own key's copy would open it. The tools don't show under a price check.
    fn craft(&mut self, text: &str, at: Point<Pixels>, cx: &mut Context<Self>) {
        let at = ((f32::from(at.x) * self.scale) as i32, (f32::from(at.y) * self.scale) as i32);
        self.item_copied("woke-craft-item", text, at);
        if !game_actions::hand(game_actions::item("woke-craft-item", text, at, (0, 0), true, Instant::now())) && !game_actions::drawn_here("woke-craft-item") { return self.say("no tools to open Craft in".into()) }
        if !self.pinned { self.close(cx) }
        platform::open_overlay_now();
    }

    /// From the card to the window, with a search.
    fn live(&mut self, by_key: bool, window: &mut Window, cx: &mut Context<Self>) {
        let Some(Open { shown: Shown::Card { text, mouse, focus, card, .. }, .. }) = &self.open else { return };
        let (text, at, focus) = (text.clone(), *mouse, *focus);
        let span = card.read(cx).span();
        self.keep_span(span);
        let Some(made) = self.books.clone().map(|b| b.check(&text, &self.played.league)) else { return };
        self.text = text;
        let now = Instant::now();
        // A click already gave the overlay the mouse; only a key needs the window tracked.
        self.open_window(made, at, focus || !by_key, Ask::Now, now, Duration::ZERO, window, cx);
    }

    /// From a card's reward to its own price check.
    fn check_named(&mut self, item: &Arc<BaseType>, at: (i32, i32), window: &mut Window, cx: &mut Context<Self>) {
        let item = item.clone();
        self.check_made(None, at, move |books, league| books.check_named(&item, league), window, cx);
    }
    /// For a tool's list, a menu or a paste: always the window, never the small card.
    fn check_asked(&mut self, text: String, item: serde_json::Value, at: (i32, i32), window: &mut Window, cx: &mut Context<Self>) {
        // A copy that can't be read has a window of its own, a name only a note.
        let shown = item.is_null().then(|| text.clone());
        self.check_made(shown, at, move |books, league| books.check_asked(&text, &item, league), window, cx);
    }
    fn check_made(&mut self, text: Option<String>, at: (i32, i32), make: impl FnOnce(&Books, &str) -> Result<Check, String> + Send + 'static, window: &mut Window, cx: &mut Context<Self>) {
        let Some(books) = self.books.clone() else { return };
        let (league, asked) = (self.played.league.to_string(), Instant::now());
        cx.spawn_in(window, async move |this, cx| {
            let made = cx.background_spawn(async move { make(&books, &league) }).await;
            let _ = this.update_in(cx, |this, w, cx| {
                if let Err(e) = &made { this.say(format!("not priced: {e}")); if text.is_none() { return this.note(e.clone(), cx) } }
                this.text = text.unwrap_or_default();
                w.focus(&this.keys, cx);
                this.open_window(made, at, true, Ask::Wanted, asked, Duration::ZERO, w, cx);
            });
        }).detach();
    }

    fn show(&mut self, shown: Shown, events: Vec<Subscription>, pressed: Instant, copied: Duration, window: &mut Window, cx: &mut Context<Self>) {
        self.count += 1;
        if !matches!(shown, Shown::Ready) { self.shut_alone(None, cx) }
        self.layers.raise(Layer::Check);
        let fade = fade_now();
        let comes = if matches!(shown, Shown::Rule { .. }) { Some(moves::opens()) } else if matches!(shown, Shown::Ready) { Some(moves::ready_comes()) } else { (!fade.is_zero()).then(|| gpui::Moving::new().fade(SEEN, 1., fade, |t| 1. - (1. - t).powi(5))) };
        self.open = Some(Open { shown, fade: Some(fade), comes, _events: events });
        // Without a fade nothing depends on how long one takes.
        if !fade_now().is_zero() { time_drawing(window) }
        let built = pressed.elapsed();
        // None without a key: a click made it.
        if !copied.is_zero() {
            crate::performance::took("Item hotkey → item text copied", copied);
            crate::performance::took("Item hotkey → price check ready to draw", built);
        }
        if self.log {
            println!("check: copied {:.1} ms, built {:.1} ms", ms(copied), ms(built));
            *MARKS.lock().unwrap_or_else(|e| e.into_inner()) = Some(vec![]);
            frames(8, pressed, window);
        }
        platform::send(Cmd::Show(true));
        if let Some(Open { shown: Shown::Window(_) | Shown::Card { .. } | Shown::Rule { .. }, .. }) = &self.open { crate::faults::note(&format!("shown {:.0} ms after the key", ms(built))) }
    }

    /// The loot filter's word on a window that shows: on a new check, and again on one that comes
    /// back, as another item may have been checked between.
    fn judge_checked(&mut self, checked: &Checked, window: &mut Window, cx: &mut Context<Self>) {
        if let View::Check(p) = &checked.view { let item = p.read(cx).item().clone(); self.judge(item, Some(p), checked.side.as_ref(), window, cx) }
    }

    /// One that was shut heard of no prices since: those of a league just picked come later.
    fn back_again(&mut self, checked: &Checked, window: &mut Window, cx: &mut Context<Self>) {
        match &checked.view { View::Check(p) => p.update(cx, |p, cx| p.back_again(cx)), odd => odd.prices_changed(cx) }
        if let Some(s) = &checked.side { s.update(cx, |s, cx| s.refresh(cx)) }
        self.judge_checked(checked, window, cx);
    }

    #[allow(clippy::too_many_arguments)]
    fn open_window(&mut self, mut made: Result<Check, String>, at: (i32, i32), focus: bool, live: Ask, pressed: Instant, copied: Duration, window: &mut Window, cx: &mut Context<Self>) {
        // The same item as last time, closed since or not: the currency picked for it stays.
        if let (Ok(c), Some(books), Some(Checked { view: View::Check(p), .. })) = (&mut made, &self.books, &self.last) {
            let (was, now) = (p.read(cx).item().info.clone(), &c.item.info);
            let last = p.read(cx).currency();
            if was.namespace == now.namespace && was.ref_name == now.ref_name && last != c.presets.presets.first().and_then(|p| p.filters.trade.currency.clone())
                && let Ok(again) = books.check_in(c.item.clone(), &self.played.league, Some(last)) { *c = again }
        }
        self.item = made.as_ref().ok().map(|c| c.item.clone());
        // A new check: the last one's trade page goes.
        self.web.update(cx, |w, _| w.close_trade());
        // On the item's side of the screen, beside the game's own panel.
        let right = at.0 > self.rect.x + self.rect.w / 2;
        let back = match live { Ask::Back { locked } => Some(locked), _ => None };
        let Some(checked) = self.make(made, live, back.unwrap_or(focus), right, at, cx) else { return };
        // A Listed row's Reprice: this check is of that very listing.
        let reprice = self.reprice.take().filter(|(_, at)| at.elapsed() < REPRICE).map(|(id, _)| id);
        if let View::Check(p) = &checked.view { p.update(cx, |p, _| p.set_reprice(reprice)) }
        self.judge_checked(&checked, window, cx);
        let flash = self.flash.take().filter(|f| f.1.elapsed() < SAMPLE);
        // The first checks' tour would cover what a sample shows.
        if let (View::Check(p), Some((spot, _))) = (&checked.view, flash) { p.update(cx, |p, cx| p.flash(spot, cx)) }
        if let View::Check(p) = &checked.view && flash.is_none() && back.is_none() && { self.tips_here(cx); self.count_check() } { p.update(cx, |p, _| p.start_tour()) }
        let events = self.hear(&checked, window, cx);
        (self.last, self.carded) = (Some(checked.clone()), None);
        self.show(Shown::Window(checked), events, pressed, copied, window, cx);
        self.stand(cx);
        // One before it, just unpinned, no longer goes with the mouse.
        if std::mem::take(&mut self.leaves) { self.feel() }
        if focus { platform::open_overlay_now() } else if self.pinned {
            self.feel();
        } else {
            platform::send(Cmd::Track { from: at, area: self.reach(right, at.0), also: self.check_menu, close_px: 40. * self.scale as f64, hold: self.hold() });
        }
        cx.notify();
    }

    /// The window with the list beside it, for an item that could be read.
    fn make(&self, made: Result<Check, String>, live: Ask, stays: bool, right: bool, at: (i32, i32), cx: &mut Context<Self>) -> Option<Checked> {
        let view = self.make_view(made, live, stays, cx)?;
        let side = self.side_of(&view, cx);
        Some(Checked { view, side, right, at })
    }
    fn side_of(&self, view: &View, cx: &mut Context<Self>) -> Option<Entity<Side>> {
        let View::Check(p) = view else { return None };
        let about = self.about(self.books.as_ref()?, &p.read(cx).item().clone())?;
        let folds = self.folds.clone();
        Some(cx.new(|cx| Side::new(about, folds, false, cx)))
    }
    /// What the window and its list say.
    fn hear(&self, checked: &Checked, window: &mut Window, cx: &mut Context<Self>) -> Vec<Subscription> {
        let mut events = vec![self.listen(&checked.view, cx)];
        if let Some(side) = &checked.side { events.push(self.hear_side(side, window, cx)) }
        let View::Check(panel) = &checked.view else { return events };
        events.push(cx.subscribe_in(panel, window, |this: &mut Overlay, _, e: &PanelEvent, w, cx| match e {
            PanelEvent::Check(item) => this.check_related(item, w, cx),
            PanelEvent::MapMods => this.open_tool(None, "woke-map-mods", &serde_json::Value::Null, w, cx),
            PanelEvent::Uniques(on) => if let Some(Open { shown: Shown::Window(Checked { side: Some(side), .. }), .. }) = &this.open { side.clone().update(cx, |s, cx| s.set_bases(on.clone(), cx)) },
            _ => {}
        }));
        let Some(books) = self.books.clone() else { return events };
        let mut shown = panel.read(cx).item().clone();
        events.push(cx.observe_in(panel, window, move |this, panel, w, cx| {
            let Some(Open { shown: Shown::Window(c), .. }) = &this.open else { return };
            let now = panel.read(cx).item().clone();
            if Arc::ptr_eq(&now, &shown) {
                // "Prices in" is picked in the window; the list follows.
                if let Some(s) = c.side.clone() { s.update(cx, |s, cx| s.set_unit(books.kit.unit(), cx)) }
                return;
            }
            // Another item in the same window (a unique was picked, a version): the list is for that one.
            shown = now;
            let view = c.view.clone();
            let side = this.side_of(&view, cx);
            let heard = side.as_ref().map(|s| this.hear_side(s, w, cx));
            this.judge(panel.read(cx).item().clone(), Some(&panel), side.as_ref(), w, cx);
            if let Some(Open { shown: Shown::Window(c), _events, .. }) = &mut this.open {
                c.side = side;
                _events.extend(heard);
                this.last = Some(c.clone());
            }
            cx.notify();
        }));
        events
    }

    /// The app's own calls, for the trade allowance under a check.
    fn host_ask(&self) -> woke_panel::allowance::Ask {
        let host = self.host.clone();
        Arc::new(move |op, args| host.ask(op, args).and_then(Result::ok).and_then(|a| serde_json::from_str(&a).ok()))
    }

    /// The window for the item in `self.text`.
    /// `stays`: opened to be used, not only while the key is held.
    fn make_view(&self, made: Result<Check, String>, live: Ask, stays: bool, cx: &mut Context<Self>) -> Option<View> {
        let kit = self.books.as_ref()?.kit.clone();
        let (league, market, pinned) = (self.played.league.to_string(), self.market.clone(), self.pinned);
        let web = self.web.read(cx).for_panel();
        let check = match made {
            Ok(c) if !league.is_empty() => c,
            other => {
                let (error, sources) = (other.err(), market.as_ref().map(|m| m.1.clone()));
                let ask = self.host_ask();
                let odd = cx.new(|cx| {
                    let mut odd = Odd::new(kit, &self.text, error.as_deref(), league, market.map(|m| m.0), sources.as_ref(), cx);
                    odd.frame.ask_with(ask);
                    odd.set_pinned(pinned, cx);
                    odd
                });
                return Some(View::Odd(odd));
            }
        };
        self.want_prices();
        let ask = self.host_ask();
        // The picture under the mouse at the key press, for which unique an unidentified one is.
        let host = self.host.clone();
        let art: woke_panel::ArtLook = Arc::new(move |args| host.ask("unid-art-guess", &args).and_then(Result::ok).and_then(|a| serde_json::from_str(&a).ok()).unwrap_or_default());
        let links = self.links(cx);
        Some(View::Check(cx.new(|cx| {
            let mut panel = Panel::new(kit, check, league, cx).with_web(web).with_art(art).with_unid(cx);
            panel = links.add(panel, cx);
            if let Some((m, s)) = market { panel = panel.with_market(m).with_prices(s, cx) }
            panel.frame.ask_with(ask);
            panel.set_pinned(pinned, cx);
            panel.stays_open(stays);
            match live { Ask::Now => panel.search(false, false, cx), Ask::Itself | Ask::Back { .. } => panel.begin(cx), Ask::Wanted => panel.begin_for(true, cx), Ask::No => {} }
            panel
        })))
    }

    /// The pin key: pins or unpins the window, or brings the last check back pinned.
    fn pin_pressed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        match self.open.as_ref().map(|o| &o.shown) {
            Some(Shown::Window(_)) => {
                self.set_pinned(!self.pinned, cx);
                // Unpinned from the game, nothing would close it later.
                if !self.pinned && !self.active { self.close(cx) }
            }
            Some(Shown::Card { text, mouse, card, .. }) => {
                let (text, at) = (text.clone(), *mouse);
                let span = card.read(cx).span();
                self.keep_span(span);
                let Some(made) = self.books.clone().map(|b| b.check(&text, &self.played.league)) else { return };
                self.text = text;
                platform::send(Cmd::StopTrack);
                (self.pinned, self.hovered) = (true, false);
                self.open_window(made, at, false, Ask::Itself, Instant::now(), Duration::ZERO, window, cx);
            }
            Some(Shown::Rule { .. } | Shown::Ready) => {}
            None if self.carded.is_some() => {
                (self.pinned, self.hovered) = (true, false);
                self.uncard(false, window, cx);
            }
            None => {
                let Some(checked) = self.last.clone().filter(|_| self.last_seen()) else { return };
                self.back_again(&checked, window, cx);
                let events = self.hear(&checked, window, cx);
                self.show(Shown::Window(checked), events, Instant::now(), Duration::ZERO, window, cx);
                self.stand(cx);
                self.set_pinned(true, cx);
                self.hovered = false;
            }
        }
    }

    fn set_pinned(&mut self, on: bool, cx: &mut Context<Self>) {
        let Some(Open { shown: Shown::Window(Checked { view, .. }), .. }) = &self.open else { return };
        let view = view.clone();
        self.lent &= on;
        (self.pinned, self.leaves) = (on, !on && !self.active);
        view.set_pinned(on, cx);
        // The dock goes with it, and an open menu of it would still take the next Escape.
        if !on { self.dock.update(cx, |d, cx| d.close_popup(cx)) }
        platform::send(Cmd::StopTrack);
        // Unpinned by a click the overlay is in use, so the game taking focus back closes it.
        (self.used, self.hovered) = (!on || self.used, true);
        self.feel();
        cx.notify();
    }
    /// Resting the mouse on a pinned window hands it the mouse, as today; leaving gives it
    /// back, unless you opened the overlay yourself. The keyboard stays the game's until a box to type in is clicked (`typed_in`).
    fn hover(&mut self, on: bool, cx: &mut Context<Self>) {
        self.hovered = on;
        cx.notify();
        let Some(asked) = self.rest.mouse(on) else {
            if self.active && self.lent { self.say_who("left"); platform::send(Cmd::FocusGame) } else if self.leaves { return self.close(cx) }
            return self.feel()
        };
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(Duration::from_millis(250)).await;
            let _ = this.update(cx, |this, _| if this.rest.rested(asked) { this.feel() });
        }).detach();
    }
    /// A click on the pinned window while you play. In a box to type in the overlay gets the
    /// keyboard, once the click is over and the box is drawn; the game has it again when the
    /// mouse leaves the window.
    fn typed_in(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.active || !self.rest.takes() || !self.pinned { return }
        cx.spawn_in(window, async move |this, cx| {
            cx.background_executor().timer(Duration::from_millis(50)).await;
            let _ = this.update_in(cx, |this, w, _| if !this.active && this.pinned && this.rest.takes() && w.context_stack().iter().any(|c| c.contains("Field")) { this.boxed = true; platform::open_overlay_now() });
        }).detach();
    }
    /// The key with no item under the mouse: the last check comes back as it was left, to be used.
    fn reopen(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.carded.is_some() { return self.uncard(true, window, cx) }
        let Some(checked) = self.last.clone() else { return };
        window.focus(&self.keys, cx);
        self.back_again(&checked, window, cx);
        let events = self.hear(&checked, window, cx);
        self.show(Shown::Window(checked), events, Instant::now(), Duration::ZERO, window, cx);
        self.stand(cx);
        platform::open_overlay_now();
        cx.notify();
    }

    /// There is a check to bring back. One that couldn't be read is none, as today.
    fn last_seen(&self) -> bool { self.carded.is_some() || self.last.is_some() && self.item.is_some() }
    /// The small card's item comes back as the window: the spot it was at is gone with the mouse.
    fn uncard(&mut self, focus: bool, window: &mut Window, cx: &mut Context<Self>) {
        let (Some(books), Some((text, at, locked))) = (self.books.clone(), self.carded.take()) else { return };
        let made = books.check(&text, &self.played.league);
        self.text = text;
        window.focus(&self.keys, cx);
        self.open_window(made, at, focus, Ask::Back { locked }, Instant::now(), Duration::ZERO, window, cx);
    }

    /// How far from the screen's edge the window stands, unscaled.
    fn gap(&self) -> f32 { self.rect.h as f32 / self.scale * SIDE_PANEL }


    /// The window's place with the list beside it, or moving onto that would close them.
    /// It ends short of where the item was checked, which stays the game's.
    fn reach(&self, right: bool, from: i32) -> Rect {
        let (mut a, right) = (self.area(right), self.standing(right).right);
        let (column, clear) = ((SIDE_COLUMN * self.check_zoom() * self.scale) as i32, (40. * self.scale) as i32);
        if right {
            let edge = if from < a.x { (a.x - column).max(from + clear) } else { a.x - column };
            let grow = (a.x - edge).max(0);
            (a.x, a.w) = (a.x - grow, a.w + grow);
        } else {
            let end = a.x + a.w;
            let edge = if from > end { (end + column).min(from - clear) } else { end + column };
            a.w += (edge - end).max(0);
        }
        a
    }

    /// The widest part of the screen beside the window and its list, for the trade site.
    fn beside(&self, cx: &App) -> Rect {
        let (right, list) = match &self.open {
            Some(Open { shown: Shown::Window(c), .. }) => (c.right, c.side.as_ref().is_some_and(|s| !s.read(cx).is_empty())),
            _ => (false, false),
        };
        let (all, window) = (self.rect, self.area(right));
        let column = if list { (SIDE_COLUMN * self.check_zoom() * self.scale) as i32 } else { 0 };
        let (mut before, mut after) = (window.x - all.x, all.x + all.w - window.x - window.w);
        *(if self.standing(right).right { &mut before } else { &mut after }) -= column;
        if before > after { Rect { w: before, ..all } } else { Rect { x: all.x + all.w - after, w: after, ..all } }
    }
    /// The trade site beside the window, if the player wants that, else in their browser.
    fn open_link(&mut self, url: &str, cx: &mut Context<Self>) {
        if !matches!(&self.open, Some(Open { shown: Shown::Window(_), .. })) || self.by_itself(cx).is_some() || !self.web.read(cx).for_panel().builtin { return woke_ui::open_link(url, cx) }
        let at = self.beside(cx);
        let seen = self.trade_seen(cx);
        self.web.update(cx, |w, _| w.browse(url, at, seen));
        if !seen { self.note("The trade site opens once you close the steps for your new filter.", cx) }
        // From a pinned check while you play: the site is there with the overlay only.
        if !self.active { platform::open_overlay_now() }
    }

    /// The sign-in ended: the listings it was for, if they still stand, are asked for again.
    fn signed_in(&mut self, how: SignIn, cx: &mut Context<Self>) {
        let Some(panel) = self.signing_in.take().and_then(|p| p.upgrade()) else { return };
        if !matches!(&self.last, Some(Checked { view: View::Check(p), .. }) if *p == panel) { return }
        panel.update(cx, |p, cx| p.signed_in(how, cx));
        // The window that had the keyboard is gone.
        if self.open.is_some() && how == SignIn::Done { platform::open_overlay_now() }
    }

    /// The instant card or its lists are laid out: the mouse can move into them from the item.
    fn placed(&mut self, screen: Size<Pixels>, cx: &mut Context<Self>) {
        let (scale, rect) = (self.scale, self.rect);
        let Some(Open { shown: Shown::Card { mouse, size, side, side_size, .. }, .. }) = &self.open else { return };
        let mouse = point(px((mouse.0 - rect.x) as f32 / scale), px((mouse.1 - rect.y) as f32 / scale));
        let on = beside(mouse, size.get(), side_size.get(), px(CARD_GAP * look::now().ui_zoom()), screen);
        side.clone().update(cx, |s, cx| s.set_reach(size.get().height / look::now().ui_zoom(), cx));
        let mut area = instant_area(mouse, on.all.origin, on.all.size);
        // A menu open on it counts as the card, wherever it reaches.
        if let Some(at) = side.read(cx).menu_at() {
            let room = Size::new(px(430.), px(200.));
            area = area.union(&Bounds::new(point(at.x.min(screen.width - room.width).max(px(0.)), at.y.min(screen.height - room.height).max(px(0.))), room));
        }
        let hold = self.hold();
        let real = |v: Pixels| (f32::from(v) * scale) as i32;
        let area = Rect { x: rect.x + real(area.origin.x), y: rect.y + real(area.origin.y), w: real(area.size.width), h: real(area.size.height) };
        if let Some(Open { shown: Shown::Card { mouse, tracked, focus, .. }, .. }) = &mut self.open && !*focus && tracked.as_ref() != Some(&area) {
            platform::send(Cmd::Track { from: *mouse, area, also: None, close_px: 40. * scale as f64, hold });
            *tracked = Some(area);
        }
        cx.notify();
    }

    fn close(&mut self, cx: &mut Context<Self>) {
        let Some(was) = self.open.take() else { return };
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

/// Where the instant card and its lists start, and the room they take together.
#[derive(Debug, PartialEq)]
struct Beside { card: Point<Pixels>, lists: Point<Pixels>, all: Bounds<Pixels> }
/// The instant card with its lists beyond it. The lists' height never moves the card: they start
/// level with it, and higher only as far as they'd end under the screen's bottom.
fn beside(mouse: Point<Pixels>, card: Size<Pixels>, side: Size<Pixels>, gap: Pixels, screen: Size<Pixels>) -> Beside {
    let more = if side.height > px(0.) { side.width + gap } else { px(0.) };
    let at = instant_place(mouse, size(card.width + more, card.height), screen);
    let top = at.y.min(screen.height - side.height).max(px(0.));
    // Left of the mouse the card stays on the mouse's side.
    let (x, lists) = if at.x < mouse.x { (at.x + more, at.x) } else { (at.x, at.x + card.width + gap) };
    let end = (at.y + card.height).max(top + side.height);
    Beside { card: point(x, at.y), lists: point(lists, top), all: Bounds::new(point(at.x, top), size(card.width + more, end - top)) }
}

fn ms(d: Duration) -> f64 { d.as_secs_f64() * 1000. }

impl Overlay {
    /// The check, or what stands in its place, with what is beside it.
    fn check_drawn(&self, solid: f32, screen: Size<Pixels>, cx: &mut Context<Self>) -> Option<AnyElement> {
        let o = self.open.as_ref()?;
        mark("render");
        let place = match &o.shown {
            Shown::Window(Checked { view, side, right, at }) => {
                let (f, drawn, me) = (self.standing(*right), self.drawn.clone(), cx.entity().downgrade());
                let (z, big) = (self.check_zoom(), look::now().ui_zoom());
                let half = CIRCLE * big / 2.;
                // On the checked item, under the window, while the overlay has the mouse.
                let circle = (self.active && self.web.read(cx).settings.circle).then(|| {
                    let (x, y) = ((at.0 - self.rect.x) as f32 / self.scale, (at.1 - self.rect.y) as f32 / self.scale);
                    div().absolute().left(px(x - half)).top(px(y - half)).size(px(CIRCLE * big)).rounded_full().bg(rgba(0xffffff59)).flex().items_center().justify_center()
                        // Its shadow as rings outside it: a real one is drawn under all of it, and the item wouldn't show through.
                        .children([(1., 0x99), (2., 0x59), (3., 0x1f)].map(|(out, dark): (f32, u32)| div().absolute().left(px(-out)).top(px(1. - out)).size(px(CIRCLE * big + 2. * out)).rounded_full().border_1().border_color(rgba(dark))))
                        .child(div().size(px(20. * big)).rounded_full().bg(rgba(0xffffff80)))
                });
                // Under a tool's window: a click brings it up.
                let back = cx.entity().downgrade();
                let up = || { let me = back.clone(); woke_window::pressed(move |_, cx| { let _ = me.update(cx, |this, cx| this.raise(Layer::Check, cx)); }) };
                let go_back = || { let me = back.clone(); woke_window::let_go_back(move |_, cx| { let _ = me.update(cx, |this, cx| this.back_on_check(cx)); }) };
                let stand = |left: f32| div().occlude().absolute().left(px(left)).top(px(f.top as f32));
                // The list towards the screen's middle, and with a dragged window.
                let beside = if f.right { f.left as f32 - SIDE_WIDTH * z } else { (f.left + f.width) as f32 };
                div().absolute().size_full().children(circle)
                    .child(stand(f.left as f32).w(px(f.width as f32)).child(woke_window::site::over_as(sites::CHECK))
                        .child(look::check(z, view.draw())).child(canvas(move |b, w, cx| if drawn.replace(b).size != b.size {
                            w.defer(cx, move |_, cx| { let _ = me.update(cx, |this, _| this.redrawn()); });
                        }, |_, _, _, _| ()).absolute().top_0().left_0().size_full()).child(up()).child(go_back()))
                    .children(side.clone().map(|s| stand(beside).w(px(SIDE_WIDTH * z)).child(woke_window::site::over_as(sites::CHECK)).child(look::check(z, s)).child(up()).child(go_back())))
            }
            Shown::Rule { card, right } => {
                // Beside the game's side panel, half way down.
                let gap = px(self.gap());
                div().absolute().top_0().h_full().flex().items_center().when(*right, |d| d.right(gap)).when(!*right, |d| d.left(gap)).child(div().occlude().child(look::window(self.panel_zoom(), card.clone())))
            }
            Shown::Ready => {
                let s = self.settings.borrow();
                let text = |k: &str| s.value[k].as_str().unwrap_or("").to_string();
                div().absolute().left_0().right_0().bottom(screen.height * 0.2).flex().justify_center().child(look::window(self.panel_zoom(), woke_ui::ready::strip(&text("overlayKey"), &text("appIcon"), &crate::updates::version(), self.game == Game::Poe2)))
            }
            Shown::Card { card, mouse, size, side, side_size, .. } => {
                let mouse = point(px((mouse.0 - self.rect.x) as f32 / self.scale), px((mouse.1 - self.rect.y) as f32 / self.scale));
                let z = look::now().ui_zoom();
                let on = beside(mouse, size.get(), side_size.get(), px(CARD_GAP * z), screen);
                // Their sizes are known once laid out: they move then, the card still unseen, and the mouse is tracked into them.
                let measure = |size: &Rc<Cell<Size<Pixels>>>| {
                    let (size, overlay) = (size.clone(), cx.entity().downgrade());
                    canvas(move |b, w, cx| {
                        if size.get() == b.size { return }
                        size.set(b.size);
                        w.defer(cx, move |_, cx| { let _ = overlay.update(cx, |this, cx| this.placed(screen, cx)); });
                    }, |_, _, _, _| ()).absolute().size_full()
                };
                let back = cx.entity().downgrade();
                let go_back = || { let me = back.clone(); woke_window::let_go_back(move |_, cx| { let _ = me.update(cx, |this, cx| this.back_on_check(cx)); }) };
                div().absolute().size_full().child(div().occlude().absolute().left(on.card.x).top(on.card.y).child(look::window(z, look::barred(card.clone()))).child(measure(size)).child(go_back()))
                    .child(div().occlude().absolute().left(on.lists.x).top(on.lists.y).child(look::check(z, side.clone())).child(measure(side_size)).child(go_back()))
            }
        };
        Some(place.opacity(solid).into_any_element())
    }
}

impl Overlay {
    fn check_part(&self, drawn: AnyElement) -> moves::Part {
        let part = moves::part(0, drawn);
        match &self.open {
            // One that only readies the pictures was never seen.
            Some(Open { fade: Some(_), comes, shown: Shown::Window(_) | Shown::Card { .. } | Shown::Rule { .. }, .. }) => part.moving(comes.clone(), self.count).goes(moves::shuts),
            Some(Open { comes, shown: Shown::Ready, .. }) => part.moving(comes.clone(), self.count).goes(moves::ready_goes),
            o => part.moving(o.as_ref().and_then(|o| o.comes.clone()), self.count),
        }
    }
    /// The shade behind the windows, and what hears a click beside them.
    fn ground_drawn(&self, cx: &mut Context<Self>) -> Vec<moves::Part> {
        if !self.active { return vec![] }
        let s = self.settings.borrow();
        // No shade behind the small poe.ninja card.
        let shade = (!matches!(&self.open, Some(Open { shown: Shown::Card { .. }, .. }))).then(|| look::backdrop(look::darkness(s.value["overlayBackground"].as_str().unwrap_or("")))).flatten();
        let closes = s.value["overlayBackgroundClose"] != false;
        let hears = div().id("ground").absolute().top_0().left_0().size_full()
            .when(closes, |d| d.on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| if !woke_ui::beside::shut_one(cx) { this.leave(cx) })));
        shade.map(|s| moves::part(1, s).comes(moves::shade_comes).goes(moves::shuts)).into_iter().chain([moves::part(0, hears)]).collect()
    }
}

impl Render for Overlay {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let screen = window.viewport_size();
        woke_window::site::begin();
        woke_ui::look::draws(self.settings.borrow().poe2());
        self.see_tools(screen, cx);
        self.windows_in_sight(window, cx);
        window.keep_scrolled(self.kept_scrolled(cx));
        self.tips_here(cx);
        let solid = if self.pinned && !self.active && !self.hovered { 0.45 } else { 1. };
        if self.peek && !self.active {
            return div().id("overlay").track_focus(&self.keys).key_context("Overlay").size_full().children(self.carried_drawn(true, cx)).children(self.kept_drawn(cx)).children(woke_ui::places::told()).into_any_element()
        }
        let layers = self.layers_drawn(cx).into_iter().filter_map(|l| Some(match l {
            // A new check in place of the last one comes as fast as the first.
            Layer::Check => self.check_part(self.check_drawn(solid, screen, cx)?),
            Layer::Loot => moves::window(1, self.loot_drawn(screen, cx)?),
            Layer::Tool(id) => moves::window(id as u64 + 2, self.window_drawn(id, cx)?),
        })).collect();
        let windows = moves::come_and_go("windows", layers, window, cx);
        let search = self.search_drawn().map(|s| moves::window(0, s)).into_iter().collect();
        let search = moves::come_and_go("search", search, window, cx);
        let ground = moves::come_and_go("shade", self.ground_drawn(cx), window, cx);
        let me = cx.entity();
        hotkey::ahead(div().id("overlay").track_focus(&self.keys), move |e, _, cx| me.update(cx, |this, cx| this.own_key(e, cx)))
            // Before what is under the mouse hears it: a click that asks the page for a tool counts anew.
            .capture_any_mouse_down(cx.listener(|this, _, _, cx| this.tools.update(cx, |t, _| t.went_elsewhere())))
            // Letters typed before the tool is there don't count, nor a key still held from the game.
            .capture_key_down(cx.listener(|this, e: &KeyDownEvent, w, cx| {
                this.keys_let_go();
                if !e.is_held && w.focused(cx).is_some_and(|f| f != this.keys) { this.tools.update(cx, |t, _| t.went_elsewhere()) }
            }))
            .on_key_down(cx.listener(|this, e: &KeyDownEvent, w, cx| {
                if this.rig_typed(&e.keystroke.key) { return cx.stop_propagation() }
                // The hotkeys are the game's, off while the overlay has the keyboard: its button names this one.
                let pin = this.pin_key().is_some_and(|k| hotkey::is(&e.keystroke, &k));
                if pin && matches!(&this.open, Some(Open { shown: Shown::Window(_), .. })) && !this.hidden && this.by_itself(cx).is_none() {
                    cx.stop_propagation();
                    if !e.is_held { this.pin_pressed(w, cx) }
                    return
                }
                if !e.is_held { this.filter_hint(&e.keystroke, w, cx) }
                if this.play_key(e, w, cx) || this.typed_beside(e, w, cx) { return cx.stop_propagation() }
                // The filter's window took it already when the keyboard was in there.
                if let Some(up) = this.loot_up.as_ref().filter(|_| this.active && this.loot_seen(cx)) && up.editor.clone().update(cx, |ed, cx| ed.undo_key(e, w, cx)) { return cx.stop_propagation() }
                let plain = !e.is_held && !e.keystroke.modifiers.modified();
                if plain && matches!(e.keystroke.key.as_str(), "space" | "enter") && matches!(&this.open, Some(Open { shown: Shown::Card { .. }, .. })) { this.live(true, w, cx) }
                // Enter searches wherever the keyboard is in the window; a box or a menu takes its own.
                if plain && e.keystroke.key == "enter" && this.by_itself(cx).is_none() && let Some(Open { shown: Shown::Window(Checked { view: View::Check(panel), .. }), .. }) = &this.open {
                    panel.clone().update(cx, |p, cx| if p.can_search() { p.submit(cx) });
                }
            })).on_modifiers_changed(cx.listener(|this, e: &ModifiersChangedEvent, w, cx| {
                let m = e.modifiers;
                // A tooltip is another with Alt held, and nothing else draws it anew while the mouse rests.
                w.refresh();
                this.play.icons.update(cx, |p, cx| p.alt(m.alt, !(m.control || m.shift || m.platform), cx));
            })).key_context("Overlay").size_full().on_action(cx.listener(|this, _: &Escape, w, cx| if !this.kept_escape(w, cx) && !this.search_back_out(cx) && !this.window_back_out(w, cx) && !this.check_back_out(w, cx) { this.escape(cx) }))
            .child(woke_ui::beside::starts())
            // Asked last of all: whatever lies above may take the button first.
            .child(canvas(|_, _, _| (), { let me = cx.entity().downgrade(); move |_, _, w, _| w.on_mouse_event(move |e: &MouseUpEvent, phase, w, cx| {
                if phase == DispatchPhase::Capture && e.button == MouseButton::Left { let _ = me.update(cx, |this, cx| this.typed_in(w, cx)); }
                if phase == DispatchPhase::Bubble && e.button == BACK { let _ = me.update(cx, |this, cx| this.mouse_back(e.position, screen, cx)); }
            }) }).absolute().size_0())
            // At the places read off the game, so never zoomed, and as solid as ever: only its text follows Settings › Look, as today.
            .children(self.marks_drawn())
            .children(ground)
            .children(self.dock_drawn(false, cx))
            // With everything hidden it still has the notes.
            .children(self.stays_drawn(cx))
            .children(self.carried_drawn(false, cx))
            .child(div().absolute().top_0().left_0().size_full().child(look::window(self.panel_zoom(), self.play.icons.clone())))
            .children(windows)
            .children(self.dock_drawn(true, cx))
            .children(self.steps_drawn(cx)).children(search)
            .children(self.hidden_note(cx)).children(self.notices_drawn(cx)).children(self.log_drawn()).children(self.reminder_drawn()).children(self.drag_ears(cx)).children(self.rig_drawn(cx))
            .children(self.kept_drawn(cx))
            .children(self.area_drawn(cx))
            // Painted last, so everything before it is drawn; the picture still has to reach the screen.
            .child(canvas(|_, _, _| (), |_, _, _, _| mark("painted")).absolute().size_0())
            .child(self.sites_ears(cx))
            .children({
                if let Some(b) = self.dock.read(cx).popup_at().filter(|_| self.dock_up()) { woke_ui::places::put("popup", b, self.scale) }
                woke_ui::places::told()
            }).into_any_element()
    }
}

/// Above where any other note stands.
/// The internet, or a test's saved answers.
fn internet(offline: bool) -> Option<Arc<dyn Transport>> {
    if offline { return None }
    crate::web::connection().ok()
}

/// Fonts, art, and where item pictures come from.
pub fn start(offline: bool, cx: &mut App) {
    woke_ui::init(&paths::assets(), cx);
    let http = internet(offline);
    let pictures = Pictures { dir: paths::kept().join("pictures"), http };
    woke_ui::art::set_fetch(move |url| pictures.get(url));
}

pub(crate) fn settings_game(game: Game) -> woke_settings::Game { if game == Game::Poe2 { woke_settings::Game::Poe2 } else { woke_settings::Game::Poe1 } }
/// One file for both games, as today's.
fn open_settings(host: &Host, game: Game) -> Settings {
    let mut s = Settings::new(settings_game(game), host.start_settings());
    s.reader = host.reader();
    s.migrate_dock();
    s
}

pub fn run(args: &[String]) {
    let after = |flag: &str| args.iter().position(|a| a == flag).and_then(|i| args.get(i + 1)).cloned();
    let log = args.iter().any(|a| a == "--log");
    let offline = args.iter().any(|a| a == "--offline");
    // Hotkeys for this run only, for tests: "--key price-check.wokePinKey=Ctrl + P".
    let set: Vec<(String, String, String)> = args.iter().enumerate().filter(|(_, a)| *a == "--key").filter_map(|(i, _)| {
        let (at, key) = args.get(i + 1)?.split_once('=')?;
        let (kind, prop) = at.split_once('.')?;
        Some((kind.into(), prop.into(), key.into()))
    }).collect();
    // A stand-in window's title, for tests.
    // `--title` ending in 2 is PoE 2's stand-in; "Woke 1|Woke 2" waits for either, as in play.
    let flag = |f: &str| args.iter().any(|a| a == f);
    // Setup opens by itself the first time, but not in a test.
    let (setup, test) = (flag("--setup"), offline || flag("--title") || flag("--no-setup"));
    let stand_in = after("--title");
    let listen: Vec<String> = args.iter().filter(|a| a.starts_with("--listen")).cloned().collect();
    let rigged = stand_in.is_some() && flag("--rig");
    // A run of the test script: over a stand-in by its title, or as a player starts it with `--test`.
    let told = stand_in.is_some() || flag(woke_home::TEST);
    let quits = told && !rigged && flag("--quits");
    if log && told { woke_ui::places::on() }
    gpui_platform::application().run(move |cx| {
        let _starting = crate::faults::Starting;
        crate::memory::step("the drawing library");
        start(offline, cx);
        crate::memory::step("fonts");
        cx.bind_keys([KeyBinding::new("escape", Escape, Some("Overlay")), KeyBinding::new("shift-escape", Escape, Some("Overlay")), KeyBinding::new("ctrl-w", Escape, Some("Overlay"))]);
        let (tx, mut heard) = mpsc::unbounded();
        let (word, mut words) = mpsc::unbounded();
        // A test over a stand-in quits it as the menu by the clock does, which a test hasn't got.
        if quits {
            let word = word.clone();
            woke_base::spawn("words typed in", move || for l in std::io::stdin().lines().map_while(Result::ok) { if l == "quit" && word.unbounded_send(Word::Quit).is_err() { return } });
        }
        if !test { crate::tray::start(word.clone()) }
        let tips = word.clone();
        hotkey::set_reader(platform::key_now);
        woke_ui::tips::heard_by(move || { let _ = tips.unbounded_send(Word::Tips); });
        let host = Host::new(word.clone(), !test, offline);
        #[cfg(any(feature = "test-build", feature = "wine-build"))]
        crate::made_up::listen(host.clone());
        crate::memory::step("the host of the pages");
        if !listen.is_empty() { let host = host.clone(); woke_base::spawn("page listener", move || host.listen(&listen)); }
        if !test { crate::admin::start(host.setup.clone(), word) }
        host.with_looks(|l| looks::first(l, cx));
        checks::keep_tip_days();
        let span = checks::first_span(|| host.setup.page_storage());
        let (first, sight, titled) = (host.clone(), host.clone(), stand_in.is_some());
        let own_title = host.setup.settings()["windowTitle"].as_str().unwrap_or("").to_string();
        let looked_for = own_title.clone();
        let opening = cx.open_window(WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds(point(px(0.), px(0.)), size(px(1280.), px(800.))))),
            titlebar: None, focus: false, show: false, kind: WindowKind::PopUp, is_movable: false,
            window_background: WindowBackgroundAppearance::Transparent, ..Default::default()
        }, move |window, cx| cx.new(|cx| {
            let mut settings = open_settings(&host, Game::Poe1);
            let windows = cx.new(|_| {
                let mut all = woke_window::Windows::new(false);
                crate::features::windows(&host, &mut all);
                woke_settings::opens::draws([all.kinds(), crate::features::NO_WINDOW.to_vec()].concat(), all.alone_kinds());
                all
            });
            // What was left open is there again with the overlay, never with a price check. What goes with the overlay went with it.
            let left = windows.read(cx);
            settings.start_open(|w| w["wmType"].as_str().is_some_and(|k| match opens(k) { Opens::Native => !left.alone_kinds().contains(&k) && !left.goes(w), Opens::Filter => true, _ => false }));
            for (kind, prop, key) in &set { if let Some(w) = settings.widget_mut(kind) { w[prop] = match key.as_str() { "" => serde_json::Value::Null, "true" => true.into(), key => key.into() } } }
            let first_place = settings.widget("price-check")["wokeWindow"].clone();
            let settings: Shared = Rc::new(std::cell::RefCell::new(settings));
            let dock = cx.new(|cx| Dock::new(settings.clone(), window, cx));
            let _dock = [
                cx.subscribe_in(&dock, window, |this: &mut Overlay, _, e: &DockEvent, w, cx| this.docked(e, w, cx)),
                // A box that had the keyboard is gone: Escape and the overlay's key still work.
                cx.on_focus_lost(window, |this: &mut Overlay, w, cx| { let to = this.front_focus(cx).unwrap_or_else(|| this.keys.clone()); w.focus(&to, cx) }),
            ];
            let play = play::new(settings.clone(), log && told, &host.features, || host.setup.page_storage(), window, cx);
            let pinned = host.with_looks(looks::pinned);
            play.icons.update(cx, |p, cx| p.pin_scale(pinned, cx));
            let kept = kept::new(cx);
            let search = search::new(window, cx);
            let marks = marks::new(host.clone(), settings.clone(), window, cx);
            let carried = carried::new(&host, settings.clone(), &marks.over, cx);
            let web = cx.new(Web::new);
            let _web = cx.subscribe(&web, |this: &mut Overlay, _, e: &WebEvent, cx| match e {
                WebEvent::SignIn(how) => this.signed_in(*how, cx),
                WebEvent::Note(words) => { this.say(words.to_string()); this.note_when_free(words, cx) }
                WebEvent::SignedOut => this.tools.read(cx).signed_out(),
                WebEvent::Log(line) => this.say(line.clone()),
            });
            let tools = cx.new(|cx| Tools::new(settings.clone(), host.clone(), cx));
            Overlay::join_sites(&tools, cx);
            crate::features::sites(&host.features, cx);
            let _tools = cx.subscribe_in(&tools, window, |this: &mut Overlay, _, e: &ToolsEvent, w, cx| this.tool_said(e, w, cx));
            let _windows = cx.subscribe(&windows, |this: &mut Overlay, _, e, cx| this.window_told(e, cx));
            let me = cx.weak_entity();
            let _own_key = hotkey::goes_ahead(move |k, cx| me.upgrade().is_some_and(|o| o.read(cx).is_own_key(k)), window, cx);
            Overlay {
                // One a line: every feature adds its own here.
                host,
                hosted: None,
                scans_on: None,
                found: false,
                titled,
                own_title,
                greeting: false,
                tools,
                _tools,
                _windows,
                _own_key,
                web,
                _web,
                signing_in: None,
                text: String::new(),
                place: place::saved_place(&first_place),
                drag: None,
                drawn: Rc::default(),
                leagues: None,
                leagues_read: false,
                leagues_seen: vec![],
                asking: false,
                reading: None,
                settings,
                trial: !set.is_empty(),
                dock,
                _dock,
                marks, carried,
                hidden: false,
                holding: Default::default(),
                play, kept,
                rig: rigged.then(rig::new),
                span,
                lost: LostLines::default(),
                keys: cx.focus_handle(),
                pinned: false,
                peek: false,
                leaves: false, fades: None, covered: false, stays: false, in_game: false,
                boxed: false,
                lent: false,
                hovered: false,
                check_menu: None,
                rest: Default::default(),
                active: false,
                last: None,
                carded: None,
                folds: Arc::new(Folds::open(&paths::kept())),
                item: None,
                win: None,
                books: None,
                market: None,
                prices: [None, None],
                offline,
                played: Played::new(woke_settings::Game::Poe1, "Standard"),
                rect: Rect { x: 0, y: 0, w: 1920, h: 1200 },
                scale: 1.,
                used: false,
                open: None,
                game: Game::Poe1,
                windows,
                layers: Default::default(), sites_at: Default::default(),
                loot: None,
                undo: None,
                left: (0, None),
                typed: Default::default(),
                ties: Default::default(),
                health: Default::default(),
                search,
                loot_up: None, loot_left: true,
                loot_place: loot_window::saved_place(), steps_drawn: Rc::default(), filter_step: 0,
                loot_rest: None,
                stuck: None,
                unused: None,
                windows_used: Cell::default(),
                mouse_again: None,
                clusters: None,
                filter: None,
                areas: vec![],
                moved: false,
                rule: None,
                judged: None,
                reprice: None,
                flash: None,
                pricing: None,
                newer: None,
                leaving: Leaving::default(),
                loads: 0,
                notices: Default::default(),
                count: 0,
                log,
            }
        }));
        cx.spawn(async move |cx| {
            let starting = crate::faults::Starting;
            let win = opening.await.expect("overlay window");
            let handle = win.update(cx, |_, w, _| match HasWindowHandle::window_handle(w).map(|h| h.as_raw()) {
                Ok(RawWindowHandle::Win32(h)) => h.hwnd.get(),
                _ => 0,
            }).unwrap_or(0);
            let titles = stand_in.map_or_else(|| { let prefs = first.setup.prefs(); woke_setup::game::titles(&looked_for, prefs.game, prefs.last_game) }, |t| t.split('|').map(str::to_owned).collect());
            gpui::slow::tell(|line| platform::log(line));
            if let Some(card) = gpui_renderer_d3d11::card() { crate::faults::note(&format!("drawn by {card}")) }
            platform::start(titles, move |e| {
                // The item's picture is kept before anything is drawn over it.
                match (&e, sight.sight()) {
                    (Event::ItemText { text, at, .. }, Some(s)) => s.copied(text, *at),
                    (Event::ItemFailed { .. }, Some(s)) => s.copy_failed(),
                    _ => {}
                }
                let _ = tx.unbounded_send(e);
            });
            crate::performance::mark("overlay window created");
            crate::memory::step("the overlay's window");
            platform::calm(handle);
            platform::send(Cmd::Overlay(handle));
            let _ = win.update(cx, |this, w, cx| { this.apply_settings(cx); w.on_next_frame(|_, _| crate::memory::step("the overlay's first frame")) });
            crate::memory::step("the settings");
            crate::performance::mark("hotkeys ready");
            drop(starting);
            // To the starter: a new version that never gets here is left again.
            woke_install::guard::ready();
            // One that runs is found well before this.
            cx.spawn(async move |cx| {
                cx.background_executor().timer(FINDS).await;
                let _ = win.update(cx, |this, _, cx| this.before_game(cx));
            }).detach();
            cx.background_spawn(async move { if setup || !test && first.setup.wants_setup(false) { first.setup.open_setup() } }).detach();
            let told = win;
            cx.spawn(async move |cx| while let Some(w) = words.next().await {
                if told.update(cx, |this, _, cx| this.told(w, cx)).is_err() { break }
            }).detach();
            if rigged {
                let mut lines = rig::listen();
                cx.spawn(async move |cx| while let Some(l) = lines.next().await {
                    if told.update(cx, |this, w, cx| this.rig_told(&l, w, cx)).is_err() { break }
                }).detach();
            }
            while let Some(e) = heard.next().await {
                if win.update(cx, |this, w, cx| this.heard(e, w, cx)).is_err() { break }
            }
        }).detach();
    });
}

#[cfg(test)]
mod tests {
    #[test]
    fn area_lines() {
        let one = r#"2026/12/20 17:00:00 1 abc [DEBUG Client 1] Generating level 83 area "MapWorldsStrand" with seed 7"#;
        assert_eq!(super::area_of(one), Some(("MapWorldsStrand", 83)));
        assert_eq!(super::area_of("] : You have entered Strand."), None);
    }

    /// An item low on the screen: a long list moves up to end on it, and the card stays where it is.
    #[test]
    fn long_lists_stay_on_the_screen() {
        use gpui::{point, px, size};
        let (screen, card, gap) = (size(px(1920.), px(1080.)), size(px(336.), px(330.)), px(8.));
        let on = |x: f32, y: f32, tall: f32| super::beside(point(px(x), px(y)), card, size(px(392.), px(tall)), gap, screen);
        for x in [300., 1700.] {
            let (short, long) = (on(x, 900., 300.), on(x, 900., 700.));
            assert_eq!((short.card.y, short.lists.y), (px(750.), px(750.)), "level with the card while they fit");
            assert_eq!(long.card, short.card, "the card stays");
            assert_eq!(long.lists, point(short.lists.x, px(380.)), "only as far up as they need");
            assert_eq!((long.all.top(), long.all.bottom()), (px(380.), px(1080.)), "the mouse can move onto all of it");
            assert_eq!(on(x, 100., 700.).lists.y, px(88.), "room below: level with the card");
            assert_eq!(on(x, 900., 1300.).lists.y, px(0.), "taller than the screen: from its top");
        }
        let alone = super::beside(point(px(300.), px(900.)), card, size(px(0.), px(0.)), gap, screen);
        assert_eq!(alone.all.size, card, "no lists: the card alone");
    }
}
