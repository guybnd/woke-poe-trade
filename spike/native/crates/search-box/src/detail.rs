//! What the side shows of a picked row beside what the row itself says: its
//! prices by version, a unique's mods and kinds, a base's uniques, a beast's
//! recipes, where a card drops. No window code. It reads files the first time,
//! so off the window's thread (`Detail::of`).
use crate::given::Given;
use std::collections::HashSet;
use std::sync::Arc;
use woke_core::{BaseType, GameData, Namespace};
use woke_net::prices::cards::{CardDrops, DropFacts};
use woke_net::prices::list::Item;
use woke_net::prices::book::{Query, namespace_for_type};
use woke_net::prices::trust::{graph_chaos, saved_step, thin_mark};
use woke_net::prices::units::Rates;
use woke_net::prices::variable::{is_variable, versions, versions_by};
use woke_net::related::beasts::Recipe;
use woke_net::related::made::can_make;
use woke_net::related::tips::{GRANTS, Poe2Unique, Tips};
use woke_net::related::unique::{Foul, MOST_EXPLICITS, MOST_IMPLICITS, foulborn, vestigial_of};
use woke_net::related::{locale_cmp, uniques_on};
use woke_panel::item_tip::implicits_of;
use woke_panel::related::read_tips;
use woke_search::answers::{shown, varies};
use woke_search::found::{Entry, What};
use woke_search::items::{Corrupted, Priced, is_unique, plain_name, price_row};
use woke_search_rows::text::one_line;

/// One price of an item: a line of the table.
#[derive(Clone, Debug)]
pub struct Line { pub label: String, /** Its last days in chaos, today last. */ pub week: Vec<f64>, pub item: Item, /** Why it may be a few fake listings. */ pub doubt: Option<String>, pub thin: Option<String> }
/// A currency's round amounts: how many, in the small unit, in divines.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Conv { pub name: String, pub rows: Vec<(f64, Option<f64>, Option<f64>)>, pub per_divine: Option<f64>, /** The small unit is the exalt. */ pub exalts: bool }

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Variant { pub name: Option<String>, pub implicits: Vec<String>, pub explicits: Vec<String>, /** Those not every variant has. */ pub own: Vec<String>, pub base: String, pub level: Option<f64>, /** A Foulborn copy's own lines. */ pub foul: Vec<String>, /** Its lines are those all versions share: the data has none for it alone. */ pub shared: bool, /** poe.ninja prices it. */ pub priced: bool }
#[derive(Clone, Debug, Default)]
pub struct Unique { pub name: String, pub variants: Vec<Variant>, pub foulborn: Vec<Foul>, /** What poe.ninja asks for them, least and most. */ pub foul_range: Option<(f64, f64)>, pub vestigial: Vec<Vec<String>>, /** What it disenchants for at item level 84. */ pub dust: Option<String>, /** PoE 2: the bases whose "On ..." lines its versions already say. */ pub covered: Vec<String> }
/// Whose own tooltip the side draws in place.
#[derive(Clone, Debug, PartialEq)]
pub enum Whose { Unique, Base(String), /** A PoE 1 gem. */ Gem(String) }

/// A unique on the picked base. `row`: what picking it shows.
#[derive(Clone, Debug)]
pub struct OnBase { pub name: String, pub row: Option<Entry> }
#[derive(Clone, Debug)]
pub struct Altar { pub recipes: Vec<(usize, Recipe)>, /** The beast this is the page of. */ pub me: Option<String>, pub heading: String, pub note: String }

