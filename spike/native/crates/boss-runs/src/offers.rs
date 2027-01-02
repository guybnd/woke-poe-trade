//! What Boss runs answers in the Ctrl + Space search: a boss with its entry and
//! drops, the Nightmare maps by what they are worth (PoE 1), and which boss an
//! item drops from. As today's cards say it (search/lookups/bosses.ts,
//! search/lookups/nightmare.ts, boss-runs/poe2/boss-cards.ts).
use crate::calc::{self, RateFrom, Worth, weigh};
use crate::feature::KIND;
use crate::nightmare::{self, MAP, MAPS, Map, Vaults, given};
use crate::prefs::{Mode, Prefs};
use crate::prices::{Prices, Searched};
use crate::table::{self, Boss, Drop};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use woke_base::text::{trim, utf16};
use woke_net::boss2::{self, Gem, Origin, RAISES};
use woke_net::js;
use woke_net::prices::gems::signed;
use woke_net::prices::variable::{self, is_variable};
use woke_search_rows::text::{letters_of, rank};
use woke_search_rows::{Action, Card, Cell, Cx, Does, Offers, Read, Row, Section, Table, TableRow, Tip};

const DRAGON: &str = "fas fa-dragon";
/// So many drops of a boss.
const DROPS: usize = 12;
/// "the" would list half the bosses.
const LEAST: usize = 4;

/// All of them, for the app's list.
pub fn all() -> Vec<Arc<dyn Offers>> { vec![Arc::new(Bosses), Arc::new(Nightmare::default()), Arc::new(DropsFrom), Arc::new(Bosses2::default()), Arc::new(TopGems), Arc::new(OneGem)] }

