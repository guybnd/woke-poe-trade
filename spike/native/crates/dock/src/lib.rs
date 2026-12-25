//! The dock over the game: the row of tools, its menus and All tools.
//! Drawn after tab-bar/TabBar.vue; what it does to the settings is woke-settings'.
use gpui::*;
use gpui::prelude::FluentBuilder as _;
use serde_json::{Value, json};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;
use woke_settings::help::Welcome;
use woke_settings::dock::{BELOW_BUFFS, Edge, Entry, Gone, SIZES, State, Tab, drop_edge, move_pin, step_size};
use woke_settings::Settings;
use woke_net::prices::{book::PriceBook, search::{Group, Names}, units::{PriceUnit, Rates, group_amount}};
use woke_ui::art::{self, Set};
use woke_ui::text_input::{Field, FieldEvent};
use woke_ui::places::Placed as _;
use woke_ui::theme::*;
use woke_ui::widgets::{Act, picture, picture_or, tip, tip_acts};

mod launcher;
mod menus;
mod welcome;
#[cfg(test)]
mod tests;
pub mod play;

const PANEL: Rgba = ca(0x0a0806, 0.96);
const PANEL_3: Rgba = c(0x29241d);
const SLOT_LINE: Rgba = ca(0xa8884f, 0.6);
const DRAG_FROM: f32 = 5.;
/// Its icon opens the search that replaced it.
const OLD_SEARCH: &str = "item-search";
const UNDO: Duration = Duration::from_secs(10);

/// The dock and the window behind it work on one copy of the settings.
pub type Shared = Rc<RefCell<Settings>>;

pub enum DockEvent {
    /// The settings changed: save them, and set the hotkeys again.
    Changed,
    Open { id: i64, kind: String },
    Close { id: i64, kind: String },
    /// An item was pasted: check its price.
    Paste(String),
    /// Something with no window of its own: its page in the settings.
    Settings(String),
    /// Search opens on this, or empty.
    Search(String),
    /// The mouse is on a tool's icon.
    Near(String),
    /// Opened by hand: its key is worth a word, "Next time: Alt + G".
    Peek { id: i64, kind: String },
    /// For the page: a look it keeps.
    Page(Value),
}
/// How a priced item looks: the picture's address, and its tooltip.
pub struct ItemLook { pub icon: String, pub tip: Rc<dyn Fn(&mut Window, &mut App) -> AnyView> }
/// Copied text as the game's own copy of an item; none when it isn't one.
pub type ReadsItem = Rc<dyn Fn(&str) -> Option<String>>;
pub type Items = Rc<dyn Fn(&Group) -> Option<ItemLook>>;
/// The theme and UI size of every tool, which the page keeps.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Looks { poe2: bool, size: i64 }

impl EventEmitter<DockEvent> for Dock {}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Popup { Launcher, Layout, Menu(i64) }

struct Tip { name: SharedString, open: bool, keys: Option<String>, at: Bounds<Pixels> }
enum Drag {
    Rail { from: Point<Pixels>, start: Point<Pixels>, moving: bool },
    Pin { id: i64, from: Point<Pixels>, now: Point<Pixels>, at: usize, moving: bool },
}
/// Where the dock goes once its new shape has been laid out.
struct Reshape { x: f64, y: f64, right: bool, bottom: bool }

pub struct Dock {
    settings: Shared,
    rail: Rc<Cell<Bounds<Pixels>>>,
    /// The pinned tools' places, for a drag along the row.
    cells: Rc<RefCell<Vec<Bounds<Pixels>>>>,
    popup: Option<(Popup, Point<Pixels>)>,
    popup_size: Rc<Cell<Size<Pixels>>>,
    /// Where the open one was drawn.
    popup_spot: Rc<Cell<Bounds<Pixels>>>,
    tip: Option<Tip>,
    over: bool,
    drag: Option<Drag>,
    /// The button came up at a drag's end: not a click.
    dragged: bool,
    reshape: Option<Reshape>,
    find: Entity<Field>,
    name: Entity<Field>,
    renaming: bool,
    lit: Option<Entry>,
    /// What's new in the tool under the mouse. Shown counts as read, so it's kept here.
    lit_news: Option<&'static str>,
    book: Option<Arc<PriceBook>>,
    items: Option<Items>,
    reads: Option<ReadsItem>,
    /// Every priced name, read once All tools opens and kept while the overlay is up.
    names: Option<Names>,
    _names: Option<Task<()>>,
    priced: Vec<Group>,
    looks: Option<Looks>,
    /// Where the buttons named for a new player are.
    marks: Rc<RefCell<HashMap<&'static str, Bounds<Pixels>>>>,
    /// The welcome card was up since the overlay opened: the names wait for the next time.
    carded: bool,
    /// Only the welcome card's title shows.
    folded: bool,
    labelled: bool,
    /// Opened with Enter: no word about its key.
    quiet: bool,
    /// The window that hides all others now: another's icon brings that one, open or not.
    pub alone: Option<i64>,
    undo: Option<(SharedString, Vec<Gone>, std::time::Instant)>,
    _undo: Option<Task<()>>,
    scroll: ScrollHandle,
    _fields: [Subscription; 2],
}

