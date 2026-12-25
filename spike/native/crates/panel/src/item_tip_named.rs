//! A gem's tooltip where only its name is known: a mercenary's skill, a granted
//! skill, a gem in a list. Its text, what its versions sell for, where to get it
//! and poe.ninja's price. The page's gem-tip-extras.ts and gem-drops.ts.
use super::text::*;
use super::{Block, Head, ItemTip, Look, MIN, data_records, gem, keywords};
use crate::Market;
use crate::ties::Ties;
use woke_net::prices::variable::is_variable;
use crate::ninja::{SPANS, pick_tip_span, price_text, span_of, spark, tip_span};
use gpui::{AnyView, App, Div, Rgba, Window, div, prelude::*, px};
use serde::Deserialize;
use std::collections::{BTreeMap, HashMap};
use std::rc::Rc;
use crate::tables::Table;
use woke_base::text::finished;
use woke_core::data::Records;
use woke_net::prices::book::{Query, Row};
use woke_net::prices::trust::{category_of_ns, held_price};
use woke_net::prices::units::{PriceUnit, Rates, Show, ago_phrase, bulk_per_divine, format_amount};
use woke_net::table::tip::TipItem;
use woke_ui::places::Placed as _;
use woke_ui::theme::*;

/// As wide as the page's tooltip gets.
pub(super) const MAX: f32 = 432.;

