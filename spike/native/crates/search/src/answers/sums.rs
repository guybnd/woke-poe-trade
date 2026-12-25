//! Sums: "70 * 38", "2 div + 30c", "1 mirror in div", a weapon's DPS and the
//! experience kept at a level.
use super::*;
use crate::text::{one_line, plain, rank};
use woke_net::js;
use woke_net::prices::units::format_amount;
use woke_search_rows::{Row, Tip};

const ICON: &str = "fas fa-calculator";
/// What players type for a currency.
const ALIASES: [(&str, &str); 22] = [
    ("Chaos Orb", "c ch chaos"), ("Divine Orb", "d div divs divine divines"), ("Exalted Orb", "ex exa exalt exalts exalted"),
    ("Mirror of Kalandra", "mirror mirrors"), ("Orb of Alchemy", "alch alchs alchemy"), ("Orb of Alteration", "alt alts"),
    ("Orb of Fusing", "fuse fuses fusing fusings"), ("Chromatic Orb", "chrome chromes chromatic"), ("Jeweller's Orb", "jew jewellers jewelers"),
    ("Orb of Annulment", "annul annuls"), ("Regal Orb", "regal regals"), ("Vaal Orb", "vaal vaals"), ("Gemcutter's Prism", "gcp gcps"),
    ("Orb of Scouring", "scour scours"), ("Ancient Orb", "ancient ancients"), ("Blessed Orb", "blessed"), ("Orb of Regret", "regret regrets"),
    ("Orb of Chance", "chance"), ("Orb of Augmentation", "aug augs"), ("Orb of Transmutation", "trans transmute"),
    ("Awakener's Orb", "awakener"), ("Veiled Chaos Orb", "veiled"),
];

/// The currency a word means: a short name, its whole name, or (unless `exact`)
/// the start of only one name.
fn named(cx: &Cx, word: &str, exact: bool) -> Option<String> {
    let t = word.trim().to_lowercase().replace('’', "'");
    if let Some(a) = ALIASES.iter().find(|a| a.1.split(' ').any(|w| w == t)) { return Some(a.0.into()) }
    // It has no price row: it's always 1.
    if t == "chaos orb" { return Some("Chaos Orb".into()) }
    if t.chars().count() < 3 { return None }
    let mut hits: Vec<&str> = vec![];
    for i in cx.prices.list.items.iter().filter(|i| &*i.kind == "Currency") {
        if i.name.to_lowercase() == t { return Some(i.name.to_string()) }
        // Only a name it can't be taken for another by: "10 orb" could be any orb.
        if !exact && !hits.contains(&&*i.name) && rank(&i.name, &t) == Some(0) { hits.push(&i.name) }
    }
    match hits[..] { [one] => Some(one.into()), _ => None }
}

/// "1,200" groups thousands; "1,5" is a decimal comma.
fn number(raw: &str) -> f64 {
    let grouped = raw.split_once(',').is_some_and(|(_, r)| r.len() >= 3 && r.as_bytes()[..3].iter().all(u8::is_ascii_digit) && !r.as_bytes().get(3).is_some_and(u8::is_ascii_digit));
    (if grouped { raw.replace(',', "") } else { raw.replacen(',', ".", 1) }).parse().unwrap_or(f64::NAN)
}

pub struct Amount { pub n: f64, pub of: String, pub to: Option<String> }
/// "3.5 div", "450c", "2k chaos", "1 mirror to div"; a name alone is one of it.
pub fn amount(cx: &Cx, typed: &str) -> Option<Amount> {
    let m = re!(r"(?i)^\s*(?:([0-9]{1,3}(?:,[0-9]{3})+(?:\.[0-9]+)?|[0-9]+(?:[.,][0-9]+)?|\.[0-9]+)\s*(k)?\s*)?([a-z'][a-z' ]*?)\s*(?:\s(?:in|to|as)\s+([a-z'][a-z' ]*?))?\s*$").captures(typed)?;
    let n = match m.get(1) {
        Some(d) => number(d.as_str()) * if m.get(2).is_some() { 1000. } else { 1. },
        // "div" or "chaos orb", never "c" as you start typing.
        None if m[3].trim().len() < 3 => return None,
        None => 1.,
    };
    if !(n > 0. && n.is_finite()) { return None }
    // A bare word is a whole name: "harb" stays an item search.
    let of = named(cx, &m[3], m.get(1).is_none())?;
    let to = match m.get(4) { Some(t) => Some(named(cx, t.as_str(), false)?), None => None };
    Some(Amount { n, of, to })
}

