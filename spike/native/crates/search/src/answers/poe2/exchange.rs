//! "flips", "exchange divine": what a currency trades at against each orb, and
//! which come back worth more. poe.ninja's pairs, read once a card asks for them.
use super::*;
use crate::text::{letters_of, plain, starts};
use crate::Reading;
use woke_net::js::{num, round};
use woke_net::prices::exchange::{Exchange, Flip, Orb, Pair, THIN, Traded, WORTH};
use woke_net::prices::units::format_amount;
use woke_search_rows::Tip;

pub const GROUP: &str = "Currency Exchange";
fn card(id: String, name: impl Into<String>, sub: impl Into<String>) -> Card { Card::new(id, GROUP, name, sub, "fas fa-right-left") }
/// "9 per ex" or "1.1 ex each", as the exchange's own window reads.
fn ratio(p: &Pair) -> String { if p.rate >= 1. { format!("{} {} each", format_amount(p.rate), p.orb.short()) } else { format!("{} per {}", format_amount(1. / p.rate), p.orb.short()) } }
fn gain(f: &Flip) -> String { format!("+{}%", num(round(f.gain * 100.))) }

pub fn look_up(_: &World, typed: &str, ask: &Ask) -> Vec<Card> {
    let q = plain(typed);
    if letters_of(&q) < 4 && q != "cx" { return vec![] }
    let all = matches!(&*q, "flip" | "flips" | "flipping" | "exchange" | "currency exchange" | "cx");
    let one = re!("^(?:exchange|flip|cx) (.{3,})$").captures(&q).or_else(|| re!("^(.{3,}) (?:exchange|flip)$").captures(&q)).and_then(|m| m.get(1)).map(|m| m.as_str());
    if !all && one.is_none() { return vec![] }
    let found = match &ask.exchange {
        Reading::Read(e) => e,
        wait => return vec![card("poe2:exchange:loading".into(), "Currency Exchange flips", if matches!(wait, Reading::Failed) { "poe.ninja didn't answer" } else { "Reading the exchange from poe.ninja…" })
            .section(Section::line("Reading each currency's pairs from poe.ninja. This takes a few seconds the first time."))],
    };
    match one.filter(|_| !all) { None => vec![flips(found, &ask.cx)], Some(name) => found.items.iter().filter(|i| starts(&i.name, name)).take(3).map(|i| pairs(found, i, &ask.cx)).collect() }
}
fn flips(all: &Exchange, cx: &Cx) -> Card {
    let mut list: Vec<(&str, Flip)> = all.items.iter().filter_map(|i| Some((&*i.name, all.flip(i)?))).collect();
    list.sort_by(|a, b| b.1.gain.total_cmp(&a.1.gain));
    let worth = list.iter().filter(|f| f.1.gain >= WORTH).count();
    let sub = if worth > 0 { format!("{worth} worth a look · {} best", gain(&list[0].1)) } else { "No pair gap worth flipping right now".into() };
    if worth > 0 { list.truncate(worth) }
    list.truncate(12);
    let mut c = card("poe2:exchange:flips".into(), "Currency Exchange flips", sub).section(Section::rows(list.iter().map(|(name, f)| bulk(*name, cx).note(gain(f))).collect()));
    if !list.is_empty() { c = c.section(Section::text(list.iter().map(|(name, f)| format!("{name}: buy at {}, sell at {} ({})", ratio(&f.buy), ratio(&f.sell), gain(f))).collect()).label("Route")) }
    c.section(Section::line(format!("From poe.ninja's read of the in-game exchange: pairs with {} div or more traded a day, the {} busiest currencies. These are average rates, not prices you can both buy and sell at, and the exchange's gold fee isn't counted.", num(THIN), all.items.len())))
        .action(Action::search("Type exchange and a currency for its pairs", "exchange "))
}
fn pairs(all: &Exchange, t: &Traded, cx: &Cx) -> Card {
    let flip = all.flip(t).filter(|f| f.gain >= WORTH);
    let divine = cx.price(Orb::Divine.name()).filter(|d| *d != 0.);
    // What it sells for through each, so they can be told apart.
    let rows: Vec<Row> = t.pairs.iter().map(|p| Row::new(p.orb.name()).item(p.orb.name()).bulk().note(format!("{}{}", ratio(p), if p.volume < THIN { " · thin" } else { "" })).chaos(divine.map(|d| p.rate * all.divines(p.orb) * d))).collect();
    let (sub, text) = match &flip {
        Some(f) => (format!("Flip {}: buy with {}, sell for {}", gain(f), f.buy.orb.short(), f.sell.orb.short()), format!("Buy at {}, sell at {}: {} before the gold fee.", ratio(&f.buy), ratio(&f.sell), gain(f))),
        None => (format!("{} pairs", rows.len()), "Its pairs agree: no flip worth the gold fee.".into()),
    };
    card(format!("poe2:exchange:{}", t.name), format!("{} on the exchange", t.name), sub).title(&t.name).tip(Tip::of(&t.name))
        .section(Section::rows(rows).label("Its price in each pair")).section(Section::rows(vec![Row { label: "poe.ninja".into(), ..bulk(&t.name, cx) }])).section(Section::line(text))
}
