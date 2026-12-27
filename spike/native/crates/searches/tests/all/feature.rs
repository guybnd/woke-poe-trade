//! Trade searches inside a made-up app, in both games: keys, clicks, folders,
//! the ready-made ones and a live search, all with no window open.
use serde_json::{Value, json};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use woke_feature::*;
use woke_searches::feature::{Do, KIND, Searches, Shown, Where};
use woke_searches::live;
use woke_searches::saved::{Sort, View};
use woke_settings::Game;
use woke_tree::{At, Change, Kind, Tree};

#[derive(Default)]
struct Fake { settings: Mutex<Arc<Value>>, saves: Mutex<u32>, links: Mutex<Vec<String>>, opened: Mutex<Vec<String>>, sounds: Mutex<Vec<Sound>>, faults: Mutex<Vec<String>> }
impl App for Fake {
    fn settings(&self) -> Arc<Value> { self.settings.lock().unwrap().clone() }
    fn change(&self, f: &mut dyn FnMut(&mut Value)) {
        let mut s = self.settings.lock().unwrap();
        let mut v = (**s).clone();
        f(&mut v);
        if v != **s { *self.saves.lock().unwrap() += 1; *s = Arc::new(v) }
    }
    fn ask(&self, _: Option<Game>, op: &str, _: &Value) -> Asked { panic!("asked for {op}") }
    fn read_back(&self, _: &str, _: Option<i64>, _: u64, _: u64) -> Vec<(String, Option<i64>)> { vec![] }
    fn chat(&self, _: &str) -> u32 { panic!("chat") }
    fn search_stash(&self, _: &str) {}
    fn sound(&self, s: Sound) { self.sounds.lock().unwrap().push(s) }
    fn open(&self, kind: &str, _: Value) { self.opened.lock().unwrap().push(kind.into()) }
    fn link(&self, url: &str) { self.links.lock().unwrap().push(url.into()) }
    fn alert(&self, _: &str, _: &str) {}
    fn tell_page(&self, _: &str, _: Value) {}
    fn log(&self, line: &str) { self.faults.lock().unwrap().push(line.into()) }
}