#[derive(Clone, Debug, Default)]
pub struct Detail {
    /// Of the row with this id.
    pub id: String,
    /// The item itself, when the data has it.
    pub info: Option<Arc<BaseType>>,
    /// The Foulborn copy of it.
    pub foul: bool,
    /// The price check can be opened on it.
    pub checks: bool,
    pub priced: Option<Arc<Priced>>,
    pub lines: Vec<Line>,
    pub conv: Option<Conv>,
    /// The unique that drops unidentified with rolls worth looking at.
    pub unid: Option<String>,
    /// Its versions that only trade has a price for: how each reads, and what trade is asked for.
    pub versions: Vec<(String, String)>,
    /// What tells them apart: "By sockets".
    pub by: &'static str,
    pub unique: Option<Unique>,
    pub whose: Option<Whose>,
    pub on_base: Vec<OnBase>,
    pub altar: Option<Altar>,
    pub drops: Option<DropFacts>,
}

pub fn space(ns: &str) -> Option<Namespace> { [Namespace::Item, Namespace::Unique, Namespace::Gem, Namespace::DivinationCard, Namespace::CapturedBeast].into_iter().find(|n| n.as_str() == ns) }
/// The game's record of a row that is an item.
pub fn info_of(data: &GameData, e: &Entry) -> Option<Arc<BaseType>> {
    let (ns, name) = e.item()?;
    data.items_by_ref(space(ns)?, name)?.first().cloned()
}
/// A Viscera as if one of that version was copied, while the Wickerman's tools are on.
pub fn viscera(g: &Given, e: &Entry) -> Option<String> {
    if g.poe2() || !g.settings.module_on("wickerman") { return None }
    let (name, effect) = match &e.what { What::Price(p) => (&*p.name, (p.prices.len() == 1).then(|| &*p.prices[0].variant)), What::Item(t) => (&*t.ref_name, None), _ => return None };
    woke_search::answers::viscera_text(&g.search.world, name, effect)
}
/// Whether the price check can be opened on it. A Foulborn one is searched on trade: the data has the plain one alone.
pub fn can_check(g: &Given, e: &Entry, foul: bool, info: Option<&Arc<BaseType>>) -> bool {
    !foul && (info.is_some_and(|i| can_make(i, g.poe2())) || viscera(g, e).is_some())
}
fn is_foul(name: &str) -> bool { plain_name(name) != name }

impl Detail {
    /// It has prices to show, poe.ninja's or those only trade has.
    pub fn has_prices(&self) -> bool { self.priced.is_some() || self.asks() }
    /// Trade can be asked for prices of it that poe.ninja hasn't got.
    pub fn asks(&self) -> bool { !self.versions.is_empty() || self.unid.is_some() }
    pub fn of(g: &Given, e: &Entry, corrupted: Corrupted) -> Detail {
        let (data, poe2, rates) = (g.data(), g.poe2(), g.rates());
        let info = info_of(data, e);
        let priced = match &e.what { What::Price(p) => Some(p.clone()), What::Card(c) if poe2 => c.item.as_ref().and_then(|i| card_prices(g, &i.namespace, &i.name)), _ => None };
        let foul = match &e.what { What::Price(p) => is_foul(&p.name), What::Item(_) => is_foul(&e.name), _ => false };
        let unique = info.as_ref().filter(|i| i.namespace == Namespace::Unique).map(|i| i.ref_name.clone());
        // The tooltips' own files, which only the first of them waits for.
        woke_panel::item_tip::prepare(data);
        let beast = matches!(&e.what, What::Price(p) if &*p.kind == "Beast");
        let tips = if unique.is_none() && !beast { None } else { read_tips(data) };
        let tips = tips.as_deref();
        let base = match &e.what {
            What::Item(t) if t.ns == Namespace::Item => Some(&*t.ref_name),
            What::Price(p) if &*p.kind == "BaseType" => Some(&*p.name),
            _ => None,
        };
        let rolls = match &e.what { What::Price(p) => Some(&*p.name), What::Card(c) => c.id.strip_prefix("drop:"), _ => None };
        // A Foulborn one is searched on trade by hand.
        let named = rolls.or(unique.as_deref().filter(|_| !foul));
        let card = match &e.what { What::Price(p) if &*p.kind == "DivinationCard" => Some(&*p.name), What::Item(t) if t.ns == Namespace::DivinationCard => Some(&*t.ref_name), _ => None };
        let unique_facts = unique.as_deref().zip(tips).and_then(|(n, t)| if poe2 { unique2_of(g, t, n) } else { unique_of(g, t, n, e, corrupted).map(|u| if foul { as_foul(t, u) } else { u }) });
        let gear = info.as_ref().filter(|i| i.namespace == Namespace::Item && woke_panel::item_tip::is_gear(data, &i.ref_name));
        let gem = info.as_ref().filter(|i| i.namespace == Namespace::Gem && !poe2);
        let whose = if unique_facts.as_ref().is_some_and(|u| !u.variants.is_empty()) { Some(Whose::Unique) } else { gear.map(|i| Whose::Base(i.ref_name.clone())).or(gem.map(|i| Whose::Gem(i.ref_name.clone()))) };
        Detail {
            whose,
            id: e.id.clone(),
            checks: can_check(g, e, foul, info.as_ref()),
            info,
            foul,
            lines: priced.as_deref().map(|p| lines(g, p, &rates)).unwrap_or_default(),
            conv: priced.as_deref().filter(|p| &*p.kind == "Currency").and_then(|p| conversions(&p.name, p.high(), &rates)),
            by: named.map(versions_by).unwrap_or_default(),
            versions: named.map(|n| versions(n, poe2)).unwrap_or_default(),
            unid: named.filter(|n| is_variable(n, poe2)).map(String::from),
            unique: unique_facts,
            on_base: base.map(|b| on_base(g, b, corrupted)).unwrap_or_default(),
            altar: tips.filter(|_| !poe2).and_then(|t| altar(t, e, unique.as_deref())),
            drops: card.and_then(|c| g.search.world.kept::<CardDrops>(|w| w.json("card-drops.json")).facts(c)),
            priced,
        }
    }
}

