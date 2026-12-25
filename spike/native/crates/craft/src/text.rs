//! A mod's line: its wording, its ranges and its numbers.
use regex::{Captures, Regex};
use std::sync::LazyLock;
use woke_base::num::round;
use woke_net::js::{num, to_fixed};

macro_rules! re { ($text:expr) => {{ static R: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| regex::Regex::new($text).expect("a pattern")); &*R }} }
pub(crate) use re;

pub(crate) fn n(s: &str) -> f64 { s.parse().unwrap_or(f64::NAN) }
pub(crate) fn decimals(s: &str) -> usize { s.split('.').nth(1).map_or(0, str::len) }
/// "(10-20)": its two ends as written.
pub(crate) static RANGE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\((-?[0-9.]+)-(-?[0-9.]+)\)").expect("a pattern"));

/// "+(76-95) to Armour" and "(-10--5)% reduced Cost": "# to Armour", "#% reduced Cost".
pub fn template(text: &str) -> String { re!(r"\+?\(-?[0-9.]+--?[0-9.]+\)|[+-]?[0-9]+(?:\.[0-9]+)?").replace_all(text, "#").into_owned() }
/// "106(85-109)%": "106%".
pub fn no_range(line: &str) -> String { re!(r"([0-9])\(-?[0-9.]+--?[0-9.]+\)").replace_all(line, "$1").into_owned() }
/// An item's line without its range or marker: "151(135-154)% increased X (rune)" is "151% increased X".
pub fn clean(line: &str) -> String { no_range(&re!(r" \((?:desecrated|fractured|crafted|rune|implicit|enchant|augmented)\)$").replace(line, "")) }
/// An item's line worded as the data's: "+70(70-86) to Armour (desecrated)" is "# to Armour".
pub fn wording(line: &str) -> String { template(&clean(line)) }

/// Every range a number in it, with as many decimals.
pub fn roll(text: &str, rnd: super::Random) -> String {
    RANGE.replace_all(text, |c: &Captures| {
        let (lo, hi) = (n(&c[1]), n(&c[2]));
        let dp = decimals(&c[1]).max(decimals(&c[2]));
        if dp == 0 { return num(lo.min(hi) + (rnd() * ((hi - lo).abs() + 1.)).floor()) }
        let f = 10f64.powi(dp as i32);
        num(round((lo.min(hi) + rnd() * (hi - lo).abs()) * f) / f)
    }).into_owned()
}
/// The same with each range kept behind its number, as an advanced copy has it: "+10(6-10)% to X".
pub fn roll_keep(text: &str, rnd: super::Random) -> String { RANGE.replace_all(text, |c: &Captures| format!("{}{}", roll(&c[0], rnd), &c[0])).into_owned() }

/// A line's numbers, without its ranges: "Adds 12(1-12) to 221(202-234)" is 12 and 221.
pub(crate) fn rolled(line: &str) -> Vec<f64> {
    let bare = re!(r"\(-?[0-9.]+--?[0-9.]+\)").replace_all(line, "");
    re!(r"-?[0-9]+(?:\.[0-9]+)?").find_iter(&bare).map(|m| n(m.as_str())).collect()
}
/// The data's ranges; a fixed number is one of a single value.
pub(crate) fn ranges(text: &str) -> Vec<(f64, f64)> {
    re!(r"\((-?[0-9.]+)-(-?[0-9.]+)\)|(-?[0-9]+(?:\.[0-9]+)?)").captures_iter(text).map(|c| match c.get(3) {
        Some(v) => (n(v.as_str()), n(v.as_str())),
        None => { let (a, b) = (n(&c[1]), n(&c[2])); (a.min(b), a.max(b)) }
    }).collect()
}

/// A chance as Craft writes it: "24%", "3.1%", "<0.1%".
pub fn pct(p: f64) -> String {
    let v = p * 100.;
    if v >= 10. { format!("{}%", to_fixed(v, 0)) } else if v >= 0.1 { format!("{}%", to_fixed(v, 1)) } else if v > 0. { "<0.1%".into() } else { "0%".into() }
}
/// "1 mark", "2 marks".
pub(crate) fn s(n: usize) -> &'static str { if n == 1 { "" } else { "s" } }
