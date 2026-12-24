//! `new Date(y, m, d, h, min, s).getTime()`: a time on the PC's own clock.
//! Game log lines carry no zone, so every line's time goes through here.
use std::cell::Cell;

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

fn days(y: i64, m: i64, d: i64) -> i64 {
    // Months past 12 run into the next year, as in JavaScript.
    let (y, m) = (y + (m - 1).div_euclid(12), (m - 1).rem_euclid(12) + 1);
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719_468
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
    let local = days(y, m, d) * DAY + h * 3600 + min * MIN + s;
    let quarter = local.div_euclid(15 * MIN);
    let (last, offset) = LAST.get();
    let offset = if last == quarter { offset } else { offset_of(local) };
    LAST.set((quarter, offset));
    (local - offset) * 1000
}

/// Year, month and day on the PC's clock.
pub fn local_date(ms: i64) -> (i64, i64, i64) {
    let s = ms.div_euclid(1000);
    woke_net::js::civil_from_days((s + offset_at(s)).div_euclid(DAY))
}

/// "2026-11-17": the UTC day, as `toISOString` starts.
pub fn utc_date(ms: f64) -> String {
    let (y, m, d) = woke_net::js::civil_from_days((ms / 86_400_000.).floor() as i64);
    format!("{y:04}-{m:02}-{d:02}")
}

/// `new Date(ms).toISOString()`.
pub fn iso(ms: i64) -> String {
    let t = ms.rem_euclid(DAY * 1000);
    let (s, ms_) = (t / 1000, t % 1000);
    format!("{}T{:02}:{:02}:{:02}.{ms_:03}Z", utc_date(ms as f64), s / 3600, s / 60 % 60, s % 60)
}
