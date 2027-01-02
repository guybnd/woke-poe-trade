//! The price check window's content: what the item is, its numbers and mods to
//! search by, and the listings. Holds the open check and changes it in place.
mod add;
pub use woke_allowance as allowance;
pub mod bulk_table;
pub mod by_name;
mod cards;
pub mod chart;
pub mod check_log;
pub mod docs;
mod listed;
pub mod listed_rules;
mod chips;
pub mod craft;
pub mod frame;
mod chip_art;
mod odd;
mod top;
mod tour;
mod unid;
mod unid_art;
mod edits;
mod changes;
mod files;
pub mod flash;
mod gem_versions;
mod group;
mod header;
mod item_menu;
pub mod item_tip;
mod list;
mod listings;
mod listing_tip;
mod listing_words;
mod map_board;
mod map_strip;
mod cluster;
mod magic_menu;
mod unique_base;
mod maps;
pub use maps::{mod_tip, rating_box};
mod menu;
mod name_facts;
mod name_rows;
mod nightmare_strip;
pub mod own;
mod no_answer;
pub mod ninja;
mod numbers;
mod online;
mod poe2_strip;
mod patch_marks;
pub use patch_marks::{heard as game_version, open_seen as open_game_versions};
pub mod past;
mod prices;
pub mod rate_chip;
mod rate_graph;
pub mod related;
mod picker;
pub mod save_box;
mod saved_day;
mod legacies;
mod row;
mod row_parts;
pub mod ties;
mod tables;
mod tier_tip;
mod slider;
mod tooltip;
mod tooltip_add;
mod tooltip_bar;
mod tooltip_box;
mod tooltip_divine;
mod tooltip_gem;
mod tooltip_item;
mod tooltip_line;
mod tooltip_map;
mod tooltip_plate;
mod tooltip_range;
mod tooltip_tablet;
mod motion;
mod stat_tiles;
mod valdo_strip;
mod strips;
mod ticks;
mod gear;
mod setting_rows;
mod runes_in;
mod tablet_board;
mod travel;
mod window;
#[cfg(test)]
mod pictures;
#[cfg(test)]
mod testing;
mod worth;

use gpui::{actions, Bounds, Context, Entity, EventEmitter, FocusHandle, Pixels, Point, ScrollHandle, SharedString, Subscription, Task, Window, prelude::*};
use numbers::{Num, NumberBox};
use std::collections::HashMap;
use std::sync::Arc;
use woke_core::{GameData, ParsedItem};
use woke_price::actions::{Edits, number};
use woke_price::look::order::Layout;
use woke_price::look::slider::End;
use woke_price::*;

use woke_ui::text_input::{Field, FieldEvent};

pub use add::Typed;
pub use edits::{BuildGear, Kit};
pub use item_menu::Names;
pub use frame::{Banner, Edge, Frame, LeagueAct};
pub use odd::{Odd, UNSUPPORTED, View};
pub use listings::Market;
pub use magic_menu::KeepMagicBase;
pub use prices::{Sources, is_retired};
pub use travel::{SignIn, Web};
pub use save_box::Searches;
pub use saved_day::SavedPrices;
pub use unid_art::ArtLook;
pub use frame::{HANGS, WIDTH};
pub mod filter_chip;

actions!(overlay, [
    /// Esc: closes what is open on top first.
    Escape
]);

