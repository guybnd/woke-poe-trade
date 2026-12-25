//! Countdowns: the lab's new layout, the next league, which day this one is.
//! Also what PoE 2 has in place of vendor recipes.
use super::*;
use crate::text::plain;
use woke_search_rows::Row;

const HOUR: f64 = 3_600_000.;
const DAY: f64 = 24. * HOUR;
/// The next league, until it begins. Moves with each.
const NEXT1: (&str, &str, f64) = ("Covens of Umbra", "3.30", 1_794_596_400_000.); // 13 November 2026, 19:00 UTC
const NEXT2: (&str, f64) = ("Path of Exile 2 1.0", 1_797_015_600_000.); // 11 December 2026, 19:00 UTC
/// PoE 2 says nowhere when a league began. An "HC " one begins with its own.
const STARTS2: [(&str, f64); 1] = [("Conquerors of Wraeclast", NEXT2.1)];

/// The start of a phrase with its first word whole: "res" or "star" stay item searches.
fn wanted(typed: &str, phrases: &[&str]) -> bool {
    let q = plain(typed);
    phrases.iter().any(|p| p.starts_with(&q) && q.len() >= p.split(' ').next().map_or(0, str::len))
}
const MONTHS: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
/// "Tuesday 15 December, 11:00" on the PC's clock, short or long.
fn local(at: f64, long: bool) -> String {
    let (y, m, d) = woke_clock::local_date(at as i64);
    let (h, min) = woke_clock::time_of_day(at as i64);
    let day = ["Thu", "Fri", "Sat", "Sun", "Mon", "Tue", "Wed"][woke_base::time::days_from_civil(y, m, d).rem_euclid(7) as usize];
    let month = MONTHS[(m - 1) as usize];
    format!("{day} {d} {}, {h:02}:{min:02}", if long { month } else { &month[..3] })
}
fn date(at: f64) -> String { let (y, m, d) = woke_clock::local_date(at as i64); format!("{d} {} {y}", MONTHS[(m - 1) as usize]) }
/// "45m", "2h 05m".
fn duration(ms: f64) -> String {
    let m = (ms.max(0.) / 60_000. + 0.5).floor() as i64;
    if m < 60 { format!("{m}m") } else { format!("{}h {:02}m", m / 60, m % 60) }
}
fn card(id: &str, name: String, sub: impl Into<String>, icon: &str, rows: Vec<Row>, button: (&str, &str)) -> Card {
    Card::new(id, "Countdowns", name, sub, icon).section(Section::rows(rows)).action(Action::url(button.0, button.1))
}
/// Standard began years ago: no day count.
fn league_day(cx: &Cx, id: &str, start: Option<f64>, news: &str) -> Option<Card> {
    let start = start.filter(|s| *s <= cx.now && cx.now - s < 200. * DAY && !cx.league.is_empty())?;
    let day = ((cx.now - start) / DAY).floor() + 1.;
    Some(card(id, format!("Day {day} of {}", cx.league), "League age", "fas fa-calendar-day", vec![
        Row::new("Started").value(date(start)), Row::new("Ends").value("Not announced yet. GGG usually says a few weeks ahead.").dim(),
    ], ("Announcements", news)))
}

pub fn poe1(_: &World, typed: &str, ask: &Ask) -> Vec<Card> {
    let cx = &ask.cx;
    let mut out = vec![];
    if wanted(typed, &["lab reset", "lab layout", "lab timer", "labyrinth reset", "reset", "countdown"]) {
        let left = DAY - cx.now % DAY;
        out.push(card("answer:lab-reset", format!("Lab layout resets in {}", duration(left)), "Countdown", "fas fa-hourglass-half", vec![
            Row::new("Resets at").value(format!("00:00 UTC ({} your time)", local(cx.now + left, false))),
            Row::new("What changes").value("A new layout for every difficulty").dim(),
        ], ("Open poelab.com", "https://www.poelab.com/")));
    }
    if wanted(typed, &["league start", "league end", "league day", "league timer", "next league", "countdown"]) {
        let left = NEXT1.2 - cx.now;
        if left > 0. {
            let days = (left / DAY).floor();
            let text = if days >= 1. { format!("{days}d {}", duration(left - days * DAY)) } else { duration(left) };
            out.push(card("answer:league-next", format!("{} starts in {text}", NEXT1.0), format!("Patch {} countdown", NEXT1.1), "fas fa-flag-checkered",
                vec![Row::new("Starts").value(format!("{} your time", local(NEXT1.2, false)))], ("Patch notes", "https://www.pathofexile.com/forum/view-forum/patch-notes")));
        }
        out.extend(league_day(cx, "answer:league-day", cx.league_start, "https://www.pathofexile.com/forum/view-forum/news"));
    }
    out
}

pub fn poe2(_: &World, typed: &str, ask: &Ask) -> Vec<Card> {
    let cx = &ask.cx;
    let mut out = vec![];
    if wanted(typed, &["league start", "league end", "league day", "league timer", "next league", "countdown", "1.0 launch", "launch"]) {
        let left = NEXT2.1 - cx.now;
        if left > 0. {
            let (n, unit) = if left >= 2. * DAY { ((left / DAY).floor(), "day") } else if left >= HOUR { ((left / HOUR).floor(), "hour") } else { ((left / 60_000.).ceil(), "minute") };
            out.push(card("poe2:next-league", format!("{} launches in {}", NEXT2.0, crate::text::count(n as usize, unit)), "Launch countdown", "fas fa-flag-checkered",
                vec![Row::new("Launches").value(format!("{}, your time", local(NEXT2.1, true)))], ("Launch FAQ", "https://pathofexile2.com/news/93")));
        }
        let own = STARTS2.iter().find(|s| s.0 == cx.league.strip_prefix("HC ").unwrap_or(cx.league)).map(|s| s.1);
        out.extend(league_day(cx, "poe2:league-day", cx.league_start.or(own), "https://pathofexile2.com/news"));
    }
    if wanted(typed, &["vendor recipe", "recipe", "reforge", "reforging bench", "forgemaster's bench", "3 to 1", "three to one"]) {
        out.push(Card::new("poe2:reforge", "Vendor recipes", "Forgemaster's Bench: three items into one", "PoE 2's recipe (the Reforging Bench before 1.0)", "fas fa-hammer")
            .section(Section::line("Three identified items of the same base type and rarity (a unique: the same unique). Not normal gear, corrupted or mirrored items; waystones can be normal.").label("Put in"))
            .section(Section::line("One item of that base and rarity, at the lowest item level of the three, with new mods, sockets and quality. Socketed runes are lost.").label("Get"))
            .section(Section::line("In town and your hideout, once you hand The Hammer of Kamasa to Oswald in Act 3 (Treasures of Utzaal).").label("Where"))
            .action(Action::url("poe2wiki", "https://www.poe2wiki.net/wiki/Reforging_Bench")));
    }
    out
}
