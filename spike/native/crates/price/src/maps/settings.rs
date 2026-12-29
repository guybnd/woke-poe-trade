//! What the player set in Map mods: ratings by profile, the farming goal and
//! templates, Valdo's Not list and PoE 2's ratings. Named in the file as in
//! today's settings, so either can be read across.
use serde::de::{MapAccess, Visitor};
use serde::ser::SerializeMap;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::collections::BTreeMap;

/// In order: the worst first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Rating {
    Deadly,
    Warn,
    Good,
    #[default]
    Ok,
}
impl Rating {
    pub const ALL: [Rating; 4] = [Rating::Deadly, Rating::Warn, Rating::Good, Rating::Ok];
    pub fn word(self) -> &'static str {
        match self { Self::Deadly => "Bad", Self::Warn => "Care", Self::Good => "Good", Self::Ok => "\u{2013}" }
    }
    pub fn title(self) -> &'static str {
        match self {
            Self::Deadly => "Bad: your build can't run it",
            Self::Warn => "Care: runnable, but watch out",
            Self::Good => "Good: you want it",
            Self::Ok => "Not rated",
        }
    }
    /// What a click makes it.
    pub fn next(self) -> Rating {
        match self { Self::Ok => Self::Deadly, Self::Deadly => Self::Warn, Self::Warn => Self::Good, Self::Good => Self::Ok }
    }
}

/// Ratings by mod text, in the order they were made.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Ratings(pub Vec<(String, Rating)>);
impl Ratings {
    pub fn of<const N: usize>(all: [(&str, Rating); N]) -> Ratings {
        Ratings(all.into_iter().map(|(m, r)| (m.to_owned(), r)).collect())
    }
    pub fn get(&self, key: &str) -> Option<Rating> {
        self.0.iter().find(|(m, _)| m == key).map(|(_, r)| *r)
    }
    pub fn iter(&self) -> impl Iterator<Item = (&str, Rating)> {
        self.0.iter().map(|(m, r)| (m.as_str(), *r))
    }
    /// Rates these mods; `Ok` takes them out.
    pub fn rate(&mut self, mods: &[&str], rating: Rating) {
        self.0.retain(|(m, _)| !mods.contains(&m.as_str()));
        if rating != Rating::Ok { self.0.extend(mods.iter().map(|m| ((*m).to_owned(), rating))) }
    }
}
impl Serialize for Ratings {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let mut map = s.serialize_map(Some(self.0.len()))?;
        for (m, r) in &self.0 { map.serialize_entry(m, r)? }
        map.end()
    }
}
impl<'de> Deserialize<'de> for Ratings {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct V;
        impl<'de> Visitor<'de> for V {
            type Value = Ratings;
            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { f.write_str("ratings by mod") }
            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Ratings, A::Error> {
                let mut out = Vec::new();
                while let Some(entry) = map.next_entry()? { out.push(entry) }
                Ok(Ratings(out))
            }
        }
        d.deserialize_map(V)
    }
}

