//! Names in the order `localeCompare` gives them: spaces and signs, digits, letters;
//! accents only when the rest is the same, and small before capital last of all.
//! For Latin letters; others go by their code, after these.
use std::cmp::Ordering;

const SIGNS: &str = "_-–—,;:!?.'\"()[]{}@*/\\&#%`´^¯¨°©®+±÷×<=>|~$";
/// By weight: acute, grave, breve, circumflex, caron, ring, diaeresis, double acute, tilde, dot, stroke, cedilla, ogonek, macron.
const ACCENTS: [(&str, &str); 14] = [
    ("áćéíĺńóŕśúýź", "aceilnorsuyz"), ("àèìòù", "aeiou"), ("ăĕğĭŏŭ", "aegiou"), ("âĉêĝĥîĵôŝûŵŷ", "aceghijosuwy"), ("čďěňřšťž", "cdenrstz"), ("åů", "au"), ("äëïöüÿ", "aeiouy"),
    ("őű", "ou"), ("ãĩñõũ", "ainou"), ("ċėġż", "cegz"), ("ø", "o"), ("çģķļņŗşţ", "cgklnrst"), ("ąęįų", "aeiu"), ("āēīōū", "aeiou"),
];

const SYMBOL: u32 = 1 << 24;

/// A letter's place, its accent, and whether it's a capital.
fn weigh(c: char) -> Option<(u32, u8, bool)> {
    if c == '\u{feff}' || c.is_control() && !matches!(c, '\t' | '\n' | '\r') { return None }
    if c.is_whitespace() { return Some((1, 0, false)) }
    // Curly quotes are the straight ones' but for a tie.
    if let Some((with, nth)) = [('‘', '\'', 1), ('’', '\'', 2), ('“', '"', 1), ('”', '"', 2)].iter().find(|q| q.0 == c).map(|q| (q.1, q.2)) { return weigh(with).map(|w| (w.0, nth, false)) }
    if let Some(i) = SIGNS.chars().position(|s| s == c) { return Some((2 + i as u32, 0, false)) }
    if c.is_ascii_digit() { return Some((500 + c as u32, 0, false)) }
    let small = c.to_lowercase().next().unwrap_or(c);
    let capital = small != c;
    if small.is_ascii() { return Some((1000 + small as u32, 0, capital)) }
    for (nth, (with, bare)) in ACCENTS.iter().enumerate() {
        if let Some(i) = with.chars().position(|w| w == small) { return bare.chars().nth(i).map(|b| (1000 + b as u32, nth as u8 + 1, capital)) }
    }
    // An emoji: after the signs, before the digits.
    if !small.is_alphanumeric() { return Some((SYMBOL + small as u32, 0, false)) }
    Some((2000 + small as u32, 0, capital))
}

fn weights(text: &str, numbers: bool) -> Vec<(Vec<u32>, u8, bool)> {
    let mut out = vec![];
    let mut rest = text.chars().peekable();
    while let Some(c) = rest.next() {
        if !(numbers && c.is_ascii_digit()) { out.extend(weigh(c).map(|(p, a, up)| (if p >= SYMBOL { vec![499, p] } else { vec![p] }, a, up))); continue }
        // As one number: the longer is the bigger, without the zeros in front.
        let mut run = vec![c as u32];
        while let Some(d) = rest.next_if(char::is_ascii_digit) { run.push(d as u32) }
        let from = run.iter().position(|d| *d != '0' as u32).unwrap_or(run.len() - 1);
        out.push(([500, (run.len() - from) as u32].into_iter().chain(run[from..].iter().copied()).collect(), 0, false));
    }
    out
}
fn compare(a: &str, b: &str, numbers: bool) -> Ordering {
    let (a, b) = (weights(a, numbers), weights(b, numbers));
    a.iter().map(|w| &w.0).cmp(b.iter().map(|w| &w.0)).then_with(|| a.iter().map(|w| w.1).cmp(b.iter().map(|w| w.1))).then_with(|| a.iter().map(|w| w.2).cmp(b.iter().map(|w| w.2)))
}
pub fn by_name(a: &str, b: &str) -> Ordering { compare(a, b, false) }
/// "Tier 9" before "Tier 10".
pub fn by_name_and_number(a: &str, b: &str) -> Ordering { compare(a, b, true) }