/// Font Awesome's signs the tools use. A window's own sign that isn't here shows a plain window.
pub fn glyph(name: &str) -> char {
    match name {
        "fa-chart-line" => '\u{f201}', "fa-recycle" => '\u{f1b8}', "fa-hammer" => '\u{f6e3}', "fa-gem" => '\u{f3a5}', "fa-layer-group" => '\u{f5fd}',
        "fa-chart-bar" => '\u{f080}', "fa-bone" => '\u{f5d7}', "fa-eye" => '\u{f06e}', "fa-skull" => '\u{f54c}', "fa-map" => '\u{f279}', "fa-flask" => '\u{f0c3}',
        "fa-filter" => '\u{f0b0}', "fa-globe" => '\u{f0ac}', "fa-puzzle-piece" => '\u{f12e}', "fa-route" => '\u{f4d7}', "fa-stopwatch" => '\u{f2f2}',
        "fa-dungeon" => '\u{f6d9}', "fa-trophy" => '\u{f091}', "fa-diagram-project" => '\u{f542}', "fa-search-dollar" => '\u{f688}', "fa-handshake" => '\u{f2b5}',
        "fa-circle-nodes" => '\u{e4e2}', "fa-search" => '\u{f002}', "fa-cog" => '\u{f013}', "fa-scale-balanced" => '\u{f24e}',
        "fa-adjust" => '\u{f042}', "fa-exclamation" => '!', "fa-gift" => '\u{f06b}', "fa-bolt" => '\u{f0e7}', "fa-thumbtack" => '\u{f08d}', "fa-thumbtack-slash" => '\u{e68f}', "fa-external-link-alt" => '\u{f35d}',
        "fa-redo" => '\u{f01e}', "fa-plus" => '+', "fa-copy" => '\u{f0c5}', "fa-keyboard" => '\u{f11c}', "fa-gamepad" => '\u{f11b}', "fa-expand-alt" => '\u{f424}', "fa-check" => '\u{f00c}',
        "fa-bell-slash" => '\u{f1f6}', "fa-bell" => '\u{f0f3}', "fa-power-off" => '\u{f011}', "fa-times" => '\u{f00d}', "fa-exclamation-triangle" => '\u{f071}', "fa-chevron-right" => '\u{f054}',
        "fa-grip-vertical" => '\u{f58e}', "fa-sync-alt" => '\u{f2f1}', "fa-pause" => '\u{f04c}', "fa-play" => '\u{f04b}', "fa-stop" => '\u{f04d}', "fa-circle" => '\u{f111}', "fa-coins" => '\u{f51e}',
        "fa-clock" => '\u{f017}', "fa-border-none" => '\u{f850}', "fa-file-export" => '\u{f56e}', "fa-tree" => '\u{f1bb}', "fa-arrow-left" => '\u{f060}', "fa-arrow-right" => '\u{f061}',
        "fa-anchor" => '\u{f13d}', "fa-angle-double-left" => '\u{f100}', "fa-angle-double-right" => '\u{f101}', "fa-angle-down" => '\u{f107}',
        "fa-angle-right" => '\u{f105}', "fa-archway" => '\u{f557}', "fa-arrow-circle-up" => '\u{f0aa}', "fa-arrow-down" => '\u{f063}',
        "fa-arrow-down-wide-short" => '\u{f160}', "fa-arrow-trend-down" => '\u{e097}', "fa-arrow-up" => '\u{f062}', "fa-arrow-up-right-from-square" => '\u{f08e}',
        "fa-arrows-alt" => '\u{f0b2}', "fa-arrows-alt-h" => '\u{f337}', "fa-arrows-rotate" => '\u{f021}', "fa-balance-scale" => '\u{f24e}', "fa-ban" => '\u{f05e}',
        "fa-biohazard" => '\u{f780}', "fa-bomb" => '\u{f1e2}', "fa-book" => '\u{f02d}', "fa-book-open" => '\u{f518}', "fa-bookmark" => '\u{f02e}', "fa-box" => '\u{f466}',
        "fa-box-archive" => '\u{f187}', "fa-box-open" => '\u{f49e}', "fa-broom" => '\u{f51a}', "fa-bug" => '\u{f188}', "fa-calculator" => '\u{f1ec}',
        "fa-calendar-day" => '\u{f783}', "fa-campground" => '\u{f6bb}', "fa-caret-down" => '\u{f0d7}', "fa-caret-right" => '\u{f0da}', "fa-caret-up" => '\u{f0d8}',
        "fa-check-circle" => '\u{f058}', "fa-check-double" => '\u{f560}', "fa-check-square" => '\u{f14a}', "fa-chess-rook" => '\u{f447}', "fa-chevron-down" => '\u{f078}',
        "fa-chevron-left" => '\u{f053}', "fa-chevron-up" => '\u{f077}', "fa-child" => '\u{f1ae}', "fa-circle-dot" => '\u{f192}', "fa-circle-minus" => '\u{f056}',
        "fa-circle-notch" => '\u{f1ce}', "fa-circle-plus" => '\u{f055}', "fa-circle-question" => '\u{f059}', "fa-clock-rotate-left" => '\u{f1da}',
        "fa-clone" => '\u{f24d}', "fa-cloud" => '\u{f0c2}', "fa-columns" => '\u{f0db}', "fa-comment-dots" => '\u{f4ad}', "fa-compass" => '\u{f14e}',
        "fa-compress" => '\u{f066}', "fa-compress-alt" => '\u{f422}', "fa-compress-arrows-alt" => '\u{f78c}', "fa-crown" => '\u{f521}', "fa-cube" => '\u{f1b2}',
        "fa-cut" => '\u{f0c4}', "fa-database" => '\u{f1c0}', "fa-dharmachakra" => '\u{f655}', "fa-dice" => '\u{f522}', "fa-dice-one" => '\u{f525}',
        "fa-dice-three" => '\u{f527}', "fa-dice-two" => '\u{f528}', "fa-dna" => '\u{f471}', "fa-door-closed" => '\u{f52a}', "fa-door-open" => '\u{f52b}',
        "fa-dot-circle" => '\u{f192}', "fa-download" => '\u{f019}', "fa-dragon" => '\u{f6d5}', "fa-droplet" => '\u{f043}', "fa-egg" => '\u{f7fb}',
        "fa-ellipsis-h" => '\u{f141}', "fa-ellipsis-vertical" => '\u{f142}', "fa-eraser" => '\u{f12d}', "fa-exchange-alt" => '\u{f362}',
        "fa-exclamation-circle" => '\u{f06a}', "fa-eye-slash" => '\u{f070}', "fa-feather" => '\u{f52d}', "fa-file-code" => '\u{f1c9}', "fa-file-csv" => '\u{f6dd}',
        "fa-file-import" => '\u{f56f}', "fa-file-lines" => '\u{f15c}', "fa-fire" => '\u{f06d}', "fa-flag" => '\u{f024}', "fa-flag-checkered" => '\u{f11e}',
        "fa-flask-vial" => '\u{e4f3}', "fa-folder" => '\u{f07b}', "fa-folder-open" => '\u{f07c}', "fa-folder-plus" => '\u{f65e}', "fa-font" => '\u{f031}',
        "fa-gear" => '\u{f013}', "fa-gopuram" => '\u{f664}', "fa-grip-lines" => '\u{f7a4}', "fa-hand-paper" => '\u{f256}', "fa-heart" => '\u{f004}',
        "fa-helmet-safety" => '\u{f807}', "fa-history" => '\u{f1da}', "fa-home" => '\u{f015}', "fa-hourglass-end" => '\u{f253}', "fa-hourglass-half" => '\u{f252}',
        "fa-i-cursor" => '\u{f246}', "fa-image" => '\u{f03e}', "fa-info-circle" => '\u{f05a}', "fa-key" => '\u{f084}', "fa-khanda" => '\u{f66d}',
        "fa-level-up-alt" => '\u{f3bf}', "fa-life-ring" => '\u{f1cd}', "fa-link" => '\u{f0c1}', "fa-list" => '\u{f03a}', "fa-list-check" => '\u{f0ae}',
        "fa-list-ul" => '\u{f0ca}', "fa-lock" => '\u{f023}', "fa-long-arrow-alt-right" => '\u{f30b}', "fa-low-vision" => '\u{f2a8}', "fa-magnifying-glass" => '\u{f002}',
        "fa-magnifying-glass-chart" => '\u{e522}', "fa-magnifying-glass-dollar" => '\u{f688}', "fa-magnifying-glass-plus" => '\u{f00e}',
        "fa-map-location-dot" => '\u{f5a0}', "fa-map-marked-alt" => '\u{f5a0}', "fa-mask" => '\u{f6fa}', "fa-minus" => '\u{f068}', "fa-minus-square" => '\u{f146}',
        "fa-mitten" => '\u{f7b5}', "fa-moon" => '\u{f186}', "fa-mountain" => '\u{f6fc}', "fa-mouse" => '\u{f8cc}', "fa-mouse-pointer" => '\u{f245}',
        "fa-music" => '\u{f001}', "fa-paint-brush" => '\u{f1fc}', "fa-paintbrush" => '\u{f1fc}', "fa-palette" => '\u{f53f}', "fa-paste" => '\u{f0ea}',
        "fa-pause-circle" => '\u{f28b}', "fa-paw" => '\u{f1b0}', "fa-pen" => '\u{f304}', "fa-percent" => '\u{25}', "fa-place-of-worship" => '\u{f67f}',
        "fa-plus-circle" => '\u{f055}', "fa-plus-minus" => '\u{e43c}', "fa-project-diagram" => '\u{f542}', "fa-question" => '\u{3f}', "fa-question-circle" => '\u{f059}',
        "fa-random" => '\u{f074}', "fa-ranking-star" => '\u{e561}', "fa-receipt" => '\u{f543}', "fa-reply" => '\u{f3e5}', "fa-right-left" => '\u{f362}',
        "fa-ring" => '\u{f70b}', "fa-rotate-left" => '\u{f2ea}', "fa-rotate-right" => '\u{f2f9}', "fa-running" => '\u{f70c}', "fa-save" => '\u{f0c7}',
        "fa-scissors" => '\u{f0c4}', "fa-scroll" => '\u{f70e}', "fa-search-minus" => '\u{f010}', "fa-search-plus" => '\u{f00e}', "fa-seedling" => '\u{f4d8}',
        "fa-share-alt" => '\u{f1e0}', "fa-share-from-square" => '\u{f14d}', "fa-share-square" => '\u{f14d}', "fa-shield-alt" => '\u{f3ed}',
        "fa-shield-halved" => '\u{f3ed}', "fa-ship" => '\u{f21a}', "fa-shirt" => '\u{f553}', "fa-shoe-prints" => '\u{f54b}', "fa-shuffle" => '\u{f074}',
        "fa-signal" => '\u{f012}', "fa-sitemap" => '\u{f0e8}', "fa-skull-crossbones" => '\u{f714}', "fa-sliders" => '\u{f1de}', "fa-sliders-h" => '\u{f1de}',
        "fa-sort-alpha-down" => '\u{f15d}', "fa-sort-amount-down" => '\u{f160}', "fa-sort-numeric-up" => '\u{f163}', "fa-spinner" => '\u{f110}',
        "fa-square" => '\u{f0c8}', "fa-square-check" => '\u{f14a}', "fa-star" => '\u{f005}', "fa-step-backward" => '\u{f048}', "fa-step-forward" => '\u{f051}',
        "fa-store" => '\u{f54e}', "fa-sun" => '\u{f185}', "fa-sync" => '\u{f021}', "fa-table" => '\u{f0ce}', "fa-table-cells-large" => '\u{f009}',
        "fa-tablet-alt" => '\u{f3fa}', "fa-tachometer-alt" => '\u{f625}', "fa-tag" => '\u{f02b}', "fa-tags" => '\u{f02c}', "fa-th" => '\u{f00a}',
        "fa-th-large" => '\u{f009}', "fa-tint" => '\u{f043}', "fa-toggle-off" => '\u{f204}', "fa-toggle-on" => '\u{f205}', "fa-trash" => '\u{f1f8}',
        "fa-trash-alt" => '\u{f2ed}', "fa-tshirt" => '\u{f553}', "fa-undo" => '\u{f0e2}', "fa-unlink" => '\u{f127}', "fa-unlock" => '\u{f09c}',
        "fa-up-right-from-square" => '\u{f35d}', "fa-user" => '\u{f007}', "fa-user-check" => '\u{f4fc}', "fa-user-secret" => '\u{f21b}', "fa-users" => '\u{f0c0}',
        "fa-vault" => '\u{e2c5}', "fa-vector-square" => '\u{f5cb}', "fa-vial" => '\u{f492}', "fa-volume-up" => '\u{f028}', "fa-wand-sparkles" => '\u{f72b}',
        "fa-wave-square" => '\u{f83e}', "fa-weight-hanging" => '\u{f5cd}', "fa-window-close" => '\u{f410}', "fa-window-maximize" => '\u{f2d0}', "fa-xmark" => '\u{f00d}',
        _ => '\u{f2d0}',
    }
}

