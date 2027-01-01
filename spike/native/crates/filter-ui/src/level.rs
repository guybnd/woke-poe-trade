//! Strictness in words, and the offline copy's name and header (noapp.ts).
use woke_loot::{LEVEL_NAMES, LEVELS_IN_FILE, Str};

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
    format!("{} ({})", ["Your Strictness", "One Looser", "Two Looser"][c.1], LEVEL_NAMES[c.0])
}
/// "Bossing (woke).filter" copies to "Bossing (offline).filter".
pub fn copy_name(file: &str) -> String {
    let stem = file.strip_suffix(".filter").unwrap_or(file).trim();
    let stem = stem.strip_suffix("(woke)").unwrap_or(stem).trim();
    format!("{} (offline).filter", if stem.is_empty() { "Loot filter" } else { stem })
}

/// 23 Dec 2026, in UTC.
pub fn day(ms: f64) -> String {
    let (y, m, d) = woke_base::time::civil_from_days((ms / 86_400_000.).floor() as i64);
    const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sept", "Oct", "Nov", "Dec"];
    format!("{d} {} {y}", MONTHS[m as usize - 1])
}

pub struct Copy<'a> { pub at: f64, pub league: Option<&'a str>, pub level: usize, pub from: usize, pub prices_at: Option<f64>, pub league_start: bool }
pub fn copy_header(x: &Copy) -> Vec<Str> {
    let mut out = vec!["# WOKE-NO-APP-COPY".to_string()];
    out.push(format!("# Offline copy, made {}{}.", day(x.at), x.league.map(|l| format!(" for {l}")).unwrap_or_default()));
    out.push(match x.from - x.level.min(x.from) {
        0 => format!("# {}.", LEVELS_IN_FILE[x.level]),
        n => format!("# {}: {} looser than your {}.", LEVELS_IN_FILE[x.level], ["", "one", "two"][n.min(2)], LEVELS_IN_FILE[x.from]),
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
