//! PoE 2's tablet mods: how much you want each, the stash search made of that, and what a saved
//! one was made of. A mod's rating is the whole app's: Must and Best are Good everywhere else.
use crate::search::of_mods;
use crate::token::{Input, Search};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use woke_price::maps::poe2::Family;
use woke_price::maps::settings::{HIGH_VALUE, Rating, starts_best};

/// In the list's order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Level { Must, Best, Good, #[default] None, /** Rated so elsewhere: the search doesn't mind it. */ Care, Bad }
impl Level {
    /// Those to pick from.
    pub const PICK: [Level; 4] = [Level::Must, Level::Best, Level::Good, Level::Bad];
    /// `kept`: what the settings say of a Good one.
    pub fn of(key: &str, r: Rating, kept: Option<&str>) -> Level {
        match (r, kept) {
            (Rating::Deadly, _) => Level::Bad, (Rating::Warn, _) => Level::Care, (Rating::Ok, _) => Level::None,
            (_, Some("must")) => Level::Must, (_, Some("best")) => Level::Best, (_, Some("good")) => Level::Good,
            _ => if starts_best(key) { Level::Best } else { Level::Good },
        }
    }
    pub fn rating(self) -> Rating { match self { Level::Must | Level::Best | Level::Good => Rating::Good, Level::None => Rating::Ok, Level::Care => Rating::Warn, Level::Bad => Rating::Deadly } }
    pub fn word(self) -> &'static str { match self { Level::Must => "Must", Level::Best => "Best", Level::Good => "Good", Level::None => "\u{2013}", Level::Care => "Care", Level::Bad => "Bad" } }
    pub fn title(self) -> &'static str {
        match self {
            Level::Must => "Must: only tablets with it light up", Level::Best => "Best: what you want most", Level::Good => "Good: you want it",
            Level::None => "Not rated", Level::Care => "Care: rated in the price check, the search doesn't mind it", Level::Bad => "Bad: tablets with it never light up",
        }
    }
    /// What a click makes it.
    pub fn next(self) -> Level { match self { Level::None | Level::Care => Level::Good, Level::Good => Level::Best, Level::Best => Level::Must, Level::Must => Level::Bad, Level::Bad => Level::None } }
}
/// How little is enough, besides every Must.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Light { Must, Best, #[default] Good }

