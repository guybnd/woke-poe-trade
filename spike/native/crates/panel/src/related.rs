//! What stands beside the price check window and the instant card: the item's
//! family, recipes, drops and kinds, and under them a beast's Blood Altar.
use woke_ui::parts::moves::Folds as _;
use woke_base::lock;
use woke_ui::places::Placed as _;
use super::Panel;
use super::item_menu::{self, Act, Entry, ItemMenu, MenuHost};
use super::by_name::in_check::name_tip;
use super::item_tip::{inspect::with_menu, item_tip, words_tip};
use super::ninja::{About, coin_file, price_text as with_coins};
use gpui::{AnyElement, Context, Div, EventEmitter, MouseButton, MouseDownEvent, Pixels, Point, Rgba, SharedString, Stateful, Task, Window, canvas, div, linear_color_stop, linear_gradient, prelude::*, px, relative};
use serde_json::{Value, json};
use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::Duration;
use super::tables::Table;
use std::sync::{Arc, Mutex};
use woke_core::{BaseType, GameData, Namespace, ParsedItem};
use woke_net::prices::book::Query;
use woke_net::prices::unid::{FRESH_MS, Kept, Shop, is_old};
use woke_net::prices::units::{CurrencyValue, PriceUnit, ago_phrase};
use woke_net::prices::worth::Worth;
use woke_net::related::made::{ModLines, make, foul_mods, make_version, shown_mods, unique_mods};
use woke_net::related::tips::GRANTS;
use woke_net::related::unique::{Foul, Version};
use woke_net::related::{Ask, DropTier, KEPT_FOLDS, Keystone, List, Row, Section, Tips, beasts, foul_url, price_text, ratio_text};
use woke_price::{FilterOrGroup, GroupKind};
use woke_ui::parts::look::{PANEL_2, PANEL_3};
use woke_ui::theme::{ACCENT, ACCENT_SOFT, DIM, DOWN, FAINT, FG, LINE, LINE_SOFT, LINE_STRONG, PANEL_SOLID, UP, SM, XS, Type, c, ca, icon, shadow, MD, MAGIC, MOD_CORRUPTED, MOD_FOULBORN, MOD_VESTIGIAL, WARN};
use woke_ui::widgets::{button, item_picture, picture, tip};

// The warmer, stronger shades are `look::check`'s.
const SOLID: Rgba = PANEL_SOLID;
const NAME: Rgba = c(0xd98a4a);
const KEYSTONE: Rgba = c(0xb8a3ff);

/// The list's own width.
pub const SIDE_WIDTH: f32 = 280.;
/// The column beside the window it stands in, with a margin.
pub const SIDE_COLUMN: f32 = 296.;
/// Beside the instant card everything is this much bigger, as the card is.
const BIG: f32 = 1.4;
/// Between the card and the lists.
pub const CARD_GAP: f32 = 6. * BIG;
/// Room kept under the list when groups fold to fit.
const FIT_MARGIN: f32 = 8.;
/// How long the window waits for its list, at most.
const AT_ONCE: Duration = Duration::from_millis(4);
/// Searches a check makes by itself for what falls unidentified.
const MOST_ASKED: usize = 4;
const TIER_FOLD: &str = "tier";