pub enum PanelEvent {
    Close,
    /// Its pin was clicked.
    Pin,
    /// Paste this into the game's chat and send it.
    Chat { text: String },
    /// Open this trade site page in the app.
    Browse(String),
    /// Price check this in the window.
    Check(Box<ParsedItem>),
    /// Beside the window: the uniques on these bases now, not the item's own.
    Uniques(Vec<&'static str>),
    /// Open Map mods.
    MapMods,
    /// Sign in to pathofexile.com, then call `signed_in`.
    SignIn,
    /// The mouse went down on the title bar or an edge.
    Grab { edge: Edge, at: Point<Pixels> },
    /// "Back to the side of the screen".
    Dock,
    /// Price in this league from now on.
    League(String),
    Leagues(LeagueAct),
    /// The tour was ended by hand.
    TourOver,
    /// "Next price checks, tick this mod": Always, Never or (none) as usual. To be saved.
    Tick(Box<StatFilter>, Option<bool>),
    /// "Prices in" was picked. To be saved.
    Unit(woke_net::prices::units::PriceUnit),
    /// A new "Price check window size", as its text size. To be saved.
    Size(f64),
    /// This game's window art was picked. To be saved.
    Art(woke_ui::art::Set),
    /// Whether the check looks like the item's tooltip was picked. To be saved.
    Tooltip(bool),
    /// Choices of the window's own settings. To be saved.
    Picks(Vec<woke_choices::Pick>),
    /// Settings, on the price check's page.
    AllSettings,
    /// Whether that look moves was picked. To be saved.
    TooltipMoves(bool),
    /// Open Craft on this item's text.
    Craft { text: String, at: Point<Pixels>, /** Only the mods of this tag. */ tag: Option<String> },
    /// `Frame::menu` is another: a menu opened, moved or shut.
    MenuMoved,
    /// The list of past searches, open or shut.
    Past,
    /// This search is among them now.
    PastKept,
}

/// What the mouse is doing while a button is held.
enum Drag {
    /// Sideways over a number.
    Number { target: NumberBox, from: Point<Pixels>, start: f64, drag: number::Drag },
    /// An end of a roll bar.
    Slide { row: RowId, end: End, track: Bounds<Pixels>, /** It set a number. */ moved: bool },
    /// Down the rows: each from the first to the last is marked with what letting go makes it.
    Paint { first: RowId, last: RowId, on: bool },
    /// Along a line of the tooltip look, or its number or slider.
    Along { id: tooltip::LineId, end: End, grab: tooltip::Grab, /** By the right button. */ right: bool, from: Point<Pixels>, /** From the pointer to the handle it took. */ beside: Pixels, track: Bounds<Pixels>, reach: Option<std::rc::Rc<woke_price::look::reach::Reach>>, /** The number it began at. */ first: Option<f64>, moved: bool },
}

pub struct Panel {
    kit: Arc<Kit>,
    data: Arc<GameData>,
    item: Arc<ParsedItem>,
    presets: Presets,
    title: String,
    /// What the clicks so far have to put back.
    edits: Edits,
    hidden_too: bool,
    layout: Layout,
    facts: edits::Facts,
    list_open: bool,
    /// How the mod box's edge fits, and what that went by.
    /// The ticks and boxes "Smart" left.
    by_value: Option<Vec<edits::Tick>>,
    changes: changes::Changes,
    /// How often the wheel over "Mine" changed the ranges.
    widened: usize,
    /// "Mine" is drawn.
    offers_mine: std::cell::Cell<bool>,
    menu: Option<menu::Menu>,
    menu_focus: FocusHandle,
    note: Option<SharedString>,
    /// The note's Undo.
    undo: Option<ties::Undo>,
    note_at: std::time::Instant,
    /// How many there were.
    noted: u64,
    note_gone: Option<Task<()>>,
    /// Which level the one level chip shows, with both to pick from.
    level: Num,
    /// How far each number of the header goes.
    ceilings: HashMap<Num, f64>,
    boxes: HashMap<NumberBox, (Entity<Field>, Subscription)>,
    /// The box typed in and not left yet: its other end gives way to it.
    typed: Option<NumberBox>,
    drag: Option<Drag>,
    scroll: ScrollHandle,
    market: Option<Market>,
    listings: Option<listings::Listings>,
    paid_in: listings::PaidIn,
    parts: Option<prices::Parts>,
    pinned: bool,
    /// Opened to be used, not only while the key is held: the settings say for each whether it searches.
    stays: bool,
    /// Whose name a listing shows.
    seller: woke_choices::Seller,
    online: Option<online::Online>,
    /// The mouse is on the button that opens it, or on the menu.
    who_hover: online::Hover,
    who_at: online::Spot,
    item_menu: Option<item_menu::ItemMenu>,
    /// For a name drawn where no listener can be made.
    me: gpui::WeakEntity<Panel>,
    /// "Magic items: use base type?", where it was opened.
    magic_menu: Option<Point<Pixels>>,
    cluster: Option<cluster::ClusterList>,
    keep_magic: Option<KeepMagicBase>,
    /// When the mouse last left the filters, and whether it is on Search.
    left: Option<std::time::Instant>,
    on_search: bool,
    /// The leagues a search can ask, the game's own order.
    leagues: Arc<[String]>,
    adding: add::Adding,
    picking: picker::Picking,
    saving: Option<gpui::Entity<save_box::Saving>>,
    /// PoE 2's Mageblood lookup is unfolded.
    legacies_open: bool,
    web: Web,
    /// The site said so, though no listing came with a travel pass.
    signed_in_anyway: bool,
    door_clock: Option<Task<()>>,
    /// How often this check was brought back.
    opened: u32,
    pub frame: Frame,
    shelf: Option<docs::Shelf>,
    log: check_log::CheckLog,
    past: past::Keeping,
    listed: listed::Listed,
    /// Net worth is on, which keeps what you have for sale.
    lists: bool,
    unid: Option<unid::Picker>,
    /// The identified copy, set aside while its unidentified one is searched.
    identified: Option<Box<(Arc<ParsedItem>, Presets, Option<unique_base::Swapped>)>>,
    /// The copied unique, while it is searched on another base.
    swapped: Option<unique_base::Swapped>,
    art: Option<ArtLook>,
    saved: Option<SavedPrices>,
    tour: tour::Guide,
    /// Your loot filter's word on the item, once the app has it.
    pub filter_chip: Option<Entity<filter_chip::FilterChip>>,