/// What a tablet search is made of.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Recipe {
    /// "Breach". None: every type.
    #[serde(rename = "type")]
    pub kind: Option<String>,
    pub light: Light,
    /// Light up what to skip.
    pub bad: bool,
    pub levels: Vec<(String, Level)>,
    /// A few mods picked for a search of their own, whatever their levels.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub picks: Vec<String>,
    /// All of those, not any.
    pub all: bool,
    /// Whether mods are left out to make it fit. None: as your own search has it.
    pub trim: Option<bool>,
}
/// Whether a tablet of this type can have it.
pub fn rolls_on(m: &Family, kind: Option<&str>) -> bool { kind.is_none_or(|k| m.tablets.as_ref().is_none_or(|all| all.iter().any(|t| t == k))) }
impl Recipe {
    pub fn level(&self, key: &str) -> Level { self.levels.iter().find(|l| l.0 == key).map_or(Level::None, |l| l.1) }
    pub fn rate(&mut self, key: &str, to: Level) {
        self.levels.retain(|l| l.0 != key);
        if to != Level::None { self.levels.push((key.into(), to)) }
    }
    /// The type's mods of a level.
    pub fn at<'a>(&self, mods: &'a [Family], level: Level) -> Vec<&'a Family> { mods.iter().filter(|m| rolls_on(m, self.kind.as_deref()) && self.level(m.key()) == level).collect() }
    /// Only what the search goes by, to be saved: the picks, or the levels of the type's mods.
    pub fn kept(&self, mods: &[Family]) -> Recipe {
        let levels = if self.picks.is_empty() { mods.iter().filter(|m| rolls_on(m, self.kind.as_deref())).map(|m| (m.key().to_owned(), self.level(m.key()))).filter(|l| l.1 != Level::None).collect() } else { vec![] };
        Recipe { levels, ..self.clone() }
    }
    /// The mods that each have to be there.
    fn needed<'a>(&self, mods: &'a [Family]) -> Vec<&'a Family> {
        if !self.picks.is_empty() { return if self.all { mods.iter().filter(|m| self.picks.iter().any(|p| p == m.key())).collect() } else { vec![] } }
        if self.bad { vec![] } else { self.at(mods, Level::Must) }
    }
    /// Why hardly a tablet, or none, can have all it must.
    pub fn too_much(&self, mods: &[Family]) -> Option<String> {
        let need = self.needed(mods);
        let own: Vec<BTreeSet<&str>> = need.iter().filter_map(|m| m.tablets.as_ref()).map(|t| t.iter().map(String::as_str).collect()).collect();
        if let Some(first) = own.first() && !first.iter().any(|t| own.iter().all(|o| o.contains(t))) { return Some("These are mods of different tablet types: no tablet has them all.".into()) }
        let prefixes = need.iter().filter(|m| m.prefix()).count();
        let (n, what) = if need.len() - prefixes > 2 { (need.len() - prefixes, "suffixes") } else if prefixes > 2 { (prefixes, "prefixes") } else { return None };
        Some(format!("{n} {what} have to be there. A tablet has 2 at most, only a corrupted one can have more."))
    }
}
/// How those that can roll one read then, where it's more than the number.
const ONES: [(&str, &str); 10] = [
    ("Map contains # additional Strongboxes", "Map contains an additional Strongbox"),
    ("Map contains # additional Shrines", "Map contains an additional Shrine"),
    ("Map contains # additional Essences", "Map contains an additional Essence"),
    ("Map contains # additional Azmeri Spirits", "Map contains # additional Azmeri Spirit"),
    ("Expeditions contain # Additional Verisium Sentries in Map", "Expeditions contain 1 Additional Verisium Sentry in Map"),
    ("Expeditions contain # buried Strongboxes in Map", "Expeditions contain 1 buried Strongbox in Map"),
    ("Expeditions contain # Vaal Relics in Map", "Expeditions contain 1 Vaal Relic in Map"),
    ("The first # unearthed Runic Monsters will be Rare Monsters in Map", "The first unearthed Runic Monster will be a Rare Monster in Map"),
    ("Unstable Breaches in Map spawn # additional Rare Monsters when Stabilised", "Unstable Breaches in Map spawn an additional Rare Monster when Stabilised"),
    ("Ritual Altars in Map allow rerolling Favours # additional times", "Ritual Altars in Map allow rerolling Favours an additional time"),
];
/// The search over the type's mods alone: a Must of Expedition never hides a Breach Tablet.
pub fn of_tablets(mods: &[Family], r: &Recipe, trim: bool) -> Search {
    let keys = |all: Vec<&Family>| all.into_iter().map(|m| m.key().to_owned()).collect::<Vec<_>>();
    let must = keys(r.needed(mods));
    if !r.picks.is_empty() { return of_mods(mods, true, Input { want: if r.all { vec![] } else { r.picks.clone() }, ..Input::default() }, &must, |_| 0, &[], false, &ONES) }
    let (best, good) = (keys(r.at(mods, Level::Best)), keys(r.at(mods, Level::Good)));
    let want = match r.light { Light::Must => vec![], Light::Best => best.clone(), Light::Good => best.iter().chain(&good).cloned().collect() };
    // Only what to skip says nothing of a level nothing has.
    if !r.bad && r.light != Light::Good && must.is_empty() && want.is_empty() { return Search::default() }
    // Yours stay longer than those of the starter set.
    let keep = |m: &str| if best.iter().any(|b| b == m) { 2 } else { !HIGH_VALUE.contains(&m) as u32 };
    of_mods(mods, true, Input { avoid: keys(r.at(mods, Level::Bad)), want, bad: r.bad, ..Input::default() }, &must, keep, &[], trim, &ONES)
}

#[cfg(test)]
mod tests {
    use super::*;
    use woke_price::maps::poe2::WaystoneMods;