pub enum SideEvent {
    /// Price check this in the window.
    Check(Box<ParsedItem>),
    /// Search this conqueror's keystone, any number.
    Keystone(&'static str),
    /// Open this trade site page.
    Open(String),
    /// Its size may have changed.
    Laid,
    /// Show prices in this from now on, in every window.
    Unit(PriceUnit),
    /// A short note for the window's foot, and what its Undo does.
    Say(String, Option<super::ties::Undo>),
    /// "Go to rule" beside the loot filter's step.
    GoToRule,
}

/// The step your loot filter puts a unique in. Its label's look is the filter's
/// own drawing, which this crate doesn't know. As UniqueTierLine.vue.
#[derive(Clone)]
pub struct FilterTier {
    /// "Decent", "Your rule", "Safety net".
    pub short: SharedString,
    /// "Loot › Uniques, Decent".
    pub place: SharedString,
    pub hidden: bool,
    /// The safety net shows what the filter would hide.
    pub safety: bool,
    /// It has a rule to go to.
    pub goes: bool,
    /// Its label with these words, this much bigger, with its sound, beam and map icon or without.
    pub draw: Rc<dyn Fn(SharedString, f32, bool) -> AnyElement>,
}

/// The groups the player keeps open or folded.
pub struct Folds { file: PathBuf, kept: Mutex<BTreeMap<String, bool>> }
impl Folds {
    /// `kept`: the app's own folder.
    pub fn open(kept: &Path) -> Folds {
        let file = kept.join("side-folds.json");
        let kept = std::fs::read(&file).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        Folds { file, kept: Mutex::new(kept) }
    }
    fn get(&self, key: &str) -> Option<bool> { lock(&self.kept).get(key).copied() }
    fn set(&self, key: &str, open: bool) {
        let mut kept = lock(&self.kept);
        kept.insert(key.into(), open);
        let _ = serde_json::to_vec(&*kept).map(|b| woke_base::file::cache(&self.file, &b));
    }
}

/// One game's files behind the list, read by the first check that shows one.
static TIPS: [Table<Tips>; 2] = [Table::new(), Table::new()];
/// Reads them the first time, so off the window's thread.
pub fn read_tips(data: &GameData) -> Option<Arc<Tips>> {
    TIPS[data.is_poe2() as usize].get_or_read_all(|root| { super::name_facts::prepare(data.is_poe2()); let t = Tips::load(root, data); let whole = t.whole; Some((t, whole)) })
}
/// The same, if they were read already.
pub fn tips_ready(data: &GameData) -> Option<Arc<Tips>> { TIPS[data.is_poe2() as usize].get() }

#[derive(Clone)]
enum Hover { Item(Arc<Value>), /** Known by its name alone. */ Name(String) }

/// A recipe of the Blood Altar as shown: each other beast with its price.
struct AltarRow { title: String, words: String, others: Vec<(String, Option<String>)>, red: Option<u32>, cost: Option<String> }
#[derive(Default)]
struct Altar { rows: Vec<AltarRow>, keep: Option<u32> }

/// All worked out off the main thread, once per check, price update or unit.
struct Loaded { list: List, altar: Altar, hovers: HashMap<String, Hover>, tips: Arc<Tips> }

/// A unique as a listing would have it, for the item tooltip.
/// A Foulborn kind's, with its own lines first.
pub(crate) fn foul_json(name: &str, m: &ModLines, own: &[String], kind: Option<&str>) -> Value {
    let mut v = unique_json(name, &m.base, m, kind);
    v["explicitMods"] = own.iter().map(|l| json!({ "description": l, "domain": "foulborn" })).chain(m.explicits.iter().map(|l| l.as_str().into())).collect();
    v
}
/// `kind`: which Foulborn one. A unique's tooltip by name says more than a listing's (`byName`).
pub(crate) fn unique_json(name: &str, base: &str, m: &ModLines, kind: Option<&str>) -> Value {
    // A skill has a place of its own, as a listing's has.
    let (skills, implicits): (Vec<&String>, Vec<&String>) = m.implicits.iter().partition(|l| l.starts_with(GRANTS));
    let skills: Vec<&str> = skills.iter().filter_map(|l| l.strip_prefix(GRANTS)).collect();
    json!({ "byName": true, "kind": kind, "frameType": 3, "name": name, "typeLine": base, "baseType": base, "grantedSkills": skills, "implicitMods": implicits, "explicitMods": m.explicits })
}
fn unique_hover(name: &str, base: &str, m: &ModLines, kind: Option<&str>) -> Hover { Hover::Item(Arc::new(unique_json(name, base, m, kind))) }
/// A unique with its mods; else by its name.
fn hover_of(data: &GameData, tips: &Tips, info: &BaseType) -> Hover {
    if info.namespace == Namespace::Unique && let Some(m) = shown_mods(data, tips, info) {
        return unique_hover(&info.name, info.unique.as_ref().map_or("", |u| &u.base), &m, None);
    }
    Hover::Name(info.ref_name.clone())
}

impl Loaded {
    fn read(about: &About, bases: &[&'static str], no_full_stack: bool) -> Option<Loaded> {
        let (data, tips) = (&*about.data, read_tips(&about.data)?);
        let (book, rates) = (about.market.prices.book(), about.rates());
        let unid = |n: &str| about.unid.as_ref().map_or(Kept::Unknown, |u| u.kept(&about.league, about.league_start, n));
        let list = Ask { unid: &unid, data, item: &about.item, book: &book, rates, tips: &tips, no_full_stack, bases, has_vaults: super::tool_on(super::BOSS_RUNS) }.list();
        let mut hovers = HashMap::new();
        let own = &about.item.info;
        let foul_name = format!("Foulborn {}", own.ref_name);
        for s in &list.sections {
            for r in &s.rows { hovers.insert(format!("{}/{}", s.key, r.key), hover_of(data, &tips, &r.info)); }
            for (i, k) in s.foul.iter().enumerate() {
                let m = tips.uniques.get(&foul_name).and_then(|t| foul_mods(t, k.name.as_deref()));
                if let Some((m, own)) = m { hovers.insert(format!("{}/{i}", s.key), Hover::Item(Arc::new(foul_json(&foul_name, &m, &own, k.name.as_deref())))); }
            }
            for (i, v) in s.versions.iter().enumerate() {
                if let Some(m) = unique_mods(data, &tips, own, v.tip_variant.as_deref()) { hovers.insert(format!("{}/{i}", s.key), unique_hover(&own.name, &m.base, &m, None)); }
            }
        }
        let mut altar = Altar::default();
        if own.namespace == Namespace::CapturedBeast {
            let price = |n: &str| book.find(&Query::new("CAPTURED_BEAST", n, None)).map(|f| f.row.chaos).filter(|c| *c > 0.);
            altar.keep = beasts::keep_chance(&about.item.raw_text);
            altar.rows = tips.bestiary.with(&own.ref_name).map(|r| AltarRow {
                title: r.title(), words: r.words(), red: r.red,
                others: r.others(&own.ref_name).map(|b| (b.to_string(), price(b).map(|c| rates.unit_price(c)))).collect(),
                cost: r.cost(price).map(|c| rates.price(c)),
            }).collect();
        }
        Some(Loaded { list, altar, hovers, tips })
    }
    fn empty(&self) -> bool {
        self.no_list() && self.altar.rows.is_empty() && self.altar.keep.is_none()
    }
    fn no_list(&self) -> bool {
        self.list.sections.is_empty() && self.list.keystones.is_empty() && self.list.tier.is_none() && self.list.error.is_none()
    }
}

pub struct Side {
    about: About,
    folds: Arc<Folds>,
    /// The bases whose uniques are listed. Empty: the item's own.
    bases: Vec<&'static str>,
    /// Beside the instant card, not the window.
    card: bool,
    /// The card's height, to reach down to when the lists nearly do.
    reach: Option<Pixels>,
    loaded: Option<Loaded>,
    filter: Option<FilterTier>,
    open: HashSet<String>,
    /// Groups showing all their rows.
    all: HashSet<String>,
    /// A click on a heading: the player's own choice stands until the next item.
    touched: bool,
    fitted: bool,
    /// Seen once: a later fit moves in sight.
    shown: bool,
    /// Each open group's height under its heading, as last laid out.
    heights: Rc<RefCell<HashMap<String, f32>>>,
    /// The lists' height before they reach down.
    own: Rc<Cell<Pixels>>,
    work: Option<Task<()>>,
    /// Uniques the trade site was asked about by itself, for this check.
    asked: Vec<String>,
    /// A click on a "?" can look it up: the prices it needs are there.
    can_ask: bool,
    menu: Option<ItemMenu>,
    said: Option<(SharedString, Option<super::ties::Undo>)>,
    said_gone: Option<Task<()>>,
    said_at: std::time::Instant,
}
impl EventEmitter<SideEvent> for Side {}

impl Side {
    /// `card`: beside the instant card, whose own lines say what a full set gives.
    pub fn new(about: About, folds: Arc<Folds>, card: bool, cx: &mut Context<Self>) -> Side {
        let mut side = Side { about, folds, bases: vec![], card, reach: None, loaded: None, filter: None, open: HashSet::new(), all: HashSet::new(), touched: false, fitted: false, shown: false, heights: Default::default(), own: Default::default(), work: None, asked: vec![], can_ask: false, menu: None, said: None, said_gone: None, said_at: std::time::Instant::now() };
        // Mostly read in a millisecond: then it stands in the window's first picture, not a frame or two after it.
        let (about, card) = (side.about.clone(), side.card);
        let read = cx.background_spawn(async move { Loaded::read(&about, &[], card) });
        match cx.foreground_executor().block_with_timeout(AT_ONCE, read) {
            Ok(loaded) => if let Some(l) = loaded { side.take(l, cx) },
            Err(read) => side.follow(read, cx),
        }
        side
    }
    /// The prices or their unit changed.
    pub fn refresh(&mut self, cx: &mut Context<Self>) {
        let (about, card, bases) = (self.about.clone(), self.card, self.bases.clone());
        self.follow(cx.background_spawn(async move { Loaded::read(&about, &bases, card) }), cx);
    }
    /// Another type of tablet is searched.
    pub fn set_bases(&mut self, bases: Vec<&'static str>, cx: &mut Context<Self>) {
        if self.bases == bases { return }
        self.bases = bases;
        self.refresh(cx);
    }
    fn follow(&mut self, read: impl Future<Output = Option<Loaded>> + 'static, cx: &mut Context<Self>) {
        self.work = Some(cx.spawn(async move |this, cx| {
            let Some(loaded) = read.await else { return };
            let _ = this.update(cx, |this, cx| this.take(loaded, cx));
        }));
    }
    /// The list goes with the league picked in the app, whichever the check searches in.
    pub fn set_league(&mut self, league: &str, start: Option<f64>, cx: &mut Context<Self>) {
        (self.about.league, self.about.league_start) = (league.into(), start);
        self.refresh(cx);
    }
    pub fn set_unit(&mut self, unit: PriceUnit, cx: &mut Context<Self>) {
        if self.about.unit == unit { return }
        self.about.unit = unit;
        self.refresh(cx);
    }
    pub fn set_reach(&mut self, height: Pixels, cx: &mut Context<Self>) {
        if self.reach != Some(height) { self.reach = Some(height); cx.notify() }
    }
    /// Nothing to show, or not known yet.
    pub fn is_empty(&self) -> bool {
        self.loaded.as_ref().is_none_or(|l| l.empty() && self.filter.is_none())
    }
    /// What your loot filter does with a unique; worked out after the check is drawn.
    pub fn set_filter_tier(&mut self, tier: Option<FilterTier>, cx: &mut Context<Self>) {
        if tier.is_none() && self.filter.is_none() { return }
        self.filter = tier;
        cx.emit(SideEvent::Laid);
        cx.notify();
    }
    /// The whole list as text, for a check without a picture.
    pub fn dump(&self) -> String {
        let Some(l) = &self.loaded else { return "not loaded".into() };
        format!("{:#?}\n", l.list)
    }

