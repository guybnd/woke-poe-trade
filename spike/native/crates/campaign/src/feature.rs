//! The campaign guide and the run timer at work, with no window open: one part of
//! the app for both, since they hear the same lines and the guide's steps go in
//! the run's timeline. It saves where today's app does, so either can go on from
//! the other: progress and runs in the tools' own settings, a file for each
//! run's timeline.
use crate::acts::{Campaign, Pill};
use crate::build::{Plan, plan};
use crate::guide::Guide;
use crate::marks::Pin;
use crate::place::{Progress, Seen, options};
use crate::route::{Step, hint, text};
use crate::runs::{Habits, Rules, Run, Store};
use crate::timeline::{self, FOLDER, Timeline};
use crate::timer::{Removed, Timer};
use crate::words::craft_chip;
use serde::Deserialize;
use serde_json::{Map, Value, json};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use woke_feature::{Asked, Cx, Doc, Feature, Kept, Lane, Line, Log, Played, topics};
use woke_pob::in_use::{Live, build_of, no_points};
use woke_net::prices::special::{Viscera, VisceraTable};
use woke_settings::{Game, is_module_on, is_on};

pub const GUIDE: &str = "woke-campaign";
pub const TIMER: &str = "woke-run-timer";
const BUILDS: &str = "woke-pob-builds";
const PASSIVES: &str = "data/tree/passive-tree.json";
/// A guide never used starts from so much of the log.
const FIRST_LOOK: i64 = 12 * 3_600_000;

