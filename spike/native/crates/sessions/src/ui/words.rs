//! What the window and the card say, from the numbers alone.
use crate::deaths::{Death, Match, Run, short_time};
use crate::history::{Income, Pace, Tone};
use crate::maps::MapRun;
use crate::night::{Night, NightMap, Part};
use crate::totals::{Range, Unit};
use woke_net::js;
use woke_net::prices::units::{PriceUnit, Rates, Show};
use woke_play::areas::Rules;

pub const DASH: &str = "\u{2014}";
pub const NO_PRICE: &str = "No poe.ninja price yet";

// ---- times ----

/// "4:05", or "1:04:05" past an hour.
pub fn clock(ms: f64) -> String {
    let s = (ms.max(0.) / 1000.) as i64;
    if s >= 3600 { format!("{}:{:02}:{:02}", s / 3600, s % 3600 / 60, s % 60) } else { format!("{}:{:02}", s / 60, s % 60) }
}
/// "45m", "2h 05m".
pub fn duration(ms: f64) -> String {
    let m = js::round(ms.max(0.) / 60_000.) as i64;
    if m < 60 { format!("{m}m") } else { format!("{}h {:02}m", m / 60, m % 60) }
}
/// "09:05".
pub fn time(at: i64) -> String { let (h, m) = woke_clock::time_of_day(at); format!("{h:02}:{m:02}") }
/// "Sun 22 Nov".
pub fn date(at: i64) -> String {
    let (y, m, d) = woke_clock::local_date(at);
    let day = ["Thu", "Fri", "Sat", "Sun", "Mon", "Tue", "Wed"][woke_base::time::days_from_civil(y, m, d).rem_euclid(7) as usize];
    let month = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"][(m - 1).clamp(0, 11) as usize];
    format!("{day} {d} {month}")
}
pub fn moment(at: i64) -> String { format!("{} {}", date(at), time(at)) }
/// A day's heading: its name, and its date when that says more.
pub fn day(at: i64, now: i64) -> (String, String) {
    let today = woke_clock::day_start(now);
    // The day before today's midnight: one can have 23 or 25 hours.
    if at == today { ("Today".into(), date(at)) } else if at == woke_clock::day_start(today - 1) { ("Yesterday".into(), date(at)) } else { (date(at), String::new()) }
}

// ---- amounts ----

pub fn many(n: usize, one: &str, more: &str) -> String { format!("{n} {}", if n == 1 { one } else { more }) }
pub fn maps(n: usize) -> String { many(n, "map", "maps") }
pub fn deaths(n: i64) -> String { many(n.max(0) as usize, "death", "deaths") }

/// "+45 c", "−45 c", "0 c".
pub fn signed(v: f64, say: impl Fn(f64) -> String) -> String {
    if v == 0. { return say(0.) }
    format!("{}{}", if v > 0. { '+' } else { '\u{2212}' }, say(v.abs()))
}
/// How the window shows money: the player's unit, at the rate of the time it's from.
#[derive(Clone, Copy, Debug)]
pub struct Money(pub Rates);
impl Money {
    fn at(self, rate: Option<f64>) -> Rates { Rates { divine: rate.or(self.0.divine), ..self.0 } }
    /// On a session's card, whose own rate it is; one without any stays in the small unit.
    pub fn night(self, chaos: f64, divine: Option<f64>) -> String {
        let rates = Rates { divine: if self.0.pick == PriceUnit::Divine { divine.or(self.0.divine) } else { divine }, ..self.0 };
        rates.format(chaos, Show::Auto, false)
    }
    /// In a list: one unit all the way down.
    pub fn row(self, chaos: f64, rate: Option<f64>) -> String { self.at(rate).format(chaos, self.show(), false) }
    fn show(self) -> Show { if self.0.pick == PriceUnit::Divine { Show::Divine } else { Show::Chaos } }
    /// A sum that is in divines already.
    fn divines(self, n: f64) -> String { Rates { divine: Some(1.), ..self.0 }.format(n, Show::Divine, false) }
    /// A day's income: in divines each read counts at its own rate, as its line does.
    pub fn day(self, chaos: f64, rate: Option<f64>, div: Option<f64>) -> String {
        match div { Some(d) if self.0.pick == PriceUnit::Divine => signed(d, |n| self.divines(n)), _ => signed(chaos, |c| self.row(c, rate)) }
    }

