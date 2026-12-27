//! Where each character is on the route, as saved in the guide's own settings.
use crate::route::{Bandit, Options, Trip};
use crate::soft;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::BTreeMap;

pub type Starts = BTreeMap<usize, i64>;

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct State {
    #[serde(deserialize_with = "soft::any")] pub zone: String,
    #[serde(deserialize_with = "soft::any")] pub area_id: String,
    #[serde(deserialize_with = "soft::maybe")] pub area_level: Option<i64>,
    #[serde(deserialize_with = "soft::maybe")] pub act: Option<i64>,
    #[serde(deserialize_with = "soft::any")] pub char_name: String,
    #[serde(deserialize_with = "soft::any")] pub class_name: String,
    #[serde(deserialize_with = "soft::maybe")] pub level: Option<i64>,
    #[serde(deserialize_with = "soft::int")] pub updated_at: i64,
    /// Gems of the build ticked as bought or taken.
    #[serde(deserialize_with = "soft::any")] pub gems_got: Vec<String>,
    /// Past the campaign: no icon, and the route stays where it is.
    #[serde(deserialize_with = "soft::any")] pub asleep: bool,
    /// Passive points from quests, PoE 2. None for a character not seen from its start.
    #[serde(deserialize_with = "soft::maybe", skip_serializing_if = "Option::is_none")] pub quest_points: Option<i64>,
    /// When each step became the current one.
    #[serde(deserialize_with = "soft::any")] pub step_starts: Starts,
    /// Steps of PoE 2's plain zone lists ticked ahead.
    #[serde(deserialize_with = "soft::any")] pub list_done: Vec<usize>,
    #[serde(deserialize_with = "soft::any", skip_serializing_if = "Option::is_none")] pub town_trip: Option<Trip>,
    #[serde(flatten)] pub rest: Map<String, Value>,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug, Default)]
#[serde(default)]
pub struct Place {
    #[serde(deserialize_with = "soft::any")] pub step: usize,
    #[serde(deserialize_with = "soft::any")] pub state: State,
}

/// The guide's options in the settings.
#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(rename_all = "camelCase", default)]
struct Saved { league_start: bool, library: bool, bandit: String }
impl Default for Saved { fn default() -> Saved { Saved { league_start: true, library: true, bandit: "kill".into() } } }
pub fn options(v: &Value) -> Options {
    let s: Saved = serde_json::from_value(v.clone()).unwrap_or_default();
    Options { league_start: s.league_start, library: s.library, bandit: match s.bandit.as_str() { "oak" => Bandit::Oak, "kraityn" => Bandit::Kraityn, "alira" => Bandit::Alira, _ => Bandit::Kill } }
}

/// One game's progress: PoE 1's is the tool's own entry, PoE 2's the `poe2` inside it.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Progress {
    pub at: Place,
    pub options: Options,
    /// Every other character, by name: the last seen first.
    pub chars: Vec<(String, Place)>,
    /// Steps are in the numbering without crafting steps.
    pub folded: bool,
    /// PoE 2: what the steps are numbered for.
    pub late_acts: String,
    pub edition: String,
}

/// Characters kept besides the one followed.
pub const MAX_CHARS: usize = 10;

impl Progress {
    pub fn read(v: &Value) -> Progress {
        Progress {
            at: serde_json::from_value(v.clone()).unwrap_or_default(),
            options: options(&v["route"]),
            chars: v["chars"].as_object().map(|m| m.iter().filter_map(|(n, p)| Some((n.clone(), serde_json::from_value(p.clone()).ok()?))).collect()).unwrap_or_default(),
            folded: v["craftsFolded"] == true,
            late_acts: v["lateActs"].as_str().unwrap_or("").into(),
            edition: v["edition"].as_str().unwrap_or("").into(),
        }
    }
    /// What following you changes: laid over the saved entry. The options are the settings page's.
    pub fn save(&self, poe2: bool) -> Map<String, Value> {
        let mut m = Map::new();
        m.insert("step".into(), self.at.step.into());
        m.insert("state".into(), serde_json::to_value(&self.at.state).unwrap_or_default());
        m.insert("chars".into(), Value::Object(self.chars.iter().map(|(n, p)| (n.clone(), serde_json::to_value(p).unwrap_or_default())).collect()));
        // PoE 2's guide came after the folding.
        m.insert("craftsFolded".into(), (poe2 || self.folded).into());
        if poe2 {
            m.insert("lateActs".into(), self.late_acts.clone().into());
            m.insert("edition".into(), self.edition.clone().into());
        }
        m
    }

    fn keep(&mut self, name: String, place: Place) {
        self.chars.retain(|c| c.0 != name);
        // First, so it wins ties: a read back stamps many alike.
        self.chars.insert(0, (name, place));
        self.chars.sort_by_key(|c| std::cmp::Reverse(c.1.state.updated_at));
        self.chars.truncate(MAX_CHARS);
    }
    /// Puts the followed character away under its name.
    pub fn save_character(&mut self) { if !self.at.state.char_name.is_empty() { self.keep(self.at.state.char_name.clone(), self.at.clone()) } }
    /// Puts the followed one away and takes out another's own place, or a new one at `fresh`.
    pub fn switch(&mut self, who: &Seen, fresh: usize) {
        let saved = self.chars.iter().position(|c| c.0 == who.name).map(|i| self.chars.remove(i).1);
        self.save_character();
        let was = std::mem::take(&mut self.at.state);
        // Saved higher than this one: an old character of the same name, deleted and made again.
        self.at = match saved.filter(|s| s.state.level.is_none_or(|l| l <= who.level)) { Some(s) => s, None => Place { step: fresh, state: State::default() } };
        let s = &mut self.at.state;
        (s.zone, s.area_id, s.area_level, s.act, s.updated_at) = (was.zone, was.area_id, was.area_level, was.act, was.updated_at);
        (s.char_name, s.class_name, s.level) = (who.name.clone(), who.class.clone(), Some(who.level));
        // A visit to a town was the other one's.
        s.town_trip = None;
    }
    pub fn everyone(&mut self) -> impl Iterator<Item = &mut Place> { std::iter::once(&mut self.at).chain(self.chars.iter_mut().map(|c| &mut c.1)) }

    /// Crafting steps became part of the step before: saved steps move to the shorter numbering, once.
    pub fn fold(&mut self, to_new: impl Fn(usize) -> usize) {
        if std::mem::replace(&mut self.folded, true) { return }
        for p in self.everyone() {
            p.step = to_new(p.step);
            let mut out = Starts::new();
            for (&old, &at) in &p.state.step_starts {
                let new = to_new(old);
                // A folded step's start stands in for the next one's only when that one hasn't started.
                if new == to_new(old + 1) { if !p.state.step_starts.contains_key(&(old + 1)) { out.entry(new).or_insert(at); } } else { out.insert(new, at); }
            }
            p.state.step_starts = out;
        }
    }
}

/// A character seen levelling.
#[derive(Clone, PartialEq, Debug)]
pub struct Seen { pub name: String, pub class: String, pub level: i64 }

impl State {
    /// `step` became the current one. Starts of later steps say nothing true after a step back.
    pub fn start_step(&mut self, step: usize, at: i64) {
        self.step_starts.split_off(&step);
        self.step_starts.insert(step, at);
    }
    /// How long a step took. Not over an hour: that's a break, or the game shut.
    pub fn step_took(&self, step: usize) -> Option<i64> { Some(self.step_starts.get(&(step + 1))? - self.step_starts.get(&step)?).filter(|ms| (1..=3_600_000).contains(ms)) }
}
