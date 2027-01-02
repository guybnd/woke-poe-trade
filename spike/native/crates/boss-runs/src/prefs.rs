//! What the player set and logged, as it's saved in the tool's settings. PoE 1's
//! are the tool's own, PoE 2's are under its `poe2`, so the games never mix.
//! Changes touch only their own key: today's app reads the same settings.
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value, json};
use std::collections::HashMap;
use woke_net::prices::variable::is_variable;

/// How a drop with an unknown roll is priced.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode { /** What unidentified copies ask for on the trade site. */ Unid, Min, /** poe.ninja's middle one. */ Median, Custom }
impl Mode {
    fn name(self) -> &'static str { match self { Mode::Unid => "unid", Mode::Min => "min", Mode::Median => "median", Mode::Custom => "custom" } }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Sort { #[default] Hour, Run, /** The largest share of runs that pay for themselves. */ Safe }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Shown { #[default] All, Uber, Pinnacle, Nightmare }

fn one() -> f64 { 1. }
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Got { pub name: String, #[serde(default)] pub variant: Option<String>, #[serde(default = "one")] pub qty: f64 }
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Kill { #[serde(default)] pub ts: f64, #[serde(deserialize_with = "readable")] pub drops: Vec<Got>, #[serde(default)] pub league: Option<String>, /** As it's saved, to put it back just so. Null: a new one. */ #[serde(skip)] pub saved: Value }
fn readable<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Vec<Got>, D::Error> { Ok(Vec::<Value>::deserialize(d)?.iter().filter_map(part).collect()) }

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Prefs {
    pub selected: String,
    pub run_seconds: HashMap<String, f64>,
    /// Typed chances, 0 to 1, by boss and drop. They win over everything.
    pub rates: HashMap<String, HashMap<String, f64>>,
    /// Drops the player added to a boss.
    pub extra: HashMap<String, Vec<Got>>,
    pub kills: HashMap<String, Vec<Kill>>,
    /// The entry counts as free.
    pub own_entry: bool,
    /// Drops rarer than one in this many runs are left out; 0 keeps them all.
    pub planned_runs: f64,
    /// Put in or left out by hand.
    pub toggles: HashMap<String, HashMap<String, bool>>,
    pub modes: HashMap<String, Mode>,
    /// The player's own prices, in chaos.
    pub custom: HashMap<String, f64>,
    /// A thin market's price counts as nothing.
    pub skip_thin: bool,
    /// Fragments a Nightmare kill gives.
    pub frags: Option<f64>,
}
/// What can't be read costs only itself.
fn part<T: DeserializeOwned>(v: &Value) -> Option<T> { T::deserialize(v).ok() }
fn by_name<T>(v: &Value, read: impl Fn(&Value) -> Option<T>) -> HashMap<String, T> { v.as_object().into_iter().flatten().filter_map(|(k, v)| Some((k.clone(), read(v)?))).collect() }
fn list<T: DeserializeOwned>(v: &Value) -> Option<Vec<T>> { Some(v.as_array()?.iter().filter_map(part).collect()) }

/// The part of the tool's settings that is this game's.
fn mine(tool: &Value, poe2: bool) -> &Value { if poe2 { &tool["poe2"] } else { tool } }
impl Prefs {
    pub fn read(tool: &Value, poe2: bool) -> Prefs {
        let v = mine(tool, poe2);
        let mut p = Prefs {
            selected: part(&v["selected"]).unwrap_or_default(),
            run_seconds: by_name(&v["runSeconds"], part),
            rates: by_name(&v["rates"], |b| Some(by_name(b, part))),
            extra: by_name(&v["extraDrops"], list),
            kills: by_name(&v["kills"], |l| Some(l.as_array()?.iter().filter_map(|k| Some(Kill { saved: k.clone(), ..part(k)? })).collect())),
            own_entry: v["ownEntry"] == true,
            planned_runs: part(&v["plannedRuns"]).unwrap_or(0.),
            toggles: by_name(&v["dropToggles"], |b| Some(by_name(b, part))),
            modes: by_name(&v["priceModes"], part),
            custom: by_name(&v["customPrices"], part),
            skip_thin: v["skipThin"] == true,
            frags: part(&v["nightmareFrags"]),
        };
        // Typed before PoE 2's rolled uniques could be priced unidentified, when that alone chose it.
        if poe2 { for n in p.custom.keys().filter(|n| is_variable(n, true)) { p.modes.entry(n.clone()).or_insert(Mode::Custom); } }
        p
    }
    pub fn kills_of(&self, boss: &str) -> &[Kill] { self.kills.get(boss).map_or(&[], |k| k) }
}
/// Both games share these two.
pub fn sort(tool: &Value) -> Sort { part(&tool["sort"]).unwrap_or_default() }
pub fn shown(tool: &Value) -> Shown { part(&tool["tier"]).unwrap_or_default() }

/// One change of the player's.
#[derive(Clone, Debug, PartialEq)]
pub enum Edit {
    Select(String),
    Sort(Sort),
    Show(Shown),
    RunSeconds { boss: String, seconds: f64 },
    Frags(f64),
    OwnEntry(bool),
    PlannedRuns(f64),
    SkipThin(bool),
    /// None: back to what is known of it.
    Rate { boss: String, drop: String, chance: Option<f64> },
    /// `at`: back where it was, for Undo.
    AddDrop { boss: String, drop: Got, at: Option<usize> },
    RemoveDrop { boss: String, drop: String },
    /// None: as the planned runs have it.
    Counts { boss: String, drop: String, on: Option<bool> },
    /// None: poe.ninja's again. `rolled`: it's one priced by a mode, which goes with it.
    Price { drop: String, chaos: Option<f64>, rolled: bool },
    Mode { drop: String, mode: Mode },
    /// The price kept for the mode "my price", without choosing that mode.
    Custom { drop: String, chaos: Option<f64> },
    Kill { boss: String, kill: Kill, at: Option<usize> },
    /// The one of that place, if it's still the one meant.
    Unkill { boss: String, at: usize, ts: f64 },
}

/// A whole number is written without a point, as today's app writes it.
fn num(n: f64) -> Value { if n.fract() == 0. && n.abs() < 9e15 { (n as i64).into() } else { n.into() } }
fn sub<'a>(v: &'a mut Value, key: &str, empty: fn() -> Value) -> &'a mut Value {
    if !v.is_object() { *v = json!({}) }
    let v = &mut v[key];
    if std::mem::discriminant(v) != std::mem::discriminant(&empty()) { *v = empty() }
    v
}
fn map<'a>(v: &'a mut Value, key: &str) -> &'a mut Map<String, Value> { sub(v, key, || json!({})).as_object_mut().expect("just made") }
fn rows<'a>(v: &'a mut Value, key: &str, boss: &str) -> &'a mut Vec<Value> { sub(sub(v, key, || json!({})), boss, || json!([])).as_array_mut().expect("just made") }
fn put(m: &mut Map<String, Value>, key: String, v: Option<Value>) { match v { Some(v) => { m.insert(key, v); } None => { m.remove(&key); } } }
fn got(d: &Got, counted: bool) -> Value {
    let mut out = json!({ "name": d.name });
    if let Some(v) = &d.variant { out["variant"] = v.as_str().into() }
    if counted { out["qty"] = num(d.qty) }
    out
}
fn insert(l: &mut Vec<Value>, at: Option<usize>, v: Value) { l.insert(at.unwrap_or(l.len()).min(l.len()), v) }

