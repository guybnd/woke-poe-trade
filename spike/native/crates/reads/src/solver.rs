//! Expedition Solver of PoE 2: whether it watches, the runes you take to the next
//! Remnant, and the glyphs that still need a name. What is marked over the game, and
//! the keys that do it there, are crates/over.
use crate::{value, word};
use serde_json::{Value, json};
use std::collections::HashSet;
use std::sync::Arc;
use woke_feature::{Cx, Feature, Lane, Played, topics};
use woke_over::rules::rune::{self, FoundRow, Rules, Table};

pub const KIND: &str = "woke-runeshape-scan";
/// Its key to watch, by its name in the settings.
const WATCH: &str = "woke-runeshape-scan";
const READ: &str = "woke-runeshape-read";
/// Shows the box that sets where it looks.
const AREA: &str = "woke-runeshape-area";
const TABLE: &str = "data/runeshape-combinations.json";

/// A rune on the list, as its slot shows it.
#[derive(Clone, Debug, PartialEq)]
pub struct Slot { pub id: String, pub name: String, pub title: String, /** "/images/…". */ pub icon: Option<String>, /** What stands there without a picture. */ pub letter: String, /** What the game draws it in; none without a name. */ pub colour: Option<rune::Colour> }
impl Slot {
    pub fn of(id: &str) -> Slot {
        let Some(r) = rune::by_id(id) else { 
            let like: Vec<_> = rune::unnamed(id).map(rune::like).unwrap_or_default().into_iter().map(|r| r.name.as_str()).collect();
            let more = if like.is_empty() { String::new() } else { format!(".\nLooks most like: {}", like.join(", ")) };
            return Slot { id: id.into(), name: "Unnamed rune".into(), title: format!("A gilded rune the scan couldn't name{more}"), icon: None, letter: "?".into(), colour: None }
        };
        let name = r.name.strip_suffix(" Rune").unwrap_or(&r.name);
        Slot {
            id: id.into(), name: name.into(), title: format!("{}: {}", r.name, r.effect), icon: r.icon.then(|| format!("/images/runeshape/{}.png", r.id)),
            letter: name.trim().chars().next().map_or("?".into(), |c| c.to_uppercase().to_string()), colour: Some(r.colour()),
        }
    }
}
/// A rune on the screen that neither its reward nor a known glyph names.
#[derive(Clone, Debug, PartialEq)]
pub struct Unnamed { /** What carrying it goes by. */ pub id: String, pub hash: String, pub hue: i64, /** "Divine Orb, rune 2 of 4". */ pub place: String }

/// What runs of the two ways to read.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Light { #[default] Off, On, /** Another scan has the screen. */ Paused }

/// For its window and card: cheap to make.
#[derive(Clone, Default)]
pub struct State {
    /// The screen is read once, until your next click.
    pub read: Light,
    /// It's read again whenever a panel opens.
    pub watch: Light,
    /// Why it stopped, or didn't start.
    pub message: Option<String>,
    /// The reader can't work here.
    pub problem: Option<String>,
    pub carried: Arc<Vec<Slot>>,
    pub unnamed: Arc<Vec<Unnamed>>,
    /// Where it looks was set by hand.
    pub area: bool,
    /// The icon stays, as it was switched on once.
    pub icon_on: bool,
    /// How often it was switched on: that brings a dismissed icon back.
    pub woken: u32,
    pub prices: bool,
    pub rumours: bool,
    pub read_key: Option<String>,
    pub watch_key: Option<String>,
    pub carry_key: Option<String>,
    pub clear_key: Option<String>,
    pub title: Option<String>,
}
impl State {
    pub fn paused(&self) -> bool { self.read == Light::Paused || self.watch == Light::Paused }
}
pub enum Do {
    /// Reads the screen once; stops such a read when one runs.
    Read,
    /// Watches from now on, or no more; paused, it takes the screen back.
    Watch,
    /// Takes a rune off the list, or puts it on.
    Carry(String),
    Clear,
    /// Undo of that.
    PutBack,
    /// The player says which rune a glyph is.
    Name { of: Unnamed, rune: String },
    /// Shows the box that sets where it looks.
    Area,
    /// Its icon was put away.
    Gone,
}