/// Which of the profile's lists rates an item.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode { Maps, Heist, Charts }

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Profile {
    pub id: u32,
    pub name: String,
    pub ratings: Ratings,
    pub heist_ratings: Ratings,
    pub chart_ratings: Ratings,
    /// Valdo mods set Not by hand.
    pub valdo_skip: Vec<String>,
    /// Bad mods that aren't Not on a Valdo map after all.
    pub valdo_keep: Vec<String>,
}
impl Default for Profile {
    fn default() -> Profile {
        use Rating::*;
        Profile {
            id: 1, name: "Default".into(), heist_ratings: Ratings::default(), chart_ratings: Ratings::default(), valdo_skip: vec![], valdo_keep: vec![],
            ratings: Ratings::of([
                ("Players cannot Regenerate Life, Mana or Energy Shield", Warn),
                ("Players have #% to all maximum Resistances", Warn),
                ("Rare Monsters have Physical Thorns reflecting # Physical Damage", Warn),
                ("Rare Monsters have Elemental Thorns reflecting # Elemental Damage", Warn),
                ("#% of Melee Physical Damage taken reflected to Attacker", Warn),
                ("Area contains two Unique Bosses", Good),
            ]),
        }
    }
}
impl Profile {
    pub fn ratings(&self, mode: Mode) -> &Ratings {
        match mode { Mode::Maps => &self.ratings, Mode::Heist => &self.heist_ratings, Mode::Charts => &self.chart_ratings }
    }
    pub fn ratings_mut(&mut self, mode: Mode) -> &mut Ratings {
        match mode { Mode::Maps => &mut self.ratings, Mode::Heist => &mut self.heist_ratings, Mode::Charts => &mut self.chart_ratings }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Weights { pub quantity: f64, pub rarity: f64, pub pack_size: f64, pub currency: f64, pub scarabs: f64, pub maps: f64, pub div_cards: f64 }
impl Default for Weights {
    fn default() -> Weights {
        Weights { quantity: 1., rarity: 0.4, pack_size: 0.8, currency: 1., scarabs: 1., maps: 0.6, div_cards: 0.6 }
    }
}

/// What you farm: which map numbers start on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Goal { Currency, Atlas, #[default] Any, /** PoE 2's, with Any. */ Rarity, Pack, Waystones, Monsters }

/// The farming buttons of one game: the one in use, and the saved ones.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Farms {
    pub goal: Goal,
    /// A built-in button saved over has the button's own id here (`Goal::id`).
    pub farm_templates: Vec<Template>,
    /// The template in use.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub farm_template: Option<String>,
}
impl Farms {
    pub fn template(&self) -> Option<&Template> {
        let id = self.farm_template.as_ref()?;
        self.farm_templates.iter().find(|t| t.id == *id)
    }
    /// A name not used yet: "Farm 1", "Farm 2".
    pub fn next_template_name(&self) -> String {
        (1..).map(|n| format!("Farm {n}")).find(|n| self.farm_templates.iter().all(|t| t.name != *n)).unwrap_or_default()
    }
    /// Keeps a template and uses it. One of the same name is replaced, in its place.
    pub fn save_template(&mut self, t: Template) {
        self.farm_template = Some(t.id.clone());
        match self.farm_templates.iter().position(|o| o.id == t.id || o.name == t.name && !o.is_built_in() && !t.is_built_in()) {
            Some(at) => self.farm_templates[at] = t,
            None => self.farm_templates.push(t),
        }
    }
    /// Takes a template out; what it takes to put it back.
    pub fn delete_template(&mut self, id: &str) -> Option<Deleted> {
        let at = self.farm_templates.iter().position(|t| t.id == id)?;
        let was_active = self.farm_template.as_deref() == Some(id);
        if was_active { self.farm_template = None }
        Some(Deleted { at, template: self.farm_templates.remove(at), was_active })
    }
    /// `picked`: another goal or template was picked since.
    pub fn put_back(&mut self, d: Deleted, picked: bool) {
        if self.farm_templates.iter().any(|t| t.id == d.template.id || t.name == d.template.name && !t.is_built_in()) { return }
        if d.was_active && !picked && self.farm_template.is_none() { self.farm_template = Some(d.template.id.clone()) }
        let at = d.at.min(self.farm_templates.len());
        self.farm_templates.insert(at, d.template);
    }
}

/// The starter set: the tablet mods worth having, for each mechanic. Rated Good until you say otherwise, so
/// they start in a tablet's search. The most wanted first: those of `BEST`.
pub const HIGH_VALUE: [&str; 40] = [
    "Map has # additional random Modifier", "#% increased Rarity of Items found in Map", "Unique Monsters have # additional Rare Modifier",
    "Expeditions have #% Surpassing chance to contain an additional Verisium Remnant", "Verisium Remnants have #% chance to add an additional Runic Modifier in Map",
    "Ritual Favours in Map have #% increased chance to be Omens", "Ritual Altars in Map allow rerolling Favours # additional times",
    "#% increased Quantity of Wombgifts found in Map", "Wombgifts have #% chance to drop one Level higher in Map",
    "Map has #% chance to contain four additional Abysses", "#% increased chance for Desecrated Currency from Abysses in Map",
    "#% increased Stack size of Simulacrum Splinters found in Map", "#% increased Quantity of Items dropped by Map Bosses", "#% chance to gain an additional Crystal from Vaal Beacons in Map",
    "Monsters have #% increased Effectiveness", "Map has #% increased number of Rare Monsters", "Map has #% increased Monster Rarity", "#% increased Pack Size in Map", "Map has #% increased Magic Monsters", "#% increased Quantity of Waystones found in Map",
    "#% increased Quantity of Expedition Logbooks dropped by Runic Monsters in Map", "Expeditions have #% Surpassing chance to Duplicate Runic Monsters in Map",
    "Rerolling Favours at Ritual Altars in Map costs #% reduced Tribute", "Deferring Favours at Ritual Altars in Map costs #% reduced Tribute", "Favours Deferred at Ritual Altars in Map reappear #% sooner",
    "#% increased Quantity of Hiveblood found in Map", "Breaches in Map have #% increased Pack Size", "Unstable Breaches in Map spawn # additional Rare Monsters when Stabilised",
    "Map contains an additional Abyss", "Abyss Pits in Map are twice as likely to have Rewards", "Abysses in Map have #% increased chance to lead to an Abyssal Depths", "# additional Rare Monsters are spawned from Abysses in Map",
    "Delirium Monsters in Map have #% increased Pack Size", "Delirium Fog in Map spawns #% increased Fracturing Mirrors", "Delirium Fog in Map spawns #% increased Mirror Shards", "Delirium Fog in Map lasts # additional seconds before dissipating",
    "#% increased Rarity of Items dropped by Map Bosses", "#% increased Quantity of Waystones dropped by Map Bosses",
    "#% chance to add a Vaal Beacon Unique Monster to the Map", "#% increased chance Vaal Beacon Chests are Rare in Map",
];
/// How many of the starter set, from its start, are wanted most.
const MOST_WANTED: usize = 14;
/// Whether a Good tablet mod counts as Best until you say otherwise.
pub fn starts_best(key: &str) -> bool { HIGH_VALUE[..MOST_WANTED].contains(&key) }
/// What a saved tablet search does with a mod: `Some` counts towards "any of these", `Off` is kept in sight, greyed out.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Picked { Has, Some, Not, #[default] Off }
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct TabletLine {
    /// What its rating is saved under.
    pub key: String,
    pub state: Picked,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max: Option<f64>,
}
/// A tablet search you saved.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct TabletSearch {
    pub id: String,
    pub name: String,
    /// "Breach". None: any type.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// At least this many uses left.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uses: Option<f64>,
    /// How many of the "any of these" mods a tablet needs. None: there are none of those.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub need: Option<usize>,
    pub lines: Vec<TabletLine>,
}

