//! JavaScript's number and text rules, where today's app shows their result.

pub use woke_core::js::{number, parse_float, parse_int, round, sign, trim, truthy};

/// Digits after the point when `x` sits exactly halfway between two results.
fn is_tie(x: f64, dp: usize) -> bool {
    let long = format!("{:.*}", dp + 40, x.abs());
    let tail = &long[long.len() - 40..];
    tail.starts_with('5') && tail[1..].bytes().all(|b| b == b'0')
}

/// `x.toFixed(dp)`: a tie goes away from zero, where Rust goes to even.
pub fn to_fixed(x: f64, dp: usize) -> String {
    if !x.is_finite() || x.abs() >= 1e21 {
        return num(x);
    }
    let mut out = format!("{x:.dp$}");
    if is_tie(x, dp) {
        // One more digit is exact here, so nudge it past the half.
        let up = format!("{:.*}", dp + 1, x.abs());
        out = bump(&up[..up.len() - 1]);
        out = out.trim_end_matches('.').to_string();
        if x < 0.0 {
            out.insert(0, '-');
        }
    }
    // (-0.4).toFixed(0) is "-0", but (-0).toFixed(0) is "0".
    if x == 0.0 { out.trim_start_matches('-').to_string() } else { out }
}

/// Adds one to the last digit of a plain decimal.
fn bump(s: &str) -> String {
    let mut out: Vec<u8> = s.bytes().collect();
    for b in out.iter_mut().rev() {
        match *b {
            b'9' => *b = b'0',
            b'.' => {}
            _ => {
                *b += 1;
                return out.iter().map(|b| *b as char).collect();
            }
        }
    }
    let text: String = out.iter().map(|b| *b as char).collect();
    format!("1{text}")
}

/// `Number(x.toFixed(dp))`.
pub fn fixed(x: f64, dp: usize) -> f64 {
    to_fixed(x, dp).parse().unwrap_or(x)
}

/// `Number(x.toPrecision(digits))`.
pub fn precision(x: f64, digits: usize) -> f64 {
    if x == 0.0 || !x.is_finite() {
        return x;
    }
    let short = format!("{:.*e}", digits - 1, x);
    let long = format!("{:.*e}", digits + 39, x.abs());
    let mantissa = long.split('e').next().unwrap_or("");
    let tail = &mantissa[mantissa.len().saturating_sub(40)..];
    if tail.starts_with('5') && tail[1..].bytes().all(|b| b == b'0') {
        let exp = long.split('e').nth(1).unwrap_or("0");
        let up = bump(&mantissa[..mantissa.len() - 40]);
        let v: f64 = format!("{}e{exp}", up.trim_end_matches('.')).parse().unwrap_or(x);
        return if x < 0.0 { -v } else { v };
    }
    short.parse().unwrap_or(x)
}

/// `String(x)`.
pub fn num(x: f64) -> String {
    if x.is_nan() {
        return "NaN".into();
    }
    if x.is_infinite() {
        return if x > 0.0 { "Infinity".into() } else { "-Infinity".into() };
    }
    if x == 0.0 {
        return "0".into();
    }
    if x.abs() >= 1e21 || x.abs() < 1e-6 {
        let s = format!("{x:e}");
        return if s.contains("e-") { s } else { s.replace('e', "e+") };
    }
    format!("{x}")
}

/// `JSON.stringify(value)`.
pub fn json(v: &serde_json::Value) -> String {
    use serde_json::Value::*;
    match v {
        Number(n) => n.as_f64().map_or_else(|| n.to_string(), num),
        Array(a) => format!("[{}]", a.iter().map(json).collect::<Vec<_>>().join(",")),
        Object(o) => format!("{{{}}}", o.iter().map(|(k, v)| format!("{}:{}", serde_json::Value::from(k.as_str()), json(v))).collect::<Vec<_>>().join(",")),
        _ => v.to_string(),
    }
}

/// JavaScript cuts text between the two halves of an emoji without a word, and
/// writes the half as "\ud83d", which isn't a character to anybody else.
pub fn halves_out(s: &str) -> String {
    let b = s.as_bytes();
    let code = |at: usize| -> Option<u32> {
        if b.get(at..at + 2)? != b"\\u" { return None }
        u32::from_str_radix(s.get(at + 2..at + 6)?, 16).ok()
    };
    let (mut out, mut from, mut i) = (String::with_capacity(s.len()), 0, 0);
    while i < b.len() {
        if b[i] != b'\\' {
            i += 1;
            continue;
        }
        match code(i) {
            Some(0xd800..=0xdbff) if matches!(code(i + 6), Some(0xdc00..=0xdfff)) => i += 12,
            Some(0xd800..=0xdfff) => {
                out.push_str(&s[from..i]);
                out.push_str("\\ufffd");
                i += 6;
                from = i;
            }
            _ => i += 2,
        }
    }
    out.push_str(&s[from..]);
    out
}