    // Farming's old sessions: bare numbers under a head that names the unit.
    pub fn unit(self) -> Unit { if self.0.pick == PriceUnit::Divine { Unit::Divine(self.0.divine) } else { Unit::Small(self.0.small_exalt().unwrap_or(1.)) } }
    pub fn unit_word(self) -> &'static str { if self.0.pick == PriceUnit::Divine { "div" } else { self.0.small_suffix().trim() } }
    pub fn plain(self, v: Option<f64>) -> String {
        let Some(v) = v else { return DASH.into() };
        if self.0.pick != PriceUnit::Divine { return js::locale(js::round(v)) }
        js::to_fixed(v, if v.abs() >= 100. { 0 } else if v.abs() >= 10. { 1 } else { 2 })
    }
    pub fn plus(self, v: Option<f64>) -> String { format!("{}{}", if v.is_some_and(|v| v > 0.) { "+" } else { "" }, self.plain(v)) }
    /// No divine rate yet, and amounts are asked for in divines.
    pub fn waits(self) -> bool { self.0.pick == PriceUnit::Divine && self.0.divine.is_none() }
    /// What a price of the player's own is typed in, with its worth in chaos. An
    /// orb's own price isn't typed in itself.
    pub fn typed(self, item: &str) -> (&'static str, f64) {
        let some = |r: Option<f64>, orb: &str| r.filter(|r| *r > 0. && item != orb);
        if self.0.pick == PriceUnit::Divine && let Some(d) = some(self.0.divine, "Divine Orb") { return ("divines", d) }
        if self.0.pick != PriceUnit::Chaos && let Some(e) = some(self.0.exalt, "Exalted Orb") { return ("exalts", e) }
        ("chaos", 1.)
    }
}

// ---- a session ----

pub fn night_title(n: &Night, live: bool) -> String { if live { "This session".into() } else { format!("Session of {}", date(n.started_at)) } }
/// The card's tier: small letters in the middle of a line.
fn tier(rules: &Rules, m: &NightMap) -> String { rules.tier_text(m.level.max(0) as u32, &m.name).replacen("Level", "level", 1) }
pub fn part(rules: &Rules, n: &Night, p: &Part) -> String {
    let took = clock(p.ms as f64);
    if p.afk { return format!("AFK · {took}") }
    if p.skipped { return format!("Vault, counted as time out of maps · {took}") }
    let Some(m) = p.map.and_then(|i| n.maps.get(i)) else { return format!("Out of maps · {took}") };
    let died = if m.deaths > 0 { format!(" · {}", deaths(m.deaths)) } else { String::new() };
    format!("{} {} · {} in the map{died}", m.name, tier(rules, m), clock(m.map_ms as f64))
}

// ---- Map history ----