fn percent(chance: f64) -> String {
    let p = chance * 100.;
    format!("{}%", js::num(if p >= 10. { js::round(p) } else { js::precision(p, 2) }))
}
fn open(cx: &Cx) -> Option<Action> { (cx.on)(KIND).then(|| Action::tool("Open Boss Runs", KIND)) }
/// The tool's own settings; none while it's off.
fn mine(cx: &Cx) -> Option<Prefs> { (cx.on)(KIND).then(|| Prefs::read(&(cx.tool)(KIND).unwrap_or_default(), false)) }
/// Those named so, fought on a map named so, or with an entry whose name begins so, the closest first.
fn named<'a>(all: &'a [Arc<Boss>], typed: &str) -> Vec<&'a Arc<Boss>> {
    let near = |b: &Boss| rank(&b.name, typed).into_iter().chain(b.entry.iter().any(|e| rank(&e.name, typed) == Some(0)).then_some(1)).chain(b.fight.iter().flat_map(|f| &f.maps).filter_map(|m| rank(m, typed)).min().map(|r| r.max(1))).min().filter(|r| *r < 2);
    let mut hits: Vec<_> = all.iter().filter_map(|b| Some((near(b)?, b))).collect();
    hits.sort_by_key(|h| h.0);
    hits.into_iter().take(4).map(|h| h.1).collect()
}
/// None when any part of it has no price, or it isn't known.
fn entry_cost(b: &Boss, price: &dyn Fn(&str) -> Option<f64>) -> Option<f64> {
    if b.entry_unknown { return None }
    b.entry.iter().try_fold(0., |sum, e| Some(sum + price(&e.name)? * e.qty))
}
/// A boss's card, the same in both games: what it takes, what a kill gives, and its drops as `drop` writes them.
struct Told { id: String, entry: Vec<Row>, cost: Option<f64>, loot: Option<(&'static str, f64)>, /** With its price. */ drops: Vec<(f64, Row)>, words: Vec<String> }
impl Told {
    fn card(mut self, b: &Boss, cx: &Cx) -> Card {
        let mut summary = vec![];
        if let Some((label, loot)) = self.loot {
            summary.push(Row::new(label).chaos(loot));
            if let Some(cost) = self.cost { summary.push(Row::new("After Entry Cost").chaos(loot - cost)) }
        }
        let many = self.drops.len();
        self.drops.sort_by(|a, b| b.0.total_cmp(&a.0));
        self.drops.truncate(DROPS);
        let drops = (many > 0).then(|| Section::rows(self.drops.into_iter().map(|d| d.1).collect()).label(if many > DROPS { format!("Top {DROPS} Drops by Price") } else { "Drops".into() }));
        Card::new(self.id, "Bosses", &b.name, self.cost.map_or("Boss".into(), |c| format!("Boss · entry {}", cx.rates.price(c))), DRAGON)
            .section(Section::rows(self.entry).label("Entry")).sections((!summary.is_empty()).then(|| Section::rows(summary))).sections(drops)
            .section(Section::text(self.words)).actions(open(cx))
    }
}
fn entry_rows(b: &Boss, price: &dyn Fn(&str) -> Option<f64>) -> Vec<Row> { b.entry.iter().map(|e| Row::new(format!("{} × {}", js::num(e.qty), e.name)).chaos(price(&e.name).map(|p| p * e.qty)).item(&e.name)).collect() }

// ---- PoE 1's bosses ----

struct Bosses;
impl Offers for Bosses {
    fn id(&self) -> &'static str { "bosses" }
    fn order(&self, _: bool) -> i32 { 30 }
    fn look_up(&self, typed: &str, cx: &Cx) -> Vec<Card> {
        if cx.poe2 || letters_of(typed) < LEAST { return vec![] }
        named(table::poe1(), typed).into_iter().map(|b| card(b, cx)).collect()
    }
}
/// One whose roll sets its worth has only its unidentified price.
fn drop_price(cx: &Cx, d: &Drop) -> Option<f64> { if d.variable { (cx.unid)(&d.name) } else { d.variant.as_deref().and_then(|v| cx.price_of(&d.name, Some(v))).or_else(|| cx.price(&d.name)) } }
/// An unidentified one's price says so, says when it's old, and can be looked up from here.
fn drop_row(cx: &Cx, d: &Drop, chaos: Option<f64>, label: String) -> Row {
    if !d.variable { return Row::new(label).chaos(chaos).item(&d.name).bulk() }
    let c = (cx.checked)(&d.name);
    let row = Row::new(format!("{label} · Unidentified{}", match chaos { Some(_) if c.asked => " · Checking", Some(_) if c.old => " · Old", _ => "" })).item(&d.name);
    let row = match chaos { Some(_) => row.chaos(chaos).bulk(), None => row.value(if c.asked { "…" } else if c.few { "Too Few" } else { "—" }) };
    if c.can && (chaos.is_none() || c.old) { row.action(Action::new("Check", Does::CheckUnid(d.name.clone()))) } else { row }
}
/// Without the dearest of its drops a kill's sum would say far too little: then there's none, and this says why.
fn not_looked_up(b: &Boss, price: &dyn Fn(&Drop) -> Option<f64>) -> Option<String> {
    let names: Vec<&str> = b.drops.iter().filter(|d| d.variable && d.chance.is_some() && price(d).is_none()).map(|d| &*d.name).collect();
    (!names.is_empty()).then(|| format!("No unidentified price: {}.", names.join(", ")))
}
fn card(b: &Boss, cx: &Cx) -> Card {
    let price = |n: &str| cx.price(n);
    let cost = entry_cost(b, &price);
    let mut entry = entry_rows(b, &price);
    if b.entry.len() > 1 || b.entry.first().is_some_and(|e| e.qty > 1.) { entry.push(Row::new("Entry Total").chaos(cost)) }
    if b.entry.is_empty() { entry.push(Row::new("No entry item").dim()) }
    // A floor: what nobody counted is worth nothing here.
    let known: Vec<f64> = b.drops.iter().filter_map(|d| Some(d.chance? * drop_price(cx, d)? * d.qty.unwrap_or(1.))).collect();
    let words = match &b.source {
        Some(s) => format!("Rates: {}. Unidentified uniques count at their trade price; unknown rates aren't counted.", s.label),
        None => "No public drop rates for this boss.".into(),
    };
    let missing = not_looked_up(b, &|d| drop_price(cx, d));
    Told {
        id: format!("boss:{}", b.id), entry, cost: cost.filter(|_| !b.entry.is_empty()),
        loot: (!known.is_empty() && missing.is_none()).then(|| ("Loot per Kill (Known Rates)", known.iter().sum())),
        drops: b.drops.iter().map(|d| (drop_price(cx, d).unwrap_or(0.), drop_row(cx, d, drop_price(cx, d), d.chance.map_or_else(|| d.name.clone(), |c| format!("{} · {}", d.name, percent(c)))))).collect(),
        words: std::iter::once(words).chain(missing).collect(),
    }.card(b, cx)
        .actions(b.source.as_ref().map(|s| Action::url("Drop Rate Source", &s.url)))
        .action(Action::url("poedb", format!("https://www.google.com/search?q={}", js::encode_uri_component(&format!("site:poedb.tw/us {}", b.name)))))
}

// ---- where it drops ----

/// Of the names that begin with what was typed, the shortest: "awakened enl" before every other Awakened gem.
fn shortest<'a>(names: impl Iterator<Item = &'a str>, typed: &str) -> Vec<&'a str> {
    let mut seen = HashSet::new();
    let mut hits: Vec<&str> = names.filter(|n| seen.insert(*n) && rank(n, typed) == Some(0)).collect();
    hits.sort_by_key(|n| utf16(n));
    hits.truncate(3);
    hits
}
/// `from`: each boss, and its line.
fn drop_card(id: &str, d: &Drop, price: Row, from: Vec<(String, Row)>, cx: &Cx) -> Card {
    let place = if from.len() == 1 { from[0].0.clone() } else { format!("{} bosses", from.len()) };
    Card::new(format!("{id}:{}", d.name), "Where It Drops", format!("{} drops from {place}", d.name), "Boss Drop", "fas fa-gift").tip(Tip::of(&d.name))
        .section(Section::rows(vec![price]))
        .actions(from.iter().take(3).map(|f| Action::search(&f.0, &f.0))).actions(open(cx))
        .section(Section::rows(from.into_iter().map(|f| f.1).collect()).label("Dropped By"))
}
struct DropsFrom;
impl Offers for DropsFrom {
    fn id(&self) -> &'static str { "boss-drops" }
    fn order(&self, _: bool) -> i32 { 60 }
    fn look_up(&self, typed: &str, cx: &Cx) -> Vec<Card> {
        if cx.poe2 || letters_of(typed) < LEAST { return vec![] }
        // The Nightmare maps count as bosses while the tool is on.
        let maps = mine(cx).map(|p| evaluate(p, cx)).unwrap_or_default();
        let bosses = table::poe1();
        let names = bosses.iter().flat_map(|b| &b.drops).map(|d| &*d.name).chain(maps.iter().flat_map(|w| &w.drops).map(|d| &*d.name));
        shortest(names, typed).into_iter().map(|name| {
            let by: Vec<(&Arc<Boss>, &Drop)> = bosses.iter().filter_map(|b| Some((b, b.drops.iter().find(|d| d.name == name)?))).collect();
            let mut from: Vec<(f64, (String, Row))> = by.iter().map(|(b, d)| {
                let row = Row::new(d.chance.map_or_else(|| b.name.clone(), |c| format!("{} · {} of kills", b.name, percent(c))));
                let cost = entry_cost(b, &|n| cx.price(n)).filter(|_| !b.entry.is_empty());
                (d.chance.unwrap_or(-1.), (b.name.clone(), match cost { Some(c) => row.value(format!("entry {}", cx.rates.price(c))), None => row }))
            }).collect();
            from.extend(maps.iter().filter_map(|w| Some((w, w.drops.iter().find(|d| d.name == name)?))).map(|(w, d)| {
                let (about, end) = if d.rate_from == RateFrom::Estimate { ("~", " (est.)") } else { ("", "") };
                let copies = d.chance.map(|_| given(d));
                let label = match copies { None => w.boss.name.clone(), Some(n) => format!("{} · {about}{} a kill{end}", w.boss.name, if n > 1. { js::num(js::fixed(n, 1)) } else { percent(n) }) };
                (copies.unwrap_or(-1.), (w.boss.name.clone(), Row::new(label).value("Nightmare Map")))
            }));
            // Likeliest first.
            from.sort_by(|a, b| b.0.total_cmp(&a.0));
            let d = by.first().map_or_else(|| Drop { variable: is_variable(name, false), ..Drop::new(name) }, |(_, d)| (*d).clone());
            drop_card("drop", &d, drop_row(cx, &d, drop_price(cx, &d), name.into()), from.into_iter().map(|f| f.1).collect(), cx)
        }).collect()
    }
}

