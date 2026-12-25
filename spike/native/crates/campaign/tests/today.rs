//! Against today's Campaign and Run timer windows (goldens/campaign): the same
//! logs and clicks, and after each the same steps, times and saved settings.
use serde_json::{Map, Value, json};
use std::collections::{HashMap, HashSet};
use std::io::{BufRead, BufReader};
use woke_campaign::acts::{Band, Campaign, table2};
use woke_campaign::guide::Guide;
use woke_campaign::lab::{self, Fit, LABS};
use woke_campaign::marks::{self, PINS, Racing, Tone};
use woke_campaign::place::{self, Progress};
use woke_campaign::route::{self, Guide2, Kind};
use woke_campaign::runs::{Habits, Leave, RowState, Rules, Run, Store};
use woke_campaign::timeline::{self, Review, Timeline};
use woke_campaign::timer::{Look, Removed, Timer, grouped};
use woke_campaign::words;
use woke_feature::Line;

/// Without what says nothing: today's page writes some of these out, and leaves others.
fn bare(v: &Value) -> Value {
    match v {
        Value::Object(m) => {
            let m: Map<_, _> = m.iter().map(|(k, v)| (k.clone(), bare(v))).filter(|(_, v)| !v.is_null()).collect();
            if m.is_empty() { Value::Null } else { Value::Object(m) }
        }
        Value::Array(a) if a.is_empty() => Value::Null,
        Value::Array(a) => Value::Array(a.iter().map(bare).collect()),
        Value::Bool(false) => Value::Null,
        Value::String(s) if s.is_empty() => Value::Null,
        // JavaScript writes 5.0 as 5.
        Value::Number(n) => n.as_f64().filter(|f| f.fract() == 0.).map_or_else(|| v.clone(), |f| json!(f as i64)),
        _ => v.clone(),
    }
}

#[derive(Default)]
struct Wrong { all: usize, said: Vec<String> }
impl Wrong {
    fn same(&mut self, place: &dyn Fn() -> String, got: &Value, want: &Value) {
        let (got, want) = (bare(got), bare(want));
        if got == want { return }
        self.all += 1;
        if self.said.len() < 12 {
            let cut = |v: &Value| v.to_string().chars().take(900).collect::<String>();
            self.said.push(format!("{}\n   got  {}\n   want {}", place(), cut(&got), cut(&want)));
        }
    }
    fn end(self) { assert!(self.all == 0, "{} differ\n{}", self.all, self.said.join("\n")) }
}

fn lines(game: &str) -> impl Iterator<Item = Value> {
    let file = format!("{}/../../goldens/campaign/{game}.ndjson.gz", env!("CARGO_MANIFEST_DIR"));
    BufReader::new(flate2::read::GzDecoder::new(std::fs::File::open(file).unwrap())).lines().map(|l| serde_json::from_str(&l.unwrap()).unwrap())
}
fn game(poe2: bool) -> Campaign {
    if !poe2 { return Campaign::poe1() }
    let guide: Guide2 = serde_json::from_str(include_str!("../../../../../renderer/public/data/poe2/campaign-route.json")).unwrap();
    Campaign::poe2(guide, Some(&table2()))
}

