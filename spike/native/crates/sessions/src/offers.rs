//! What Sessions answers in the Ctrl + Space search: this session or the last
//! one, your last maps, and in PoE 2 what a session earned and your last death.
//! As today's cards say it (search/lookups/session-story.ts,
//! search/poe2/session-profit.ts, death-recap/poe2/search.ts).
use crate::deaths::{Death, Run, ordinal, short_time};
use crate::feature::{KIND, Sessions, State};
use crate::maps::{self, Item, MapRun};
use crate::night::{Night, out_of_maps};
use crate::rates::{MIN_NIGHT, per_hour};
use crate::sales;
use crate::ui::ART;
use crate::ui::words::{Money, clock, date, deaths, duration, many, maps as maps_word, night_title, signed, time};
use std::sync::Arc;
use woke_base::text::trim;
use woke_core::data::Namespace;
use woke_feature::Handle;
use woke_net::js;
use woke_price::maps::check::fill_roll;
use woke_search_rows::text::plain;
use woke_search_rows::{Action, Card, Cx, Offers, Row, Section};

/// So many of your last maps, and deaths before the last.
const MAPS: usize = 8;
const EARLIER: usize = 4;

/// All of them, for the app's list.
pub fn all(of: Handle<Sessions>) -> Vec<Arc<dyn Offers>> { vec![Arc::new(Story(of.clone())), Arc::new(Earned(of.clone())), Arc::new(LastDeath(of))] }

/// Nothing while it's off, or still at the other game.
fn now(of: &Handle<Sessions>, cx: &Cx) -> Option<Arc<State>> { of.state().filter(|s| s.poe2 == cx.poe2 && (cx.on)(KIND)) }
fn open(label: &str, id: impl Into<String>) -> Action { Action::open(label, KIND, id) }
/// The session going on, else the last one; true: it goes on.
fn session(s: &State) -> Option<(&Night, bool)> { s.live.as_deref().map(|n| (n, true)).or_else(|| s.nights.first().map(|n| (n, false))) }
/// One of `words` begins with what was typed, and enough of it was.
fn begins(typed: &str, words: &[&str], least: impl Fn(&str) -> usize) -> bool { words.iter().any(|w| w.starts_with(typed) && typed.len() >= least(w)) }

// ---- this session, and the last maps ----

