//! What Net worth answers in the Ctrl + Space search: profit per hour, what to
//! sell, your runs, sales and listings (PoE 1), and your sales (PoE 2). Ported
//! from search/lookups/net-worth.ts, runs.ts, sales.ts and listed.ts.
use crate::feature::{Do, KIND, NetWorth, State};
use crate::ledger::{clock, month_day};
use crate::listed::{self, Cheapest, Listed};
use crate::rates::span;
use crate::runs::{self, small, unit_of, worth_without};
use crate::sale::{self, Range, Rates, Sale};
use crate::summary::Last;
use crate::ui::sold::text_of;
use crate::words::signed_by;
use serde::Deserialize;
use std::collections::HashSet;
use std::sync::Arc;
use woke_base::text::{trim, utf16};
use woke_feature::Handle;
use woke_net::js::{num, round, to_fixed};
use woke_net::prices::units::{Rates as Unit, format_amount};
use woke_net::table::tip::tip_item;
use woke_search_rows::text::{Typed, plain};
use woke_search_rows::{Action, Card, Cx, Offers, Row, Section, Tip};
use woke_sessions::rates::{MIN_RUN, RateTime, per_hour as an_hour};
use woke_sessions::saved::{each, soft};

/// What only the search shows, read as it opens.
#[derive(Clone, Default)]
pub struct Found { pub board: Option<Arc<Board>>, pub last: Option<Arc<Last>>, pub listed: Option<Arc<Listed>>, pub cheapest: Option<Arc<Cheapest>> }
/// The file `<league>-run-board`: `runs::board` as it's read back.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Board { pub league: String, #[serde(deserialize_with = "each")] pub rows: Vec<BoardRow> }
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct BoardRow {
    pub name: String,
    #[serde(deserialize_with = "soft")] pub maps: f64,
    #[serde(deserialize_with = "soft")] pub fights: f64,
    #[serde(deserialize_with = "soft")] pub per_map_chaos: Option<f64>,
    #[serde(deserialize_with = "soft")] pub per_hour: PerHour,
    #[serde(deserialize_with = "soft")] pub small: bool,
}
#[derive(Clone, Copy, Debug, Default, Deserialize)]
#[serde(default)]
pub struct PerHour { pub play: Option<f64>, pub hub: Option<f64>, pub all: Option<f64> }

/// All of them, for the app's list.
pub fn all(h: &Handle<NetWorth>) -> Vec<Arc<dyn Offers>> { Answer::ALL.into_iter().map(|a| Arc::new(Mine(h.clone(), a)) as Arc<dyn Offers>).collect() }

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Answer { PerHour, Selling, Runs, Sales, Listed }
impl Answer {
    pub const ALL: [Answer; 5] = [Answer::PerHour, Answer::Selling, Answer::Runs, Answer::Sales, Answer::Listed];
    pub fn id(self) -> &'static str { ["net-worth", "worth-selling", "runs", "sales", "listed"][self as usize] }
    pub fn say(self, s: &State, typed: &str, cx: &Cx) -> Vec<Card> {
        // Another league's, just after a change, isn't this one's.
        if s.poe2 != cx.poe2 || s.league.is_empty() || !cx.league.is_empty() && *s.league != *cx.league || s.poe2 && self != Answer::Sales { return vec![] }
        match self {
            Answer::PerHour => per_hour(s, typed, cx).into_iter().collect(),
            Answer::Selling => selling(s, typed, cx).into_iter().collect(),
            Answer::Runs => runs(s, typed, cx),
            Answer::Sales => sales(s, typed, cx),
            Answer::Listed => listed(s, typed, cx),
        }
    }
}
struct Mine(Handle<NetWorth>, Answer);
impl Offers for Mine {
    fn id(&self) -> &'static str { self.1.id() }
    fn order(&self, poe2: bool) -> i32 { if poe2 { 50 } else { [280, 290, 300, 310, 320][self.1 as usize] } }
    fn look_up(&self, typed: &str, cx: &Cx) -> Vec<Card> { self.0.state().map_or_else(Vec::new, |s| self.1.say(&s, typed, cx)) }
    // One reads for all.
    fn open(&self, _: &Cx) { if self.1 == Answer::PerHour { self.0.act(Do::Search) } }
}