const GAMES: [Game; 2] = [Game::Poe1, Game::Poe2];
fn two(g: Game) -> bool { g == Game::Poe2 }
fn url(g: Game, league: &str, id: &str) -> String { format!("https://www.pathofexile.com/{}/{league}/{id}", if two(g) { "trade2/search/poe2" } else { "trade/search" }) }
fn entry(g: Game, id: i64, name: &str, folder: &str) -> Value {
    json!({ "id": id, "name": name, "url": url(g, "Standard", name), "category": folder, "tags": [], "notes": "mine", "hotkeyOverlay": null, "hotkeyExternal": "F9", "later": "kept" })
}
/// Both games have a list; the other's must never change.
fn settings(g: Game) -> Value {
    let list = |g| json!({ "entries": [entry(g, 1, "boots", "Gear"), entry(g, 2, "ring", "Gear/Small"), entry(g, 3, "live", ""), entry(g, 4, "belt", "Gear")],
        "folders": [{ "name": "Gear", "icon": "item:Divine Orb" }, { "name": "Gear/Small" }, { "name": "Empty" }], "lastFolder": "Gear/Small", "levelling": true });
    let mut w = list(Game::Poe1);
    for (k, v) in json!({ "wmId": 5, "wmType": KIND, "anchor": { "x": 3 }, "poe2": list(Game::Poe2) }).as_object().unwrap() { w[k] = v.clone() }
    let live = format!("{}/live", url(g, "Standard", "live"));
    if two(g) { w["poe2"]["entries"][2]["url"] = live.into() } else { w["entries"][2]["url"] = live.into() }
    json!({ "widgets": [w, { "wmType": "woke-pob-builds", "fieldsGame": if two(g) { "poe2" } else { "poe1" }, "tradeFolders": { "a.xml": "Gear/Small" }, "byGame": { if two(g) { "poe1" } else { "poe2" }: { "tradeFolders": { "b.xml": "Gear/Small" } } } }] })
}
struct Run { app: Arc<Fake>, all: Features, h: Handle<Searches>, game: Game, was: Value }
fn run_on(game: Game, was: Value) -> Run {
    let app = Arc::<Fake>::default();
    *app.settings.lock().unwrap() = Arc::new(was.clone());
    let all = Features::new(app.clone(), Played::new(game, "Mirage"));
    let h = all.add(Searches::new);
    all.settings(&|k| k == KIND);
    let r = Run { app, all, h, game, was };
    r.until("started", |_| true);
    r
}
fn run(game: Game) -> Run { run_on(game, settings(game)) }
impl Run {
    fn until(&self, what: &str, f: impl Fn(&Shown) -> bool) -> Arc<Shown> {
        let end = Instant::now() + Duration::from_secs(60);
        loop {
            if let Some(s) = self.h.state() && f(&s) { return s }
            assert!(Instant::now() < end, "{what}: {:?}", self.h.state());
            std::thread::sleep(Duration::from_millis(1));
        }
    }
    /// All that was asked before it is done.
    fn act(&self, what: Do) -> Arc<Shown> {
        self.h.act(what);
        self.h.act(Do::Copied(77));
        let s = self.until("done", |s| s.note.as_ref().is_some_and(|n| n.text.contains("77")));
        self.h.act(Do::NoteOver(s.note.as_ref().unwrap().n));
        self.until("note gone", |s| s.note.is_none())
    }
    fn tool(&self) -> Value { self.app.settings()["widgets"][0].clone() }
    fn list(&self) -> Value { let t = self.tool(); if two(self.game) { t["poe2"].clone() } else { t } }
    fn folders(&self) -> Vec<String> { self.list()["entries"].as_array().unwrap().iter().map(|e| e["category"].as_str().unwrap().into()).collect() }
    /// The other game's list, the builds of the other game and what the app doesn't know are as they were.
    fn stop(self) {
        assert!(self.all.stop(Duration::from_secs(60)));
        let (now, was) = (self.app.settings(), self.was);
        if two(self.game) { assert_eq!((&now["widgets"][0]["entries"], &now["widgets"][0]["folders"]), (&was["widgets"][0]["entries"], &was["widgets"][0]["folders"])) } else { assert_eq!(now["widgets"][0]["poe2"], was["widgets"][0]["poe2"]) }
        assert_eq!((&now["widgets"][0]["anchor"], &now["widgets"][1]["byGame"]), (&was["widgets"][0]["anchor"], &was["widgets"][1]["byGame"]));
        assert_eq!(*self.app.faults.lock().unwrap(), Vec::<String>::new());
    }
}

#[test]
fn a_key_opens_one_in_your_league_here_or_in_the_browser() {
    for g in GAMES {
        let r = run(g);
        assert!(r.all.key("woke-trade:5:1:overlay"), "a saved search's key begins with the other tool's name");
        let s = r.until("open", |s| s.site.is_some());
        let site = s.site.clone().unwrap();
        assert_eq!((site.id, site.live, site.url.as_str(), s.open().unwrap().times), (1, false, url(g, "Mirage", "boots").as_str(), 1));
        assert_eq!(*r.app.opened.lock().unwrap(), [KIND]);
        assert_eq!(s.other_league(s.open().unwrap()).as_deref(), Some("Standard"));
        assert!(r.all.key("woke-trade:5:2:external"));
        let s = r.until("counted", |s| s.saved.get(2).unwrap().times == 1);
        assert_eq!((*r.app.links.lock().unwrap()).clone(), [url(g, "Mirage", "ring")]);
        assert_eq!(s.site.as_ref().unwrap().visit, site.visit, "the one that's open stays");
        assert_eq!((&r.list()["entries"][1]["later"], &r.list()["entries"][1]["url"]), (&json!("kept"), &json!(url(g, "Standard", "ring"))), "the saved link stays in its league");
        // The same one again is loaded anew.
        r.h.act(Do::Open(1, Where::Here));
        let s = r.until("again", |s| s.site.as_ref().is_some_and(|n| n.visit != site.visit));
        assert_eq!(s.links(&[1, 2]), format!("{}\n{}", url(g, "Mirage", "boots"), url(g, "Mirage", "ring")));
        // Not one of its keys, or one that's gone.
        for k in ["woke-trade:5:1:step", "woke-trade:5:x:overlay", "woke-trade:5:99:overlay"] { r.all.key(k); }
        assert!(r.act(Do::Close).site.is_none());
        r.stop();
    }
}