/// The dock's own frame is thinner than a pop-up's.
const EDGE: f32 = 4.;
/// Text on a pop-up is a shade lighter than elsewhere.
pub(crate) const DIM: Rgba = c(0xbcae95);
pub(crate) const FAINT: Rgba = c(0x8d7e67);
/// The pop-ups' ground and shadow; the frame is `edge` wide.
pub(crate) fn sheet(set: Set, edge: f32, z: f32) -> Div {
    div().absolute().inset_0()
        .shadow(vec![shadow(0., 0., 0., 1., c(0), false), shadow(0., 8., 24., 0., ca(0, 0.7), false)])
        .child(canvas(|_, _, _| (), move |b, _, w, _| art::sheet(w, set, b, edge, z)).absolute().inset_0())
        .child(div().absolute().inset(px(edge)).shadow(vec![shadow(0., 0., 12. * z, 2. * z, ca(0, 0.45), true)]))
}

/// The game's own button: carved ends, a stretched middle, lit under the mouse.
pub(crate) fn plate(set: Set, id: impl Into<ElementId>, words: impl Into<SharedString>) -> Stateful<Div> {
    let (slice, end, ink) = if set == Set::Poe2 { (30., 20., c(0xe3cf9e)) } else { (21., 16., c(0xf1c48c)) };
    div().placed(id).relative().flex().flex_none().items_center().h(woke_ui::look::row_height()).px(px(end + 4.)).label(MD).text_color(ink).cursor_pointer().hover(|s| s.text_color(c(0xfff3d6)))
        .child(canvas(|_, _, _| (), move |b, _, w, _| {
            let lit = b.contains(&w.mouse_position());
            if let Some(img) = set.get(if lit { "button-hover" } else { "button" }) { art::plate(w, &img, b, slice, end) }
        }).absolute().inset_0())
        .child(div().relative().child(words.into()))
}