/// `JSON.parse` of a file's or a page's message's bytes: whatever today's app
/// can read, this can. serde alone refuses a text cut in the middle of an emoji.
pub fn parse(bytes: &[u8]) -> Result<serde_json::Value, String> {
    serde_json::from_slice(bytes).or_else(|_| serde_json::from_str(&halves_out(&String::from_utf8_lossy(bytes)))).map_err(|e| e.to_string())
}

/// `String(value)` for a value from JSON, as a template string shows it.
pub fn text(v: &serde_json::Value) -> String {
    use serde_json::Value::*;
    match v {
        Null => "null".into(),
        Bool(b) => b.to_string(),
        Number(n) => n.as_f64().map(num).unwrap_or_default(),
        String(s) => s.clone(),
        Array(a) => a.iter().map(|v| if v.is_null() { std::string::String::new() } else { text(v) }).collect::<Vec<_>>().join(","),
        Object(_) => "[object Object]".into(),
    }
}

/// `x.toLocaleString('en-US')`: thousands commas, three decimals at most.
pub fn locale(x: f64) -> String {
    let s = to_fixed(x.abs(), 3);
    let (int, frac) = s.split_once('.').unwrap_or((&s, ""));
    let mut out = String::new();
    for (i, c) in int.chars().enumerate() {
        if i > 0 && (int.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    let frac = frac.trim_end_matches('0');
    if !frac.is_empty() {
        out.push('.');
        out.push_str(frac);
    }
    if x < 0.0 { format!("-{out}") } else { out }
}

pub fn encode_uri_component(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || b"-_.!~*'()".contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

pub fn base64(bytes: &[u8]) -> String {
    const ABC: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let n = chunk.iter().fold(0u32, |n, b| n << 8 | *b as u32) << (8 * (3 - chunk.len()));
        for i in 0..4 {
            if i <= chunk.len() {
                out.push(ABC[(n >> (18 - 6 * i) & 63) as usize] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}

/// Days since 1970 of a calendar date (Howard Hinnant's civil calendar).
pub fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    era * 146097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719468
}

pub fn civil_from_days(z: i64) -> (i64, i64, i64) {
    let z = z + 719468;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + i64::from(m <= 2), m, doy - (153 * mp + 2) / 5 + 1)
}

pub fn date_utc(y: i64, m: i64, d: i64, h: i64) -> f64 {
    ((days_from_civil(y, m, d) * 24 + h) * 3_600_000) as f64
}

/// `Date.parse` for the ISO times the sites send. A date alone is UTC; a time
/// with no zone is read as UTC too (the sites always send one).
pub fn date_parse(s: &str) -> Option<f64> {
    let s = s.trim();
    let (date, time) = match s.split_once(['T', ' ']) {
        Some((d, t)) => (d, t),
        None => (s, ""),
    };
    let mut parts = date.split('-');
    let y: i64 = parts.next().filter(|p| p.len() == 4)?.parse().ok()?;
    let m: i64 = parts.next()?.parse().ok()?;
    let d: i64 = parts.next().map_or(Some(1), |p| p.parse().ok())?;
    if parts.next().is_some() || !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return None;
    }
    let mut ms = days_from_civil(y, m, d) as f64 * 86_400_000.0;
    if !time.is_empty() {
        let zone_at = time.find(['Z', 'z', '+', '-']).unwrap_or(time.len());
        let (clock, zone) = time.split_at(zone_at);
        let mut c = clock.split(':');
        let h: f64 = c.next()?.parse().ok()?;
        let min: f64 = c.next()?.parse().ok()?;
        let (sec, part) = c.next().map_or(("0", ""), |s| s.split_once('.').unwrap_or((s, "")));
        let sec: f64 = sec.parse().ok()?;
        // Digits, not a fraction of a second: 1.001 * 1000 is a hair under 1001.
        let part: f64 = format!("{part:0<3}").get(..3)?.parse().ok()?;
        ms += h * 3_600_000.0 + min * 60_000.0 + sec * 1000.0 + part;
        if zone.len() > 1 {
            let digits: String = zone[1..].chars().filter(char::is_ascii_digit).collect();
            let hh: f64 = digits.get(..2)?.parse().ok()?;
            let mm: f64 = digits.get(2..4).map_or(Some(0.0), |p| p.parse().ok())?;
            let off = hh * 3_600_000.0 + mm * 60_000.0;
            ms += if zone.starts_with('-') { off } else { -off };
        }
    }
    Some(ms)
}

/// Luxon's `toRelative({ style: 'short' })` in English: "5 min. ago".
/// Months and years count in UTC here, in the PC's own zone there.
pub fn relative_date(at: f64, now: f64) -> String {
    let past = at <= now;
    let (from, to) = if past { (at, now) } else { (now, at) };
    let months = months_between(from, to);
    let ms = to - from;
    let (n, one, many) = if months >= 12 {
        (months / 12, "yr.", "yr.")
    } else if months >= 1 {
        (months, "mo.", "mo.")
    } else if ms >= 86_400_000.0 {
        ((ms / 86_400_000.0) as i64, "day", "days")
    } else if ms >= 3_600_000.0 {
        ((ms / 3_600_000.0) as i64, "hr.", "hr.")
    } else if ms >= 60_000.0 {
        ((ms / 60_000.0) as i64, "min.", "min.")
    } else {
        ((ms / 1000.0) as i64, "sec.", "sec.")
    };
    let unit = if n == 1 { one } else { many };
    if past { format!("{n} {unit} ago") } else { format!("in {n} {unit}") }
}

fn months_between(from: f64, to: f64) -> i64 {
    let split = |t: f64| {
        let days = (t / 86_400_000.0).floor();
        let (y, m, d) = civil_from_days(days as i64);
        (y * 12 + m - 1, d, t - days * 86_400_000.0)
    };
    let (m1, d1, t1) = split(from);
    let (m2, d2, t2) = split(to);
    let last = |m: i64| {
        let (y, mo) = (m.div_euclid(12), m.rem_euclid(12) + 1);
        let (ny, nm) = if mo == 12 { (y + 1, 1) } else { (y, mo + 1) };
        days_from_civil(ny, nm, 1) - days_from_civil(y, mo, 1)
    };
    // 31 January plus a month is 28 February.
    let day = d1.min(last(m2));
    if (d2, t2) < (day, t1) && !(d2 == day && t2 >= t1) { m2 - m1 - 1 } else { m2 - m1 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_as_javascript() {
        assert_eq!(to_fixed(0.5, 0), "1");
        assert_eq!(to_fixed(2.5, 0), "3");
        assert_eq!(to_fixed(-2.5, 0), "-3");
        assert_eq!(to_fixed(1.005, 2), "1.00");
        assert_eq!(to_fixed(0.125, 2), "0.13");
        assert_eq!(to_fixed(9.5, 0), "10");
        assert_eq!(to_fixed(-0.4, 0), "-0");
        assert_eq!(precision(12.5, 2), 13.0);
        assert_eq!(precision(1234.0, 2), 1200.0);
        assert_eq!(precision(0.012345, 3), 0.0123);
        assert_eq!(num(1e21), "1e+21");
        assert_eq!(num(1.5e-7), "1.5e-7");
        assert_eq!(num(100.0), "100");
        assert_eq!(locale(1234567.5), "1,234,567.5");
        assert_eq!(base64(b"ab"), "YWI=");
        assert_eq!(encode_uri_component("a b/é"), "a%20b%2F%C3%A9");
    }

    #[test]
    fn dates() {
        assert_eq!(date_parse("2026-12-11T19:00:00Z"), Some(date_utc(2026, 12, 11, 19)));
        assert_eq!(date_parse("2026-12-11T19:00:00+02:00"), Some(date_utc(2026, 12, 11, 17)));
        assert_eq!(date_parse("nope"), None);
        let at = date_utc(2026, 12, 20, 6);
        for n in 0..1000 { assert_eq!(date_parse(&format!("2026-12-20T06:00:01.{n:03}Z")), Some(at + 1000. + f64::from(n))) }
        for (s, ms) in [("01.5Z", 1500.), ("01.05+00:00", 1050.), ("01.1239Z", 1123.), ("01", 1000.)] { assert_eq!(date_parse(&format!("2026-12-20T06:00:{s}")), Some(at + ms)) }
        let now = date_utc(2026, 3, 1, 0);
        assert_eq!(relative_date(now - 5.0 * 60_000.0, now), "5 min. ago");
        assert_eq!(relative_date(now - 86_400_000.0, now), "1 day ago");
        assert_eq!(relative_date(date_utc(2026, 1, 31, 0), now), "1 mo. ago");
        assert_eq!(relative_date(now, now), "0 sec. ago");
    }
}