    fn take(&mut self, loaded: Loaded, cx: &mut Context<Self>) {
        let keys = |l: &Loaded| l.list.sections.iter().map(|s| s.key.clone()).collect::<Vec<_>>();
        let same = self.loaded.as_ref().is_some_and(|was| keys(was) == keys(&loaded));
        if !same && !self.touched {
            self.fitted = false;
            self.open = keys(&loaded).into_iter().filter(|k| self.folds.get(k) != Some(false)).collect();
        }
        self.loaded = Some(loaded);
        self.can_ask = self.about.unid.is_some() && self.shop().is_ready();
        // What doesn't fit folds first, and isn't asked for.
        if self.fitted { self.look_up_fallen(cx) }
        cx.emit(SideEvent::Laid);
        cx.notify();
    }
    fn shop(&self) -> Shop {
        let a = &self.about;
        let book = a.market.prices.book();
        Shop { data: a.data.clone(), league: a.league.clone(), worth: Worth::from_book(&book, a.unit, &a.league) }
    }
    /// What falls unidentified in the open groups is priced by itself, a few a check: each costs a search.
    fn look_up_fallen(&mut self, cx: &mut Context<Self>) {
        let (Some(unid), Some(l)) = (self.about.unid.clone(), &self.loaded) else { return };
        let names: Vec<String> = l.list.sections.iter().filter(|s| self.open.contains(&s.key)).flat_map(|s| s.rolled(self.all.contains(&s.key))).map(String::from).collect();
        for n in names { if self.asked.len() < MOST_ASKED && !self.asked.contains(&n) { self.asked.push(n) } }
        if self.asked.is_empty() { return }
        // Now in line: the rows say so.
        if unid.refill(&self.shop(), &self.asked.iter().map(String::as_str).collect::<Vec<_>>()) { self.refresh(cx) }
    }
    /// A click on a "?".
    fn look_up(&mut self, name: &str, cx: &mut Context<Self>) {
        let Some(unid) = self.about.unid.clone() else { return };
        unid.ask(&self.shop(), name);
        self.refresh(cx);
    }
    /// Even with every line at its tallest the lists end above the screen's bottom: nothing to fold.
    fn surely_fits(&self, screen: f32) -> bool {
        let Some(l) = &self.loaded else { return false };
        if !l.list.keystones.is_empty() || l.list.tier.is_some() || self.filter.is_some() || l.list.error.is_some() || !l.altar.rows.is_empty() || l.altar.keep.is_some() { return false }
        l.list.sections.iter().map(|s| {
            // Its lines, and up to three under them: more, the sum, a note.
            let lines = s.shown_foul(false).len() + s.versions.len() + s.vest.iter().map(|v| v.len() + 1).sum::<usize>() + s.shown_rows(false).len();
            60. + 72. * (lines + 3) as f32
        }).sum::<f32>() * self.k() < screen
    }
    /// Every group is open and laid out: folds from the last until the list ends above the screen's bottom.
    fn fit(&mut self, over: f32, cx: &mut Context<Self>) {
        if self.fitted { return }
        let mut over = over;
        if let Some(l) = self.loaded.as_ref().filter(|_| !self.touched) {
            let heights = self.heights.borrow();
            for s in l.list.sections.iter().skip(1).rev() {
                if over <= 0. { break }
                if self.folds.get(&s.key).is_none() && self.open.remove(&s.key) { over -= heights.get(&s.key).copied().unwrap_or(0.) }
            }
        }
        (self.fitted, self.shown) = (true, true);
        self.look_up_fallen(cx);
        cx.emit(SideEvent::Laid);
        cx.notify();
    }
    /// Opens or folds a group.
    pub fn toggle(&mut self, key: &str, cx: &mut Context<Self>) {
        self.touched = true;
        let open = !self.open.remove(key);
        if open { self.open.insert(key.into()); }
        if KEPT_FOLDS.contains(&key) { self.folds.set(key, open) }
        self.look_up_fallen(cx);
        cx.emit(SideEvent::Laid);
        cx.notify();
    }
    /// "N more".
    pub fn show_all(&mut self, key: &str, cx: &mut Context<Self>) {
        self.all.insert(key.into());
        self.look_up_fallen(cx);
        cx.emit(SideEvent::Laid);
        cx.notify();
    }

    // ---- clicks ----

    fn check(&self, item: Option<ParsedItem>, cx: &mut Context<Self>) {
        if let Some(item) = item { cx.emit(SideEvent::Check(Box::new(item))) }
    }
    fn check_row(&self, info: &Arc<BaseType>, white: bool, cx: &mut Context<Self>) {
        let Some(l) = &self.loaded else { return };
        let data = &*self.about.data;
        self.check(make(data, info, white, unique_mods(data, &l.tips, info, None).as_ref()), cx);
    }
    fn check_version(&self, variant: &str, tip: Option<&str>, cx: &mut Context<Self>) {
        let Some(l) = &self.loaded else { return };
        self.check(make_version(&self.about.data, &l.tips, &self.about.item.info, variant, tip), cx);
    }
    fn check_beast(&self, name: &str, cx: &mut Context<Self>) {
        let data = &*self.about.data;
        let info = data.items_by_ref(Namespace::CapturedBeast, name).and_then(|l| l.into_iter().next());
        self.check(info.and_then(|i| make(data, &i, false, None)), cx);
    }

