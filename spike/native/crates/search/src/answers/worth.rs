//! "mageblood history": the last week's price. "mageblood vs headhunter": two
//! items side by side.
use super::*;
use crate::text::plain;
use crate::world::Ordered;
use std::collections::HashMap;
use woke_net::js::num;
use woke_net::prices::book::is_runic_base;
use woke_net::prices::list::Item;
use woke_net::related::tips::{Poe2Unique, UniqueTip};
use woke_search_rows::{Cell, Row, Table, TableRow, Tip};

/// The price a typed name means: that name's, else the only one it starts.
fn named<'a>(cx: &'a Cx, typed: &str) -> Option<&'a Item> {
    let q = plain(typed);
    if q.encode_utf16().count() < 3 { return None }
    let live = || cx.prices.list.items.iter().filter(|i| i.chaos > 0. && i.held.is_none());
    let mut hits: Vec<&Item> = live().filter(|i| i.name.to_lowercase() == q).collect();
    if hits.is_empty() { hits = live().filter(|i| i.name.to_lowercase().starts_with(&q)).collect() }
    if hits.iter().any(|h| h.name != hits[0].name) { return None }
    hits.iter().find(|i| i.variant.is_empty()).or(hits.iter().reduce(|a, b| if b.chaos < a.chaos { b } else { a })).copied()
}
/// "up 13%", "flat".
fn moved(now: f64, then: Option<f64>) -> Option<String> {
    let n = ((now / then.filter(|t| *t != 0.)? - 1.) * 100. + 0.5).floor();
    Some(if n > 0. { format!("up {}%", num(n)) } else if n < 0. { format!("down {}%", num(-n)) } else { "flat".into() })
}

pub fn history(_: &World, typed: &str, ask: &Ask) -> Vec<Card> { week(&plain(typed), &ask.cx).into_iter().collect() }
fn week(q: &str, cx: &Cx) -> Option<Card> {
    let m = re!(r"^(?:(.+?) (?:history|price history|trend|this week)|(?:history|price history|trend)(?: of)? (.+))$").captures(q)?;
    let i = named(cx, m.get(1).or(m.get(2))?.as_str())?;
    let now = Row::new("Today").tip(Tip { variant: (!i.variant.is_empty()).then(|| i.variant.to_string()), ..Tip::of(&*i.name) }).chaos(i.chaos);
    let past = [("Yesterday", i.d1), ("A week ago", i.d7)].into_iter().filter_map(|(label, then)| Some(Row::new(label).chaos(then?).note(moved(i.chaos, then).unwrap_or_default())));
    Some(Card::new(format!("history:{}:{}", i.name, i.variant), "Answer", format!("{}, this week", i.name), moved(i.chaos, i.d7).map_or("no week yet".into(), |m| format!("week: {m}")), "fas fa-chart-line").tip(Tip::of(&*i.name))
        .section(Section::rows(std::iter::once(now).chain(past).collect()))
        .sections(i.d7.is_none().then(|| Section::line("poe.ninja has no week of prices for it yet."))))
}

#[derive(Default)]
struct Fact { base: Option<String>, level: Option<f64>, lines: Vec<String> }
/// Every unique's base, level and lines, by name; and the names in small letters, in the file's order.
struct Facts { of: HashMap<String, Fact>, names: Vec<(String, String)> }
fn facts(w: &World) -> Facts {
    let all: Vec<(String, Fact)> = if w.poe2 {
        #[derive(Default, serde::Deserialize)]
        struct File { uniques: Ordered<Poe2Unique> }
        let skills = super::poe2::skills(w);
        w.json::<File>("poe2/uniques.json").uniques.0.into_iter().filter(|u| !u.1.removed).map(|(n, mut u)| { skills.give(&n, &mut u); (n, u) }).map(|(n, u)| (n, Fact { base: u.base, level: u.level, lines: shown(&u.implicit).chain(shown(&u.explicit)).collect() })).collect()
    } else {
        w.json::<Ordered<UniqueTip>>("tips/uniques.json").0.into_iter().map(|(n, mut u)| {
            // The first version that lists any (Mageblood's "5 Flasks" lists none).
            let at = u.v.iter().position(|v| !v.i.is_empty() || !v.e.is_empty()).unwrap_or(0);
            let v = if at < u.v.len() { u.v.swap_remove(at) } else { Default::default() };
            (n, Fact { base: Some(u.b).filter(|b| !b.is_empty()), level: v.l, lines: v.i.iter().chain(&v.e).flat_map(|l| l.split('\n')).map(String::from).collect() })
        }).collect()
    };
    Facts { names: all.iter().map(|f| (f.0.to_lowercase(), f.0.clone())).collect(), of: all.into_iter().collect() }
}
/// PoE 2's lines as they're read: the wiki marks what the game keeps off the item's text.
pub fn shown(lines: &[String]) -> impl Iterator<Item = String> + '_ {
    lines.iter().filter(|l| !re!(r"^Has a Level Requirement of [0-9]+\s*\(Hidden\)$").is_match(l)).map(|l| l.strip_suffix("(Hidden)").map_or(l.clone(), |l| l.trim_end().into()))
}