fn starts(words: &[&str], q: &str) -> bool { words.iter().any(|w| w.starts_with(q)) }
/// Once at least the first word is there: "pro" stays an item's name.
fn asks(words: &[&str], q: &str) -> bool { words.iter().any(|w| w.starts_with(q) && q.len() >= w.find(' ').unwrap_or(w.len())) }
fn card(id: &str, name: String, sub: impl Into<String>, icon: &str) -> Card { Card::new(id, "Answer", name, sub, icon).action(open()) }
fn open() -> Action { Action::tool("Open Net worth", KIND) }
/// Prices as text, by the divine they were counted at.
fn unit(cx: &Cx, divine: Option<f64>) -> Unit { Unit { divine: divine.filter(|d| *d != 0.).or(cx.rates.divine), ..cx.rates } }

// ---- per hour ----

fn per_hour(s: &State, typed: &str, cx: &Cx) -> Option<Card> {
    let q = plain(typed);
    if !matches!(q.as_str(), "c/h" | "d/h" | "div/h") && !asks(&["per hour", "profit", "profit per hour", "net worth", "income", "currency per hour", "divines per hour"], &q) { return None }
    let g = s.glance.as_ref()?;
    let r = g.rates.as_ref()?;
    let u = unit(cx, g.divine);
    let amount = |c: f64| format!("{}{}/h", if c > 0. { "+" } else if c < 0. { "−" } else { "" }, u.price(c.abs()));
    let rows = [("Last hour", &r.one), ("Last 2 hours", &r.two), ("Last 3 hours", &r.three), ("Today", &r.today)].map(|(label, h)| {
        let Some(c) = h.per_hour else { return Row::new(label).value(if h.hub_only { "no maps, hideout only" } else { "under 10 min played" }).dim() };
        // What the read counted: the setting may be another one by now.
        let mut parts = vec![amount(c), format!("{} {}", span(h.play_ms), if r.with_off { "counted" } else { "played" })];
        if r.from_log && !r.with_hub && h.hub_ms >= 60_000. { parts.push(format!("{} hideout left out", span(h.hub_ms))) }
        if r.from_log && !r.with_off && h.off_ms >= 60_000. { parts.push(format!("{} AFK or closed left out", span(h.off_ms))) }
        Row::new(label).value(parts.join(" · "))
    });
    let name = match (r.one.per_hour, r.today.per_hour) {
        (Some(c), _) => format!("Profit per hour, last hour: {}", amount(c)),
        (_, Some(c)) => format!("Profit per hour, today: {}", amount(c)),
        _ => "Profit per hour: not enough play yet".into(),
    };
    let ms = round((cx.now - g.at as f64) / 60_000.).max(0.) * 60_000.;
    let read = if ms < 60_000. { "From the stash read just now.".into() } else { format!("From the stash read {} ago.", span(ms)) };
    let left = if r.from_log { "Hideout, town, closed and AFK time left out." } else { "Client.txt wasn't found: hideout time isn't left out." };
    Some(card("answer:net-worth-per-hour", name, "Net worth, per hour of play", "fas fa-coins").section(Section::rows(rows.into())).section(Section::text(vec![
        format!("{read} {left}"),
        "Purchases count 0, not as a loss: a refresh where 10 div or more, mostly currency, left the stash. Mark or dismiss one in Net worth's change list or by clicking a chart point.".into(),
    ])))
}

// ---- worth selling ----

