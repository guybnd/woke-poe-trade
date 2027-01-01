//! The map strips' common parts: Map mods' own settings, what each strip found
//! out about the open check, a rating chip and the Any / Has / Not switch.
use woke_ui::beside::Beside as _;
use woke_base::lock;
use woke_ui::places::Placed as _;
use super::Panel;
use gpui::{AnyElement, AnyView, ClickEvent, Context, Entity, MouseButton, MouseDownEvent, Pixels, Point, Render, Rgba, SharedString, Stateful, Subscription, Window, anchored, deferred, div, prelude::*, px};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::{Duration, Instant};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};
use woke_base::file::cache;
use woke_boss_runs::nightmare::{self, Vaults};
use woke_price::RowId;
use woke_price::maps::check::{self, MapCheck};
use woke_price::maps::poe2::{self, Remnants, WaystoneMods};
use woke_price::maps::settings::{Deleted, MapMods, Rating};
use woke_price::maps::{State, board, catalog::Catalog, strip, tablet, valdo};
use woke_ui::text_input::Field;
use woke_ui::look;
use woke_ui::theme::*;
use woke_ui::widgets::{tip, tip_frame};

/// Today's `--w-panel`, `--w-panel-2`, `--w-panel-3` and `--w-accent-fg`.
pub(crate) const ZONE: Rgba = ca(0x0a0806, 0.96);
pub(crate) const RAISED: Rgba = c(0x1a1713);
pub(crate) const HIGH: Rgba = c(0x29241d);
pub(crate) const ON_ACCENT: Rgba = c(0x17130c);
/// The lists open and shut are kept under these names.
pub(crate) const NIGHTMARE: &str = "nightmare-strip";
pub(crate) const GRID: &str = "nightmare-grid";
pub(crate) const VALDO: &str = "valdo-list";

pub(crate) fn faint(colour: Rgba, a: f32) -> Rgba { Rgba { a, ..colour } }

// ---- what is kept ----

/// Hears of a change made here: the settings as they were, and as they are.
type Tell = Box<dyn Fn(MapMods, MapMods) + Send + Sync>;

/// Map mods' settings and the files its strips read, shared by a game's checks.
pub struct Store {
    kept: PathBuf,
    data: PathBuf,
    set: Mutex<MapMods>,
    tell: OnceLock<Tell>,
    folds: Mutex<BTreeMap<String, bool>>,
    /// How many a seller has at least to count as a bulk one.
    bulk: Mutex<u32>,
    waystone: OnceLock<Option<WaystoneMods>>,
    /// Every map mod: PoE 1's, PoE 2's.
    lists: [OnceLock<Option<Arc<Catalog>>>; 2],
    tablets: OnceLock<Option<Arc<tablet::Mods>>>,
    remnants: OnceLock<Option<Remnants>>,
    vaults: OnceLock<Vaults>,
}
const BULK_FILE: &str = "bulk-least.json";
const BULK_LEAST: u32 = 5;
const BULK_RANGE: (u32, u32) = (2, 50);
const BROUGHT: &str = "map-mods-brought";
fn bytes(file: PathBuf) -> Vec<u8> { std::fs::read(file).unwrap_or_default() }