struct Play { poe2: bool, guide: Guide, timer: Timer, files: HashMap<i64, Timeline>, filled: HashSet<i64>, removed: Option<Removed> }
impl Play {
    fn new(poe2: bool, campaign: &Value, timer: &Value, files: HashMap<i64, Timeline>, now: i64) -> Play {
        let (c, t) = if poe2 { (&campaign["poe2"], &timer["poe2"]) } else { (campaign, timer) };
        let who = |w: &Value| w[if poe2 { "charNamePoe2" } else { "charName" }].as_str().unwrap_or("").to_owned();
        let st: Store = serde_json::from_value(t.clone()).unwrap_or_default();
        let by = Habits { auto_start: timer["autoStart"] != false, only: who(timer), bosses: timer["subSplits"] != false };
        let mut p = Play { poe2, guide: Guide::new(game(poe2), Progress::read(c), who(campaign)), timer: Timer::new(Rules::of(poe2), st, by, now), files, filled: HashSet::new(), removed: None };
        for id in p.timer.trash() { p.files.remove(&id); }
        p.settle();
        p
    }
    fn saved(&self) -> (Value, Value) { (Value::Object(self.guide.progress.save(self.poe2)), serde_json::to_value(&self.timer.st).unwrap()) }
    /// What the feature does after each change.
    fn settle(&mut self) {
        self.timer.stepped(std::mem::take(&mut self.guide.stepped));
        self.timer.put_steps();
        self.keep();
        let old: Vec<i64> = self.timer.st.run.iter().chain(&self.timer.st.history).filter(|r| !r.has_away() && !self.filled.contains(&r.id)).map(|r| r.id).collect();
        for id in old {
            let Some(tl) = self.files.get(&id) else { continue };
            self.filled.insert(id);
            self.timer.fill_away(id, tl);
        }
    }
    fn keep(&mut self) { for n in std::mem::take(&mut self.timer.notes) { self.files.entry(n.run).or_insert_with(|| Timeline::new(n.run)).put(&n); } }
    fn hear(&mut self, list: &Value) {
        let list: Vec<Line> = list.as_array().unwrap().iter().map(|l| Line::new(l[0].as_str().unwrap(), l[1].as_i64().unwrap(), None, self.poe2)).collect();
        let last = list.iter().filter(|l| self.guide.hear(&l.text, l.said.as_ref(), l.at)).last();
        if let Some(l) = last { self.guide.heard(l.at) }
        self.timer.hear(&list);
        self.keep();
        self.timer.stepped(std::mem::take(&mut self.guide.stepped));
        self.timer.is_caught_up();
    }
    fn act(&mut self, a: &Value, now: i64) {
        let id = a["id"].as_i64().unwrap_or(0);
        let who = a["who"].as_str().unwrap_or("");
        match a["do"].as_str().unwrap() {
            "nothing" => {}
            "on" => { self.guide.step_by(1, now); }
            "back" => { self.guide.step_by(-1, now); }
            "pause" => self.timer.toggle_pause(now),
            "start" => self.timer.start(now),
            "end" => self.timer.end(now),
            "follow" => if let Some(only) = self.guide.follow(who, now) { self.guide.only = only },
            "skipTown" => self.timer.st.skip_town ^= true,
            "skipAfk" => self.timer.st.skip_afk ^= true,
            "race" => self.timer.race(id, now),
            "remove" => self.removed = self.timer.remove(id),
            "undo" => if let Some(r) = self.removed.take() { self.timer.undo(r) },
            "options" => self.guide.set_options(place::options(&a["options"])),
            "only" => { self.guide.only = who.into(); self.timer.by.only = who.into(); }
            other => panic!("{other}"),
        }
    }
    fn look(&self, now: i64) -> Value {
        let (g, t) = (&self.guide, &self.timer);
        let p = &g.progress;
        let l = Look::of(&t.st, t.rules, now);
        let ids = |r: &[&Run]| r.iter().map(|r| r.id).collect::<Vec<_>>();
        let (done, quit) = grouped(&t.st.history, t.rules);
        let groups: Vec<_> = [("done", done), ("quit", quit)].iter().filter(|g| !g.1.is_empty()).map(|g| json!([g.0, ids(&g.1)])).collect();
        let mut trash = t.st.timeline_trash.clone();
        trash.sort_unstable();
        let pill = g.pill();
        let racing = l.shown.run.as_ref().map(|run| Racing { rules: t.rules, run, cmp: l.cmp.as_ref(), bosses: t.by.bosses, act: l.act, delta: l.delta, rough: l.rough() });
        let pins: Vec<_> = PINS.iter().map(|p| p.0).collect();
        let progress = g.route.act_progress(p.at.step);
        json!({
            "step": p.at.step, "state": p.at.state,
            "chars": p.chars.iter().map(|(n, c)| json!([n, c.step, c.state.level, c.state.area_id])).collect::<Vec<_>>(),
            "other": g.other_character().map(|o| &o.name),
            "upcoming": g.upcoming(3).iter().map(|s| s.index).collect::<Vec<_>>(),
            "behind": g.behind(1).iter().map(|(s, took)| json!([s.index, took])).collect::<Vec<_>>(),
            "crafts": g.crafts(),
            "actStep": progress.map(|(done, total)| json!({ "done": done, "total": total })),
            "pill": pill.as_ref().map(|p| json!({ "band": match p.band { Band::Safe => "safe", Band::Edge => "edge", Band::Penalty => "penalty" }, "diff": p.diff, "chip": p.chip, "title": p.title })),
            "shows": g.shows(), "badge": g.badge(),
            "run": t.st.run, "history": t.st.history.iter().map(|r| r.id).collect::<Vec<_>>(), "done": groups,
            "compareTo": t.st.compare_to, "trash": trash, "lastLogAt": t.st.last_log_at,
            "total": l.total, "town": l.town,
            "rows": l.rows.iter().map(|r| json!({
                "act": r.act, "state": match r.state { RowState::Done => "done", RowState::Current => "current", RowState::Todo => "todo" },
                "segmentMs": r.segment, "totalMs": r.total, "level": r.level, "cmpTotalMs": r.cmp_total, "cmpSegmentMs": r.cmp_segment, "deltaMs": r.delta, "gold": r.gold,
                "marks": r.marks.iter().map(|m| json!({ "id": m.id, "label": m.label, "totalMs": m.total, "cmpTotalMs": m.cmp_total, "deltaMs": m.delta })).collect::<Vec<_>>(),
            })).collect::<Vec<_>>(),
            "delta": l.delta, "best": [l.best.map(|b| b.0), l.best.map(|b| b.1)], "racing": l.cmp.as_ref().map(|r| r.id), "sum": l.sum_of_best,
            "rough": [l.run_rough, l.cmp_rough], "note": t.st.leave_note(),
            "readouts": marks::readouts(&pins, racing.as_ref(), p.at.state.level, pill.as_ref(), now).iter().map(|r| json!({
                "id": PINS.iter().find(|p| p.0 == r.pin).unwrap().1, "text": r.text, "minCh": Some(r.room).filter(|r| *r > 0.),
                "tone": match r.tone { Tone::Plain => "", Tone::Up => "up", Tone::Down => "down", Tone::Dim => "dim" },
            })).collect::<Vec<_>>(),
        })
    }
}