pub fn range(r: Range, sales: bool) -> &'static str {
    match r { Range::Week => "in the last 7 days", Range::League => "this league", Range::All if sales => "in all leagues, sales from this league", Range::All => "in all leagues" }
}
pub fn pace(p: &Pace) -> String {
    let usual = clock(p.usual_ms);
    if p.tone == Tone::Even { return format!("Usual {usual}, about the same") }
    format!("Usual {usual}, {} {}", clock(p.diff_ms.abs()), if p.diff_ms < 0. { "faster" } else { "slower" })
}
/// Under a map's name in its tooltip.
pub fn run(m: &MapRun, vault: bool, p: Option<&Pace>) -> String {
    let died = if m.deaths > 0 { format!(" · {}", deaths(m.deaths)) } else { String::new() };
    let mut out = vec![format!("Entered {} · {} {}{died}", time(m.entered_at), clock(m.map_ms as f64), if vault { "inside" } else { "in the map" })];
    out.extend(p.map(pace));
    if let Some(name) = m.char.as_deref().filter(|c| !c.is_empty()) {
        let class = m.class_name.as_deref().filter(|c| !c.is_empty()).map_or(String::new(), |c| format!(", {c}"));
        let level = m.char_level.map_or(String::new(), |l| if m.levels_gained > 0 { format!(", level {l} \u{2192} {}", l + m.levels_gained) } else { format!(", level {l}") });
        out.push(format!("{name}{class}{level}"));
    }
    if !m.npcs.is_empty() { out.push(format!("Met {}", m.npcs.join(", "))) }
    out.join("\n")
}
pub fn read(r: &Income, money: Money) -> String {
    let worth = signed(r.chaos, |c| money.row(c, r.rate));
    if let Some((sales, unpriced)) = r.sales {
        let when = r.since.map_or_else(|| format!(", the last at {}", time(r.at)), |s| format!(" between {} and {}", time(s), time(r.at)));
        let left = if unpriced > 0 { format!("\n{unpriced} without a price left out.") } else { String::new() };
        return format!("{} on the trade site{when}: {worth}.{left}\nPoE 2 has no stash reads, so what you sold stands in for your loot.", many(sales, "sale", "sales"))
    }
    if r.purchase { return format!("Stash read at {}. Marked as a purchase: what was spent is left out of profit.", time(r.at)) }
    format!("Stash read at {}: your stash's value changed by {worth}{}.", time(r.at), r.since.map_or(String::new(), |s| format!(" since the read at {}", time(s))))
}
/// The faint part of a read's line.
pub fn read_line(r: &Income, money: Money) -> String {
    let mut out = r.sales.map_or("Stash read".to_string(), |s| format!("{} sold", s.0));
    if r.maps > 0 { out += &format!(" · {}", maps(r.maps)) }
    if r.purchase { out += " · purchase"; if r.spent != 0. { out += &format!(" ({} spent)", money.row(r.spent, r.rate)) } }
    else if let Some(h) = r.per_hour { out += &format!(" · {}/h", money.row(h, r.rate)) }
    out
}
pub fn since_entering(d: &Death) -> String { format!("{} {}", short_time(d.since_enter_ms), if d.returned { "after coming back" } else { "after entering" }) }

// ---- a map's mods ----

/// How sure they are: the word, and what it says on hover.
pub fn sure(run: Option<&Run>) -> (String, String) {
    let Some(r) = run else { return ("Unknown".into(), String::new()) };
    let checked = checked(r).unwrap_or_default();
    match r.matched {
        Some(Match::Screen) => ("From screen".into(), "Read from the game's mod list while you were in this map".into()),
        Some(Match::Exact) => ("Exact".into(), checked),
        _ if r.by_tier => ("likely".into(), checked),
        Some(Match::Likely) => (match r.candidates { Some(n) if n > 1 => format!("Likely, 1 of {n}"), _ => "Likely".into() }, checked),
        None => ("Unknown".into(), String::new()),
    }
}
fn checked(r: &Run) -> Option<String> { r.checked_at.map(|c| format!("Checked {} before you entered", short_time(r.at - c))) }
/// Under them, when they are only likely.
pub fn likely(r: &Run, poe2: bool) -> Option<String> {
    if r.matched != Some(Match::Likely) { return None }
    let n = r.candidates.unwrap_or(1);
    let tier = r.tier.filter(|t| *t != 0).map_or(String::new(), |t| format!("T{t} "));
    Some(if r.by_tier && poe2 {
        let others = if n > 1 { format!(" You checked {n} that fit, so it may not be the one you opened.") } else { String::new() };
        format!("A waystone doesn't name its map, so these are the mods of the last {tier}waystone you checked before entering.{others}")
    } else if r.by_tier { format!("The map you copied had no area name, so these are the mods of the last {tier}map you checked before entering.") }
    else if n > 1 { format!("You checked {n} maps that fit. This is the last one checked before you entered, so it may not be the one you opened.") }
    else { format!("{}, so it may be another map of the same name.", checked(r).unwrap_or_else(|| "Checked a while before".into())) })
}
/// An error in a line: some name a whole path and more.
pub fn short(e: &str) -> String { if e.chars().count() > 150 { format!("{}\u{2026}", e.chars().take(149).collect::<String>()) } else { e.into() } }

