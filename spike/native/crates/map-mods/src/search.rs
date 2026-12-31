//! The stash searches made of the ratings: PoE 1's of a profile's tab
//! (TypeScript's search.ts) and PoE 2's of waystones or tablets (waystone-regex.ts).
use crate::entry::Options;
use crate::lists::{Lists, also};
use crate::texts::{CHART_LINES, CHART_TOOLTIP, HEIST_TOOLTIP, PRESETS};
use crate::token::{Around, Builder, Input, Min, Others, OR, Search, TOOLTIP, at_least, trimmed, unique_of};
use std::collections::HashSet;
use woke_core::GameData;
use woke_price::maps::poe2::Family;
use woke_price::maps::settings::{Mode, Rating, Ratings};
use woke_price::maps::waystones::{POE2_TOOLTIP, Reward, total_prefix};

/// What a PoE 1 tab's search is made against, kept while the data is.
pub struct Ground { maps: (Vec<String>, Vec<String>), heist: (Vec<String>, Vec<String>), charts: (Vec<String>, Vec<String>) }
impl Ground {
    pub fn new(lists: &Lists) -> Ground {
        let extra = |lines: &[&str]| lists.names.iter().cloned().chain(lines.iter().map(|l| (*l).into())).collect::<Vec<String>>();
        Ground {
            maps: (lists.maps.clone(), extra(&[])), heist: (lists.heist.clone(), extra(&HEIST_TOOLTIP)),
            // What the stat data can't read on a chart can't be rated, but no text may find it either.
            charts: (lists.charts.iter().cloned().chain(CHART_LINES.iter().map(|l| (*l).into())).collect(), extra(&CHART_TOOLTIP)),
        }
    }
}
/// What a profile's tab looks for. Bad ones are kept out, wanted ones looked for.
/// Tier 17 mods stay out while the list hides them; they keep their ratings.
pub fn of_profile(data: &GameData, lists: &Lists, ground: &Ground, mode: Mode, ratings: &Ratings, own: &Options) -> Search {
    let maps = mode == Mode::Maps;
    let skipped = |m: &str| maps && own.hide_t17 && lists.t17.contains(m);
    let (mut avoid, mut want) = (vec![], vec![]);
    for (m, r) in ratings.iter() {
        let to = match r { Rating::Deadly => &mut avoid, Rating::Good => &mut want, _ => continue };
        if skipped(m) { continue }
        to.push(m.to_owned());
        // A rating counts for the stat's other wordings that say the same, so the search looks for them too.
        if maps { to.extend(also(data, m).into_iter().filter(|w| ratings.get(w).is_none() && !skipped(w))) }
    }
    for l in [&mut avoid, &mut want] { let mut seen = HashSet::new(); l.retain(|m: &String| seen.insert(m.clone())) }
    let input = Input { avoid, want, mins: if maps { own.mins.clone() } else { vec![] }, bad: own.bad, any: own.any };
    let (universe, extra) = match mode { Mode::Maps => &ground.maps, Mode::Heist => &ground.heist, Mode::Charts => &ground.charts };
    // The rare names and heist targets on the others can't be listed: a short text could be in one ("ail" is in "Nautical Travail").
    let on = Around { universe, extra, least: if maps { 3 } else { 5 }, ends: true };
    let mut builder = Builder::new(&on);
    let mut make = |i: &Input| builder.build(i);
    // What builds can't run is left out last.
    if own.trim { trimmed(&input, |m| PRESETS.iter().any(|p| p.mods.contains(&m)) as u32, make) } else { make(&input) }
}

