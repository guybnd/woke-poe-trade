//! What the window says: how it writes money, a hover's words, and what its
//! chips hide. Worked out without drawing.
use crate::guard::Why;
use crate::rates::{Rate, span};
use crate::value::Line;
use serde_json::{Value, json};
use woke_net::js;
use woke_net::prices::trust::{HOLD_RATIO, NEVER_RATIO};
use woke_net::prices::units::format_amount;

const MIN: f64 = 60_000.;

/// Divines once poe.ninja's rate is in; before that the game's small unit:
/// chaos, or exalts in PoE 2.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Money { pub divine: Option<f64>, /** What an exalt is in chaos, where prices are read in them. */ pub exalt: Option<f64> }
impl Money {
    fn small(self, chaos: f64) -> f64 { self.exalt.filter(|e| *e != 0.).map_or(chaos, |e| chaos / e) }
    /// Chaos in the unit shown.
    pub fn of(self, chaos: f64) -> f64 { self.divine.filter(|d| *d != 0.).map_or_else(|| self.small(chaos), |d| chaos / d) }
    /// The way back, for what is typed.
    pub fn chaos(self, shown: f64) -> f64 { self.divine.filter(|d| *d != 0.).or(self.exalt).map_or(shown, |r| shown * r) }
    pub fn text(self, chaos: f64) -> String { if self.divine.is_some_and(|d| d != 0.) { div_text(self.of(chaos)) } else { format_amount(self.of(chaos)) } }
    pub fn unit(self) -> &'static str { if self.divine.is_some_and(|d| d != 0.) { "d" } else { self.small_unit() } }
    pub fn small_unit(self) -> &'static str { if self.exalt.is_some_and(|e| e != 0.) { "ex" } else { "c" } }
    /// As a coin's picture is asked for.
    pub fn coin(self) -> &'static str { if self.unit() == "d" { "div" } else { self.unit() } }
    /// What came or went: "+1.2", "−16.0", "+312".
    pub fn signed(self, chaos: f64) -> String { signed_shown(self.of(chaos)) }
    /// The small unit behind a figure: "312 chaos".
    pub fn raw(self, chaos: f64) -> String {
        if self.small_unit() == "ex" { format!("{} ex", format_amount(js::round(self.small(chaos) * 10.) / 10.)) } else { format!("{} chaos", format_amount(js::round(chaos))) }
    }
}
/// Two digits more than usual from 0.01 up: a stash is mostly rows of 0.05 to 50 div.
pub fn div_text(d: f64) -> String { let size = d.abs(); if !(0.01..100.).contains(&size) { format_amount(d) } else { js::to_fixed(d, if size >= 1. { 1 } else { 2 }) } }
pub fn signed_by(n: f64, words: impl Fn(f64) -> String) -> String {
    if n == 0. || !n.is_finite() { return words(if n == 0. { 0. } else { n }) }
    format!("{}{}", if n > 0. { '+' } else { '−' }, words(n.abs()))
}
pub fn signed(n: f64) -> String { signed_by(n, format_amount) }
pub fn signed_shown(n: f64) -> String { signed_by(n, |x| if x >= 100. { format_amount(x) } else { js::to_fixed(x, 1) }) }
/// "+4.5%"; none: a dash.
pub fn percent(c: Option<f64>) -> String { c.map_or("—".into(), |c| signed_by(c, |x| format!("{}%", js::to_fixed(x * 100., 1)))) }
/// Chaos in the table: big ones shortened, "360k".
pub fn chaos_text(c: f64) -> String {
    if c >= 100_000. { format!("{}k", js::num(js::round(c / 1000.))) } else if c >= 10_000. { format!("{}k", js::to_fixed(c / 1000., 1)) } else if c >= 100. { format_amount(js::round(c)) }
        else if c >= 1. { js::to_fixed(c, 1) } else if c >= 0.01 { js::to_fixed(c, 2) } else { format_amount(c) }
}
/// A row's part of all you own.
pub fn share_text(part: f64) -> String { let p = part * 100.; if p >= 10. { format!("{}%", js::num(js::round(p))) } else if p >= 0.1 { format!("{}%", js::to_fixed(p, 1)) } else if p > 0. { "<0.1%".into() } else { "0%".into() } }
/// What a box opens with: enough digits that 3 chaos survives as divines.
pub fn typed_text(n: f64, div: bool) -> String { js::num(js::precision(n, if div { 4 } else { 6 })) }
/// "about 3 days".
pub fn eta(days: f64) -> String { if days < 1. { format!("{} h", js::num(js::round(days * 24.).max(1.))) } else if days < 60. { format!("{} days", js::num(js::round(days))) } else { format!("{} months", js::num(js::round(days / 30.))) } }
pub fn many(n: usize, one: &str, more: &str) -> String { format!("{n} {}", if n == 1 { one } else { more }) }
/// "4m", or "4m ago" in a sentence.
pub fn ago(at: i64, now: i64) -> String { woke_net::prices::units::ago(Some(at as f64), now as f64) }
pub fn ago_phrase(at: i64, now: i64) -> String { let a = ago(at, now); if a.is_empty() || a == "just now" { a } else { format!("{a} ago") } }