// ---- PoE 1's Nightmare maps ----

/// Also those the player added to a map's drops.
fn searched<'a>(cx: &'a Cx) -> Searched<'a> { Searched(cx.prices, MAPS.iter().map(|m| m.unique).chain(variable::POE1.iter().map(|v| v.0)).filter_map(|n| Some((n, (cx.unid)(n)?))).collect()) }
/// The five by what their loot is worth, by the player's own numbers. The map you run is the entry, and every drop counts.
fn evaluate(mine: Prefs, cx: &Cx) -> Vec<Worth> {
    let p = Prefs { own_entry: false, planned_runs: 0., ..mine };
    let mut all: Vec<Worth> = nightmare::bosses(nightmare::per_kill(&p)).iter().map(|b| weigh(b, false, &p, &searched(cx))).collect();
    all.sort_by(|a, b| b.loot.total_cmp(&a.loot));
    all
}
fn map_of(w: &Worth) -> &'static Map { MAPS.iter().find(|m| m.id == w.boss.id).expect("one of the five") }
fn share(d: &calc::Row) -> String {
    if d.chance.is_none() { return "rate unknown".into() }
    let p = given(d) * 100.;
    format!("{}{}%", if d.rate_from == RateFrom::Estimate { "~" } else { "" }, js::num(if p >= 10. { js::round(p) } else { js::fixed(p, 1) }))
}
fn profit(w: &Worth) -> Option<f64> { w.entry_missing.is_empty().then_some(w.profit) }
/// Prices as the search has them, and nothing in the place of a version that has none.
struct Exact<'a>(Searched<'a>);
impl Prices for Exact<'_> {
    fn price(&self, name: &str, variant: Option<&str>) -> Option<f64> { match variant { Some(v) => self.0.0.variant(name, v), None => self.0.0.of(name) } }
    fn thin(&self, name: &str, variant: Option<&str>) -> Option<u32> { self.0.thin(name, variant) }
    fn variants(&self, name: &str, skip_thin: bool) -> Option<crate::prices::Spread> { self.0.variants(name, skip_thin) }
    fn all_thin(&self, name: &str) -> bool { self.0.all_thin(name) }
    fn quote(&self, _: &str) -> Option<crate::prices::Quote> { None }
}