/// A PoE 2 item card's rows of poe.ninja: a unique has one per base.
fn card_prices(g: &Given, ns: &str, name: &str) -> Option<Arc<Priced>> {
    let stock = g.stock();
    let found = stock.find(Corrupted::Any, 1, |p| (&*p.name == name && is_unique(&p.kind) == (ns == "UNIQUE")).then_some(0));
    found.into_iter().next().map(|p| Arc::new(p.into_owned()))
}
fn lines(g: &Given, p: &Priced, rates: &Rates) -> Vec<Line> {
    p.labels(g.search.world.things()).into_iter().zip(&p.prices).map(|(label, i)| {
        let doubt = match &i.held {
            Some(h) => Some(format!("{} Check live offers before you trust it.", h.text(rates))),
            None => saved_step(i.chaos, i.d1.or(i.before), i.d7).map(|usual| {
                let when = if i.d1.is_none() && i.before.is_some() { "when you last played" } else { "a day or a week ago" };
                format!("Was {} {when}. A sudden step like this is often a few fake listings: check live offers before you trust it.", rates.price(usual))
            }),
        };
        let row = g.book().find(&Query::new(namespace_for_type(&i.kind), &i.name, Some(&*i.variant).filter(|v| !v.is_empty())));
        let week = row.map(|f| graph_chaos(f.row.chaos, &f.row.graph).into_iter().flatten().collect()).unwrap_or_default();
        Line { label, week, doubt, thin: thin_mark(i.gaps, i.vol, g.poe2()).map(|t| t.text()), item: i.clone() }
    }).collect()
}
/// `each`: one in chaos.
fn conversions(name: &str, each: f64, rates: &Rates) -> Option<Conv> {
    if each <= 0. { return None }
    let exalts = rates.small_exalt().is_some();
    let unit = rates.small_exalt().unwrap_or(1.);
    let (small, divine) = (name == if exalts { "Exalted Orb" } else { "Chaos Orb" }, name == "Divine Orb");
    let div = rates.divine.filter(|d| *d > 0.);
    if small && div.is_none() { return None }
    let amounts: &[f64] = if divine || div.is_some_and(|d| each >= d) { &[1., 2., 5., 10.] } else if each / unit < 1. { &[10., 100., 1000.] } else { &[1., 10., 100.] };
    let rows = amounts.iter().map(|n| (*n, (!small).then_some(n * each / unit), div.filter(|_| !divine).map(|d| n * each / d))).collect();
    Some(Conv { name: name.into(), rows, per_divine: div.filter(|_| !divine).map(|d| d / each), exalts })
}
/// "1,000", "90.35", "0.011".
pub fn amount(n: f64) -> String {
    let abs = n.abs();
    if abs >= 1000. { return woke_net::js::locale(woke_net::js::round(n)) }
    if abs >= 100. { return woke_net::js::num(woke_net::js::round(n)) }
    if abs >= 1. { return woke_net::js::num((n * 100.).round() / 100.) }
    if abs == 0. { return "0".into() }
    woke_net::js::num(woke_net::js::precision(n, 2))
}