/// A waystone's own numbers, as the settings name them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Number { Rarity, Pack, Waystones, Revives }
impl Number {
    pub const ALL: [Number; 4] = [Number::Rarity, Number::Pack, Number::Waystones, Number::Revives];
    pub fn key(self) -> &'static str { ["rarity", "pack", "waystones", "revives"][self as usize] }
    pub fn word(self) -> &'static str { ["Rarity", "Pack", "Waystones", "Revives"][self as usize] }
    pub fn title(self) -> &'static str { ["Item Rarity at least this, in %", "Pack Size at least this, in %", "Waystone Drop Chance at least this, in %", "Revives Available at least this many"][self as usize] }
    /// "+56%", "2".
    pub fn shown(self, n: f64) -> String { if self == Number::Revives { woke_price::maps::num(n) } else { format!("+{}%", woke_price::maps::num(n)) } }
    /// The end of its line, that no other line has. A real plus: "-60%" never meets a minimum.
    pub(crate) fn prefix(self) -> &'static str { match self { Number::Rarity => total_prefix(Reward::Rarity), Number::Pack => total_prefix(Reward::Pack), Number::Waystones => total_prefix(Reward::Waystones), Number::Revives => "ives available: " } }
    /// The search's term for at least `n`. Waystone Drop Chance can be over 999%.
    fn term(self, n: f64) -> String { format!("\"{}{}{}\"", self.prefix(), at_least(n, if self == Number::Waystones { 4 } else { 3 }), if self == Number::Revives { "" } else { "%" }) }
}
/// PoE 2: the waystones or tablets to run or to skip, by mods and numbers.
/// Mods are named by their first lines, as they're rated.
pub fn of_waystones(mods: &[Family], tablets: bool, ratings: &Ratings, bad: bool, trim: bool, mins: &[(Number, f64)]) -> Search {
    let rated = |r: Rating| ratings.iter().filter(|m| m.1 == r).map(|m| m.0.to_owned()).collect();
    let mins: Vec<String> = if bad { vec![] } else { Number::ALL.iter().filter_map(|n| mins.iter().find(|m| m.0 == *n && m.1 > 0.)).map(|(n, v)| n.term(*v)).collect() };
    of_mods(mods, tablets, Input { avoid: rated(Rating::Deadly), want: rated(Rating::Good), bad, ..Input::default() }, &[], |_| 0, &mins, trim, &[])
}
/// `must`: each has to be there. `mins`: terms at its end. Both stay, what's trimmed leaves room for them: the
/// least of `keep` first. `ones`: how a mod reads when it rolled one, by its key.
#[allow(clippy::too_many_arguments)]
pub(crate) fn of_mods(mods: &[Family], tablets: bool, input: Input, must: &[String], keep: impl Fn(&str) -> u32, mins: &[String], trim: bool, ones: &[(&str, &str)]) -> Search {
    let text = |m: &Family| { let all = m.lines.join("\n"); match ones.iter().find(|o| o.0 == m.key()) { Some(o) => format!("{all}{OR}{}", o.1), None => all } };
    let whole = |key: &String| mods.iter().find(|m| m.key() == key).map_or_else(|| key.clone(), text);
    let input = Input { avoid: input.avoid.iter().map(whole).collect(), want: input.want.iter().map(whole).collect(), ..input };
    let universe: Vec<String> = mods.iter().map(text).collect();
    // A magic tablet has its mods' names in its own ("... of Madness").
    let extra: Vec<String> = POE2_TOOLTIP.iter().map(|l| (*l).to_owned()).chain(mods.iter().filter(|m| tablets && !m.name.is_empty()).map(|m| m.name.to_lowercase())).collect();
    // Rare names can't be listed: longer texts than for maps ("cent" is in an "Ascent"), and longer still for tablets'.
    let on = Around { universe: &universe, extra: &extra, least: if tablets { 6 } else { 5 }, ends: false };
    // A text that finds another wanted mod too would light up a tablet without this one.
    let must: Vec<(String, Option<String>)> = must.iter().map(whole).map(|m| {
        let others = Others::new(universe.iter().filter(|u| **u != m).map(String::as_str).chain(TOOLTIP).chain(extra.iter().map(String::as_str)), on.ends);
        let token = unique_of(&m, &others, on.least);
        (m, token)
    }).collect();
    let mut builder = Builder::new(&on);
    let mut make = |i: &Input| {
        let mut s = builder.build(i);
        let first = must.iter().filter_map(|m| m.1.as_ref()).map(|t| format!("\"{t}\""));
        s.text = first.chain([s.text].into_iter().filter(|t| !t.is_empty())).chain(mins.iter().cloned()).collect::<Vec<_>>().join(" ");
        s.too_long = s.len() > crate::token::MAX_SEARCH;
        for (m, t) in &must { match t { Some(t) => s.tokens.push((m.clone(), t.clone())), None => s.missing.push(m.clone()) } }
        s
    };
    let key = |m: &str| m.split(['\n', OR]).next().unwrap_or("").to_owned();
    let mut out = if trim { trimmed(&input, |m| keep(&key(m)), make) } else { make(&input) };
    out.dropped.iter_mut().chain(&mut out.missing).chain(out.tokens.iter_mut().map(|t| &mut t.0)).for_each(|m| *m = key(m));
    out
}
/// The rated mods that take the most room.
pub fn biggest(s: &Search) -> Vec<(&str, &str)> {
    let mut all: Vec<(&str, &str)> = s.tokens.iter().map(|(m, t)| (m.as_str(), t.as_str())).collect();
    all.sort_by_key(|t| std::cmp::Reverse(t.1.len()));
    all.truncate(3);
    all
}
/// For the settings' minimums.
pub fn min_of(key: &str) -> Option<Min> { Min::ALL.into_iter().find(|m| m.key() == key) }