fn play(w: &mut Wrong, poe2: bool, l: &Value) -> usize {
    let scene = &l["scene"];
    let steps = l["steps"].as_array().unwrap();
    let mut p = Play::new(poe2, &l["begun"]["campaign"], &l["begun"]["timer"], HashMap::new(), steps[0]["at"].as_i64().unwrap());
    let mut want = Map::new();
    let saved = |w: &mut Wrong, p: &Play, want: &Value, at: &str| {
        let (c, t) = p.saved();
        for (tool, got) in [("campaign", c), ("timer", t)] {
            let want = if poe2 { &want[tool]["poe2"] } else { &want[tool] };
            // Which of the dropped runs went first says nothing.
            let sorted = |v: &Value| { let mut v = v.clone(); if let Value::Array(a) = &mut v && a.iter().all(Value::is_i64) { a.sort_by_key(Value::as_i64) } v };
            for (k, v) in got.as_object().unwrap() { w.same(&|| format!("scene {scene} {at}: saved {tool}.{k}"), &sorted(v), &sorted(&want[k])) }
        }
    };
    for (i, s) in steps.iter().enumerate() {
        let now = s["at"].as_i64().unwrap();
        for live in ["live", "back"] { if s[live].is_array() { p.hear(&s[live]) } }
        if s["do"] == "restart" {
            let (c, t) = p.saved();
            let entry = |v: Value, o: &Value| { let mut o = o.clone(); if poe2 { o["poe2"].as_object_mut().unwrap().extend(v.as_object().unwrap().clone()) } else { o.as_object_mut().unwrap().extend(v.as_object().unwrap().clone()) } o };
            p = Play::new(poe2, &entry(c, &s["saved"]["campaign"]), &entry(t, &s["saved"]["timer"]), std::mem::take(&mut p.files), now);
            saved(w, &p, &s["saved"], &format!("step {i}"));
        } else if s["do"].is_string() { p.act(s, now) }
        p.settle();
        want.extend(s["now"].as_object().unwrap().clone());
        let got = p.look(now);
        for (k, v) in got.as_object().unwrap() {
            let did = || { let mut s = s.clone(); s.as_object_mut().unwrap().remove("now"); s.as_object_mut().unwrap().remove("saved"); s.to_string().chars().take(700).collect::<String>() };
            w.same(&|| format!("scene {scene} step {i}: {k}, after {}", did()), v, &want[k]);
        }
    }
    saved(w, &p, &l["saved"], "at the end");
    let files: Map<_, _> = p.files.iter().map(|(id, t)| (id.to_string(), serde_json::to_value(t).unwrap())).collect();
    for (id, want) in l["docs"].as_object().unwrap() { w.same(&|| format!("scene {scene}: timeline {id}"), files.get(id).unwrap_or(&Value::Null), want) }
    for id in files.keys() { w.same(&|| format!("scene {scene}: kept {id}"), &json!(true), &json!(l["docs"].get(id).is_some())) }
    steps.len()
}