fn unique_of(g: &Given, tips: &Tips, name: &str, e: &Entry, corrupted: Corrupted) -> Option<Unique> {
    let tip = tips.uniques.get(name);
    let info = g.data().items_by_ref(Namespace::Unique, name).and_then(|l| l.first().cloned());
    let own = info.as_ref().and_then(|i| i.unique.as_ref());
    let base = tip.map(|t| t.b.as_str()).filter(|b| !b.is_empty()).or(own.map(|u| u.base.as_str()));
    // Longer lists are a pool to roll from, not one item's mods.
    let rows: Vec<_> = tip.map_or(&[][..], |t| &t.v).iter().filter(|r| r.i.len() <= MOST_IMPLICITS && r.e.len() <= MOST_EXPLICITS && !(r.i.is_empty() && r.e.is_empty())).collect();
    let has = |r: &&woke_net::related::tips::UniqueRow, l: &String| r.i.contains(l) || r.e.contains(l);
    let sold = match &e.what { What::Price(p) if p.prices.iter().any(|v| !v.variant.is_empty()) => Some(&p.prices), _ => None };
    let mut variants: Vec<Variant> = rows.iter().map(|r| Variant {
        name: r.n.clone(), implicits: r.i.clone(), explicits: r.e.clone(),
        own: r.i.iter().chain(&r.e).filter(|l| !rows.iter().all(|r| has(r, l))).cloned().collect(),
        base: base.unwrap_or_default().into(), level: r.l, foul: vec![], shared: false,
        // Only one poe.ninja prices by variant can be missing the one shown.
        priced: rows.len() < 2 || sold.is_none_or(|s| r.n.as_ref().is_none_or(|n| s.iter().any(|v| is_variant(&v.variant, n)))),
    }).collect();
    // Mageblood's "5 Flasks": named, with no lines in the data. It can still be picked, in the data's own order.
    let blank: Vec<_> = tip.map_or(&[][..], |t| &t.v).iter().filter(|r| r.n.is_some() && r.i.is_empty() && r.e.is_empty()).collect();
    if !variants.is_empty() && !blank.is_empty() {
        let m = info.as_ref().and_then(|i| woke_net::related::made::shown_mods(g.data(), tips, i)).unwrap_or_default();
        variants.extend(blank.into_iter().map(|r| Variant { name: r.n.clone(), implicits: m.implicits.clone(), explicits: m.explicits.clone(), base: base.unwrap_or_default().into(), level: r.l, priced: true, shared: true, ..Variant::default() }));
        variants.sort_by_key(|v| tip.and_then(|t| t.v.iter().position(|r| r.n == v.name)));
    }
    // A pool, or one the data has no lines for: its base's numbers, and what every version has.
    if variants.is_empty() && let Some(b) = base {
        let m = info.as_ref().and_then(|i| woke_net::related::made::shown_mods(g.data(), tips, i)).unwrap_or_default();
        variants.push(Variant { base: b.into(), implicits: m.implicits, explicits: m.explicits, priced: true, shared: true, ..Variant::default() });
    }
    let foul_name = format!("Foulborn {name}");
    let stock = g.stock();
    let prices = stock.find(corrupted, 1, |p| (is_unique(&p.kind) && *p.name == *foul_name).then_some(0));
    let asked: Vec<(Option<String>, f64)> = prices.first().map(|p| p.prices.iter().map(|i| ((!i.variant.is_empty()).then(|| i.variant.to_string()), i.chaos)).collect()).unwrap_or_default();
    let mut kinds = foulborn(tips, name, false, "", &asked, None);
    // In the data's own order, as the kinds are named there.
    let order: Vec<Option<&String>> = tips.uniques.get(&foul_name).map(|t| t.v.iter().map(|r| r.n.as_ref()).collect()).unwrap_or_default();
    kinds.sort_by_key(|k| order.iter().position(|n| *n == k.name.as_ref()));
    let vestigial = vestigial_of(tips, name);
    if variants.is_empty() && kinds.is_empty() && vestigial.is_empty() { return None }
    let foul_range = if kinds.is_empty() { None } else { prices.first().map(|p| (p.low(), p.high())) };
    Some(Unique { name: name.into(), variants, foulborn: kinds, foul_range, vestigial, dust: own.and_then(|u| u.disenchant_value).and_then(dust), covered: vec![] })
}
/// The Foulborn copy of it, a version for each kind.
fn as_foul(tips: &Tips, u: Unique) -> Unique {
    let name = format!("Foulborn {}", u.name);
    let Some(t) = tips.uniques.get(&name).filter(|t| !t.v.is_empty()) else { return u };
    let all = |l: &String| t.v.iter().all(|r| r.i.contains(l) || r.e.contains(l));
    let variants = t.v.iter().map(|r| Variant { name: r.n.clone(), implicits: r.i.clone(), explicits: r.e.clone(), own: r.i.iter().chain(&r.e).filter(|l| !all(l)).cloned().collect(), base: t.b.clone(), level: r.l, foul: r.m.clone(), priced: true, shared: false }).collect();
    Unique { name, variants, ..u }
}
/// poe.ninja adds the base to some variants: "4 Flasks, Heavy Belt" is our "4 Flasks".
pub fn is_variant(sold: &str, name: &str) -> bool { sold == name || sold.strip_prefix(name).is_some_and(|r| r.starts_with(", ")) }
fn dust(value: f64) -> Option<String> {
    let dust = (value * 2500.).floor();
    if dust <= 0. { return None }
    Some(if dust >= 1000. { format!("{}k dust", woke_net::js::num((dust / 100.).round() / 10.)) } else { format!("{} dust", woke_net::js::num(dust)) })
}
/// A PoE 2 unique: one version for each base it comes on.
fn unique2_of(g: &Given, tips: &Tips, name: &str) -> Option<Unique> {
    let u = tips.poe2.get(name);
    let mut bases: Vec<String> = u.and_then(|u| u.base.clone()).into_iter().collect();
    for i in g.data().items_by_ref(Namespace::Unique, name).into_iter().flatten() {
        if let Some(b) = i.unique.as_ref().map(|u| &u.base).filter(|b| !b.is_empty() && !bases.contains(b)) { bases.push(b.clone()) }
    }
    for b in u.into_iter().flat_map(|u| &u.variants).filter_map(|v| v.base.as_ref()) { if !bases.contains(b) { bases.push(b.clone()) } }
    let many = bases.len() > 1;
    let mut covered = vec![];
    let first = bases.first().map(|b| implicits_of(b));
    let mut variants: Vec<Variant> = bases.into_iter().enumerate().map(|(i, b)| {
        // Its first base has its own lines; another's are those of the version on it.
        let on: Vec<_> = u.into_iter().flat_map(|u| &u.variants).filter(|v| v.base.as_ref() == Some(&b)).collect();
        let of = if i == 0 { u } else { on.first().copied().or(u) };
        if i > 0 && on.len() == 1 { covered.push(b.clone()) }
        let lines = |pick: fn(&Poe2Unique) -> &Vec<String>| of.map(|v| shown(pick(v)).collect::<Vec<String>>()).unwrap_or_default();
        let mut implicits: Vec<String> = lines(|v| &v.implicit).iter().map(|l| varies(l)).collect();
        // On a base with no version of its own it has that base's own lines, if it had its first base's. A skill it grants itself stays.
        if i > 0 && on.is_empty() && let Some(first) = &first {
            let own: Vec<String> = implicits.iter().filter(|l| l.starts_with(GRANTS) && !first.contains(l)).cloned().collect();
            if implicits.iter().filter(|l| !own.contains(l)).eq(first) { implicits = own.into_iter().chain(implicits_of(&b)).collect() }
        }
        Variant { name: many.then(|| b.clone()), implicits, explicits: lines(|v| &v.explicit), base: b, priced: true, ..Variant::default() }
    }).collect();
    let all: Vec<Vec<String>> = variants.iter().map(|v| [&v.implicits[..], &v.explicits[..]].concat()).collect();
    for (v, own) in variants.iter_mut().zip(&all) { v.own = own.iter().filter(|l| !all.iter().all(|a| a.contains(l))).cloned().collect() }
    (!variants.is_empty()).then(|| Unique { name: name.into(), variants, covered, ..Unique::default() })
}