    /// Right-click on a row: its menu, with "Prices in" when it was on the price.
    fn open_menu(&mut self, info: &BaseType, white: bool, price: Option<&CurrencyValue>, at: Point<Pixels>, units: bool, cx: &mut Context<Self>) {
        let Some(l) = &self.loaded else { return };
        let a = &self.about;
        let mut entry = Entry::new(&a.data, &a.market.client, &a.league, info, false);
        entry.price = price.map(|p| (price_text(p), p.currency));
        let whole = a.data.items_by_ref(info.namespace, &info.ref_name).and_then(|l| l.into_iter().next());
        entry.check = whole.and_then(|i| make(&a.data, &i, white, unique_mods(&a.data, &l.tips, &i, None).as_ref())).map(Box::new);
        if let Some(t) = super::ties::menu(cx) { t.menu_known(cx) }
        self.menu = Some(ItemMenu { at, item: Some(entry), units });
        if self.card { cx.emit(SideEvent::Laid) }
        cx.notify();
    }
    /// The menu of an item named on the card beside it.
    pub fn menu_of(&mut self, name: &str, at: Point<Pixels>, units: bool, cx: &mut Context<Self>) {
        let a = &self.about;
        let item = item_menu::named(&a.data, &a.market.client, &a.league, name, false);
        if item.is_none() && !units { return }
        if let Some(t) = super::ties::menu(cx) { t.menu_known(cx) }
        self.menu = Some(ItemMenu { at, item, units });
        cx.emit(SideEvent::Laid);
        cx.notify();
    }
    /// Where its menu stands, which can reach past the lists.
    pub fn menu_at(&self) -> Option<Point<Pixels>> { self.menu.as_ref().map(|m| m.at) }
    /// The menu of the first row that has one, for a picture.
    pub fn show_menu(&mut self, cx: &mut Context<Self>) {
        let first = self.loaded.as_ref().and_then(|l| l.list.sections.iter().flat_map(|s| &s.rows).find(|r| r.price.is_some())).cloned();
        if let Some(r) = first { self.open_menu(&r.info, r.white, r.price.as_ref(), gpui::point(px(40.), px(60.)), true, cx) }
    }
    /// Esc closes an open menu first.
    pub fn shut_menu(&mut self, cx: &mut Context<Self>) -> bool {
        let open = self.menu.take().is_some();
        if open { cx.notify() }
        open
    }
    /// A price that only changes what prices are shown in.
    fn unit_price(&self, id: String, price: AnyElement, cx: &mut Context<Self>) -> AnyElement {
        div().placed(SharedString::from(id)).child(price).on_mouse_down(MouseButton::Right, cx.listener(|this, e: &MouseDownEvent, _, cx| {
            cx.stop_propagation();
            this.menu = Some(ItemMenu { at: e.position, item: None, units: true });
            cx.notify();
        })).into_any_element()
    }

    // ---- drawing ----

    fn k(&self) -> f32 { if self.card { BIG } else { 1. } }
    fn z(&self, v: f32) -> Pixels { px(v * self.k()) }
    fn coins(&self, p: &CurrencyValue) -> Div {
        self.coin_text(price_text(p), Some(p.currency))
    }
    fn coin_text(&self, text: String, coin: Option<&'static str>) -> Div {
        div().flex().flex_none().items_center().gap(self.z(3.)).whitespace_nowrap().child(text)
            .children(coin.map(|u| picture(coin_file(u, self.about.poe2()), 16. * self.k())))
    }
    fn small(&self) -> Div { div().text_size(SM * self.k()) }

    fn boxed(&self) -> Div {
        div().flex().flex_col().flex_none().w(self.z(SIDE_WIDTH)).bg(PANEL_2).border_1().border_color(LINE).rounded(px(2.)).overflow_hidden()
            .shadow(vec![shadow(0., 10., 30., 0., ca(0, 0.55), false)]).num(MD * self.k()).line_height(relative(1.5)).text_color(FG)
    }
    fn head(&self) -> Div {
        div().flex().flex_none().items_center().gap(self.z(8.)).px(self.z(12.)).py(self.z(6.)).bg(SOLID).border_b_1().border_color(LINE).label(MD * self.k()).text_color(ACCENT)
    }
    fn count(&self, text: impl Into<SharedString>) -> Div {
        div().flex_none().num(SM * self.k()).text_color(FAINT).whitespace_nowrap().child(text.into())
    }
    fn fold(&self, id: String, open: bool, first: bool, title: String) -> Stateful<Div> {
        self.head().when(!first, |d| d.border_t_1()).placed(SharedString::from(id)).folds(open).cursor_pointer().hover(|s| s.bg(c(0x16120d)))
            .child(div().w(self.z(10.)).flex_none().child(icon(if open { '\u{f0d7}' } else { '\u{f0da}' }, XS * self.k()).text_color(FAINT)))
            // A long base goes on under it, as on the page.
            .child(div().min_w_0().child(title))
    }
    fn list(&self, id: String, window: &Window) -> Stateful<Div> {
        let most = (f32::from(window.viewport_size().height) * 0.6).min(416.);
        div().placed(SharedString::from(id)).flex().flex_col().max_h(px(most)).overflow_y_scroll()
    }
    fn hovered(&self, d: Stateful<Div>, hover: Option<&Hover>) -> Stateful<Div> {
        match hover {
            Some(Hover::Item(v)) => d.tooltip(with_menu(item_tip(self.about.data.clone(), v.clone()))),
            Some(Hover::Name(n)) => d.tooltip(with_menu(name_tip(&self.about.data, n.clone()))),
            None => d,
        }
    }
    fn no_price(&self, id: String, why: &'static str) -> AnyElement {
        div().placed(SharedString::from(id)).text_color(FAINT).child("?").tooltip(tip(why)).into_any_element()
    }
    fn more(&self, key: &str, n: usize, cx: &mut Context<Self>) -> Option<AnyElement> {
        let key = key.to_string();
        (n > 0).then(|| self.small().placed(SharedString::from(format!("more/{key}"))).flex_none().pt(self.z(3.)).pb(self.z(4.)).pl(self.z(48.)).pr(self.z(12.)).text_color(FAINT).cursor_pointer()
            .hover(|s| s.text_color(FG)).child(format!("{n} more")).on_click(cx.listener(move |this, _, _, cx| this.show_all(&key, cx))).into_any_element())
    }