impl Store {
    pub fn open(kept: &Path, data: &Path) -> Store {
        Store {
            set: Mutex::default(), tell: OnceLock::new(),
            folds: Mutex::new(serde_json::from_slice(&bytes(kept.join("folds.json"))).unwrap_or_default()),
            bulk: Mutex::new(serde_json::from_slice::<u32>(&bytes(kept.join(BULK_FILE))).map_or(BULK_LEAST, |n| n.clamp(BULK_RANGE.0, BULK_RANGE.1))),
            kept: kept.into(), data: data.into(), waystone: OnceLock::new(), lists: Default::default(), tablets: OnceLock::new(), remnants: OnceLock::new(), vaults: OnceLock::new(),
        }
    }
    pub(crate) fn set(&self) -> MutexGuard<'_, MapMods> { lock(&self.set) }
    fn write(&self, name: &str, json: serde_json::Result<Vec<u8>>) {
        let _ = json.map(|b| cache(&self.kept.join(name), &b));
    }
    pub fn on_change(&self, tell: impl Fn(MapMods, MapMods) + Send + Sync + 'static) { let _ = self.tell.set(Box::new(tell)); }
    /// As the app's settings have them now: the Map mods page changes them too. True: that's news.
    /// None: its window was never set up.
    pub fn know(&self, on: bool, kept: Option<MapMods>) -> bool {
        let mut set = self.set();
        let now = match kept {
            _ if !on => MapMods::off(),
            Some(kept) => kept,
            None => MapMods { valdo_seen: set.valdo_seen.clone(), ..MapMods::default() },
        };
        let news = *set != now;
        *set = now;
        news
    }
    /// What an older version kept in a file of its own, until `brought`. The file stays where it is.
    pub fn old(&self) -> Option<MapMods> {
        if self.kept.join(BROUGHT).exists() { return None }
        serde_json::from_slice::<MapMods>(&std::fs::read(self.kept.join("map-mods.json")).ok()?).ok().map(MapMods::mended)
    }
    pub fn brought(&self) { self.write(BROUGHT, Ok(b"map-mods.json is in the app's settings now".to_vec())) }
    /// Changes the settings. The overlay keeps them. Nothing to change with the tool off.
    pub(crate) fn change<R>(&self, f: impl FnOnce(&mut MapMods) -> R) -> R {
        let mut set = self.set();
        let was = set.clone();
        let out = f(&mut set);
        if *set == was { return out }
        if !was.on { *set = was; return out }
        if let Some(tell) = self.tell.get() { tell(was, set.clone()) }
        out
    }
    pub(crate) fn bulk_least(&self) -> u32 { *lock(&self.bulk) }
    /// True: it's another number.
    pub(crate) fn set_bulk_least(&self, n: f64) -> bool {
        let to = n.clamp(BULK_RANGE.0.into(), BULK_RANGE.1.into()) as u32;
        if std::mem::replace(&mut *lock(&self.bulk), to) == to { return false }
        self.write(BULK_FILE, serde_json::to_vec(&to));
        true
    }
    pub(crate) fn is_open(&self, name: &str, start: bool) -> bool {
        lock(&self.folds).get(name).copied().unwrap_or(start)
    }
    pub(crate) fn fold(&self, name: &str, open: bool) {
        let mut f = lock(&self.folds);
        f.insert(name.into(), open);
        let _ = serde_json::to_vec(&*f).map(|b| cache(&self.kept.join("folds.json"), &b));
    }
    fn list(&self, data: &woke_core::GameData) -> Option<Arc<Catalog>> {
        let poe2 = data.is_poe2();
        self.lists[usize::from(poe2)].get_or_init(|| super::map_board::catalog(data, if poe2 { self.waystone() } else { None })).clone()
    }
    pub(crate) fn waystone(&self) -> Option<&WaystoneMods> {
        self.waystone.get_or_init(|| WaystoneMods::read(&bytes(self.data.join("poe2/waystone-mods.json"))).ok()).as_ref()
    }
    /// Every tablet mod.
    pub(crate) fn tablets(&self, data: &woke_core::GameData) -> Option<Arc<tablet::Mods>> {
        self.tablets.get_or_init(|| Some(Arc::new(tablet::Mods::new(data, self.waystone()?)))).clone()
    }
    fn remnants(&self) -> Option<&Remnants> {
        self.remnants.get_or_init(|| Remnants::read(&bytes(self.data.join("poe2/expedition-mods.json"))).ok()).as_ref()
    }
    fn vaults(&self) -> &Vaults {
        self.vaults.get_or_init(|| Vaults::read(&bytes(self.data.join("league/vaults.json"))).unwrap_or_default())
    }
}

// ---- what the open check has ----

/// A mod a rating chip rates.
#[derive(Clone, PartialEq)]
pub(crate) enum Rated { Map(String), Poe2(poe2::Tab, String), Valdo(String) }

pub(crate) enum MapMenu { Rate { at: Point<Pixels>, of: Rated, now: Rating }, Farm { at: Point<Pixels>, of: board::Farm }, /** A saved tablet search's. */ Tablet { at: Point<Pixels>, id: String }, Profiles(Point<Pixels>) }
/// A farming button being named: a new one, or the saved one `of`.
pub(crate) struct Naming { pub field: Entity<Field>, pub _events: Subscription, pub of: Option<String> }
type Box_ = (Entity<Field>, Subscription);

#[derive(Default)]
pub(crate) struct Maps {
    /// It opens as the plain map: white and magic ones have nothing to ask for.
    pub plain: bool,
    pub strip: strip::Strip,
    pub facts: Option<Rc<strip::Facts>>,
    /// Kept until a rating changes.
    pub check: Option<MapCheck>,
    /// A map's or waystone's box, and the mods it can have.
    pub board: Option<Rc<board::Facts>>,
    pub list: Option<Arc<Catalog>>,
    pub picking: Option<super::map_board::Picking>,
    pub poe2: Option<Rc<poe2::Facts>>,
    /// A tablet's box.
    pub tablet: tablet::Strip,
    pub tablet_facts: Option<Rc<tablet::Facts>>,
    pub finder: Option<super::tablet_board::Finder>,
    /// The mods behind the verdict are listed.
    pub why_open: bool,
    fresh: bool,
    pub valdo: valdo::Strip,
    pub valdo_mods: Vec<String>,
    pub valdo_facts: Option<Rc<valdo::Facts>>,
    pub nightmare: Option<Rc<nightmare::Facts>>,
    /// Rows a strip stands in for, kept off the list.
    pub owned: HashSet<RowId>,