fn selling(s: &State, typed: &str, cx: &Cx) -> Option<Card> {
    let q = plain(typed);
    if utf16(&q) < 4 || !asks(&["worth selling", "selling", "sell", "liquidate", "falling", "dump", "what to sell"], &q) { return None }
    let g = s.glance.as_ref()?;
    let list = g.selling.as_ref()?;
    let percent = |c: f64| signed_by(round(c * 100.), |x| format!("{}%", num(x)));
    let rows: Vec<Row> = list.iter().map(|x| {
        let many = if x.count > 1. { format!("{} × ", format_amount(x.count)) } else { String::new() };
        Row::new(format!("{many}{}", x.name)).item(x.tip.as_ref().unwrap_or(&x.name)).note(format!("{} · 7d {}", percent(x.d1), percent(x.d7))).chaos(x.chaos)
    }).collect();
    let rule = "Down 5% today and 15% over 7 days (or 20% today), 1 div or more held. Thin markets and your own prices left out.";
    let c = |name| card("answer:net-worth-selling", name, "Net worth, from the last stash read", "fas fa-arrow-trend-down");
    if rows.is_empty() { return Some(c("Worth selling: nothing you hold much of is falling".into()).section(Section::line(rule))) }
    let lost = unit(cx, g.divine).price(list.iter().map(|x| x.lost_chaos).sum());
    Some(c(format!("Worth selling: {} {} falling", rows.len(), if rows.len() == 1 { "item" } else { "items" })).section(Section::rows(rows)).section(Section::line(format!("Worth {lost} more a week ago. {rule}"))))
}

// ---- runs ----