    fn row(&self, sec: &Section, r: &Row, last: bool, hover: Option<&Hover>, cx: &mut Context<Self>) -> AnyElement {
        let id = format!("{}/{}", sec.key, r.key);
        let click = r.clickable && !r.own;
        let faint = |text: String| div().flex_none().text_color(FAINT).child(text);
        let tag = r.tag.clone().map(|t| {
            let d = self.small().flex_none().ml(self.z(6.)).text_color(if r.plain_tag { FAINT } else { c(0xd20000) }).placed(SharedString::from(format!("tag/{id}"))).child(t);
            // At once: the row's own tooltip, an item's, goes before one that waits.
            let d = d.when(r.tag_tip.is_some(), |d| d.tooltip_show_delay(Duration::ZERO));
            match (&r.from, r.tag_tip.clone()) {
                (Some(o), _) => d.tooltip(raises_tip(&r.info.name, o)),
                (_, Some(t)) => d.tooltip(tip(t)), _ => d,
            }
        });
        let sub = r.sub.as_ref().map(|s| {
            let d = self.small().line_height(relative(1.2)).text_color(KEYSTONE).truncate().placed(SharedString::from(format!("sub/{id}"))).child(s.text);
            match &s.tip { Some((lines, note)) => d.tooltip(keystone_tip(s.text.to_string(), lines.iter().map(|l| l.to_string()), note.to_string())), None => d }
        });
        let name = div().flex().flex_col().flex_1().min_w_0().child(
            div().flex().items_baseline().whitespace_nowrap().overflow_hidden()
                .children(r.qty.filter(|q| *q > 1.).map(|q| faint(format!("{} ×", woke_net::js::num(q))).mr(self.z(4.))))
                .child(div().min_w_0().truncate().text_color(NAME).child(r.info.name.clone()).children(woke_ui::places::word(|| r.info.name.clone())))
                .children(r.gives.map(|g| faint(format!("→ {}", woke_net::js::num(g))).ml(self.z(6.)))).children(tag)).children(sub)
            .children(r.unid.as_ref().map(|_| self.small().line_height(relative(1.2)).text_color(MOD_CORRUPTED).child("Unidentified")))
            .children(r.lines.iter().map(|l| self.small().line_height(relative(1.25)).text_color(MAGIC).child(l.clone())));
        let price = if let Some(kept) = &r.unid { self.unid_price(&id, r, kept, cx) } else { match &r.price { Some(p) => self.coins(p).semibold().into_any_element(), None => self.no_price(format!("none/{id}"), "poe.ninja has no price for this") } };
        let white = r.white;
        let menu = |units: bool| { let (info, price) = (r.info.clone(), r.price.clone()); cx.listener(move |this: &mut Side, e: &MouseDownEvent, _, cx| { cx.stop_propagation(); this.open_menu(&info, white, price.as_ref(), e.position, units, cx) }) };
        let (on_row, on_price) = (menu(false), menu(true));
        let price = div().placed(SharedString::from(format!("price/{id}"))).flex_none().child(price).on_mouse_down(MouseButton::Right, on_price);
        let info = r.info.clone();
        let row = div().placed(SharedString::from(id)).flex().flex_none().items_center().gap(self.z(8.)).min_h(self.z(if sec.family { 30. } else { 36. })).px(self.z(12.)).py(self.z(2.))
            .when(!last, |d| d.border_b_1().border_color(LINE_SOFT)).when(r.own, |d| d.bg(ACCENT_SOFT))
            .child(item_picture(&r.info.icon, 28. * self.k())).child(name).child(price).on_mouse_down(MouseButton::Right, on_row)
            .when(click, |d| d.cursor_pointer().hover(|s| s.bg(PANEL_3)).on_click(cx.listener(move |this, _, _, cx| this.check_row(&info, white, cx))));
        self.hovered(row, hover).into_any_element()
    }
    /// What unidentified copies of it sell for, how sure that is and how old. A click looks it up, again when it's old.
    fn unid_price(&self, id: &str, r: &Row, kept: &Kept, cx: &mut Context<Self>) -> AnyElement {
        let (id, now) = (SharedString::from(format!("unid/{id}")), self.about.market.client.now());
        let faint = |text: &'static str| div().text_color(FAINT).child(text);
        let button = |sign, text: &'static str| self.small().flex().items_center().gap(self.z(4.)).px(self.z(6.)).py(self.z(1.)).rounded(px(2.)).border_1().border_color(LINE_STRONG).text_color(ACCENT).child(icon(sign, XS * self.k())).child(text);
        let pending = self.about.unid.as_ref().is_some_and(|u| u.is_pending(&r.info.ref_name));
        let checked = |at: f64, again: bool| format!("Checked {}{}", ago_phrase(Some(at), now), if again { "\n[[Click]] to check again" } else { "" });
        let (d, says, clicks) = match (kept, &r.price) {
            (Kept::Sells { listings, at, .. }, Some(p)) => {
                let old = is_old(*at, now);
                let again = old && !pending && self.can_ask;
                let mark = old.then(|| if pending { faint("…") } else { self.small().line_height(relative(1.2)).flex().items_center().gap(self.z(4.)).text_color(WARN).child(icon('\u{f2f1}', XS * self.k())).child("Old") });
                (div().flex().flex_col().items_end().child(self.coins(p).semibold()).children(mark), format!("Middle of the cheapest unidentified instant buyouts on trade, {} listed\n{}", woke_net::js::locale(*listings), checked(*at, again)), again)
            }
            (Kept::Asked, _) => (faint("…"), "Looking up unidentified copies".into(), false),
            (Kept::TooFew { at }, _) => {
                let again = self.can_ask && !pending && now - at >= FRESH_MS;
                (faint(if pending { "…" } else { "Too Few" }), checked(*at, again), again)
            }
            _ if !self.can_ask => (faint("?"), "No unidentified price yet".into(), false),
            _ => (button('\u{f002}', "Check"), "One search on the trade site".into(), true),
        };
        // At once: the row's own tooltip, an item's, goes before one that waits.
        let d = d.placed(id).tooltip_show_delay(Duration::ZERO).tooltip(tip(says));
        // Not the row's click, which checks the item itself.
        if !clicks { return d.on_click(|_, _, cx| cx.stop_propagation()).into_any_element() }
        let name = r.info.ref_name.clone();
        d.cursor_pointer().hover(|s| s.text_color(FG)).on_click(cx.listener(move |this, _, _, cx| { cx.stop_propagation(); this.look_up(&name, cx) })).into_any_element()
    }
    /// Text lines on the left, what they cost on the right.
    fn lines_row(&self, id: String, own: bool, last: bool, lines: Vec<AnyElement>, price: AnyElement) -> Stateful<Div> {
        div().placed(SharedString::from(id)).flex().flex_none().items_start().gap(self.z(8.)).min_h(self.z(36.)).px(self.z(12.)).py(self.z(5.))
            .when(!last, |d| d.border_b_1().border_color(LINE_SOFT)).when(own, |d| d.bg(ACCENT_SOFT))
            .child(self.small().line_height(relative(1.3)).flex().flex_col().flex_1().min_w_0().gap(self.z(1.)).children(lines))
            .child(div().flex_none().semibold().child(price))
    }
    fn foul_row(&self, id: String, k: &Foul, last: bool, all: bool, hover: Option<&Hover>, cx: &mut Context<Self>) -> AnyElement {
        let line = |l: &String, gone: bool| div().text_color(if gone { FAINT } else { MOD_FOULBORN }).when(gone, |d| d.line_through()).when(!all, |d| d.truncate()).child(l.clone()).into_any_element();
        let lines = k.adds.iter().map(|l| line(l, false)).chain(k.replaces.iter().map(|l| line(l, true))).collect();
        let price = match k.chaos {
            Some(chaos) => div().flex().flex_col().items_end().child(self.coins(&self.about.rates().auto_currency(&[chaos])))
                .children(k.ratio.map(|r| div().placed(SharedString::from(format!("ratio/{id}"))).font_weight(gpui::FontWeight::NORMAL).text_size(XS * self.k()).text_color(FAINT)
                    .child(format!("×{}", ratio_text(r))).tooltip(tip("Against a plain copy's price")))).into_any_element(),
            None => self.no_price(format!("none/{id}"), "poe.ninja has no price for this kind"),
        };
        let price = self.unit_price(format!("price/{id}"), price, cx);
        let adds = k.adds.clone();
        let row = self.lines_row(id, k.own, last, lines, price).cursor_pointer().hover(|s| s.bg(PANEL_3)).on_click(cx.listener(move |this, _, _, cx| {
            let a = &this.about;
            cx.emit(SideEvent::Open(foul_url(&a.market.client, &a.data, &a.league, &a.item.info, &adds)));
        }));
        self.hovered(row, hover).into_any_element()
    }
    fn version_row(&self, id: String, v: &Version, last: bool, hover: Option<&Hover>, cx: &mut Context<Self>) -> AnyElement {
        let this_one = v.own.then(|| div().ml(self.z(6.)).text_color(FAINT).child("this one"));
        let lines = [div().flex().text_color(FG).child(v.label.clone()).children(this_one).into_any_element()].into_iter()
            .chain(v.lines.iter().map(|l| div().text_color(MAGIC).child(l.clone()).into_any_element())).collect();
        let price = self.coins(&self.about.rates().auto_currency(&[v.chaos])).into_any_element();
        let price = self.unit_price(format!("price/{id}"), price, cx);
        let (variant, tip) = (v.variant.clone(), v.tip_variant.clone());
        let row = self.lines_row(id, v.own, last, lines, price).when(!v.own, |d| d.cursor_pointer().hover(|s| s.bg(PANEL_3))
            .on_click(cx.listener(move |this, _, _, cx| this.check_version(&variant, tip.as_deref(), cx))));
        self.hovered(row, hover).into_any_element()
    }