/// A plain sign keeps its text size beside bigger pictures.
fn tool_icon(art: Option<&str>, sign: &str, size: f32, sign_size: f32) -> AnyElement {
    let code = glyph(sign);
    let drawn = move || div().size(px(size)).flex().items_center().justify_center().child(icon(code, px(sign_size))).into_any_element();
    match art { Some(a) => picture_or(a, size, drawn), None => drawn() }
}

/// The player's unit for this game, as ui/price-unit.ts: PoE 2 falls back on its older pick.
pub(crate) fn price_unit(s: &Settings) -> PriceUnit {
    let woke = &s.value["woke"];
    match woke["priceUnit"][if s.poe2() { "poe2" } else { "poe1" }].as_str() {
        Some("chaos") => PriceUnit::Chaos,
        Some("div") => PriceUnit::Divine,
        Some("ex") => PriceUnit::Exalt,
        _ if woke["poe2"]["smallUnit"] == "chaos" => PriceUnit::Chaos,
        _ => PriceUnit::Exalt,
    }
}

/// A price as `Rates` words it, with the coins' pictures: "45 c", "1 div / 12,000".
pub(crate) fn price(text: &str, poe2: bool, z: f32) -> Div {
    let coin = |unit: &str| {
        let coin = match unit { "div" => "divine.png", "ex" => "exa.png", _ => "chaos.png" };
        let own = format!("poe2/{coin}");
        picture(if poe2 && art::image(&own).is_some() { &own } else { coin }, 16. * z)
    };
    let d = div().flex().items_center().gap(px(3. * z)).num(px(13. * z)).whitespace_nowrap();
    if let Some((one, many)) = text.split_once(" div / ") { return d.child(one.to_string()).child(coin("div")).child(format!("/ {many}")) }
    let (n, unit) = text.rsplit_once(' ').unwrap_or((text, "c"));
    d.child(group_amount(n)).child(coin(unit))
}

/// Keys as caps: "Alt + M".
pub fn caps(keys: &str, z: f32) -> Div {
    div().flex().gap(px(3. * z)).children(keys.split(" + ").map(|k| {
        div().num(XS * z).line_height(px(14. * z)).px(px(5. * z)).border_1().border_b_2().border_color(LINE_STRONG).rounded(px(2.)).text_color(FG).flex().items_center().gap(px(3. * z))
            .children(k.eq_ignore_ascii_case("wheel").then(|| div().relative().w(px(9. * z)).h(px(12. * z)).rounded(px(4. * z)).border_1().border_color(Rgba { a: 0.75, ..FG })
                .child(div().absolute().left(px(2.5 * z)).top(px(1.5 * z)).w(px(2. * z)).h(px(3. * z)).rounded(px(1. * z)).bg(ACCENT))))
            .child(k.to_string())
    }))
}

impl Dock {
    pub fn new(settings: Shared, window: &mut Window, cx: &mut Context<Self>) -> Dock {
        let find = cx.new(|cx| { let mut f = Field::new("Find a tool or an item, or paste an item (Ctrl V)", window, cx); f.hint = DIM.into(); f });
        let name = cx.new(|cx| Field::new("Tool name", window, cx));
        let on_find = cx.subscribe_in(&find, window, |this: &mut Dock, _, e: &FieldEvent, _, cx| match e {
            FieldEvent::Changed => this.typed(cx),
            FieldEvent::Submit => this.open_first(cx),
            _ => {}
        });
        let on_name = cx.subscribe_in(&name, window, |this: &mut Dock, _, e: &FieldEvent, _, cx| if matches!(e, FieldEvent::Submit) { this.rename(cx) });
        Dock {
            settings, rail: Rc::default(), cells: Rc::default(), popup: None, popup_size: Rc::default(), popup_spot: Rc::default(), tip: None, over: false, drag: None, dragged: false,
            reshape: None, find, name, renaming: false, lit: None, lit_news: None, undo: None, _undo: None, scroll: ScrollHandle::new(), _fields: [on_find, on_name],
            book: None, items: None, reads: None, names: None, _names: None, priced: vec![], looks: None, marks: Rc::default(), carded: false, folded: false, labelled: false, quiet: false, alone: None,
        }
    }

    /// The overlay lost the keyboard: nothing stays open or half dragged.
    pub fn rest(&mut self, cx: &mut Context<Self>) {
        (self.popup, self.tip, self.drag, self.over, self.renaming) = (None, None, None, false, false);
        (self.names, self._names, self.carded) = (None, None, false);
        self.priced.clear();
        if std::mem::take(&mut self.labelled) { self.change(cx, |s| s.labels_shown()) }
        cx.notify();
    }
    pub fn stands_right(&self, window: &Window) -> bool { self.on_right(window.viewport_size()) }
    pub fn has_popup(&self) -> bool { self.popup.is_some() }
    /// The browser window of the other tools stays out of its way.
    pub fn popup_at(&self) -> Option<Bounds<Pixels>> { self.popup.map(|_| self.popup_spot.get()).filter(|b| b.size.width > px(0.)) }
    pub fn close_popup(&mut self, cx: &mut Context<Self>) { self.popup = None; self.renaming = false; cx.notify() }
    /// For pictures: a pop-up as a click opens it.
    pub fn show(&mut self, popup: Popup, at: Point<Pixels>, window: &mut Window, cx: &mut Context<Self>) { self.open_popup(popup, at, window, cx) }

    fn change(&mut self, cx: &mut Context<Self>, f: impl FnOnce(&mut Settings)) {
        f(&mut self.settings.borrow_mut());
        cx.emit(DockEvent::Changed);
        cx.notify();
    }
    fn set(&self) -> Set { woke_ui::look::art(self.settings.borrow().poe2()) }