/// Why a held price isn't poe.ninja's. `price`: a sum in the table's unit.
pub fn held_note(l: &Line, price: impl Fn(f64) -> String) -> Option<String> {
    let ((since, why), ninja) = (l.held?, l.ninja?);
    let on = l.unit > 0.;
    Some(match why {
        Why::DropRate => format!("{}. poe.ninja says {}, far more than this card can be worth for how often it drops (a Stacked Deck would be worth more than 2× its price from this card alone). That's a few fake listings. Counts again once poe.ninja's price comes down. Right-click to set your own price",
            if on { format!("Held at its last solid price, {}", price(l.unit)) } else { "Not counted".into() }, price(ninja)),
        Why::OneDay => format!("{}. poe.ninja says {}, but it has priced this on only one of the last 7 days{}. Prices like this have been fakes. Counts once poe.ninja prices it on a second day. Right-click to set your own price",
            if on { "Held at its last solid price" } else { "Not counted" }, price(ninja), if on { ", at 5× or more its earlier price" } else { " (10c or more, with no earlier price to check it against)" }),
        Why::Spike => {
            let huge = on && ninja >= l.unit * NEVER_RATIO;
            format!("Counted at {}, its usual price. poe.ninja says {} now, a sudden step of {}× or more, which a few fake listings can cause. {}Right-click to set your own price",
                price(l.unit), price(ninja), if huge { NEVER_RATIO } else { HOLD_RATIO }, if huge { "A step this big counts only once it has been the price for about 2 weeks. " } else { "Counts once it has held 3 days. " })
        }
        Why::Jump => format!("Held at the last read's price. poe.ninja says {}, a jump of 5× or more in a thin market (no price on 3+ of the last 7 days), which one fake listing can cause. Takes poe.ninja's price at {} if it stays up, sooner if it falls back. Right-click to set your own price",
            price(ninja), crate::ledger::clock(since + crate::guard::HOLD_MS)),
    })
}
/// The same in short, under the item's tooltip.
pub fn held_short(l: &Line, price: impl Fn(f64) -> String) -> Option<String> {
    let ((_, why), ninja) = (l.held?, l.ninja?);
    let (lead, ninja) = (if l.unit > 0. { "Price held" } else { "Not counted" }, price(ninja));
    Some(match why {
        Why::DropRate => format!("{lead}: poe.ninja's {ninja} is far more than this card can be worth for how often it drops"),
        Why::OneDay => format!("{lead}: poe.ninja's {ninja} is from only one day this week"),
        Why::Spike => format!("Price held: poe.ninja's {ninja} is 5× or more its usual price this week"),
        Why::Jump => format!("Price held: poe.ninja's jumped to {ninja} in a thin market"),
    })
}
/// The name a row shows, back to the game's: no level, tier, links or base.
pub fn plain_name(label: &str) -> &str {
    let mut s = crate::kinds::without(label);
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    let gem = s.strip_suffix(" corrupted").unwrap_or(s);
    if let Some((head, last)) = gem.rsplit_once(' ') && last.split_once('/').is_some_and(|(a, b)| digits(a) && digits(b)) { s = head }
    if let Some((head, last)) = s.rsplit_once(' ') && last.strip_prefix("(T").and_then(|l| l.strip_suffix(')')).is_some_and(digits) { s = head }
    s = s.strip_suffix(" 5L").or_else(|| s.strip_suffix(" 6L")).unwrap_or(s);
    s.split(", ").next().unwrap_or(s)
}
/// "−4 × Maven's Writ" as its count and its name.
pub fn parse_top(s: &str) -> (f64, &str) {
    let (sign, rest) = s.strip_prefix('−').map_or((1., s), |r| (-1., r));
    match rest.split_once(" × ").filter(|(n, name)| !n.is_empty() && !name.is_empty() && n.bytes().all(|b| b.is_ascii_digit() || b == b',')) {
        Some((n, name)) => (sign * n.replace(',', "").parse().unwrap_or(1.), name),
        None => (sign, rest),
    }
}