    /// A group under its heading.
    fn body(&self, l: &Loaded, s: &Section, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let all = self.all.contains(&s.key);
        let list = self.list(format!("list/{}", s.key), window);
        let hover = |i: String| l.hovers.get(&format!("{}/{i}", s.key));
        let mut under = div().flex().flex_col();
        if !s.foul.is_empty() {
            let kinds = s.shown_foul(all);
            let at = |k: &Foul| s.foul.iter().position(|f| std::ptr::eq(f, k)).unwrap_or(0);
            let rows: Vec<_> = kinds.iter().enumerate().map(|(i, k)| self.foul_row(format!("foul/{}", at(k)), k, i + 1 == kinds.len(), all, hover(at(k).to_string()), cx)).collect();
            under = under.child(list.children(rows)).children(self.more(&s.key, s.foul.len() - kinds.len(), cx));
        } else if !s.versions.is_empty() {
            let rows: Vec<_> = s.versions.iter().enumerate().map(|(i, v)| self.version_row(format!("version/{i}"), v, i + 1 == s.versions.len(), hover(i.to_string()), cx)).collect();
            under = under.child(list.children(rows));
        } else if !s.vest.is_empty() {
            under = under.child(list.children(s.vest.iter().enumerate().map(|(i, lines)| {
                self.small().line_height(relative(1.3)).flex().flex_col().flex_none().gap(self.z(1.)).px(self.z(12.)).py(self.z(5.))
                    .when(s.vest.len() > 1, |d| d.child(div().text_color(FAINT).child(if i == 0 { "One of" } else { "or" })))
                    .children(lines.iter().map(|l| div().text_color(MOD_VESTIGIAL).child(l.clone())))
            })));
        } else {
            let rows = s.shown_rows(all);
            let mut out = vec![];
            for (i, r) in rows.iter().enumerate() {
                out.extend(r.lead.clone().map(|t| self.small().flex_none().px(self.z(12.)).pt(self.z(3.)).pb(self.z(2.)).bg(SOLID).border_b_1().border_color(LINE_SOFT).text_color(FAINT).child(t).into_any_element()));
                out.push(self.row(s, r, i + 1 == rows.len(), hover(r.key.clone()), cx));
            }
            out.extend(self.more(&s.key, s.rows.len() - rows.len(), cx));
            under = under.child(list.children(out));
        }
        let bold = |t: &String| div().bold().text_color(FG).child(t.clone());
        let pair = |label: &'static str, v: &String| div().flex().gap(self.z(3.)).child(label).child(bold(v));
        under.children(s.sum.as_ref().map(|sum| {
            self.small().flex().flex_wrap().justify_between().gap_x(self.z(8.)).gap_y(self.z(2.)).px(self.z(12.)).py(self.z(5.)).border_t_1().border_color(LINE).text_color(DIM)
                .child(pair(sum.label, &sum.value).when(sum.missing > 0, |d| d.child(div().text_color(FAINT).child(format!("+ {} unpriced", sum.missing)))))
                .children(sum.makes.as_ref().map(|m| pair("Makes", m))).children(sum.gain.as_ref().map(|g| pair("Gain", g)))
        })).when(!s.totals.is_empty(), |d| d.child(self.small().flex().flex_col().gap(self.z(3.)).px(self.z(12.)).py(self.z(6.)).border_t_1().border_color(LINE).text_color(DIM).children(s.totals.iter().enumerate().map(|(i, t)| {
            div().flex().items_center().gap(self.z(5.)).child(t.label.clone()).children(t.tip.clone().map(|says| woke_ui::parts::bits::ask(SharedString::from(format!("why/{}/{i}", s.key)), says)))
                .child(div().ml_auto().flex_none().child(bold(&t.value)))
        })))).children(s.note.clone().map(|n| self.small().px(self.z(12.)).pb(self.z(5.)).text_color(FAINT).child(n))).into_any_element()
    }

    fn section(&self, l: &Loaded, s: &Section, first: bool, window: &Window, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let open = self.open.contains(&s.key);
        let key = s.key.clone();
        // One line: how many while they are open, and what they're worth once folded, when no row says it.
        let rates = self.about.rates();
        let top = s.summary(&rates).filter(|_| !open || !s.says_summary(&rates)).map(|(text, coin)| self.coin_text(text, coin).ml_auto().num(SM * self.k()).text_color(DIM));
        let count = Some(s.count()).filter(|n| *n > 0 && (open || top.is_none())).map(|n| self.count(n.to_string()).when(top.is_none(), |d| d.ml_auto()));
        let head = self.fold(format!("head/{key}"), open, first, s.title.clone()).children(count).children(top)
            .on_click({ let key = key.clone(); cx.listener(move |this, _, _, cx| this.toggle(&key, cx)) });
        let mut out = vec![head.into_any_element()];
        if open {
            let heights = self.heights.clone();
            out.push(div().relative().flex_none().child(self.body(l, s, window, cx))
                .child(canvas(move |b, _, _| { heights.borrow_mut().insert(key, b.size.height.into()); }, |_, _, _, _| ()).absolute().size_full()).into_any_element());
        }
        out
    }

    /// How rare a drop the unique is. Today's line also has the loot filter's tier.
    /// A unique's tiers: how rare a drop it is, and the step your loot filter puts it in.
    fn tier(&self, drop: Option<&DropTier>, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let open = self.folds.get(TIER_FOLD) == Some(true);
        let filter = self.filter.as_ref();
        let mut top = div().ml_auto().flex().min_w_0().items_center().gap(self.z(8.));
        if let Some(t) = drop {
            let pips = div().flex().gap(self.z(2.)).children((1..=6u8).map(|n| div().w(self.z(5.)).h(self.z(10.)).bg(if n <= 6 - t.tier.min(6) { c(0xe0a050) } else { LINE_STRONG })));
            top = top.child(div().placed("drop-tier").flex().flex_none().items_center().gap(self.z(5.)).num(SM * self.k()).text_color(DIM).child(pips).child(format!("T{}", t.tier)).tooltip(tip(format!("Drop rarity: {}", t.word))));
        }
        if let Some(f) = filter {
            top = top.child(div().placed("filter-tier").min_w_0().child((f.draw)(f.short.clone(), self.k() * 0.85, false)).tooltip(tip(format!("Loot Filter: {}", f.place))));
        }
        let head = self.fold("head/tier".into(), open, true, "Tier".into()).child(top)
            .on_click(cx.listener(|this, _, _, cx| {
                let open = this.folds.get(TIER_FOLD) == Some(true);
                this.folds.set(TIER_FOLD, !open);
                cx.emit(SideEvent::Laid);
                cx.notify();
            }));
        let mut help = "How rare it drops, and how your loot filter shows it.".to_string();
        if let Some(t) = drop {
            help += "\nDrop tier: a PoE Wiki estimate. T0 is the rarest, T5 the most common.";
            if t.foulborn { help += "\nA Foulborn copy drops as rarely as the plain unique." }
        }
        if filter.is_some_and(|f| f.safety) { help += "\nSafety net: your filter would hide it, the safety net shows it." }
        let mut out = vec![head.into_any_element()];
        if !open { return out }
        let line = |id: &'static str| self.small().placed(id).flex().flex_wrap().items_center().gap(self.z(4.)).px(self.z(12.)).pt(self.z(6.)).pb(self.z(7.)).text_color(DIM).tooltip(tip(help.clone()));
        if let Some(t) = drop {
            let word = t.word[..1].to_uppercase() + &t.word[1..];
            out.push(line("drop-tier-note").child(div().semibold().text_color(FG).child(word)).child("drop").children(t.on_base.clone().map(|b| format!("· {b}"))).into_any_element());
        }
        if let Some(f) = filter {
            // On the ground an unidentified unique shows its base's name.
            let info = &self.about.item.info;
            let name = info.unique.as_ref().filter(|_| self.about.item.is_unidentified).map_or(&info.name, |u| &u.base).clone();
            let place = if f.safety { "Safety Net".into() } else if f.hidden { format!("{} · hidden", f.place) } else { f.place.to_string() };
            out.push(line("filter-tier-note").gap(self.z(6.)).child((f.draw)(name.into(), self.k(), true)).child(place)
                .when(f.goes, |d| d.child(div().placed("go-to-rule").text_color(ACCENT).cursor_pointer().hover(|s| s.text_color(FG)).child("Go to Rule \u{203a}")
                    .on_click(cx.listener(|_, _, _, cx| cx.emit(SideEvent::GoToRule))))).into_any_element());
        }
        out
    }