    fn mods() -> Vec<Family> { WaystoneMods::read(include_bytes!("../../../../../renderer/public/data/poe2/waystone-mods.json")).unwrap().tablet.mods }
    fn key(all: &[Family], part: &str) -> String { all.iter().find(|m| m.key().contains(part)).unwrap_or_else(|| panic!("{part}")).key().into() }
    fn made(all: &[Family], kind: &str, levels: &[(&str, Level)]) -> Recipe { Recipe { kind: Some(kind.into()), levels: levels.iter().map(|(p, l)| (key(all, p), *l)).collect(), ..Recipe::default() } }
    /// As the game's box does: each quoted term, `|` is or, `!` turns it round.
    fn lights(search: &str, lines: &[&str]) -> bool {
        search.split('"').map(str::trim).filter(|t| !t.is_empty()).all(|t| {
            let (not, t) = t.strip_prefix('!').map_or((false, t), |t| (true, t));
            let re = regex::RegexBuilder::new(t).case_insensitive(true).multi_line(true).build().unwrap();
            lines.iter().any(|l| re.is_match(l)) != not
        })
    }
    const REMNANT: &str = "Expeditions have 35% Surpassing chance to contain an additional Verisium Remnant";
    const RUNIC: &str = "Verisium Remnants have 30% chance to add an additional Runic Modifier in Map";
    const MAGIC: &str = "Map has 35% increased Magic Monsters";
    const AREA: &str = "8% increased Expedition Explosive Area of Effect in Map";