fn big(n: f64) -> String {
    if n.abs() >= 1000. { js::locale_to(n, 0) } else if n.abs() >= 0.1 { js::num(js::fixed(n, 2)) } else { format_amount(n) }
}
/// Chaos, or exalts in PoE 2.
struct Small { orb: &'static str, label: &'static str, unit: &'static str }
fn small(cx: &Cx) -> Small {
    if cx.rates.small_exalt().is_some() { Small { orb: "Exalted Orb", label: "In exalts", unit: "ex" } } else { Small { orb: "Chaos Orb", label: "In chaos", unit: "c" } }
}
fn rates(cx: &Cx, names: impl IntoIterator<Item = String>, text: impl Fn(f64) -> String) -> Option<Section> {
    let s = small(cx);
    let rows: Vec<Row> = names.into_iter().filter(|n| n != s.orb).map(|n| Row::new(format!("1 {n}")).value(text(cx.price(&n).unwrap_or(0.))).tip(Tip::of(n).kind("Currency"))).collect();
    (!rows.is_empty()).then(|| Section::rows(rows).label("Rates"))
}

pub fn currency(_: &World, typed: &str, ask: &Ask) -> Vec<Card> { worth(&ask.cx, typed).into_iter().collect() }
fn worth(cx: &Cx, typed: &str) -> Option<Card> {
    let q = amount(cx, typed)?;
    let chaos = q.n * cx.price(&q.of)?;
    let s = small(cx);
    let text = |chaos: f64| format!("{} {}", big(cx.rates.to_small(chaos)), s.unit);
    let cents = |n: f64| js::num((n * 100. + 0.5).floor() / 100.);
    let divine = cx.rates.divine.filter(|d| *d > 0.);
    let mut rows = vec![Row::new(s.label).value(text(chaos))];
    if let Some(d) = divine.filter(|_| q.of != "Divine Orb") { rows.push(Row::new("In divines").value(format!("{} div", big(chaos / d)))) }
    let (mut head, mut copy) = (text(chaos), cents(cx.rates.to_small(chaos)));
    if let Some(to) = q.to.as_ref().filter(|t| *t != s.orb) {
        let n = chaos / cx.price(to)?;
        (head, copy) = (format!("{} {to}", big(n)), cents(n));
        if to != "Divine Orb" { rows.push(Row::new(format!("In {to}")).value(big(n))) }
    } else if let Some(d) = divine.filter(|_| q.of == s.orb) {
        (head, copy) = (format!("{} div", big(chaos / d)), cents(chaos / d));
    }
    Some(Card::new(format!("answer:currency:{}:{}:{}", js::num(q.n), q.of, q.to.as_deref().unwrap_or("")), "Answer", format!("{} {} = {head}", big(q.n), q.of), "Currency maths at poe.ninja prices", ICON)
        .section(Section::rows(rows)).sections(rates(cx, std::iter::once(q.of).chain(q.to), text)).action(Action::copy(format!("Copy {copy}"), copy)))
}

/// A value and how many times it is money: 0 a number, 1 an amount in chaos,
/// -1 "for each chaos" on the way to one of the others.
#[derive(Clone, Copy)]
struct Val { v: f64, money: i8, percent: bool }
#[derive(Clone, PartialEq)]
enum Tok { Num(f64), Unit(String), Op(char) }

fn tokens(typed: &str, unit: &dyn Fn(&str) -> Option<String>) -> Option<Vec<Tok>> {
    let mut out = vec![];
    let mut s = typed.trim();
    while let Some(c) = s.chars().next() {
        if c.is_whitespace() { s = s.trim_start(); continue }
        if let Some(m) = re!(r"^(?:[0-9]{1,3}(?:,[0-9]{3})+(?:\.[0-9]+)?|[0-9]+(?:[.,][0-9]+)?|\.[0-9]+)").find(s) {
            let mut v = number(m.as_str());
            s = &s[m.end()..];
            // "2k", "1.5m" right after the number.
            let mut next = s.chars();
            if let Some(f) = next.next().and_then(|c| match c.to_ascii_lowercase() { 'k' => Some(1e3), 'm' => Some(1e6), _ => None }) && !next.next().is_some_and(|c| c.is_ascii_alphabetic()) { v *= f; s = &s[1..] }
            if !v.is_finite() { return None }
            out.push(Tok::Num(v));
            continue;
        }
        if let Some(op) = match c { '+' | '-' | '*' | '/' | '^' | '%' | '(' | ')' => Some(c), '−' => Some('-'), '×' | '·' => Some('*'), '÷' => Some('/'), _ => None } { out.push(Tok::Op(op)); s = &s[c.len_utf8()..]; continue }
        let w = re!(r"^(?i:[a-z'’]+)").find(s)?.as_str();
        // "70 x 38"
        if w.eq_ignore_ascii_case("x") { out.push(Tok::Op('*')); s = &s[1..]; continue }
        // Two words can be one name: "divine orb".
        let two = re!(r"^(?i:([a-z'’]+)\s+([a-z'’]+))").captures(s);
        if let Some((m, name)) = two.and_then(|m| Some((m.get(0)?.end(), unit(&format!("{} {}", &m[1], &m[2]))?))) { out.push(Tok::Unit(name)); s = &s[m..]; continue }
        out.push(Tok::Unit(unit(w)?));
        s = &s[w.len()..];
    }
    Some(out)
}
struct Sum<'a> { toks: Vec<Tok>, at: usize, signs: usize, units: Vec<String>, price: &'a dyn Fn(&str) -> Option<f64> }
impl Sum<'_> {
    fn is(&self, op: char) -> bool { self.toks.get(self.at) == Some(&Tok::Op(op)) }
    fn take(&mut self, op: char) -> bool { let is = self.is(op); self.at += is as usize; is }
    fn whole(&mut self) -> Option<Val> {
        let mut a = self.times()?;
        while self.is('+') || self.is('-') {
            let sign = if self.is('-') { -1. } else { 1. };
            self.at += 1;
            self.signs += 1;
            let b = self.times()?;
            // "200 + 10%" is 220, as on a phone.
            a = if b.percent && b.money == 0 { Val { v: a.v * (1. + sign * b.v), money: a.money, percent: false } }
                else if a.money != b.money { return None }
                else { Val { v: a.v + sign * b.v, money: a.money, percent: false } };
        }
        Some(a)
    }
    fn times(&mut self) -> Option<Val> {
        let mut a = self.signed()?;
        while self.is('*') || self.is('/') {
            let over = self.is('/');
            self.at += 1;
            self.signs += 1;
            let b = self.signed()?;
            if over && b.v == 0. { return None }
            let money = if over { a.money - b.money } else { a.money + b.money };
            if money.abs() > 1 { return None }
            a = Val { v: if over { a.v / b.v } else { a.v * b.v }, money, percent: false };
        }
        Some(a)
    }
    fn signed(&mut self) -> Option<Val> {
        if self.take('-') { let a = self.signed()?; return Some(Val { v: -a.v, ..a }) }
        if self.take('+') { return self.signed() }
        let a = self.percent()?;
        if !self.take('^') { return Some(a) }
        self.signs += 1;
        let b = self.signed()?;
        (a.money == 0 && b.money == 0).then(|| Val { v: a.v.powf(b.v), money: 0, percent: false })
    }
    fn percent(&mut self) -> Option<Val> {
        let a = self.one()?;
        if !self.take('%') { return Some(a) }
        (a.money == 0).then(|| Val { v: a.v / 100., money: 0, percent: true })
    }
    fn each(&mut self, name: String) -> Option<f64> {
        let p = (self.price)(&name).filter(|p| *p > 0.)?;
        if !self.units.contains(&name) { self.units.push(name) }
        Some(p)
    }
    fn one(&mut self) -> Option<Val> {
        let t = self.toks.get(self.at)?.clone();
        self.at += 1;
        let val = |v, money| Some(Val { v, money, percent: false });
        match t {
            Tok::Num(n) => {
                let Some(Tok::Unit(u)) = self.toks.get(self.at).cloned() else { return val(n, 0) };
                self.at += 1;
                val(n * self.each(u)?, 1)
            }
            Tok::Unit(u) => val(self.each(u)?, 1),
            Tok::Op('(') => self.whole().filter(|_| self.take(')')),
            Tok::Op(_) => None,
        }
    }
}
/// The value, whether it is money, and the currencies in it. Nothing for what
/// isn't a sum: "50 div" is for the answers above.
fn evaluate(typed: &str, unit: &dyn Fn(&str) -> Option<String>, price: &dyn Fn(&str) -> Option<f64>) -> Option<(f64, bool, Vec<String>)> {
    let toks = tokens(typed, unit)?;
    // A pasted wall of brackets isn't followed all the way down.
    if toks.is_empty() || toks.len() > 200 { return None }
    let mut s = Sum { toks, at: 0, signs: 0, units: vec![], price };
    let out = s.whole()?;
    (s.at == s.toks.len() && s.signs > 0 && out.v.is_finite() && out.money >= 0).then_some((out.v, out.money == 1, s.units))
}

