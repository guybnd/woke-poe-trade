//! A search as the game's box takes it, and what is said of it.
use crate::starters::{most, patch};
use woke_base::text::{is_space, trim, utf16};

/// From this length on a row has a thin meter.
const METER_FROM: usize = 200;

/// What is between the quotes of one quoted term.
fn quoted(t: &str) -> Option<&str> { t.strip_prefix('"')?.strip_suffix('"').filter(|t| !t.contains('"')) }
/// It's one term, quoted or a word, so it can be turned into "without it".
pub fn can_negate(text: &str) -> bool {
    let t = trim(text);
    quoted(t).is_some() || !(t.is_empty() || t.contains(|c: char| c == '"' || is_space(c)))
}
/// What goes into the search box.
pub fn in_game(text: &str, negate: bool) -> String {
    if !negate || !can_negate(text) { return text.into() }
    let t = trim(text);
    let inner = quoted(t).unwrap_or(t);
    if inner.starts_with('!') { format!("\"{inner}\"") } else { format!("\"!{inner}\"") }
}

/// Slips that the game reads otherwise than they were meant.
pub fn slips(text: &str) -> Vec<&'static str> {
    let parts: Vec<&str> = text.split('"').collect();
    let mut out = vec![];
    if parts.len() % 2 == 0 { out.push("Unbalanced quote: the game reads everything after it as one term.") }
    // Every second part is quoted; the last one has no quote after it.
    if parts[..parts.len() - 1].iter().skip(1).step_by(2).any(|t| trim(t) != *t) { out.push("A quoted term starts or ends with a space, which the game searches for too.") }
    let (mut spaces, mut after) = (0, false);
    for c in text.chars() {
        if c == ' ' { spaces += 1; continue }
        if after && spaces > 1 && !is_space(c) { out.push("Two spaces in a row: one is enough between terms."); break }
        (spaces, after) = (0, !is_space(c));
    }
    out
}

/// What a row shows of its search.
#[derive(Clone, Debug, PartialEq)]
pub struct Marks {
    /// The patch it was saved in, when that isn't the game's.
    pub old: Option<String>,
    pub length: usize,
    pub too_long: bool,
    /// How full the game's box is, 0 to 1; none for a short one.
    pub meter: Option<f32>,
}
/// `typed`: as it goes into the box.
pub fn marks(typed: &str, saved_in: Option<&str>) -> Marks {
    let length = utf16(typed);
    Marks {
        old: saved_in.filter(|p| !p.is_empty() && *p != patch()).map(Into::into), length, too_long: length > most(),
        meter: (length >= METER_FROM).then(|| (length as f32 / most() as f32).min(1.)),
    }
}
/// "a, b": the words between the commas.
pub fn tags(typed: &str) -> Vec<String> { typed.split(',').map(trim).filter(|t| !t.is_empty()).map(Into::into).collect() }
