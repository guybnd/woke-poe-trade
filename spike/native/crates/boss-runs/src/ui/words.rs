//! What the window says, from the numbers alone.
use crate::calc::{PriceFrom, RateFrom, Row, Weighed};
use crate::notes::Sign;
use crate::prefs::Mode;
use crate::times::clock;
use woke_net::js;
use woke_net::prices::trust::Thin;
use woke_net::prices::units::{PriceUnit, Rates, format_amount, group_amount};

/// "498,837 c", "6.9 div".
pub fn cost(rates: &Rates, chaos: f64) -> String {
    let text = rates.price(chaos);
    match text.split_once(' ') { Some((n, unit)) => format!("{} {unit}", group_amount(n)), None => text }
}
pub fn percent(chance: f64) -> String { let p = chance * 100.; format!("{}%", js::to_fixed(p, if p >= 10. { 1 } else { 2 })) }
/// A chance as it stands in the box that changes it.
pub fn typed_percent(chance: Option<f64>) -> String { chance.map_or(String::new(), |c| js::num(js::fixed(c * 100., 3))) }
pub fn whole_percent(share: f64) -> f64 { js::round(share * 100.) }

/// What a price of the player's own is typed in, with its worth in chaos. An
/// item priced in its own orb goes by the next one down.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Unit { pub sign: &'static str, pub word: &'static str, pub chaos: f64 }
pub fn typed_unit(rates: &Rates, item: &str) -> Unit {
    let some = |r: Option<f64>, orb: &str| r.filter(|r| *r > 0. && item != orb);
    if rates.pick == PriceUnit::Divine && let Some(chaos) = some(rates.divine, "Divine Orb") { return Unit { sign: "div", word: "divines", chaos } }
    if rates.pick != PriceUnit::Chaos && let Some(chaos) = some(rates.exalt, "Exalted Orb") { return Unit { sign: "ex", word: "exalts", chaos } }
    Unit { sign: "c", word: "chaos", chaos: 1. }
}
impl Unit {
    /// With no tail of digits, and what was typed reads back as typed.
    pub fn text(&self, chaos: Option<f64>) -> String { chaos.map_or(String::new(), |c| js::num(js::precision(c / self.chaos, 6))) }
}

/// Beside a profit, and over the bosses that make none.
pub const UNLIKELY: &str = "Each drop's chance times its price, minus what the entry costs.";
/// How a boss's loot came about, and what it leaves out.
pub fn estimate(w: &crate::calc::Worth) -> String {
    let basis = match (&w.boss.fight, &w.boss.source) { (Some(f), _) => f.basis(), (_, Some(s)) => format!("Chances: {}.", s.label), _ => "No public chances for this boss.".into() };
    let names = |f: &dyn Fn(&Row) -> bool| w.drops.iter().filter(|d| d.included && f(d)).map(|d| d.name.clone()).collect::<Vec<_>>();
    woke_net::boss2::estimate(&basis, w.drops.iter().any(|d| d.included && d.price.from == Some(PriceFrom::Trade)), &names(&|d| d.chance.is_none()), &names(&|d| d.chance.is_some_and(|c| c > 0.) && d.price.chaos.is_none()))
}

