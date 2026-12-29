//! The clock, and dates in UTC.
use std::time::{SystemTime, UNIX_EPOCH};

const DAY: i64 = 86_400_000;

/// `Date.now()`.
pub fn now_ms() -> i64 { SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as i64) }

/// How long ago, from its milliseconds: "just now", "4m", "2h", "3d".
pub fn ago(ms: i64) -> String {
    match ms.max(0) / 60_000 {
        0 => "just now".into(),
        m if m < 60 => format!("{m}m"),
        m if m < 1440 => format!("{}h", m / 60),
        m => format!("{}d", m / 1440),
    }
}

/// Days since 1970 of a calendar date (Howard Hinnant's civil calendar).
pub fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719_468
}
/// And back: year, month, day.
pub fn civil_from_days(days: i64) -> (i64, i64, i64) {
    let z = days + 719_468;
    let (era, doe) = (z.div_euclid(146_097), z.rem_euclid(146_097));
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + i64::from(m <= 2), m, doy - (153 * mp + 2) / 5 + 1)
}

pub const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
/// "Thu" for 0, the first day of 1970: from the days since then.
pub fn weekday(days: i64) -> &'static str { ["Thu", "Fri", "Sat", "Sun", "Mon", "Tue", "Wed"][days.rem_euclid(7) as usize] }

// How long something took. Each tool rounds its own way before it.

/// "4:05", or "1:04:05" past an hour, from whole seconds.
pub fn clock(seconds: i64) -> String {
    let (h, m, s) = (seconds / 3600, seconds % 3600 / 60, seconds % 60);
    if h > 0 { format!("{h}:{m:02}:{s:02}") } else { format!("{m}:{s:02}") }
}
/// "45m", "2h 05m", to the nearest minute.
pub fn span(ms: f64) -> String {
    let m = (ms.max(0.) / 60_000. + 0.5).floor() as i64;
    if m < 60 { format!("{m}m") } else { format!("{}h {:02}m", m / 60, m % 60) }
}

/// "2026-11-17": the UTC day, as `toISOString` starts.
pub fn utc_date(ms: f64) -> String {
    let (y, m, d) = civil_from_days((ms / DAY as f64).floor() as i64);
    format!("{y:04}-{m:02}-{d:02}")
}
/// `new Date(ms).toISOString()`.
pub fn iso(ms: i64) -> String {
    let ((y, m, d), t) = (civil_from_days(ms.div_euclid(DAY)), ms.rem_euclid(DAY));
    format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}.{:03}Z", t / 3_600_000, t / 60_000 % 60, t / 1000 % 60, t % 1000)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dates_as_javascript_writes_them() {
        for (ms, text) in [(0, "1970-01-01T00:00:00.000Z"), (-1, "1969-12-31T23:59:59.999Z"), (951_782_400_000, "2000-02-29T00:00:00.000Z"), (1_798_095_966_123, "2026-12-24T07:06:06.123Z"), (1_709_208_000_000, "2024-02-29T12:00:00.000Z")] {
            assert_eq!(iso(ms), text);
            assert_eq!(utc_date(ms as f64), text[..10]);
        }
    }
    #[test]
    fn times_in_words() {
        assert_eq!([0, 65, 3599, 3600, 3845].map(clock), ["0:00", "1:05", "59:59", "1:00:00", "1:04:05"]);
        assert_eq!([-5., 29_999., 30_000., 3_569_999., 3_570_000., 7_500_000.].map(span), ["0m", "0m", "1m", "59m", "1h 00m", "2h 05m"]);
        assert_eq!((weekday(0), weekday(3), weekday(-1), weekday(days_from_civil(2026, 12, 27))), ("Thu", "Sun", "Wed", "Sun"));
    }
    #[test]
    fn a_day_there_and_back() {
        // A year's first and last day, a leap day, a century without one and one with, before 1970, and far ones.
        for z in [0, 20_453, 20_818, 19_782, 19_783, 47_540, 47_541, 11_016, -1, -25_509, -800_000, 800_000] { let (y, m, d) = civil_from_days(z); assert_eq!(days_from_civil(y, m, d), z) }
    }
}