#[derive(Default)]
struct Nightmare(Read<Vaults>);
/// "nightmare", "T17 maps": all five.
fn asks_for_all(q: &str) -> bool {
    let q = q.to_lowercase();
    matches!(q.strip_suffix(" maps").or(q.strip_suffix(" map")).unwrap_or(&q), "nightmare" | "t17" | "tier 17")
}
impl Offers for Nightmare {
    fn id(&self) -> &'static str { "nightmare" }
    fn order(&self, _: bool) -> i32 { 40 }
    fn look_up(&self, typed: &str, cx: &Cx) -> Vec<Card> {
        let (q, n) = (trim(typed), letters_of(typed));
        if cx.poe2 || n < 3 { return vec![] }
        let every = asks_for_all(q);
        let near = |name: &str| rank(name, q).is_some_and(|r| r < 2);
        let hits: Vec<&Map> = if every || n < LEAST { vec![] } else { MAPS.iter().filter(|m| near(&format!("{} Map", m.name)) || near(m.name) || m.bosses.iter().any(|b| near(b))).collect() };
        if !every && hits.is_empty() { return vec![] }
        let Some(mine) = mine(cx) else { return vec![] };
        let note = format!("~ is an estimate: no drop rates are published. {} fragments a kill, 80% from the boss's favoured ones, 5% for the unique (3.29 guide). % is copies a kill. Change it or log kills in Boss Runs › Nightmare.", js::num(mine.frags.unwrap_or(nightmare::PER_KILL)));
        let vaults = self.0.get(cx, |cx| std::fs::read(cx.root.join("data/league/vaults.json")).ok().and_then(|b| Vaults::read(&b).ok()).unwrap_or_default());
        let all = evaluate(mine, cx);
        // "nightmare of" names every boss: all five say it best.
        let cards = if every || hits.len() > 2 { vec![overview(&all, &vaults, cx)] } else { hits.iter().filter_map(|m| all.iter().find(|w| w.boss.id == m.id)).map(|w| map_card(w, &vaults, cx)).collect() };
        cards.into_iter().map(|c| c.section(Section::line(&note)).actions(open(cx)).action(Action::url("Rates Source", nightmare::SOURCE.1))).collect()
    }
}
fn overview(all: &[Worth], vaults: &Vaults, cx: &Cx) -> Card {
    let rows = all.iter().map(|w| {
        let m = map_of(w);
        let of = |name: &str| w.drops.iter().find(|d| d.name == name).map(share);
        let mut said: Vec<String> = m.favoured.iter().filter_map(|f| Some(format!("{f} {}", of(&format!("{f} Fragment"))?))).collect();
        said.extend(of(m.unique).map(|s| format!("{} {s}", m.unique)));
        said.extend(vaults.of(m).map(|v| format!("{} vault", v.short())));
        TableRow { chaos: profit(w), ..TableRow::new(vec![Cell::sub(m.name, Some(said.join(" · "))), cx.rates.price(w.loot).into()]) }
    }).collect();
    Card::new("nightmare:all", "Bosses", "Nightmare (T17) Maps", all.first().map_or("Boss Fragments and Uniques".into(), |w| format!("Best: {}", map_of(w).name)), DRAGON).tip(Tip::of(MAP))
        .section(Section::rows(vec![Row::new(MAP).chaos(cx.price(MAP)).item(MAP)]))
        .section(Section::table(Table { price_at: Some(2), ..Table::new(&["Map · Favoured Drops", "Loot", "Profit"], rows) }).label("Run It As"))
}
fn map_card(w: &Worth, vaults: &Vaults, cx: &Cx) -> Card {
    let (m, profit) = (map_of(w), profit(w));
    let mut summary = vec![
        Row::new(format!("Entry: {MAP}")).chaos(profit.map(|_| w.entry)).item(MAP),
        Row::new("Loot per Kill").chaos(w.loot),
        Row::new("Profit per Map").chaos(profit),
    ];
    if let Some(v) = vaults.of(m) {
        let row = Row::new(format!("Extra: {} (Average)", v.name)).action(Action::search("Vault Rewards", v.short()));
        summary.push(match nightmare::typical(v, &Exact(searched(cx))) { Some(c) => row.chaos(c), None => row.value("varies").dim() });
    }
    // They are sorted by what they add.
    let drops = w.drops.iter().map(|d| {
        let what = if d.name.strip_suffix(" Fragment").is_some_and(|f| m.favoured.contains(&f)) { " · favoured" } else if d.name == m.unique { " · its unique" } else { "" };
        let label = format!("{} · {}{what}", d.name, share(d));
        if d.price.mode == Some(Mode::Unid) { return drop_row(cx, &Drop { variable: true, ..Drop::new(&d.name) }, d.price.chaos, label) }
        Row::new(label).chaos(d.price.chaos).item(&d.name).bulk()
    }).collect();
    let worth = profit.map_or("T17".into(), |p| format!("{} a map", signed(p, |c| cx.rates.price(c))));
    Card::new(format!("nightmare:{}", m.id), "Bosses", format!("{} (Nightmare)", w.boss.name), format!("{} · {worth}", m.bosses[0]), DRAGON).tip(Tip::of(MAP))
        .section(Section::rows(summary)).section(Section::rows(drops).label("Drops"))
}

