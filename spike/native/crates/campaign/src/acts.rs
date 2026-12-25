//! What the guide needs to know about the game it runs in: its route, its areas,
//! and how to read an area id.
use crate::route::{self, Area2, Data, Fragment, Guide2, Options, Route};
use crate::words::gap;
use indexmap::IndexMap;
use std::collections::HashMap;
use std::path::Path;

/// PoE 1's guide, act by act, and its areas: the page's own files.
const ACTS: [&str; 10] = [
    include_str!("../../../../../renderer/src/web/woke/campaign/route/act-1.txt"),
    include_str!("../../../../../renderer/src/web/woke/campaign/route/act-2.txt"),
    include_str!("../../../../../renderer/src/web/woke/campaign/route/act-3.txt"),
    include_str!("../../../../../renderer/src/web/woke/campaign/route/act-4.txt"),
    include_str!("../../../../../renderer/src/web/woke/campaign/route/act-5.txt"),
    include_str!("../../../../../renderer/src/web/woke/campaign/route/act-6.txt"),
    include_str!("../../../../../renderer/src/web/woke/campaign/route/act-7.txt"),
    include_str!("../../../../../renderer/src/web/woke/campaign/route/act-8.txt"),
    include_str!("../../../../../renderer/src/web/woke/campaign/route/act-9.txt"),
    include_str!("../../../../../renderer/src/web/woke/campaign/route/act-10.txt"),
];
const AREAS: &str = include_str!("../../../../../renderer/src/web/woke/campaign/route/data.json");

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Band { /** No XP lost. */ Safe, /** One more level and you lose some; PoE 2: under the suggested levels. */ Edge, Penalty }
/// Beside your level: how it sits against the monsters'.
#[derive(Clone, PartialEq, Debug)]
pub struct Pill { pub band: Band, pub diff: i64, /** The chip's words. */ pub chip: String, /** The whole of it, for the hover. */ pub title: String }

/// No XP is lost within 3 levels, and one more for every 16 of yours.
pub fn xp_safe(level: i64) -> i64 { 3 + level / 16 }
/// What you still get, 1 for all of it.
pub fn xp_left(level: i64, area: i64) -> f64 {
    let past = ((level - area).abs() - xp_safe(level)).max(0) as f64;
    let l = level as f64 + 5.;
    if past == 0. { 1. } else { (l / (l + past.powf(2.5))).powf(1.5) }
}

/// PoE 2's Early Access interludes were numbered 21 to 23.
fn interlude(act: i64) -> Option<i64> { (act > 20).then_some(act - 20) }
/// "P1_Town", "g2_4_1": the letter in any case, and the digit after it.
pub(crate) fn lettered(id: &str, letter: char) -> Option<i64> {
    let mut c = id.chars();
    let (l, n, bar) = (c.next()?, c.next()?.to_digit(10)?, c.next()?);
    (l.eq_ignore_ascii_case(&letter) && bar == '_').then_some(i64::from(n))
}

