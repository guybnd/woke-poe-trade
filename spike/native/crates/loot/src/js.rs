//! JavaScript's own ways with numbers, text and sorting, where the filter's
//! bytes depend on them.

use crate::Str;
use std::cmp::Ordering;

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

/// `Math.round`: halves go up.
pub fn round(n: f64) -> f64 {
    let f = n.floor();
    if n - f >= 0.5 { f + 1.0 } else { f }
}

/// Decimal digits of `n`, rounded half up at `keep` digits after the first
/// (toPrecision) as JS does; Rust's own formatting rounds halves to even.
pub fn precision(n: f64, p: usize) -> f64 {
    if n == 0.0 || !n.is_finite() {
        return n;
    }
    let full = format!("{:.60e}", n.abs());
    let (mantissa, exp) = full.split_once('e').unwrap();
    let digits: Vec<u8> = mantissa.bytes().filter(|b| *b != b'.').map(|b| b - b'0').collect();
    let mut kept = digits[..p].to_vec();
    let mut exp: i32 = exp.parse().unwrap();
    if digits[p] >= 5 {
        let mut i = p;
        loop {
            if i == 0 {
                kept.insert(0, 1);
                exp += 1;
                break;
            }
            i -= 1;
            if kept[i] == 9 {
                kept[i] = 0;
            } else {
                kept[i] += 1;
                break;
            }
        }
    }
    let text: String = kept.iter().map(|d| (d + b'0') as char).collect();
    let v: f64 = format!("{}.{}e{exp}", &text[..1], &text[1..]).parse().unwrap();
    if n < 0.0 { -v } else { v }
}

/// `Number(n.toFixed(places))`.
pub fn fixed(n: f64, places: usize) -> f64 {
    let full = format!("{:.*}", places + 60, n.abs());
    let cut = full.len() - 60;
    let mut kept: Vec<u8> = full.as_bytes()[..cut].to_vec();
    if full.as_bytes()[cut] >= b'5' {
        let mut i = kept.len();
        loop {
            if i == 0 {
                kept.insert(0, b'1');
                break;
            }
            i -= 1;
            match kept[i] {
                b'.' => {}
                b'9' => kept[i] = b'0',
                _ => {
                    kept[i] += 1;
                    break;
                }
            }
        }
    }
    let v: f64 = String::from_utf8(kept).unwrap().parse().unwrap();
    if n < 0.0 { -v } else { v }
}

/// The fdlibm code V8 uses too. For whole exponents V8's last digit can differ;
/// the app only uses those rounded.
pub fn pow(x: f64, y: f64) -> f64 {
    libm::pow(x, y)
}

pub fn log2(x: f64) -> f64 {
    libm::log2(x)
}

/// `>>> 0).toString(36)`.
pub fn base36(mut n: u32) -> String {
    let mut out = Vec::new();
    loop {
        out.push(b"0123456789abcdefghijklmnopqrstuvwxyz"[(n % 36) as usize]);
        n /= 36;
        if n == 0 {
            break;
        }
    }
    out.reverse();
    String::from_utf8(out).unwrap()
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

/// `text.length`: UTF-16 units.
pub fn len(s: &str) -> usize {
    s.encode_utf16().count()
}