    /// The map strip's mod list is folded.
    pub shut: bool,
    pub kinds_open: bool,
    /// When a press beside one of them shut it.
    shut_at: Option<Instant>,
    pub menu: Option<MapMenu>,
    pub mins: HashMap<&'static str, Box_>,
    pub naming: Option<Naming>,
    pub deleted: Option<Deleted>,
    /// How many were, so each one's Undo stays its whole time.
    pub deletes: usize,
    /// Another goal or template was picked since.
    pub picked_since: bool,
    /// The Valdo reward's search box, and its matches.
    pub reward: Option<Box_>,
    pub rewards: Vec<woke_core::BaseType>,
    pub adding: Option<Box_>,
    pub saved: bool,
    /// The Valdo row under the mouse.
    pub over: Option<usize>,
    pub vaults_tab: bool,
    pub vault: Option<String>,
}

/// A map has one search, and a button that asks for nothing but the map: its Bulk search was the same thing. True: it was to open on that.
pub(crate) fn one_search(item: &woke_core::ParsedItem, all: &mut woke_price::Presets) -> bool {
    const BULK: &str = "filters.preset_bulk";
    let Some(i) = all.presets.iter().position(|p| p.id == BULK).filter(|_| all.presets.len() > 1 && item.category == Some(woke_core::parser::meta::ItemCategory::Map)) else { return false };
    all.presets.remove(i);
    let plain = all.active == BULK;
    if plain { all.active = all.presets[0].id }
    plain
}
impl Maps {
    pub(crate) fn opened(plain: bool) -> Self { Maps { plain, ..Default::default() } }
    pub(crate) fn shut_lists(&mut self) {
        self.kinds_open = false;
        self.shut_at = Some(Instant::now());
    }
    /// This same press shut it, so it must not open it again.
    pub(crate) fn just_shut(&self) -> bool { self.shut_at.is_some_and(|t| t.elapsed() < Duration::from_millis(50)) }
}

impl Panel {
    pub(crate) fn is_nightmare(&self) -> bool { !self.data.is_poe2() && self.item.info.ref_name == nightmare::MAP }
    pub(crate) fn is_valdo(&self) -> bool { self.item.map_completion_reward.is_some() }
    /// The map strip or a Valdo map's stands above the list.
    pub(crate) fn on_strip(&self) -> bool { self.maps.board.is_some() || self.maps.facts.is_some() || self.maps.tablet_facts.is_some() || self.is_valdo() }