/// "2,660", "7.142857", "0.00417": grouped, with the decimals that matter.
/// `copied`: as it's typed into a box, with no commas.
fn written(n: f64, decimals: usize, copied: bool) -> String {
    let t = js::precision(n, 12);
    if t.abs() >= 1e15 {
        if copied { return format!("{t}") }
        let text = format!("{t:.6e}");
        let (digits, power) = text.split_once('e').unwrap_or((&text, "0"));
        return format!("{}e+{power}", if digits.contains('.') { digits.trim_end_matches('0').trim_end_matches('.') } else { digits });
    }
    // Small amounts keep three digits, so 1 div / 1000 isn't "0".
    if t != 0. && t.abs() < 10f64.powi(-(decimals.min(6) as i32)) * 100. { return format!("{}", js::precision(t, 3)) }
    if copied { js::num(js::fixed(t, decimals)) } else { js::locale_to(t, decimals) }
}

pub fn calc(_: &World, typed: &str, ask: &Ask) -> Vec<Card> {
    let cx = &ask.cx;
    let Some((value, money, units)) = evaluate(typed, &|w| named(cx, w, true), &|n| cx.price(n)) else { return vec![] };
    let typed = one_line(typed);
    let s = small(cx);
    let text = |chaos: f64| format!("{} {}", written(cx.rates.to_small(chaos), 2, false), s.unit);
    let mut rows = vec![];
    let (head, copy) = if money {
        let div = cx.rates.divine.filter(|d| *d > 0.).map(|d| value / d);
        rows.push(Row::new(s.label).value(text(value)));
        if let Some(d) = div { rows.push(Row::new("In divines").value(format!("{} div", written(d, 2, false)))) }
        // In divines when divines were typed.
        match div.filter(|_| units.iter().any(|u| u == "Divine Orb")) { Some(d) => (format!("{} div", written(d, 2, false)), written(d, 2, true)), None => (text(value), written(cx.rates.to_small(value), 2, true)) }
    } else { (written(value, 6, false), written(value, 6, true)) };
    let sub = if units.is_empty() { "Calculator" } else { "Calculator, at poe.ninja prices" };
    vec![Card::new(format!("answer:calc:{typed}"), "Answer", format!("{typed} = {head}"), sub, ICON)
        .sections((!rows.is_empty()).then(|| Section::rows(rows))).sections(rates(cx, units, text)).action(Action::copy(format!("Copy {copy}"), copy))]
}