struct Story(Handle<Sessions>);
impl Offers for Story {
    fn id(&self) -> &'static str { "session-story" }
    fn order(&self, poe2: bool) -> i32 { if poe2 { 25 } else { 330 } }
    fn look_up(&self, typed: &str, cx: &Cx) -> Vec<Card> {
        let q = plain(typed);
        // In full up to the first word: "ton" stays an item search.
        let story = begins(&q, &["this session", "tonight", "last night", "sessions", "session story", "session summary", "night"], |w| w.split(' ').next().map_or(5, str::len).min(5));
        let last = begins(&q, &["maps", "last maps", "map history", "map times"], |_| 4);
        if !story && !last { return vec![] }
        let Some(s) = now(&self.0, cx) else { return vec![] };
        story.then(|| told(&s, cx)).flatten().into_iter().chain(last.then(|| last_maps(&s, cx)).flatten()).collect()
    }
}
fn told(s: &State, cx: &Cx) -> Option<Card> {
    let (n, live) = session(s)?;
    let count = n.maps.len();
    let chaos = |c: f64| Money(cx.rates).night(c, n.divine);
    let profit = n.profit_chaos.map(|c| signed(c, chaos));
    let played = duration(n.played_ms() as f64);
    let line = |label: &str, value: String| Row::new(label).value(value);
    let mut rows = vec![line("Played", played.clone()), line("Maps", count.to_string())];
    rows.extend(profit.iter().map(|p| line("Profit", p.clone())));
    rows.extend(n.best.as_ref().map(|b| line("Best drop", format!("{} · {}", b.name, chaos(b.chaos))).item(b.item())));
    if count > 0 { rows.push(line("Average map", clock(n.map_ms as f64 / count as f64))) }
    rows.extend(per_hour(count as f64, n.rate_ms(s.desk.time) as f64, MIN_NIGHT).filter(|h| *h > 0.).map(|h| line("Maps per hour", js::to_fixed(h, 1))));
    let ups = n.level_ups.as_deref().unwrap_or_default();
    rows.extend(ups.iter().map(|l| line(if ups.len() > 1 { &l.char } else { "Level" }, format!("{} \u{2192} {}", l.from, l.to))));
    rows.push(line("Deaths", n.deaths_at.len().to_string()));
    rows.extend(out_of_maps(n).into_iter().map(|(label, ms)| line(label, duration(ms as f64))));
    let minute = |ms: Option<i64>| ms.filter(|m| *m >= 60_000).map(|m| m as f64);
    rows.extend(minute(n.afk_ms).map(|ms| line("AFK", duration(ms))));
    rows.extend(minute(n.longest_break_ms).map(|ms| line("Longest break", clock(ms))));
    let sub = format!("{played} · {}{}", maps_word(count), profit.map_or(String::new(), |p| format!(" · {p}")));
    Some(Card::new("answer:session-story", "Answer", night_title(n, live), sub, if s.poe2 { "fas fa-moon" } else { ART }).section(Section::rows(rows)).action(open("Open Sessions", "history")))
}
fn last_maps(s: &State, cx: &Cx) -> Option<Card> {
    let rules = &s.desk.rules;
    // Vaults saved before they were skipped don't count.
    let all: Vec<&MapRun> = s.maps.iter().filter(|m| !rules.is_skipped(&m.name)).collect();
    if all.is_empty() { return None }
    let known = |ns: Namespace, n: &str| cx.data.items_by_ref(ns, n).is_some_and(|l| !l.is_empty());
    let rows = all.iter().take(MAPS).map(|m| {
        let mut value = vec![clock(m.map_ms as f64)];
        if m.deaths > 0 { value.push(deaths(m.deaths)) }
        if !m.npcs.is_empty() { value.push(m.npcs.join(", ")) }
        let row = Row::new(format!("{} {}", m.name, rules.tier_text(m.area_level.max(0) as u32, &m.name))).value(value.join(" · ")).action(open("Show", format!("map:{}", m.entered_at)));
        match maps::item_of(rules, m, |n| known(Namespace::Area, n), |n| known(Namespace::Unique, n)) { Item::Named(n) => row.item(n), Item::None => row }
    }).collect();
    let usual = maps::usual(rules, all.iter().copied()).map_or(String::new(), |ms| format!(": average {}", clock(ms)));
    Some(Card::new("answer:map-history", "Answer", format!("Last maps{usual}"), format!("Your last {}", maps_word(all.len())), "fas fa-map").section(Section::rows(rows)).action(open("Open Map history", "history")))
}

// ---- PoE 2: what it earned ----

struct Earned(Handle<Sessions>);
impl Offers for Earned {
    fn id(&self) -> &'static str { "session-profit" }
    fn order(&self, _: bool) -> i32 { 26 }
    fn look_up(&self, typed: &str, cx: &Cx) -> Vec<Card> {
        // "pro" stays an item search.
        if !cx.poe2 || !begins(&plain(typed), &["profit", "per hour", "per map", "profit per hour", "profit per map", "session analytics", "income"], |_| 4) { return vec![] }
        now(&self.0, cx).and_then(|s| earned(&s, cx)).into_iter().collect()
    }
}
fn earned(s: &State, cx: &Cx) -> Option<Card> {
    let (n, live) = session(s)?;
    let count = n.maps.len();
    // The last one's window ends by itself: with a session going on it isn't asked about.
    let sold = s.desk.sold.as_ref().and_then(|all| sales::profit(all, sales::window(n, None, live)));
    let mut rows = vec![];
    let mut sub = "Nothing sold yet".to_string();
    if let Some(p) = &sold {
        let hour = per_hour(p.chaos, n.rate_ms(s.desk.time) as f64, MIN_NIGHT);
        let map = (count > 0).then(|| p.chaos / count as f64);
        let money = |c| cx.rates.price(c);
        rows.push(Row::new("Sold").chaos(p.chaos).note(many(p.sales, "sale", "sales")));
        rows.push(match hour { Some(h) => Row::new("Per hour").chaos(h), None => Row::new("Per hour").value("under 15 min played").dim() });
        rows.push(match map { Some(m) => Row::new("Per map").chaos(m), None => Row::new("Per map").value("no maps yet").dim() });
        if p.unpriced > 0 { rows.push(Row::new("Without a price").value(format!("{} left out", p.unpriced)).dim()) }
        sub = format!("{} sold{}{}", money(p.chaos), hour.map_or(String::new(), |h| format!(" · {}/h", money(h))), map.map_or(String::new(), |m| format!(" · {} per map", money(m))));
    } else { rows.push(Row::new("Sold").value("nothing yet").dim()) }
    rows.extend([Row::new("Played").value(duration(n.played_ms() as f64)), Row::new("Maps").value(count.to_string())]);
    Some(Card::new("answer:session-profit", "Answer", if live { "This session: profit" } else { "Last session: profit" }, sub, "fas fa-chart-bar").section(Section::rows(rows))
        .section(Section::line("From your sales on the trade site: PoE 2 has no stash reads, so what you sold stands in for your loot.")).action(open("Open Sessions", "history")))
}