    /// Works out every strip for the check as it is now, once a change.
    pub(crate) fn map_facts(&mut self) {
        let kit = self.kit.clone();
        let (data, item) = (self.data.clone(), self.item.clone());
        let set = kit.maps.set();
        if !std::mem::replace(&mut self.maps.fresh, true) {
            let on_board = board::is_shown(&item, data.is_poe2(), &set);
            self.maps.list = if on_board { kit.maps.list(&data) } else { None };
            self.maps.check = if data.is_poe2() { on_board.then(board::no_check) } else { (on_board || strip::is_shown(&item, &set)).then(|| check::check(&data, &item, &set)) };
            self.maps.poe2 = if !data.is_poe2() || tablet::is_shown(&item, &set) { None } else if poe2::is_expedition(&item.info.ref_name) {
                kit.maps.remnants().and_then(|r| poe2::expedition(&item.info.ref_name, r, &set))
            } else if poe2::Tab::of(&item.raw_text).is_some() {
                kit.maps.waystone().and_then(|w| poe2::waystone(&item.raw_text, w, &set))
            } else { None }.map(Rc::new);
        }
        let i = self.at();
        (self.maps.facts, self.maps.board) = (None, None);
        if let Some(check) = &self.maps.check {
            let mut at = strip::At { data: &data, item: &item, check, preset: &mut self.presets.presets[i] };
            if let Some(list) = &self.maps.list {
                let with = board::With { list, families: data.is_poe2().then(|| kit.maps.waystone()).flatten() };
                // What you farm decides what starts on: once a preset, before anything is clicked.
                self.maps.strip.open_board(&mut at, &with, &set, &|f| kit.choices.get(f).is_some());
                if std::mem::take(&mut self.maps.plain) { self.maps.strip.toggle_base(&mut at) }
                self.maps.board = Some(Rc::new(self.maps.strip.board(&at, &with, &set)));
            } else if !data.is_poe2() { self.maps.facts = Some(Rc::new(self.maps.strip.facts(&at))) }
        }
        if self.is_valdo() {
            self.maps.valdo_mods = valdo::map_mods(&data, &item, self.stats());
            self.maps.valdo_facts = Some(Rc::new(self.maps.valdo.facts(&self.maps.valdo_mods, &item, self.preset(), &set)));
        }
        self.maps.tablet_facts = None;
        if data.is_poe2() && tablet::is_shown(&item, &set) && let Some(mods) = kit.maps.tablets(&data) {
            let mut at = tablet::At { data: &data, item: &item, mods: &mods, preset: &mut self.presets.presets[i] };
            self.maps.tablet.open(&mut at, &set);
            self.maps.tablet_facts = self.maps.tablet.facts(&mut at, &set).map(Rc::new);
        } else if self.maps.tablet.without_box(&mut self.presets.presets[i]) { self.boxes.retain(|b, _| !matches!(b, super::numbers::NumberBox::Add(_))) }
        self.maps.owned = strip::owned(self.stats(), self.maps.facts.is_some() || self.maps.board.is_some());
        if let Some(b) = &self.maps.board { self.maps.owned.extend(b.owned.iter().copied()) }
        if let Some(t) = &self.maps.tablet_facts { self.maps.owned.extend(t.owned.iter().copied()) }
    }

    /// Runs one step of the map strip and lays the check out again.
    pub(crate) fn strip_step(&mut self, cx: &mut Context<Self>, f: impl FnOnce(&mut strip::Strip, &mut strip::At)) {
        self.strip_edit(f);
        self.changed(cx);
    }
    pub(crate) fn strip_edit<R>(&mut self, f: impl FnOnce(&mut strip::Strip, &mut strip::At) -> R) -> Option<R> {
        let i = self.at();
        let check = self.maps.check.as_ref()?;
        Some(f(&mut self.maps.strip, &mut strip::At { data: &self.data, item: &self.item, check, preset: &mut self.presets.presets[i] }))
    }

    /// Does something to the list's own rows only: the strips' are not its to tick.
    pub(crate) fn beside_strips<R>(&mut self, f: impl FnOnce(&mut Panel) -> R) -> R {
        let owned = std::mem::take(&mut self.maps.owned);
        let (at, mut aside) = (self.at(), vec![]);
        let stats = &mut self.presets.presets[at].stats;
        for i in (0..stats.len()).rev() { if owned.contains(&stats[i].head().id) { aside.push((i, stats.remove(i))) } }
        let out = f(self);
        let stats = &mut self.presets.presets[at].stats;
        for (i, row) in aside.into_iter().rev() { stats.insert(i.min(stats.len()), row) }
        self.maps.owned = owned;
        out
    }

