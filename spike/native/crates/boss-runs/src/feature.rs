//! Boss runs as a part of the app: it knows which boss you stand before, works
//! the numbers out away from the drawing, and changes the settings. The kills
//! and the player's own numbers live there, so there is no file of its own.
use crate::calc::{Weighed, kill_values, to_look_up, weigh};
use crate::nightmare;
use crate::prefs::{self, Edit, Got, Kill, Prefs, Shown, Sort};
use crate::prices::{NoPrices, Poe1, Poe2, Prices, Quote, Spread};
use crate::table::{self, Boss, Tier};
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use woke_feature::facts::Facts;
use woke_feature::zone::{Kind, Zone};
use woke_feature::{Cx, Feature, Log, Lane, Played, topics};
use woke_net::prices::book::PriceBook;
use woke_net::prices::units::{PriceUnit, Rates};
use woke_play::areas::arena_bosses;

pub const KIND: &str = "woke-boss-runs";
/// An older fight's instance is gone.
const BACK: i64 = 3_600_000;

/// What it needs of the rest of the app, asked on its own thread.
pub trait Outside: Send + Sync + 'static {
    /// data/poe2/uniques.json: what each boss there drops.
    fn uniques(&self) -> Option<Vec<u8>>;
    /// The trade site's price of a name, if it was looked up lately.
    fn quote(&self, played: &Played, name: &str) -> Option<Quote>;
    /// When it was looked up with too few listed for a price, if that was lately.
    fn too_few(&self, played: &Played, name: &str) -> Option<f64>;
    /// It's in line to be looked up.
    fn is_asked(&self, name: &str) -> bool;
    /// Looks these up, one at a time; `Do::Quoted` says when there's one more.
    fn look_up(&self, played: &Played, names: &[String]);
    /// Looks one up, before all others.
    fn check(&self, played: &Played, name: &str);
    /// Its window was put away: nothing more is looked up for it.
    fn stop(&self);
    /// The trade site's page of its unidentified copies.
    fn unid_page(&self, played: &Played, name: &str) -> Option<String>;
}

/// PoE 1's or PoE 2's prices, for its picker too.
#[derive(Clone)]
pub enum Shop { One(Arc<Poe1>), Two(Arc<Poe2>) }
impl Shop {
    fn px(&self) -> &dyn Prices { match self { Shop::One(p) => &**p, Shop::Two(p) => &**p } }
    /// poe.ninja's word for what a name is. PoE 2's names need none.
    pub fn kind(&self, name: &str) -> Option<Arc<str>> { match self { Shop::One(p) => p.row(name, None).map(|r| r.kind.clone()), Shop::Two(_) => None } }
    /// The versions of one item.
    pub fn spread(&self, name: &str) -> Option<Spread> { self.px().variants(name, false) }
}

