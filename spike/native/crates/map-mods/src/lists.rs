//! Every mod the lists show, from the stat data: maps', Heist's and charts'
//! (TypeScript's data.ts). Made once for each data in use.
use crate::texts::CHART_REFS;
use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};
use woke_base::names::by_name;
use woke_core::GameData;
use woke_core::data::Stat;
use woke_price::maps::check::{area_stat, heist_rows, same_sense, tagged};
use woke_price::maps::settings::{Mode, Ratings};

/// New map suffixes the data has from the trade site, not marked as map mods.
const NEW: [&str; 7] = [
    "Area contains the Viridian Wildwood", "Area contains a buried Apex Sentinel", "Area contains a buried Stalker Sentinel", "Area contains a buried Pandemonium Sentinel",
    "Area contains an Evocator of Ghorr", "Area contains an Evocator of Beidat", "Area contains an Evocator of K'Tash",
];
/// Vaal side areas are out of maps.
const GONE: [&str; 2] = ["+#% Chance to contain a Vaal Side Area", "Map has a Vaal Side Area"];

/// The wordings of a stat, and what the trade site calls it.
#[derive(Debug, Clone, Default)]
pub struct Said { /** Not the opposite ones. */ pub usual: Vec<String>, pub all: Vec<String>, pub trade: Option<String> }
pub struct Lists {
    pub maps: Vec<String>,
    pub heist: Vec<String>,
    pub charts: Vec<String>,
    /// Only on tier 17 maps.
    pub t17: HashSet<String>,
    /// "Strand Map": no search may find a map by its name.
    pub names: Vec<String>,
    /// A wording's stat, for what the mods of the game's files are found by.
    refs: HashMap<String, String>,
    said: HashMap<String, Said>,
}
fn sorted(all: impl IntoIterator<Item = String>) -> Vec<String> {
    let mut seen = HashSet::new();
    let mut out: Vec<String> = all.into_iter().filter(|m| seen.insert(m.clone())).collect();
    out.sort_by(|a, b| by_name(a, b));
    out
}
impl Lists {
    pub fn new(data: &GameData) -> Lists {
        let area: Vec<Stat> = data.stats("AreaMods", &[]).filter(|s| tagged(s).is_some()).collect();
        let words = |s: &Stat| s.matchers.iter().map(|m| m.string.clone()).collect::<Vec<_>>();
        let of = |kind: &str| area.iter().filter(|s| tagged(s) == Some(kind)).flat_map(words).collect::<Vec<_>>();
        let maps = area.iter().filter(|s| tagged(s) != Some("heist_exclusive") && !GONE.contains(&s.ref_.as_str())).flat_map(words)
            .chain(data.stats("Area contains", &[]).filter(|s| NEW.contains(&s.ref_.as_str())).flat_map(|s| words(&s)));
        // "less effect of Curses" is how its stat is called: that one rolls, turned round or not.
        let charts = area.iter().filter(|s| CHART_REFS.contains(&s.ref_.as_str())).flat_map(|s| s.matchers.iter().filter(|m| m.negate != Some(true) || m.string == s.ref_).map(|m| m.string.clone()));
        let mut refs = HashMap::new();
        for s in &area { for m in &s.matchers { refs.entry(m.string.clone()).or_insert_with(|| s.ref_.clone()); } }
        Lists {
            maps: sorted(maps), heist: sorted(heist_rows(data).values().cloned()), charts: sorted(charts), t17: of("ubermap_exclusive").into_iter().collect(),
            names: data.items("\"namespace\":\"AREA\"", &[]).map(|a| format!("{} Map", a.name)).collect(),
            said: area.iter().map(|s| (s.ref_.clone(), Said {
                usual: s.matchers.iter().filter(|m| m.negate != Some(true)).map(|m| m.string.clone()).collect(), all: words(s),
                trade: s.trade.ids.get("explicit").and_then(|i| i.first()).cloned(),
            })).collect(),
            refs,
        }
    }
    pub fn of(&self, mode: Mode) -> &[String] { match mode { Mode::Maps => &self.maps, Mode::Heist => &self.heist, Mode::Charts => &self.charts } }
    /// What a tab lists: what is rated stays in sight, listed or not, so it can be rated off again.
    pub fn shown(&self, mode: Mode, ratings: &Ratings, hide_t17: bool) -> Vec<String> {
        let own = self.of(mode);
        let mut all = own.to_vec();
        let had: HashSet<&str> = own.iter().map(String::as_str).collect();
        all.extend(ratings.iter().map(|r| r.0).filter(|m| !had.contains(m)).map(Into::into));
        if mode == Mode::Maps && hide_t17 { all.retain(|m| !self.t17.contains(m)) }
        all
    }
    pub fn stat_of<'a>(&'a self, wording: &'a str) -> &'a str { self.refs.get(wording).map_or(wording, String::as_str) }
    pub fn said(&self, stat: &str) -> Option<&Said> { self.said.get(stat) }
}
/// The other wordings of a map mod that say the same, never the opposite.
pub fn also(data: &GameData, wording: &str) -> Vec<String> {
    area_stat(data, wording).map(|s| same_sense(&s.matchers, wording)).unwrap_or_default().into_iter().filter(|w| w != wording).collect()
}
pub(crate) fn by_value(a: (f64, &str), b: (f64, &str)) -> Ordering { b.0.total_cmp(&a.0).then_with(|| by_name(a.1, b.1)) }