    pub(crate) fn rate(&mut self, of: &Rated, to: Rating, cx: &mut Context<Self>) {
        let (kit, data, item) = (self.kit.clone(), self.data.clone(), self.item.clone());
        self.maps.menu = None;
        kit.maps.change(|set| match of {
            Rated::Map(matcher) => check::rate(&data, &item, set, matcher, to),
            Rated::Poe2(tab, key) => tab.ratings_mut(&mut set.poe2).rate(&[key], to),
            Rated::Valdo(m) => self.maps.valdo.rate(&self.maps.valdo_mods, set, m, to),
        });
        self.maps.fresh = false;
        self.changed(cx);
        self.narrow(false, cx);
        if self.is_valdo() && self.listings.is_some() { self.recount(cx) }
    }

    /// The same from the menu: it says for how many it counts, and has an Undo.
    pub(crate) fn rate_said(&mut self, of: &Rated, was: Rating, to: Rating, cx: &mut Context<Self>) {
        self.rate(of, to, cx);
        let every = match of { Rated::Poe2(poe2::Tab::Waystone, _) => "waystone", Rated::Poe2(poe2::Tab::Tablet, _) => "tablet", Rated::Poe2(poe2::Tab::Expedition, _) => "Logbook", _ => "map" };
        let word = super::map_board::rating_word(to);
        let (me, of) = (cx.entity().downgrade(), of.clone());
        self.say_with(if to == Rating::Ok { format!("Not rated any more, on any {every}") } else { format!("Now {word} on every {every}") }, Some(Rc::new(move |cx| { let _ = me.update(cx, |this, cx| this.rate(&of, was, cx)); })), cx);
    }

    /// Map mods' settings changed elsewhere: on its page, or it was switched on or off.
    pub fn know_maps(&mut self, on: bool, kept: Option<MapMods>, cx: &mut Context<Self>) {
        if !self.kit.maps.know(on, kept) { return }
        self.maps.fresh = false;
        self.maps.menu = None;
        self.changed(cx);
        self.narrow(false, cx);
        if self.is_valdo() && self.listings.is_some() { self.recount(cx) }
    }

    /// Weighs the five maps off the drawing thread: it looks through every price.
    pub(crate) fn weigh_nightmare(&mut self, cx: &mut Context<Self>) {
        if !self.is_nightmare() { return }
        let Some(market) = &self.market else { return };
        let (book, kit) = (market.prices.book(), self.kit.clone());
        let mine = cx.try_global::<super::ties::Ties>().map(|t| t.bosses.clone()).unwrap_or_default();
        if book.is_empty() { self.maps.nightmare = None; return cx.notify() }
        let of = book.league.clone();
        let done = cx.background_spawn(async move { nightmare::facts(&book, kit.maps.vaults(), &mine) });
        cx.spawn(async move |this, cx| {
            let facts = done.await;
            let _ = this.update(cx, |this, cx| {
                // Another league was picked meanwhile.
                if this.market.as_ref().is_none_or(|m| m.prices.book().league != of) { return }
                this.maps.nightmare = Some(Rc::new(facts));
                cx.notify();
            });
        }).detach();
    }

    /// What Esc closes first, if any of it is open.
    pub(crate) fn shut_map_parts(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let m = &mut self.maps;
        let open = m.menu.take().is_some() || m.naming.take().is_some() || m.reward.take().is_some()
            || std::mem::take(&mut m.kinds_open) || m.picking.take().is_some() || m.finder.take().is_some();
        let typed = !open && m.adding.as_ref().is_some_and(|(f, _)| f.read(cx).is_focused(window) && !f.read(cx).text().is_empty());
        if typed && let Some((f, _)) = &m.adding { f.update(cx, |f, cx| f.set("", cx)) }
        if open || typed { cx.notify() }
        open || typed
    }

    // ---- shared drawing ----