// ---- PoE 2: a boss, and where it drops ----

#[derive(Default)]
struct Bosses2(Read<Vec<Arc<Boss>>>);
impl Offers for Bosses2 {
    fn id(&self) -> &'static str { "boss-runs" }
    fn order(&self, _: bool) -> i32 { 92 }
    fn look_up(&self, typed: &str, cx: &Cx) -> Vec<Card> {
        if !cx.poe2 || letters_of(typed) < LEAST { return vec![] }
        let all = self.0.get(cx, |cx| std::fs::read(cx.root.join("data/poe2/uniques.json")).ok().and_then(|b| table::poe2(&b).ok()).unwrap_or_default());
        let book = &cx.prices.book;
        let price = |n: &str| if book.is_empty() { None } else { boss2::drop_price(book, n, |n| (cx.unid)(n)) };
        let mut out: Vec<Card> = named(&all, typed).into_iter().map(|b| card2(b, &price, cx)).collect();
        out.extend(shortest(all.iter().flat_map(|b| &b.drops).map(|d| &*d.name).filter(|n| boss2::gem(n).is_none() && !boss2::is_common(n)), typed).into_iter().map(|name| {
            let from = all.iter().filter(|b| b.drops.iter().any(|d| d.name == name)).map(|b| {
                let row = Row::new(b.fight.and_then(|f| f.said(name)).map_or_else(|| b.name.clone(), |p| format!("{} · {p} of kills", b.name)));
                (b.name.clone(), match entry_cost(b, &price) { Some(c) => row.value(format!("entry {}", cx.rates.price(c))), None => row })
            }).collect();
            let d = all.iter().flat_map(|b| &b.drops).find(|d| d.name == name).map_or_else(|| Drop::new(name), Drop::clone);
            drop_card("poe2-drop", &d, drop_row(cx, &d, price(name), name.into()), from, cx)
        }));
        out
    }
}
fn card2(b: &Boss, price: &dyn Fn(&str) -> Option<f64>, cx: &Cx) -> Card {
    let cost = entry_cost(b, price);
    let mut entry = if b.entry_unknown { vec![Row::new("Not known yet").dim()] } else { entry_rows(b, price) };
    if b.entry.len() > 1 { entry.push(Row::new("Entry Total").chaos(cost)) }
    let prices: HashMap<&str, f64> = b.drops.iter().filter_map(|d| Some((&*d.name, price(&d.name)?))).collect();
    let known: Vec<f64> = b.drops.iter().filter_map(|d| Some(d.chance? * d.qty.unwrap_or(1.) * prices.get(&*d.name)?)).collect();
    let missing = not_looked_up(b, &|d| prices.get(&*d.name).copied());
    let mut words: Vec<String> = b.fight.iter().map(|f| f.basis()).collect();
    if !known.is_empty() && missing.is_none() { words.push("Loot is each drop's chance times its price; one without a known chance isn't counted.".into()) }
    words.extend(missing.clone());
    if b.arena_unknown { words.push("Arena unknown: Boss Runs can't tell when you fight it, so log kills by hand.".into()) }
    Told {
        id: format!("poe2-boss:{}", b.id), entry, cost,
        loot: (!known.is_empty() && missing.is_none()).then(|| ("Loot per Kill (Estimate)", known.iter().sum())),
        drops: b.drops.iter().map(|d| {
            let chaos = prices.get(&*d.name).copied();
            (chaos.unwrap_or(0.), drop_row(cx, d, chaos, b.fight.and_then(|f| f.said(&d.name)).map_or_else(|| d.name.clone(), |p| format!("{} · {p}", d.name))))
        }).collect(),
        words,
    }.card(b, cx).actions(b.source.as_ref().map(|s| Action::url("poe2wiki", &s.url)))
}

