//! What the side shows of a picked row beside what the row itself says: its
//! prices by version, a unique's mods and kinds, a base's uniques, a beast's
//! recipes, where a card drops. No window code. It reads files the first time,
//! so off the window's thread (`Detail::of`).
use crate::given::Given;
use serde::Deserialize;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use woke_core::{BaseType, GameData, Namespace};
use woke_net::prices::cards::{CardDrops, DropFacts};
use woke_net::prices::list::Item;
use woke_net::prices::trust::{saved_step, thin_mark};
use woke_net::prices::units::Rates;
use woke_net::prices::variable::is_variable;
use woke_net::related::beasts::Recipe;
use woke_net::related::made::can_make;
use woke_net::related::tips::{Drop, Tips};
use woke_net::related::unique::{Foul, MOST_EXPLICITS, MOST_IMPLICITS, foulborn, vestigial_of};
use woke_net::related::{locale_cmp, uniques_on};
use woke_panel::related::read_tips;
use woke_search::found::{Entry, What};
use woke_search::items::{Corrupted, Priced, is_unique, plain_name, price_row};
use woke_search_rows::text::one_line;

/// One price of an item: a line of the table.
#[derive(Clone, Debug)]
pub struct Line { pub label: String, pub item: Item, /** Why it may be a few fake listings. */ pub doubt: Option<String>, pub thin: Option<String> }
/// A currency's round amounts: how many, in the small unit, in divines.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Conv { pub name: String, pub rows: Vec<(f64, Option<f64>, Option<f64>)>, pub per_divine: Option<f64>, /** The small unit is the exalt. */ pub exalts: bool }

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Variant { pub name: Option<String>, pub implicits: Vec<String>, pub explicits: Vec<String>, /** Those not every variant has. */ pub own: Vec<String>, /** Base, level, defences. */ pub facts: Vec<String>, /** poe.ninja prices it. */ pub priced: bool }
#[derive(Clone, Debug, Default)]
pub struct Unique { pub name: String, pub variants: Vec<Variant>, pub foulborn: Vec<Foul>, /** What poe.ninja asks for them, least and most. */ pub foul_range: Option<(f64, f64)>, pub vestigial: Vec<Vec<String>>, pub restricted: Option<String> }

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
    pub unique: Option<Unique>,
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
    pub fn of(g: &Given, e: &Entry, corrupted: Corrupted) -> Detail {
        let (data, poe2, rates) = (g.data(), g.poe2(), g.rates());
        let info = info_of(data, e);
        let priced = match &e.what { What::Price(p) => Some(p.clone()), What::Card(c) if poe2 => c.item.as_ref().and_then(|i| card_prices(g, &i.namespace, &i.name)), _ => None };
        let foul = match &e.what { What::Price(p) => is_foul(&p.name), What::Item(_) => is_foul(&e.name), _ => false };
        let unique = match &e.what { What::Card(_) => None, _ => info.as_ref().filter(|i| i.namespace == Namespace::Unique).map(|i| i.ref_name.clone()) };
        // Only a unique's mods and a beast's recipes need the files; both are PoE 1's.
        let beast = matches!(&e.what, What::Price(p) if &*p.kind == "Beast");
        let tips = if poe2 || (unique.is_none() && !beast) { None } else { read_tips(data) };
        let tips = tips.as_deref();
        let base = match &e.what {
            What::Item(t) if t.ns == Namespace::Item => Some(&*t.ref_name),
            What::Price(p) if &*p.kind == "BaseType" => Some(&*p.name),
            _ => None,
        };
        let rolls = match &e.what { What::Price(p) => Some(&*p.name), What::Card(c) => c.id.strip_prefix("drop:"), _ => None };
        let card = match &e.what { What::Price(p) if &*p.kind == "DivinationCard" => Some(&*p.name), What::Item(t) if t.ns == Namespace::DivinationCard => Some(&*t.ref_name), _ => None };
        Detail {
            id: e.id.clone(),
            checks: can_check(g, e, foul, info.as_ref()),
            info,
            foul,
            lines: priced.as_deref().map(|p| lines(g, p, &rates)).unwrap_or_default(),
            conv: priced.as_deref().filter(|p| &*p.kind == "Currency").and_then(|p| conversions(&p.name, p.high(), &rates)),
            unid: rolls.filter(|n| is_variable(n, poe2)).map(String::from),
            unique: unique.as_deref().zip(tips).and_then(|(n, t)| unique_of(g, t, n, e, corrupted)),
            on_base: base.map(|b| on_base(g, b, corrupted)).unwrap_or_default(),
            altar: tips.and_then(|t| altar(t, e, unique.as_deref())),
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
            None => saved_step(i.chaos, i.d1, i.d7).map(|usual| format!("Was {} a day or a week ago. A sudden step like this is often a few fake listings: check live offers before you trust it.", rates.price(usual))),
        };
        Line { label, doubt, thin: thin_mark(i.gaps, i.vol, g.poe2()).map(|t| t.text()), item: i.clone() }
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

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
struct Base { ar: Option<[f64; 2]>, ev: Option<[f64; 2]>, es: Option<[f64; 2]>, l: Option<f64>, s: Option<f64>, d: Option<f64>, i: Option<f64> }
#[derive(Default, Deserialize)]
struct Bases(HashMap<String, Base>);

fn unique_of(g: &Given, tips: &Tips, name: &str, e: &Entry, corrupted: Corrupted) -> Option<Unique> {
    let tip = tips.uniques.get(name);
    let info = g.data().items_by_ref(Namespace::Unique, name).and_then(|l| l.first().cloned());
    let own = info.as_ref().and_then(|i| i.unique.as_ref());
    let base = tip.map(|t| t.b.as_str()).filter(|b| !b.is_empty()).or(own.map(|u| u.base.as_str()));
    let bases = g.search.world.kept::<Bases>(|w| w.json("tips/bases.json"));
    // Longer lists are a pool to roll from, not one item's mods.
    let rows: Vec<_> = tip.map_or(&[][..], |t| &t.v).iter().filter(|r| r.i.len() <= MOST_IMPLICITS && r.e.len() <= MOST_EXPLICITS && !(r.i.is_empty() && r.e.is_empty())).collect();
    let has = |r: &&woke_net::related::tips::UniqueRow, l: &String| r.i.contains(l) || r.e.contains(l);
    let sold = match &e.what { What::Price(p) if p.prices.iter().any(|v| !v.variant.is_empty()) => Some(&p.prices), _ => None };
    let variants: Vec<Variant> = rows.iter().map(|r| Variant {
        name: r.n.clone(), implicits: r.i.clone(), explicits: r.e.clone(),
        own: r.i.iter().chain(&r.e).filter(|l| !rows.iter().all(|r| has(r, l))).cloned().collect(),
        facts: base.map(|b| facts(b, bases.0.get(b), r.l, own.and_then(|u| u.disenchant_value))).unwrap_or_default(),
        // Only one poe.ninja prices by variant can be missing the one shown.
        priced: rows.len() < 2 || sold.is_none_or(|s| r.n.as_ref().is_none_or(|n| s.iter().any(|v| is_variant(&v.variant, n)))),
    }).collect();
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
    Some(Unique { name: name.into(), variants, foulborn: kinds, foul_range, vestigial, restricted: tips.drop_of(name).and_then(restricted) })
}
/// poe.ninja adds the base to some variants: "4 Flasks, Heavy Belt" is our "4 Flasks".
pub fn is_variant(sold: &str, name: &str) -> bool { sold == name || sold.strip_prefix(name).is_some_and(|r| r.starts_with(", ")) }
fn restricted(d: &Drop) -> Option<String> {
    const MOST: usize = 180;
    if d.d.unwrap_or(0) == 0 && d.r.unwrap_or(0) == 0 { return None }
    let t = d.t.as_deref().unwrap_or("Not a random drop on its base.");
    Some(if t.chars().count() > MOST { format!("{}…", t.chars().take(MOST - 1).collect::<String>().trim_end()) } else { t.into() })
}
/// Base, level, attributes, defences, and the dust it disenchants for at item level 84.
fn facts(base: &str, b: Option<&Base>, level: Option<f64>, disenchant: Option<f64>) -> Vec<String> {
    let num = woke_net::js::num;
    let mut out = vec![base.to_string()];
    let none = Base::default();
    let b = b.unwrap_or(&none);
    if let Some(l) = level.or(b.l).filter(|l| *l != 0.) { out.push(format!("Level {}", num(l))) }
    for (v, word) in [(b.s, "Str"), (b.d, "Dex"), (b.i, "Int")] { if let Some(v) = v.filter(|v| *v != 0.) { out.push(format!("{} {word}", num(v))) } }
    for (r, word) in [(b.ar, "Armour"), (b.ev, "Evasion"), (b.es, "Energy Shield")] {
        if let Some([lo, hi]) = r { out.push(if lo == hi { format!("{word} {}", num(lo)) } else { format!("{word} {}–{}", num(lo), num(hi)) }) }
    }
    if let Some(d) = disenchant.filter(|d| *d != 0.) {
        let dust = (d * 2500.).floor();
        out.push(if dust >= 1000. { format!("{}k dust", num((dust / 100.).round() / 10.)) } else { format!("{} dust", num(dust)) });
    }
    out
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
        return Some(Altar { recipes, me: Some(p.name.to_string()), heading: format!("{BLOOD_ALTAR} · {n} recipe{}", if n > 1 { "s" } else { "" }), note: "Since 3.30 a recipe needs only the beasts it names.".into() })
    }
    // The portal to the den of the spirit boss that drops it.
    let (boss, _) = tips.bestiary.dens.iter().find(|d| d.1.iter().any(|u| Some(u.as_str()) == unique))?;
    let recipes: Vec<_> = all().filter(|(_, r)| r.g == "Open a Portal" && r.r.contains(boss.as_str())).collect();
    let den = one_line(recipes.first()?.1.r.strip_prefix("to ").unwrap_or(&recipes[0].1.r));
    Some(Altar { recipes, me: None, heading: "From the Bestiary".into(), note: format!("{boss} drops it in {den}, opened at the {BLOOD_ALTAR}.") })
}