/// For its window and card: cheap to make.
#[derive(Clone, Default)]
pub struct State {
    pub poe2: bool,
    /// When the prices are from; none before there are any.
    pub prices_at: Option<f64>,
    pub prefs: Arc<Prefs>,
    pub sort: Sort,
    pub shown: Shown,
    /// The bosses the window lists, while it's open, in the table's order.
    pub bosses: Arc<Vec<Weighed>>,
    /// Those the arena you're in can hold.
    pub here: Arc<Vec<Weighed>>,
    /// Which of `bosses` is open, and what its logged kills gave.
    pub open: usize,
    pub kill_values: Arc<Vec<f64>>,
    /// Drops of the open boss the trade site can price.
    pub to_look_up: Arc<Vec<String>>,
    /// Being looked up.
    pub asked: Arc<HashSet<String>>,
    /// Looked up, with too few listed for a price, and when.
    pub too_few: Arc<HashMap<String, f64>>,
    pub shop: Option<Shop>,
    /// The bosses of PoE 2 couldn't be read.
    pub no_table: bool,
    /// Turn chaos into what the player reads prices in.
    pub rates: Rates,
    /// Its window's key, and its name if the player gave it one.
    pub hotkey: Option<String>,
    pub title: Option<String>,
    /// How often `OpenHere` picked one: its drops are wanted.
    pub opened: u32,
    /// It works for a window. Not after a fault: the window says so again.
    pub looked_at: bool,
}
impl State {
    /// Without a divine's price, and an exalt's in PoE 2, most asks would be left out of a price.
    pub fn can_check(&self) -> bool { self.rates.divine.is_some() && (!self.poe2 || self.rates.exalt.is_some()) }
}
pub enum Do {
    /// Its window came into sight, or went.
    Open(bool),
    /// It was put away, which minimizing isn't: nothing more is looked up for it.
    Away,
    Edit(Edit),
    /// These dropped just now.
    LogKill { boss: String, drops: Vec<Got> },
    /// The dock's icon: opens on the arena's boss.
    OpenHere,
    /// The same, with the form of a kill open.
    LogHere,
    /// What the open boss drops; or every unidentified one the list leaves out.
    LookUp { all: bool },
    /// One of them, from its row.
    Check(String),
    /// The trade site's prices changed.
    Quoted,
    /// The trade site's page of unidentified copies, in the browser.
    UnidPage(String),
}

pub struct BossRuns {
    out: Arc<dyn Outside>,
    zone: Zone,
    /// Of the settings, to tell whether it's this tool that changed.
    tool: Value,
    unit: PriceUnit,
    open: bool,
    /// Open, or minimized.
    up: bool,
    opened: u32,
    book: Option<(Arc<PriceBook>, Shop)>,
    two: Option<Vec<Arc<Boss>>>,
    now: State,
}
impl BossRuns {
    pub fn new(out: Arc<dyn Outside>) -> BossRuns { BossRuns { out, zone: Zone::default(), tool: Value::Null, unit: PriceUnit::default(), open: false, up: false, opened: 0, book: None, two: None, now: State::default() } }

    /// Every boss of this game.
    fn table(&mut self, prefs: &Prefs, poe2: bool) -> Vec<Arc<Boss>> {
        if !poe2 { return table::poe1().iter().cloned().chain(nightmare::bosses(nightmare::per_kill(prefs))).collect() }
        if self.two.is_none() { self.two = self.out.uniques().and_then(|u| table::poe2(&u).ok()) }
        self.now.no_table = self.two.is_none();
        self.two.clone().unwrap_or_default()
    }
    fn here(&self, all: &[Arc<Boss>], poe2: bool) -> Vec<Arc<Boss>> {
        let z = &self.zone;
        if poe2 { let ids = table::poe2_here(&z.area, z.level); return all.iter().filter(|b| ids.contains(&&*b.id)).cloned().collect() }
        let ids = if z.kind == Some(Kind::Boss) { arena_bosses(&z.area, &z.name).unwrap_or(&[]) } else { &[] };
        table::at_level(all.iter().filter(|b| b.tier != Tier::Nightmare && ids.contains(&&*b.id)).cloned().collect(), z.level)
    }
    /// Reads poe.ninja's rows once a book, and only while somebody looks.
    fn shop(&mut self, cx: &Cx<Self>) -> Option<Shop> {
        let book = cx.prices();
        if book.is_empty() { return None }
        if let Some((of, shop)) = &self.book && Arc::ptr_eq(of, book) { return Some(shop.clone()) }
        let (out, played) = (self.out.clone(), cx.played().clone());
        let quotes = move |n: &str| out.quote(&played, n);
        let shop = if book.poe2 { Shop::Two(Arc::new(Poe2::new(book.clone()).quoted(quotes))) } else { Shop::One(Arc::new(Poe1::new(book).quoted(quotes))) };
        self.book = Some((book.clone(), shop.clone()));
        Some(shop)
    }

    fn word(&self, key: &str) -> Option<String> { self.tool[key].as_str().filter(|t| !t.is_empty()).map(Into::into) }