    /// A Timeless jewel's conquerors: a click ticks that line alone with no number and searches once.
    fn keystones(&self, list: &[Keystone], cx: &mut Context<Self>) -> Vec<AnyElement> {
        let head = self.head().justify_between().child("Keystones").child(self.count("any number"));
        let rows = list.iter().enumerate().map(|(i, k)| {
            let id = k.id;
            let words = keystone_tip(k.name.into(), k.lines.iter().map(|l| l.to_string()), format!("{} turns keystones in the ring into this, whatever the number.", k.by));
            // The tree's round frame: no keystone art is bundled.
            let mark = div().flex_none().size(self.z(20.)).mx(self.z(4.)).rounded_full().border_2().border_color(c(0x9a8355))
                .bg(linear_gradient(180., linear_color_stop(c(0x3b2f6b), 0.), linear_color_stop(c(0x14102a), 1.)));
            div().placed(k.id).flex().items_center().gap(self.z(8.)).min_h(self.z(36.)).px(self.z(12.)).py(self.z(2.)).cursor_pointer().hover(|s| s.bg(PANEL_3))
                .when(i + 1 < list.len(), |d| d.border_b_1().border_color(LINE_SOFT)).when(k.own, |d| d.bg(ACCENT_SOFT)).child(mark)
                .child(div().flex().items_baseline().flex_1().min_w_0().child(div().truncate().text_color(KEYSTONE).child(k.name)).child(self.small().flex_none().ml(self.z(6.)).text_color(FAINT).child(k.by)))
                .tooltip(words).on_click(cx.listener(move |_, _, _, cx| cx.emit(SideEvent::Keystone(id)))).into_any_element()
        }).collect::<Vec<_>>();
        [head.into_any_element()].into_iter().chain(rows).chain([self.foot("Click one to search it, any number").into_any_element()]).collect()
    }
    fn foot(&self, text: &'static str) -> Div {
        self.small().flex_none().px(self.z(12.)).py(self.z(4.)).border_t_1().border_color(LINE).text_color(FAINT).child(text)
    }

    fn altar(&self, a: &Altar, window: &Window, cx: &mut Context<Self>) -> Div {
        let n = a.rows.len();
        let plus = || div().text_color(FAINT).child("+").into_any_element();
        let price = |p: &Option<String>| match p {
            Some(p) => with_coins(p, 11.5 * self.k(), false).into_any_element(),
            None => div().text_color(FAINT).child("—").into_any_element(),
        };
        let rows: Vec<_> = a.rows.iter().enumerate().map(|(i, r)| {
            let mut needs = vec![];
            for (j, (beast, cost)) in r.others.iter().enumerate() {
                let name = beast.clone();
                needs.push(plus());
                needs.push(div().placed(SharedString::from(format!("beast/{i}/{j}"))).text_color(NAME).border_b_1().border_dashed().border_color(NAME).cursor_pointer().hover(|s| s.text_color(ACCENT))
                    .child(beasts::short_beast(beast).to_string()).tooltip(with_menu(name_tip(&self.about.data, beast.clone()))).on_click(cx.listener(move |this, _, _, cx| this.check_beast(&name, cx)))
                    .on_mouse_down(MouseButton::Right, cx.listener({ let name = beast.clone(); move |this, e: &MouseDownEvent, _, cx| {
                        let info = this.about.data.items_by_ref(Namespace::CapturedBeast, &name).and_then(|l| l.into_iter().next());
                        if let Some(i) = info { this.open_menu(&i, false, None, e.position, false, cx) }
                    } })).into_any_element());
                needs.push(price(cost));
            }
            if let Some(red) = r.red { needs.push(plus()); needs.push(div().child(format!("{red} red beast of any kind")).into_any_element()) }
            if needs.is_empty() { needs.push(div().child("This Beast Alone").into_any_element()) }
            div().flex().flex_col().flex_none().gap(self.z(1.)).px(self.z(12.)).py(self.z(5.)).when(i + 1 < n, |d| d.border_b_1().border_color(LINE_SOFT))
                .child(div().placed(SharedString::from(format!("recipe/{i}"))).font_weight(gpui::FontWeight::MEDIUM).child(r.title.clone()).tooltip(tip(r.words.clone())))
                .child(self.small().flex().flex_wrap().items_baseline().gap_x(self.z(5.)).gap_y(self.z(2.)).text_color(DIM).children(needs))
                .when(!r.others.is_empty(), |d| d.child(self.small().flex().items_baseline().gap(self.z(5.)).child(div().text_color(FAINT).child("All")).child(price(&r.cost))))
        }).collect();
        let keep = a.keep.map(|k| self.small().placed("keep").flex().items_center().gap(self.z(6.)).px(self.z(12.)).py(self.z(5.)).text_color(UP).when(n > 0, |d| d.border_b_1().border_color(LINE))
            .child(icon('\u{f1b8}', SM * self.k())).child(format!("{k}% chance this beast isn't used up"))
            .tooltip(tip(format!("The trade site can't search for this. Listings that have it show a {k}% keep tag."))));
        self.boxed().child(self.head().id("altar-name").tooltip(tip("[[Click]] a beast to price check it")).justify_between().child("Blood Altar").children((n > 0).then(|| self.count(format!("{n} Recipe{}", if n > 1 { "s" } else { "" })))))
            .children(keep).when(n > 0, |d| d.child(self.list("altar".into(), window).children(rows)))
    }