// ---- its settings ----

/// The parts of Holdings that can be switched off.
pub const SECTIONS: [(&str, &str); 8] = [("chart", "Chart"), ("perHour", "Per hour"), ("numbers", "Numbers"), ("moves", "Price moves"), ("changes", "Since last refresh"), ("sold", "Sold"), ("where", "Where it is"), ("tabs", "Tab labels")];
pub fn section_on(set: &Value, id: &str) -> bool { !set["hiddenSections"].as_array().is_some_and(|l| l.iter().any(|x| x == id)) }
/// The list with that one in it or not.
pub fn listed(list: &Value, id: &str, on: bool) -> Value {
    let mut l: Vec<Value> = list.as_array().cloned().unwrap_or_default();
    l.retain(|x| x != id);
    if on { l.push(id.into()) }
    json!(l)
}
/// The two "Hide <" chips.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hide { pub div: f64, pub chaos: f64, pub div_on: bool, pub chaos_on: bool }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Limit { Div, Chaos }
impl Hide {
    pub fn of(set: &Value) -> Hide {
        let n = |k: &str, or: f64| set[k].as_f64().filter(|n| *n >= 0.).unwrap_or(or);
        Hide { div: n("hideBelowDiv", 1.), chaos: n("hideBelowChaos", 10.), div_on: set["hideDivOn"] == true, chaos_on: set["hideChaosOn"] == true }
    }
    /// The least a row is worth, and which of the two says so.
    pub fn floor(self, divine: Option<f64>) -> (f64, Option<Limit>) {
        let div = divine.filter(|d| self.div_on && *d != 0.).map(|d| self.div * d);
        let chaos = self.chaos_on.then_some(self.chaos);
        match (div, chaos) { (None, None) => (0., None), (Some(d), None) => (d, Some(Limit::Div)), (Some(d), Some(c)) if d >= c => (d, Some(Limit::Div)), (_, Some(c)) => (c, Some(Limit::Chaos)) }
    }
}
/// A notch of the wheel on a chip's number: small steps low down.
pub fn nudge(v: f64, up: bool, chaos: bool) -> f64 {
    let at = if up { v } else { v - 1e-9 };
    let step = if chaos { if at < 20. { 1. } else if at < 100. { 5. } else { 25. } } else if at < 2. { 0.5 } else { 1. };
    js::fixed(js::round((v + if up { step } else { -step }) / step) * step, 2).max(0.)
}

/// How the window is cut up, as you dragged it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layout { /** The chart's part of the upper half. */ pub half: f64, /** What came and went, against the column beside it. */ pub cols: [f64; 2], pub chart: Option<f64>, pub middle: Option<f64> }
impl Layout {
    pub fn of(set: &Value) -> Layout {
        let l = &set["layout"];
        let n = |v: &Value| v.as_f64().filter(|n| *n > 0.);
        Layout {
            half: n(&l["half"]).map_or(0.5, clamp_half), cols: [n(&l["cols"]["changes"]).unwrap_or(1.3), n(&l["cols"]["side"]).unwrap_or(1.)],
            chart: n(&l["chartH"]).map(clamp_chart), middle: n(&l["midH"]).map(clamp_middle),
        }
    }
}
pub fn clamp_half(t: f64) -> f64 { t.clamp(0.3, 0.8) }
pub fn clamp_chart(h: f64) -> f64 { js::round(h).clamp(48., 320.) }
pub fn clamp_middle(h: f64) -> f64 { js::round(h).clamp(60., 900.) }
/// The edge between the two columns, moved by `dx` of a row that wide. Neither gets under 15% of it.
pub fn drag_cols(w: [f64; 2], dx: f64, wide: f64) -> [f64; 2] {
    if wide <= 0. { return w }
    let total = w[0] + w[1];
    let (least, d) = (total * 0.15, dx / wide * total);
    let (mut a, mut b) = (w[0] + d, w[1] - d);
    if a < least { b -= least - a; a = least }
    if b < least { a -= least - b; b = least }
    [a, b]
}
pub const FOLDS: [&str; 6] = ["chart", "perHour", "changes", "sold", "where", "moves"];
pub fn folded(set: &Value, id: &str) -> bool { set["layout"]["folded"].as_array().is_some_and(|l| l.iter().any(|x| x == id)) }