    pub(crate) fn rate_chip_for(&self, id: (&'static str, usize), of: Rated, now: Rating, profile: Option<&str>, cx: &mut Context<Self>) -> AnyElement {
        let colour = rating_colour(now);
        let title = format!("{}{}\n[[Click]] Bad, Care, Good, none\n[[Right-click]] Pick one", now.title(), profile.map_or(String::new(), |p| format!(". Saved to {p}")));
        let (next, menu) = (of.clone(), of);
        rating_box(div().placed(id), now).map(|d| if self.data.is_poe2() { d.label(XS) } else { d.num(XS) }).w(px(37.4)).flex().justify_center().cursor_pointer()
            .hover(move |s| match colour { Some(_) => s, None => s.border_color(LINE_STRONG).text_color(FG) })
            .tooltip(tip(title)).child(now.word())
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| { cx.stop_propagation(); this.rate(&next, now.next(), cx) }))
            .on_mouse_down(MouseButton::Right, cx.listener(move |this, e: &MouseDownEvent, _, cx| {
                cx.stop_propagation();
                this.maps.menu = Some(MapMenu::Rate { at: e.position, of: menu.clone(), now });
                cx.notify();
            }))
            .into_any_element()
    }

    /// The Any, Has, Not switch.
    pub(crate) fn states(&self, id: (&'static str, usize), now: State, title: fn(State) -> &'static str, cx: &mut Context<Self>, set: impl Fn(&mut Panel, State, &mut Context<Panel>) + Clone + 'static) -> AnyElement {
        segment().children(State::ALL.into_iter().enumerate().map(|(i, s)| {
            let set = set.clone();
            div().placed((id.0, id.1 * 3 + i)).px(px(6.)).text_size(XS).text_color(DIM).cursor_pointer().when(i > 0, |d| d.border_l_1().border_color(LINE))
                .map(|d| if s != now { d.hover(|h| h.bg(CHIP_GROUND)) } else { d.text_color(FG).bg(match s { State::Any => RAISED, State::Has => faint(UP, 0.28), State::Not => faint(DOWN, 0.28) }) })
                .tooltip(tip(title(s))).child(s.label())
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| { cx.stop_propagation(); set(this, s, cx) }))
        })).into_any_element()
    }

    /// The menu open over a strip: a rating to pick, or a profile.
    pub(crate) fn map_menu(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let line = |id: usize, on: bool, text: SharedString| div().placed(("map-menu", id)).flex().items_center().gap(px(8.)).h(look::tall(24.)).px(px(8.)).rounded(px(2.)).cursor_pointer()
            .hover(|s| s.bg(ACCENT_SOFT)).child(div().w(px(12.)).when(on, |d| d.child(icon('\u{f00c}', px(11.)).text_color(GOLD)))).child(text);
        let (at, lines): (_, Vec<AnyElement>) = match self.maps.menu.as_ref()? {
            MapMenu::Rate { at, of, now } => (*at, Rating::ALL.into_iter().enumerate().map(|(i, r)| {
                let (of, now) = (of.clone(), *now);
                let hint = match r { Rating::Deadly => "your build can't run it", Rating::Warn => "runnable, but watch out", Rating::Good if matches!(of, Rated::Poe2(poe2::Tab::Tablet, _)) => "high value: starts in the search", Rating::Good => "you want it", Rating::Ok => "" };
                line(i, r == now, super::map_board::rating_word(r).into()).when_some(rating_colour(r), |d, c| d.text_color(c)).child(div().text_size(XS).text_color(DIM).child(hint)).on_click(cx.listener(move |this, _, _, cx| {
                    if r == now { this.maps.menu = None; cx.notify() } else { this.rate_said(&of, now, r, cx) }
                })).into_any_element()
            }).chain(std::iter::once(div().placed("map-menu-all").mt(px(3.)).pt(px(3.)).border_t_1().border_color(LINE).flex().items_center().h(look::tall(26.)).px(px(8.)).cursor_pointer().text_color(ACCENT).hover(|s| s.bg(ACCENT_SOFT)).child("All Ratings in Map Mods")
                .on_click(cx.listener(|this, _, _, cx| { this.maps.menu = None; cx.emit(super::PanelEvent::MapMods); cx.notify() })).into_any_element())).collect()),
            MapMenu::Tablet { at, id } => (*at, ["Replace with Current Search", "Rename", "Delete"].into_iter().enumerate().map(|(i, words)| {
                let id = id.clone();
                div().placed(("map-menu", i)).flex().items_center().h(look::tall(24.)).px(px(8.)).rounded(px(2.)).cursor_pointer().hover(|s| s.bg(ACCENT_SOFT)).child(words)
                    .on_click(cx.listener(move |this, _, w, cx| this.tablet_does(i, &id, w, cx))).into_any_element()
            }).collect()),
            MapMenu::Farm { at, of } => (*at, super::map_board::farm_menu(of).into_iter().enumerate().map(|(i, (does, words))| {
                let id = of.id.clone();
                div().placed(("map-menu", i)).flex().items_center().h(look::tall(24.)).px(px(8.)).rounded(px(2.)).cursor_pointer().hover(|s| s.bg(ACCENT_SOFT)).child(words)
                    .on_click(cx.listener(move |this, _, w, cx| this.farm_does(does, &id, w, cx))).into_any_element()
            }).collect()),
            MapMenu::Profiles(at) => {
                let set = self.kit.maps.set();
                (*at, set.profiles.iter().enumerate().map(|(i, p)| {
                    let id = p.id;
                    line(i, id == set.profile().id, p.name.clone().into()).on_click(cx.listener(move |this, _, _, cx| this.pick_profile(id, cx))).into_any_element()
                }).collect())
            }
        };
        Some(deferred(anchored().position(at).snap_to_window_with_margin(px(8.)).child(self.frame.reaches(woke_ui::parts::moves::menu("menu comes", 
            woke_ui::widgets::on_sheet(div().placed("map-menu").occlude().min_w(px(120.)).p(px(4.)).flex().flex_col()
                .body(MD).text_color(FG)
                .children(lines)).shuts_beside(cx, |this, _| this.maps.menu.take().is_some()))))).with_priority(10).into_any_element())
    }

    /// For off-screen drawing: a click on one part of a strip, `not=Extra Lightning`.
    pub(crate) fn map_step(&mut self, step: &str, window: &mut Window, cx: &mut Context<Self>) {
        let (what, text) = step.split_once('=').unwrap_or((step, ""));
        if self.board_steps(what, text, window, cx) { return cx.notify() }
        let has = |s: &str| s.contains(text);
        let state = match what { "has" => Some(State::Has), "not" => Some(State::Not), _ => None };
        let row = self.maps.facts.as_ref().and_then(|f| f.rows.iter().find(|r| has(&r.text)).map(|r| (r.filter, Rated::Map(r.matcher.clone()))));
        let theirs = self.maps.valdo_facts.as_ref().and_then(|f| f.rows.iter().find(|r| has(&r.text)).map(|r| r.text.clone()));
        let two = self.maps.poe2.as_ref().and_then(|f| f.rows.iter().find(|r| has(&r.text)).map(|r| Rated::Poe2(f.tab, r.key.clone())));
        match what {
            _ if state.is_some() => match (row, theirs) {
                (Some((Some(id), _)), _) => self.strip_step(cx, |s, at| s.set_state(at, id, state.unwrap_or(State::Any))),
                (_, Some(m)) => self.set_valdo(&m, state.unwrap_or(State::Any), cx),
                _ => self.say(format!("no such mod: {text}"), cx),
            },
            "bad" | "want" => match row.map(|r| r.1).or(theirs.map(Rated::Valdo)).or(two) {
                Some(of) => self.rate(&of, if what == "bad" { Rating::Deadly } else { Rating::Good }, cx),
                None => self.say(format!("no such mod: {text}"), cx),
            },
            "fold" => { let open = self.mods_open(); self.open_mods(!open, cx) }
            "tile" => if let Some(label) = strip::PROPS.iter().map(|p| p.0).find(|l| *l == text) { self.strip_step(cx, |s, at| s.toggle_prop(at, label)) },
            "kinds" => self.maps.kinds_open = true,
            "name" => self.start_naming(None, window, cx),
            "grid" => self.kit.maps.fold(GRID, true),
            "worth" => self.open_nightmare(true, cx),
            "vaults" => { self.kit.maps.fold(GRID, true); self.maps.vaults_tab = true }
            "reward" => self.open_rewards(text, window, cx),
            _ => self.say(format!("no such map step: {step}"), cx),
        }
        cx.notify();
    }
}

