//! What Market answers in the Ctrl + Space search, in PoE 2 as today: "market",
//! "movers" or "watchlist" shows what you watch and the day's biggest moves.
use crate::{KIND, alerts, browse};
use std::sync::Arc;
use woke_base::text::trim;
use woke_net::js;
use woke_net::prices::book::{Query, namespace_for_type};
use woke_net::prices::list::{Item, List};
use woke_net::prices::trust::thin_mark;
use woke_net::prices::units::format_amount;
use woke_search_rows::{Action, Card, Cx, Offers, Row, Section, Tip};

/// All of them, for the app's list.
pub fn all() -> Vec<Arc<dyn Offers>> { vec![Arc::new(MarketCard)] }

const WORDS: [&str; 3] = ["market", "movers", "watchlist"];
/// 3 letters of one of the words, or more.
pub fn asked(typed: &str) -> bool {
    let q = trim(typed).to_lowercase();
    q.len() >= 3 && WORDS.iter().any(|w| w.starts_with(&q))
}

/// In exalts, divines once worth one, whatever unit the player picked.
fn worth(chaos: f64, list: &List) -> String {
    let say = |n: f64, unit: &str| format!("{} {unit}", format_amount(n));
    let Some(exalt) = list.exalt else {
        return match list.divine { Some(d) if chaos >= d => say(chaos / d, "div"), _ => say(chaos, "c") };
    };
    let ex = chaos / exalt;
    match list.divine.map(|d| d / exalt) { Some(div) if js::number(&format_amount(ex)).abs() >= div => say(ex / div, "div"), _ => say(ex, "ex") }
}

const MOST: usize = 5;
/// Cheaper ones are left out, in exalts.
const LEAST: f64 = 5.;
const SMALLEST: f64 = 0.005;
/// The day's biggest moves in exalts, by poe.ninja's line.
/// Barely traded ones are left out, as in Movers (today's card goes by PoE 1's rule there).
fn moved(list: &List) -> Vec<(&Item, f64)> {
    let orb = |i: &Item| i.key() == ("Currency", "Exalted Orb", "");
    let ratio = match list.exalt {
        // The exalt has no price from yesterday: moves in exalts can't be told.
        Some(now) => { let Some(then) = list.items.iter().find(|i| orb(i)).and_then(|i| i.d1).filter(|t| *t > 0.) else { return vec![] }; then / now }
        None => 1.,
    };
    let least = list.exalt.map_or(0., |e| LEAST * e);
    let mut out: Vec<(&Item, f64)> = list.items.iter()
        .filter(|i| i.chaos >= least && thin_mark(i.gaps, i.vol, true).is_none() && !orb(i))
        .filter_map(|i| Some((i, i.chaos / i.d1.filter(|c| *c > 0.)? * ratio - 1.)))
        .filter(|(_, by)| by.abs() >= SMALLEST).collect();
    out.sort_by(|a, b| b.1.abs().total_cmp(&a.1.abs()));
    out.truncate(MOST);
    out
}

struct MarketCard;
impl Offers for MarketCard {
    fn id(&self) -> &'static str { "market" }
    fn order(&self, _: bool) -> i32 { 22 }
    fn look_up(&self, typed: &str, cx: &Cx) -> Vec<Card> {
        if !cx.poe2 || !asked(typed) { return vec![] }
        let Some(tool) = (cx.tool)(KIND) else { return vec![] };
        let list = &cx.prices.list;
        let row = |kind: &str, name: &str, variant: &str| Row::new(if variant.is_empty() { name.into() } else { format!("{name} {variant}") }).tip(Tip::of(name).kind(kind));
        let watched: Vec<Row> = alerts::watchlist(&tool, true).iter().map(|w| {
            let (kind, name, variant) = (&*w.kind, &*w.name, &*w.variant);
            let now = list.find((kind, name, variant)).map(|i| i.chaos)
                .or_else(|| cx.prices.book.find(&Query::new(namespace_for_type(kind), name, Some(variant).filter(|v| !v.is_empty()))).map(|f| f.row.chaos));
            row(kind, name, variant).value(match (now, list.divine) {
                (None, _) => "No price".into(),
                // Its price in itself is always 1.
                (Some(c), Some(d)) if name == "Exalted Orb" => format!("1 div / {}", js::num(js::round(d / c))),
                (Some(c), _) => worth(c, list),
            })
        }).collect();
        let sub = match watched.len() { 0 => "Every poe.ninja price, movers and a watchlist".into(), n => format!("{n} watched{}", if list.exalt.is_some() { " · prices in exalts" } else { "" }) };
        let card = Card::new("poe2-market", "Tools", "Market", sub, "fas fa-chart-line")
            .section(if watched.is_empty() { Section::line("Nothing watched yet. Star an item in Market, or Watch it from any item tooltip.") } else { Section::rows(watched) }.label("Watchlist"));
        let moved: Vec<Row> = moved(list).into_iter().map(|(i, by)| row(&i.kind, &i.name, &i.variant).note(browse::percent(by * 100.)).value(worth(i.chaos, list))).collect();
        let card = if moved.is_empty() { card } else { card.section(Section::rows(moved).label("Moved most today")) };
        let card = match (list.exalt, list.divine) { (Some(e), Some(d)) => card.section(Section::line(format!("Divine {} ex · poe.ninja", js::num(js::round(d / e))))), _ => card };
        vec![card.actions([Action::tool("Open Market", KIND)])]
    }
}