// ---- the time in a window ----

/// A label in each part of the time bar: with its name where that fits, else only the time.
pub fn split_labels(parts: &[(&str, f64)], wide: f64) -> Vec<String> {
    let total: f64 = parts.iter().map(|p| p.1).sum();
    let fits = |t: &str, px: f64| t.chars().count() as f64 * 7. + 8. <= px;
    parts.iter().map(|(name, ms)| {
        let px = if total > 0. { wide * ms / total } else { 0. };
        let (long, short) = (format!("{name} {}", span(*ms)), span(*ms));
        if fits(&long, px) { long } else if fits(&short, px) { short } else { String::new() }
    }).collect()
}
pub struct Hub { pub tip: String, pub chaos: Option<f64>, pub stash_tip: &'static str }
/// Hideout time, and what the stash did in reads with no map between them.
/// A stay before a map shares its read with that map, so it can't be told apart.
pub fn hub(r: &Rate, from_log: bool, counted: bool) -> Hub {
    let apart = r.hub_only_ms >= MIN || r.hub_chaos != 0.;
    Hub {
        tip: if !from_log { "Client.txt not found: hideout time can't be told apart, so it's in the per hour".into() }
            else { format!("Hideout and town time in the window: crafting, trading. {}", if counted { "Counted in the per hour, except stretches with no map between two stash reads" } else { "Not in the per hour" }) },
        chaos: apart.then_some(r.hub_chaos),
        stash_tip: if apart { "What the stash did between reads with no map in between (hideout, AFK or the game closed): orbs used, sales collected, things bought" }
            else { "The stash is read when you enter your hideout, so a hideout stay before a map is counted with that map. This shows only for time with no map between two reads" },
    }
}
/// Played: what it adds up from, and the time that isn't in it.
pub fn played_tip(r: &Rate, from_log: bool, with_hub: bool, with_off: bool) -> String {
    if !from_log { return "Client.txt not found: all time between stash reads counts".into() }
    let t = r.times;
    let hub = if with_hub { (t.hub - r.hub_only_ms).max(0.) } else { 0. };
    let off = if with_off { (r.rate_ms - t.map - t.play - hub).max(0.) } else { 0. };
    let parts: Vec<String> = [("Maps", t.map), ("other areas", t.play), ("hideout", hub), ("closed or AFK", off)].iter().filter(|p| p.1 >= MIN).map(|(n, ms)| format!("{n} {}", span(*ms))).collect();
    let head = format!("Played {}{}", span(r.rate_ms), match &parts[..] { [] => String::new(), [one] => format!(": {one}"), all => format!(" = {}", all.join(" + ")) });
    let mut out = vec![];
    if r.hub_only_ms >= MIN && with_hub { out.push(format!("{} in hideout with no map between two stash reads (its stash change is Stash in hideout)", span(r.hub_only_ms))) }
    if !with_hub && t.hub >= MIN { out.push(format!("{} in hideout and town", span(t.hub))) }
    if t.off - off >= MIN { out.push(format!("{} closed or AFK{}", span(t.off - off), if with_off { " with no map between two stash reads" } else { "" })) }
    if out.is_empty() { head } else { format!("{head}\nNot in it: {}", out.join(", ")) }
}
/// `inflation`: the price moves in it; none when they're left out. `sold`: isn't in it until it's collected.
pub fn net_tip(r: &Rate, inflation: Option<f64>, sold: f64, amount: impl Fn(f64) -> String) -> String {
    let mut out = vec![if r.hub_chaos != 0. { format!("Net {} = in the per hour {} + Stash in hideout {}", amount(r.chaos), amount(r.rate_chaos), amount(r.hub_chaos)) } else { format!("Net {}: the stash's whole change in the window, maps and hideout", amount(r.chaos)) }];
    if let Some(i) = inflation { out.push(format!("Of it, inflation (price moves on what you held) {}, loot {}", amount(i), amount(r.chaos - i))) }
    if sold != 0. { out.push(format!("Sold {} isn't added: a sale counts when its currency reaches your stash", amount(sold))) }
    out.join("\n")
}
