//! JavaScript's number rules, where the ported code leans on them: `parseInt`,
//! `Number()`, NaN in `Math.max`, and how `JSON.stringify` writes a number.

use serde::{Serialize, Serializer};

/// JavaScript's whitespace (`\s`, `trim`).
pub fn is_space(c: char) -> bool {
    (c.is_whitespace() && c != '\u{85}') || c == '\u{feff}'
}

pub fn trim(s: &str) -> &str {
    s.trim_matches(is_space)
}

fn digits(s: &str) -> usize {
    s.bytes().take_while(u8::is_ascii_digit).count()
}

/// `parseInt(s, 10)`.
pub fn parse_int(s: &str) -> f64 {
    let s = s.trim_start_matches(is_space);
    let sign = usize::from(s.starts_with(['+', '-']));
    let n = digits(&s[sign..]);
    if n == 0 { f64::NAN } else { s[..sign + n].parse().unwrap_or(f64::NAN) }
}

/// `parseFloat(s)`, without "Infinity" and exponents, which no item text has.
pub fn parse_float(s: &str) -> f64 {
    let s = s.trim_start_matches(is_space);
    let sign = usize::from(s.starts_with(['+', '-']));
    let whole = digits(&s[sign..]);
    let mut end = sign + whole;
    if s[end..].starts_with('.') {
        let fraction = digits(&s[end + 1..]);
        if whole + fraction == 0 {
            return f64::NAN;
        }
        end += 1 + fraction;
    }
    s[..end].parse().unwrap_or(f64::NAN)
}

/// `Number(s)` for decimal text.
pub fn number(s: &str) -> f64 {
    let s = trim(s);
    if s.is_empty() {
        return 0.0;
    }
    // Rust also reads "inf" and "nan".
    if s.bytes().all(|b| b.is_ascii_digit() || matches!(b, b'+' | b'-' | b'.' | b'e' | b'E')) {
        s.parse().unwrap_or(f64::NAN)
    } else {
        f64::NAN
    }
}

/// `Math.max(a, b)`: NaN if either is.
pub fn max(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() { f64::NAN } else { a.max(b) }
}

/// `Math.min(a, b)`: NaN if either is.
pub fn min(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() { f64::NAN } else { a.min(b) }
}

/// `Math.round(x)`: halves go up.
pub fn round(x: f64) -> f64 {
    let floor = x.floor();
    if x - floor >= 0.5 { floor + 1.0 } else { floor }
}

/// `Math.sign(x)`, with both zeros equal.
pub fn sign(x: f64) -> f64 {
    if x == 0.0 { 0.0 } else { x.signum() }
}

/// `if (x)` for an optional number: there, and neither 0 nor NaN.
pub fn truthy(x: Option<f64>) -> Option<f64> {
    x.filter(|&x| x != 0.0 && !x.is_nan())
}

/// `if (s)` for an optional text: there, and not empty.
pub fn filled(s: Option<&str>) -> Option<&str> {
    s.filter(|s| !s.is_empty())
}

/// Writes a number as `JSON.stringify` does: 1 not 1.0, NaN as null.
pub fn ser_num<S: Serializer>(x: &f64, s: S) -> Result<S::Ok, S::Error> {
    if x.fract() == 0.0 && x.abs() < 9e15 {
        s.serialize_i64(*x as i64)
    } else {
        s.serialize_f64(*x)
    }
}

struct Num(f64);
impl Serialize for Num {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        ser_num(&self.0, s)
    }
}

pub fn ser_opt<S: Serializer>(x: &Option<f64>, s: S) -> Result<S::Ok, S::Error> {
    x.map(Num).serialize(s)
}

pub fn ser_slice<S: Serializer>(x: &[f64], s: S) -> Result<S::Ok, S::Error> {
    s.collect_seq(x.iter().map(|&x| Num(x)))
}

pub fn ser_pair<S: Serializer>(x: &[f64; 2], s: S) -> Result<S::Ok, S::Error> {
    ser_slice(x, s)
}

pub fn ser_opt_pair<S: Serializer>(x: &Option<[f64; 2]>, s: S) -> Result<S::Ok, S::Error> {
    x.map(|x| x.map(Num)).serialize(s)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_read_as_in_javascript() {
        assert_eq!(parse_int("+20% (augmented)"), 20.0);
        assert_eq!(parse_int(" 7x"), 7.0);
        assert!(parse_int("x7").is_nan());
        assert_eq!(parse_float("6.50% (augmented)"), 6.5);
        assert_eq!(parse_float("1.45"), 1.45);
        assert_eq!(number(""), 0.0);
        assert_eq!(number(" 5 "), 5.0);
        assert!(number("5 (Max)").is_nan());
        assert!(number("inf").is_nan());
        assert_eq!(round(-0.5), 0.0);
        assert_eq!(round(2.5), 3.0);
        assert!(max(f64::NAN, 46.0).is_nan());
    }
}
