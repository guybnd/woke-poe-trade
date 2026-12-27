//! The guide and the run timer in a made-up app: what is kept, and when.
use serde_json::{Value, json};
use std::collections::HashMap;
use std::io::{BufRead, BufReader};
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use woke_campaign::acts::Campaign;
use woke_campaign::feature::{Do, Found, GUIDE, Levelling, Shown, TIMER};
use woke_campaign::guide::Guide;
use woke_campaign::place::Progress;
use woke_campaign::runs::{Habits, Rules, Run, Store};
use woke_campaign::timer::Timer;
use woke_feature::log::Opened;
use woke_feature::*;
use woke_settings::{Game, is_on};

type Lines = Vec<(String, i64)>;
#[derive(Default)]
struct Fake { settings: Mutex<Value>, docs: Mutex<HashMap<String, Value>>, logs: Mutex<HashMap<String, Lines>>, asked: Mutex<Vec<String>>, locked: AtomicBool, up: AtomicBool, opened: Mutex<Vec<(String, Value)>>, build: Mutex<Option<String>>, faults: Mutex<Vec<String>> }
impl App for Fake {
    fn settings(&self) -> Arc<Value> { Arc::new(self.settings.lock().unwrap().clone()) }
    fn change(&self, f: &mut dyn FnMut(&mut Value)) { f(&mut self.settings.lock().unwrap()) }
    fn ask(&self, game: Option<Game>, op: &str, args: &Value) -> Asked {
        if self.locked.load(SeqCst) { return Err("held by another program".into()) }
        let key = args["key"].as_str().unwrap_or("").to_string();
        let mut docs = self.docs.lock().unwrap();
        Ok(match op {
            "doc-get-strict" => docs.get(&key).unwrap_or(&Value::Null).to_string(),
            "doc-put" => { docs.insert(key, args["value"].clone()); "true".into() }
            "doc-delete" => { docs.remove(&key); "true".into() }
            "game-log-range" => {
                self.asked.lock().unwrap().push(format!("{game:?}"));
                let name = path(game.unwrap());
                let (from, to) = (args["from"].as_i64().unwrap(), args["to"].as_i64().unwrap());
                let lines: Vec<_> = self.logs.lock().unwrap()[name].iter().filter(|l| (from..=to).contains(&l.1)).map(|l| l.0.clone()).collect();
                json!({ "path": name, "lines": lines }).to_string()
            }
            "character-sync" => "{}".into(),
            "pob-xml" => return self.build.lock().unwrap().as_ref().map(|b| json!(b).to_string()).ok_or("no such file".into()),
            other => panic!("{other}"),
        })
    }
    /// One place in the file for each line.
    fn read_back(&self, path: &str, since: Option<i64>, from: u64, to: u64) -> Vec<(String, Option<i64>)> {
        self.logs.lock().unwrap()[path][from as usize..to as usize].iter().filter(|l| since.is_none_or(|s| l.1 >= s.div_euclid(1000) * 1000)).map(|l| (l.0.clone(), Some(l.1))).collect()
    }
    fn chat(&self, _: &str) -> u32 { 0 }
    fn search_stash(&self, _: &str) {}
    fn sound(&self, _: Sound) {}
    fn open(&self, kind: &str, with: Value) { self.opened.lock().unwrap().push((kind.into(), with)) }
    fn overlay_up(&self) -> bool { self.up.load(SeqCst) }
    fn data_root(&self, _: Game) -> std::path::PathBuf { concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../renderer/public").into() }
    fn link(&self, _: &str) {}
    fn alert(&self, _: &str, _: &str) {}
    fn tell_page(&self, _: &str, _: Value) {}
    fn log(&self, line: &str) { self.faults.lock().unwrap().push(line.into()) }
}
fn path(game: Game) -> &'static str { if game == Game::Poe2 { "two" } else { "one" } }
fn name(game: Game) -> &'static str { if game == Game::Poe2 { "poe2" } else { "poe1" } }

/// A made-up evening of the comparison with today's app: its lines.
fn evening(game: Game, scene: i64) -> Lines {
    let file = format!("{}/../../goldens/campaign/{}.ndjson.gz", env!("CARGO_MANIFEST_DIR"), name(game));
    let all = BufReader::new(flate2::read::GzDecoder::new(std::fs::File::open(file).unwrap())).lines().map(|l| serde_json::from_str::<Value>(&l.unwrap()).unwrap());
    let play = all.into_iter().find(|l| l["kind"] == "play" && l["scene"] == scene).unwrap();
    let mut out: Lines = vec![];
    for s in play["steps"].as_array().unwrap() { for k in ["back", "live"] { for l in s[k].as_array().into_iter().flatten() {
        // As the game writes them: to the second. That is what is read back.
        let text = l[0].as_str().unwrap();
        out.push((text.into(), woke_background::line_time(text.as_bytes()).unwrap()));
    } } }
    assert!(out.is_sorted_by_key(|l| l.1));
    out
}

struct Desk { app: Arc<Fake>, all: Features, h: Handle<Levelling> }
fn new_settings(since: i64) -> Value {
    let part = json!({ "route": { "leagueStart": true, "library": true, "bandit": "kill" }, "state": { "updatedAt": since }, "lastLogAt": since });
    let entry = |id: i64, kind: &str| { let mut e = part.clone(); e["wmId"] = id.into(); e["wmType"] = kind.into(); e["poe2"] = part.clone(); e };
    json!({ "widgets": [entry(18, GUIDE), entry(19, TIMER)] })
}
impl Desk {
    fn new(app: &Arc<Fake>, game: Game) -> Desk { Desk::after(app, game, false) }
    fn after(app: &Arc<Fake>, game: Game, open: bool) -> Desk {
        let all = Features::new(app.clone(), Played::new(game, "Mirage"));
        let h = all.add(move || Levelling::as_before(move || open));
        let d = Desk { app: app.clone(), all, h };
        d.told(game);
        d
    }
    /// The settings were changed.
    fn told(&self, game: Game) { let s = self.app.settings(); self.all.settings(&|k| is_on(game, &s, k)) }
    fn open(&self, game: Game, at: usize) { self.all.log_opened(Opened { path: path(game).into(), poe2: game == Game::Poe2, id: 1, at: at as u64 }) }
    fn end(self) { assert!(self.all.stop(Duration::from_secs(20))); assert_eq!(*self.app.faults.lock().unwrap(), Vec::<String>::new()) }
    fn until(&self, what: &str, f: impl Fn(&Shown) -> bool) -> Arc<Shown> {
        let end = Instant::now() + Duration::from_secs(20);
        loop {
            if let Some(s) = self.h.state().filter(|s| f(s)) { return s }
            assert!(Instant::now() < end, "{what}: {:?}", self.app.faults.lock().unwrap());
            std::thread::sleep(Duration::from_millis(2));
        }
    }
}
fn entry(app: &Fake, kind: &str, game: Game) -> Value {
    let s = app.settings.lock().unwrap();
    let w = s["widgets"].as_array().unwrap().iter().find(|w| w["wmType"] == kind).unwrap();
    if game == Game::Poe2 { w["poe2"].clone() } else { w.clone() }
}
fn store(app: &Fake, game: Game) -> Store { serde_json::from_value(entry(app, TIMER, game)).unwrap() }
fn fake(game: Game, lines: &Lines) -> Arc<Fake> {
    let app = Arc::new(Fake::default());
    *app.settings.lock().unwrap() = new_settings(lines[0].1 - 2000);
    app.logs.lock().unwrap().insert(path(game).into(), lines.clone());
    app
}
/// What was kept, without what any start writes anew.
fn kept(app: &Fake, game: Game) -> [Value; 4] {
    let (g, t) = (entry(app, GUIDE, game), serde_json::to_value(store(app, game)).unwrap());
    let mut chars = g["chars"].clone();
    // The last batch of lines before another was followed: only says how the log came.
    for c in chars.as_object_mut().into_iter().flat_map(|c| c.values_mut()) { c["state"]["updatedAt"].take(); }
    [g["step"].clone(), g["state"].clone(), chars, t]
}
/// A place about there where no second is cut: the lines of the one last heard don't come again.
fn cut(lines: &Lines, mut at: usize) -> usize { while at < lines.len() && lines[at].1 == lines[at - 1].1 { at += 1 } at }
/// Where two differ.
fn differ(a: &Value, b: &Value, at: &str, out: &mut Vec<String>) {
    match (a, b) {
        (Value::Object(x), Value::Object(y)) => for k in x.keys().chain(y.keys().filter(|k| !x.contains_key(*k))) { differ(&a[k], &b[k], &format!("{at}.{k}"), out) },
        (Value::Array(x), Value::Array(y)) if x.len() == y.len() => for i in 0..x.len() { differ(&x[i], &y[i], &format!("{at}[{i}]"), out) },
        _ => if a != b { out.push(format!("{at}: {} / {}", a.to_string().chars().take(200).collect::<String>(), b.to_string().chars().take(200).collect::<String>())) }
    }
}
/// A timeline without the guide's steps: those of a run that began and ended while
/// the app was closed aren't in it, as today, so they depend on when it was closed.
fn same(a: &Value, b: &Value, what: &str) { for (k, v) in a.as_object().unwrap() { if k != "steps" { assert_eq!(v, &b[k], "{what}: {k}") } } }
fn campaign(poe2: bool) -> Campaign { if poe2 { Campaign::poe2(serde_json::from_str(include_str!("../../../../../renderer/public/data/poe2/campaign-route.json")).unwrap(), Some(&woke_campaign::acts::table2())) } else { Campaign::poe1() } }
const EVENINGS: [(Game, i64); 4] = [(Game::Poe1, 8), (Game::Poe1, 13), (Game::Poe2, 4), (Game::Poe2, 9)];

#[test]
fn an_evening_is_kept_as_the_rules_have_it() {
    for (game, scene) in EVENINGS {
        let lines = evening(game, scene);
        let app = fake(game, &lines);
        let d = Desk::new(&app, game);
        d.open(game, lines.len());
        d.until("heard", |s| s.timer.as_ref().is_some_and(|t| t.st.last_log_at == lines.last().unwrap().1));
        d.end();
        let poe2 = game == Game::Poe2;
        let begun = new_settings(lines[0].1 - 2000);
        let part = |i: usize| if poe2 { &begun["widgets"][i]["poe2"] } else { &begun["widgets"][i] };
        let mut g = Guide::new(campaign(poe2), Progress::read(part(0)), String::new());
        let mut t = Timer::new(Rules::of(poe2), serde_json::from_value(part(1).clone()).unwrap(), Habits { auto_start: true, only: String::new(), bosses: true }, 0);
        let lines: Vec<Line> = lines.iter().map(|l| Line::new(&l.0, l.1, Some(l.1), poe2)).collect();
        if let Some(l) = lines.iter().filter(|l| g.hear(&l.text, l.said.as_ref(), l.at)).last() { g.heard(l.at) }
        t.hear(&lines);
        let saved = Value::Object(g.progress.save(poe2));
        let [step, state, _, st] = kept(&app, game);
        assert_eq!((&step, &state, &entry(&app, GUIDE, game)["chars"]), (&saved["step"], &saved["state"], &saved["chars"]), "{game:?} {scene}");
        assert_eq!(st, serde_json::to_value(&t.st).unwrap(), "{game:?} {scene}");
        assert!(step.as_i64().unwrap() > 5 && !t.st.history.is_empty());
        // Every run that was played has its timeline.
        for r in t.st.history.iter().chain(&t.st.run) { assert_eq!(app.docs.lock().unwrap()[&r.id.to_string()]["runId"], r.id) }
    }
}

#[test]
fn closed_and_started_again_it_goes_on() {
    for (game, scene) in EVENINGS {
        let lines = evening(game, scene);
        let whole = fake(game, &lines);
        // Twice: a start clears away the timelines of runs dropped before it.
        for _ in 0..2 { let d = Desk::new(&whole, game); d.open(game, lines.len()); d.end(); }
        let parts = fake(game, &lines);
        let poe2 = game == Game::Poe2;
        // The guide forgets who else levelled when it's closed, so it's held to its rules, started as often.
        let begun = new_settings(lines[0].1 - 2000);
        let mut guide = if poe2 { begun["widgets"][0]["poe2"].clone() } else { begun["widgets"][0].clone() };
        for n in 1..=7 {
            let at = cut(&lines, lines.len() * n / 7);
            let mut g = Guide::new(campaign(poe2), Progress::read(&guide), String::new());
            let since = g.progress.at.state.updated_at;
            let last = lines[..at].iter().filter(|l| l.1 > since).map(|l| Line::new(&l.0, l.1, None, poe2)).filter(|l| g.hear(&l.text, l.said.as_ref(), l.at)).last();
            if let Some(l) = last { g.heard(l.at) }
            guide = Value::Object(g.progress.save(poe2));
            let d = Desk::new(&parts, game);
            d.open(game, at);
            d.end();
        }
        Desk::new(&parts, game).end();
        let [a, b] = [&whole, &parts].map(|app| kept(app, game));
        let mut out = vec![];
        let now = entry(&parts, GUIDE, game);
        for k in ["step", "state", "chars"] { differ(&guide[k], &now[k], k, &mut out) }
        differ(&a[3], &b[3], "timer", &mut out);
        assert!(out.is_empty(), "{game:?} {scene}\n{}", out.join("\n"));
        let [a, b] = [&whole, &parts].map(|app| app.docs.lock().unwrap().clone());
        assert_eq!(a.len(), b.len());
        for (id, tl) in &a { same(tl, &b[id], &format!("{game:?} {scene} {id}")) }
    }
}

#[test]
fn each_game_has_its_own() {
    let (one, two) = (evening(Game::Poe1, 8), evening(Game::Poe2, 4));
    let app = fake(Game::Poe1, &one);
    app.settings.lock().unwrap()["widgets"].as_array_mut().unwrap().iter_mut().for_each(|w| { w["poe2"]["state"]["updatedAt"] = (two[0].1 - 2000).into(); w["poe2"]["lastLogAt"] = (two[0].1 - 2000).into() });
    app.logs.lock().unwrap().insert("two".into(), two.clone());
    let d = Desk::new(&app, Game::Poe1);
    let half = cut(&one, one.len() / 2);
    d.open(Game::Poe1, half);
    d.until("the first game", |s| s.game == Game::Poe1 && s.timer.as_ref().is_some_and(|t| t.st.last_log_at == one[half - 1].1));
    d.all.played(Played::new(Game::Poe2, "Fate"));
    d.open(Game::Poe2, two.len());
    let now = d.until("the second game", |s| s.game == Game::Poe2 && s.timer.as_ref().is_some_and(|t| t.st.last_log_at == two.last().unwrap().1));
    assert!(now.guide.as_ref().unwrap().area.starts_with('G') || now.guide.as_ref().unwrap().asleep);
    let first = kept(&app, Game::Poe1);
    d.all.played(Played::new(Game::Poe1, "Mirage"));
    d.open(Game::Poe1, one.len());
    d.until("the first again", |s| s.game == Game::Poe1 && s.timer.as_ref().is_some_and(|t| t.st.last_log_at == one.last().unwrap().1));
    d.end();
    assert_ne!(first, kept(&app, Game::Poe1));
    for (game, lines) in [(Game::Poe1, &one), (Game::Poe2, &two)] {
        let alone = fake(game, lines);
        let d = Desk::new(&alone, game);
        d.open(game, lines.len());
        d.end();
        assert_eq!(kept(&alone, game), kept(&app, game));
        for (id, tl) in &*alone.docs.lock().unwrap() { same(tl, &app.docs.lock().unwrap()[id], id) }
    }
}

fn no_away(app: &Fake, game: Game) {
    let mut s = app.settings.lock().unwrap();
    let w = &mut s["widgets"][1];
    let p = if game == Game::Poe2 { &mut w["poe2"] } else { w };
    for r in p["history"].as_array_mut().unwrap() { for list in ["splits", "marks"] { for x in r[list].as_array_mut().unwrap() { for k in ["townMs", "afkMs", "bothMs"] { x.as_object_mut().unwrap().remove(k); } } } }
}
#[test]
fn old_runs_get_what_they_lack() {
    for (game, scene) in [(Game::Poe1, 8), (Game::Poe2, 4)] {
        let lines = evening(game, scene);
        let app = fake(game, &lines);
        let d = Desk::new(&app, game);
        d.open(game, lines.len());
        d.end();
        let had = store(&app, game);
        let lacked = |st: &Store| -> Vec<i64> { st.history.iter().filter(|r| !r.has_away()).map(|r| r.id).collect() };
        assert!(lacked(&had).is_empty());
        no_away(&app, game);
        let old = lacked(&store(&app, game));
        assert!(!old.is_empty(), "{game:?}");
        // From the timelines, with nothing said.
        let d = Desk::new(&app, game);
        d.until("filled", |s| s.timer.as_ref().is_some_and(|t| lacked(&t.st).is_empty()));
        d.end();
        assert!(app.asked.lock().unwrap().is_empty());
        // Without them nothing is read until time is to be left out: then the log is.
        no_away(&app, game);
        app.docs.lock().unwrap().clear();
        let d = Desk::new(&app, game);
        d.until("there", |s| s.timer.is_some());
        std::thread::sleep(Duration::from_millis(100));
        assert_eq!(lacked(&d.h.state().unwrap().timer.as_ref().unwrap().st), old);
        assert!(app.asked.lock().unwrap().is_empty());
        d.h.act(Do::CountTown);
        d.until("read from the log", |s| s.timer.as_ref().is_some_and(|t| t.st.skip_town && lacked(&t.st).is_empty()));
        assert_eq!(app.asked.lock().unwrap().len(), old.len());
        d.end();
        for id in old { assert!(app.docs.lock().unwrap().contains_key(&id.to_string())) }
    }
}

#[test]
fn looked_at_removed_and_back() {
    let game = Game::Poe1;
    let lines = evening(game, 8);
    let app = fake(game, &lines);
    let d = Desk::new(&app, game);
    d.open(game, lines.len());
    let s = d.until("heard", |s| s.timer.as_ref().is_some_and(|t| t.st.history.len() > 3));
    let runs: Vec<Run> = s.timer.as_ref().unwrap().st.history.clone();
    let (a, b) = (runs[0].id, runs[1].id);
    d.h.act(Do::Look(Some(a)));
    d.until("its timeline", |s| s.timer.as_ref().unwrap().looking.as_ref().is_some_and(|l| l.run == a && matches!(&l.mine, Found::Here(tl) if tl.run_id == a)));
    // One whose file is gone is made from the log again.
    app.docs.lock().unwrap().remove(&b.to_string());
    d.h.act(Do::Look(Some(b)));
    d.until("made again", |s| s.timer.as_ref().unwrap().looking.as_ref().is_some_and(|l| l.run == b && matches!(&l.mine, Found::Here(tl) if tl.run_id == b && tl.rebuilt)));
    d.h.act(Do::Remove(b));
    let s = d.until("gone", |s| s.timer.as_ref().unwrap().removed == Some(b));
    assert!(s.timer.as_ref().unwrap().looking.is_none() && s.timer.as_ref().unwrap().st.history.iter().all(|r| r.id != b));
    d.h.act(Do::Undo);
    let s = d.until("back", |s| s.timer.as_ref().unwrap().removed.is_none());
    assert_eq!(s.timer.as_ref().unwrap().st.history.iter().map(|r| r.id).collect::<Vec<_>>(), runs.iter().map(|r| r.id).collect::<Vec<_>>());
    d.h.act(Do::Remove(b));
    d.until("gone again", |s| s.timer.as_ref().unwrap().removed == Some(b));
    // Settings that came from elsewhere meanwhile, and the other game played for a while, take nothing with them.
    app.change(&mut |s| { let h = &mut s["widgets"][1]["history"]; h.as_array_mut().unwrap().pop(); });
    d.told(game);
    let s = d.until("one less", |s| s.timer.as_ref().unwrap().st.history.len() == runs.len() - 2);
    assert_eq!(s.timer.as_ref().unwrap().removed, Some(b));
    d.all.played(Played::new(Game::Poe2, "Fate"));
    d.until("the other", |s| s.game == Game::Poe2);
    d.all.played(Played::new(game, "Mirage"));
    d.until("back in it", |s| s.game == game);
    d.end();
    // Until the next start it could have come back.
    assert!(app.docs.lock().unwrap().contains_key(&b.to_string()));
    let d = Desk::new(&app, game);
    d.until("started", |s| s.timer.is_some());
    d.end();
    assert!(!app.docs.lock().unwrap().contains_key(&b.to_string()) && app.docs.lock().unwrap().contains_key(&a.to_string()));
    assert!(store(&app, game).timeline_trash.is_empty());
}

/// "Quit early" stays as you left it, also after a restart.
#[test]
fn runs_quit_early_stay_open_or_folded() {
    for game in [Game::Poe1, Game::Poe2] {
        let app = fake(game, &evening(game, if game == Game::Poe2 { 4 } else { 8 }));
        for open in [true, false] {
            let d = Desk::new(&app, game);
            let s = d.until("started", |s| s.timer.is_some());
            assert_eq!(s.quits, !open, "folded at first, then as it was left");
            d.h.act(Do::Quits(open));
            d.until("the other way", |s| s.quits == open);
            d.end();
        }
        let d = Desk::new(&app, game);
        assert!(!d.until("started", |s| s.timer.is_some()).quits);
        d.end();
    }
}

#[test]
fn quit_early_starts_as_in_the_app_you_had() {
    for game in [Game::Poe1, Game::Poe2] {
        let app = fake(game, &evening(game, if game == Game::Poe2 { 4 } else { 8 }));
        for was in [false, true] {
            let d = Desk::after(&app, game, was);
            assert_eq!(d.until("started", |s| s.timer.is_some()).quits, was, "{game:?}");
            // Folded here once, what it was before counts no more.
            if was { d.h.act(Do::Quits(false)); d.until("folded", |s| !s.quits); }
            d.end();
        }
        let d = Desk::after(&app, game, true);
        assert!(!d.until("started", |s| s.timer.is_some()).quits, "{game:?}");
        d.end();
    }
}

#[test]
fn settings_changed_elsewhere_count() {
    for game in [Game::Poe1, Game::Poe2] {
        let lines = evening(game, 5);
        let app = fake(game, &lines);
        let d = Desk::new(&app, game);
        d.h.act(Do::Step(1));
        d.until("a step on", |s| s.guide.as_ref().is_some_and(|g| g.progress.is_some_and(|p| p.0 == 1)));
        // Settings of another PC.
        { let mut s = app.settings.lock().unwrap(); let w = &mut s["widgets"][0]; let p = if game == Game::Poe2 { &mut w["poe2"] } else { &mut *w }; p["step"] = 9.into(); w["cardSteps"] = 2.into(); }
        d.told(game);
        let s = d.until("theirs", |s| s.guide.as_ref().is_some_and(|g| g.steps.len() == 2));
        assert_eq!(s.guide.as_ref().unwrap().steps[0].index, 9);
        // Another route: the place in it stays the same step.
        { let mut s = app.settings.lock().unwrap(); let w = &mut s["widgets"][0]; let p = if game == Game::Poe2 { &mut w["poe2"] } else { w }; p["route"]["leagueStart"] = false.into(); }
        d.told(game);
        d.h.act(Do::HideStep { always: false });
        d.h.act(Do::Step(1));
        d.until("on", |s| s.guide.as_ref().is_some_and(|g| g.steps[0].index > 9));
        assert_eq!(entry(&app, GUIDE, game)["route"]["leagueStart"], false);
        // The guide off, the timer on.
        app.change(&mut |s| s["woke"] = json!({ "off": woke_settings::Book::of(game).modules.iter().filter(|m| m.widgets.iter().any(|w| w == GUIDE) && !m.widgets.iter().any(|w| w == TIMER)).map(|m| &m.id).collect::<Vec<_>>() }));
        d.told(game);
        if app.settings()["woke"]["off"].as_array().unwrap().is_empty() { panic!("one switch for both") }
        d.until("off", |s| s.guide.is_none() && s.timer.is_some());
        d.end();
    }
}

#[test]
fn a_new_guide_gets_what_it_lacks() {
    let app = Arc::new(Fake::default());
    *app.settings.lock().unwrap() = json!({ "widgets": [{ "wmId": 4, "wmType": GUIDE, "wmWants": "hide" }, { "wmId": 9, "wmType": "other" }] });
    let d = Desk::new(&app, Game::Poe2);
    d.until("both", |s| s.guide.is_some() && s.timer.is_some());
    d.end();
    let s = app.settings();
    let timers: Vec<&Value> = s["widgets"].as_array().unwrap().iter().filter(|w| w["wmType"] == TIMER).collect();
    assert_eq!((timers.len(), &timers[0]["wmId"]), (1, &json!(10)));
    assert_eq!((&s["widgets"][0]["poe2"]["route"]["leagueStart"], &s["widgets"][0]["cardSteps"]), (&json!(true), &json!(3)));
    // Taken off the screen, it stays off.
    app.change(&mut |s| s["widgets"].as_array_mut().unwrap().retain(|w| w["wmType"] != TIMER));
    let d = Desk::new(&app, Game::Poe2);
    d.until("the guide alone", |s| s.guide.is_some() && s.timer.is_none());
    d.end();
}

#[test]
fn added_in_settings_it_is_listed_there() {
    let app = Arc::new(Fake::default());
    *app.settings.lock().unwrap() = json!({ "widgets": [{ "wmId": 4, "wmType": GUIDE, "wmTitle": "", "wmWants": "hide", "wmZorder": null, "wmFlags": ["uninitialized"] }] });
    let d = Desk::new(&app, Game::Poe1);
    d.until("there", |s| s.guide.is_some());
    d.end();
    let w = &app.settings()["widgets"][0];
    assert_eq!((&w["wmFlags"], &w["wmTitle"]), (&json!(["invisible-on-blur", "menu::skip"]), &json!("Campaign")));
}

/// An entry of a version from before boss times, the bin and pins were kept.
#[test]
fn entries_of_an_older_version() {
    for game in [Game::Poe1, Game::Poe2] {
        let lines = evening(game, 5);
        let app = fake(game, &lines);
        let run = json!({ "id": 5, "charName": "Mia", "className": "Witch", "level": 40, "startedAt": 5, "act": 3, "zone": "", "elapsedMs": 60_000, "runningSince": null, "finished": true, "endedAt": 65_000, "splits": [{ "act": 1, "totalMs": 30_000, "level": 12 }] });
        let part = json!({ "lastLogAt": lines[0].1 - 2000, "run": null, "history": [run] });
        app.change(&mut |s| {
            s["widgets"][0] = json!({ "wmId": 18, "wmType": GUIDE, "wmTitle": "Campaign", "wmWants": "show", "wmFlags": ["invisible-on-blur"], "charName": "", "step": 3, "poe2": { "step": 3 } });
            let mut old = part.clone();
            (old["wmId"], old["wmType"], old["poe2"]) = (19.into(), TIMER.into(), part.clone());
            s["widgets"][1] = old;
        });
        let d = Desk::new(&app, game);
        let s = d.until("both", |s| s.guide.is_some() && s.timer.is_some());
        let t = s.timer.as_ref().unwrap();
        assert!(t.bosses, "{game:?}: on unless turned off");
        assert_eq!((t.st.history.len(), t.st.history[0].char_name.as_str(), t.st.history[0].splits[0].total_ms), (1, "Mia", 30_000));
        assert_eq!(s.guide.as_ref().unwrap().progress.unwrap().0, 3);
        // One that comes in later, from another PC, is read the same way.
        app.change(&mut |s| { let w = &mut s["widgets"][1]; let p = if game == Game::Poe2 { &mut w["poe2"] } else { w }; p["history"].as_array_mut().unwrap().push(run.clone()); p["history"][1]["id"] = 6.into(); });
        d.told(game);
        d.until("two", |s| s.timer.as_ref().is_some_and(|t| t.st.history.len() == 2 && t.bosses));
        d.end();
        assert_eq!(store(&app, game).history.len(), 2);
    }
}

/// Everything heard as it's written, with one of the two switched off for a third of it.
#[test]
fn one_switched_off_and_on_misses_nothing() {
    for (game, scene) in EVENINGS { for kind in [GUIDE, TIMER] {
        let lines = evening(game, scene);
        let play = |off: bool| {
            let app = fake(game, &lines);
            let d = Desk::new(&app, game);
            d.open(game, 0);
            let [a, b] = [1, 2].map(|n| cut(&lines, lines.len() * n / 3));
            for (n, part) in [0..a, a..b, b..lines.len()].into_iter().enumerate() {
                if off && n > 0 {
                    let modules = |k: &str| woke_settings::Book::of(game).modules.iter().filter(|m| m.widgets.iter().any(|w| w == k)).map(|m| m.id.clone()).collect::<Vec<_>>();
                    app.change(&mut |s| s["woke"] = json!({ "off": if n == 1 { modules(kind) } else { vec![] } }));
                    d.told(game);
                    let is = |on: bool| on == (n == 2);
                    d.until("switched", |s| if kind == GUIDE { is(s.guide.is_some()) } else { is(s.timer.is_some()) });
                }
                let text: Vec<String> = lines[part.clone()].iter().map(|l| l.0.clone()).collect();
                d.all.log_lines(path(game), &text, |t| woke_background::line_time(t.as_bytes()), part.end as u64);
            }
            d.end();
            app
        };
        let [whole, parts] = [play(false), play(true)];
        // When each line came isn't the same twice: where you are and what was reached is.
        let what = |app: &Fake| {
            let (g, st) = (entry(app, GUIDE, game), store(app, game));
            let run = |r: &Run| json!([r.char_name, r.level, r.act, r.zone, r.finished, r.splits.iter().map(|s| s.act).collect::<Vec<_>>()]);
            json!({ "step": g["step"], "zone": g["state"]["zone"], "level": g["state"]["level"], "who": g["state"]["charName"], "run": st.run.as_ref().map(run) })
        };
        assert_eq!(what(&whole), what(&parts), "{game:?} {scene} {kind}");
    } }
}

#[test]
fn a_guide_never_used_starts_from_the_last_hours() {
    let day = 24 * 3_600_000;
    let now = woke_base::time::now_ms();
    let app = fake(Game::Poe1, &told_lines(&[": Mia (Witch) is now level 14", ": Tom (Ranger) is now level 3"]).into_iter().zip([now - 2 * day, now - 60_000]).map(|(l, at)| (l.0, at)).collect());
    // The timer goes further back.
    app.change(&mut |s| { s["widgets"][0]["state"]["updatedAt"] = 0.into(); s["widgets"][1]["lastLogAt"] = (now - 3 * day).into() });
    let d = Desk::new(&app, Game::Poe1);
    d.open(Game::Poe1, 2);
    let s = d.until("heard", |s| s.guide.as_ref().is_some_and(|g| g.who.is_some()));
    assert_eq!(s.guide.as_ref().unwrap().who.as_ref().unwrap().name, "Tom");
    assert!(s.guide.as_ref().unwrap().other.is_none());
    d.end();
}

#[test]
fn a_locked_file_costs_no_timeline() {
    let game = Game::Poe2;
    let lines = evening(game, 4);
    let whole = fake(game, &lines);
    let d = Desk::new(&whole, game);
    d.open(game, lines.len());
    d.end();
    let app = fake(game, &lines);
    app.locked.store(true, SeqCst);
    let d = Desk::new(&app, game);
    d.open(game, lines.len());
    d.until("heard", |s| s.timer.as_ref().is_some_and(|t| t.st.last_log_at == lines.last().unwrap().1));
    assert!(app.docs.lock().unwrap().is_empty());
    app.locked.store(false, SeqCst);
    d.end();
    assert_eq!(*whole.docs.lock().unwrap(), *app.docs.lock().unwrap());
}

/// Lines as the game writes them, a second between them.
fn told_lines(said: &[&str]) -> Lines {
    said.iter().enumerate().map(|(i, t)| { let l = format!("2026/12/25 10:00:{i:02} 1 a [INFO Client 1] {t}"); let at = woke_background::line_time(l.as_bytes()).unwrap(); (l, at) }).collect()
}
#[test]
fn the_build_says_what_to_get() {
    let lines = told_lines(&["Generating level 1 area \"1_1_1\" with seed 5", ": Mia (Witch) is now level 14", "Generating level 1 area \"1_1_town\" with seed 5"]);
    let app = fake(Game::Poe1, &lines);
    app.settings.lock().unwrap()["widgets"].as_array_mut().unwrap().push(json!({ "wmId": 21, "wmType": "woke-pob-builds", "activeBuild": "Showcase.xml", "buildsDir": "builds", "loadouts": {} }));
    *app.build.lock().unwrap() = Some(std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../testing/fixtures/pob/Showcase.xml")).unwrap());
    let d = Desk::new(&app, Game::Poe1);
    d.open(Game::Poe1, lines.len());
    let plan = |s: &Shown| s.guide.as_ref().and_then(|g| g.plan.clone());
    let buys = |s: &Shown| plan(s).map(|p| p.buys.iter().map(|b| b.name.clone()).collect::<Vec<_>>()).unwrap_or_default();
    let s = d.until("gems to buy in town", |s| !buys(s).is_empty());
    let (first, tree) = (buys(&s)[0].clone(), s.guide.as_ref().unwrap().tree_key.clone());
    assert_eq!(tree.as_deref(), Some("Alt + T"));
    d.h.act(Do::Got(vec![first.clone()]));
    d.until("bought", |s| plan(s).is_some() && !buys(s).contains(&first));
    // Saved in PoB meanwhile, in a way nothing can be read from: as no build, until it can.
    let was = app.build.lock().unwrap().take();
    d.h.act(Do::Fresh);
    d.until("no file", |s| plan(s).is_none());
    *app.build.lock().unwrap() = was;
    d.h.act(Do::Fresh);
    d.until("again", |s| plan(s).is_some());
    app.change(&mut |s| s["widgets"][0]["showBuild"] = false.into());
    d.told(Game::Poe1);
    d.until("not wanted", |s| plan(s).is_none());
    app.change(&mut |s| s["widgets"][0]["showBuild"] = true.into());
    d.told(Game::Poe1);
    d.until("wanted", |s| plan(s).is_some());
    d.all.played(Played::new(Game::Poe2, "Fate"));
    d.until("the other game has none", |s| s.game == Game::Poe2 && s.guide.is_some() && plan(s).is_none());
    d.end();
    assert_eq!(entry(&app, GUIDE, Game::Poe1)["state"]["gemsGot"], json!([first]));
}

#[test]
fn a_boss_with_viscera_is_named_in_its_zone() {
    let lines = told_lines(&["Generating level 45 area \"2_6_5\" with seed 5", ": You have entered The Karui Fortress."]);
    let app = fake(Game::Poe1, &lines);
    let d = Desk::new(&app, Game::Poe1);
    d.open(Game::Poe1, 0);
    d.until("nowhere yet", |s| s.guide.as_ref().is_some_and(|g| g.viscera.is_empty()));
    d.open(Game::Poe1, lines.len());
    let s = d.until("there", |s| s.guide.as_ref().is_some_and(|g| !g.viscera.is_empty()));
    assert_eq!(s.guide.as_ref().unwrap().viscera[0].name, "Ancestor's Club");
    // The league's tool switched off, so is this.
    app.change(&mut |s| s["woke"] = json!({ "off": ["wickerman"] }));
    d.told(Game::Poe1);
    d.until("off", |s| s.guide.as_ref().is_some_and(|g| g.viscera.is_empty()));
    d.end();
}

#[test]
fn the_keys() {
    for game in [Game::Poe1, Game::Poe2] {
        let lines = evening(game, 5);
        let app = fake(game, &lines);
        let d = Desk::new(&app, game);
        let at = |s: &Shown| s.guide.as_ref().and_then(|g| g.progress).map(|p| p.0);
        d.all.key("woke-campaign:18:next");
        d.until("a step on", |s| at(s) == Some(1));
        d.all.key("woke-campaign:18:prev");
        d.until("back", |s| at(s) == Some(0));
        let hold = d.h.state().unwrap().guide.as_ref().unwrap().hold;
        d.all.key("woke-campaign:18:card");
        d.until("the card", |s| s.guide.as_ref().is_some_and(|g| g.hold == hold + 1));
        d.h.act(Do::Start);
        let run = |s: &Shown| s.timer.as_ref().and_then(|t| t.st.run.as_ref().map(|r| r.running_since.is_some()));
        d.until("a run", |s| run(s) == Some(true));
        d.all.key("woke-run-timer:19:pause");
        d.until("paused", |s| run(s) == Some(false));
        d.all.key("woke-run-timer:19:pause");
        d.until("on again", |s| run(s) == Some(true));
        // Its window comes with the overlay, and goes when it's there already.
        d.all.key("woke-run-timer:19:splits");
        let end = Instant::now() + Duration::from_secs(5);
        while app.opened.lock().unwrap().is_empty() { assert!(Instant::now() < end); std::thread::sleep(Duration::from_millis(2)); }
        assert_eq!(*app.opened.lock().unwrap(), [(TIMER.to_string(), json!({ "tab": "splits" }))]);
        app.change(&mut |s| s["widgets"][1]["wmWants"] = "show".into());
        app.up.store(true, SeqCst);
        d.all.key("woke-run-timer:19:splits");
        d.end();
        assert_eq!(app.settings()["widgets"][1]["wmWants"], "hide", "{game:?}");
        assert_eq!(app.opened.lock().unwrap().len(), 1);
    }
}