pub fn others(_: &World, typed: &str, ask: &Ask) -> Vec<Card> {
    let q = plain(typed);
    dps(&q).into_iter().chain(xp(&q, ask.cx.poe2)).collect()
}

/// "dps 45-87 + 10-20 1.5": the first range is physical.
fn dps(q: &str) -> Option<Card> {
    let q = re!(r"^(?:dps|pdps|weapon dps) (.+)$").captures(q)?;
    let text = re!(r"\s*-\s*").replace_all(&q[1], "-");
    let (mut ranges, mut speed): (Vec<(f64, f64)>, Option<f64>) = (vec![], None);
    for w in text.split([' ', '+']).filter(|w| !w.is_empty()) {
        if let Some(r) = re!(r"^([0-9]+(?:\.[0-9]+)?)-([0-9]+(?:\.[0-9]+)?)$").captures(w) { ranges.push((r[1].parse().ok()?, r[2].parse().ok()?)) }
        else if speed.is_none() && re!(r"^[0-9]+(?:\.[0-9]+)?$").is_match(w) { speed = w.parse().ok() }
        else if !["aps", "phys", "physical", "ele", "elemental", "fire", "cold", "lightning", "chaos"].contains(&w) { return None }
    }
    let speed = speed.filter(|s| *s > 0. && *s <= 10.)?;
    let of = |r: &(f64, f64)| (r.0 + r.1) / 2. * speed;
    let (first, rest) = ranges.split_first()?;
    let (phys, other) = (of(first), rest.iter().map(of).sum::<f64>());
    let one = |n| js::to_fixed(n, 1);
    let total = one(phys + other);
    let mut rows = vec![Row::new("Physical").value(one(phys)).note(format!("({} + {}) / 2 × {}", js::num(first.0), js::num(first.1), js::num(speed)))];
    if !rest.is_empty() { rows.push(Row::new("Other damage").value(one(other)).note(rest.iter().map(|r| format!("{}-{}", js::num(r.0), js::num(r.1))).collect::<Vec<_>>().join(" + "))) }
    rows.push(Row::new("Attacks a second").value(js::to_fixed(speed, 2)));
    rows.push(Row::new("At 20% quality").value(one(phys * 1.2 + other)).note("if it has none now: physical × 1.2").dim());
    Some(Card::new(format!("dps:{total}"), "Answer", format!("{total} DPS"), "Enter copies it", ICON).section(Section::rows(rows)).action(Action::copy("Copy", total)))
}