    maps: maps::Maps,
    extras: chips::Extras,
    worth: worth::Worth,
    oils: row_parts::Oils,
    tip_line: row_parts::TipLine,
    tooltip: tooltip::Tooltip,
    /// Which of the item's unread lines the trade site just has no filter for.
    no_trade: Vec<bool>,
}

impl EventEmitter<PanelEvent> for Panel {}

impl Panel {
    /// Scrolls to this part and flashes it, once it's there.
    pub fn flash(&self, spot: &'static str, cx: &mut Context<Self>) { flash::start(spot, Some(self.scroll.clone())); cx.notify() }

    pub fn new(kit: Arc<Kit>, check: Check, title: String, cx: &mut Context<Self>) -> Panel {
        let frame = Frame::new(kit.data.is_poe2());
        let mut check = check;
        let plain = maps::one_search(&check.item, &mut check.presets);
        let mut panel = Panel {
            frame, shelf: None, log: Default::default(), past: Default::default(), listed: Default::default(), lists: false, unid: None, identified: None, swapped: None, art: None, saved: None, tour: Default::default(), filter_chip: None,
            data: kit.data.clone(), kit, item: check.item, edits: Edits::default(), presets: check.presets, title,
            hidden_too: false, layout: Layout::default(), facts: Default::default(), list_open: true, by_value: None, changes: Default::default(), widened: 0, offers_mine: Default::default(),
            menu: None, menu_focus: cx.focus_handle(), note: None, undo: None, note_at: std::time::Instant::now(), noted: 0, note_gone: None, level: Num::ItemLevel, ceilings: HashMap::new(), boxes: HashMap::new(), typed: None,
            drag: None, scroll: ScrollHandle::new(), market: None, listings: None, paid_in: Default::default(), parts: None, pinned: false, stays: true, seller: woke_choices::Seller::No, online: None, who_hover: Default::default(), who_at: Default::default(), item_menu: None, me: cx.weak_entity(), magic_menu: None, cluster: None, keep_magic: None, left: None, on_search: false, leagues: Arc::new([]), adding: Default::default(), picking: Default::default(), saving: Default::default(), legacies_open: false, maps: maps::Maps::opened(plain), extras: Default::default(),
            worth: Default::default(), oils: Default::default(), tip_line: Default::default(), tooltip: Default::default(), no_trade: vec![],
            web: Web::default(), signed_in_anyway: false, door_clock: None, opened: 0,
        };
        panel.seller = panel.kit.player().seller;
        panel.ceilings = panel.start_ceilings();
        panel.pick_quality();
        panel.pick_gem();
        panel.lay_out();
        panel.reroll();
        panel
    }

    /// Checked with the key that keeps it open, or only while it is held.
    pub fn stays_open(&mut self, on: bool) { self.stays = on }
    /// Its listings were weighed with the prices there are now: with a divine's worth, or with none for that league.
    pub(crate) fn is_weighed(&self) -> bool {
        let (Some(l), Some(m)) = (&self.listings, &self.market) else { return false };
        l.rated == woke_net::prices::worth::Worth::of_listings(&m.prices.book(), self.kit.unit(), l.league()).rates.divine.is_some()
    }
    /// What its search prices in, for the next check of the same item.
    pub fn currency(&self) -> Option<String> { self.preset().filters.trade.currency.clone() }
    /// Pinned open while you play.
    pub fn set_pinned(&mut self, on: bool, cx: &mut Context<Self>) {
        self.pinned = on;
        cx.notify();
    }

    fn at(&self) -> usize {
        self.presets.presets.iter().position(|p| p.id == self.presets.active).unwrap_or(0)
    }
    pub fn preset(&self) -> &FilterPreset {
        &self.presets.presets[self.at()]
    }
    fn preset_mut(&mut self) -> &mut FilterPreset {
        let at = self.at();
        &mut self.presets.presets[at]
    }
    fn stats(&self) -> &[FilterOrGroup] {
        &self.preset().stats
    }

    /// Rows and a group's own rows alike.
    fn row(&self, id: RowId) -> Option<&StatFilter> {
        self.stats().iter().find_map(|s| match s {
            _ if s.head().id == id => Some(s.head()),
            FilterOrGroup::Group(g) => g.stats.iter().find(|r| r.id == id),
            _ => None,
        })
    }
    fn row_mut(&mut self, id: RowId) -> Option<&mut StatFilter> {
        self.preset_mut().stats.iter_mut().find_map(|s| {
            if s.head().id == id { return Some(s.head_mut()) }
            match s { FilterOrGroup::Group(g) => g.stats.iter_mut().find(|r| r.id == id), _ => None }
        })
    }

    /// The box for a number, made on first use and kept in step with the check.
    fn number_box(&mut self, id: NumberBox, placeholder: &'static str, window: &mut Window, cx: &mut Context<Self>) -> Entity<Field> {
        let value = self.number(id);
        if let Some((field, _)) = self.boxes.get(&id) {
            let field = field.clone();
            // Emptied, a header number is 0 until you leave the box, and then it's off without a max (`left_box`): it stays empty for what you type next.
            // The box hears that you left it only after the next drawing, so the focus says nothing here.
            let emptied = value == Some(0.) && matches!(id, NumberBox::Head(n, false) if self.num(n).is_some_and(|f| !f.disabled));
            field.update(cx, |f, cx| if !(emptied && f.value().is_none()) && (!f.is_focused(window) || f.value() != value) { f.set_value(value, cx) });
            return field;
        }
        let field = cx.new(|cx| {
            let mut f = Field::number(placeholder, window, cx).stepped();
            f.set_value(value, cx);
            f
        });
        let events = cx.subscribe(&field, move |this: &mut Panel, field, e: &FieldEvent, cx| match e {
            FieldEvent::Changed => {
                let v = field.read(cx).value();
                this.typed = Some(id);
                this.set_number(id, v, cx);
            }
            FieldEvent::Submit => { this.settle(id, cx); this.search(false, false, cx) }
            FieldEvent::Step(up) => this.step(id, *up, cx),
            FieldEvent::Rest => {}
            // However it was reached: typing in it turns it on.
            FieldEvent::Focus => this.enter_box(id, cx),
            FieldEvent::Blur => this.left_box(id, cx),
        });
        self.boxes.insert(id, (field.clone(), events));
        field
    }
}

/// Settings › Look, "Animations": every fade and motion asks here.
static MOVING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);
thread_local! { static STANDS: std::cell::Cell<bool> = const { std::cell::Cell::new(false) } }
/// The price check's own "Animations" is off: so it is for what is beside it or in its place.
pub fn set_still(on: bool) { STANDS.set(on) }
pub(crate) fn as_the_check() -> woke_ui::parts::moves::Still { woke_ui::parts::moves::still(STANDS.get()) }
pub fn moving() -> bool { MOVING.load(std::sync::atomic::Ordering::Relaxed) }
pub fn set_moving(on: bool) { MOVING.store(on, std::sync::atomic::Ordering::Relaxed) }

/// Tools with a part in the check, by their id in Settings › Tools.
pub(crate) const BOSS_RUNS: &str = "boss-runs";
pub(crate) const STACKED_DECKS: &str = "stacked-decks";
pub(crate) const WICKERMAN: &str = "wickerman";
pub const TOOLS: [&str; 3] = [BOSS_RUNS, STACKED_DECKS, WICKERMAN];
/// The ones switched off: their part of the check doesn't show.
static OFF: std::sync::Mutex<Vec<&'static str>> = std::sync::Mutex::new(vec![]);
pub(crate) fn tool_on(id: &str) -> bool { !OFF.lock().unwrap_or_else(|e| e.into_inner()).contains(&id) }
/// True: that's news.
pub fn set_off(off: Vec<&'static str>) -> bool { let mut now = OFF.lock().unwrap_or_else(|e| e.into_inner()); let news = *now != off; *now = off; news }