#[test]
fn without_a_league_of_its_own_only_when_you_want_it() {
    for g in GAMES {
        let mut v = settings(g);
        v["widgets"][0]["followLeague"] = false.into();
        let l = if two(g) { &mut v["widgets"][0]["poe2"] } else { &mut v["widgets"][0] };
        l["entries"][1]["preset"] = true.into();
        l["entries"][3]["url"] = "file:///c:/windows".into();
        let r = run_on(g, v);
        let s = r.until("started", |_| true);
        assert_eq!((s.url(s.saved.get(1).unwrap()), s.url(s.saved.get(2).unwrap())), (url(g, "Standard", "boots"), url(g, "Mirage", "ring")), "a ready-made one opens in yours");
        assert_eq!(s.other_league(s.saved.get(1).unwrap()), None);
        // Nothing but a web page opens, and it isn't counted.
        assert!(r.act(Do::Open(4, Where::Here)).site.is_none());
        r.act(Do::Open(4, Where::Browser));
        assert_eq!((r.app.links.lock().unwrap().len(), *r.app.saves.lock().unwrap()), (0, 0));
        r.stop();
    }
}

#[test]
fn a_live_search_counts_what_is_new_until_you_look() {
    for g in GAMES {
        let r = run(g);
        let rows = |n: usize, top: &str| live::read(&json!({ "count": n, "latest": [{ "name": top, "price": "3 divine" }, { "name": "", "price": "" }] })).unwrap();
        r.h.act(Do::Open(3, Where::Here));
        let v = r.until("open", |s| s.site.as_ref().is_some_and(|s| s.live)).site.as_ref().unwrap().visit;
        let s = r.act(Do::Rows(v, rows(10, "old")));
        assert_eq!((s.live.total, s.live.unseen, s.live.line()), (Some(10), 0, None), "what it opens with isn't new");
        let s = r.act(Do::Rows(v, rows(12, "Mageblood")));
        assert_eq!((s.live.total, s.live.unseen, s.live.line().as_deref(), s.live.came), (Some(12), 2, Some("Mageblood · 3 divine"), 1));
        assert_eq!(r.app.sounds.lock().unwrap().len(), 0, "the sound is off until it's switched on");
        assert!(r.act(Do::Ping(true)).ping);
        assert_eq!(r.act(Do::Rows(v, rows(13, ""))).live.line().as_deref(), Some("New result · 3 divine"));
        assert_eq!(*r.app.sounds.lock().unwrap(), [Sound::LiveSearch]);
        assert_eq!(r.act(Do::Seen).live.unseen, 0);
        // The list was cut down, then grew: only what came is new.
        r.act(Do::Rows(v, rows(5, "x")));
        assert_eq!(r.act(Do::Rows(v, rows(6, "x"))).live.unseen, 1);
        assert_eq!(r.act(Do::Rows(v + 1, rows(60, "x"))).live.unseen, 1, "another page's");
        // The page is gone for good.
        r.h.act(Do::SiteOver(v));
        let s = r.until("over", |s| s.note.is_some());
        assert!(s.site.is_none() && s.live == live::Live::default() && s.note.as_ref().unwrap().text.starts_with("The live search stopped"));
        r.stop();
    }
}

#[test]
fn a_folder_takes_its_builds_and_the_save_box_along() {
    for g in GAMES {
        let r = run(g);
        let s = r.act(Do::Sort(Sort::Name));
        let (mut tree, list) = (Tree::default(), s.saved.tree("", None, 0));
        assert_eq!(tree.edit(&list, At::Folder("Gear".into()), Kind::Move), vec![]);
        let done = tree.finish_edit(&list, "Old");
        let saves = *r.app.saves.lock().unwrap();
        r.act(Do::Tree(done));
        assert_eq!(*r.app.saves.lock().unwrap(), saves + 1, "in one save");
        assert_eq!(r.folders(), ["Old/Gear", "Old/Gear/Small", "", "Old/Gear"]);
        let l = r.list();
        assert_eq!((&l["lastFolder"], &l["folders"][0]), (&json!("Old/Gear/Small"), &json!({ "name": "Old/Gear", "icon": "item:Divine Orb" })));
        assert_eq!(r.app.settings()["widgets"][1]["tradeFolders"], json!({ "a.xml": "Old/Gear/Small" }));
        r.stop();
    }
}

