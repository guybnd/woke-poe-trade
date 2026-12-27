//! Flips as a part of the app: its numbers while its window is in sight, and
//! the best one for its dock card while you're in town. PoE 1 only.
use crate::flips::{self, Best, By, Family, Feeds, Flip, How, Method, Model, Odds, Own, Priced, Row, Rules, Sort, Source, Tribe};
use crate::pages::{self, Reply};
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::Duration;
use woke_base::num::round;
use woke_feature::{Cx, Feature, Lane, Log, Played, facts::Facts, zone::Zone};
use woke_net::js;
use woke_net::prices::overview::Of;
use woke_net::prices::units::{PriceUnit, Rates, Show, worth_a_divine};

/// Named when it only did scarabs; kept, so placed windows carry over.
pub const KIND: &str = "woke-scarab-flip";
const GOOD_MS: f64 = 20. * 60_000.;
/// After one that failed.
const AGAIN_MS: f64 = 5. * 60_000.;
/// So far back the log is read for where you are.
const BACK_MS: i64 = 3 * 3_600_000;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum View { #[default] Buy, Odds, Rare }
impl View {
    pub fn id(self) -> &'static str { match self { View::Buy => "buy", View::Odds => "odds", View::Rare => "rare" } }
    fn of(id: &Value) -> View { [View::Odds, View::Rare].into_iter().find(|v| id == v.id()).unwrap_or_default() }
}

/// The numbers of the open tab.
#[derive(Clone, Debug, PartialEq)]
pub struct Table {
    pub flip: Flip,
    /// Worth flipping, as they are sorted.
    pub buy: Vec<Row>,
    pub rare: Vec<Row>,
    pub odds: Option<Odds>,
}
/// Whether the open family's volume is there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Volume { There, Loading, Missing }

#[derive(Clone, Debug, PartialEq)]
pub struct Shown {
    pub poe2: bool,
    pub league: Arc<str>,
    pub rates: Rates,
    /// When the prices were loaded; none yet while they are.
    pub at: Option<f64>,
    pub families: Vec<&'static Family>,
    pub family: &'static Family,
    pub method: &'static Method,
    pub view: View,
    pub sort: Sort,
    /// You're in town or your hideout: its icon shows.
    pub home: bool,
    /// None with prices there: poe.ninja has none of the family.
    pub table: Option<Arc<Table>>,
    /// One of the family, for its picture.
    pub any: Option<Arc<str>>,
    pub volume: Volume,
    /// The family has weights of the player's own.
    pub own: bool,
    pub best: Option<Best>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Do {
    /// Its window came into sight, or went.
    Look(bool),
    /// Its dock card opened, or closed.
    Card(bool),
    Family(&'static str),
    /// "Show me" of What's new: the tab stays with no price there yet.
    Show(&'static str),
    Method(How),
    View(View),
    Sort(By),
    /// A page of the settings, by its name.
    Settings(&'static str, &'static str),
    /// The settings at the drop weights, those of the family shown.
    Weights,
}

#[derive(Default)]
pub struct Flips {
    look: bool,
    card: bool,
    zone: Zone,
    poe2: bool,
    league: Arc<str>,
    tool: Arc<Value>,
    pick: PriceUnit,
    rates: Rates,
    items: Option<(f64, Vec<Priced>)>,
    /// The last prices the app saved are asked for.
    saved: bool,
    feeds: Feeds,
    /// From when on each is asked for again, and those that are.
    next: HashMap<&'static str, f64>,
    asked: HashSet<&'static str>,
    pinned: Option<&'static Family>,
    table: Option<Arc<Table>>,
    best: Option<Best>,
}

impl Flips {
    /// Something of it is in sight, or its icon is.
    fn wanted(&self) -> bool { !self.poe2 && (self.look || self.card || self.zone.at_home()) }
    fn read(&mut self, cx: &Cx<Self>) {
        self.tool = Arc::new(cx.tool(KIND));
        self.pick = woke_choices::unit(&cx.settings(), self.poe2);
        self.rates.pick = self.pick;
    }
    fn place(&mut self, cx: &mut Cx<Self>) {
        *self = Flips { look: self.look, card: self.card, zone: std::mem::take(&mut self.zone), poe2: cx.played().poe2(), league: cx.played().league.clone(), ..Flips::default() };
        self.read(cx);
        self.again(cx);
    }
    /// What is in sight, asked for and worked out anew.
    fn again(&mut self, cx: &mut Cx<Self>) {
        cx.changed();
        cx.no_tick();
        (self.table, self.best) = (None, None);
        if !self.wanted() { self.items = None; return }
        let book = cx.prices().clone();
        if let Some(at) = book.updated_at.filter(|_| !book.not_live) {
            if self.items.as_ref().is_none_or(|i| i.0 != at) { self.items = Some((at, flips::priced(&book.list()))) }
            self.rates.divine = book.divine;
        } else { self.last_saved(cx) }
        self.volumes(cx);
        let Some((_, items)) = &self.items else { return };
        let rules = Rules::read(&self.tool);
        if self.zone.at_home() || self.card { self.best = flips::best(items, &self.feeds, &rules) }
        if !self.look { return }
        let (family, method) = self.open();
        self.table = flips::price(family, method, items, &self.feeds, &rules).map(|flip| {
            let mut buy = flips::worth(flip.rows(), rules.hide);
            flips::sort(&mut buy, self.sort(flip.has_volume()));
            let model = if let Flip::Pool(m) = &flip { Some(m) } else { None };
            Arc::new(Table { rare: model.map(flips::rare_cheap).unwrap_or_default(), odds: model.map(flips::odds), buy, flip })
        });
    }
    /// Until poe.ninja's are here, or when it doesn't answer.
    fn last_saved(&mut self, cx: &mut Cx<Self>) {
        if self.saved || self.league.is_empty() { return }
        self.saved = true;
        let league = self.league.clone();
        cx.ask_later(Lane::Files, "market-latest", json!({ "league": &*league, "count": 1 }), move |said, me, cx| {
            if me.league != league || me.poe2 || me.items.is_some() { return }
            let Some((at, list)) = said.ok().and_then(|t| pages::last_saved(&t, false)) else { return };
            (me.items, me.rates.divine) = (Some((at, flips::priced(&list))), list.divine);
            me.again(cx);
        });
    }
    /// The app's prices have no volume: each family's exchange page has, and only
    /// one that failed is asked for sooner.
    fn volumes(&mut self, cx: &mut Cx<Self>) {
        if self.league.is_empty() || self.items.is_none() { return }
        let now = cx.now() as f64;
        for kind in flips::FAMILIES.iter().map(|f| f.kind) {
            if self.asked.contains(kind) || self.next.get(kind).is_some_and(|n| now < *n) { continue }
            self.asked.insert(kind);
            let league = self.league.clone();
            pages::ask(cx, Of::Exchange, &league.clone(), kind, move |reply, me: &mut Self, cx| {
                if me.league != league || me.poe2 || !me.asked.remove(kind) { return }
                let (got, wait) = match reply {
                    Reply::Page(p) => { let f = flips::feed(&p); let wait = if f.is_some() { GOOD_MS } else { AGAIN_MS }; (f, wait) }
                    Reply::Nothing => (None, GOOD_MS),
                    Reply::Wait(ms) => (None, ms.max(AGAIN_MS)),
                    Reply::Failed(_) => (None, AGAIN_MS),
                };
                me.next.insert(kind, cx.now() as f64 + wait);
                // An old price beats no volume.
                match got { Some(f) => { me.feeds.insert(kind, Some(Arc::new(f))); } None => { me.feeds.entry(kind).or_insert(None); } }
                me.again(cx);
            });
        }
        if let Some(next) = self.next.values().copied().filter(|n| *n > now).reduce(f64::min) { cx.tick_in(Duration::from_millis((next - now) as u64 + 1000)) }
    }
    fn families(&self) -> Vec<&'static Family> {
        let mut l = flips::families(self.items.as_ref().map_or(&[], |i| &i.1));
        if let Some(p) = self.pinned.filter(|p| !l.contains(p)) { l.push(p) }
        l
    }
    /// The picked tab, or the first one there is.
    fn open(&self) -> (&'static Family, &'static Method) {
        let l = self.families();
        let family = l.iter().find(|f| self.tool["family"] == f.id).copied().unwrap_or(l[0]);
        (family, family.method(self.tool["methods"][family.id].as_str().unwrap_or("")))
    }
    /// With no volume there is nothing to sort by supply.
    fn sort(&self, volume: bool) -> Sort { let s = Sort::read(&self.tool["sort"]); if s.by == By::Supply && !volume { Sort::default() } else { s } }
    fn change(&mut self, cx: &mut Cx<Self>, f: impl FnOnce(&mut Value)) {
        cx.change_tool(KIND, f);
        self.read(cx);
        self.again(cx);
    }
}

impl Feature for Flips {
    const KINDS: &'static [&'static str] = &[KIND];
    const OWN_COPY: bool = true;
    type State = Shown;
    type Do = Do;

    fn state(&self) -> Shown {
        let (family, method) = self.open();
        let table = self.table.clone();
        let views = views(table.as_deref(), family);
        Shown {
            poe2: self.poe2, league: self.league.clone(), rates: self.rates, at: self.items.as_ref().map(|i| i.0), families: self.families(), family, method,
            view: Some(View::of(&self.tool["tab"])).filter(|v| views.contains(v)).unwrap_or_default(), sort: self.sort(table.as_ref().is_some_and(|t| t.flip.has_volume())),
            any: self.items.as_ref().and_then(|i| i.1.iter().find(|i| family.has(&i.name))).map(|i| i.name.clone()),
            volume: match self.feeds.get(family.kind) { Some(Some(_)) => Volume::There, None => Volume::Loading, Some(None) => Volume::Missing },
            home: self.zone.at_home(), own: !flips::own(&self.tool["weights"], family).is_empty(), best: self.best.clone(), table,
        }
    }
    fn start(&mut self, cx: &mut Cx<Self>) { self.place(cx) }
    fn back_to(&self, cx: &Cx<Self>) -> Option<i64> { Some(cx.now() - BACK_MS) }
    fn log(&mut self, log: Log<'_>, cx: &mut Cx<Self>) {
        let (was, home) = (self.wanted(), self.zone.at_home());
        for l in log.lines() { if let Some(said) = &l.said { self.zone.hear(Facts::of(cx.played().game), said, log.live()); } }
        if was != self.wanted() || (!home && self.zone.at_home() && self.best.is_none() && self.items.is_some()) { self.again(cx) }
    }
    fn played(&mut self, was: &Played, cx: &mut Cx<Self>) { if !was.same_place(cx.played()) { self.place(cx) } }
    fn prices(&mut self, cx: &mut Cx<Self>) { if self.wanted() { self.again(cx) } }
    fn settings(&mut self, cx: &mut Cx<Self>) {
        let was = (self.tool.clone(), self.pick);
        self.read(cx);
        if was != (self.tool.clone(), self.pick) { self.again(cx) }
    }
    fn tick(&mut self, cx: &mut Cx<Self>) { self.again(cx) }

    fn act(&mut self, what: Do, cx: &mut Cx<Self>) {
        match what {
            Do::Look(on) => if self.look != on { self.look = on; self.again(cx) },
            Do::Card(on) => if self.card != on { self.card = on; self.again(cx) },
            Do::Family(id) => self.change(cx, |w| w["family"] = id.into()),
            Do::Show(id) => { self.pinned = Family::of(id); self.change(cx, |w| w["family"] = id.into()) }
            Do::Method(how) => {
                let family = self.open().0;
                let Some(m) = family.methods.iter().find(|m| m.how == how) else { return };
                self.change(cx, |w| { if !w["methods"].is_object() { w["methods"] = json!({}) } w["methods"][family.id] = m.id().into() });
            }
            Do::Settings(page, find) => cx.open("settings", json!({ "page": page, "find": find })),
            Do::Weights => cx.open("settings", json!({ "page": "market", "find": format!("Drop weights: {}", self.open().0.label) })),
            Do::View(v) => self.change(cx, |w| w["tab"] = v.id().into()),
            Do::Sort(by) => { let s = self.sort(self.table.as_ref().is_some_and(|t| t.flip.has_volume())).click(by); self.change(cx, |w| w["sort"] = json!({ "key": s.by.id(), "dir": if s.desc { "desc" } else { "asc" } })) }
        }
    }
}

/// A flip with a known result only has its list.
fn views(t: Option<&Table>, family: &Family) -> Vec<View> {
    if !matches!(t, Some(Table { flip: Flip::Pool(_), .. })) { return vec![] }
    if family.rare.is_some() { vec![View::Buy, View::Odds, View::Rare] } else { vec![View::Buy, View::Odds] }
}

// ---- What the window says ----

/// A few words over the table, the whole sentence on hover.
#[derive(Clone, Debug, PartialEq)]
pub struct Note { /** Its picture is with it. */ pub item: Option<&'static str>, pub label: String, pub title: String, pub warn: bool }
/// Over the table: what goes in, and what comes out.
#[derive(Clone, Debug, PartialEq)]
pub struct Strip { pub item: Arc<str>, pub count: f64, /** Its known result. */ pub into: Option<Arc<str>>, /** On average. */ pub average: Option<f64> }
#[derive(Clone, Debug, PartialEq)]
pub struct Cell { pub label: String, pub value: String, pub title: String, /** The line to buy under. */ pub gold: bool }

/// "0.4%", "12%".
pub fn percent(part: f64) -> String { let v = part * 100.; format!("{}%", js::num(if v < 1. { js::fixed(v, 2) } else { round(v) })) }
pub(crate) fn capital(s: &str) -> String { let mut c = s.chars(); c.next().map_or(String::new(), |f| f.to_uppercase().chain(c).collect()) }

impl Shown {
    pub fn views(&self) -> Vec<View> { views(self.table.as_deref(), self.family) }
    pub fn view_name(&self, v: View) -> String { match v { View::Buy => "Buy list".into(), View::Odds => "Odds".into(), View::Rare => format!("Rare & cheap {}", self.table.as_ref().map_or(0, |t| t.rare.len())) } }
    fn model(&self) -> Option<&Model> { match self.table.as_deref() { Some(Table { flip: Flip::Pool(m), .. }) => Some(m), _ => None } }
    fn odds(&self) -> Option<&Odds> { self.table.as_ref()?.odds.as_ref() }
    fn price(&self, chaos: f64) -> String { self.rates.price(chaos) }
    /// "+12 c", "−3 c".
    pub fn signed(&self, chaos: f64) -> String { crate::decks::signed(chaos, |c| self.price(c)) }
    /// "0.3–4 c", "0.4–2 div": both in the top one's unit.
    pub fn span(&self, low: f64, high: f64) -> String {
        let unit = if self.rates.divine.is_some_and(|d| self.rates.pick == PriceUnit::Divine || worth_a_divine(high.abs(), d)) { Show::Divine } else { Show::Chaos };
        let low = self.rates.format(low, unit, false);
        format!("{}–{}", low.rsplit_once(' ').map_or(&*low, |l| l.0), self.rates.format(high, unit, false))
    }
    pub fn strip(&self) -> Option<Strip> {
        let t = self.table.as_ref()?;
        let count = self.method.inputs;
        match &t.flip {
            Flip::Pool(m) => { let row = t.buy.first().or_else(|| m.rows.iter().reduce(|a, b| if b.chaos < a.chaos { b } else { a }))?; Some(Strip { item: row.item.clone(), count, into: None, average: Some(m.value) }) }
            Flip::Upgrade(l) => { let row = t.buy.first().or_else(|| l.iter().reduce(|a, b| if b.each > a.each { b } else { a }))?; Some(Strip { item: row.item.clone(), count, into: row.into.clone(), average: None }) }
            _ => None,
        }
    }
    /// "9 orbs worth rerolling".
    pub fn verdict(&self) -> String {
        let n = self.table.as_ref().map_or(0, |t| t.buy.len());
        if n == 0 { return "Nothing worth flipping right now".into() }
        format!("{n} {}{} worth {}", self.family.noun, if n == 1 { "" } else { "s" }, match self.method.how { How::Harvest(_) => "rerolling", How::Upgrade => "upgrading", _ => "vendoring" })
    }
    fn word(&self) -> &'static str { if matches!(self.method.how, How::Harvest(_)) { "reroll" } else { "recipe" } }
    /// The strip in a sentence.
    pub fn verdict_line(&self) -> String {
        let more = match self.table.as_deref().map(|t| &t.flip) {
            Some(Flip::Upgrade(_)) => " 3 of a tier give 1 of the next, so there are no odds to weigh.".into(),
            Some(Flip::Pool(m)) => format!(" A {} returns {} on average{}.", self.word(), self.price(m.value), if let How::Harvest(colour) = self.method.how { format!(", for {} of {colour} lifeforce", self.price(m.cost)) } else { String::new() }),
            _ => String::new(),
        };
        format!("{}.{more}", self.verdict())
    }
    /// Unmeasured odds: the cheapest and the priciest result of all.
    pub fn range(&self) -> Option<((Arc<str>, f64), (Arc<str>, f64))> {
        let Some(Flip::Range(l)) = self.table.as_deref().map(|t| &t.flip) else { return None };
        let first = l.first()?;
        Some(l.iter().fold((first.low.clone(), first.high.clone()), |(a, b), r| (if r.low.1 < a.1 { r.low.clone() } else { a }, if r.high.1 > b.1 { r.high.clone() } else { b })))
    }
    pub fn best_tribe(&self) -> Option<&Tribe> { if let Some(Flip::Tribes(l)) = self.table.as_deref().map(|t| &t.flip) { l.iter().find(|t| t.unpriced == 0).filter(|t| t.worth()) } else { None } }
    pub fn notes(&self) -> Vec<Note> {
        let note = |label: &str, title: &str| Note { item: None, label: label.into(), title: title.into(), warn: true };
        let mut l = vec![];
        let flip = self.table.as_deref().map(|t| &t.flip);
        if matches!(flip, Some(Flip::Range(_))) { l.push(note("no odds", flips::RANGE_NOTE)) }
        if let (Some(Flip::Tribes(_)), false, Some(why)) = (flip, self.own, self.family.low_confidence) { l.push(note("guessed odds", why)) }
        if let Some(m) = self.model() {
            if let Some(why) = self.family.low_confidence { l.push(note("low confidence", why)) }
            else if m.unpriced >= 0.1 { let p = percent(m.unpriced); l.push(note(&format!("{p} unpriced"), &format!("{p} of the sampled weight is on {}s poe.ninja doesn't price. They are left out, so if they still drop the average is too high.", self.family.noun))) }
        }
        if let Some(opener) = self.family.opener {
            let mut add = |label, title| l.push(Note { item: Some(opener), label, title, warn: false });
            if let Some((low, high)) = self.range() { add(format!("opens {}", self.span(low.1, high.1)), format!("{opener} opens to any {}, worth {} to {}. It has no price to buy at.", self.family.noun, self.price(low.1), self.price(high.1))) }
            if let Some(sale) = self.odds().map(|o| o.sale).filter(|s| *s > 0.) {
                let even = if self.family.low_confidence.is_some() && self.count(Source::Yours) == 0 { ", with every result counted as equally likely" } else { "" };
                let p = self.price(sale);
                add(format!("opens avg {p}"), format!("{opener} opens to {p} on average{even}. It has no price to buy at."));
            }
        }
        l
    }
    fn count(&self, s: Source) -> usize { self.model().map_or(0, |m| m.rows.iter().filter(|r| r.source == s).count()) }
    /// Under the odds: each input's worth with the jackpots left out.
    pub fn cells(&self) -> Vec<Cell> {
        let (Some(o), Some(m)) = (self.odds(), self.model()) else { return vec![] };
        let (word, sale) = (self.word(), self.price(o.sale));
        let mut l = vec![Cell { label: "Average".into(), title: format!("Average sale before {word}s: {sale}."), value: sale, gold: false }];
        if let Some(half) = o.median { let v = self.price(half); l.push(Cell { label: "Half under".into(), title: format!("Half return {v} or less."), value: v, gold: false }) }
        if let Some(one_in) = o.jackpot.map(round) {
            let (jackpot, safe) = (flips::JACKPOT, self.price((o.without_jackpot - m.cost) / m.inputs));
            l.push(Cell { label: format!("Jackpot {jackpot}c+"), value: format!("1 in {}", js::locale(one_in)), title: format!("A {jackpot}c+ result comes about 1 in {one_in} {word}s."), gold: false });
            l.push(Cell { label: "Safe buy line".into(), title: format!("Without those, a {word} sells for {}, so {safe} each is the safer buy line.", self.price(o.without_jackpot)), value: safe, gold: true });
        }
        l
    }
    /// The heads of the buy list, with what they say on hover.
    pub fn columns(&self) -> Vec<(By, String, String)> {
        let n = self.method.inputs;
        let profit = match self.method.how {
            How::Upgrade => format!("What each item you put in makes: the price of the next tier after your sell discount, minus {n} of this one, divided by {n}."),
            How::Harvest(_) => "What each item makes: the return of a reroll, minus the item and the lifeforce. Lifeforce per item is in Settings, under Market & flips.".into(),
            _ => format!("What each item you put in makes: the return of a recipe, minus its {n} items, divided by {n}."),
        };
        let mut l = vec![(By::Item, capital(self.family.noun), String::new()), (By::Price, "Price".into(), String::new()), (By::Profit, "Profit each".into(), profit)];
        if self.table.as_ref().is_some_and(|t| t.flip.has_volume()) { l.push((By::Supply, "Supply".into(), self.supply_title())) }
        l
    }
    pub fn supply_title(&self) -> String {
        let more = if matches!(self.table.as_deref(), Some(Table { flip: Flip::Upgrade(_), .. })) { " For a recipe, the thinner of its two tiers counts." } else { "" };
        format!("Trades a day on the in-game currency exchange (poe.ninja). High: {}+, Medium: {}+.{more}", flips::SUPPLY_HIGH, flips::SUPPLY_MEDIUM)
    }
    /// At its foot: where the weights come from.
    pub fn source(&self) -> String {
        let marks: Vec<String> = [(self.count(Source::Guess), "estimated"), (self.count(Source::Yours), "yours"), (self.model().map_or(0, |m| m.unrated.len()), "left out")].into_iter().filter(|m| m.0 > 0).map(|(n, what)| format!("{n} {what}")).collect();
        if marks.is_empty() { self.family.short.into() } else { format!("{} · {}", self.family.short, marks.join(", ")) }
    }
    pub fn source_title(&self) -> String {
        let mut l = vec![self.family.source.to_string()];
        match self.count(Source::Guess) { 0 => {} n => l.push(format!("{n} with no measured weight use the average. EV leans on those guesses: check them in Settings.")) }
        if let Some(m) = self.model().filter(|m| !m.unrated.is_empty()) { l.push(format!("No weight, left out: {}.", m.unrated.join(", "))) }
        l.push(match self.volume { Volume::There => "Prices and volume: poe.ninja exchange.", Volume::Loading => "Prices: poe.ninja. Volume is still loading.", Volume::Missing => "Prices: poe.ninja. Volume is missing because the exchange feed didn't load." }.into());
        l.join("\n\n")
    }
    /// On its dock card, under the item's name.
    pub fn best_line(&self) -> Option<String> {
        let b = self.best.as_ref()?;
        Some(format!("{}, {}, +{} each{}", b.family.label, b.method.label.to_lowercase(), self.price(b.row.each), b.row.a_day.map_or(String::new(), |a| format!(", up to {} a day", self.price(a)))))
    }
}
/// The player's own weights of a family, as the settings have them.
pub fn weights(tool: &Value, family: &Family) -> Own { flips::own(&tool["weights"], family) }