// ---- PoE 2: your last death ----

struct LastDeath(Handle<Sessions>);
impl Offers for LastDeath {
    fn id(&self) -> &'static str { "death-recap" }
    fn order(&self, _: bool) -> i32 { 55 }
    fn look_up(&self, typed: &str, cx: &Cx) -> Vec<Card> {
        const WORDS: [&str; 8] = ["death", "deaths", "died", "die", "dying", "death recap", "where did i die", "where i die"];
        if !cx.poe2 || !WORDS.contains(&&*trim(typed).to_lowercase()) { return vec![] }
        now(&self.0, cx).and_then(|s| last_death(&s, cx)).into_iter().collect()
    }
}
/// "today 09:05", "Sun 22 Nov, 09:05".
fn when(at: i64, now: i64) -> String { if woke_clock::day_key(at) == woke_clock::day_key(now) { format!("today {}", time(at)) } else { format!("{}, {}", date(at), time(at)) } }
fn mods(run: &Run) -> Vec<Row> { run.mods.iter().map(|m| Row::new(fill_roll(&m.matcher, m.roll))).chain(run.unknown.iter().map(|t| Row::new(t).dim())).collect() }
fn last_death(s: &State, cx: &Cx) -> Option<Card> {
    let (last, before) = s.deaths.deaths.split_first()?;
    let run = last.run_key.as_deref().and_then(|k| s.deaths.run(k));
    let mut rows = vec![
        Row::new("Death").value(format!("{} in this {}", ordinal(last.nth), if last.run_key.is_some() { "map" } else { "area" })),
        Row::new(if last.returned { "After coming back" } else { "After entering" }).value(short_time(last.since_enter_ms)),
        Row::new("Character").value(&last.character),
    ];
    rows.extend(run.and_then(|r| r.tier).filter(|t| *t != 0).map(|t| Row::new("Waystone").value(format!("Tier {t}"))));
    rows.extend(last.voice.as_ref().map(|v| Row::new("Last voice").value(format!("{}, {} before", v.name, short_time(v.ms_before)))));
    let of_map = last.run_key.as_ref().map(|_| match run.map(|r| (r, mods(r))).filter(|m| !m.1.is_empty()) {
        Some((r, rows)) => {
            let which = match r.candidates { Some(n) if n > 1 => format!("the last of {n} waystones of this tier"), _ => "the last waystone of this tier".into() };
            Section::rows(rows).label(format!("Waystone mods (likely: {which} you checked)"))
        }
        None => Section::line("Not known: price check a waystone before opening it to have its mods kept.").label("Waystone mods"),
    });
    let earlier: Vec<Row> = before.iter().take(EARLIER).map(|d: &Death| Row::new(&d.name).value(format!("{} death", ordinal(d.nth))).note(when(d.at, cx.now as i64))).collect();
    Some(Card::new("poe2-death-last", "Deaths", format!("Last death: {}", last.name), when(last.at, cx.now as i64), "fas fa-skull").title(&last.name)
        .section(Section::rows(rows)).sections(of_map).sections((!earlier.is_empty()).then(|| Section::rows(earlier).label("Earlier deaths"))).action(open("Open Sessions", "history")))
}
