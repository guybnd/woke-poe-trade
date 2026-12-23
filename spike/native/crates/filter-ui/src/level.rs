//! Strictness in words, and the offline copy's name and header (noapp.ts).
use woke_loot::{LEVEL_NAMES, Str};

pub const SHORT: [&str; 7] = ["Soft", "Regular", "Semi", "Strict", "Very", "Uber", "Uber+"];

/// Yours, one looser and two looser; no level twice.
pub fn copy_choices(level: usize) -> Vec<(usize, usize)> {
    let mut out: Vec<(usize, usize)> = vec![];
    for looser in 0..3 {
        let l = level.saturating_sub(looser);
        if !out.iter().any(|c| c.0 == l) { out.push((l, looser)) }
    }
    out
}
pub fn choice_label(c: (usize, usize)) -> String {
    format!("{} ({})", ["Your Strictness", "One looser", "Two looser"][c.1], LEVEL_NAMES[c.0])
}
/// "Bossing (woke).filter" copies to "Bossing (offline).filter".
pub fn copy_name(file: &str) -> String {
    let stem = file.strip_suffix(".filter").unwrap_or(file).trim();
    let stem = stem.strip_suffix("(woke)").unwrap_or(stem).trim();
    format!("{} (offline).filter", if stem.is_empty() { "Loot filter" } else { stem })
}

/// 23 Dec 2026, in UTC.
pub fn day(ms: f64) -> String {
    // Days to a date, counting years from March (Howard Hinnant's civil_from_days).
    let z = (ms / 86_400_000.).floor() as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let (d, m) = (doy - (153 * mp + 2) / 5 + 1, if mp < 10 { mp + 3 } else { mp - 9 });
    let y = yoe + era * 400 + i64::from(m <= 2);
    const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sept", "Oct", "Nov", "Dec"];
    format!("{d} {} {y}", MONTHS[m as usize - 1])
}

pub struct Copy<'a> { pub at: f64, pub league: Option<&'a str>, pub level: usize, pub from: usize, pub prices_at: Option<f64>, pub league_start: bool }
pub fn copy_header(x: &Copy) -> Vec<Str> {
    let mut out = vec!["# WOKE-NO-APP-COPY".to_string()];
    out.push(format!("# Offline copy, made {}{}.", day(x.at), x.league.map(|l| format!(" for {l}")).unwrap_or_default()));
    out.push(match x.from - x.level.min(x.from) {
        0 => format!("# {}.", LEVEL_NAMES[x.level]),
        n => format!("# {}: {} looser than your {}.", LEVEL_NAMES[x.level], ["", "one", "two"][n.min(2)], LEVEL_NAMES[x.from]),
    });
    if x.league_start { out.push("# League start: not included.".into()) }
    out.push(match x.prices_at {
        Some(at) => format!("# Prices from {}. Make a new one in woke when you can.", day(at)),
        None => "# Made without prices. Make a new one in woke when you can.".into(),
    });
    out.push("# woke never writes to this file again; your woke filter is a separate file.".into());
    out.push(String::new());
    out.into_iter().map(Str::from).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn copies() {
        assert_eq!(copy_choices(1), [(1, 0), (0, 1)]);
        assert_eq!(copy_choices(4).len(), 3);
        assert_eq!(choice_label((2, 1)), "One looser (Semi-strict)");
        assert_eq!(copy_name("Bossing (woke).filter"), "Bossing (offline).filter");
        assert_eq!(copy_name("(woke).filter"), "Loot filter (offline).filter");
        let h = copy_header(&Copy { at: 1798000000000., league: Some("Mirage"), level: 1, from: 3, prices_at: None, league_start: false });
        assert_eq!(&*h[1], "# Offline copy, made 22 Dec 2026 for Mirage.");
        assert_eq!(&*h[2], "# Regular: two looser than your Strict.");
    }
    #[test]
    fn days() {
        assert_eq!(day(0.), "1 Jan 1970");
        assert_eq!(day(951_782_400_000.), "29 Feb 2000");
    }
}