pub fn compare(w: &World, typed: &str, ask: &Ask) -> Vec<Card> { versus(w, &plain(typed), &ask.cx).into_iter().collect() }
fn versus(w: &World, q: &str, cx: &Cx) -> Option<Card> {
    let m = re!(r"^(.+?) (?:vs\.?|versus) (.+)$").captures(q)?;
    let all = w.kept(facts);
    let resolve = |typed: &str| named(cx, typed).map(|i| i.name.to_string()).or_else(|| {
        if typed.encode_utf16().count() < 3 { return None }
        let mut starts = all.names.iter().filter(|n| n.0.starts_with(typed));
        all.names.iter().find(|n| n.0 == typed).or_else(|| starts.next().filter(|_| starts.next().is_none())).map(|n| n.1.clone())
    });
    let (a, b) = (resolve(&m[1])?, resolve(&m[2])?);
    if a == b { return None }
    // A unique priced by version (Mageblood's flasks) is the range its row shows.
    let row = |name: &str| {
        let mut prices: Vec<&Item> = cx.prices.rows(name).filter(|i| i.chaos > 0. && i.held.is_none()).collect();
        if prices.iter().any(|i| !is_runic_base(&i.variant)) { prices.retain(|i| !is_runic_base(&i.variant)) }
        let low = prices.iter().map(|i| i.chaos).min_by(f64::total_cmp).or_else(|| cx.price(name));
        let high = prices.iter().map(|i| i.chaos).max_by(f64::total_cmp).filter(|h| low.is_some_and(|l| *h > l));
        let fact = all.of.get(name);
        let note: Vec<String> = fact.into_iter().flat_map(|f| f.base.clone().into_iter().chain(f.level.filter(|l| *l != 0.).map(|l| format!("level {}", num(l))))).collect();
        Row { high, note: (!note.is_empty()).then(|| note.join(" · ")), ..Row::new(name).item(name).chaos(low) }
    };
    let none = Fact::default();
    let (left, right) = (&all.of.get(&a).unwrap_or(&none).lines, &all.of.get(&b).unwrap_or(&none).lines);
    // Lines worded alike stand side by side, whatever their numbers.
    let wording = |l: &str| re!(r"\+?\(-?[0-9.]+--?[0-9.]+\)|[+-]?[0-9]+(?:\.[0-9]+)?").replace_all(&l.to_lowercase(), "#").into_owned();
    let mut rest: Vec<&String> = right.iter().collect();
    let (mut lines, mut only) = (vec![], vec![]);
    for l in left {
        match rest.iter().position(|r| wording(r) == wording(l)) { Some(i) => lines.push((&**l, &**rest.remove(i))), None => only.push((&**l, "")) }
    }
    let alike = lines.len();
    lines.extend(only.into_iter().chain(rest.into_iter().map(|l| ("", &**l))));
    let cell = |l: &str| Cell::from(if l.is_empty() { "—" } else { l });
    let prices = vec![row(&a), row(&b)];
    let sub = if prices.iter().all(|r| r.chaos.is_some()) { "both priced" } else { "price where poe.ninja has one" };
    let rows = std::iter::once(TableRow::new(vec![Cell::item(&a), Cell::item(&b)])).chain(lines.iter().map(|(l, r)| TableRow::new(vec![cell(l), cell(r)]))).collect();
    Some(Card::new(format!("compare:{a}:{b}"), "Answer", format!("{a} vs {b}"), sub, "fas fa-scale-balanced")
        .section(Section::rows(prices).label("Price"))
        .sections((!lines.is_empty()).then(|| Section::table(Table::new(&["", ""], rows)).label(if alike > 0 { format!("Mods · {alike} alike, lined up") } else { "Mods".into() }))))
}