#[cfg(test)]
mod tests {
    use super::*;
    fn poe1(pick: PriceUnit, divine: Option<f64>) -> Money { Money(Rates { divine, exalt: None, pick }) }
    #[test]
    fn times_as_they_are_read() {
        assert_eq!([clock(245_999.), clock(3_845_000.), clock(-5.)], ["4:05", "1:04:05", "0:00"]);
        assert_eq!([duration(29_999.), duration(45. * 60_000.), duration(125. * 60_000.)], ["0m", "45m", "2h 05m"]);
        let noon = woke_clock::local_ms(2026, 11, 22, 9, 5, 0);
        assert_eq!((moment(noon), time(noon)), ("Sun 22 Nov 09:05".into(), "09:05".into()));
        let days = |d| woke_clock::local_ms(2026, 11, d, 0, 0, 0);
        assert_eq!((day(days(22), noon).0, day(days(21), noon), day(days(20), noon)), ("Today".into(), ("Yesterday".into(), "Sat 21 Nov".into()), ("Fri 20 Nov".into(), String::new())));
    }
    #[test]
    fn money_in_the_players_unit() {
        let c = poe1(PriceUnit::Chaos, Some(200.));
        assert_eq!([c.night(450., Some(150.)), c.night(450., None), c.row(450., Some(150.))], ["3 div", "450 c", "450 c"]);
        assert_eq!([signed(-45., |v| c.row(v, None)), signed(0., |v| c.row(v, None)), c.day(45., None, Some(1.))], ["\u{2212}45 c", "0 c", "+45 c"]);
        let d = poe1(PriceUnit::Divine, Some(200.));
        assert_eq!([d.night(100., None), d.row(300., Some(150.)), d.row(300., None), d.day(9., None, Some(-2.5))], ["0.5 div", "2 div", "1.5 div", "\u{2212}2.5 div"]);
        assert_eq!([d.plain(Some(1.234)), d.plus(Some(12.34)), d.plus(Some(-123.4)), c.plus(Some(12_345.6)), c.plain(None)], ["1.23", "+12.3", "-123", "+12,346", DASH]);
        assert!(poe1(PriceUnit::Divine, None).waits() && !d.waits() && !c.waits());
        let two = Money(Rates { divine: Some(100.), exalt: Some(0.5), pick: PriceUnit::Exalt });
        assert_eq!((two.unit_word(), two.row(20., None), two.typed("Mageblood"), two.typed("Exalted Orb")), ("ex", "40 ex".into(), ("exalts", 0.5), ("chaos", 1.)));
    }
    #[test]
    fn how_sure_the_mods_are() {
        let r = Run { at: 100_000, checked_at: Some(40_000), matched: Some(Match::Likely), candidates: Some(3), tier: Some(15), ..Run::default() };
        assert_eq!(sure(Some(&r)), ("Likely, 1 of 3".into(), "Checked 1:00 before you entered".into()));
        assert!(likely(&r, false).unwrap().starts_with("You checked 3 maps that fit."));
        let by = Run { by_tier: true, ..r.clone() };
        assert_eq!(sure(Some(&by)).0, "likely");
        assert!(likely(&by, true).unwrap().contains("the last T15 waystone you checked before entering. You checked 3 that fit"));
        assert_eq!(likely(&Run { candidates: None, checked_at: None, ..r }, false).unwrap(), "Checked a while before, so it may be another map of the same name.");
        assert_eq!((sure(None).0, likely(&Run { matched: Some(Match::Exact), ..by }, false)), ("Unknown".into(), None));
    }
}
