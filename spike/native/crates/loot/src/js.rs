//! JavaScript's own ways with numbers, text and sorting, where the filter's
//! bytes depend on them.

use crate::Str;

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

// ---- localeCompare

pub use woke_base::text::locale_cmp;

pub fn sort_locale(v: &mut [Str]) {
    v.sort_by(|a, b| locale_cmp(a, b));
}