    fn open_popup(&mut self, popup: Popup, at: Point<Pixels>, window: &mut Window, cx: &mut Context<Self>) {
        (self.popup, self.tip, self.renaming, self.lit, self.lit_news) = (Some((popup, at)), None, false, None, None);
        if popup == Popup::Launcher {
            self.find.update(cx, |f, cx| f.set("", cx));
            let focus = self.find.focus_handle(cx);
            window.focus(&focus, cx);
            self.priced.clear();
            self.read_names(cx);
        }
        cx.notify();
    }
    /// Prices for the find box, and how the items look.
    pub fn prices(&mut self, book: Option<Arc<PriceBook>>, items: Option<Items>, cx: &mut Context<Self>) {
        (self.book, self.items, self.names, self._names) = (book, items, None, None);
        if matches!(self.popup, Some((Popup::Launcher, _))) { self.read_names(cx) }
    }
    /// How pasted text is read as an item, once the game's data is there.
    pub fn reads(&mut self, by: Option<ReadsItem>) { self.reads = by }
    /// What the page says of the look it keeps.
    pub fn page_looks(&mut self, v: &Value, cx: &mut Context<Self>) {
        let (Some(art), Some(size)) = (v["art"].as_str(), v["size"].as_i64()) else { return };
        let now = Some(Looks { poe2: art == "poe2", size });
        if std::mem::replace(&mut self.looks, now) != now { cx.notify() }
    }
    fn search(&mut self, text: &str, cx: &mut Context<Self>) {
        (self.tip, self.dragged) = (None, false);
        self.close_popup(cx);
        cx.emit(DockEvent::Search(text.into()));
    }
    /// A tool opened by hand: the welcome card has done its job.
    fn found_a_tool(&mut self, cx: &mut Context<Self>) {
        if self.settings.borrow().welcome() == Some(Welcome::Card) { self.change(cx, |s| s.end_welcome()) }
    }

    /// A click on a tool's icon: its window opens, or shuts.
    fn toggle(&mut self, tab: &Tab, cx: &mut Context<Self>) {
        self.tip = None;
        if std::mem::take(&mut self.dragged) { return }
        if tab.kind == OLD_SEARCH { return self.search("", cx) }
        let (id, kind, open) = (tab.id, tab.kind.clone(), !tab.open || self.alone.is_some_and(|a| a != tab.id));
        self.change(cx, |s| s.set_open(id, open));
        if !open { return cx.emit(DockEvent::Close { id, kind }) }
        cx.emit(DockEvent::Open { id, kind: kind.clone() });
        if !self.quiet { cx.emit(DockEvent::Peek { id, kind }) }
        if !tab.icon_only { self.found_a_tool(cx) }
    }
    /// Puts a tool on the overlay if it isn't yet, and opens it.
    fn place(&mut self, kind: &str, cx: &mut Context<Self>) {
        self.tip = None;
        let mut id = 0;
        self.change(cx, |s| { id = s.place(kind); s.set_open(id, true) });
        cx.emit(DockEvent::Open { id, kind: kind.into() });
        self.found_a_tool(cx);
    }

    // ---- where it stands ----

    /// Its top left corner. The saved place can be any of nine points of it.
    fn corner(&self, screen: Size<Pixels>) -> Point<Pixels> {
        let s = self.settings.borrow();
        let a = &s.menu()["anchor"];
        let (pos, size) = (a["pos"].as_str().unwrap_or("tl"), self.rail.get().size);
        let at = |v: &str| a[v].as_f64().unwrap_or(0.) as f32 / 100.;
        let back = |end: bool, middle: bool, len: Pixels| if end { len } else if middle { len / 2. } else { px(0.) };
        point(
            screen.width * at("x") - back(pos.ends_with('r'), pos.ends_with('c'), size.width),
            screen.height * at("y") - back(pos.starts_with('b'), pos.starts_with('c'), size.height),
        )
    }
    fn on_right(&self, screen: Size<Pixels>) -> bool { self.rail.get().center().x > screen.width / 2. }

    /// The dock's new shape, kept against the edges it was on.
    fn reshape(&mut self, place: Reshape, cx: &mut Context<Self>, f: impl FnOnce(&mut Settings)) {
        self.change(cx, f);
        self.reshape = Some(place);
    }
    fn set_size(&mut self, size: &'static str, window: &Window, cx: &mut Context<Self>) {
        if size == self.settings.borrow().dock_size() { return }
        let (r, w) = (self.rail.get(), window.viewport_size());
        let place = Reshape {
            x: (r.left() / w.width) as f64, y: (r.top() / w.height) as f64,
            right: r.left() > w.width / 2. && r.right() >= w.width - px(2.), bottom: r.top() > w.height / 2. && r.bottom() >= w.height - px(2.),
        };
        self.reshape(place, cx, |s| s.set_dock_size(size));
    }
    fn set_flat(&mut self, flat: bool, window: &Window, cx: &mut Context<Self>) {
        let (r, w) = (self.rail.get(), window.viewport_size());
        self.reshape(Reshape { x: (r.left() / w.width) as f64, y: (r.top() / w.height) as f64, right: false, bottom: false }, cx, |s| s.set_dock_flat(flat));
    }
    /// Laid out: a dock that changed shape is put where it belongs, on screen.
    fn measured(&mut self, screen: Size<Pixels>, cx: &mut Context<Self>) {
        if let Some(p) = self.reshape.take() {
            let n = self.rail.get().size;
            let fit = |at: f64, end: bool, len: Pixels, room: Pixels| {
                let most = f64::from(f32::from(room - len));
                (if end { most } else { (at * f64::from(f32::from(room))).min(most) }).max(0.) / f64::from(f32::from(room)) * 100.
            };
            let (x, y) = (fit(p.x, p.right, n.width, screen.width), fit(p.y, p.bottom, n.height, screen.height));
            self.change(cx, |s| s.set_dock_place(x, y));
        }
        cx.notify();
    }

    // ---- dragging ----

