//! What you picked on the Rare jewels tab, as it lies in the window's entry of the settings (`rare`: a set
//! for each game, and the ones saved by name), and what the tab shows of it.
use crate::feature::Rares;
use crate::megalo::num;
use crate::picks::{Change, max_div, place, weighted, words};
use crate::rare::{self, Col, From as Made, Kinds, Mod, Pick, Rule, Ticked};
use crate::tags::{self, META, OTHER, RARE, RareTag};
use serde_json::{Map, Value, json};
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

/// A jewel has four mods at most.
const MOST_MUSTS: usize = 4;
const KINDS: [&str; 2] = ["jewels", "alt"];
fn game(poe2: bool) -> &'static str { if poe2 { "poe2" } else { "poe1" } }
pub fn first() -> Value { json!({ "pool": "jewels", "tags": null, "picks": {}, "mode": "weight", "need": 2, "minWeight": null, "maxDiv": null }) }
/// The game's set in the entry, made when it isn't there.
pub fn own(entry: &mut Value, poe2: bool) -> &mut Value {
    if !entry["rare"].is_object() { entry["rare"] = json!({}) }
    let at = &mut entry["rare"][game(poe2)];
    if !at.is_object() { *at = first() }
    at
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State { Off, Want, Must }
#[derive(Clone, Copy, Debug)]
pub struct Row { pub state: State, pub min: Option<f64>, pub weight: f64 }
#[derive(Clone, Debug)]
pub struct Side { pub prefix: bool, pub rows: Vec<usize>, pub ticked: usize }
pub struct Tagged { pub tag: &'static RareTag, pub count: usize, pub marked: usize }

/// What was marked when the list last changed or the mouse last left it, and whether as a must: those lead. A row
/// never moves out from under the mouse.
pub type Pins = Rc<HashMap<String, bool>>;
pub struct View {
    pub poe2: bool,
    pub alt: bool,
    pub kinds: &'static Kinds,
    pub read: Arc<Rares>,
    /// Your build's own tags, and those lit: its own until you change them.
    pub found: Vec<&'static str>,
    pub lit: Vec<&'static str>,
    pub tags: Vec<Tagged>,
    /// As the pool has them.
    pub rows: Vec<Row>,
    /// In the order they were first picked.
    pub ticked: Vec<usize>,
    pub musts: usize,
    pub sides: Vec<Side>,
    /// How many have the words typed.
    pub hits: usize,
    pub weighted: bool,
    pub need: usize,
    /// Yours, or `suggested`.
    pub least: Option<f64>,
    pub suggested: f64,
    pub max_div: Option<f64>,
}
#[derive(Clone)]
pub struct From { pub tool: Arc<Value>, pub read: Arc<Rares>, pub poe2: bool, /** The build's, by Megalomaniac's names. */ pub build: Vec<&'static str>, pub query: String, pub pins: Pins }
impl PartialEq for From {
    fn eq(&self, o: &From) -> bool { Arc::ptr_eq(&self.tool, &o.tool) && Arc::ptr_eq(&self.read, &o.read) && Rc::ptr_eq(&self.pins, &o.pins) && (self.poe2, &self.build, &self.query) == (o.poe2, &o.build, &o.query) }
}
fn set(tool: &Value, poe2: bool) -> Value { let s = &tool["rare"][game(poe2)]; if s.is_object() { s.clone() } else { first() } }
fn state(p: &Value) -> State { if p["on"] != true { State::Off } else if p["must"] == true { State::Must } else { State::Want } }
/// Picks are kept by the pool: both kinds have some of the same words.
fn key(alt: bool, m: &str) -> String { format!("{}|{m}", KINDS[usize::from(alt)]) }
pub fn pins(tool: &Value, poe2: bool) -> Pins {
    Rc::new(tool["rare"][game(poe2)]["picks"].as_object().into_iter().flatten().filter_map(|(k, p)| match state(p) { State::Off => None, s => Some((k.clone(), s == State::Must)) }).collect())
}

impl View {
    pub fn of(f: &From) -> View {
        let s = set(&f.tool, f.poe2);
        let alt = s["pool"] == KINDS[1];
        let (kinds, mods) = (rare::kinds(f.poe2, alt), &f.read.pools[usize::from(alt)]);
        let found = tags::from_build(&f.build);
        let lit: Vec<&'static str> = if s["tags"].is_array() { let own = words(&s["tags"]); RARE.iter().chain([&OTHER]).map(|t| t.id).filter(|t| own.iter().any(|o| o == t)).collect() } else { found.clone() };
        let picks = &s["picks"];
        let rows: Vec<Row> = mods.iter().map(|m| { let p = &picks[key(alt, &m.key)]; Row { state: state(p), min: p["min"].as_f64(), weight: p["weight"].as_f64().unwrap_or(1.) } }).collect();
        let at: HashMap<&str, usize> = mods.iter().enumerate().map(|(i, m)| (&*m.key, i)).collect();
        let ticked: Vec<usize> = picks.as_object().into_iter().flatten().filter(|(_, p)| state(p) != State::Off)
            .filter_map(|(k, _)| at.get(k.strip_prefix(KINDS[usize::from(alt)])?.strip_prefix('|')?).copied()).collect();
        let typed = !f.query.trim().is_empty();
        let hits = rare::shown(mods, &lit, &f.query);
        // A ticked one stays in view when its tag is off: it's searched for all the same.
        let mut is_hit = vec![false; mods.len()];
        for i in &hits { is_hit[*i] = true }
        let all: Vec<usize> = hits.iter().copied().chain((0..mods.len()).filter(|i| rows[*i].state != State::Off && !is_hit[*i])).collect();
        let rank = |i: usize| {
            let m = &mods[i];
            let pinned = match f.pins.get(&key(alt, &m.key)) { Some(true) => 0, Some(false) => 2, None => if m.tags.contains(&META) { 3 } else { 4 } };
            pinned + if typed && !is_hit[i] { 20 } else { 0 }
        };
        let sides = [true, false].into_iter().filter_map(|prefix| {
            let mut own: Vec<usize> = all.iter().copied().filter(|i| mods[*i].prefix == prefix).collect();
            own.sort_by_key(|i| rank(*i));
            (!own.is_empty()).then(|| Side { prefix, ticked: own.iter().filter(|i| rows[**i].state != State::Off).count(), rows: own })
        }).collect();
        let on: Vec<Ticked> = ticked.iter().map(|i| Ticked { m: &mods[*i], weight: rows[*i].weight, must: rows[*i].state == State::Must }).collect();
        View {
            tags: RARE.iter().chain([&OTHER]).filter_map(|tag| {
                let count = mods.iter().filter(|m| m.tags.contains(&tag.id)).count();
                (count > 0).then(|| Tagged { tag, count, marked: ticked.iter().filter(|i| mods[**i].tags.contains(&tag.id)).count() })
            }).collect(),
            suggested: (kinds.best_total(&on) / 2.).trunc(), musts: on.iter().filter(|t| t.must).count(), hits: hits.len(),
            weighted: weighted(&s, true), need: s["need"].as_u64().unwrap_or(2) as usize, least: s["minWeight"].as_f64(), max_div: max_div(&s),
            poe2: f.poe2, alt, kinds, found, lit, rows, ticked, sides, read: f.read.clone(),
        }
    }
    pub fn mods(&self) -> &[Mod] { &self.read.pools[usize::from(self.alt)] }
    fn ticks(&self) -> Vec<Ticked<'_>> { self.ticked.iter().map(|i| Ticked { m: &self.mods()[*i], weight: self.rows[*i].weight, must: self.rows[*i].state == State::Must }).collect() }

    // ---- changes ----

    fn change(&self, f: impl FnOnce(&mut Value) + Send + 'static) -> Change { let poe2 = self.poe2; Box::new(move |v| f(own(v, poe2))) }
    pub fn flip_tag(&self, id: &'static str) -> Change {
        let (was, off) = (self.lit.clone(), self.lit.contains(&id));
        // On what is kept by then: another tag may have been picked since this was drawn.
        self.change(move |s| {
            let mut lit = if s["tags"].is_array() { words(&s["tags"]) } else { was.into_iter().map(String::from).collect() };
            lit.retain(|t| t != id);
            if !off { lit.push(id.into()) }
            s["tags"] = json!(lit)
        })
    }
    fn put(&self, i: usize, f: impl FnOnce(&mut Map<String, Value>) + Send + 'static) -> Change {
        let k = key(self.alt, &self.mods()[i].key);
        self.change(move |s| {
            let p = place(s, "picks", &k);
            p.entry("on").or_insert(false.into());
            f(p)
        })
    }
    /// Off, want, must, and off again; past four musts a want goes off.
    pub fn step(&self, i: usize) -> Change {
        let (on, must) = match self.rows[i].state { State::Off => (true, false), State::Want if self.musts < MOST_MUSTS => (true, true), _ => (false, false) };
        self.put(i, move |p| { p.insert("on".into(), on.into()); p.insert("must".into(), must.into()); })
    }
    /// A number typed ticks it.
    pub fn set_min(&self, i: usize, min: Option<f64>) -> Change { self.put(i, move |p| { p.insert("min".into(), min.map_or(Value::Null, num)); if min.is_some() { p.insert("on".into(), true.into()); } }) }
    pub fn weigh(&self, i: usize, to: Option<f64>) -> Change { self.put(i, move |p| { p.insert("weight".into(), num(to.filter(|w| *w >= 0.).unwrap_or(1.))); p.insert("on".into(), true.into()); }) }
    pub fn clear(&self) -> Change {
        let own = key(self.alt, "");
        self.change(move |s| if let Some(p) = s["picks"].as_object_mut() { p.retain(|k, _| !k.starts_with(&own)) })
    }
    pub fn set_least(&self, to: Option<f64>) -> Change { self.change(move |s| s["minWeight"] = to.filter(|v| *v >= 0.).map_or(Value::Null, num)) }

    // ---- what it says ----

    fn total(&self) -> f64 { self.least.unwrap_or(self.suggested) }
    pub fn no_fit(&self) -> bool { self.kinds.none_fits(&self.ticks(), self.weighted, self.need) }
    pub fn rule(&self) -> Option<(usize, String)> {
        let n = self.ticked.len();
        if n == 0 { return None }
        Some((self.musts, if self.weighted { format!("{}+ weight", num(self.total())) } else if n == self.musts { "all".into() } else { format!("{} of {}", self.need.min(n - self.musts), n - self.musts) }))
    }
    pub fn summary(&self) -> String {
        let (n, must) = (self.ticked.len(), self.musts);
        if n == 0 { return "Tick the mods you want. Click a tick again for Must: every result has it.".into() }
        if self.no_fit() { return "No one jewel rolls all the ticked mods: the search finds nothing. Untick the ones in different columns.".into() }
        let musts = if must > 0 { format!("{must} must") } else { String::new() };
        let rule = if self.weighted { format!("weighted total {}+{}{musts}", num(self.total()), if must > 0 { ", " } else { "" }) } else { format!("{musts}{}needs {} of the other {}", if must > 0 { ", " } else { "" }, self.need.min(n - must), n - must) };
        let on = match self.kinds.only(&self.ticks()) {
            Some(c) => format!("{}{} only", c.base, self.kinds.also.map_or(String::new(), |a| format!(" or {a}"))),
            None => format!("any {}", if self.kinds.label == "Jewels" { "jewel".into() } else { format!("{} jewel", self.kinds.label) }),
        };
        format!("{n} ticked · {rule} · {on}")
    }
    /// The search, and what is said when the site lacks some of the mods.
    pub fn query(&self) -> Result<(Value, Option<String>), &'static str> {
        let stats = &self.read.stats[usize::from(self.alt)];
        let picks: Vec<Pick> = self.ticked.iter().filter_map(|i| { let (r, (stat, flip)) = (self.rows[*i], stats[*i].clone()?); Some(Pick { stat, flip, min: r.min, weight: r.weight, must: r.state == State::Must }) }).collect();
        if picks.is_empty() { return Err("Tick at least one mod first") }
        let missed = self.ticked.len() - picks.len();
        let (arent, theyre) = if missed == 1 { ("mod isn't", "it's") } else { ("mods aren't", "they're") };
        let said = (missed > 0).then(|| format!("{missed} ticked {arent} on the trade site, so {theyre} left out"));
        Ok((rare::query(&picks, &Rule { weighted: self.weighted, need: self.need, least: Some(self.total()), max_div: self.max_div, category: self.kinds.category, base: self.kinds.base(&self.ticks()) }), said))
    }
    /// What its first two mods are called.
    pub fn name(&self) -> String {
        let bare = |i: &usize| self.mods()[*i].text.trim_start_matches(|c: char| c.is_ascii_digit() || c.is_whitespace() || "+(.-)%".contains(c));
        let n = self.ticked.len();
        format!("{}{}", self.ticked.iter().take(2).map(bare).collect::<Vec<_>>().join(", "), if n > 2 { format!(" +{}", n - 2) } else { String::new() })
    }
    /// Over a mod's tooltip, and under it.
    pub fn told(&self, m: &Mod) -> (String, Vec<String>) {
        let on = self.kinds.cols.iter().enumerate().filter(|(i, _)| m.is_on(*i)).map(|(_, c): (_, &Col)| c.base).collect::<Vec<_>>().join(", ");
        let (word, notes) = match m.from {
            Made::Instilled => ("Instilled ", vec![format!("Instilled by {} on {on}", m.emotions.join(", ")), "Searched as a crafted mod".into()]),
            from => {
                let revealed = from == Made::Desecrated;
                let mut notes = vec![format!("{} on {on}{}", if revealed { "Revealed" } else { "Rolls" }, if self.poe2 && !self.alt { ", and Diamond (it rolls all three)" } else { "" })];
                if revealed { notes.push("Searched as a desecrated mod".into()) }
                (if revealed { "Desecrated " } else { "" }, notes)
            }
        };
        (format!("{word}{} · {}", if m.prefix { "Prefix" } else { "Suffix" }, m.tags.join(", ")), notes)
    }
}
/// The other pool, or a rule of the search.
pub fn set_pool(v: &mut Value, poe2: bool, alt: bool) { own(v, poe2)["pool"] = KINDS[usize::from(alt)].into() }

// ---- saved by name: kept with the build, and those saved with none show for all ----

/// None in use, or none yet; and "Tags only".
const NO_BUILD: [&str; 2] = ["", "none"];
fn places(poe2: bool, build: &str) -> Vec<String> {
    let mut all = vec![build];
    for n in NO_BUILD { if n != build { all.push(n) } }
    all.into_iter().map(|k| format!("{}|{k}", game(poe2))).collect()
}
fn at<'a>(saved: &'a Value, place: &str) -> impl Iterator<Item = (&'a str, &'a Value)> { saved[place].as_array().into_iter().flatten().filter_map(|s| Some((s["name"].as_str()?, &s["state"]))) }
/// The build's own first; a name shows once.
pub fn saved<'a>(tool: &'a Value, poe2: bool, build: &str) -> Vec<(&'a str, &'a Value)> {
    let mut out: Vec<(&str, &Value)> = vec![];
    for p in places(poe2, build) { for s in at(&tool["rare"]["saved"], &p) { if !out.iter().any(|o| o.0 == s.0) { out.push(s) } } }
    out
}
fn place_of(saved: &Value, poe2: bool, build: &str, name: &str) -> Option<String> { places(poe2, build).into_iter().find(|p| at(saved, p).any(|s| s.0 == name)) }
/// Keeps what is ticked now. A name already listed is replaced where it is. True: it's a build's.
pub fn save(entry: &mut Value, poe2: bool, build: &str, name: &str) -> bool {
    let state = own(entry, poe2).clone();
    let all = &mut entry["rare"]["saved"];
    if !all.is_object() { *all = json!({}) }
    let place = place_of(all, poe2, build, name).unwrap_or_else(|| format!("{}|{build}", game(poe2)));
    if !all[&place].is_array() { all[&place] = json!([]) }
    let list = all[&place].as_array_mut().expect("just made");
    list.retain(|s| s["name"] != name);
    list.push(json!({ "name": name, "state": state }));
    of_build(&place)
}
fn of_build(place: &str) -> bool { place.split_once('|').is_some_and(|(_, b)| is_build(b)) }
/// PoE 2 has no builds to read: its own key is no build either.
fn is_build(key: &str) -> bool { !NO_BUILD.contains(&key) && key != "poe2:none" }
/// Whether one saved now under the name is a build's.
pub fn is_with_build(tool: &Value, poe2: bool, build: &str, name: &str) -> bool { place_of(&tool["rare"]["saved"], poe2, build, name).map_or(is_build(build), |p| of_build(&p)) }
pub fn unsave(entry: &mut Value, poe2: bool, build: &str, name: &str) {
    let all = &mut entry["rare"]["saved"];
    if let Some(list) = place_of(all, poe2, build, name).and_then(|p| all[&p].as_array_mut()) { list.retain(|s| s["name"] != name) }
}
pub fn load(entry: &mut Value, poe2: bool, build: &str, name: &str) {
    let Some(state) = saved(entry, poe2, build).into_iter().find(|s| s.0 == name).map(|s| s.1.clone()) else { return };
    *own(entry, poe2) = state;
}

#[cfg(test)]
mod tests {
    use super::*;
    fn a_mod(key: &str, prefix: bool, text: &str, on: u8, tags: &[&'static str]) -> Mod { Mod { key: key.into(), prefix, text: text.into(), span: Some((5., 10.)), tags: tags.to_vec(), on, from: Made::Roll, emotions: vec![] } }
    fn rares() -> Arc<Rares> {
        let list = vec![a_mod("a", true, "(5-10)% increased Fire Damage", 1, &["Fire"]), a_mod("b", true, "(5-10)% increased Cold Damage", 2, &["Cold"]), a_mod("m", true, "Upgrades Radius", 7, &["Meta"]), a_mod("s", false, "+(5-10)% to Fire Resistance", 7, &["Fire", "Defence"])];
        let stats = list.iter().map(|m| (m.key != "b").then(|| (format!("explicit.{}", m.key), false))).collect();
        Arc::new(Rares { pools: [list, vec![]], stats: [stats, vec![]] })
    }
    fn view(tool: &Value, query: &str, pins: &Pins) -> View { View::of(&From { tool: Arc::new(tool.clone()), read: rares(), poe2: false, build: vec!["Ignite"], query: query.into(), pins: pins.clone() }) }

    #[test]
    fn ticks_go_round_and_lead_only_once_pinned() {
        let (mut t, none) = (json!({}), Pins::default());
        let v = view(&t, "", &none);
        assert_eq!((v.lit.clone(), v.sides[0].rows.clone()), (vec!["Fire", "Ailment"], vec![2, 0]));
        v.step(1)(&mut t);
        // Not of a lit tag, but ticked: it stays, after the rest.
        assert_eq!(view(&t, "", &none).sides[0].rows, [2, 0, 1]);
        assert_eq!(view(&t, "", &pins(&t, false)).sides[0].rows, [1, 2, 0]);
        assert_eq!(view(&t, "fire dam", &pins(&t, false)).sides[0].rows, [0, 1]);
        view(&t, "", &none).step(1)(&mut t);
        assert_eq!(view(&t, "", &none).rule(), Some((1, "5+ weight".into())));
        view(&t, "", &none).step(1)(&mut t);
        assert_eq!(view(&t, "", &none).rule(), None);
        view(&t, "", &none).set_min(0, Some(7.))(&mut t);
        view(&t, "", &none).weigh(1, Some(-1.))(&mut t);
        let v = view(&t, "", &none);
        assert_eq!((v.rows[0].state, v.rows[0].min, v.rows[1].weight, v.ticked.clone(), v.name()), (State::Want, Some(7.), 1., vec![1, 0], "increased Cold Damage, increased Fire Damage".into()));
        assert_eq!(v.query().unwrap().1.as_deref(), Some("1 ticked mod isn't on the trade site, so it's left out"));
        v.clear()(&mut t);
        assert!(view(&t, "", &none).ticked.is_empty());
    }
    #[test]
    fn saved_with_the_build_or_for_all() {
        let mut t = json!({});
        assert!(!save(&mut t, false, "none", "all"));
        assert!(save(&mut t, false, "pob:A", "mine"));
        assert_eq!(saved(&t, false, "pob:A").iter().map(|s| s.0).collect::<Vec<_>>(), ["mine", "all"]);
        assert_eq!(saved(&t, false, "pob:B").len(), 1);
        assert!(saved(&t, true, "none").is_empty());
        // Replaced where it is kept.
        set_pool(&mut t, false, true);
        assert!(!save(&mut t, false, "pob:A", "all") && !is_with_build(&t, false, "pob:A", "all"));
        set_pool(&mut t, false, false);
        load(&mut t, false, "pob:B", "all");
        assert_eq!(t["rare"]["poe1"]["pool"], "alt");
        unsave(&mut t, false, "pob:A", "all");
        assert_eq!(saved(&t, false, "pob:A").len(), 1);
    }
}