/// Every unique on a base: the priced ones, dearest first, then the rest by name.
fn on_base(g: &Given, base: &str, corrupted: Corrupted) -> Vec<OnBase> {
    let (w, stock) = (&g.search.world, g.stock());
    let things = w.things().uniques_on(base);
    let names: Vec<String> = if things.is_empty() { uniques_on(&w.data, base) } else { things.iter().map(|n| n.to_string()).collect() };
    if names.is_empty() { return vec![] }
    let on: HashSet<&str> = names.iter().map(String::as_str).collect();
    let mut out: Vec<OnBase> = stock.find(corrupted, 100, |p| (is_unique(&p.kind) && on.contains(plain_name(&p.name))).then_some(0)).into_iter()
        .map(|p| OnBase { name: p.name.to_string(), row: Some(price_row(p)) }).collect();
    let has: HashSet<&str> = stock.uniques.iter().map(|n| plain_name(n)).collect();
    let mut rest: Vec<OnBase> = names.iter().filter(|n| !has.contains(n.as_str())).map(|n| OnBase { name: n.clone(), row: None }).collect();
    rest.sort_by(|a, b| locale_cmp(&a.name, &b.name));
    out.extend(rest);
    out
}

const BLOOD_ALTAR: &str = "Blood Altar";
fn altar(tips: &Tips, e: &Entry, unique: Option<&str>) -> Option<Altar> {
    let all = || tips.bestiary.recipes.iter().cloned().enumerate();
    if let What::Price(p) = &e.what && &*p.kind == "Beast" {
        let recipes: Vec<_> = all().filter(|(_, r)| r.b.iter().any(|b| **b == *p.name)).collect();
        let n = recipes.len();
        if n == 0 { return None }
        return Some(Altar { recipes, me: Some(p.name.to_string()), heading: format!("{BLOOD_ALTAR} · {n} recipe{}", if n > 1 { "s" } else { "" }), note: "".into() })
    }
    // The portal to the den of the spirit boss that drops it.
    let (boss, _) = tips.bestiary.dens.iter().find(|d| d.1.iter().any(|u| Some(u.as_str()) == unique))?;
    let recipes: Vec<_> = all().filter(|(_, r)| r.g == "Open a Portal" && r.r.contains(boss.as_str())).collect();
    let den = one_line(recipes.first()?.1.r.strip_prefix("to ").unwrap_or(&recipes[0].1.r));
    Some(Altar { recipes, me: None, heading: "From the Bestiary".into(), note: format!("{boss} drops it in {den}, opened at the {BLOOD_ALTAR}.") })
}