pub struct Campaign {
    pub poe2: bool,
    pub data: Data,
    /// Empty in PoE 1.
    guide: Guide2,
    /// PoE 2: the route's own spelling of an id, whatever case the log has it in.
    lower: HashMap<String, String>,
}
impl Campaign {
    pub fn poe1() -> Campaign { Campaign { poe2: false, data: serde_json::from_str(AREAS).expect("the app's own file"), guide: Guide2::default(), lower: HashMap::new() } }
    /// From the shared data in use; the app's own where one can't be read.
    pub fn load(data_root: &Path, poe2: bool) -> Campaign {
        if !poe2 { return Campaign::poe1() }
        let data = data_root.join("data/poe2");
        let file = |name: &str| std::fs::read_to_string(data.join(name)).ok();
        let guide: Guide2 = file("campaign-route.json").and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_else(|| serde_json::from_str(include_str!("../../../../../renderer/public/data/poe2/campaign-route.json")).expect("the app's own file"));
        let areas = file("areas.json").and_then(|t| serde_json::from_str::<Table2>(&t).ok()).map_or_else(table2, |t| t.areas);
        Campaign::poe2(guide, Some(&areas))
    }
    /// `areas`: the game's own table (data/poe2/areas.json); without it, the guide as it is.
    pub fn poe2(guide: Guide2, areas: Option<&IndexMap<String, Area2>>) -> Campaign {
        let mut guide = areas.map_or_else(|| guide.clone(), |a| guide.clone().with_zones(a));
        let data = Data { areas: std::mem::take(&mut guide.areas), start: guide.start.clone().or(Some(("G1_1".into(), "G1_town".into()))), ..Data::default() };
        let lower = data.areas.keys().map(|id| (id.to_lowercase(), id.clone())).collect();
        Campaign { poe2: true, data, guide, lower }
    }
    pub fn route(&self, options: Options) -> Route {
        if self.poe2 { route::read(&[&self.guide.route], &self.data, options) } else { route::read(&ACTS, &self.data, options) }
    }
    /// PoE 1's league-start route, with what its lines are made of.
    pub fn all_of_it(&self) -> (Route, Vec<Fragment>) { route::read_all(&ACTS, &self.data, Options::default()) }
    pub fn area_id<'a>(&'a self, id: &'a str) -> &'a str { self.lower.get(&id.to_lowercase()).map_or(id, |s| s) }
    pub fn area_name(&self, id: &str) -> String { self.data.areas.get(self.area_id(id)).map_or(id, |a| &a.name).into() }
    pub fn act_of(&self, id: &str) -> Option<i64> {
        if !self.poe2 { return woke_feature::zone::act(id).map(i64::from) }
        // One the route doesn't list (a side area, a new zone) goes by its shape.
        self.data.areas.get(self.area_id(id)).map(|a| a.act).filter(|a| *a > 0).or_else(|| lettered(id, 'G')).or_else(|| lettered(id, 'P').map(|n| 20 + n))
    }
    pub fn is_town(&self, id: &str) -> bool { id.to_ascii_lowercase().ends_with("_town") }
    /// Where a new character starts.
    pub fn first_area(&self) -> &str { self.data.start.as_ref().map_or("1_1_1", |s| &s.0) }
    pub fn act_label(&self, act: i64) -> String {
        match interlude(act) { Some(n) if self.poe2 => format!("Interlude {n}"), _ if act == 11 && !self.poe2 => "Epilogue".into(), _ => format!("Act {act}") }
    }
    /// The icon's badge.
    pub fn act_short(&self, act: i64) -> String {
        match interlude(act) { Some(n) if self.poe2 => format!("I{n}"), _ if act == 11 && !self.poe2 => "Epilogue".into(), _ => format!("A{act}") }
    }
    /// The log doesn't say who plays, so where you go decides: a map is past the
    /// campaign, a campaign zone that isn't a town is levelling. Anyone walks through towns.
    pub fn asleep_after(&self, asleep: bool, id: &str) -> bool {
        if id.to_ascii_lowercase().starts_with("map") { return true }
        asleep && (self.act_of(id).is_none() || self.is_town(id))
    }
    /// PoE 2: what its acts past 4 are made of. A change moves the steps there.
    pub fn late_acts(&self, league: &Route) -> &'static str {
        if league.act_start(5).is_none() { "" } else if self.guide.listed.is_empty() { "guide" } else { "list" }
    }
    /// PoE 2: which edition of the guide this is. A new one numbers its steps anew.
    pub fn edition(&self) -> &str { &self.guide.commit }
    /// PoE 2: the acts that are a plain list of zones.
    pub fn listed(&self) -> &[i64] { &self.guide.listed }
    pub fn suggested(&self, id: &str) -> Option<(i64, i64)> { self.guide.recommend.get(self.area_id(id)).copied() }

    /// `id`, `area`: where the monsters are. `next`: that's the next zone, you're in town.
    pub fn pill(&self, level: i64, area: i64, id: &str, next: bool) -> Pill {
        let diff = level - area;
        if !self.poe2 {
            let (safe, left) = (xp_safe(level), xp_left(level, area));
            let band = if left < 1. { Band::Penalty } else if diff.abs() >= safe { Band::Edge } else { Band::Safe };
            let percent = (left * 100.).round();
            let chip = match band { Band::Penalty => format!("{percent}% XP"), Band::Edge => gap(diff), Band::Safe => "Full XP".into() };
            let how = match diff { 1.. => "over-levelled for", 0 => "level with", _ => "under-levelled for" };
            let place = if next { format!("the next zone, {}", self.area_name(id)) } else { "this area".into() };
            let lost = if band == Band::Penalty { format!(" You get {percent}% XP {}.", if next { "there" } else { "here" }) } else { String::new() };
            return Pill { band, diff, chip, title: format!("You are {how} {place} (area level {area}). No XP penalty within ±{safe} levels.{lost}") }
        }
        // Its XP penalty isn't published: how far you are from the area, and the guide's suggested levels.
        let name = self.data.areas.get(self.area_id(id)).map(|a| a.name.as_str());
        let place = if next { format!("the next zone{}", name.map(|n| format!(", {n},")).unwrap_or_default()) } else { name.unwrap_or("this area").into() };
        let how = match diff { 1.. => format!("{diff} over"), 0 => "level with".into(), _ => format!("{} under", -diff) };
        let title = format!("Area level {area}: you are {how} {place}.");
        match self.suggested(id) {
            None => Pill { band: Band::Safe, diff, chip: gap(diff), title },
            Some((lo, hi)) => Pill { band: if level < lo { Band::Edge } else { Band::Safe }, diff, chip: format!("{lo}–{hi}"), title: format!("{title} Suggested character level there: {lo}–{hi} (Exile-UI's guide).") },
        }
    }
}

/// The app's own copy of PoE 2's area table, for when no newer one came.
#[derive(serde::Deserialize)]
struct Table2 { areas: IndexMap<String, Area2> }
pub fn table2() -> IndexMap<String, Area2> {
    serde_json::from_str::<Table2>(include_str!("../../../../../renderer/public/data/poe2/areas.json")).expect("the app's own file").areas
}
