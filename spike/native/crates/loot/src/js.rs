//! JavaScript's own ways with numbers, text and sorting, where the filter's
//! bytes depend on them.

use crate::Str;
use std::cmp::Ordering;
pub use woke_base::text::{base36, utf16 as len};
pub use woke_net::js::{fixed, precision, round};

/// `String(n)`.
pub fn num(n: f64) -> Str {
    if n == n.trunc() && n.abs() < 1e15 {
        // -0 prints as 0.
        return Str::from((n as i64).to_string());
    }
    Str::from(ryu_js::Buffer::new().format(n))
}

/// `Number(text)` for what a filter holds. NaN when it isn't a number.
pub fn number(s: &str) -> f64 {
    let s = s.trim();
    if s.is_empty() {
        return 0.0;
    }
    if s == "Infinity" || s == "+Infinity" {
        return f64::INFINITY;
    }
    if s == "-Infinity" {
        return f64::NEG_INFINITY;
    }
    if !s.bytes().all(|b| b.is_ascii_digit() || matches!(b, b'+' | b'-' | b'.' | b'e' | b'E')) {
        return f64::NAN;
    }
    s.parse().unwrap_or(f64::NAN)
}

/// The fdlibm code V8 uses too. For whole exponents V8's last digit can differ;
/// the app only uses those rounded.
pub fn pow(x: f64, y: f64) -> f64 {
    libm::pow(x, y)
}

pub fn log2(x: f64) -> f64 {
    libm::log2(x)
}

/// The app's short text hash (djb2 over UTF-16 units).
pub fn hash(text: &str) -> u32 {
    text.encode_utf16().fold(5381u32, |h, c| h.wrapping_shl(5).wrapping_add(h).wrapping_add(c as u32))
}

/// Plain `.sort()`: UTF-16 order, which is byte order for the names we have
/// (nothing above U+FFFF).
pub fn sort(v: &mut [Str]) {
    v.sort();
}

/// Keeps the first of each, in order: `[...new Set(v)]`.
pub fn unique(v: impl IntoIterator<Item = Str>) -> Vec<Str> {
    let mut seen = std::collections::HashSet::new();
    v.into_iter().filter(|x| seen.insert(x.clone())).collect()
}

// ---- localeCompare -----------------------------------------------------------
// ICU's root order for the characters item names use: spaces and marks before
// digits before letters, accents only as a tie-break, then lower before upper.

fn primary(c: char) -> (u16, u8, u8) {
    let (base, accent) = match c {
        'ö' => ('o', 1),
        'Ö' => ('O', 1),
        'ó' => ('o', 2),
        'á' => ('a', 4),
        'é' => ('e', 1),
        'è' => ('e', 2),
        'ä' => ('a', 1),
        'ü' => ('u', 1),
        'û' => ('u', 2),
        'í' => ('i', 1),
        'ñ' => ('n', 1),
        'â' => ('a', 2),
        'ā' => ('a', 3),
        _ => (c, 0),
    };
    const MARKS: &str = "\t\n\r _-–—,;:!?.'‘’\"“”()[]{}@*/\\&#%`´^¯¨°©®+±÷×<=>|~$";
    let p = if base.is_ascii_alphabetic() {
        1000 + (base.to_ascii_lowercase() as u16)
    } else if base.is_ascii_digit() {
        500 + base as u16
    } else if let Some(i) = MARKS.chars().position(|m| m == base) {
        i as u16 + 1
    } else {
        2000u16.saturating_add((base as u32).min(60000) as u16)
    };
    (p, accent, base.is_ascii_uppercase() as u8)
}

pub fn locale_cmp(a: &str, b: &str) -> Ordering {
    let by = |pick: fn((u16, u8, u8)) -> u16| a.chars().map(|c| pick(primary(c))).cmp(b.chars().map(|c| pick(primary(c))));
    by(|k| k.0).then_with(|| by(|k| k.1 as u16)).then_with(|| by(|k| k.2 as u16))
}

pub fn sort_locale(v: &mut [Str]) {
    v.sort_by(|a, b| locale_cmp(a, b));
}