    fn failed(&self, why: &str, cx: &mut Context<Self>) -> AnyElement {
        div().flex().items_center().justify_between().gap(self.z(8.)).px(self.z(12.)).py(self.z(6.)).bg(ca(0xe0675a, 0.14)).text_color(DOWN)
            .child(div().min_w_0().child(why.to_string())).child(button("related-retry").child("Try Again").on_click(cx.listener(|this, _, _, cx| this.refresh(cx)))).into_any_element()
    }
}

/// A keystone's tooltip, framed as the passive tree frames them. PoE 1 only.
/// A lineage gem's chance on hover: what it's from, and the passives that raise it.
pub fn raises_tip(name: &str, of: &woke_net::boss2::Origin) -> impl Fn(&mut Window, &mut gpui::App) -> gpui::AnyView + 'static {
    let (head, basis, lines) = of.hover(name);
    woke_ui::parts::bits::parted_tip(head, basis, woke_net::boss2::RAISES, lines)
}
fn keystone_tip(name: String, lines: impl Iterator<Item = String>, note: String) -> impl Fn(&mut Window, &mut gpui::App) -> gpui::AnyView + 'static {
    words_tip(false, "unique", name, vec![lines.map(|l| (l, MAGIC)).collect(), vec![(note, FAINT)]])
}

impl Side {
    /// What a click in its menu did, where no window over it can say so.
    pub fn say(&mut self, words: String, undo: Option<super::ties::Undo>, cx: &mut Context<Self>) {
        let stays = std::time::Duration::from_millis(if undo.is_some() { 6000 } else { 2500 });
        (self.said, self.said_at) = (Some((words.into(), undo)), std::time::Instant::now());
        self.said_gone = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(stays).await;
            let _ = this.update(cx, |this, cx| { this.said = None; cx.notify() });
        }));
        cx.notify();
    }
    /// When its line with an Undo came up.
    pub fn undo_since(&self) -> Option<std::time::Instant> { self.said.as_ref().filter(|s| s.1.is_some()).map(|_| self.said_at) }
    /// The Undo of its line, by its button or Ctrl + Z.
    pub fn undo_said(&mut self, cx: &mut Context<Self>) {
        self.said_gone = None;
        if let Some((_, Some(undo))) = self.said.take() { cx.defer(move |cx| undo(cx)) }
        cx.notify();
    }
    fn said_line(&self, cx: &mut Context<Self>) -> Option<Div> {
        let (words, undo) = self.said.as_ref()?;
        let undo = undo.as_ref().map(|_| woke_ui::widgets::undo_word("side-undo").on_click(cx.listener(|this, _, _, cx| this.undo_said(cx))));
        Some(woke_ui::widgets::note(words.clone(), undo).occlude().children(woke_ui::places::word(|| format!("note {words}"))).debug_selector(|| "side-said".into()))
    }
}

impl MenuHost for Side {
    fn item_menu(&mut self) -> &mut Option<ItemMenu> { &mut self.menu }
    fn act(&mut self, act: Act, item: Entry, cx: &mut Context<Self>) {
        match act {
            Act::Price => self.check(item.check.map(|c| *c), cx),
            Act::Trade => cx.emit(SideEvent::Open(item.trade)),
            _ => if let Some((words, undo)) = item_menu::copy_or_wiki(act, &item, cx) { cx.emit(SideEvent::Say(words, undo)) },
        }
    }
    fn show_in(&mut self, unit: PriceUnit, cx: &mut Context<Self>) { cx.emit(SideEvent::Unit(unit)) }
}

impl Render for Side {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let _still = crate::as_the_check();
        if !self.fitted && self.surely_fits(window.viewport_size().height.into()) { (self.fitted, self.shown) = (true, true); self.look_up_fallen(cx) }
        let menu = self.menu.as_ref().map(|m| item_menu::layer(m, None, self.about.unit, self.about.poe2(), cx));
        // The card's own menu shows with no list too.
        let Some(l) = self.loaded.as_ref().filter(|_| !self.is_empty()) else { return div().children(self.said_line(cx).map(|d| div().w(px(320.)).child(d))).children(menu) };
        let mut boxes: Vec<Div> = vec![];
        if !l.no_list() || self.filter.is_some() {
            let mut parts = vec![];
            if let Some(e) = &l.list.error { parts.push(self.failed(e, cx)) }
            if l.list.tier.is_some() || self.filter.is_some() { parts.extend(self.tier(l.list.tier.as_ref(), cx)) }
            if !l.list.keystones.is_empty() { parts.extend(self.keystones(&l.list.keystones, cx)) }
            for s in &l.list.sections { let first = parts.is_empty(); parts.extend(self.section(l, s, first, window, cx)) }
            boxes.push(self.boxed().children(parts));
        }
        if !l.altar.rows.is_empty() || l.altar.keep.is_some() { boxes.push(self.altar(&l.altar, window, cx)) }

        let (screen, this) = (window.viewport_size().height, cx.entity().downgrade());
        let (fitted, card) = (self.fitted, self.card);
        let gap = if self.card { CARD_GAP } else { 24. };
        let reach = self.reach.filter(|_| fitted);
        // The lists reach down to the card's bottom only when they nearly do on their own.
        let long = reach.filter(|r| self.own.get() >= *r * (2. / 3.));
        let (end, own) = (Rc::new(Cell::new(px(0.))), self.own.clone());
        if let Some(last) = boxes.pop() {
            let end = end.clone();
            boxes.push(last.when(long.is_some(), |d| d.flex_grow(1.)).child(canvas(move |b, _, _| end.set(b.top()), |_, _, _, _| ()).h(px(0.)).flex_none()));
        }
        // The card's own note stands over the lists, so nothing moves.
        let said = self.said_line(cx).map(|d| div().absolute().left_0().top(px(if card { 0. } else { gap })).w_full().child(d));
        div().relative().children(super::flash::mark("related")).flex().flex_col().occlude().when(!self.card, |d| d.pt(px(gap))).gap(px(gap)).when(!self.shown, |d| d.opacity(0.))
            .when_some(long, |d, h| d.min_h(h)).children(boxes).children(said).children(menu)
            .child(canvas(move |b, w, cx| {
                let was = own.replace(end.get() - b.top());
                // One more frame, for the reach.
                if card && was != own.get() { let this = this.clone(); w.defer(cx, move |_, cx| { let _ = this.update(cx, |_, cx| cx.notify()); }) }
                if fitted { return }
                let over = f32::from(b.bottom()) - (f32::from(screen) - FIT_MARGIN);
                w.defer(cx, move |_, cx| { let _ = this.update(cx, |this, cx| this.fit(over, cx)); });
            }, |_, _, _, _| ()).absolute().size_full())
    }
}

impl Panel {
    /// A Timeless jewel's conqueror alone with no number, then one search.
    pub fn pick_keystone(&mut self, id: &str, cx: &mut Context<Self>) {
        let trade_id = format!("explicit.pseudo_timeless_jewel_{id}");
        let group = self.preset_mut().stats.iter_mut().find_map(|s| match s {
            FilterOrGroup::Group(g) if g.kind == GroupKind::One && g.stats.iter().any(|r| r.trade_id.contains(&trade_id)) => Some(g),
            _ => None,
        });
        let Some(g) = group else { return };
        (g.meta.disabled, g.expanded) = (false, true);
        for r in &mut g.stats {
            r.disabled = !r.trade_id.contains(&trade_id);
            if !r.disabled && let Some(roll) = &mut r.roll { (roll.min, roll.max) = (None, None) }
        }
        self.changed(cx);
        self.search(false, false, cx);
    }
}