#[test]
fn moved_by_hand_it_is_your_own_order() {
    for g in GAMES {
        let r = run(g);
        r.h.act(Do::Tree(vec![Change::Moved { from: "x".into(), to: "y".into() }, Change::OwnOrder, Change::Order(vec![4, 3, 1]), Change::Refile(3, "Gear".into()), Change::Rename(1, "Boots!".into())]));
        let s = r.until("sorted", |s| s.note.is_some());
        assert_eq!((s.note.as_ref().unwrap().text.as_str(), s.saved.sort), ("Sorted by My order", Sort::Manual));
        assert_eq!(s.saved.searches.iter().map(|s| (s.id, s.name.as_str(), s.folder.as_str())).collect::<Vec<_>>(), [(4, "belt", "Gear"), (3, "live", "Gear"), (1, "Boots!", "Gear"), (2, "ring", "Gear/Small")]);
        r.stop();
    }
}

#[test]
fn what_is_removed_comes_back() {
    for g in GAMES {
        let r = run(g);
        r.h.act(Do::Open(4, Where::Here));
        r.until("open", |s| s.site.is_some());
        r.h.act(Do::Tree(vec![Change::Remove(vec![4])]));
        let s = r.until("removed", |s| s.note.as_ref().is_some_and(|n| n.undo));
        assert!(s.note.as_ref().unwrap().text == "Removed \"belt\"" && s.site.is_none(), "its page goes with it: {s:?}");
        // Opened meanwhile: that stays.
        r.h.act(Do::Open(1, Where::Browser));
        r.h.act(Do::Undo(s.note.as_ref().unwrap().n));
        let s = r.until("back", |s| s.saved.searches.len() == 4);
        assert_eq!((s.saved.searches[3].id, s.saved.get(1).unwrap().times), (4, 1));
        assert_eq!(r.list()["entries"][3]["later"], "kept");
        r.h.act(Do::RemoveFolder("Gear".into()));
        let s = r.until("folder", |s| s.note.as_ref().is_some_and(|n| n.text == "Deleted \"Gear\". Its searches are at the top."));
        assert_eq!((r.folders(), s.saved.folders.len(), &r.list()["lastFolder"]), (vec!["".to_string(); 4], 1, &Value::Null));
        r.h.act(Do::Pin(2));
        r.h.act(Do::Undo(s.note.as_ref().unwrap().n));
        let s = r.until("folder back", |s| s.saved.folders.len() == 3);
        assert_eq!((r.folders(), &r.list()["lastFolder"], s.saved.get(2).unwrap().pinned, s.saved.icon("Gear")), (["Gear", "Gear/Small", "", "Gear"].map(String::from).to_vec(), &json!("Gear/Small"), true, Some("item:Divine Orb")));
        r.stop();
    }
}

#[test]
fn views_icons_and_what_settings_changed() {
    for g in GAMES {
        let r = run(g);
        r.act(Do::Icon("Empty".into(), Some("mechanic:map".into())));
        r.act(Do::Icon("Gear".into(), None));
        let s = r.act(Do::View(View::Live));
        assert_eq!((s.saved.view, s.saved.icon("Empty"), s.saved.icon("Gear")), (View::Live, Some("mechanic:map"), None));
        let rows = |q: &str| Tree::default().rows(&s.saved.tree(q, None, 0)).into_iter().map(|r| r.at).collect::<Vec<_>>();
        assert_eq!(rows(""), [At::Item(3)]);
        assert_eq!(rows("RING"), [At::Folder("Gear".into()), At::Folder("Gear/Small".into()), At::Item(2)], "the filter looks everywhere");
        // Removed on the Settings page while it's open.
        r.h.act(Do::Open(2, Where::Here));
        r.until("open", |s| s.site.is_some());
        r.app.change(&mut |v| { let w = &mut v["widgets"][0]; let l = if two(g) { &mut w["poe2"] } else { w }; l["entries"].as_array_mut().unwrap().remove(1); });
        r.all.settings(&|k| k == KIND);
        assert!(r.until("gone", |s| s.saved.searches.len() == 3).site.is_none());
        r.stop();
    }
}