/// "+1.4 div", "−30 c/h".
fn amount(chaos: f64, divine: Option<f64>, of: &str) -> String {
    let sign = if chaos > 0. { "+" } else if chaos < 0. { "−" } else { "" };
    match divine.filter(|d| *d != 0. && chaos.abs() >= *d) { Some(d) => format!("{sign}{} div{of}", to_fixed(chaos.abs() / d, 1)), None => format!("{sign}{} c{of}", num(round(chaos.abs()))) }
}
/// A length has no sign.
fn cost(chaos: f64, divine: Option<f64>) -> String { amount(chaos, divine, "").trim_start_matches(['+', '−']).into() }
fn many(n: f64, unit: &str) -> String { format!("{} {unit}{}", num(n), if n == 1. { "" } else { "s" }) }
fn runs(s: &State, typed: &str, cx: &Cx) -> Vec<Card> {
    let q = plain(typed);
    if utf16(&q) < 3 { return vec![] }
    // By its name too, alone or after a word.
    let named = |name: &str, word: &str| { let n = name.to_lowercase(); n.starts_with(&q) || q.strip_prefix(word).is_some_and(|r| n.starts_with(r)) };
    let run = s.run.as_ref();
    let divine = run.and_then(|r| r.divine).or(cx.rates.divine);
    let live = run.filter(|r| starts(&["run", "strategy", "strategy run", "farm run", "boss run", "cost per map", "profit per map"], &q) || named(&r.name, "run "));
    let last = s.found.last.as_ref().filter(|l| starts(&["last run", "run summary", "last run summary", "how did my run go", "run tips"], &q) || named(&l.name, "last "));
    // While one goes, the last one waits for a word that asks for it.
    let last = last.filter(|_| live.is_none() || ["last", "summary", "tips"].iter().any(|w| q.contains(w)));
    let board = s.found.board.as_ref().filter(|_| starts(&["runs", "past runs", "compare runs", "best strategy", "strategies", "compare strategies", "strategy runs"], &q));
    [live.map(|r| going(r, s.time, divine, cx.now)), last.map(|l| over(l, divine)), board.and_then(|b| compared(b, s.time, divine))].into_iter().flatten().collect()
}
fn going(r: &runs::Glance, time: RateTime, divine: Option<f64>, now: f64) -> Card {
    let (n, unit) = (r.maps + r.fights, unit_of(r.maps, r.fights));
    let to = r.time_to.unwrap_or(r.at);
    let ms = runs::rated_ms(r.time, (to - r.start_at) as f64, time, r.craft);
    let hour = an_hour(r.profit_chaos, ms, MIN_RUN);
    let mut rows = vec![Row::new("Profit").value(amount(r.profit_chaos, divine, ""))];
    if r.faustus_chaos != 0. {
        rows.push(Row::new("Outside the stash").value(amount(r.faustus_chaos, divine, "")));
        rows.push(Row::new("Total").value(amount(r.profit_chaos + r.faustus_chaos, divine, "")));
    }
    // Crafting has no maps to go by.
    if r.craft { rows.push(Row::new("Kind").value("Crafting")) } else {
        rows.push(Row::new("Maps").value(num(r.maps)));
        if r.fights != 0. { rows.push(Row::new("Boss fights").value(num(r.fights))) }
        rows.push(if n > 0. { Row::new(format!("Per {unit}")).value(amount(r.profit_chaos / n, divine, "")) } else { Row::new(format!("Per {unit}")).value("—").dim() });
    }
    rows.push(hour.map_or_else(|| Row::new("Per hour").value("under 10 min").dim(), |h| Row::new("Per hour").value(amount(h, divine, "/h"))));
    let mut text = vec![];
    if !r.craft {
        let label = format!("Cost per {unit}");
        rows.push(r.cost_per_map_chaos.map_or_else(|| Row::new(&label).value("—").dim(), |c| Row::new(&label).value(cost(c, divine))));
        if let Some(t) = r.top.as_ref().filter(|t| n > 0. && worth_without(Some(t), r.profit_chaos)) { rows.push(Row::new(format!("Per {unit} without {}", t.name)).value(amount((r.profit_chaos - t.chaos) / n, divine, ""))) }
        if let Some(s) = small(n, r.profit_chaos, r.top.as_ref()) {
            text.push(if s.few { format!("Small sample: only {} so far, so per {unit} can swing a lot.", num(n)) } else { format!("Small sample: one drop ({}) is over half the profit.", r.top.as_ref().map_or("", |t| &t.name)) });
        }
    }
    rows.push(Row::new("Running").value(span(now - r.start_at as f64)));
    text.push("From the last stash read. Open Net worth › Runs to stop it or add costs.".into());
    card("answer:strategy-run", format!("Run {}: {}", r.name, amount(r.profit_chaos, divine, "")), "Net worth, strategy run", "fas fa-flag").section(Section::rows(rows)).section(Section::text(text))
}
fn over(l: &Last, divine: Option<f64>) -> Card {
    let fights = l.fights.unwrap_or(0.);
    let (n, unit) = (l.maps + fights, unit_of(l.maps, fights));
    let profit = amount(l.profit_chaos, divine, "");
    let mut rows = vec![Row::new("Profit").value(&profit), Row::new("Maps").value(num(l.maps))];
    if fights != 0. { rows.push(Row::new("Boss fights").value(num(fights))) }
    let per = Row::new(format!("Per {unit}"));
    rows.push(match l.per_map_chaos { Some(c) => per.value(amount(c, divine, "")), None => per.value("—").dim() });
    if let Some(c) = l.usual_per_map_chaos { rows.push(Row::new(format!("Your usual per {unit}")).value(amount(c, divine, ""))) }
    if let Some(b) = &l.best { rows.push(Row::new("Best drop").value(format!("{}, {}", b.name, amount(b.chaos, divine, "").trim_start_matches('+')))) }
    rows.push(Row::new("Took").value(span((l.stopped_at - l.start_at) as f64)));
    let tips = if l.tips.is_empty() { vec!["Nothing stood out in this run.".to_string()] } else { l.tips.iter().map(|t| format!("{}. {}", t.lead, t.text)).collect() };
    let of = if n != 0. { format!(" over {}", many(n, unit)) } else { String::new() };
    card("answer:strategy-run-last", format!("Last run {}: {profit}{of}", l.name), "Net worth, run summary", "fas fa-flag-checkered").section(Section::rows(rows)).section(Section::text(tips))
}
/// The best per map first, small samples last: theirs is a guess.
fn compared(b: &Board, time: RateTime, divine: Option<f64>) -> Option<Card> {
    let mut rows: Vec<(&BoardRow, f64)> = b.rows.iter().filter_map(|r| Some((r, r.per_map_chaos?))).collect();
    rows.sort_by(|a, b| a.0.small.cmp(&b.0.small).then(b.1.total_cmp(&a.1)));
    rows.truncate(6);
    let (best, per) = *rows.first()?;
    let lines = rows.iter().map(|(r, per)| {
        let unit = unit_of(r.maps, r.fights);
        let hour = match time { RateTime::Play => r.per_hour.play, RateTime::Hub => r.per_hour.hub, RateTime::All => r.per_hour.all };
        let bits = [Some(format!("{} a {unit}", amount(*per, divine, ""))), hour.map(|h| amount(h, divine, "/h")), Some(many(r.maps + r.fights, unit)), r.small.then(|| "small sample".into())];
        Row { dim: r.small, ..Row::new(&r.name).value(bits.into_iter().flatten().collect::<Vec<_>>().join(" · ")) }
    });
    let name = format!("Best strategy so far: {}, {} a {}", best.name, amount(per, divine, ""), unit_of(best.maps, best.fights));
    Some(card("answer:strategy-runs-compare", name, "Net worth, past runs by strategy", "fas fa-flag").section(Section::rows(lines.collect()))
        .section(Section::line("Runs with the same name added up. Open Net worth › Runs to sort by per hour, cost or without the top drop.")))
}