#[derive(Default)]
pub struct Solver {
    tool: Value,
    running: bool,
    paused: bool,
    once: bool,
    /// It told how it stands: an answer to what we asked before is older.
    heard: bool,
    message: Option<String>,
    problem: Option<String>,
    woken: u32,
    rows: Vec<FoundRow>,
    table: Table,
    unnamed: Arc<Vec<Unnamed>>,
    carried: Arc<Vec<Slot>>,
    /// The list before it was cleared.
    before: Option<Vec<String>>,
    /// Where the reader was told to look: by itself when nothing was said.
    area: Value,
}
impl Solver {
    fn work(&mut self) {
        self.carried = Arc::new(rune::carried(&self.tool).iter().map(|id| Slot::of(id)).collect());
        let mut had = HashSet::new();
        let mut out = vec![];
        for (row, found) in rune::score(&self.rows, &self.table, &Rules::of(&self.tool)).into_iter().zip(&self.rows) {
            let reward = || self.table.reward(&found.text).map_or_else(|| found.text.trim().to_string(), |r| r.name);
            for (k, f) in row.keys.into_iter().zip(&found.keys) {
                if k.rune_id.is_some() || !had.insert(k.carry_id.clone()) { continue }
                let of = Some(reward()).filter(|r| !r.is_empty()).unwrap_or_else(|| "A row".into());
                out.push(Unnamed { id: k.carry_id, hash: f.hash.clone(), hue: f.hue, place: format!("{of}, rune {} of {}", f.cell_index + 1, f.cell_count) });
            }
        }
        self.unnamed = Arc::new(out);
    }
    fn look(&mut self, cx: &mut Cx<Self>) -> bool {
        let now = cx.tool(KIND);
        if now == self.tool { return false }
        self.tool = now;
        self.tell_area(cx);
        self.work();
        true
    }
    /// The reader forgets it with the game it was for.
    fn tell_area(&mut self, cx: &mut Cx<Self>) {
        let area = &self.tool["area"];
        if !cx.played().poe2() || *area == self.area { return }
        self.area = area.clone();
        cx.ask_later(Lane::Files, "runeshape-scan-area", json!({ "area": area }), |_, _, _| ());
    }
    fn watch(&mut self, cx: &mut Cx<Self>) {
        self.message = None;
        cx.changed();
        let op = if self.running && !self.paused && !self.once { "runeshape-scan-stop" } else { "runeshape-scan-start" };
        // What became of it comes as the scan's own event.
        cx.ask_later(Lane::Files, op, Value::Null, |said, me, cx| if let Err(why) = said { me.failed(why, cx) });
    }
    fn failed(&mut self, why: String, cx: &mut Cx<Self>) {
        self.message = Some(why);
        cx.changed();
        cx.show(KIND);
    }
    fn state_is(&mut self, d: &Value, cx: &mut Cx<Self>) {
        let was = (self.running, self.running && !self.once);
        (self.running, self.paused, self.once) = (d["running"] == true, d["paused"] == true, d["once"] == true);
        self.message = word(d, "message");
        if !self.running { self.rows.clear(); self.work() }
        if self.running && !was.0 { cx.show(KIND); self.want_table(cx) }
        if self.running && !self.once && !was.1 {
            self.woken += 1;
            if self.tool["iconOn"] != true { cx.change_tool(KIND, |w| w["iconOn"] = true.into()) }
        }
    }
    /// Anew with each start: the app may have got a newer one.
    fn want_table(&mut self, cx: &mut Cx<Self>) {
        let file = cx.data_root().join(TABLE);
        cx.later(Lane::Files, move || std::fs::read_to_string(file).ok().and_then(|t| Table::parse(&t)), |table, me, cx| if let Some(t) = table { me.table = t; me.work(); cx.changed() });
    }
    fn id(&self) -> &Value { &self.tool["wmId"] }
    fn carry(&self, f: impl FnOnce(&mut Vec<String>), cx: &Cx<Self>) {
        cx.change_tool(KIND, |w| { let mut list = rune::carried(w); f(&mut list); w["carried"] = json!(list) });
    }
}
impl Feature for Solver {
    const KINDS: &'static [&'static str] = &[KIND];
    type State = State;
    type Do = Do;

    fn state(&self) -> State {
        let light = |on: bool| if !self.running || !on { Light::Off } else if self.paused { Light::Paused } else { Light::On };
        let key = |k| word(&self.tool, k);
        State {
            read: light(self.once), watch: light(!self.once), message: self.message.clone(), problem: self.problem.clone(), carried: self.carried.clone(), unnamed: self.unnamed.clone(),
            area: self.tool["area"].is_object(), icon_on: self.tool["iconOn"] == true, woken: self.woken, prices: self.tool["showPrices"] != false, rumours: self.tool["showRumours"] != false,
            read_key: key("scanHotkey"), watch_key: key("hotkey"), carry_key: key("carryHotkey"), clear_key: key("resetHotkey"), title: key("wmTitle"),
        }
    }
    fn start(&mut self, cx: &mut Cx<Self>) {
        self.look(cx);
        cx.changed();
        cx.ask_later(Lane::Files, "runeshape-scan-status", Value::Null, |said, me, cx| if let Ok(now) = value(said) {
            if me.heard { return }
            (me.running, me.paused, me.once) = (now["running"] == true, now["paused"] == true, now["once"] == true);
            if me.running { me.want_table(cx) }
            cx.changed();
        });
        cx.ask_later(Lane::Files, "ocr-check", Value::Null, |said, me, cx| if let Ok(now) = value(said) {
            me.problem = if now["ok"] == true { None } else { word(&now, "message") };
            cx.changed();
        });
    }
    // The settings come back changed, and with them the list.
    fn act(&mut self, what: Do, cx: &mut Cx<Self>) {
        match what {
            Do::Read => { self.message = None; cx.changed(); cx.marks(&format!("{READ}:{}", self.id())) }
            Do::Watch => self.watch(cx),
            Do::Carry(id) => self.carry(|l| if l.contains(&id) { l.retain(|c| *c != id) } else { l.push(id) }, cx),
            Do::Clear => {
                let was = rune::carried(&self.tool);
                if was.is_empty() { return }
                self.before = Some(was);
                self.carry(Vec::clear, cx);
            }
            Do::PutBack => if let Some(was) = self.before.take() { self.carry(|l| *l = was, cx) },
            Do::Name { of, rune } => if rune::by_id(&rune).is_some() {
                cx.change_tool(KIND, |w| {
                    // Named again: the new name takes the old one's place.
                    let mut glyphs = Rules::of(w).glyphs;
                    glyphs.retain(|g| g.0 != of.hash || g.1 != of.hue);
                    glyphs.push((of.hash, of.hue, rune.clone()));
                    w["glyphs"] = json!(glyphs);
                    // On the list without a name: from now on by its name, once.
                    let mut had = HashSet::new();
                    let list: Vec<String> = rune::carried(w).into_iter().map(|c| if c == of.id { rune.clone() } else { c }).filter(|c| had.insert(c.clone())).collect();
                    w["carried"] = json!(list);
                });
            },
            Do::Area => cx.marks(&format!("{AREA}:{}", self.id())),
            Do::Gone => if self.tool["iconOn"] == true { cx.change_tool(KIND, |w| w["iconOn"] = false.into()) },
        }
    }
    fn played(&mut self, was: &Played, cx: &mut Cx<Self>) {
        if was.game == cx.played().game { return }
        // Its reader is another.
        (self.running, self.paused, self.once, self.message, self.area) = (false, false, false, None, Value::Null);
        self.rows.clear();
        self.tell_area(cx);
        self.work();
        cx.changed();
    }
    fn settings(&mut self, cx: &mut Cx<Self>) { if self.look(cx) { cx.changed() } }
    fn key(&mut self, _: &str, _: i64, what: &str, cx: &mut Cx<Self>) { if what == WATCH { self.watch(cx) } }
    fn told(&mut self, topic: &str, d: &Value, cx: &mut Cx<Self>) {
        if topic != topics::RUNESHAPE { return }
        match d["type"].as_str() {
            Some("state") => { self.heard = true; self.state_is(d, cx) }
            Some("clear") => { self.rows.clear(); self.work() }
            Some("reading") => {
                let data = &d["reading"]["data"];
                self.rows = if self.running && data["kind"] == "combos" { serde_json::from_value(data["rows"].clone()).unwrap_or_default() } else { vec![] };
                self.work();
            }
            Some("once") => if let Some(why) = d["failed"].as_str() { return self.failed(why.into(), cx) },
            _ => return,
        }
        cx.changed();
    }
    /// Its key is gone too: nothing else could stop it.
    fn stop(&mut self, cx: &mut Cx<Self>) { if self.running { let _ = cx.ask("runeshape-scan-stop", &Value::Null); } }
}