#[test]
fn the_ready_made_ones_come_once_and_only_when_you_look() {
    for g in GAMES {
        let mut v = settings(g);
        let l = if two(g) { &mut v["widgets"][0]["poe2"] } else { &mut v["widgets"][0] };
        l.as_object_mut().unwrap().remove("levelling");
        v["widgets"][0]["wmFlags"] = json!(["uninitialized"]);
        // PoE 2 has no list at all yet.
        if two(g) { v["widgets"][0].as_object_mut().unwrap().remove("poe2"); }
        let r = run_on(g, v.clone());
        r.h.act(Do::Copied(2));
        r.until("noted", |s| s.note.is_some());
        assert_eq!((*r.app.saves.lock().unwrap(), &*r.app.settings()), (0, &v), "looking changes nothing");
        r.h.act(Do::ListShown);
        let s = r.until("there", |s| s.saved.levelling);
        let ready: Vec<_> = s.saved.searches.iter().filter(|s| s.preset).collect();
        assert_eq!(ready.len(), 23);
        assert!(ready.iter().all(|e| e.folder.starts_with("Levelling/") && s.url(e).contains(if two(g) { "/trade2/search/poe2/Mirage?q=" } else { "/trade/search/Mirage?q=" }) && s.other_league(e).is_none()));
        assert_eq!(s.saved.closed, if two(g) { vec![] } else { vec!["Levelling".to_string()] });
        r.act(Do::ListShown);
        assert_eq!(*r.app.saves.lock().unwrap(), 1);
        // Today's app would empty the list of one that isn't set up yet.
        assert_eq!(r.tool()["wmFlags"], json!(["invisible-on-blur"]));
        r.stop();
    }
}

#[test]
fn the_other_game_has_its_own() {
    let r = run(Game::Poe1);
    r.h.act(Do::Open(3, Where::Here));
    r.until("open", |s| s.site.is_some());
    r.h.act(Do::Tree(vec![Change::Remove(vec![4])]));
    let n = r.until("removed", |s| s.note.is_some()).note.as_ref().unwrap().n;
    r.all.played(Played::new(Game::Poe2, "Vaal"));
    let s = r.until("two", |s| s.poe2);
    assert!(s.site.is_none() && s.note.is_none() && s.saved.searches.len() == 4 && s.league == "Vaal");
    // Too late: that was the other list's.
    r.h.act(Do::Undo(n));
    let two = r.tool()["poe2"].clone();
    r.act(Do::NoteOver(0));
    assert_eq!((r.tool()["entries"].as_array().unwrap().len(), &r.tool()["poe2"]), (3, &two));
    r.all.played(Played::new(Game::Poe2, "Standard"));
    let s = r.until("league", |s| s.league == "Standard");
    assert_eq!(s.other_league(s.saved.get(1).unwrap()), None);
}

/// An entry from before most of its keys, as `Body::first` leaves it.
#[test]
fn an_old_entry_works_and_isnt_rewritten() {
    for g in GAMES {
        let old = json!({ "id": 1, "name": "boots", "url": url(g, "Standard", "boots"), "category": "Gear" });
        let list = if two(g) { json!({ "entries": [], "poe2": { "entries": [old] } }) } else { json!({ "entries": [old] }) };
        let mut w = json!({ "wmId": 5, "wmType": KIND, "anchor": { "x": 3 } });
        for (k, v) in list.as_object().unwrap() { w[k] = v.clone() }
        let r = run_on(g, json!({ "widgets": [w.clone(), { "wmType": "woke-pob-builds" }] }));
        let s = r.until("read", |s| s.saved.searches.len() == 1);
        assert_eq!((s.keys, s.follow, s.ping, s.saved.view, s.saved.sort), (true, true, false, View::All, Sort::default()));
        assert_eq!(r.tool(), w, "nothing is written for reading it");
        assert!(r.all.key("woke-trade:5:1:overlay"));
        let s = r.until("open", |s| s.site.is_some());
        assert_eq!((s.site.as_ref().unwrap().url.clone(), s.open().unwrap().times), (url(g, "Mirage", "boots"), 1));
        r.act(Do::Pin(1));
        r.act(Do::Tree(vec![Change::Remove(vec![1])]));
        assert_eq!(r.list()["entries"], json!([]));
        r.stop();
        // Never opened in this game: its own part isn't there at all.
        let r = run_on(g, json!({ "widgets": [{ "wmId": 5, "wmType": KIND, "anchor": { "x": 3 } }, { "wmType": "woke-pob-builds" }] }));
        assert!(r.until("empty", |_| true).saved.searches.is_empty());
        r.act(Do::ListShown);
        assert!(r.until("the ready-made ones", |s| s.saved.levelling).saved.searches.iter().all(|s| s.preset));
        r.stop();
    }
}