/// Under a boss in the list.
pub fn subline(w: &Weighed) -> String {
    if let Some(f) = w.worth.boss.fight { return f.about_it() }
    let time = clock(w.worth.run_seconds);
    match &w.luck { Some(l) => format!("{time} · {}% of runs beat entry", whole_percent(l.beat_entry)), None => time }
}
/// The chip on a price that depends on a roll.
pub fn mode(d: &Row, asked: bool) -> &'static str {
    match d.price.mode {
        Some(Mode::Unid) if d.price.from != Some(PriceFrom::Trade) => if asked { "…" } else { "varies" },
        Some(Mode::Unid) => "unid",
        Some(Mode::Min) => "cheapest",
        Some(Mode::Median) | None => "ninja",
        Some(Mode::Custom) => "my price",
    }
}
pub fn mode_tip(d: &Row, rates: &Rates, asked: bool) -> String {
    const ASK: &str = "\n[[Click]] to choose how to price it";
    if d.price.mode == Some(Mode::Unid) {
        if let Some(n) = d.price.listings { return format!("Middle of the cheapest unidentified instant buyouts on trade, {} listed{ASK}", js::num(n)) }
        if asked { return format!("Looking up unidentified listings on trade{ASK}") }
        return format!("Depends on the hidden roll: no price until Search trade checks unidentified listings. poe.ninja's one price for it is a guess{ASK}")
    }
    let Some(s) = d.price.spread else { return format!("No poe.ninja price{ASK}") };
    let v = rates.auto_currency(&[s.min, s.max]);
    let n = |n: f64| group_amount(&format_amount(n));
    let unit = match v.currency { "div" => " div", "ex" => " ex", _ => "c" };
    format!("{} poe.ninja {}, {} to {}{unit}{ASK}", s.count, if s.count == 1 { "row" } else { "rows" }, n(v.min), n(v.max))
}
/// Why a price may be no real one.
pub fn thin(d: &Row) -> Option<String> {
    let says = Thin { gaps: d.price.gaps?, vol: None }.text();
    Some(if d.price.from == Some(PriceFrom::Thin) { format!("{says} Counted as 0 (Skip low confidence).") } else { says })
}
pub fn rate_from(from: RateFrom) -> &'static str { match from { RateFrom::Typed => "my rate", RateFrom::Counted => "community", RateFrom::Mine => "my kills", RateFrom::Estimate => "estimate", RateFrom::Nowhere => "unknown" } }
/// The rules know their signs by today's names.
pub fn sign(s: Sign) -> Result<char, &'static str> {
    match s {
        Sign::Letter(l) => Err(l),
        Sign::Icon(i) => Ok(match i { "fas fa-user" => '\u{f007}', "fas fa-users" => '\u{f0c0}', "fas fa-ban" => '\u{f05e}', "fas fa-tag" => '\u{f02b}', "fas fa-gem" => '\u{f3a5}', "fas fa-puzzle-piece" => '\u{f12e}', "fas fa-skull" => '\u{f54c}', _ => '\u{f05a}' }),
    }
}
use woke_base::time::MONTHS;
/// "Dec 19", with the year when it's another.
pub fn day(ts: i64, now: i64) -> String {
    let (y, m, d) = woke_clock::local_date(ts);
    let day = format!("{} {d}", MONTHS[(m - 1).clamp(0, 11) as usize]);
    if y == woke_clock::local_date(now).0 { day } else { format!("{day}, {y}") }
}
pub fn moment(ts: i64) -> String { let ((y, m, d), (h, min)) = (woke_clock::local_date(ts), woke_clock::time_of_day(ts)); format!("{d} {} {y}, {h}:{min:02}", MONTHS[(m - 1).clamp(0, 11) as usize]) }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn prices_as_the_player_reads_and_types_them() {
        let one = Rates { divine: Some(200.), exalt: None, pick: PriceUnit::Chaos };
        assert_eq!((cost(&one, 199.), cost(&one, -30.), cost(&one, 400_000.)), ("199 c".into(), "-30 c".into(), "2,000 div".into()));
        assert_eq!(typed_unit(&Rates { pick: PriceUnit::Divine, ..one }, "Divine Orb").sign, "c");
        let two = Rates { divine: Some(100.), exalt: Some(0.5), pick: PriceUnit::Exalt };
        assert_eq!((cost(&two, 20.), typed_unit(&two, "Mageblood"), typed_unit(&two, "Exalted Orb").sign), ("40 ex".into(), Unit { sign: "ex", word: "exalts", chaos: 0.5 }, "c"));
        assert_eq!((typed_unit(&two, "x").text(Some(1. / 3.)), typed_unit(&two, "x").text(None)), ("0.666667".into(), String::new()));
    }
}