fn kind(k: Kind) -> &'static str {
    match k { Kind::Text => "text", Kind::Area => "area", Kind::Town => "town", Kind::Kill => "kill", Kind::Quest => "quest", Kind::Item => "item", Kind::Waypoint => "waypoint", Kind::Portal => "portal", Kind::Logout => "logout", Kind::Trial => "trial", Kind::Craft => "craft", Kind::Dir => "dir", Kind::Generic => "generic" }
}
fn route(w: &mut Wrong, game: &Campaign, l: &Value) {
    let r = game.route(place::options(&l["options"]));
    let parts = |p: &[route::Part]| p.iter().map(|p| json!([kind(p.kind), p.text])).collect::<Vec<_>>();
    w.same(&|| "folded".into(), &json!(r.folded), &l["folded"]);
    w.same(&|| "acts".into(), &json!(r.acts), &l["acts"]);
    w.same(&|| "how many steps".into(), &json!(r.steps.len()), &json!(l["steps"].as_array().unwrap().len()));
    for (s, want) in r.steps.iter().zip(l["steps"].as_array().unwrap()) {
        let got = json!([s.act, s.before, s.after, s.level, s.crafts, s.crafts_at, parts(&s.parts), s.subs.iter().map(|s| parts(s)).collect::<Vec<_>>(), route::hint(s)]);
        w.same(&|| format!("{} step {}", l["options"], s.index), &got, want);
        let want = &l["crafts"][s.index];
        if want.is_array() { w.same(&|| format!("recipes {}", s.index), &json!([words::craft_names(&s.crafts), words::craft_title(&s.crafts)]), want) }
    }
}
fn areas(w: &mut Wrong, g: &Campaign, l: &Value) {
    for a in l["rows"].as_array().unwrap() {
        let id = a[0].as_str().unwrap();
        w.same(&|| format!("area {id}"), &json!([id, g.area_name(id), g.act_of(id), g.is_town(id), g.asleep_after(false, id), g.asleep_after(true, id)]), a);
    }
    w.same(&|| "edition".into(), &json!([g.edition(), g.listed(), if g.poe2 { g.late_acts(&g.route(route::Options::default())) } else { "" }]), &json!([l["edition"], l["listed"], l["late"]]));
}
fn run_of(v: &Value) -> Run { serde_json::from_value(v.clone()).unwrap() }
fn tl_of(v: &Value) -> Timeline { serde_json::from_value(v.clone()).unwrap() }
fn review(w: &mut Wrong, rules: Rules, l: &Value) {
    let leave = Leave { town: l["leave"]["town"] == true, afk: l["leave"]["afk"] == true };
    let of = |r: &str, t: &str, end: Option<i64>| { let run = run_of(&l[r]); Review { end: end.or(timeline::end_sec(&run)), run, tl: tl_of(&l[t]), rules }.without(leave) };
    let (v, c) = (of("run", "tl", l["end"].as_i64()), of("cmp", "cmpTl", None));
    let mut same = |k: &str, got: Value| w.same(&|| format!("review {} {}: {k}", l["run"]["id"], l["leave"]), &got, &l[k]);
    same("visits", v.visits().iter().map(|v| json!({ "areaId": v.area, "name": v.name, "act": v.act, "end": v.end, "town": v.town, "t": v.t, "dur": v.dur, "level": v.level, "levelsUp": v.levels_up, "deaths": v.deaths })).collect());
    same("strips", v.strips(!leave.town).iter().map(|(a, l)| json!([a, l.len()])).collect());
    same("zones", v.zones(Some(&c)).iter().map(|(a, z)| json!({ "act": a, "zones": z.iter().map(|z| json!({ "areaId": z.area, "name": z.name, "town": z.town, "visits": z.visits, "sec": z.sec, "deaths": z.deaths, "cmpSec": z.cmp_sec })).collect::<Vec<_>>() })).collect());
    same("steps", v.steps(Some(&c)).iter().map(|s| json!({ "index": s.index, "text": s.text, "act": s.act, "t": s.t, "took": s.took, "cmpTook": s.cmp_took })).collect());
    same("levels", json!(v.tl.levels()));
    same("deaths", json!(v.tl.deaths()));
    same("summary", json!(match v.tl.deaths() { 0 => v.summary(), n => format!("{} · ☠ {n}", v.summary()) }));
    same("cutEnd", json!(v.end));
    same("cutRun", json!({ "elapsedMs": v.run.elapsed_ms, "splits": v.run.splits, "marks": v.run.marks }));
}
fn old(w: &mut Wrong, rules: Rules, l: &Value) {
    let run = run_of(&l["run"]);
    let heard: Vec<(&str, i64)> = l["heard"].as_array().unwrap().iter().map(|l| (l[0].as_str().unwrap(), l[1].as_i64().unwrap().div_euclid(1000) * 1000)).collect();
    let again = timeline::rebuild(&run, &heard, rules);
    w.same(&|| format!("rebuilt {}", run.id), &serde_json::to_value(&again).unwrap(), &l["again"]);
    let tl = tl_of(&l["tl"]);
    let mut no_afk = tl.clone();
    no_afk.afk = false;
    for (i, tl) in [tl, again, no_afk].iter().enumerate() {
        let mut r = run.clone();
        let did = timeline::fill_away(&mut r, tl, rules);
        w.same(&|| format!("filled {} {i}", run.id), &json!([did, r]), &json!([l["did"][i], l["filled"][i]]));
    }
}
fn labs(w: &mut Wrong, l: &Value) {
    let fit = |f: Option<Fit>| f.map(|f| match f { Fit::Fits => "fits", Fit::Below => "below", Fit::Above => "above" });
    let levels = [None, Some(0), Some(12), Some(33), Some(54), Some(55), Some(67), Some(68), Some(74), Some(75), Some(100)];
    w.same(&|| "lab fit".into(), &json!(levels.map(|lv| LABS.map(|d| fit(d.fit(lv))))), &l["fit"]);
    for r in l["rooms"].as_array().unwrap() { w.same(&|| format!("room {r}"), &json!(lab::of_room(r[0].as_str().unwrap(), r[1].as_i64()).map(lab::Lab::id)), &r[2]) }
    for r in l["stale"].as_array().unwrap() { w.same(&|| format!("layout {r}"), &json!(lab::stale(r[0].as_str().unwrap(), r[1].as_f64().unwrap() as i64)), &r[2]) }
    for r in l["reset"].as_array().unwrap() { w.same(&|| format!("reset {r}"), &json!(lab::until_reset(r[0].as_i64().unwrap())), &r[1]) }
}

fn all(name: &str) {
    let poe2 = name == "poe2";
    let (g, rules) = (game(poe2), Rules::of(poe2));
    let mut w = Wrong::default();
    let mut many: HashMap<String, usize> = HashMap::new();
    for l in lines(name) {
        let kind = l["kind"].as_str().unwrap();
        *many.entry(kind.into()).or_default() += 1;
        match kind {
            "route" => route(&mut w, &g, &l),
            "areas" => areas(&mut w, &g, &l),
            "play" => *many.entry("steps".into()).or_default() += play(&mut w, poe2, &l),
            "review" => review(&mut w, rules, &l),
            "old" => old(&mut w, rules, &l),
            "lab" => labs(&mut w, &l),
            other => panic!("{other}"),
        }
    }
    println!("{name}: {many:?}, {} differ", w.all);
    assert!(many["steps"] > 4000 && many["review"] > 50);
    w.end();
}
#[test]
fn poe1() { all("poe1") }
#[test]
fn poe2() { all("poe2") }