/// The share of experience kept, before what the game takes on top from level 95.
/// Areas over level 70 count as lower: 83 is 77.54.
fn counts_as(area: f64) -> f64 { if area > 70. { -0.03 * area * area + 5.17 * area - 144.9 } else { area } }
fn safe_range(level: f64) -> f64 { 3. + (level / 16.).floor() }
fn kept(level: f64, area: f64) -> f64 {
    let over = ((level - counts_as(area)).abs() - safe_range(level)).max(0.);
    if over == 0. { 1. } else { ((level + 5.) / (level + 5. + over.powf(2.5))).powf(1.5) }
}
/// "xp 92 t15", "xp 92 82".
fn xp(q: &str, poe2: bool) -> Option<Card> {
    let m = re!(r"^(?:xp|exp|experience) ([0-9]{1,3}) (?:(?:t|tier ?)([0-9]{1,2})|(?:area ?(?:level ?)?|al ?)?([0-9]{1,2}))$").captures(q)?;
    let n = |i: usize| m.get(i).and_then(|m| m.as_str().parse::<i32>().ok());
    let (level, tier) = (n(1)?, n(2));
    let (most, base) = if poe2 { (16, 64) } else { (17, 67) };
    if !(1..=100).contains(&level) || tier.is_some_and(|t| !(1..=most).contains(&t)) { return None }
    let area = tier.map_or_else(|| n(3), |t| Some(base + t)).filter(|a| (1..=90).contains(a))?;
    let place = tier.map_or(format!("area level {area}"), |t| format!("tier {t}"));
    let noted = |r: Row, note: Option<String>| Row { note, ..r };
    let icon = "fas fa-chart-line";
    if poe2 {
        let gap = level - area;
        let side = if gap > 0 { "over" } else { "under" };
        let short = if gap == 0 { "level with it".into() } else { format!("{} {side}", gap.abs()) };
        let long = if gap == 0 { "level with the area".into() } else { format!("{} {side} it", gap.abs()) };
        return Some(Card::new(format!("xp:poe2:{level}:{area}"), "Answer", format!("Level {level} in {place}"), format!("area level {area} · {short}"), icon)
            .section(Section::rows(vec![noted(Row::new("Area level").value(area.to_string()), tier.map(|t| format!("waystone tier {t}"))), Row::new("Your level").value(level.to_string()).note(long)]))
            .section(Section::line("PoE 2's experience penalty isn't published, so no percentage: the further over the area level you are, the less you get.")));
    }
    let share = |area: i32| format!("{}%", (kept(level as f64, area as f64) * 100. + 0.5).floor());
    let mut rows = vec![noted(Row::new("Area level").value(area.to_string()), tier.map(|t| format!("tier {t}")))];
    if area > 70 { rows.push(Row::new("Counts as").value(js::to_fixed(counts_as(area as f64), 1)).note("area levels over 70 count lower").dim()) }
    rows.push(Row::new("Safe range").value(format!("±{}", safe_range(level as f64))).note("3 + level / 16"));
    rows.extend(tier.into_iter().flat_map(|t| [t - 1, t + 1]).filter(|t| (1..=most).contains(t)).map(|t| Row::new(format!("In tier {t}")).value(share(base + t)).note(format!("area {}", base + t))));
    let place = if tier.is_some() { format!("{place} (area {area})") } else { place };
    Some(Card::new(format!("xp:poe1:{level}:{area}"), "Answer", format!("{} experience", share(area)), format!("level {level} · {place}"), icon)
        .section(Section::rows(rows))
        .section(Section::line(if level >= 95 { "From level 95 the game takes more on top of this; it isn't counted here." } else { "Your experience after the level gap, before deaths." })))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_sum_is_worked_out() {
        let unit = |w: &str| match w.to_lowercase().as_str() { "div" | "d" | "divine orb" => Some("Divine Orb".to_string()), "c" => Some("Chaos Orb".into()), _ => None };
        let price = |n: &str| Some(if n == "Divine Orb" { 200. } else { 1. });
        let sum = |t: &str| evaluate(t, &unit, &price).map(|r| (r.0, r.1));
        assert_eq!((sum("70x38"), sum("2^3^2"), sum("200 + 10%"), sum("-(2+3)*2"), sum("1,200 / 1,5")), (Some((2660., false)), Some((512., false)), Some((220.00000000000003, false)), Some((-10., false)), Some((800., false))));
        assert_eq!((sum("2 divine orb + 30c"), sum("50d / 1d"), sum("2k * 1c"), sum("400c / 2")), (Some((430., true)), Some((50., false)), Some((2000., true)), Some((200., true))));
        for not in ["50 div", "50", "5 + 1d", "1d * 1d", "3 / 0", "(2", "2 har", "10 / 1d", "20%", ""] { assert!(sum(not).is_none(), "{not}") }
        assert!(sum(&"(".repeat(5000)).is_none());
        assert_eq!((written(0.1 + 0.2, 6, false), written(1e15, 6, false), written(1.5e18, 2, true), written(0.00417, 2, false), written(-1234.567, 2, false)), ("0.3".into(), "1e+15".into(), "1500000000000000000".into(), "0.00417".into(), "-1,234.57".into()));
    }
}