fn rating_colour(r: Rating) -> Option<Rgba> {
    match r { Rating::Deadly => Some(DOWN), Rating::Warn => Some(WARN), Rating::Good => Some(UP), Rating::Ok => None }
}
/// A rating's colours: on the chips, and on a Valdo listing's mods.
pub fn rating_box<T: Styled>(d: T, r: Rating) -> T {
    let d = d.flex_none().px(px(2.)).border_1().rounded(px(2.)).body(XS).line_height(px(16.5)).whitespace_nowrap();
    match rating_colour(r) {
        Some(tone) => d.text_color(tone).border_color(faint(tone, 0.55)).bg(faint(tone, 0.14)),
        None => d.text_color(DIM).border_color(gpui::transparent_black()),
    }
}
pub(crate) fn segment() -> gpui::Div {
    div().flex().flex_none().items_center().border_1().border_color(LINE_STRONG).rounded(px(2.)).overflow_hidden().line_height(px(16.))
}
pub(crate) fn zone() -> gpui::Div {
    div().flex().flex_col().gap(px(4.)).px(px(8.)).py(px(6.)).border_1().border_color(LINE_STRONG).rounded(px(4.)).bg(ZONE).text_color(FG).num(MD)
}
/// Today's small framed button, lit while `on`.
pub(crate) fn tool(id: &'static str, on: bool) -> Stateful<gpui::Div> {
    div().placed(id).flex().flex_none().items_center().gap(px(4.)).px(px(7.)).line_height(px(17.)).border_1().border_color(LINE_STRONG).rounded(px(2.)).text_size(XS).text_color(DIM).bg(RAISED).cursor_pointer()
        .hover(|s| s.text_color(FG)).when(on, |d| d.text_color(FG).border_color(ACCENT).bg(ACCENT_SOFT))
}
pub(crate) fn chevron(open: bool) -> gpui::Div { icon(if open { '\u{f077}' } else { '\u{f078}' }, XS).text_color(DIM) }