// ---- sales and listings ----

/// Its own mods, where it came with them. Else by name: a rare's own name finds nothing, so its base; a unique's base isn't what poe.ninja calls it.
fn tip(s: &Sale) -> Tip {
    if let Some(item) = s.tip.as_ref().filter(|t| tip_item(t).is_some()) { return Tip::of(s.title()).whole(item.clone(), text_of(s)) }
    if s.frame <= 2 && !s.name.is_empty() { return Tip::of(&s.type_line) }
    let t = Tip::of(s.title());
    if s.name.is_empty() || matches!(s.frame, 3 | 9 | 10) { t } else { t.kind(&s.type_line) }
}
fn when(at: i64, now: i64) -> String { if woke_clock::day_start(at) == woke_clock::day_start(now) { format!("today {}", clock(at)) } else { format!("{} {}", month_day(at), clock(at)) } }
fn matches(s: &Sale, typed: &Typed) -> bool { typed.on(&format!("{} {}", s.name, s.type_line)).is_some() }
fn icon(s: &Sale, or: &str) -> String { if s.icon.is_empty() { or.into() } else { s.icon.clone() } }
const MOST: usize = 8;
fn sales(s: &State, typed: &str, cx: &Cx) -> Vec<Card> {
    let (q, all, now) = (plain(typed), &s.sales.list, cx.now as i64);
    if all.is_empty() { return vec![] }
    let mut cards = vec![];
    let row = |x: &Sale| match s.rates.chaos(&x.price) {
        Some(c) => Row::new(format!("{} · {}", x.label(), when(x.at, now))).chaos(c).tip(tip(x)),
        None => Row::new(x.label()).value(format!("{} {} · {}", num(x.price.amount), sale::unit(&x.price.currency, s.poe2), when(x.at, now))).tip(tip(x)),
    };
    if utf16(&q) >= 4 && starts(&["sold", "sales", "my sales", "sold items", "trade history"], &q) {
        let out: HashSet<&str> = s.out.sale.iter().map(String::as_str).collect();
        let [today, week] = [Range::Today, Range::Week].map(|r| total(all.iter().filter(|x| r.keeps(x.at, now) && !out.contains(x.id.as_str())), &s.rates));
        cards.push(card("answer:sales", format!("Sold today: {} {}", today.1, if today.1 == 1 { "sale" } else { "sales" }), "Your sales on pathofexile.com", "fas fa-coins")
            .section(Section::rows(vec![Row::new(format!("Today · {}", today.1)).chaos(today.0), Row::new(format!("Last 7 days · {}", week.1)).chaos(week.0)]))
            .section(Section::rows(all.iter().take(6).map(row).collect()).label("Latest")));
    }
    if utf16(trim(typed)) >= 3 {
        let typed = Typed::new(typed);
        let found: Vec<&Sale> = all.iter().filter(|x| matches(x, &typed)).take(MOST).collect();
        if let Some(first) = found.first() {
            let n = if found.len() == MOST { format!("{MOST}+") } else { found.len().to_string() };
            let sub = format!("{n} matching {}, last {}", if found.len() == 1 { "sale" } else { "sales" }, when(first.at, now));
            cards.push(Card::new(format!("sales:{}", first.title()), "Your sales", format!("Sold {}", first.label()), sub, icon(first, "fas fa-coins")).tip(tip(first)).section(Section::rows(found.iter().map(|x| row(x)).collect())).action(open()));
        }
    }
    cards
}
/// At today's rates.
fn total<'a>(of: impl Iterator<Item = &'a Sale>, rates: &Rates) -> (f64, usize) { of.fold((0., 0), |t, s| (t.0 + rates.chaos(&s.price).unwrap_or(0.), t.1 + 1)) }