    fn drag_to(&mut self, at: Point<Pixels>, screen: Size<Pixels>, cx: &mut Context<Self>) {
        let far = |from: Point<Pixels>| f32::from(at.x - from.x).hypot(f32::from(at.y - from.y)) >= DRAG_FROM;
        let (size, flat) = (self.rail.get().size, self.settings.borrow().dock_flat());
        match &mut self.drag {
            Some(Drag::Rail { from, start, moving }) => {
                if !*moving && !far(*from) { return }
                *moving = true;
                let keep = |v: Pixels, len: Pixels, room: Pixels| (v.min(room - len).max(px(0.)) / room) as f64 * 100.;
                let to = *start + (at - *from);
                self.settings.borrow_mut().set_dock_place(keep(to.x, size.width, screen.width), keep(to.y, size.height, screen.height));
                self.tip = None;
            }
            Some(Drag::Pin { from, now, at: place, moving, .. }) => {
                if !*moving && !far(*from) { return }
                (*moving, *now) = (true, at);
                *place = self.cells.borrow().iter().filter(|c| if flat { c.center().x < at.x } else { c.center().y < at.y }).count();
                self.tip = None;
            }
            None => return,
        }
        cx.notify();
    }
    fn drop(&mut self, at: Point<Pixels>, window: &Window, cx: &mut Context<Self>) {
        let screen = window.viewport_size();
        match self.drag.take() {
            Some(Drag::Rail { moving: true, .. }) => {
                let real = |v: Pixels| f64::from(f32::from(v));
                let flat = self.settings.borrow().dock_flat();
                let edge = drop_edge(real(at.x), real(at.y), real(screen.width), real(screen.height));
                // Against an edge it turns to lie along it, under the game's buffs.
                match edge.filter(|e| matches!(e, Edge::Top | Edge::Bottom) != flat) {
                    None => self.change(cx, |_| ()),
                    Some(e) => {
                        let (r, below) = (self.rail.get(), BELOW_BUFFS / 100.);
                        let x = (r.left() / screen.width) as f64;
                        let place = match e {
                            Edge::Top => Reshape { x, y: below, right: false, bottom: false },
                            Edge::Bottom => Reshape { x, y: 1., right: false, bottom: true },
                            Edge::Left => Reshape { x: 0., y: below, right: false, bottom: false },
                            Edge::Right => Reshape { x: 1., y: below, right: true, bottom: false },
                        };
                        self.reshape(place, cx, |s| s.set_dock_flat(!flat));
                    }
                }
            }
            Some(Drag::Pin { id, at, moving: true, .. }) => {
                self.dragged = true;
                self.change(cx, |s| {
                    let shown: Vec<i64> = s.rail().pins.iter().map(|t| t.id).collect();
                    s.set_pinned(move_pin(&s.pinned(), &shown, id, at));
                });
            }
            _ => {}
        }
        cx.notify();
    }
    /// Hears the mouse everywhere while something is dragged.
    fn ears(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        self.drag.as_ref()?;
        let me = cx.entity();
        Some(canvas(|_, _, _| (), move |_, _, w, _| {
            let it = me.clone();
            w.on_mouse_event(move |e: &MouseMoveEvent, phase, w, cx| if phase.capture() {
                let held = e.pressed_button == Some(MouseButton::Left);
                it.update(cx, |this, cx| if held { this.drag_to(e.position, w.viewport_size(), cx) } else { this.drop(e.position, w, cx) });
            });
            w.on_mouse_event(move |e: &MouseUpEvent, phase, w, cx| if phase.capture() { me.update(cx, |this, cx| this.drop(e.position, w, cx)) });
        }).absolute().top_0().left_0().size_full().into_any_element())
    }

    // ---- the row ----

    /// The game's own bag slot, smoked; copper light in one that's open.
    fn slot(&self, id: impl Into<ElementId>, lit: bool, z: f32) -> Stateful<Div> {
        let set = self.set();
        let ring = |line: Rgba| vec![shadow(0., 0., 0., 1., ca(0, 0.7), false), shadow(0., 0., 0., 1., line, true)];
        let mut edge = ring(if lit { c(0xa8834c) } else { SLOT_LINE });
        if lit { edge.push(shadow(0., 0., 12. * z, 0., ca(0xd6a050, 0.45), true)) }
        div().placed(id).relative().flex_none().size(px(34. * z)).flex().items_center().justify_center().cursor_pointer()
            .bg(ca(0x18110a, 0.45)).shadow(edge).text_color(if lit { c(0xfff3d6) } else { c(0xa38d6d) }).hover(|s| s.text_color(c(0xe7d3a8)))
            .child(div().absolute().inset_0().opacity(if lit { 0.75 } else { 0.5 }).child(
                canvas(|_, _, _| (), move |b, _, w, _| if let Some(img) = set.get("slot") { art::whole(w, &img, b) }).size_full()))
    }
    fn named(&self, d: Stateful<Div>, name: impl Into<SharedString>, open: bool, keys: Option<String>, cx: &mut Context<Self>) -> Stateful<Div> {
        let (name, place) = (name.into(), Rc::new(Cell::new(Bounds::default())));
        let seen = place.clone();
        d.child(canvas(move |b, _, _| seen.set(b), |_, _, _, _| ()).absolute().inset_0())
            .on_hover(cx.listener(move |this, over: &bool, _, cx| {
                this.tip = (*over && this.popup.is_none()).then(|| Tip { name: name.clone(), open, keys: keys.clone(), at: place.get() });
                cx.notify();
            }))
    }
    fn marked(&self, d: Stateful<Div>, name: &'static str) -> Stateful<Div> {
        let marks = self.marks.clone();
        d.child(canvas(move |b, _, _| { marks.borrow_mut().insert(name, b); }, |_, _, _, _| ()).absolute().inset_0())
    }
    fn tab_slot(&self, t: &Tab, z: f32, cx: &mut Context<Self>) -> Stateful<Div> {
        let (tab, id) = (t.clone(), t.id);
        let d = self.slot(("tool", id as u64), t.open, z).child(div().relative().child(tool_icon(t.art.as_deref(), &t.icon, 20. * z, 15. * z)))
            .on_click(cx.listener(move |this, _, _, cx| this.toggle(&tab, cx)))
            .on_mouse_down(MouseButton::Right, cx.listener(move |this, e: &MouseDownEvent, w, cx| { cx.stop_propagation(); this.open_popup(Popup::Menu(id), e.position, w, cx) }));
        let d = match t.kind.as_str() { "settings" => self.marked(d, "Settings"), OLD_SEARCH => self.marked(d, "Search"), _ => d };
        let kind = t.kind.clone();
        // An element hears of the mouse once, so this is beside what shows its name.
        let near = div().id(("near", id as u64)).absolute().inset_0().on_hover(cx.listener(move |_, over: &bool, _, cx| if *over { cx.emit(DockEvent::Near(kind.clone())) }));
        self.named(d.child(near), t.name.clone(), t.open, t.hotkey.clone(), cx)
    }

