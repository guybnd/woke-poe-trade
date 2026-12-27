//! Run times and fragments a kill, as shown, typed and turned with the wheel.
use woke_base::text::trim;

/// "4:30", "1:02:03".
pub fn clock(seconds: f64) -> String {
    let s = (seconds + 0.5).floor().max(0.) as u64;
    let (h, m, s) = (s / 3600, s % 3600 / 60, s % 60);
    if h > 0 { format!("{h}:{m:02}:{s:02}") } else { format!("{m}:{s:02}") }
}
/// "4:30", "4.5" (minutes) or "270s". None: nothing that takes time, the old one stays.
pub fn parse(text: &str) -> Option<f64> { seconds(trim(text)).filter(|s| *s > 0.) }
fn seconds(t: &str) -> Option<f64> {
    let whole = |s: &str| s.parse::<u32>().ok().filter(|_| s.bytes().all(|b| b.is_ascii_digit())).map(f64::from);
    if let Some((m, s)) = t.split_once(':') { return if s.len() <= 2 { Some(whole(m)? * 60. + whole(s)?) } else { None } }
    if let Some(s) = t.strip_suffix('s') { return whole(s) }
    number(t).map(|n| (n * 60. + 0.5).floor())
}
/// A typed number, "1,5" too; nothing for an empty box or anything else.
pub fn number(text: &str) -> Option<f64> { trim(text).replacen(',', ".", 1).parse().ok().filter(|n: &f64| n.is_finite()) }

/// A notch of the wheel is ten seconds, and one off the grid lands on it first.
const STEP: f64 = 10.;
pub fn step(seconds: f64, up: bool) -> f64 {
    let on = (seconds / STEP + 0.5).floor() * STEP;
    let next = if on == (seconds + 0.5).floor() { on + if up { STEP } else { -STEP } } else if up { (seconds / STEP).ceil() * STEP } else { (seconds / STEP).floor() * STEP };
    next.max(STEP)
}
pub fn step_frags(n: f64, up: bool) -> f64 { (((n + if up { 0.5 } else { -0.5 }) * 10. + 0.5).floor() / 10.).clamp(0.5, 20.) }
/// None: out of range, the old number stays.
pub fn parse_frags(text: &str) -> Option<f64> { number(text).map(|n| (n * 10. + 0.5).floor() / 10.).filter(|n| *n > 0. && *n <= 20.) }

#[cfg(test)]
mod tests {
    use super::parse;
    #[test]
    fn a_run_always_takes_time() {
        assert_eq!(["4:30", "4.5", "270s", " 4,5 "].map(parse), [Some(270.); 4]);
        assert_eq!(["0:00", "0s", "0", "0.001", "-1", "", "x", "1:234"].map(parse), [None; 8]);
    }
}