pub enum Do {
    /// A step on (1) or back (-1).
    Step(i64),
    /// Another character seen levelling.
    Follow(String),
    /// Gems of the build bought or taken.
    Got(Vec<String>),
    /// The build's file is read again: PoB may have saved it since.
    Fresh,
    /// The run timer's window opens, on this tab of it.
    Runs(&'static str),
    /// The pinned step's line goes: for this run, or for good.
    HideStep { always: bool },
    Pause,
    Start,
    End,
    /// Town, or AFK time, counted or left out.
    CountTown,
    CountAfk,
    Race(i64),
    RaceBest,
    Remove(i64),
    Undo,
    /// Runs quit early folded or unfolded; it stays so.
    Quits(bool),
    /// A run's timeline is looked at, or none any more.
    Look(Option<i64>),
}

/// What the guide's card and icon draw from.
#[derive(Clone, PartialEq, Debug)]
pub struct Card {
    pub zone: String,
    pub area: String,
    /// The act you stand in.
    pub act: Option<i64>,
    pub who: Option<Seen>,
    /// Seen before its name was: only the level's place is empty then.
    pub level: Option<i64>,
    pub pill: Option<Pill>,
    /// The act of the step, which can be another than the zone's.
    pub head: Option<String>,
    pub progress: Option<(usize, usize)>,
    /// Done last, and how long each took.
    pub behind: Vec<(Step, Option<i64>)>,
    /// The step you're on, and the next.
    pub steps: Vec<Step>,
    /// Recipes of this zone.
    pub crafts: Vec<String>,
    pub other: Option<Seen>,
    /// Your own, for this act and this zone.
    pub note: String,
    pub shows: bool,
    pub badge: Option<String>,
    pub asleep: bool,
    pub pins: Vec<Pin>,
    /// The step kept on screen, and where to go.
    pub steady: Option<(String, Option<String>)>,
    /// The step just come to, to show for a moment where none is kept: another number, another step.
    pub peek: Option<(u32, String)>,
    /// What the build in use says to get (PoE 1).
    pub plan: Option<Arc<Plan>>,
    /// What the boss of this zone drops, this league.
    pub viscera: Vec<Viscera>,
    /// The step keys, back and on, and the one that draws the build on the game's tree.
    pub back_key: Option<String>,
    pub on_key: Option<String>,
    pub tree_key: Option<String>,
    /// What the pinned step can be hidden for: "This run", "This character" or "For now".
    pub now_is: &'static str,
    /// The card's own key was pressed: another number, once more.
    pub hold: u32,
    pub got: Vec<String>,
    pub quest_points: Option<i64>,
}
/// The timeline of a run that is looked at.
#[derive(Clone, PartialEq, Debug)]
pub enum Found { Loading, /** It's made again from the log. */ Reading, Here(Arc<Timeline>), /** `gone`: the log doesn't have it either. */ None { gone: bool } }
#[derive(Clone, PartialEq, Debug)]
pub struct Looking { pub run: i64, pub mine: Found, /** The run beside it. */ pub cmp: Option<(i64, Found)> }

#[derive(Clone)]
pub struct Times { pub rules: Rules, pub st: Arc<Store>, pub bosses: bool, pub looking: Option<Looking>, /** Removed last: it can come back. */ pub removed: Option<i64> }

#[derive(Clone)]
pub struct Shown { pub game: Game, /** When the feature started: it knows nothing of what was asked before. */ pub since: i64, /** None: switched off, or not placed. */ pub guide: Option<Arc<Card>>, pub timer: Option<Times>, /** Runs quit early are unfolded in the timer's window. */ pub quits: bool }

/// One tool's part of the settings, as it was last read or written.
#[derive(Default)]
struct Entry { saved: Map<String, Value>, dirty: bool }
impl Entry {
    fn read(now: Map<String, Value>, entry: &Value) -> Entry { Entry { saved: now.into_iter().map(|(k, _)| { let v = entry[&k].clone(); (k, v) }).collect(), dirty: false } }
    /// Someone else wrote it: settings taken from another device, say.
    fn is_other(&self, entry: &Value) -> bool { self.saved.iter().any(|(k, v)| entry[k] != *v) }
}
fn part(w: &Value, poe2: bool) -> &Value { if poe2 { &w["poe2"] } else { w } }
fn map(v: Value) -> Map<String, Value> { if let Value::Object(m) = v { m } else { Map::new() } }
fn put(settings: &mut Value, kind: &str, poe2: bool, keys: &Map<String, Value>) {
    let Some(w) = settings["widgets"].as_array_mut().and_then(|w| w.iter_mut().find(|w| w["wmType"] == kind)) else { return };
    let at = if poe2 { &mut w["poe2"] } else { w };
    if !at.is_object() { *at = json!({}) }
    for (k, v) in keys { at[k] = v.clone() }
}
/// The character to follow, for each game.
fn who_key(poe2: bool) -> &'static str { if poe2 { "charNamePoe2" } else { "charName" } }

/// In the run timer's own settings.
const QUITS: &str = "quitsOpen";
/// Where today's page keeps the same, in what was brought over from it: "1" or "0".
pub const FOLD: &str = "woke.fold.run-timer-quits";
pub struct Levelling {
    /// Whether they stood open in the app you had: it counts until you fold or open them here.
    before: Box<dyn Fn() -> bool + Send>,
    quits: bool,
    game: Game,
    guide: Option<Guide>,
    timer: Option<Timer>,
    kept: [Entry; 2],
    /// The run's timeline that is written now.
    tl: Option<Doc<Timeline>>,
    /// Which run that is.
    of: i64,
    /// Runs whose town and AFK time was looked for in their timelines.
    asked: HashSet<i64>,
    /// Those that have none.
    without: HashSet<i64>,
    looking: Option<i64>,
    found: HashMap<i64, Found>,
    removed: Option<Removed>,
    /// The timelines of runs removed before this start are gone, for each game.
    cleared: [bool; 2],
    look: Value,
    peek: Option<(u32, String)>,
    session: i64,
    hold: u32,
    plan: Option<Arc<Plan>>,
    /// What the plan was made of, and the number of the read that counts.
    planned: Value,
    tree_key: Option<String>,
    read: u64,
    /// The last read of your character, and which passives cost no point.
    character: Value,
    free: Option<Arc<HashSet<u64>>>,
    viscera: Option<VisceraTable>,
}
impl Default for Levelling {
    fn default() -> Levelling {
        Levelling { before: Box::new(|| false), quits: false, game: Game::Poe1, guide: None, timer: None, kept: Default::default(), tl: None, of: 0, asked: HashSet::new(), without: HashSet::new(), looking: None, found: HashMap::new(), removed: None, cleared: [false; 2], look: Value::Null, peek: None, session: 0, hold: 0, plan: None, planned: Value::Null, tree_key: None, read: 0, character: Value::Null, free: None, viscera: None }
    }
}
impl Levelling {
    pub fn as_before(before: impl Fn() -> bool + Send + 'static) -> Levelling { Levelling { before: Box::new(before), ..Levelling::default() } }
    fn quits_open(&self, cx: &Cx<Self>) -> bool { cx.tool(TIMER)[QUITS].as_bool().unwrap_or_else(|| (self.before)()) }
    fn poe2(&self) -> bool { self.game == Game::Poe2 }
    fn campaign(&self, cx: &Cx<Self>) -> Campaign { Campaign::load(&cx.data_root(), self.poe2()) }

    // ---- the settings ----

    /// What a new guide starts with, and what one saved long ago lacks. The run timer is
    /// placed beside it, once: taken off the screen later, it stays off.
    fn fill(cx: &Cx<Self>, game: Game) {
        let mut all = json!({ "charName": "", "actNotes": {}, "zoneNotes": [], "showBuild": true, "cardSteps": 3, "cardBehind": 1, "pins": [], "hotkeyCard": null, "hotkeyNext": null, "hotkeyPrev": null });
        let route = json!({ "leagueStart": true, "library": true, "bandit": "kill" });
        let settings = cx.settings();
        let w = cx.tool(GUIDE);
        if w.is_null() { return }
        // One just added in Settings: it's listed there once it's no longer bare.
        let bare = w["wmFlags"].as_array().is_none_or(|f| f.iter().any(|f| f == "uninitialized"));
        let part_lacks = part(&w, game == Game::Poe2)["route"].is_null();
        let lacks: Vec<String> = all.as_object().unwrap().keys().filter(|k| w.get(k.as_str()).is_none()).cloned().collect();
        let places = w["timerPlaced"] != true;
        if !bare && !part_lacks && lacks.is_empty() && !places && w["hintPinAdded"] == true { return }
        let timer = places && is_on(game, &settings, TIMER);
        cx.change(|v| {
            put(v, GUIDE, false, &lacks.iter().map(|k| (k.clone(), all[k].take())).collect());
            if part_lacks { put(v, GUIDE, game == Game::Poe2, &map(json!({ "route": route }))) }
            let Some(list) = v["widgets"].as_array_mut() else { return };
            if let Some(w) = list.iter_mut().find(|w| w["wmType"] == GUIDE) {
                w["timerPlaced"] = true.into();
                if bare { (w["wmFlags"], w["wmTitle"]) = (json!(["invisible-on-blur", "menu::skip"]), "Campaign".into()) }
                // The step alone says what, the hint where: both for who pinned the step.
                if w["hintPinAdded"] != true && let Some(p) = w["pins"].as_array_mut() && let Some(i) = p.iter().position(|p| p == "step") && !p.iter().any(|p| p == "hint") { p.insert(i + 1, "hint".into()) }
                w["hintPinAdded"] = true.into();
            }
            if timer && !list.iter().any(|w| w["wmType"] == TIMER) {
                let id = list.iter().filter_map(|w| w["wmId"].as_i64()).max().unwrap_or(0) + 1;
                list.push(json!({ "wmId": id, "wmType": TIMER, "wmTitle": "", "wmWants": "hide", "wmZorder": null, "wmFlags": ["uninitialized"] }));
            }
        });
    }
    fn wants(cx: &Cx<Self>, game: Game, kind: &str) -> Value { if is_on(game, &cx.settings(), kind) { cx.tool(kind) } else { Value::Null } }
    fn read_guide(&mut self, w: &Value, cx: &Cx<Self>) {
        self.peek = None;
        self.guide = (!w.is_null()).then(|| {
            let p = part(w, self.poe2());
            let progress = Progress::read(p);
            self.kept[0] = Entry::read(progress.save(self.poe2()), p);
            Guide::new(self.campaign(cx), progress, w[who_key(self.poe2())].as_str().unwrap_or("").into())
        });
    }
    fn habits(&self, w: &Value) -> Habits { Habits { auto_start: w["autoStart"] != false, only: w[who_key(self.poe2())].as_str().unwrap_or("").into(), bosses: w["subSplits"] != false } }
    fn read_timer(&mut self, w: &Value, cx: &mut Cx<Self>) {
        self.asked.clear();
        self.without.clear();
        self.timer = (!w.is_null()).then(|| {
            let p = part(w, self.poe2());
            let st: Store = serde_json::from_value(p.clone()).unwrap_or_default();
            self.kept[1] = Entry::read(map(serde_json::to_value(&st).unwrap_or_default()), p);
            Timer::new(Rules::of(self.poe2()), st, self.habits(w), cx.now())
        });
        let poe2 = self.poe2();
        let Some(t) = &mut self.timer else { return };
        // Those removed before this start. One removed since can still come back.
        if !std::mem::replace(&mut self.cleared[usize::from(poe2)], true) {
            let trash = t.trash();
            if !trash.is_empty() { self.kept[1].dirty = true }
            for id in trash { cx.ask_later(Lane::Files, "doc-delete", at(id), |_, _, _| {}) }
        }
        self.removed.take_if(|r| t.st.history.iter().any(|h| h.id == r.id()));
        self.fill_away(cx);
    }
    fn read(&mut self, cx: &mut Cx<Self>) {
        self.game = cx.played().game;
        Levelling::fill(cx, self.game);
        self.look = cx.tool(GUIDE);
        self.read_guide(&Levelling::wants(cx, self.game, GUIDE), cx);
        self.read_timer(&Levelling::wants(cx, self.game, TIMER), cx);
        self.know_viscera(cx);
        self.look_at_build(false, cx);
        cx.changed();
    }
    /// Both in one go: a line of the log often changes both.
    fn save(&mut self, cx: &Cx<Self>) {
        let poe2 = self.poe2();
        let guide = self.guide.as_ref().filter(|_| self.kept[0].dirty).map(|g| g.progress.save(poe2));
        let timer = self.timer.as_ref().filter(|_| self.kept[1].dirty).map(|t| map(serde_json::to_value(&t.st).unwrap_or_default()));
        if guide.is_none() && timer.is_none() { return }
        cx.change(|v| {
            for (kind, keys) in [(GUIDE, &guide), (TIMER, &timer)] { if let Some(k) = keys { put(v, kind, poe2, k) } }
        });
        for (kept, keys) in self.kept.iter_mut().zip([guide, timer]) { if let Some(saved) = keys { *kept = Entry { saved, dirty: false } } }
    }

    // ---- timelines ----

    /// What the run and the guide had for the timelines goes in their files.
    fn write_notes(&mut self, cx: &Cx<Self>) {
        let Some(t) = &mut self.timer else { return };
        let notes = std::mem::take(&mut t.notes);
        for group in notes.chunk_by(|a, b| a.run == b.run) {
            let (id, group) = (group[0].run, group.to_vec());
            let doc = self.tl.get_or_insert_with(|| Doc::new(FOLDER, &id.to_string()));
            doc.turn_to(FOLDER, &id.to_string());
            self.of = id;
            doc.update(cx, move |tl| for n in &group { tl.put(n); });
            if self.found.contains_key(&id) { self.found.insert(id, Found::Here(Arc::new(doc.get().clone()))); }
        }
    }
    /// Its timeline, when that is the one at hand.
    fn at_hand(&self, id: i64) -> Option<&Timeline> { self.tl.as_ref().filter(|d| self.of == id && d.ready()).map(Doc::get) }
    /// Runs timed before town and AFK time were kept get them from their timelines, once.
    /// One without a timeline is read back from the log only when a switch leaves time out.
    fn fill_away(&mut self, cx: &mut Cx<Self>) {
        let Some(t) = &self.timer else { return };
        let leaves = t.st.leave().any();
        let runs: Vec<Run> = t.st.run.iter().chain(&t.st.history).filter(|r| !r.has_away()).cloned().collect();
        for r in runs {
            if let Some(tl) = self.at_hand(r.id).cloned() { self.asked.insert(r.id); self.away_from(r.id, &tl, cx); continue }
            if self.asked.insert(r.id) || (self.without.contains(&r.id) && r.finished && leaves) { self.timeline_of(r, leaves, cx) }
        }
    }
    fn away_from(&mut self, id: i64, tl: &Timeline, cx: &mut Cx<Self>) {
        if self.timer.as_mut().is_some_and(|t| t.fill_away(id, tl)) { self.kept[1].dirty = true; cx.changed() }
    }
    /// Reads a run's timeline. `again`: made again from the log when it has none.
    fn timeline_of(&mut self, run: Run, again: bool, cx: &mut Cx<Self>) {
        let (id, game) = (run.id, self.game);
        cx.ask_later(Lane::Files, "doc-get-strict", at(id), move |said, f, cx| {
            // Not now, or another version's: tried again when it's next asked for.
            let Ok(tl) = said.and_then(|t| serde_json::from_str::<Option<Timeline>>(&t).map_err(|e| e.to_string())) else {
                f.asked.remove(&id);
                f.has(id, Found::None { gone: false }, cx);
                return
            };
            match tl {
                Some(tl) => f.came(id, game, tl, cx),
                None if again && run.finished => {
                    f.without.remove(&id);
                    f.has(id, Found::Reading, cx);
                    f.read_log(run, game, cx);
                }
                None => { f.without.insert(id); f.has(id, Found::None { gone: false }, cx) }
            }
        });
    }
    fn read_log(&mut self, run: Run, game: Game, cx: &mut Cx<Self>) {
        let id = run.id;
        let to = run.ended_at.unwrap_or(run.started_at + run.elapsed_ms.max(0) + 7 * 24 * 3_600_000);
        #[derive(Deserialize)]
        struct Lines { path: Option<String>, #[serde(default)] lines: Vec<String> }
        cx.ask_later_in(game, Lane::Files, "game-log-range", json!({ "from": run.started_at - 1000, "to": to, "sessions": true }), move |said: Asked, f, cx| {
            // Another game's log by now, or none to read: not an answer.
            let lines = said.ok().and_then(|t| serde_json::from_str::<Lines>(&t).ok()).filter(|l| l.path.is_some() && f.game == game);
            // Not asked for again by itself: a log that can't be read costs the same each time.
            let Some(l) = lines else { f.has(id, Found::None { gone: false }, cx); return };
            let lines: Vec<(&str, i64)> = l.lines.iter().filter_map(|l| Some((l.as_str(), woke_background::line_time(l.as_bytes())?))).collect();
            let tl = timeline::rebuild(&run, &lines, Rules::of(game == Game::Poe2));
            // An empty one is kept too, so it isn't looked for again.
            let doc = json!({ "collection": FOLDER, "key": id.to_string(), "value": tl });
            cx.ask_later(Lane::Files, "doc-put", doc, |_, _, _| {});
            f.came(id, game, tl, cx);
        });
    }
    fn came(&mut self, id: i64, game: Game, tl: Timeline, cx: &mut Cx<Self>) {
        if self.game != game { return }
        self.away_from(id, &tl, cx);
        self.save(cx);
        self.has(id, if tl.ev.is_empty() { Found::None { gone: true } } else { Found::Here(Arc::new(tl)) }, cx);
    }
    /// For the one looking, if it's still that one.
    fn has(&mut self, id: i64, found: Found, cx: &mut Cx<Self>) { if let Some(f) = self.found.get_mut(&id) { *f = found; cx.changed() } }
    /// The run beside the one looked at: the one raced, else the best of the others.
    fn beside(&self, id: i64) -> Option<i64> { let t = self.timer.as_ref()?; Some(t.rules.racing_but(&t.st, Some(id))?.id) }
    fn look_at(&mut self, id: Option<i64>, cx: &mut Cx<Self>) {
        self.looking = id;
        let both: Vec<i64> = id.into_iter().chain(id.and_then(|id| self.beside(id))).collect();
        self.found.retain(|id, _| both.contains(id));
        for id in both {
            if self.found.contains_key(&id) { continue }
            if let Some(tl) = self.at_hand(id) { self.found.insert(id, Found::Here(Arc::new(tl.clone()))); continue }
            let Some(run) = self.timer.as_ref().and_then(|t| t.st.run.iter().chain(&t.st.history).find(|r| r.id == id)).cloned() else { continue };
            self.found.insert(id, Found::Loading);
            self.timeline_of(run, true, cx);
        }
    }

    // ---- the guide ----

    /// The guide moved: the run timer keeps when, and the icon shows the next step.
    fn moved(&mut self, live: bool) {
        let Some(g) = &mut self.guide else { return };
        let steps = std::mem::take(&mut g.stepped);
        if steps.is_empty() { return }
        if let Some(t) = &mut self.timer { t.stepped(steps) }
        if live && let Some(s) = g.current().filter(|_| !g.progress.at.state.zone.is_empty()) {
            self.peek = Some((self.peek.as_ref().map_or(0, |p| p.0) + 1, format!("Next: {}", text(&s.parts))));
        }
    }
    fn step(&mut self, by: i64, now: i64) {
        if self.guide.as_mut().is_some_and(|g| g.step_by(by, now)) { self.kept[0].dirty = true; self.moved(true) }
    }
    /// What the pinned step's line is hidden for: the run going, else the character, else this start of the app.
    fn hidden_for(&self) -> String {
        if let Some(r) = self.timer.as_ref().and_then(|t| t.st.run.as_ref()).filter(|r| !r.finished) { return format!("run:{}", r.id) }
        match self.guide.as_ref().map(|g| &g.progress.at.state.char_name).filter(|n| !n.is_empty()) { Some(n) => format!("char:{n}"), None => format!("session:{}", self.session) }
    }
    fn note(&self, g: &Guide) -> String {
        let s = &g.progress.at.state;
        let zone = s.zone.to_lowercase();
        let mine = |n: &&Value| !zone.is_empty() && woke_base::text::trim(n["zone"].as_str().unwrap_or("")).to_lowercase() == zone;
        let of_zone = self.look["zoneNotes"].as_array().into_iter().flatten().filter(mine).filter_map(|n| n["text"].as_str());
        let of_act = s.act.and_then(|a| self.look["actNotes"][if self.poe2() { format!("poe2-{a}") } else { a.to_string() }].as_str()).map(woke_base::text::trim);
        of_zone.chain(of_act).filter(|t| !woke_base::text::trim(t).is_empty()).collect::<Vec<_>>().join("\n\n")
    }
    fn card(&self, g: &Guide) -> Card {
        let s = &g.progress.at.state;
        let count = |k: &str| self.look[k].as_f64().unwrap_or(0.).max(0.) as usize;
        let current = g.current();
        let crafts = g.crafts();
        let pins: Vec<Pin> = self.look["pins"].as_array().into_iter().flatten().filter_map(|p| Pin::of(p.as_str()?)).collect();
        let chip = craft_chip(&crafts);
        let steady = current.filter(|_| pins.contains(&Pin::Step) && self.look["stepHiddenFor"].as_str() != Some(&self.hidden_for()))
            .map(|c| (format!("{}{}{chip}", text(&c.parts), if chip.is_empty() { "" } else { " " }), hint(c).filter(|_| pins.contains(&Pin::Hint))));
        Card {
            zone: s.zone.clone(), area: s.area_id.clone(), act: g.game.act_of(&s.area_id),
            who: s.level.filter(|_| !s.char_name.is_empty()).map(|level| Seen { name: s.char_name.clone(), class: s.class_name.clone(), level }),
            level: s.level,
            pill: g.pill(),
            head: current.map(|c| g.game.act_label(c.act)),
            progress: g.route.act_progress(g.progress.at.step),
            behind: g.behind(count("cardBehind")).into_iter().map(|(s, took)| (s.clone(), took)).collect(),
            steps: g.upcoming(count("cardSteps")).into_iter().cloned().collect(),
            crafts,
            other: g.other_character().cloned(),
            note: self.note(g),
            shows: g.shows(), badge: g.badge(), asleep: s.asleep,
            peek: self.peek.clone(),
            pins, steady,
            plan: self.plan.clone(),
            viscera: self.viscera.iter().flat_map(|t| t.in_zone(&s.zone, g.game.act_of(&s.area_id).and_then(|a| a.try_into().ok()))).map(|h| h.v.clone()).collect(),
            back_key: self.key_of("hotkeyPrev"), on_key: self.key_of("hotkeyNext"), tree_key: self.tree_key.clone(),
            now_is: if self.run_goes() { "This run" } else if s.char_name.is_empty() { "For now" } else { "This character" },
            hold: self.hold,
            got: s.gems_got.clone(),
            quest_points: s.quest_points,
        }
    }
    fn key_of(&self, k: &str) -> Option<String> { self.look[k].as_str().filter(|k| !k.is_empty()).map(Into::into) }
    fn run_goes(&self) -> bool { self.timer.as_ref().and_then(|t| t.st.run.as_ref()).is_some_and(|r| !r.finished) }

    // ---- the build in use ----

    /// Reads it again where something it goes by is another. `anew`: also when nothing is.
    fn look_at_build(&mut self, anew: bool, cx: &mut Cx<Self>) {
        let settings = cx.settings();
        let guide = self.guide.as_ref().filter(|_| !self.poe2() && self.look["showBuild"] != false && is_on(self.game, &settings, BUILDS));
        let pob = cx.tool(BUILDS);
        self.tree_key = if pob["treeHotkey"].is_null() && pob.get("treeHotkey").is_none() { Some("Alt + T".into()) } else { pob["treeHotkey"].as_str().map(Into::into) };
        let Some((guide, (dir, rel, now))) = guide.and_then(|g| Some((g, build_of(&pob, &cx.tool(GUIDE), false)?))) else {
            self.read += 1;
            if self.plan.take().is_some() { cx.changed() }
            self.planned = Value::Null;
            return
        };
        let s = &guide.progress.at.state;
        let town = guide.game.is_town(&s.area_id);
        let live = self.free.as_ref().and_then(|free| Live::of(&self.character, &s.char_name, now.level, free));
        let mark = json!([dir, rel, format!("{now:?}"), live.as_ref().map(|l| l.have), s.class_name, s.gems_got, town]);
        if mark == self.planned && !anew { return }
        self.planned = mark;
        self.read += 1;
        let (read, who, got) = (self.read, s.class_name.clone(), s.gems_got.clone());
        cx.ask_later(Lane::Aside, "pob-xml", json!({ "dir": dir, "relPath": rel }), move |said, f, cx| {
            if f.read != read { return }
            // One that can't be read is as none; the builds window says why.
            let xml = said.ok().and_then(|t| serde_json::from_str::<String>(&t).ok());
            let new = xml.map(|x| Arc::new(plan(&x, &now, live.as_ref(), &who, &got, town)));
            if new != f.plan { f.plan = new; cx.changed() }
        });
    }
    /// Your real passive points say better than your level which tree you're on.
    fn know_character(&mut self, status: &Value, cx: &mut Cx<Self>) {
        self.character = status["snapshot"].clone();
        self.know_free(cx);
        self.look_at_build(false, cx);
    }
    fn know_free(&mut self, cx: &Cx<Self>) {
        if self.free.is_none() && self.character.is_object() {
            let file = cx.data_root().join(PASSIVES);
            self.free = std::fs::read(file).ok().and_then(|t| no_points(&serde_json::from_slice(&t).ok()?)).map(Arc::new);
        }
    }
    /// The read kept from before; nothing is asked of the site.
    fn ask_character(&self, cx: &mut Cx<Self>) {
        if self.poe2() { return }
        cx.ask_later(Lane::Aside, topics::CHARACTER, json!({}), |said, f, cx| if let Some(s) = said.ok().and_then(|t| serde_json::from_str(&t).ok()) && !f.poe2() && !f.character.is_object() { f.know_character(&s, cx) });
    }
    /// The guide goes on from here in the log.
    fn guide_since(&self, cx: &Cx<Self>) -> Option<i64> { self.guide.as_ref().map(|g| match g.progress.at.state.updated_at { 0 => cx.now() - FIRST_LOOK, at => at }) }
    fn know_viscera(&mut self, cx: &Cx<Self>) {
        let on = !self.poe2() && self.guide.is_some() && is_module_on(self.game, &cx.settings(), "wickerman");
        if !on { self.viscera = None } else if self.viscera.is_none() { self.viscera = Some(VisceraTable::read(&cx.data_root()).unwrap_or_default()) }
    }
    /// The run timer's window: opened on this tab, or shut when it's there.
    fn toggle_runs(&self, cx: &Cx<Self>) {
        if cx.overlay_up() && cx.tool(TIMER)["wmWants"] == "show" { cx.change_tool(TIMER, |w| w["wmWants"] = "hide".into()) } else { cx.open(TIMER, json!({ "tab": "splits" })) }
    }
    /// After anything that happened: files, settings, windows.
    fn after(&mut self, cx: &mut Cx<Self>) {
        self.write_notes(cx);
        self.fill_away(cx);
        // Another run may be the one to put beside it now.
        if self.looking.is_some() { self.look_at(self.looking, cx) }
        self.save(cx);
        self.look_at_build(false, cx);
        cx.changed();
    }
}
fn at(run: i64) -> Value { json!({ "collection": FOLDER, "key": run.to_string() }) }

impl Feature for Levelling {
    const KINDS: &'static [&'static str] = &[GUIDE, TIMER];
    type State = Shown;
    type Do = Do;

    fn state(&self) -> Shown {
        Shown {
            game: self.game,
            since: self.session,
            quits: self.quits,
            guide: self.guide.as_ref().map(|g| Arc::new(self.card(g))),
            timer: self.timer.as_ref().map(|t| Times {
                rules: t.rules, st: Arc::new(t.st.clone()), bosses: t.by.bosses, removed: self.removed.as_ref().map(Removed::id),
                looking: self.looking.and_then(|run| Some(Looking { run, mine: self.found.get(&run)?.clone(), cmp: self.beside(run).and_then(|c| Some((c, self.found.get(&c)?.clone()))) })),
            }),
        }
    }
    fn start(&mut self, cx: &mut Cx<Self>) {
        self.session = cx.now();
        self.quits = self.quits_open(cx);
        self.read(cx);
        self.ask_character(cx);
    }

    fn back_to(&self, cx: &Cx<Self>) -> Option<i64> {
        self.guide_since(cx).into_iter().chain(self.timer.as_ref().map(|t| t.st.last_log_at)).min()
    }
    fn log(&mut self, log: Log<'_>, cx: &mut Cx<Self>) {
        // Each goes on from the second it had last. More of a log it followed is all new.
        let old = matches!(log, Log::Back { anew: true, .. });
        let new = |since: i64| { let from = log.lines().partition_point(|l| old && l.at <= since.div_euclid(1000) * 1000); &log.lines()[from..] };
        let mut changed = false;
        let since = self.guide_since(cx).unwrap_or(0);
        if let Some(g) = &mut self.guide {
            let mut last = None;
            for l in new(since) { if g.hear(&l.text, l.said.as_ref(), l.at) { last = Some(l.at) } }
            if let Some(at) = last { g.heard(at); self.kept[0].dirty = true; changed = true }
        }
        if let Some(t) = &mut self.timer {
            let lines: &[Line] = new(t.st.last_log_at);
            if t.hear(lines) { self.kept[1].dirty = true; changed = true }
        }
        self.moved(log.live());
        if let Some(t) = &mut self.timer { t.is_caught_up(); changed |= !t.notes.is_empty() }
        if changed { self.after(cx) }
    }
    fn played(&mut self, was: &Played, cx: &mut Cx<Self>) {
        if was.game == cx.played().game { return }
        self.stop(cx);
        (self.looking, self.found, self.viscera, self.free, self.removed) = (None, HashMap::new(), None, None, None);
        self.read(cx);
        if !self.character.is_object() { self.ask_character(cx) } else { self.know_free(cx) }
    }
    fn settings(&mut self, cx: &mut Cx<Self>) {
        let poe2 = self.poe2();
        if self.look != cx.tool(GUIDE) { Levelling::fill(cx, self.game) }
        let had = [self.guide.is_some(), self.timer.is_some()];
        self.look = cx.tool(GUIDE);
        self.quits = self.quits_open(cx);
        let [guide, timer] = [GUIDE, TIMER].map(|k| Levelling::wants(cx, self.game, k));
        if self.guide.is_some() == guide.is_null() || self.guide.is_some() && self.kept[0].is_other(part(&guide, poe2)) { self.read_guide(&guide, cx) }
        if self.timer.is_some() == timer.is_null() || self.timer.is_some() && self.kept[1].is_other(part(&timer, poe2)) { self.read_timer(&timer, cx) }
        if let Some(g) = &mut self.guide {
            g.only = guide[who_key(poe2)].as_str().unwrap_or("").into();
            let now = options(&part(&guide, poe2)["route"]);
            if now != g.progress.options { g.set_options(now); self.kept[0].dirty = true }
        }
        // What the log said while that one was off: the other goes on from where it is.
        if !had[0] && self.guide.is_some() || !had[1] && self.timer.is_some() { cx.read_log_again() }
        let by = self.habits(&timer);
        if let Some(t) = &mut self.timer { t.by = by }
        self.save(cx);
        self.know_viscera(cx);
        self.look_at_build(false, cx);
        cx.changed();
    }
    fn act(&mut self, what: Do, cx: &mut Cx<Self>) {
        let now = cx.now();
        match what {
            Do::Step(by) => self.step(by, now),
            Do::Follow(name) => {
                let Some(g) = &mut self.guide else { return };
                if let Some(only) = g.follow(&name, now) { let key = who_key(g.game.poe2); cx.change_tool(GUIDE, |w| w[key] = only.into()) }
                self.kept[0].dirty = true;
            }
            Do::Got(gems) => {
                let Some(g) = &mut self.guide else { return };
                let got = &mut g.progress.at.state.gems_got;
                got.retain(|n| !gems.contains(n));
                got.extend(gems);
                self.kept[0].dirty = true;
            }
            Do::HideStep { always: false } => { let key = self.hidden_for(); cx.change_tool(GUIDE, |w| w["stepHiddenFor"] = key.into()) }
            Do::HideStep { always: true } => cx.change_tool(GUIDE, |w| if let Some(p) = w["pins"].as_array_mut() { p.retain(|p| p != "step" && p != "hint") }),
            Do::Look(id) => { self.look_at(id, cx); cx.changed(); return }
            Do::Fresh => return self.look_at_build(true, cx),
            Do::Quits(open) => { self.quits = open; cx.change_tool(TIMER, |w| w[QUITS] = open.into()); cx.changed(); return }
            Do::Runs(tab) => return cx.open(TIMER, json!({ "tab": tab })),
            what => {
                let Some(t) = &mut self.timer else { return };
                match what {
                    Do::Pause => t.toggle_pause(now),
                    Do::Start => t.start(now),
                    Do::End => t.end(now),
                    Do::CountTown => t.st.skip_town ^= true,
                    Do::CountAfk => t.st.skip_afk ^= true,
                    Do::Race(id) => t.race(id, now),
                    Do::RaceBest => t.st.compare_to = None,
                    Do::Remove(id) => { if let Some(r) = t.remove(id) { self.removed = Some(r) } if self.looking == Some(id) { self.looking = None } }
                    Do::Undo => if let Some(r) = self.removed.take() { t.undo(r) },
                    _ => {}
                }
                self.kept[1].dirty = true;
            }
        }
        self.look = cx.tool(GUIDE);
        if let Some(t) = &mut self.timer { t.put_steps() }
        self.after(cx);
    }
    /// Newer shared data: PoE 2's guide is in it.
    fn told(&mut self, topic: &str, data: &Value, cx: &mut Cx<Self>) {
        if topic == topics::CHARACTER && !self.poe2() { return self.know_character(data, cx) }
        if topic != topics::DATA { return }
        (self.viscera, self.free) = (None, None);
        self.know_viscera(cx);
        self.know_free(cx);
        if !self.poe2() || self.guide.is_none() { self.look_at_build(false, cx); return cx.changed() }
        let game = self.campaign(cx);
        if let Some(g) = &mut self.guide { g.set_game(game); self.kept[0].dirty = true }
        self.after(cx);
    }
    fn key(&mut self, kind: &str, _id: i64, what: &str, cx: &mut Cx<Self>) {
        // Past the campaign the route stays put.
        let awake = self.guide.as_ref().is_some_and(|g| !g.progress.at.state.asleep);
        match (kind, what) {
            (GUIDE, "next") if awake => self.act(Do::Step(1), cx),
            (GUIDE, "prev") if awake => self.act(Do::Step(-1), cx),
            (GUIDE, "card") => { self.hold += 1; cx.changed() }
            (TIMER, "pause") => self.act(Do::Pause, cx),
            (TIMER, "splits") => self.toggle_runs(cx),
            _ => {}
        }
    }
    fn docs(&mut self) -> Vec<&mut dyn Kept> { self.tl.iter_mut().map(|d| d as &mut dyn Kept).collect() }
    fn stop(&mut self, cx: &mut Cx<Self>) {
        for (kept, on) in self.kept.iter_mut().zip([self.guide.is_some(), self.timer.is_some()]) { kept.dirty |= on }
        self.save(cx);
    }
}