    fn row(&mut self, screen: Size<Pixels>, cx: &mut Context<Self>) -> AnyElement {
        let (rail, flat, z, mark, room) = {
            let s = self.settings.borrow();
            let mark = s.value["appIcon"].as_str().unwrap_or("eternal-orb").to_string();
            let a = &s.menu()["anchor"];
            let (pos, x, y) = (a["pos"].as_str().unwrap_or("tl"), a["x"].as_f64().unwrap_or(0.) as f32, a["y"].as_f64().unwrap_or(0.) as f32);
            let left = |start: bool, end: bool, v: f32| if start { 100. - v } else if end { v } else { 2. * v.min(100. - v) };
            let room = (left(pos.ends_with('l'), pos.ends_with('r'), x), left(pos.starts_with('t'), pos.starts_with('b'), y));
            (s.rail(), s.dock_flat(), s.dock_zoom(), mark, room)
        };
        let at = self.corner(screen);
        let sep = || div().flex_none().bg(c(0x3d3121)).shadow(vec![shadow(0., 1., 0., 0., c(0), false)])
            .map(|d| if flat { d.w(px(2. * z)).h(px(26. * z)).mx(px(4. * z)) } else { d.h(px(2. * z)).w(px(26. * z)).my(px(4. * z)) });
        let picture = art::image(&format!("app-icons/{mark}.png")).or_else(|| art::image("app-icons/eternal-orb.png"));
        // The mark gives way to the dock's own settings while the mouse is on it.
        let top = div().placed("layout").relative().flex_none().w(px(34. * z)).h(px(24. * z)).flex().items_center().justify_center().cursor_pointer()
            .on_click(cx.listener(|this, _, w, cx| this.open_popup(Popup::Layout, Point::default(), w, cx)))
            .map(|d| if self.over { d.child(icon('\u{f1de}', px(13. * z)).text_color(c(0xa38d6d))) } else { d.children(picture.map(|p| img(p).size(px(20. * z)))) });
        let mut row: Vec<AnyElement> = vec![self.named(top, "Layout and size", false, None, cx).into_any_element(), sep().into_any_element()];
        let on = matches!(self.popup, Some((Popup::Launcher, _)));
        let news = self.news_count();
        let tools = self.slot("all-tools", on, z).when(!on, |d| d.text_color(c(0xe3c48d))).child(icon('\u{f00a}', px(13. * z)).relative())
            .when(news > 0, |d| d.child(div().absolute().right(px(-1. * z)).top(px(-2. * z)).min_w(px(15. * z)).h(woke_ui::look::tall(15. * z)).px(px(3. * z)).flex().justify_center().rounded(px(8.)).bg(GOLD).border_1().border_color(c(0)).shadow(vec![shadow(0., 0., 0., 1., FRAME_HI, false)])
                .num(XS * z).bold().line_height(px(13. * z)).text_color(c(0x1a1408)).child(news.to_string())))
            .on_click(cx.listener(|this, _, w, cx| this.open_popup(Popup::Launcher, Point::default(), w, cx)));
        let tools = self.marked(tools, "All tools");
        row.push(self.named(tools, if news > 0 { format!("All tools · {news} new") } else { "All tools".into() }, false, None, cx).into_any_element());
        if !rail.fixed.is_empty() { row.push(sep().into_any_element()) }
        for t in &rail.fixed { row.push(self.tab_slot(t, z, cx).into_any_element()) }
        if !rail.pins.is_empty() || !rail.starters.is_empty() { row.push(sep().into_any_element()) }
        self.cells.borrow_mut().resize(rail.pins.len(), Bounds::default());
        let drop_at = match &self.drag { Some(Drag::Pin { at, moving: true, id, .. }) => Some((*at, *id)), _ => None };
        let marker = |after: bool| div().absolute().bg(ACCENT).map(|d| match (flat, after) {
            (false, false) => d.left_0().w_full().h(px(3. * z)).top(px(-3. * z)), (false, true) => d.left_0().w_full().h(px(3. * z)).bottom(px(-3. * z)),
            (true, false) => d.top_0().h_full().w(px(3. * z)).left(px(-3. * z)), (true, true) => d.top_0().h_full().w(px(3. * z)).right(px(-3. * z)),
        });
        let last = rail.pins.len().saturating_sub(1);
        for (i, t) in rail.pins.iter().enumerate() {
            let (cells, id) = (self.cells.clone(), t.id);
            let d = self.tab_slot(t, z, cx).child(canvas(move |b, _, _| if let Some(c) = cells.borrow_mut().get_mut(i) { *c = b }, |_, _, _, _| ()).absolute().inset_0())
                .on_mouse_down(MouseButton::Left, cx.listener(move |this, e: &MouseDownEvent, _, cx| {
                    cx.stop_propagation();
                    this.dragged = false;
                    this.drag = Some(Drag::Pin { id, from: e.position, now: e.position, at: 0, moving: false });
                    cx.notify();
                }))
                .when_some(drop_at, |d, (at, dragged)| d.when(dragged == id, |d| d.opacity(0.35)).when(at == i, |d| d.child(marker(false))).when(at > last && i == last, |d| d.child(marker(true))));
            row.push(d.into_any_element());
        }
        for kind in &rail.starters {
            let s = self.settings.borrow();
            let Some(tool) = s.book().tool(kind) else { continue };
            let k = kind.clone();
            let d = self.slot(SharedString::from(kind.clone()), false, z).child(div().relative().child(tool_icon(tool.art.as_deref(), &tool.icon, 20. * z, 15. * z)))
                .on_click(cx.listener(move |this, _, _, cx| this.place(&k, cx)));
            row.push(self.named(d, tool.name.clone(), false, None, cx).into_any_element());
        }
        if !rail.open.is_empty() { row.push(sep().into_any_element()) }
        for t in &rail.open { row.push(self.tab_slot(t, z, cx).into_any_element()) }
        row.push(div().placed("grip").flex_none().flex().items_center().justify_center().text_color(FAINT).hover(|s| s.text_color(DIM)).cursor_move()
            .map(|d| if flat { d.w(px(14. * z)).h(px(32. * z)) } else { d.w(px(34. * z)).h(px(14. * z)) })
            .on_mouse_down(MouseButton::Right, cx.listener(|this, _, w, cx| { cx.stop_propagation(); this.open_popup(Popup::Layout, Point::default(), w, cx) }))
            .tooltip(tip_acts("Toolbar", Act::read("drag:Move|right:Layout and size"), None))
            .child(icon(if flat { '\u{f7a5}' } else { '\u{f7a4}' }, px(11. * z))).into_any_element());

        let (bounds, me) = (self.rail.clone(), cx.entity().downgrade());
        let waiting = self.reshape.is_some();
        // It scrolls instead of running off the screen.
        let most = |percent: f32, len: Pixels| (len * (percent / 100.) - px(8.)).max(px(240. * z));
        let inner = div().id("tools").flex().items_center().gap(px(3. * z)).py(px(3. * z)).px(px(1. * z)).track_scroll(&self.scroll)
            .map(|d| if flat { d.flex_row().min_w_0().overflow_x_scroll() } else { d.flex_col().min_h_0().overflow_y_scroll() })
            .children(row);
        div().id("dock").absolute().left(at.x).top(at.y).flex().flex_col().occlude().p(px(EDGE * z)).cursor_default()
            .map(|d| if flat { d.max_w(most(room.0, screen.width)) } else { d.max_h(most(room.1, screen.height)) })
            .child(sheet(self.set(), EDGE * z, z))
            // The mouse's Back closes windows, and the dock isn't one.
            .on_mouse_up(MouseButton::Navigate(NavigationDirection::Back), |_, _, cx| cx.stop_propagation())
            .on_hover(cx.listener(|this, over: &bool, _, cx| { this.over = *over; cx.notify() }))
            .on_mouse_down(MouseButton::Left, cx.listener(|this, e: &MouseDownEvent, _, cx| {
                this.dragged = false;
                this.drag = Some(Drag::Rail { from: e.position, start: this.rail.get().origin, moving: false });
                cx.notify();
            }))
            .on_scroll(cx.listener(|this, e: &ScrollEvent, w, cx| {
                if !e.modifiers.control { return }
                cx.stop_propagation();
                let up = e.delta.pixel_delta(px(16.)).y > px(0.);
                let next = step_size(Some(this.settings.borrow().dock_size()), up);
                this.set_size(next, w, cx);
            }))
            .child(inner)
            .child(canvas(move |b, w, cx| {
                // The row's own ground, not what it scrolled to.
                if bounds.replace(b) == b && !waiting { return }
                w.defer(cx, move |w, cx| { let screen = w.viewport_size(); let _ = me.update(cx, |this, cx| this.measured(screen, cx)); });
            }, |_, _, _, _| ()).absolute().inset_0())
            .into_any_element()
    }

