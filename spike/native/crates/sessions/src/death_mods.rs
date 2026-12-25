//! The mods of the map you died in, rated as Map mods rates them. Ported from
//! map-mods/data.ts (rateSavedMods) and death-recap/poe2/ratings.ts.
use crate::deaths::{Mod, Run};
use woke_core::GameData;
use woke_price::maps::check::{fill_roll, rating_of, wordings};
use woke_price::maps::poe2::{Family, WaystoneMods, template};
use woke_price::maps::settings::{MapMods, Rating, Ratings};

#[derive(Clone, Debug, PartialEq)]
pub struct Rated {
    /// Lines of one PoE 2 mod are parted by newlines.
    pub text: String,
    pub rating: Rating,
    /// What a rating of it is saved under, with the other words it goes by.
    /// None: no mod Map mods knows.
    pub key: Option<(String, Vec<String>)>,
}
/// The mods of one map as its row shows them, worst first.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mods {
    pub run: Option<Run>,
    pub rated: Vec<Rated>,
    /// The profile a rating is saved to. PoE 2 has one set, with no name.
    pub profile: Option<String>,
    /// Map mods is set up: its ratings can be changed here.
    pub can_rate: bool,
}
pub fn of_run(run: Option<&Run>, poe2: bool, set: Option<&MapMods>, data: Option<&GameData>, waystones: Option<&WaystoneMods>) -> Mods {
    let Some(run) = run else { return Mods::default() };
    let rated = if poe2 { poe2_rows(run, data, waystones, &set.map(|s| s.poe2.waystone.ratings.clone()).unwrap_or_default()) } else { poe1_rows(run, data, set.map(|s| &s.profile().ratings)) };
    Mods { run: Some(run.clone()), rated, profile: set.filter(|_| !poe2).map(|s| s.profile().name.clone()), can_rate: set.is_some() }
}

fn poe1_rows(run: &Run, data: Option<&GameData>, ratings: Option<&Ratings>) -> Vec<Rated> {
    let mut out: Vec<Rated> = run.mods.iter().map(|m| {
        let ways = data.and_then(|d| Some(wordings(d, &d.stat_by_match(&m.matcher)?.0.matchers, &m.matcher))).unwrap_or_default();
        Rated { text: fill_roll(&m.matcher, m.roll), rating: ratings.map_or(Rating::Ok, |r| rating_of(r, &m.matcher, &ways)), key: Some((m.matcher.clone(), ways)) }
    }).collect();
    out.sort_by_key(|r| r.rating);
    // Lines nobody knows stay last, under the unrated ones.
    out.extend(run.unknown.iter().map(|t| Rated { text: t.clone(), rating: Rating::Ok, key: None }));
    out
}

/// The words a kept mod may have in the data: its own, then the stat's others
/// ("Area contains …" for "Map contains …").
fn words(m: &Mod, data: Option<&GameData>) -> Vec<String> {
    let mut out = vec![m.matcher.clone(), template(&fill_roll(&m.matcher, m.roll))];
    if let Some((stat, _)) = data.and_then(|d| d.stat_by_match(&m.matcher)) { for s in &stat.matchers { out.extend([s.string.clone(), template(&s.string)]) } }
    let mut seen = vec![];
    for l in out.iter().flat_map(|w| w.split('\n')) { if !seen.iter().any(|s| s == l) { seen.push(l.to_string()) } }
    seen
}
/// The mod as the waystone says it.
fn shown(m: &Mod, data: Option<&GameData>, all: Option<&WaystoneMods>) -> String {
    let known = |l: &str| all.is_some_and(|a| a.with_line(l).next().is_some());
    if known(&m.matcher) { return fill_roll(&m.matcher, m.roll) }
    let stat = data.and_then(|d| d.stat_by_match(&m.matcher));
    let own = stat.as_ref().and_then(|(s, _)| s.matchers.iter().find(|s| known(&s.string) && s.string.matches('#').count() <= 1));
    fill_roll(own.map_or(&m.matcher, |s| &s.string), m.roll)
}
/// Every mod that has one of the lines.
fn families<'a>(all: Option<&'a WaystoneMods>, lines: &[String]) -> Vec<&'a Family> {
    let mut out: Vec<&Family> = vec![];
    for l in lines { for f in all.into_iter().flat_map(|a| a.with_line(l)) { if !out.iter().any(|o| std::ptr::eq(*o, f)) { out.push(f) } } }
    out
}
fn poe2_rows(run: &Run, data: Option<&GameData>, all: Option<&WaystoneMods>, ratings: &Ratings) -> Vec<Rated> {
    let rows: Vec<(String, Vec<&Family>)> = run.mods.iter().map(|m| (shown(m, data, all), families(all, &words(m, data)))).chain(run.unknown.iter().map(|t| (t.clone(), families(all, &[template(t)])))).collect();
    // A mod of several lines that more than one line here points to wins; else
    // the mod of that line alone over one it's only a part of.
    let hits = |f: &Family| rows.iter().filter(|r| r.1.iter().any(|o| std::ptr::eq(*o, f))).count();
    let mut out: Vec<Rated> = vec![];
    for (text, of) in &rows {
        let key = of.iter().min_by_key(|f| (hits(f) <= 1, f.lines.len())).map(|f| f.lines[0].clone());
        // One row a mod: its lines go together.
        if let Some(same) = key.as_ref().and_then(|k| out.iter_mut().find(|r| r.key.as_ref().is_some_and(|x| x.0 == *k))) { same.text = format!("{}\n{text}", same.text); continue }
        out.push(Rated { text: text.clone(), rating: key.as_deref().and_then(|k| ratings.get(k)).unwrap_or_default(), key: key.map(|k| (k, vec![])) });
    }
    out.sort_by_key(|r| r.rating);
    out
}
/// Saves a rating where Map mods keeps it.
pub fn rate(set: &mut MapMods, poe2: bool, (key, ways): &(String, Vec<String>), rating: Rating) {
    if poe2 { return set.poe2.waystone.ratings.rate(&[key], rating) }
    // Other words of it that have a rating go with it.
    let ratings = &mut set.profile_mut().ratings;
    let also: Vec<&str> = std::iter::once(key.as_str()).chain(ways.iter().map(String::as_str).filter(|w| *w != key && ratings.get(w).is_some())).collect();
    ratings.rate(&also, rating);
}
