//! The Settings window off screen with made-up settings, in both games:
//! `settings_window <out folder> [poe1|poe2] [pages]`. On Linux. It's worked as a player
//! does, and a step that does nothing fails it. With `pages` every page is drawn too, whole ones
//! with `tall`, beside today's.
//! With `drive` it's worked by lines, as `press.exe ... drive` hears them, for tools/test/fake/settings.mjs:
//! the settings are written to the out folder as the app writes them.
#[cfg(not(target_os = "linux"))]
fn main() {}
#[cfg(target_os = "linux")]
#[path = "../../window/examples/stage/mod.rs"]
mod stage;
#[cfg(target_os = "linux")]
mod fake;
#[cfg(target_os = "linux")]
fn main() { linux::main() }
#[cfg(target_os = "linux")]
mod linux {
use super::fake::Fake;
use super::stage::Run;
use serde_json::{Value, json};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};
use woke_feature::*;
use woke_settings::Game;
use woke_settings_window::data::Data;
use woke_settings_window::feature::{KIND, Options};
use woke_settings_window::ui::SettingsWindow;

const ID: i64 = 9001;

struct Play { r: Run, app: Arc<Fake>, _all: Features }
impl Play {
    fn new(out: PathBuf, poe2: bool) -> Play {
        let app = Fake::new(poe2);
        // As tools/test/parts/league.mjs names them.
        for (game, ids) in [("poe1", ["Standard", "Testleague", "Hardcore Testleague"]), ("poe2", ["Standard", "Forbidden Rites", "HC Forbidden Rites"])] {
            app.answers.lock().unwrap().insert(format!("leagues-of {game}"), ids.map(|id| json!({ "id": id })).to_vec().into());
        }
        let sample = |at: u64, game: bool, cpu: f64| json!({ "at": at, "gameFocused": game, "cpuPercent": cpu, "memoryMb": 183, "byType": [{ "type": "App", "cpuPercent": cpu, "memoryMb": 97 }, { "type": "Screen reader", "cpuPercent": 0, "memoryMb": 86 }] });
        app.answers.lock().unwrap().insert("perf-stats ".into(), json!({
            "marks": [{ "name": "toolbar ready", "ms": 412 }, { "name": "settings read", "ms": 38 }],
            "timings": [{ "name": "price check ready", "count": 4, "last": 21.4, "median": 22.0, "p95": 31.0, "max": 131.6 }, { "name": "Item read", "count": 4, "last": 1.2, "median": 1.3, "p95": 2.0, "max": 2.0 }],
            "processes": [sample(0, false, 3.0), sample(15_000, true, 0.4), sample(30_000, true, 0.6)], "history": [{ "at": 0, "memoryMb": 176 }, { "at": 5_400_000, "memoryMb": 183 }],
        }));
        let all = Features::new(app.clone(), Played::new(if poe2 { Game::Poe2 } else { Game::Poe1 }, "Mirage"));
        let h = all.add(Options::new);
        all.settings(&|_| true);
        let tall = std::env::args().any(|a| a == "tall");
        let mut entry = <SettingsWindow as woke_window::Body>::first(poe2);
        for (k, v) in json!({ "wmId": ID, "wmType": KIND, "wmWants": "show" }).as_object().unwrap() { entry[k] = v.clone() }
        if tall { entry["wokeSizes"] = json!({ "main": { "w": 960, "h": 2800 } }) }
        let mut r = Run::new(out, if poe2 { "poe2" } else { "poe1" }, poe2, (1280., if tall { 3000. } else { 1000. }), vec![entry], move |a| a.add(move |at, w, cx| SettingsWindow::new(at, h.clone(), w, cx)));
        r.open(0, None);
        r.settle();
        Play { r, app, _all: all }
    }
    fn now(&self) -> Arc<Value> { self.app.settings() }
    /// The feature works on a thread of its own: waits for what it did, 5 s at most.
    fn until(&mut self, what: &str, f: impl Fn(&Value) -> bool) {
        let end = Instant::now() + Duration::from_secs(5);
        loop { self.r.settle(); if f(&self.now()) { return } assert!(Instant::now() < end, "{}: {what} never came", self.r.tag) }
    }
    fn typed(&mut self, text: &'static str) { for i in 0..text.len() { let k = &text[i..=i]; self.r.key(if k == " " { "space" } else { k }) } self.r.settle() }
    fn go(&mut self, to: Value) { self.r.open(0, Some(to)) }
}
pub fn main() {
    let out = PathBuf::from(std::env::args().nth(1).expect("settings_window <out folder>"));
    let (only, pages) = (std::env::args().nth(2).unwrap_or_default(), std::env::args().any(|a| a == "pages"));
    let public = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../../renderer/public");
    let icons = public.join("../../testing/fixtures/icons");
    woke_ui::art::set_fetch(move |url| std::fs::read(icons.join(url.split_once("poecdn.com/")?.1)).ok());
    for poe2 in [false, true] {
        if only == if poe2 { "poe1" } else { "poe2" } { continue }
        let mut p = Play::new(out.clone(), poe2);
        if std::env::args().any(|a| a == "drive") { return drive(&mut p, &out) }
        p.r.wait("page-game");
        p.r.shot("game");
        if pages {
            for page in &Data::of(poe2).pages {
                p.go(json!({ "page": page.id }));
                p.r.shot(&format!("page-{}", page.id));
            }
            p.go(json!({ "page": "performance" }));
            p.r.click("own.more");
            p.r.later(Duration::from_millis(300));
            p.r.shot("numbers");
            p.r.click("own.more");
            if std::env::args().any(|a| a == "tall") { std::mem::forget(p); continue }
        }
        // The cards of two help marks.
        for (page, mark) in [("game", "own.unit-hint"), ("loot-filter", "t33.safe-hint")] {
            p.go(json!({ "page": page }));
            let at = p.r.at(mark).center();
            p.r.hover(at);
            p.r.later(Duration::from_millis(300));
            p.r.shot(&format!("help-{page}"));
        }
        // A part with columns to type in, unfolded.
        if !poe2 {
            p.go(json!({ "page": "mechanics", "find": "Betrayal Rewards" }));
            p.r.later(Duration::from_millis(300));
            p.r.shot("betrayal");
        }
        work(&mut p, poe2);
        println!("{}: done; not answered here: {:?}", p.r.tag, { let mut u = p.app.unknown.lock().unwrap().clone(); u.sort(); u.dedup(); u });
        std::mem::forget(p);
    }
}
fn drive(p: &mut Play, out: &std::path::Path) {
    let (tell, hear) = std::sync::mpsc::channel::<String>();
    std::thread::spawn(move || for l in std::io::stdin().lines().map_while(Result::ok) { if tell.send(l).is_err() { return } });
    std::fs::create_dir_all(out.join("apt-data")).unwrap();
    // For the game picked by hand, which only shows then.
    p.app.app.lock().unwrap()["experimental"] = true.into();
    let (mut at, mut said, mut kept) = (gpui::point(gpui::px(5.), gpui::px(5.)), String::new(), [Value::Null, Value::Null]);
    let (mut times, mut last, mut clip) = (1, Instant::now(), String::new());
    println!("  app: ready");
    loop {
        p.r.settle();
        let now = p.r.told();
        if now != said { println!("  app: overlay where {now}"); said = now }
        for (i, (file, v)) in [("apt-data/config.json", (*p.now()).clone()), ("looks.json", p.app.looks.lock().unwrap().clone())].into_iter().enumerate() {
            if kept[i] != v { let part = out.join("part"); std::fs::write(&part, v.to_string()).unwrap(); std::fs::rename(&part, out.join(file)).unwrap(); kept[i] = v }
        }
        let l = match hear.recv_timeout(Duration::from_millis(60)) { Ok(l) => l, Err(std::sync::mpsc::RecvTimeoutError::Timeout) => continue, Err(_) => return };
        let (word, rest) = l.split_once(' ').unwrap_or((&l, ""));
        let n: Vec<f32> = rest.split(' ').filter_map(|n| n.parse().ok()).collect();
        let answer = match word {
            "move" => { at = p.r.from_real(n[0], n[1]); p.r.hover(at); "" }
            // Two at once are a double click, as Windows counts them.
            "click" => {
                let to = p.r.from_real(n[0], n[1]);
                times = if to == at && last.elapsed() < Duration::from_millis(500) { times + 1 } else { 1 };
                (at, last) = (to, Instant::now());
                p.r.press(gpui::MouseButton::Left, at, times, gpui::Modifiers::default());
                ""
            }
            "drag" => { let from = p.r.from_real(n[0], n[1]); at = p.r.from_real(n[2], n[3]); p.r.drag(from, at); "" }
            "clip" if !rest.is_empty() => { let t = rest.to_string(); p.r.with(|_, _, cx| cx.write_to_clipboard(gpui::ClipboardItem::new_string(t))); "true" }
            "clip" => { clip = p.r.with(|_, _, cx| cx.read_from_clipboard()).and_then(|c| c.text()).unwrap_or_default().replace(['\r', '\n'], " "); &clip }
            "wheel" => { p.r.wheel(at, n[0] / 40.); "" }
            // `keys` hears only words that last as long as the program.
            "key" => { p.r.key(rest.replace("Escape", "escape").replace('+', "-").to_lowercase().leak()); "" }
            "type" => { for c in rest.chars() { p.r.key(if c == ' ' { "space" } else { c.to_string().leak() }) } "" }
            "shot" => { p.r.shot(rest); "0 0" }
            // The game isn't there: the overlay is always open.
            "front" => "false",
            "end" => { println!("did end true"); return }
            _ => "?",
        };
        println!("did {word}{}{answer}", if answer.is_empty() { "" } else { " " });
    }
}
fn work(p: &mut Play, poe2: bool) {
    let first = p.now();
    let off = |v: &Value| v["woke"]["off"].as_array().map_or(0, Vec::len);
    // A module off from the list, and back with Undo.
    let had = off(&first);
    p.go(json!({ "page": "map-mods" }));
    p.r.click("switch-map-mods");
    p.until("map mods off", |v| off(v) != had);
    p.r.key("ctrl-z");
    p.until("map mods back", |v| *v == *first);
    // The tick of a saved row stands beside it: the row stays as it is.
    const LONG: &str = "Request Delay";
    p.go(json!({ "page": "price-check", "find": LONG }));
    p.r.later(Duration::from_secs(2));
    let row = p.r.at(&format!("row {LONG}"));
    p.r.wheel(gpui::point(row.left() + row.size.width * 0.84, row.center().y), 1.);
    p.until("a number stepped", |v| *v != *first);
    p.r.shot("saved");
    assert_eq!(p.r.at(&format!("row {LONG}")), row, "a saved row doesn't move");
    p.r.click("undo");
    p.until("the number back", |v| *v == *first);
    if !poe2 {
        // A mod the game no longer has can be taken out of the ratings; one it has stays.
        const KNOWN: &str = "Players cannot Regenerate Life, Mana or Energy Shield";
        const GONE: &str = "Monsters are made of cheese";
        let rate = |v: &mut Value, r: Value| { let w = v["widgets"].as_array_mut().unwrap().iter_mut().find(|w| w["wmType"] == "woke-map-mods").unwrap(); let p = &mut w["profiles"][0]["ratings"]; std::mem::replace(p, r) };
        let had = std::cell::Cell::new(Value::Null);
        p.app.change(&mut |v| had.set(rate(v, json!({ KNOWN: "deadly", GONE: "warn" }))));
        p._all.settings(&|_| true);
        p.r.settle();
        p.go(json!({ "page": "about" }));
        p.go(json!({ "page": "map-mods" }));
        p.r.wait("t27.gone-c-b0");
        p.r.shot("rated-gone");
        p.r.click("t27.gone-c-b0");
        p.until("the dead rating out", |v| { let t = v.to_string(); t.contains(KNOWN) && !t.contains(GONE) });
        p.app.change(&mut |v| { rate(v, had.take()); });
        p._all.settings(&|_| true);
        p.r.settle();
    }
    // The search, worked with the keys.
    p.r.key("ctrl-f");
    p.typed("sound");
    p.r.wait("hit-0");
    p.r.shot("search");
    p.r.key("down");
    p.r.key("enter");
    p.r.settle();
    p.r.shot("search-went");
    assert!(p.r.find("hit-0").is_none(), "the search is over once a row is picked");
    // A key by the name on its card.
    p.r.key("ctrl-f");
    p.typed("open wiki");
    p.r.wait("hit-0");
    assert!(p.r.back(ID), "Escape empties the search");
    p.r.key("ctrl-f");
    p.typed("zzzz");
    p.r.shot("search-none");
    assert!(p.r.back(ID), "Escape empties the search first");
    p.r.settle();
    p.go(json!({ "page": "hotkeys" }));
    p.r.shot("hotkeys");
    assert_eq!(*p.now(), *first, "looking changes nothing");

    // A key: recorded, clashing, taken off, and all of it back.
    let hot = |v: &Value| v["widgets"].as_array().unwrap().iter().find(|w| w["wmType"] == "price-check").unwrap().clone();
    // One without a key waits behind its tool's line.
    assert!(p.r.find("box-pc-pin").is_none(), "only those that are set");
    p.r.click("keys-Price check");
    p.r.click("box-pc-pin");
    p.r.shot("hotkey-asks");
    p.r.key("ctrl-shift-j");
    p.until("a new key", |v| hot(v) != hot(&first));
    p.r.click("box-pc-pin");
    p.r.key("ctrl-d");
    p.r.settle();
    p.r.wait("also-pc-pin");
    p.r.shot("hotkey-clash");
    p.r.click("clashes");
    p.r.shot("hotkey-clashes");
    assert!(p.r.find("box-overlay").is_none() && p.r.find("box-pc-pin").is_some(), "only what clashes");
    p.r.click("clashes");
    p.r.key("ctrl-z");
    p.r.key("ctrl-z");
    p.until("both keys back", |v| *v == *first);
    // A tool's only key, taken off: its row stays in sight.
    let craft: &'static str = format!("box-{}-hotkey", first["widgets"].as_array().unwrap().iter().find(|w| w["wmType"] == "woke-craft").unwrap()["wmId"]).leak();
    p.r.click(craft);
    p.r.key("backspace");
    p.until("no Craft key", |v| *v != *first);
    p.r.wait(craft);
    p.r.shot("hotkey-off");
    p.r.key("ctrl-z");
    p.until("the Craft key back", |v| *v == *first);

    // A choice of a tool, while the tool's own window writes something else.
    let of = |v: &Value, kind: &str| v["widgets"].as_array().unwrap().iter().find(|w| w["wmType"] == kind).unwrap().clone();
    p.go(json!({ "page": "trade" }));
    let was = of(&first, "woke-trade");
    p.r.click("t34.ping");
    p.until("ping", |v| of(v, "woke-trade") != was);
    let ping = of(&p.now(), "woke-trade");
    p.app.change(&mut |v| { let w = v["widgets"].as_array_mut().unwrap().iter_mut().find(|w| w["wmType"] == "woke-trade").unwrap(); w["own"] = 7.into(); v["elsewhere"] = true.into(); });
    p.r.click("t34.bubble");
    p.r.shot("menu");
    p.r.click("5 minutes");
    p.until("the bubble's time", |v| { let mut now = of(v, "woke-trade"); let own = now["own"] == 7 && v["elsewhere"] == true; now.as_object_mut().unwrap().remove("own"); own && now != ping });
    p.r.shot("changed");
    p.r.click("undo");
    p.r.click("undo");
    p.until("undone, and the other window's kept", |v| { let mut now = of(v, "woke-trade"); let own = now["own"] == 7 && v["elsewhere"] == true; now.as_object_mut().unwrap().remove("own"); own && now == was });
    *p.app.settings.lock().unwrap() = first.clone();
    p._all.settings(&|_| true);

    // Areas not counted as maps: the Sessions window reads this list.
    let skipped = |v: &Value| of(v, "woke-session-analytics")["skipAreas"].clone();
    p.go(json!({ "page": "farming", "find": "Excluded Areas" }));
    assert!(skipped(&p.now()).is_null());
    p.r.click("box One area per line");
    p.r.key("enter");
    p.typed("lair");
    p.until("a fifth area", |v| skipped(v) == json!(["Zealot's Vault", "Scholar's Vault", "Arkhon's Vault", "lair", "Machinist's Vault"]));
    p.r.shot("skipped");
    p.r.click("undo");
    p.until("the first four again", |v| *v == *first);
    p.go(json!({ "page": "trade" }));
    // Typed text goes in as it's typed; one Undo for the word.
    p.r.settle();
    p.r.click("box /invite {who}");
    p.r.key("end");
    p.typed("abc");
    p.until("typed", |v| of(v, "woke-trade").to_string().contains("{who}abc"));
    p.r.click("undo");
    p.until("untyped", |v| *v == *first);

    // The mark of a changed one takes it to the default.
    p.r.click("t34.ping");
    p.until("ping", |v| *v != *first);
    p.r.click("reset-t34.ping");
    p.until("its default", |v| of(v, "woke-trade")["ping"] == was["ping"] || of(v, "woke-trade") == was);
    p.r.gone("reset-t34.ping");

    // A slider follows the mouse, and is one change.
    p.go(json!({ "page": "look" }));
    let bar = p.r.at("own.size");
    let y = bar.center().y;
    p.r.hold(gpui::point(bar.left() + bar.size.width * 0.33, y), gpui::point(bar.left() + bar.size.width * 0.8, y));
    p.r.settle();
    p.r.shot("slider-held");
    let held = (p.now(), p.app.looks.lock().unwrap().clone());
    p.r.release(gpui::point(bar.left() + bar.size.width * 0.8, y));
    p.r.settle();
    println!("{}: slider held {} let go {}", p.r.tag, held.0 != first || held.1 != json!({}), p.now() != first || *p.app.looks.lock().unwrap() != json!({}));
    p.r.click("undo");
    p.until("the size back", |v| *v == *first);
    p.r.click("own-part-1");
    p.r.shot("unfolded");
    let bar = p.r.at("own.text");
    let y = bar.center().y;
    p.r.hold(gpui::point(bar.left() + bar.size.width * 0.375, y), gpui::point(bar.left() + bar.size.width * 0.8, y));
    p.r.settle();
    assert_ne!(*p.app.looks.lock().unwrap(), json!({}), "the text grows while it's dragged");
    p.r.release(gpui::point(bar.left() + bar.size.width * 0.8, y));
    p.r.settle();
    p.r.click("undo");
    p.r.settle();
    println!("{}: looks after Undo {}", p.r.tag, p.app.looks.lock().unwrap());
    p.go(json!({ "page": "look", "find": "Custom Colours" }));
    p.r.click("own.own-colours");
    p.r.settle();
    p.r.shot("colours");
    p.r.click("undo");
    p.until("own colours off", |v| *v == *first);

    // A list: moved, taken out, put in, and an entry filled in.
    p.go(json!({ "page": "regex-library" }));
    let list = |v: &Value| { let w = of(v, "woke-regex-library"); let of = if poe2 { &w["poe2"] } else { &w }; of["entries"].as_array().cloned().unwrap_or_default() };
    // PoE 2's own list is made when the page opens, with nothing to undo.
    p.until("the list", |v| !list(v).is_empty());
    let first = p.now();
    let had = list(&first);
    p.r.click("t6.entries.i1-down");
    p.until("moved", |v| list(v)[1] == had[0] && list(v)[0] == had[1]);
    p.r.click("t6.entries.i1-remove");
    p.until("removed", |v| list(v).len() == had.len() - 1);
    p.r.click("undo");
    p.r.click("undo");
    p.until("the list back", |v| *v == *first);
    p.r.click("t6.entries.i2");
    p.r.shot("entry");
    p.r.click("t6.entries.i2");
    p.go(json!({ "page": "chat" }));
    p.r.click("own.commands-add");
    p.until("a new command", |v| *v != *first);
    p.r.shot("new-command");
    p.r.click("undo");
    p.until("no new command", |v| *v == *first);

    // Paths: found or not, and from the window of Windows.
    p.go(json!({ "page": "game" }));
    p.r.click("own.log-browse");
    p.until("the file picked", |v| v.to_string().contains("C:\\\\Games\\\\Client.txt"));
    p.r.shot("path");
    p.r.click("undo");
    p.until("no file", |v| *v == *first);

    // Another window changes something between two steps of one row: Undo leaves that alone.
    p.go(json!({ "page": "regex-library" }));
    p.r.click("t6.entries.i1-down");
    p.until("moved once", |v| list(v)[1] == had[0]);
    p.app.change(&mut |v| v["elsewhere"] = json!("kept"));
    p.r.settle();
    p.r.click("t6.entries.i1-up");
    p.until("moved back", |v| list(v)[0] == had[0]);
    // The button stays when nothing is left to undo.
    for _ in 0..4 { p.r.click("undo") }
    p.until("the list as it was", |v| list(v) == had);
    assert_eq!(p.now()["elsewhere"], "kept", "Undo took another window's change back");
    p.app.change(&mut |v| { v.as_object_mut().unwrap().remove("elsewhere"); });
    p.r.settle();

    // Numbers: what is out of range is refused.
    p.go(json!({ "page": "price-check" }));
    p.r.click("own.range-b0");
    p.until("exact value", |v| *v != *first);
    p.r.click("undo");
    p.until("range back", |v| *v == *first);

    // A report: kept while other pages are looked at, seen first as it will be, then opened, and nothing before that.
    let opened = |p: &Play| p.app.asked.lock().unwrap().iter().filter(|a| a.0 == "issue-report" && a.1["open"] == true).map(|a| a.1.clone()).collect::<Vec<_>>();
    p.go(json!({ "page": "install", "find": "Report an Issue" }));
    p.r.settle();
    p.r.click("Report…");
    p.r.click("report-send");
    p.r.click("report-title");
    p.typed("It broke");
    p.r.click("report-text");
    p.typed("After a check");
    // It stays while the page beside it is turned, goes where it's dragged but never out of the window, and what was typed outlives it.
    p.go(json!({ "page": "chat" }));
    let was = p.r.at("report");
    let head = p.r.at("report-head").center();
    p.r.drag(head, gpui::point(gpui::px(5000.), gpui::px(5000.)));
    let is = p.r.at("report");
    assert!(is.left() > was.left() && is.top() > was.top() && is.size == was.size, "{was:?} {is:?}");
    p.r.shot("report-moved");
    assert!(p.r.back(ID), "Esc shuts it first");
    p.r.gone("report-title");
    p.go(json!({ "report": true }));
    // A long text: where one types stays in sight, and it goes back to how it was.
    p.r.click("report-text");
    p.r.key("ctrl-end");
    for _ in 0..40 { p.r.key("enter") }
    p.r.shot("report-long");
    let (foot, text) = (p.r.at("report-send"), p.r.at("report-text"));
    assert!(text.bottom() <= foot.top() && p.r.find("report-title").is_none(), "the end is in sight: {text:?} {foot:?}");
    for _ in 0..40 { p.r.key("backspace") }
    p.r.click("report-preview");
    let end = Instant::now() + Duration::from_secs(5);
    while !p.app.asked.lock().unwrap().iter().any(|a| a.0 == "issue-report") { p.r.settle(); assert!(Instant::now() < end, "no preview") }
    p.r.settle();
    p.r.shot("report");
    assert!(opened(p).is_empty(), "nothing opens before it's asked for");
    p.r.click("report-send");
    p.r.gone("report-title");
    let went = opened(p);
    assert!(went.len() == 1 && went[0]["title"] == "It broke" && went[0]["text"] == "After a check" && went[0]["info"].as_array().is_some_and(|i| i.len() == if poe2 { 3 } else { 2 }), "{went:?}");

    // What's new put off: every line of this game counts as seen, as the app itself lists them.
    let before = p.now();
    p.go(json!({ "page": "look", "find": "What's New" }));
    p.r.click("own.news");
    let lines = woke_feature::facts::Facts::of(if poe2 { Game::Poe2 } else { Game::Poe1 }).news.len();
    assert!(lines > 0);
    p.until("every line seen", |v| v["woke"]["seenNews"].as_array().is_some_and(|n| n.len() >= lines));
    p.r.click("undo");
    p.until("What's new back", |v| *v == *before);

    // Other tools' buttons land on a row, or on the heading of a part, unfolded and in sight.
    let mut asks = vec![("market", "Drop weights: Essences", "Drop weights", true), ("Game & league", "League", "League", false), ("Trades", "", "", false), ("Trade searches", "", "", false)];
    if poe2 { asks.remove(0); }
    for (page, find, at, heading) in asks {
        p.go(json!({ "page": page, "find": find }));
        let name = if page == "market" { "Market & flips" } else { page };
        // The page's own heading is scrolled away where a part further down is landed on.
        assert!(heading || p.r.find(&format!("page {name}")).is_some(), "{page} didn't open");
        if find.is_empty() { continue }
        p.r.later(Duration::from_millis(300));
        let (main, it) = (p.r.at("main"), if heading { p.r.at(at) } else { p.r.at(&format!("row {at}")) });
        assert!(it.top() >= main.top() - gpui::px(2.) && it.bottom() <= main.bottom(), "{page}, {find}: at {it:?} of {main:?}");
        p.r.shot("landed");
    }

    // Drop weights: one tab at a time, and a weight of another tab found by its name, in sight in its own list.
    if !poe2 {
        p.go(json!({ "page": "market", "find": "Drop weights: Essences" }));
        assert!(p.r.find("Essence").is_some() && p.r.find("Catalyst").is_none(), "Essences' tab isn't open");
        p.r.click("tab-Catalysts");
        assert!(p.r.find("Catalyst").is_some() && p.r.find("Essence").is_none(), "a click on a tab doesn't open it");
        let flip = Data::of(false).flips.iter().find(|f| f.id == "tattoos").unwrap();
        let last = &flip.items.last().unwrap().short;
        p.go(json!({ "page": "market", "find": last }));
        p.r.later(Duration::from_millis(300));
        let (list, it) = (p.r.at("tab-list"), p.r.at(&format!("row {last}")));
        assert!(it.top() >= list.top() - gpui::px(2.) && it.bottom() <= list.bottom() + gpui::px(2.), "{last}: at {it:?} of {list:?}");
        p.r.shot("weight-found");
        // The wheel moves the list alone while it can.
        let title = p.r.at("Drop weights").top();
        p.r.wheel(list.center(), 1.);
        // One notch can take the last row out of the list.
        assert!(p.r.at("Drop weights").top() == title && p.r.find(&format!("row {last}")).is_none_or(|r| r.top() > it.top()), "the wheel moves the page too");
        p.go(json!({ "page": "market", "find": "Suffering" }));
        p.r.later(Duration::from_millis(300));
        assert!(p.r.find("Runegraft").is_some() && p.r.find("row Suffering").is_some(), "Suffering is among the runegrafts");
    }
    // Performance's tables: today's app has them under Advanced.
    p.go(json!({ "page": "performance" }));
    p.r.click("own.more");
    p.r.wait("row This session");
    for t in ["Startup", "Timings", "CPU and memory", "price check ready", "Screen reader"] { assert!(p.r.find(t).is_some(), "no {t}") }
    p.r.click("own.report-copy");
    assert!(p.r.find("Copied").is_some(), "the copy isn't told");
    p.r.click("own.more");
    p.r.gone("row This session");

    // The gear of a tool's window opens its page, a chip there the page it's set on.
    let id = of(&first, "woke-trade")["wmId"].clone();
    p.go(json!({ "widget": id }));
    p.r.wait("t34.ping");
    p.r.click("uses-Game log");
    p.r.wait("own.log-browse");
    assert_eq!(*p.now(), *first, "at the end all is as it was");
    // Every page opens by its name.
    for page in &Data::of(poe2).pages {
        p.go(json!({ "page": page.id }));
        assert!(p.r.find(&format!("page {}", page.name)).is_some(), "{} doesn't open", page.id);
    }
}
}