#[derive(Default, Deserialize)]
#[serde(default)]
struct Needs { s: Option<f64>, d: Option<f64>, i: Option<f64> }
#[derive(Default, Deserialize)]
#[serde(default)]
struct Level { r: Option<f64>, a: Needs, c: Option<String>, x: Vec<String> }
/// A line that quality adds: `v` is for 1000 quality.
#[derive(Default, Deserialize)]
#[serde(default)]
struct PerQuality { t: String, v: Vec<f64> }
impl PerQuality {
    fn at(&self, quality: u32) -> String {
        let n = self.v.first().unwrap_or(&0.) * quality as f64 / 1000.;
        let text = self.t.replacen('#', &n.abs().floor().to_string(), 1);
        if n < 0. { text.replacen(" increased ", " reduced ", 1).replacen(" more ", " less ", 1) } else { text }
    }
}
/// The note of a skill that an item gives: it asks for nothing of its own, and the item is where it's from.
const GIVEN: &str = "given";
/// The same of one that something else sets off.
const TRIGGERED: &str = "triggered";
/// A copy of a gem as poe.ninja lists it ("20/20c"), and what a click on it does.
#[derive(Clone)]
pub(crate) struct Version { pub key: String, pub note: &'static str }
/// A gem of tips/gems.json: `t` its tags, `d` its text, `cm` its cost
/// multiplier, `ct` its cast time in ms, `st` the lines every level has.
#[derive(Default, Deserialize)]
#[serde(default)]
struct Gem { c: String, t: Vec<String>, d: Option<String>, cm: Option<f64>, ct: Option<f64>, st: Vec<String>, q: Vec<PerQuality>, lv: BTreeMap<u32, Level> }
/// Where the campaign gives it: act, quest, who sells it, "q" or "v" for quest or vendor.
#[derive(Deserialize)]
struct Source { s: Vec<(u32, String, Option<String>, String, serde_json::Value)> }

/// `items`: the skills only an item gives, as the gems are. `quality`: the lines each gem gains at 20 and 23 quality.
/// `more`: the levels above a gem's own that only an item gives it at.
struct Texts { gems: Records, items: Option<Records>, quality: Option<Records>, more: Option<Records>, sources: HashMap<String, Source> }
impl Texts {
    fn gem(&self, name: &str) -> Option<Gem> { self.gems.get(name).or_else(|| self.items.as_ref()?.get(name)) }
    /// The same with every level that an item can give it.
    fn given(&self, name: &str) -> Option<Gem> {
        let mut g = self.gem(name)?;
        g.lv.extend(self.more.as_ref().and_then(|m| m.get::<BTreeMap<u32, Level>>(name)).unwrap_or_default());
        Some(g)
    }
    /// What quality adds. At one the file doesn't have, the lines that grow evenly.
    fn at(&self, name: &str, g: &Gem, quality: u32) -> Vec<String> {
        let all = self.quality.as_ref().and_then(|q| q.get::<HashMap<u32, Vec<String>>>(name)).and_then(|mut q| q.remove(&quality));
        all.unwrap_or_else(|| g.q.iter().filter(|_| quality > 0).map(|q| q.at(quality)).collect())
    }
}
static TEXTS: Table<Texts> = Table::new();

/// Reads the gems' files, off the window's thread.
pub(crate) fn read(poe2: bool) {
    if poe2 { gem::texts(); return }
    TEXTS.get_or_read(|root| Some(Texts {
        gems: data_records(root, "tips/gems.json", None)?,
        items: data_records(root, "tips/item-skills.json", Some("skills")),
        quality: data_records(root, "tips/item-skills.json", Some("quality")),
        more: data_records(root, "tips/item-skills.json", Some("more")),
        sources: serde_json::from_str(woke_net::related::tips::GEM_SOURCES).unwrap_or_default(),
    }));
}
pub(crate) fn is_read(poe2: bool) -> bool { if poe2 { gem::is_read() } else { TEXTS.is_settled() } }

/// Where its prices come from.
#[derive(Clone)]
pub(crate) struct Shop { pub market: Market, pub league: String, pub unit: PriceUnit }

impl Shop {
    pub fn now(t: &Ties) -> Option<Shop> {
        let market = t.market.clone()?;
        Some(Shop { league: market.prices.book().league.clone(), unit: t.kit.as_ref().map(|k| k.unit()).unwrap_or_default(), market })
    }
}

/// What the foot of a tooltip by name says of its price.
pub(crate) enum Priced {
    One(Strip),
    /// The trade site's own unidentified ones, looked up before.
    Unid { price: String, when: String, poe2: bool },
    /// A unique's roll decides, and nothing is known of it.
    Varies,
    /// A name with several prices: the least, the most, how many.
    Range([String; 2], usize, bool),
}
impl Priced {
    /// Which of its kinds the price is of.
    pub fn kind(&self) -> Option<&str> { match self { Priced::One(s) => s.row.variant.as_deref(), _ => None } }
    pub fn range(t: &Ties, (low, high, n): (f64, f64, usize), poe2: bool) -> Option<Priced> {
        let shop = Shop::now(t)?;
        let rates = shop.market.prices.book().rates(shop.unit);
        Some(Priced::Range([low, high].map(|c| rates.unit_price(c)), n, poe2))
    }
    /// `count`: how many of it, to say what they are worth together.
    pub fn of(t: &Ties, ns: &'static str, name: &str, variant: Option<&str>, count: f64, poe2: bool) -> Option<Priced> {
        let shop = Shop::now(t)?;
        if variant.is_none() && ns == "UNIQUE" && is_variable(name, poe2) {
            let rates = shop.market.prices.book().rates(shop.unit);
            let unid = t.sources.as_ref().and_then(|s| s.unid.get(&shop.league, s.league_start, name)).and_then(|q| Some((q.chaos?, q.ts)));
            let when = |ts: f64| if ts > 0. { format!(" \u{b7} {}", ago_phrase(Some(ts), shop.market.client.now())) } else { String::new() };
            return Some(unid.map_or(Priced::Varies, |(c, ts)| Priced::Unid { price: rates.unit_price(c), when: when(ts), poe2 }));
        }
        let book = shop.market.prices.book();
        let row = match variant { Some(_) => book.find(&Query::new(ns, name, variant))?.row, None => book.by_name(ns, name)? };
        let rates = book.rates(shop.unit);
        let held = held_price(&row, book.feed_days(), category_of_ns(ns), poe2).map(|h| h.text(&rates));
        Some(Priced::One(Strip { rates, row, held, poe2, count }))
    }
    /// The last row of a tooltip's box, as wide as it is. `edge`: the colour of the box's own.
    pub fn draw(&self, edge: u32, w: &Window) -> Div {
        match self {
            Priced::One(s) => s.draw(edge, w),
            Priced::Unid { price, when, poe2 } => foot(edge).child(line().children(woke_ui::places::word(|| format!("sells for {price} unidentified"))).child(price_text(price, 15., *poe2).text_color(FG)).child(format!("unidentified{when}"))),
            Priced::Range([low, high], n, poe2) => {
                let one = |p: &str| price_text(p, 15., *poe2).text_color(FG);
                foot(edge).child(line().children(woke_ui::places::word(|| format!("sells for {low} to {high}"))).children((low != high).then(|| div().flex().items_center().gap(px(5.)).child(one(low)).child("to"))).child(one(high)).child(div().ml_auto().flex_none().child(format!("{n} prices"))))
            }
            Priced::Varies => foot(edge).child(line().children(woke_ui::places::word(|| "sells for what its roll makes it")).child("Price depends on the hidden roll")),
        }
    }
}
fn foot(edge: u32) -> Div { div().w_full().flex().flex_col().gap(px(3.)).px(px(12.)).pt(px(5.)).pb(px(6.)).bg(ca(0xffffff, 0.03)).border_t_1().border_color(ca(edge, 0.4)) }
fn line() -> Div { div().relative().w_full().flex().flex_wrap().items_center().gap_x(px(8.)).gap_y(px(2.)).game_num(MD).text_color(DIM) }

/// What a gem sells for, as of when its tooltip opened.
struct Prices { rates: Rates, row: Option<Row>, held: Option<String>, versions: Vec<Row> }
impl Prices {
    fn read(shop: &Shop, name: &str, poe2: bool) -> Option<Prices> {
        let book = shop.market.prices.book();
        if book.league != shop.league { return None }
        let rates = book.rates(shop.unit);
        let row = book.by_name("GEM", name);
        let held = row.as_ref().and_then(|r| held_price(r, book.feed_days(), category_of_ns("GEM"), poe2)).map(|h| h.text(&rates));
        Some(Prices { held, versions: book.variants("GEM", name), row, rates })
    }
}

/// What it sells for and how that moved: poe.ninja's price and its line over the days the player picked.
pub(crate) struct Strip { rates: Rates, row: Row, held: Option<String>, poe2: bool, /** How many of it. */ count: f64 }
/// Room for it.
pub(super) const ROOM: f32 = 330.;
/// A price as it reads on a row of `name`. An orb in its own coin would always be 1: a Divine Orb reads in
/// the small one, and the small one itself as how many a divine buys.
fn reads(rates: &Rates, name: &str, chaos: f64) -> String {
    let small = match (rates.small_exalt(), rates.exalt) { (Some(_), _) => "Exalted Orb", _ => "Chaos Orb" };
    let own = Rates { pick: if rates.pick == PriceUnit::Divine { PriceUnit::Exalt } else { rates.pick }, ..*rates };
    match name {
        "Divine Orb" => own.format(chaos, Show::Chaos, false),
        n if n == small => match rates.divine.filter(|d| *d > 0. && chaos > 0.) {
            Some(d) => format!("1 div / {}", woke_net::js::locale((d / chaos).round())),
            None => rates.price(chaos),
        },
        _ => rates.unit_price(chaos),
    }
}
impl Strip {
    fn of(p: Prices, count: f64, poe2: bool) -> Option<Strip> { Some(Strip { row: p.row?, rates: p.rates, held: p.held, poe2, count }) }
    /// What as many as there are sell for together.
    fn together(&self) -> Option<(String, String)> {
        let all = self.row.chaos * self.count;
        (self.count > 1.).then(|| (if self.row.name == "Divine Orb" { reads(&self.rates, "Divine Orb", all) } else { self.rates.price(all) }, format!("for {}", format_amount(self.count))))
    }
    pub(super) fn draw(&self, edge: u32, w: &Window) -> Div {
        let (r, chaos, name) = (&self.rates, self.row.chaos, self.row.name.as_str());
        let small = r.to_small(chaos);
        let price = reads(r, name, chaos);
        let orb = matches!(name, "Divine Orb" | "Exalted Orb" | "Chaos Orb");
        // Cheap ones the way traders say it: how many for one chaos.
        let each = if orb { None } else if price.contains('/') || bulk_per_divine(small, r.divine.map(|d| r.to_small(d))).is_some() {
            Some(format!("{}{} each", format_amount(small), r.small_suffix()))
        } else if small > 0. && small < 1. {
            let n = 1. / small;
            Some(format!("{} per {}", if n >= 10. { format!("{}", n.round()) } else { format!("{n:.1}") }, r.small_suffix().trim()))
        } else { None };
        let mut most = 0;
        // A longer time with no more days of prices than a shorter one says nothing new.
        let spans = SPANS.map(|(s, _)| (s, span_of(&self.row, s, self.poe2).filter(|t| { let more = t.2 > most; most = most.max(t.2); more })));
        // The picked days, or the most there are prices for.
        let picked = tip_span();
        let shown = spans.iter().find(|s| s.0 == picked && s.1.is_some()).or_else(|| spans.iter().rev().find(|s| s.1.is_some())).and_then(|s| Some((s.0, s.1.as_ref()?)));
        let change = shown.map(|(_, (_, change, _))| {
            let abs = change.abs();
            let n = if abs >= 10. { format!("{}", abs.round()) } else { format!("{abs:.1}") };
            div().ml_auto().flex_none().text_color(if *change >= 0. { UP } else { DOWN }).child(format!("{}{n}%", if *change >= 0. { '+' } else { '\u{2212}' }))
        });
        let top = line().children(woke_ui::places::word(|| format!("sells for {price}"))).child(price_text(&price, 15., self.poe2).text_color(FG))
            .children(each.map(|t| div().flex_none().child(t)))
            .children(self.together().map(|(all, n)| div().relative().flex().flex_none().items_center().gap(px(5.)).children(woke_ui::places::word(|| format!("{all} {n}"))).child("\u{b7}").child(price_text(&all, 15., self.poe2).text_color(FG)).child(n.clone())))
            .children(self.row.variant.clone().map(|v| div().min_w_0().child(v))).children(change);
        // It can be clicked only while it stays put.
        let left = div().flex().flex_none().items_center().w(px(LEFT)).h(px(20.)).map(|d| if woke_ui::kept::holds(w) {
            d.child(div().flex().gap(px(2.)).children(spans.iter().map(|(s, t)| {
                let (s, on, has) = (*s, shown.is_some_and(|x| x.0 == *s), t.is_some());
                div().placed(format!("tip-days-{}", s.word())).px(px(5.)).border_1().rounded(px(2.)).border_color(ca(0, 0.))
                    // The days there really are prices of.
                    .child(t.as_ref().filter(|t| t.2 < s.days()).map_or(s.word().to_string(), |t| format!("{}d", t.2)))
                    .map(|d| if !has { d.opacity(0.35) } else if on { d.text_color(GOLD_HI).border_color(ca(edge, 0.6)).bg(ca(edge, 0.12)) } else {
                        d.cursor_pointer().hover(|h| h.text_color(FG)).on_click(move |_, w, cx| { cx.stop_propagation(); pick_tip_span(s); w.refresh() })
                    })
            })))
        } else { d.children(shown.map(|(_, t)| if t.2 == 1 { "Price, last 24 hours".into() } else { format!("Price, last {} days", if t.2 >= crate::ninja::Span::Week.days() { 7 } else { t.2 }) })) });
        let end = |t: String| div().flex_none().child(price_text(&t, 12., self.poe2));
        let under = match shown {
            Some((_, (points, ..))) => {
                let first = points.first().map(|p| reads(r, name, *p)).filter(|t| !t.contains('/') && !price.contains('/'));
                line().flex_nowrap().child(left).children(first.clone().map(end)).child(div().flex_1().min_w(px(40.)).child(spark(points.clone(), 20.))).children(first.is_some().then(|| end(price.clone())))
            }
            None => line().child("Too few days of prices for a line yet"),
        };
        let gaps = shown.map_or(0, |(_, t)| (t.2 + 1).saturating_sub(t.0.len()));
        foot(edge).child(top).child(under)
            .children((gaps > 0).then(|| line().game_num(px(12.)).child(format!("No price on {gaps} of those days: the line skips {}", if gaps == 1 { "it" } else { "them" }))))
            .children(self.held.clone().map(|t| line().text_color(WARN).child(div().min_w_0().child(t))))
    }
}
/// The picker's room, or the words' that stand there till it can be used.
const LEFT: f32 = 122.;

const NO_LEVEL: u32 = 999;
/// A line without its numbers: an item's own level of a gem can change one that every other level shares.
fn shape(line: &str) -> String { line.chars().filter(|c| !c.is_ascii_digit() && !"+-.".contains(*c)).collect() }
/// "20/20c": level, quality, corrupted.
fn version(variant: &str) -> (u32, u32, bool) {
    let mut n = variant.trim_end_matches('c').split('/').map(|n| n.parse().ok());
    match n.next().flatten() { Some(level) => (level, n.next().flatten().unwrap_or(0), variant.ends_with('c')), None => (NO_LEVEL, 0, false) }
}

/// The versions by level, quality and corruption, each with its price, two to a line.
fn versions(p: &Prices) -> Vec<Vec<(String, bool)>> {
    const MOST: usize = 10;
    let mut all: Vec<(&str, f64)> = p.versions.iter().filter_map(|r| Some((r.variant.as_deref()?, r.chaos))).collect();
    if all.len() < 2 { return vec![] }
    all.sort_by_key(|v| version(v.0));
    let hidden = all.len().saturating_sub(MOST);
    let mut out = vec![];
    if hidden > 0 { out.push(vec![(format!("{hidden} lower versions not shown"), false)]) }
    out.extend(all[hidden..].chunks(2).map(|two| two.iter().enumerate().flat_map(|(i, (variant, chaos))| {
        let name = variant.strip_suffix('c').map_or(variant.to_string(), |v| format!("{v} corrupted"));
        [(format!("{}{name} ", if i > 0 { "   " } else { "" }), false), (p.rates.price(*chaos), true)]
    }).collect()));
    out
}

/// Where it comes from, in one line. None: the data doesn't say.
fn source(name: &str, table: &HashMap<String, Source>) -> Option<String> {
    if let Ok(i) = DROPS.binary_search_by_key(&name, |d| d.0) { return Some(DROPS[i].1.into()) }
    if name.starts_with("Awakened ") { return Some("No longer drops: Standard trade only".into()) }
    let Some(own) = table.get(name) else {
        let base = name.rfind(" of ").map(|i| &name[..i]).filter(|b| !b.is_empty() && table.contains_key(*b))?;
        return Some(format!("Transfigured {base}: Divine Font in the Labyrinth"));
    };
    let first = |kind: &str| own.s.iter().filter(|s| s.3 == kind).min_by_key(|s| s.0);
    if let Some(q) = first("q") { return Some(format!("Quest reward, Act {} ({})", q.0, q.1)) }
    if let Some(v) = first("v") { return Some(format!("Sold by {}, Act {}", v.2.as_deref().unwrap_or_default(), v.0)) }
    name.strip_prefix("Vaal ").filter(|b| table.contains_key(*b)).map(|b| format!("Vaal Orb on a {b}"))
}

/// A PoE 1 gem at level 1, or as `of` is, as the game's tooltip groups it, then its versions and where to get it.
fn sections(name: &str, look: &Look, of: Option<&Version>, prices: Option<&Prices>) -> Option<Vec<Vec<Vec<Span>>>> {
    let texts = TEXTS.get()?;
    let given = of.is_some_and(|v| [GIVEN, TRIGGERED].contains(&v.note));
    let g = if given { texts.given(name) } else { texts.gem(name) }?;
    let (level, quality, corrupted) = of.map_or((1, 0, false), |v| version(&v.key));
    // Above what the data holds (a corrupted 23): the highest it has.
    let (at, row) = g.lv.range(..=level).next_back().or(g.lv.iter().next())?;
    // The item doesn't say at which level it gives it.
    let unsure = level == NO_LEVEL && g.lv.len() > 1;
    let level = if level == NO_LEVEL { *at } else { level };
    let kw = keywords(false);
    let words = |t: &str, color: Rgba| kw.spans(t, LINE_FACE, color);
    let pair = |label: &str, value: String| [words(&format!("{label}: "), look.label), vec![span(value, LINE_FACE, look.value)]].concat();

    let mut figures = if unsure { vec![] } else { vec![pair("Level", level.to_string())] };
    if let Some(m) = g.cm { figures.push(pair("Cost & Reservation Multiplier", format!("{m}%"))) }
    if let Some(c) = row.c.as_ref().filter(|_| !unsure) { figures.push(pair("Cost", c.clone())) }
    if let Some(ms) = g.ct.filter(|_| of.is_none_or(|v| v.note != TRIGGERED) && !g.t.iter().any(|t| t == "Attack")) { figures.push(pair("Cast Time", format!("{:.2} sec", ms / 1000.))) }
    if quality > 0 { figures.push(pair("Quality", format!("+{quality}%"))) }
    let needs: Vec<String> = row.r.filter(|r| *r > 0.).map(|r| format!("Level {r}")).into_iter()
        .chain([(row.a.s, "Str"), (row.a.d, "Dex"), (row.a.i, "Int")].into_iter().filter_map(|(n, w)| Some(format!("{} {w}", n.filter(|n| *n > 0.)?)))).collect();
    let mut sections: Vec<Vec<Vec<Span>>> = vec![
        if g.t.is_empty() { vec![] } else { vec![words(&g.t.join(", "), NORMAL)] },
        figures,
        if given || needs.is_empty() { vec![] } else { vec![[words("Requires ", look.label), vec![span(needs.join(", "), LINE_FACE, look.value)]].concat()] },
        g.d.iter().filter_map(|d| finished(d)).map(|d| words(d, GEM)).collect(),
        g.st.iter().filter(|l| !given || !row.x.iter().any(|x| shape(x) == shape(l))).chain(row.x.iter().filter(|_| !unsure)).cloned().chain(texts.at(name, &g, quality)).filter_map(|l| Some(words(finished(&l)?, MAGIC))).collect(),
        if *at != level { vec![words(&format!("Numbers at level {at}: the game data stops there"), DIM)] } else { vec![] },
        if corrupted { vec![words("Corrupted", MOD_CORRUPTED)] } else { vec![] },
    ];
    if let Some(p) = prices {
        sections.push(versions(p).into_iter().map(|l| l.into_iter().map(|(t, price)| span(t, LINE_FACE, if price { look.value } else { look.label })).collect()).collect());
    }
    if !given { sections.extend(source(name, &texts.sources).map(|t| vec![words(&t, DIM)])) }
    sections.extend(of.filter(|v| !given && !v.note.is_empty()).map(|v| vec![words(v.note, DIM)]));
    sections.retain(|s| !s.is_empty());
    Some(sections)
}

/// The gem's tooltip. None: the data has no text for it, or isn't read yet.
/// `count`: how many of it. `range`: its price, where it has several.
pub(crate) fn gem_by_name(name: &str, poe2: bool, of: Option<&Version>, shop: Option<&Shop>, (count, range): (f64, Option<Rc<Priced>>), window: &mut Window, cx: &mut App) -> Option<AnyView> {
    if !is_read(poe2) { return None }
    let mut prices = shop.and_then(|s| Prices::read(s, name, poe2));
    if let (Some(p), Some(of)) = (&mut prices, of) { (p.row, p.held) = (p.versions.iter().find(|r| r.variant.as_ref() == Some(&of.key)).cloned(), None) }
    if poe2 {
        let mut view = gem::GemView::read(&serde_json::json!({ "frameType": 4, "typeLine": name }), window)?;
        view.sell(range.or_else(|| Some(Rc::new(Priced::One(Strip::of(prices?, count, true)?)))));
        return Some(cx.new(|_| view).into());
    }
    let look = look_of(name)?;
    let (head, blocks) = laid(name, &look, sections(name, &look, of, prices.as_ref())?, MAX, window);
    let strip = range.or_else(|| Some(Rc::new(Priced::One(Strip::of(prices?, count, false)?))));
    let inner = blocks.iter().map(|b| b.width(window)).chain([head.width(), if strip.is_some() { ROOM } else { 0. }]).fold(0., f32::max);
    let view = ItemTip { w: (inner + 2.).ceil().clamp(MIN, MAX), look, head, blocks, foot: None, strip, max: MAX, live: false };
    Some(cx.new(|_| view).into())
}

fn look_of(name: &str) -> Option<Look> {
    let edge = match TEXTS.get()?.gem(name)?.c.as_str() { "r" => 0xea6f5f, "g" => 0x72cf64, "b" => 0x7fa8f2, _ => 0xe6e2d8 };
    Some(Look { frame: "gem", name: c(edge), edge, ..Look::new(false, "NORMAL") })
}
fn laid(name: &str, look: &Look, sections: Vec<Vec<Vec<Span>>>, max: f32, window: &Window) -> (Head, Vec<Block>) {
    let blocks = sections.iter().map(|s| Block::Lines(s.iter().map(|l| Rc::new(lay(l, LINE_FACE, max - 2. - 28., false, window))).collect())).collect();
    (Head::read(&TipItem { name: name.to_owned(), ..TipItem::default() }, look, max, window), blocks)
}

/// Whether there is a text for a skill of this name, or for a support where `support`.
pub(super) fn knows(name: &str, support: bool, poe2: bool) -> bool {
    if poe2 { return gem::is_read() && gem::texts().is_some_and(|t| t.knows(name, support)) }
    TEXTS.get().and_then(|t| t.gem(name)).is_some_and(|g| g.d.is_some() || !g.st.is_empty() || !g.lv.is_empty())
}
/// What quality adds, as PoE 2's tooltip says it.
fn at_twenty(name: &str, look: &Look) -> Option<Vec<Vec<Span>>> {
    let texts = TEXTS.get()?;
    let kw = keywords(false);
    let lines: Vec<_> = texts.at(name, &texts.gem(name)?, 20).iter().filter_map(|l| Some(kw.spans(finished(l)?, LINE_FACE, MAGIC))).collect();
    (!lines.is_empty()).then(|| [vec![kw.spans("Additional Effects From 20% Quality:", LINE_FACE, look.label)], lines].concat())
}
/// A PoE 1 skill an item gives, at the level it gives it.
pub(super) fn skill_by_name(g: &super::Granted, window: &mut Window, cx: &mut App) -> Option<AnyView> {
    let look = look_of(&g.of)?;
    let of = Version { key: g.level.map(|l| l.1.to_string()).unwrap_or_default(), note: if g.triggered { TRIGGERED } else { GIVEN } };
    let mut all = sections(&g.of, &look, Some(&of), None)?;
    all.extend(at_twenty(&g.of, &look));
    let (head, blocks) = laid(&g.of, &look, all, MAX, window);
    let inner = blocks.iter().map(|b| b.width(window)).chain([head.width()]).fold(0., f32::max);
    let view = ItemTip { w: (inner + 2.).ceil().clamp(MIN, MAX), look, head, blocks, foot: None, strip: None, max: MAX, live: false };
    Some(cx.new(|_| view).into())
}
/// A PoE 1 gem's in its place among other things. `version`: poe.ninja's word for it.
pub(super) fn gem_here(name: &str, version: Option<&str>, wide: f32, window: &mut Window, cx: &mut App) -> Option<AnyView> {
    let look = look_of(name)?;
    // With no price to go by: 20/20, or as high as it goes.
    let most = || TEXTS.get()?.gem(name)?.lv.keys().next_back().copied();
    let of = Version { key: version.map_or_else(|| format!("{}/20", most().unwrap_or(20).min(20)), String::from), note: "" };
    let quality = self::version(&of.key).1;
    let mut all = sections(name, &look, Some(&of), None)?;
    if quality == 0 && let Some(more) = at_twenty(name, &look) { all.push(more) }
    let (head, blocks) = laid(name, &look, all, wide, window);
    let view = ItemTip { w: wide, look, head, blocks, foot: None, strip: None, max: wide, live: true };
    Some(cx.new(|_| view).into())
}

/// Gems the campaign never gives, by name, in order.
const DROPS: [(&str, &str); 62] = [
    ("Ancestral Protector", "Removed from the game"),
    ("Ancestral Warchief", "Removed from the game"),
    ("Annihilation Support", "Drops from Sirus"),
    ("Awakened Empower Support", "Drops from Uber Maven"),
    ("Awakened Enhance Support", "Drops from Uber Maven"),
    ("Awakened Enlighten Support", "Drops from Uber Maven"),
    ("Block Chance Reduction Support", "Vendor recipe"),
    ("Bloodsoaked Banner Support", "Drops from Kosis (Simulacrum)"),
    ("Bonespire Support", "Drops from Vruun (Breach)"),
    ("Cast on Ward Break Support", "Drops from Nightmare of Uhtred"),
    ("Communion Support", "Drops from Catarina"),
    ("Companionship Support", "Drops from Aukuna (Legion)"),
    ("Congregation Support", "Drops from Incarnation of Dread"),
    ("Cooldown Recovery Support", "Found in Arkhon's Vault"),
    ("Coursing Current Support", "No longer drops"),
    ("Crystalfall Support", "Drops from Zorath (Abyss)"),
    ("Cull the Weak Support", "Drops from Beidat (Beyond)"),
    ("Divine Sentinel Support", "Drops from Cardinal Sanctus Vox (Legion)"),
    ("Earthbreaker Support", "Removed from the game"),
    ("Eclipse Support", "Drops from Uber Maven"),
    ("Eldritch Blasphemy Support", "Drops from the Elder"),
    ("Elemental Penetration Support", "Vendor recipe"),
    ("Empower Support", "Drops anywhere (area level 38+)"),
    ("Enhance Support", "Drops anywhere (area level 38+)"),
    ("Enlighten Support", "Drops anywhere (area level 38+)"),
    ("Fissure Support", "Drops from K'tash (Beyond)"),
    ("Foulgrasp Support", "Drops from the Hive Colony"),
    ("Frostmage Support", "Drops from Incarnation of Neglect"),
    ("Gluttony Support", "Drops from the Eater of Worlds"),
    ("Greater Ancestral Call Support", "Drops from Ghorr (Beyond)"),
    ("Greater Chain Support", "Drops from Queen Hyrri (Legion)"),
    ("Greater Devour Support", "Drops from Incarnation of Fear"),
    ("Greater Fork Support", "Drops from General Lioneye (Legion)"),
    ("Greater Kinetic Instability Support", "Drops from Venarius"),
    ("Greater Multistrike Support", "Found in Zealot's Vault"),
    ("Greater Spell Cascade Support", "Found in Arkhon's Vault"),
    ("Greater Spell Echo Support", "Drops from Uber Atziri"),
    ("Greater Unleash Support", "Drops from Oshabi (Harvest)"),
    ("Hexpass Support", "Drops from the King in the Mists"),
    ("Hextoad Support", "Drops from the King in the Mists"),
    ("Hiveborn Support", "Drops from the Hive Colony"),
    ("Invention Support", "Found in Zealot's Vault"),
    ("Invert the Rules Support", "Drops from the Maven"),
    ("Lethal Dose Support", "Drops from Viper Napuatzi (Legion)"),
    ("Machinations Support", "Drops from the Trialmaster"),
    ("Overheat Support", "Drops from the Searing Exarch"),
    ("Overloaded Intensity Support", "Drops from Nightmare of the Unbreakable"),
    ("Pacifism Support", "Drops from Oshabi (Harvest)"),
    ("Pact of Beidat", "Drops from Beidat (Beyond)"),
    ("Pact of Ghorr", "Drops from Ghorr (Beyond)"),
    ("Pact of K'Tash", "Drops from K'tash (Beyond)"),
    ("Pact of Lycia", "Drops from Lycia"),
    ("Portal", "Drops anywhere"),
    ("Pyre Support", "Drops from Vruun (Breach)"),
    ("Scornful Herald Support", "Drops from Nightmare of Lycia"),
    ("Transfusion Support", "Drops from Saresh (Mirage)"),
    ("Unholy Trinity Support", "Drops from Nightmare of the Depraved Trinity"),
    ("Vaal Ancestral Warchief", "Removed from the game"),
    ("Vaal Sacrifice Support", "Drops from Uber Atziri"),
    ("Vaal Temptation Support", "Drops from the Trialmaster"),
    ("Void Shockwave Support", "Drops from Uber Elder"),
    ("Voidstorm Support", "Drops from the Shaper"),
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::public;

    fn text(name: &str, prices: Option<&Prices>) -> Vec<String> {
        crate::item_tip::set_data_root(public());
        read(false);
        let look = Look::new(false, "NORMAL");
        sections(name, &look, None, prices).unwrap().iter().flatten().map(|l| l.iter().map(|s| s.text.as_str()).collect()).collect()
    }

    #[test]
    fn a_skill_reads_as_todays() {
        assert_eq!(text("Shield Crush", None)[..6], [
            "Attack, Melee, Area, Physical", "Level: 1", "Cost: 7 Mana", "Requires Level 1",
            "Swipe your shield, dealing area damage in three waves in front of you. Enemies can be hit by two of the waves where they overlap.",
            "4 to 6 Base Off Hand Physical Damage",
        ]);
        // An aura has no cost, but attributes to meet.
        let aura = text("Determination", None);
        assert!(aura.contains(&"Requires Level 24, 58 Str".into()), "{aura:?}");
    }

    /// The game's mark for unfinished text isn't for players; the effect is real.
    #[test]
    fn no_line_is_marked_unfinished() {
        let wall = text("Frost Wall of Encroachment", None);
        assert!(wall.contains(&"Deals 10% more Damage per active wall".into()), "{wall:?}");
        assert!(!wall.iter().any(|l| l.contains("DNT")), "{wall:?}");
        for two in [false, true] {
            let kw = keywords(two);
            assert!(!kw.means().any(|m| m.contains("DNT")));
        }
        assert!(keywords(true).means().any(|m| m.starts_with("Hits with Parry Heavily Stun")));
    }

    #[test]
    fn a_listed_version_reads_as_todays() {
        crate::item_tip::set_data_root(public());
        read(false);
        let of = |key: &str| {
            let v = Version { key: key.into(), note: "Click to search this version (1 trade search)" };
            sections("Fireball", &Look::new(false, "NORMAL"), Some(&v), None).unwrap().iter().flatten().map(|l| l.iter().map(|s| s.text.as_str()).collect::<String>()).collect::<Vec<_>>()
        };
        let max = of("21/20c");
        assert!(["Level: 21", "Quality: +20%", "Corrupted"].iter().all(|l| max.iter().any(|m| m == l)), "{max:?}");
        assert_eq!(max.last().unwrap(), "Click to search this version (1 trade search)");
        let plain = of("20");
        assert!(plain.contains(&"Level: 20".into()) && !plain.iter().any(|l| l.starts_with("Quality") || l == "Corrupted"), "{plain:?}");
        let q = |t: &str, v: f64| PerQuality { t: t.into(), v: vec![v] }.at(20);
        assert_eq!([q("#% increased Damage", 500.), q("#% increased Cost", -500.)], ["10% increased Damage", "10% reduced Cost"]);
    }

    #[test]
    fn where_a_gem_comes_from() {
        assert!(DROPS.is_sorted_by_key(|d| d.0));
        crate::item_tip::set_data_root(public());
        read(false);
        let from = |n: &str| source(n, &TEXTS.get().unwrap().sources);
        assert_eq!(from("Fireball").as_deref(), Some("Sold by Nessa, Act 1"));
        assert_eq!(from("Vaal Fireball").as_deref(), Some("Vaal Orb on a Fireball"));
        assert_eq!(from("Awakened Added Fire Damage Support").as_deref(), Some("No longer drops: Standard trade only"));
        assert_eq!(from("Awakened Empower Support").as_deref(), Some("Drops from Uber Maven"));
        assert_eq!(from("Fireball of Nowhere").as_deref(), Some("Transfigured Fireball: Divine Font in the Labyrinth"));
        assert_eq!(from("Nothing"), None);
    }

    /// Guy's picture: a Divine Orb at "1 divine each".
    #[test]
    fn an_orb_is_never_one_of_itself() {
        let two = Rates { divine: Some(300.), exalt: Some(0.75), pick: PriceUnit::Exalt };
        let one = Rates { exalt: None, divine: Some(180.), ..two };
        assert_eq!([reads(&two, "Divine Orb", 300.), reads(&two, "Exalted Orb", 0.75), reads(&two, "Chaos Orb", 1.)], ["400 ex", "1 div / 400", "1.3 ex"]);
        assert_eq!([reads(&one, "Divine Orb", 180.), reads(&one, "Chaos Orb", 1.)], ["180 c", "1 div / 180"]);
        // Whatever unit the player reads prices in.
        assert_eq!([PriceUnit::Divine, PriceUnit::Chaos].map(|pick| reads(&Rates { pick, ..two }, "Divine Orb", 300.)), ["400 ex", "300 c"]);
        assert_eq!(reads(&two, "Mirror of Kalandra", 3000.), "10 div");
    }

    #[test]
    fn versions_by_level_then_quality() {
        let row = |v: &str, chaos: f64| Row { name: "X".into(), variant: Some(v.into()), chaos, graph: vec![], vol: None, list: None, est: None };
        let rates = Rates { divine: Some(200.), exalt: None, pick: PriceUnit::default() };
        let mut p = Prices { rates, row: None, held: None, versions: vec![row("21/20c", 400.), row("1", 1.), row("20/20", 30.)] };
        let read = |p: &Prices| versions(p).iter().map(|l| l.iter().map(|x| x.0.as_str()).collect::<String>()).collect::<Vec<_>>();
        assert_eq!(read(&p), ["1 1 c   20/20 30 c", "21/20 corrupted 2 div"]);
        p.versions = (1..=12).map(|n| row(&n.to_string(), 5.)).collect();
        assert_eq!(read(&p)[0], "2 lower versions not shown");
        assert_eq!(read(&p).len(), 6);
    }
}