// ---- PoE 2: lineage gems, and where they drop ----

/// "lineage gems": so many of them, the dearest first.
const TOP: usize = 5;
struct TopGems;
/// The words that ask for all of them, from "linea" on.
fn asks_for_gems(typed: &str) -> bool {
    let q = trim(typed).to_lowercase();
    letters_of(&q) > LEAST && ["lineage gems", "lineage supports", "lineage support gems"].iter().any(|w| w.starts_with(&q))
}
impl Offers for TopGems {
    fn id(&self) -> &'static str { "lineage-gems" }
    fn order(&self, _: bool) -> i32 { 20 }
    fn look_up(&self, typed: &str, cx: &Cx) -> Vec<Card> {
        if !cx.poe2 || !asks_for_gems(typed) { return vec![] }
        let mut all: Vec<(&Gem, Option<f64>)> = boss2::gems().iter().map(|g| (g, boss2::price(&cx.prices.book, g.name))).collect();
        all.sort_by(|a, b| b.1.unwrap_or(-1.).total_cmp(&a.1.unwrap_or(-1.)));
        all.into_iter().take(TOP).map(|(g, p)| {
            let o = g.from[0];
            let from = match o { Origin::AnyMap => "drops in any map".into(), o => format!("drops from {}{}", o.name(), if o.chance() == boss2::Chance::Unknown { String::new() } else { format!(", {}", o.text()) }) };
            gem_card(g, p, "Lineage Gems, Top 5 by Price", g.name.into(), from, cx)
        }).collect()
    }
}
struct OneGem;
impl Offers for OneGem {
    fn id(&self) -> &'static str { "lineage-gem" }
    fn order(&self, _: bool) -> i32 { 93 }
    fn look_up(&self, typed: &str, cx: &Cx) -> Vec<Card> {
        if !cx.poe2 || letters_of(typed) < LEAST { return vec![] }
        shortest(boss2::gems().iter().map(|g| g.name), typed).into_iter().filter_map(boss2::gem)
            .map(|g| { let from = if g.from.len() == 1 { g.from[0].name().to_string() } else { format!("{} places", g.from.len()) }; gem_card(g, boss2::price(&cx.prices.book, g.name), "Where It Drops", match g.from[0] { Origin::AnyMap => format!("{} drops in any map", g.name), _ => format!("{} drops from {from}", g.name) }, g.from[0].words(), cx) }).collect()
    }
}
/// `says`: after its price, under its name.
fn gem_card(g: &Gem, price: Option<f64>, group: &str, name: String, says: String, cx: &Cx) -> Card {
    let first = g.from[0];
    let mut rows = vec![];
    for o in &g.from {
        rows.push(match o { Origin::AnyMap => Row::new("Any Map"), o => Row::new(o.full()) }.value(if o.chance() == boss2::Chance::Unknown { "chance not known".into() } else { o.text() }));
        if let Origin::Boss(f, _) = o { rows.extend(f.entry.iter().flatten().map(|e| Row::new(format!("Entry: {} × {}", js::num(e.qty), e.name)).chaos(boss2::price(&cx.prices.book, &e.name).map(|p| p * e.qty)).item(&e.name))) }
    }
    let mut seen = HashSet::new();
    let raises: Vec<String> = g.from.iter().flat_map(|o| o.raises()).filter(|m| seen.insert(&m.text)).map(|m| format!("{}: {}", m.name, m.text)).collect();
    Card::new(format!("lineage:{}", g.name), group, name, match price { Some(p) => format!("{} · {says}", cx.rates.price(p)), None => format!("Lineage gem · {says}") }, "fas fa-gem").tip(Tip::of(g.name))
        .section(Section::rows(vec![Row::new(g.name).chaos(price).item(g.name).bulk()]))
        .section(Section::rows(rows).label("Drops From")).sections((!raises.is_empty()).then(|| Section::text(raises).label(RAISES)))
        .sections((first != Origin::AnyMap).then(|| Section::line(first.hover(g.name).1)))
        .actions((cx.on)(KIND).then(|| Action::open("All Lineage Gems, in Boss Runs", KIND, "gems")))
        .actions(g.from.iter().filter_map(|o| if let Origin::Boss(f, _) = o { Some(Action::search(&f.name, &f.name)) } else { None }))
}