/// Today's app expects every one of these in PoE 2's part.
fn whole(v: &mut Value) {
    if !v.is_object() { *v = json!({}) }
    let empty = json!({ "selected": "", "runSeconds": {}, "rates": {}, "extraDrops": {}, "kills": {}, "ownEntry": false, "plannedRuns": 0, "dropToggles": {}, "priceModes": {}, "customPrices": {} });
    for (k, e) in empty.as_object().into_iter().flatten() { if v[k].is_null() { v[k] = e.clone() } }
}
pub fn change(tool: &mut Value, poe2: bool, e: Edit) {
    match e {
        Edit::Sort(s) => { tool["sort"] = match s { Sort::Hour => "hour", Sort::Run => "run", Sort::Safe => "safe" }.into(); return }
        Edit::Show(s) => { tool["tier"] = match s { Shown::All => "all", Shown::Uber => "uber", Shown::Pinnacle => "pinnacle", Shown::Nightmare => "nightmare" }.into(); return }
        _ => {}
    }
    let v = if poe2 { &mut tool["poe2"] } else { tool };
    if poe2 { whole(v) }
    match e {
        Edit::Sort(_) | Edit::Show(_) => {}
        Edit::Select(id) => v["selected"] = id.into(),
        Edit::RunSeconds { boss, seconds } => { map(v, "runSeconds").insert(boss, num(seconds)); }
        Edit::Frags(n) => v["nightmareFrags"] = num(n),
        Edit::OwnEntry(on) => v["ownEntry"] = on.into(),
        Edit::PlannedRuns(n) => v["plannedRuns"] = num(n),
        Edit::SkipThin(on) => v["skipThin"] = on.into(),
        Edit::Rate { boss, drop, chance } => put(map(sub(v, "rates", || json!({})), &boss), drop, chance.map(|c| num(c.clamp(0., 1.)))),
        Edit::Counts { boss, drop, on } => put(map(sub(v, "dropToggles", || json!({})), &boss), drop, on.map(Value::from)),
        Edit::AddDrop { boss, drop, at } => {
            let l = rows(v, "extraDrops", &boss);
            if !l.iter().any(|d| d["name"] == drop.name.as_str()) { insert(l, at, got(&drop, false)) }
        }
        Edit::RemoveDrop { boss, drop } => rows(v, "extraDrops", &boss).retain(|d| d["name"] != drop.as_str()),
        Edit::Price { drop, chaos, rolled } => {
            if rolled { map(v, "priceModes").insert(drop.clone(), if chaos.is_some() { Mode::Custom } else { Mode::Median }.name().into()); }
            put(map(v, "customPrices"), drop, chaos.map(num))
        }
        Edit::Mode { drop, mode } => { map(v, "priceModes").insert(drop, mode.name().into()); }
        Edit::Custom { drop, chaos } => put(map(v, "customPrices"), drop, chaos.map(num)),
        Edit::Kill { boss, kill, at } => {
            let mut k = kill.saved;
            if k.is_null() {
                k = json!({ "ts": num(kill.ts), "drops": kill.drops.iter().map(|d| got(d, true)).collect::<Vec<_>>() });
                if let Some(l) = &kill.league { k["league"] = l.as_str().into() }
            }
            insert(rows(v, "kills", &boss), at, k)
        }
        Edit::Unkill { boss, at, ts } => {
            let l = rows(v, "kills", &boss);
            let is = |k: &Value| k["ts"].as_f64().unwrap_or(0.) == ts;
            if let Some(i) = Some(at).filter(|i| l.get(*i).is_some_and(is)).or_else(|| l.iter().position(is)) { l.remove(i); }
        }
    }
}