/// Your own Farming button: the strip's picks, saved.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Template {
    pub id: String,
    pub name: String,
    /// The number tiles that start on.
    pub on: Vec<String>,
    /// Each min as a percent of the map's own number.
    pub min_pct: BTreeMap<String, f64>,
    /// The min of a number the map hasn't got.
    pub extra_min: BTreeMap<String, f64>,
    /// 2: every `extra_min` was added by hand.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extra_v: Option<u8>,
    /// "own", or a kind's key.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// Map mods set to Not, by their stat.
    pub not: Vec<String>,
    /// The `not` mods are left out of every search, not only where the map has them.
    pub exclude_not: bool,
    /// Every number's own min, for a map that hasn't got it to take a percent of.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub min: BTreeMap<String, f64>,
    /// Mods the map must have, by their stat.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub has: Vec<String>,
    /// Only maps with 8 mods or more, and what the corrupted chip said: for a search by name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub many: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub corrupted: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Tab { pub ratings: Ratings }

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Poe2 {
    pub waystone: Tab, pub tablet: Tab, pub expedition: Tab,
    #[serde(flatten)]
    pub farms: Farms,
    #[serde(rename = "tabletSearches", skip_serializing_if = "Vec::is_empty")]
    pub tablet_searches: Vec<TabletSearch>,
    /// The least you want of a waystone's rarity, pack size, waystones and revives; none while the search lights up those to skip. Set in Map mods only.
    #[serde(skip)]
    pub least: [Option<f64>; 4],
}
impl Default for Poe2 {
    fn default() -> Poe2 {
        // Nothing on a waystone is risky until you say so.
        let tablet = Tab { ratings: Ratings::of(HIGH_VALUE.map(|m| (m, Rating::Good))) };
        Poe2 { waystone: Tab::default(), tablet, expedition: Tab::default(), farms: Farms::default(), tablet_searches: vec![], least: [None; 4] }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct MapMods {
    /// The Map mods tool is on. Off: no strips, and nothing to rate.
    #[serde(skip)]
    pub on: bool,
    /// Show the strips on the price check.
    pub strip_on_price_check: bool,
    pub active_profile: u32,
    pub profiles: Vec<Profile>,
    pub weights: Weights,
    /// PoE 1's; PoE 2's are in `poe2`.
    #[serde(flatten)]
    pub farms: Farms,
    /// Valdo mods met so far, for "Add a mod".
    pub valdo_seen: Vec<String>,
    pub poe2: Poe2,
}
impl Default for MapMods {
    fn default() -> MapMods {
        MapMods {
            on: true, strip_on_price_check: true, active_profile: 1, profiles: vec![Profile::default()], weights: Weights::default(),
            farms: Farms::default(), valdo_seen: vec![], poe2: Poe2::default(),
        }
    }
}
impl MapMods {
    /// What the strips go by with the tool off.
    pub fn off() -> MapMods {
        let bare = Profile { ratings: Ratings::default(), ..Profile::default() };
        MapMods { on: false, strip_on_price_check: false, profiles: vec![bare], ..MapMods::default() }
    }
    /// A file as read: never without a profile.
    pub fn mended(mut self) -> MapMods {
        if self.profiles.is_empty() { self.profiles.push(Profile::default()) }
        if !self.profiles.iter().any(|p| p.id == self.active_profile) { self.active_profile = self.profiles[0].id }
        self
    }
    fn at(&self) -> usize { self.profiles.iter().position(|p| p.id == self.active_profile).unwrap_or(0) }
    pub fn profile(&self) -> &Profile { &self.profiles[self.at()] }
    pub fn profile_mut(&mut self) -> &mut Profile {
        let at = self.at();
        &mut self.profiles[at]
    }
    pub fn farms(&self, poe2: bool) -> &Farms { if poe2 { &self.poe2.farms } else { &self.farms } }
    pub fn farms_mut(&mut self, poe2: bool) -> &mut Farms { if poe2 { &mut self.poe2.farms } else { &mut self.farms } }
}
impl Template {
    /// One saved over a built-in button.
    fn is_built_in(&self) -> bool { self.id.starts_with("goal-") }
}
#[derive(Debug, Clone)]
pub struct Deleted { at: usize, pub template: Template, was_active: bool }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_read_back_as_they_were_in_order() {
        let mut m = MapMods::default();
        m.profile_mut().ratings.rate(&["Z mod", "A mod"], Rating::Deadly);
        let text = serde_json::to_string(&m).unwrap();
        assert!(text.contains("\"stripOnPriceCheck\":true") && text.contains("\"Z mod\":\"deadly\",\"A mod\":\"deadly\""));
        assert_eq!(serde_json::from_str::<MapMods>(&text).unwrap(), m);
        assert_eq!(serde_json::from_str::<MapMods>("{\"profiles\":[],\"activeProfile\":9}").unwrap().mended(), MapMods::default());
    }

    #[test]
    fn a_deleted_template_comes_back_to_its_place() {
        let mut m = MapMods::default();
        for n in ["a", "b", "c"] { m.farms.save_template(Template { id: n.into(), name: n.into(), ..Default::default() }) }
        m.farms.farm_template = Some("b".into());
        let gone = m.farms.delete_template("b").unwrap();
        assert_eq!(m.farms.farm_template, None);
        m.farms.put_back(gone.clone(), false);
        assert_eq!((m.farms.farm_templates[1].name.as_str(), m.farms.farm_template.as_deref()), ("b", Some("b")));
        m.farms.put_back(gone, false);
        assert_eq!(m.farms.farm_templates.len(), 3);
        assert_eq!(m.farms.next_template_name(), "Farm 1");
    }

}