    /// A tool's name beside its icon.
    fn tip_layer(&self, screen: Size<Pixels>) -> Option<AnyElement> {
        let t = self.tip.as_ref().filter(|_| self.popup.is_none() && !matches!(self.drag, Some(Drag::Pin { moving: true, .. })))?;
        Some(self.beside(t, 0, screen))
    }
    /// `line`: along a dock that lies down, names side by side would touch, so each goes a line further out.
    fn beside(&self, t: &Tip, line: usize, screen: Size<Pixels>) -> AnyElement {
        let (rail, flat) = (self.rail.get(), self.settings.borrow().dock_flat());
        let tip = div().flex().items_center().gap(px(8.)).px(px(10.)).py(px(4.)).bg(TIP_BG).border_1().border_color(LINE_STRONG).rounded(px(2.)).label(LG).text_color(FG).whitespace_nowrap()
            .when(t.open, |d| d.child(div().flex_none().size(px(6.)).rounded_full().bg(ACCENT).shadow(vec![shadow(0., 0., 4., 0., ACCENT, false)])))
            .child(t.name.clone()).children(woke_ui::places::spot(|| format!("tip {}", t.name))).children(t.keys.as_ref().map(|k| caps(k, 1.)));
        // Boxes that centre it on the icon, whatever its size.
        let place = if flat {
            let x = t.at.center().x.max(px(100.)).min(screen.width - px(100.));
            let out = px(18. + 30. * line as f32);
            let y = if rail.top() < screen.height / 2. { rail.bottom() + out } else { rail.top() - out };
            div().absolute().left(x - px(300.)).top(y - px(30.)).w(px(600.)).h(px(60.)).flex().items_center().justify_center()
        } else {
            let y = t.at.center().y - px(30.);
            let d = div().absolute().top(y).w(px(600.)).h(px(60.)).flex().items_center();
            if self.on_right(screen) { d.left(rail.left() - px(606.)).justify_end() } else { d.left(rail.right() + px(6.)) }
        };
        place.child(tip).into_any_element()
    }

    /// The icon under the mouse while it's dragged along the row.
    fn ghost(&self) -> Option<AnyElement> {
        let Some(Drag::Pin { id, now, moving: true, .. }) = &self.drag else { return None };
        let s = self.settings.borrow();
        let (z, t) = (s.dock_zoom(), s.tabs().into_iter().find(|t| t.id == *id)?);
        let half = px(17. * z);
        Some(div().absolute().left(now.x - half).top(now.y - half).size(half * 2.).flex().items_center().justify_center().bg(PANEL).border_1().border_color(ACCENT)
            .shadow(vec![shadow(0., 10., 30., 0., ca(0, 0.55), false)]).text_color(FG).child(tool_icon(t.art.as_deref(), &t.icon, 20. * z, 15. * z)).into_any_element())
    }

    fn take_off(&mut self, ids: &[i64], said: String, cx: &mut Context<Self>) {
        let mut gone = vec![];
        self.change(cx, |s| gone = s.remove(ids));
        self.close_popup(cx);
        self.undo = Some((said.into(), gone, std::time::Instant::now()));
        self._undo = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(UNDO).await;
            let _ = this.update(cx, |this, cx| { this.undo = None; cx.notify() });
        }));
    }
    /// The Undo of its note, by its button or Ctrl + Z. False: no note is up.
    pub fn undo_note(&mut self, cx: &mut Context<Self>) -> bool {
        self._undo = None;
        let Some((_, gone, _)) = self.undo.take() else { return false };
        self.change(cx, |s| s.put_back(gone));
        true
    }
    /// When that note came up.
    pub fn undo_since(&self) -> Option<std::time::Instant> { self.undo.as_ref().map(|u| u.2) }
    fn undo_layer(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (said, ..) = self.undo.as_ref()?;
        Some(div().absolute().left_0().right_0().bottom(px(90.)).flex().justify_center().child(
            div().placed("undo").occlude().flex().items_center().gap(px(12.)).px(px(14.)).py(px(8.)).bg(TIP_BG).border_1().border_color(ACCENT).rounded(px(3.)).body(MD).text_color(FG).child(said.clone())
                .child(woke_ui::widgets::button("undo-button").child("Undo").on_click(cx.listener(|this, _, _, cx| { this.undo_note(cx); })))).into_any_element())
    }
}

impl Render for Dock {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let screen = window.viewport_size();
        div().absolute().top_0().left_0().size_full().body(MD).text_color(FG)
            .child(self.row(screen, cx)).children(self.tip_layer(screen)).children(self.welcome_layer(screen, window, cx)).children(self.popup_layer(screen, cx)).children(self.undo_layer(cx)).children(self.ghost()).children(self.ears(cx))
    }
}