    #[test]
    fn a_must_is_always_there_and_the_level_says_how_little_is_enough() {
        let all = mods();
        let mut r = made(&all, "Expedition", &[("additional Verisium Remnant", Level::Must), ("additional Runic Modifier", Level::Best), ("Magic Monsters", Level::Good), ("Explosive Area", Level::Bad), ("Wombgifts found", Level::Must)]);
        let of = |r: &Recipe| { let s = of_tablets(&all, r, true); [&[REMNANT][..], &[REMNANT, RUNIC], &[REMNANT, MAGIC], &[RUNIC, MAGIC], &[REMNANT, RUNIC, AREA]].map(|l| lights(&s.text, l)) };
        assert_eq!(of(&r), [false, true, true, false, false], "good");
        r.light = Light::Best;
        assert_eq!(of(&r), [false, true, false, false, false], "best");
        r.light = Light::Must;
        assert_eq!(of(&r), [true, true, true, false, false], "must alone");
        r.bad = true;
        assert_eq!(of(&r), [false, false, false, false, true], "to skip");
    }
    #[test]
    fn picked_lines_are_a_search_of_their_own() {
        let all = mods();
        let mut r = made(&all, "Expedition", &[("Explosive Area", Level::Bad)]);
        r.picks = vec![key(&all, "additional Verisium Remnant"), key(&all, "Magic Monsters")];
        let of = |r: &Recipe| { let s = of_tablets(&all, r, true); [&[REMNANT][..], &[MAGIC, AREA], &[REMNANT, MAGIC], &[RUNIC]].map(|l| lights(&s.text, l)) };
        assert_eq!(of(&r), [true, true, true, false]);
        r.all = true;
        assert_eq!(of(&r), [false, false, true, false]);
        assert_eq!((r.kept(&all).levels.len(), serde_json::from_value::<Recipe>(serde_json::to_value(r.kept(&all)).unwrap()).unwrap()), (0, r.kept(&all)));
    }
    /// Each as a Must, alone: no other mod may light it up, and its own line has to.
    #[test]
    fn every_mod_can_be_a_must() {
        let all = mods();
        let line = |m: &Family| m.lines.iter().map(|l| l.replace('#', "12")).collect::<Vec<_>>();
        for m in &all {
            let s = of_tablets(&all, &Recipe { levels: vec![(m.key().into(), Level::Must)], light: Light::Must, ..Recipe::default() }, true);
            assert!(s.missing.is_empty() && !s.text.contains(['^', '$']), "{}: {}", m.key(), s.text);
            // One that rolled one reads as the mod every tablet can have.
            let same = ONES.iter().find(|o| o.0 == m.key()).map(|o| o.1);
            // PoE 2's search can't say where a line ends: one with all of this line and more is found too.
            for o in all.iter().filter(|o| Some(o.key()) != same && (o.key() == m.key() || !o.key().to_lowercase().contains(&m.key().to_lowercase()))) { let l = line(o); assert_eq!(lights(&s.text, &l.iter().map(String::as_str).collect::<Vec<_>>()), o.key() == m.key(), "{} by {}", o.key(), s.text) }
        }
    }
    /// A mod that rolled one reads otherwise ("an additional Shrine"), and is found all the same.
    #[test]
    fn one_that_rolled_one_is_found_too() {
        let all = mods();
        let stats = include_str!("../../../../../renderer/public/data/poe2/en/stats.ndjson");
        let ones: Vec<&Family> = all.iter().filter(|m| m.rolls.first().is_some_and(|r| r.0 == 1. && r.1 > 1.)).collect();
        assert_eq!(ones.len(), ONES.len());
        for m in ones {
            let one = ONES.iter().find(|o| o.0 == m.key()).unwrap_or_else(|| panic!("{}", m.key())).1;
            assert!(stats.contains(&format!("\"{one}\"")), "{one}");
            for (light, level) in [(Light::Must, Level::Must), (Light::Good, Level::Good)] {
                let s = of_tablets(&all, &Recipe { levels: vec![(m.key().into(), level)], light, ..Recipe::default() }, true);
                assert!(s.token(m.key()).is_some(), "{}", m.key());
                for l in [one.replace('#', "1"), m.key().replace('#', "2")] { assert!(lights(&s.text, &[&l]), "{l} by {}", s.text) }
                for o in all.iter().filter(|o| o.key() != m.key() && o.key() != one) { assert!(!lights(&s.text, &[&o.key().replace('#', "12")]), "{} by {}", o.key(), s.text) }
            }
            let s = of_tablets(&all, &Recipe { levels: vec![(m.key().into(), Level::Bad)], ..Recipe::default() }, true);
            assert!(!lights(&s.text, &[&one.replace('#', "1")]) && !lights(&s.text, &[&m.key().replace('#', "2")]), "{}", s.text);
        }
    }
    #[test]
    fn a_level_nothing_has_is_no_search() {
        let all = mods();
        let mut r = made(&all, "Expedition", &[("Explosive Area", Level::Bad)]);
        for (light, none) in [(Light::Must, true), (Light::Best, true), (Light::Good, false)] { r.light = light; assert_eq!(of_tablets(&all, &r, true).is_empty(), none) }
    }
    #[test]
    fn what_no_tablet_can_have_is_said() {
        let all = mods();
        let of = |parts: &[&str]| Recipe { levels: parts.iter().map(|p| (key(&all, p), Level::Must)).collect(), ..Recipe::default() }.too_much(&all);
        assert_eq!(of(&["additional Verisium Remnant", "additional Runic Modifier"]), None);
        assert!(of(&["additional Verisium Remnant", "additional Runic Modifier", "Expedition Logbooks"]).unwrap().starts_with("3 suffixes"));
        assert!(of(&["additional Verisium Remnant", "Wombgifts found"]).unwrap().contains("different tablet types"));
    }
    #[test]
    fn the_starter_set_is_of_mods_there_are() {
        let all = mods();
        for k in HIGH_VALUE { assert!(all.iter().any(|m| m.key() == k), "{k}") }
        let mut once = HIGH_VALUE.to_vec();
        once.sort_unstable();
        once.dedup();
        assert_eq!(once.len(), HIGH_VALUE.len());
        for t in ["Abyss", "Breach", "Delirium", "Expedition", "Overseer", "Ritual", "Temple"] {
            let of = |best: bool| HIGH_VALUE.iter().filter(|k| starts_best(k) == best && all.iter().any(|m| m.key() == **k && m.tablets.as_ref().is_some_and(|x| x.iter().any(|x| x == t)))).count();
            assert!(of(true) > 0 && of(false) > 0, "{t}");
            let r = Recipe { kind: Some(t.into()), levels: HIGH_VALUE.iter().map(|k| ((*k).to_owned(), Level::of(k, Rating::Good, None))).collect(), ..Recipe::default() };
            let s = of_tablets(&all, &r, true);
            assert!(!s.too_long && s.dropped.is_empty(), "{t}: {}", s.len());
        }
    }
}