fn listed(s: &State, typed: &str, cx: &Cx) -> Vec<Card> {
    let (q, now) = (plain(typed), cx.now as i64);
    let whole = utf16(&q) >= 4 && starts(&["listed", "listings", "my listings", "pending", "pending sales", "unsold", "faustus listings"], &q);
    let named = utf16(trim(typed)) >= 3;
    let Some(doc) = s.found.listed.as_ref().filter(|d| (whole || named) && !d.listings.is_empty()) else { return vec![] };
    let days = s.set["staleDays"].as_f64().unwrap_or(listed::STALE_DAYS);
    let mut rows = listed::rows(doc, &s.sales.list, &s.rates, |_| None, now, days);
    if rows.is_empty() { return vec![] }
    listed::sort(&mut rows);
    let of = |r: &listed::Row| &doc.listings[r.at];
    let rank = |l: &Sale| {
        let Some(c) = &s.found.cheapest else { return String::new() };
        let asks = c.check(l).map(|c| format!(" · {} cheapest", c.words())).unwrap_or_default();
        c.target(l).map_or(asks.clone(), |t| format!("{asks} · set {}", price(&t.price)))
    };
    let row = |r: &listed::Row| {
        let l = of(r);
        let row = Row::new(format!("{} · {}{}", l.label(), listed::age(r.age), rank(l))).tip(tip(l));
        match r.chaos { Some(c) => row.chaos(c), None => row.value(format!("{} {}", num(l.price.amount), l.price.currency)) }
    };
    let mut cards = vec![];
    if whole {
        let out: HashSet<&str> = s.out.listed.iter().map(String::as_str).collect();
        let t = listed::Totals::of(rows.iter().filter(|r| !out.contains(of(r).id.as_str())));
        let mut oldest: Vec<&listed::Row> = rows.iter().collect();
        oldest.sort_by_key(|r| r.first);
        let mut sums = vec![Row::new(format!("Asking · {}", t.count)).chaos(t.asks)];
        if t.stale > 0 { sums.push(Row::new(format!("Stale · {}", t.stale)).chaos(t.stale_chaos)) }
        let old = if t.stale > 0 { format!("{} unsold for days", t.stale) } else { "Your listings not sold yet".into() };
        let sub = format!("{old} · {}", if s.set["countListed"] == false { "left out of your net worth" } else { "counted in your net worth" });
        cards.push(card("answer:listed", format!("Listed at Faustus: {} unsold", t.count), sub, "fas fa-store").section(Section::rows(sums)).section(Section::rows(oldest.into_iter().take(6).map(row).collect()).label("Longest unsold")));
    }
    if named {
        let typed = Typed::new(typed);
        let found: Vec<&listed::Row> = rows.iter().filter(|r| matches(of(r), &typed)).take(MOST).collect();
        if let Some(r) = found.first() {
            let l = of(r);
            let sub = format!("At Faustus {}, asking {} {}{}", listed::age(r.age), num(l.price.amount), l.price.currency, rank(l));
            cards.push(Card::new(format!("listed:{}", l.title()), "Your sales", format!("Listed {}", l.label()), sub, icon(l, "fas fa-store")).tip(tip(l)).section(Section::rows(found.into_iter().map(row).collect())).action(open()));
        }
    }
    cards
}
/// "5 div", "30c", "2 exalted".
fn price(p: &sale::Price) -> String { match p.currency.as_str() { "divine" => format!("{} div", num(p.amount)), "chaos" => format!("{}c", num(p.amount)), c => format!("{} {c}", num(p.amount)) } }