    /// Works out what is looked at; nothing when nobody does.
    fn work(&mut self, cx: &mut Cx<Self>) {
        cx.changed();
        let poe2 = cx.played().poe2();
        let prefs = Arc::new(Prefs::read(&self.tool, poe2));
        self.now = State { poe2, prices_at: cx.prices().updated_at, prefs: prefs.clone(), sort: prefs::sort(&self.tool), shown: prefs::shown(&self.tool), rates: cx.prices().rates(self.unit), hotkey: self.word("hotkey"), title: self.word("wmTitle"), opened: self.opened, looked_at: self.open, ..State::default() };
        let in_arena = self.zone.kind == Some(Kind::Boss) || (poe2 && !table::poe2_here(&self.zone.area, self.zone.level).is_empty());
        if !self.open && !in_arena { self.book = None; return }
        let table = self.table(&prefs, poe2);
        let here = self.here(&table, poe2);
        let shop = self.shop(cx);
        let px = shop.as_ref().map_or(&NoPrices as &dyn Prices, Shop::px);
        let weighed = |l: &mut dyn Iterator<Item = &Arc<Boss>>| Arc::new(l.map(|b| Weighed::new(weigh(b, poe2, &prefs, px), poe2)).collect::<Vec<_>>());
        self.now.here = weighed(&mut here.iter());
        if self.open {
            // PoE 2 has one kind only, and no such choice.
            let shown = self.now.shown;
            let wanted = |b: &&Arc<Boss>| poe2 || match shown { Shown::All => true, Shown::Uber => b.tier == Tier::Uber, Shown::Pinnacle => b.tier == Tier::Pinnacle, Shown::Nightmare => b.tier == Tier::Nightmare };
            let bosses = weighed(&mut table.iter().filter(wanted));
            self.now.open = bosses.iter().position(|w| w.worth.boss.id == prefs.selected).unwrap_or(0);
            if let Some(w) = bosses.get(self.now.open) {
                self.now.kill_values = Arc::new(kill_values(&w.worth.boss.id, poe2, &prefs, px));
                if shop.is_some() { self.now.to_look_up = Arc::new(to_look_up(&w.worth.boss, poe2, &prefs, px)) }
            }
            self.now.asked = Arc::new(bosses.iter().flat_map(|w| &w.worth.drops).filter(|d| self.out.is_asked(&d.name)).map(|d| d.name.clone()).collect());
            let open = bosses.get(self.now.open).into_iter().flat_map(|w| &w.worth.drops).filter(|d| d.price.chaos.is_none());
            self.now.too_few = Arc::new(open.filter_map(|d| Some((d.name.clone(), self.out.too_few(cx.played(), &d.name)?))).collect());
            self.now.bosses = bosses;
        }
        self.now.shop = shop;
    }
    /// The settings as they are now. True: something of its own is other than before.
    fn look(&mut self, cx: &Cx<Self>) -> bool {
        let now = (cx.tool(KIND), woke_choices::unit(&cx.settings(), cx.played().poe2()));
        let other = now.0 != self.tool || now.1 != self.unit;
        (self.tool, self.unit) = now;
        other
    }
    fn edit(&self, e: Edit, cx: &Cx<Self>) {
        let poe2 = cx.played().poe2();
        cx.change_tool(KIND, |w| prefs::change(w, poe2, e));
    }
}