/// The "?" with a long explanation.
pub(crate) fn help(id: &'static str, text: &'static str) -> AnyElement {
    woke_ui::parts::bits::info(id, text).on_click(|_, _, cx| cx.stop_propagation()).into_any_element()
}

/// A mod's hover card: its whole text, and a dim line or two under it.
struct ModTip { head: SharedString, lines: Vec<SharedString>, notes: Vec<SharedString> }
impl Render for ModTip {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        tip_frame().max_w(px(380.)).flex().flex_col().items_center().body(MD)
            .child(div().relative().label(LG).text_color(NORMAL).children(woke_ui::places::word(|| self.head.clone())).child(self.head.clone()))
            .child(div().w_full().h(px(1.)).my(px(4.)).bg(LINE_STRONG))
            .children(self.lines.iter().map(|l| div().max_w(px(354.)).text_center().text_color(MAGIC).child(l.clone())))
            .when(!self.notes.is_empty(), |d| d.child(div().w_full().h(px(1.)).my(px(4.)).bg(LINE)))
            .children(self.notes.iter().map(|l| div().max_w(px(354.)).flex().justify_center().text_center().text_color(DIM).child(woke_ui::parts::help::line(l))))
    }
}
/// `notes`: what is said under it.
pub fn mod_tip<H: Into<SharedString>, N: Into<SharedString>>(head: H, text: &str, notes: Vec<N>) -> impl Fn(&mut Window, &mut gpui::App) -> AnyView + 'static + use<H, N> {
    let lines: Vec<SharedString> = text.split('\n').map(str::trim).filter(|l| !l.is_empty()).map(|l| l.to_owned().into()).collect();
    let (head, notes): (SharedString, Vec<SharedString>) = (head.into(), notes.into_iter().flat_map(|n| n.into().lines().map(|l| SharedString::from(l.to_owned())).collect::<Vec<_>>()).collect());
    move |_, cx| {
        woke_ui::widgets::beside_the_mouse(250);
        cx.new(|_| ModTip { head: head.clone(), lines: lines.clone(), notes: notes.clone() }).into()
    }
}
/// A unique's own picture.
pub(crate) fn unique_picture(data: &woke_core::GameData, name: &str, size: f32) -> Option<AnyElement> {
    let found = data.items_by_ref(woke_core::Namespace::Unique, name)?.first()?.icon.clone();
    Some(woke_ui::widgets::item_picture(&found, size))
}
