//! `new Date(y, m, d, h, min, s).getTime()`: a time on the PC's own clock.
//! Game log lines carry no zone, so every line's time goes through here: one
//! copy, for whoever reads the log. Not in crates/base, which has no Windows calls.
use std::cell::Cell;
use woke_base::time::{MONTHS, civil_from_days, days_from_civil};

const MIN: i64 = 60;
const DAY: i64 = 86_400;

/// Seconds the PC's clock is ahead of UTC at a UTC time.
#[cfg(unix)]
fn offset_at(utc: i64) -> i64 {
    let mut tm: libc::tm = unsafe { std::mem::zeroed() };
    unsafe { libc::localtime_r(&(utc as libc::time_t), &mut tm) };
    tm.tm_gmtoff as i64
}

#[cfg(windows)]
fn offset_at(utc: i64) -> i64 {
    use windows_sys::Win32::Foundation::{FILETIME, SYSTEMTIME};
    use windows_sys::Win32::System::Time::{FileTimeToSystemTime, SystemTimeToFileTime, SystemTimeToTzSpecificLocalTimeEx};
    const TO_1601: i64 = 11_644_473_600;
    let ticks = ((utc + TO_1601).max(0) * 10_000_000) as u64;
    let at = FILETIME { dwLowDateTime: ticks as u32, dwHighDateTime: (ticks >> 32) as u32 };
    unsafe {
        let (mut there, mut here, mut back): (SYSTEMTIME, SYSTEMTIME, FILETIME) = std::mem::zeroed();
        // The rules of that year, not of this one.
        if FileTimeToSystemTime(&at, &mut there) == 0
            || SystemTimeToTzSpecificLocalTimeEx(std::ptr::null(), &there, &mut here) == 0
            || SystemTimeToFileTime(&here, &mut back) == 0
        {
            return 0;
        }
        let local = (back.dwHighDateTime as u64) << 32 | back.dwLowDateTime as u64;
        (local as i64 - ticks as i64) / 10_000_000
    }
}

/// The offset of a local time. When the clock goes back and a time comes twice,
/// the first; when it jumps over one, the offset from before the jump.
fn offset_of(local: i64) -> i64 {
    let before = offset_at(local - DAY - offset_at(local - DAY));
    let after = offset_at(local + DAY - offset_at(local + DAY));
    if before == after || offset_at(local - before) == before || offset_at(local - after) != after { before } else { after }
}

/// Milliseconds since 1970.
pub fn local_ms(y: i64, m: i64, d: i64, h: i64, min: i64, s: i64) -> i64 {
    // Neighbouring lines share a quarter of an hour, and no clock changes
    // inside one.
    thread_local!(static LAST: Cell<(i64, i64)> = const { Cell::new((i64::MIN, 0)) });
    let y = if y < 100 { y + 1900 } else { y };
    // Months past 12 run into the next year, as in JavaScript.
    let (y, m) = (y + (m - 1).div_euclid(12), (m - 1).rem_euclid(12) + 1);
    let local = days_from_civil(y, m, d) * DAY + h * 3600 + min * MIN + s;
    let quarter = local.div_euclid(15 * MIN);
    let (last, offset) = LAST.get();
    let offset = if last == quarter { offset } else { offset_of(local) };
    LAST.set((quarter, offset));
    (local - offset) * 1000
}

/// Year, month and day on the PC's clock.
pub fn local_date(ms: i64) -> (i64, i64, i64) {
    let s = ms.div_euclid(1000);
    civil_from_days((s + offset_at(s)).div_euclid(DAY))
}

/// The start of that day on the PC's clock.
pub fn day_start(ms: i64) -> i64 {
    let (y, m, d) = local_date(ms);
    local_ms(y, m, d, 0, 0, 0)
}
/// "2026-11-20", on the PC's clock.
pub fn day_key(ms: i64) -> String {
    let (y, m, d) = local_date(ms);
    format!("{y}-{m:02}-{d:02}")
}
/// The keys of the last `n` calendar days, newest first. By the calendar: a day
/// can have 23 or 25 hours.
pub fn last_days(now: i64, n: usize) -> Vec<String> {
    let (y, m, d) = local_date(now);
    let today = days_from_civil(y, m, d);
    (0..n as i64).map(|i| civil_from_days(today - i)).map(|(y, m, d)| format!("{y}-{m:02}-{d:02}")).collect()
}
/// Hours and minutes on the PC's clock.
pub fn time_of_day(ms: i64) -> (i64, i64) {
    let s = ms.div_euclid(1000);
    let s = (s + offset_at(s)).rem_euclid(DAY);
    (s / 3600, s % 3600 / MIN)
}
/// "09:05", on the PC's clock.
pub fn time_text(ms: i64) -> String { let (h, m) = time_of_day(ms); format!("{h:02}:{m:02}") }
/// "Nov 20, 2026, 14:05", on the PC's clock.
pub fn date_and_time(ms: i64) -> String {
    let ((y, m, d), (h, min)) = (local_date(ms), time_of_day(ms));
    format!("{} {d}, {y}, {h:02}:{min:02}", MONTHS[m as usize - 1])
}
/// "2026/11/04 12:22:37 ...", as every line of the log starts.
pub fn line_time(line: impl AsRef<[u8]>) -> Option<i64> {
    let b = line.as_ref().first_chunk::<20>()?;
    if (b[4], b[7], b[10], b[13], b[16], b[19]) != (b'/', b'/', b' ', b':', b':', b' ') { return None }
    let n = |from: usize, to: usize| b[from..to].iter().try_fold(0i64, |n, c| c.is_ascii_digit().then(|| n * 10 + i64::from(c - b'0')));
    Some(local_ms(n(0, 4)?, n(5, 7)?, n(8, 10)?, n(11, 13)?, n(14, 16)?, n(17, 19)?))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_lines_time_is_the_clocks() {
        let at = line_time("2026/11/04 12:22:37 1 [INFO]").unwrap();
        assert_eq!((day_key(at).as_str(), time_of_day(at), at % 60_000), ("2026-11-04", (12, 22), 37_000));
        assert_eq!(date_and_time(at), "Nov 4, 2026, 12:22");
        assert_eq!(line_time("2026/11/04 12:22"), None);
        assert_eq!(line_time("[SCENE] 11/04 12:22:37 x"), None);
        assert_eq!(last_days(at, 5), ["2026-11-04", "2026-11-03", "2026-11-02", "2026-11-01", "2026-10-31"]);
    }
}