impl Feature for BossRuns {
    const KINDS: &'static [&'static str] = &[KIND];
    type State = State;
    type Do = Do;

    fn state(&self) -> State { self.now.clone() }
    fn start(&mut self, cx: &mut Cx<Self>) {
        self.look(cx);
        self.work(cx);
    }
    fn act(&mut self, what: Do, cx: &mut Cx<Self>) {
        match what {
            Do::Open(on) => {
                self.open = on;
                self.up |= on;
                self.work(cx);
            }
            Do::Away => {
                self.up = false;
                self.out.stop();
            }
            // The settings come back changed, and with them the numbers.
            Do::Edit(e) => self.edit(e, cx),
            Do::LogKill { boss, drops } => {
                let league = Some(cx.played().league.to_string()).filter(|l| !l.is_empty());
                self.edit(Edit::Kill { boss, kill: Kill { ts: cx.now() as f64, drops, league, saved: Value::Null }, at: None }, cx)
            }
            Do::OpenHere | Do::LogHere => {
                let here = &self.now.here;
                let Some(w) = here.iter().find(|w| w.worth.boss.id == self.now.prefs.selected).or_else(|| here.iter().find(|w| !w.worth.drops.is_empty())).or(here.first()) else { return };
                let tier = match w.worth.boss.tier { Tier::Uber => Shown::Uber, Tier::Pinnacle => Shown::Pinnacle, Tier::Nightmare => Shown::Nightmare };
                let id = w.worth.boss.id.clone();
                self.edit(Edit::Select(id.clone()), cx);
                // The list mustn't hide the one it opens on.
                if !self.now.poe2 && self.now.shown != Shown::All && self.now.shown != tier { self.edit(Edit::Show(Shown::All), cx) }
                if matches!(what, Do::LogHere) { cx.open(KIND, json!({ "log": id })) } else { self.opened += 1; self.work(cx) }
            }
            Do::LookUp { all } => {
                // Without a divine's price, what is asked in divines can't be told.
                if self.now.shop.is_none() || !self.now.can_check() { return }
                let names: Vec<String> = if all {
                    let mut had = HashSet::new();
                    self.now.bosses.iter().flat_map(|w| &w.worth.varies).filter(|n| had.insert(*n)).cloned().collect()
                } else { self.now.to_look_up.to_vec() };
                // With no game running it reads the game's items first.
                let (out, played) = (self.out.clone(), cx.played().clone());
                cx.later(Lane::Aside, move || out.look_up(&played, &names), |(), me, cx| {
                    if !me.up { me.out.stop() }
                    me.work(cx);
                });
            }
            Do::Check(name) => {
                if self.now.shop.is_none() || !self.now.can_check() { return }
                let (out, played) = (self.out.clone(), cx.played().clone());
                cx.later(Lane::Aside, move || out.check(&played, &name), |(), me, cx| me.work(cx));
            }
            Do::UnidPage(name) => {
                let (out, played) = (self.out.clone(), cx.played().clone());
                cx.later(Lane::Aside, move || out.unid_page(&played, &name), |url, _, cx| if let Some(url) = url { cx.link(&url) });
            }
            Do::Quoted => if self.open || !self.now.here.is_empty() { self.work(cx) },
        }
    }
    fn back_to(&self, cx: &Cx<Self>) -> Option<i64> { Some(cx.now() - BACK) }
    fn log(&mut self, log: Log<'_>, cx: &mut Cx<Self>) {
        let facts = Facts::of(cx.played().game);
        let moved = log.lines().iter().filter_map(|l| l.said.as_ref()).fold(false, |m, s| self.zone.hear(facts, s, log.live()) | m);
        if moved { self.work(cx) }
    }
    fn played(&mut self, was: &Played, cx: &mut Cx<Self>) {
        let now = cx.played();
        let shut = was.running && !now.running;
        if was.same_place(now) && was.league_start == now.league_start && !shut { return }
        // You're in no arena once the game is shut.
        if was.game != now.game || shut { self.zone = Zone::default() }
        // How long a trade price counts goes by the league's start.
        self.book = None;
        self.look(cx);
        self.work(cx);
    }
    fn prices(&mut self, cx: &mut Cx<Self>) { self.work(cx) }
    /// PoE 2's bosses come from the game data.
    fn told(&mut self, topic: &str, _: &Value, cx: &mut Cx<Self>) {
        if topic == topics::DATA && (self.two.take().is_some() || self.now.no_table) { self.work(cx) }
    }
    fn settings(&mut self, cx: &mut Cx<Self>) {
        if self.look(cx) { self.work(cx) }
    }
    fn stop(&mut self, _: &mut Cx<Self>) { self.out.stop() }
}
