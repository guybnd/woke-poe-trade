//! League mechanics in a made-up app, with no window and no game.
use serde_json::{Value, json};
use std::sync::{Arc, Mutex, OnceLock, Weak};
use std::time::{Duration, Instant};
use woke_feature::log::Opened;
use woke_feature::{App, Asked, Features, Handle, Played, Sound};
use woke_mechanics::feature::{Do, KIND, Mechanics, State};
use woke_mechanics::prefs::Edit;
use woke_net::prices::book::PriceBook;
use woke_settings::Game;

struct Fake { settings: Mutex<Arc<Value>>, all: OnceLock<Weak<Features>>, file: Vec<(String, Option<i64>)> }
impl App for Fake {
    fn settings(&self) -> Arc<Value> { self.settings.lock().unwrap().clone() }
    fn change(&self, f: &mut dyn FnMut(&mut Value)) {
        let mut v = (*self.settings()).clone();
        f(&mut v);
        *self.settings.lock().unwrap() = Arc::new(v);
        // As the app does, from another thread.
        let all = self.all.get().unwrap().clone();
        std::thread::spawn(move || if let Some(a) = all.upgrade() { a.settings(&|_| true) });
    }
    fn ask(&self, _: Option<Game>, op: &str, _: &Value) -> Asked { Err(format!("nobody asked for {op}")) }
    fn read_back(&self, _: &str, _: Option<i64>, from: u64, to: u64) -> Vec<(String, Option<i64>)> { self.file[from as usize..to as usize].to_vec() }
    fn chat(&self, _: &str) -> u32 { 0 }
    fn search_stash(&self, _: &str) {}
    fn sound(&self, _: Sound) {}
    fn open(&self, _: &str, _: Value) {}
    fn link(&self, _: &str) {}
    fn alert(&self, _: &str, _: &str) {}
    fn tell_page(&self, _: &str, _: Value) {}
    fn log(&self, line: &str) { panic!("{line}") }
}
/// Rows of (type, name, chaos), written as the reader looks for its words.
fn book(poe2: bool, rows: &[(&str, &str, f64)]) -> Arc<PriceBook> {
    let all: Vec<String> = rows.iter().map(|(t, n, c)| format!("{{\"type\":\"{t}\",\"lines\":[{{\"name\":\"{n}\",\"chaos\":{c},\"graph\":[0,0,0,0,0,0,0]}}]}}")).collect();
    Arc::new(PriceBook::read(format!("{{\"live\":true,\"overviews\":[{}]}}", all.join(",")), "Mirage", poe2, 1.).unwrap())
}
fn start(tool: Option<Value>, game: Game, file: &[&str]) -> (Arc<Fake>, Arc<Features>, Handle<Mechanics>) {
    let now = woke_base::time::now_ms();
    let file: Vec<_> = file.iter().map(|l| (line(l), Some(now))).collect();
    let n = file.len() as u64;
    let app = Arc::new(Fake { settings: Mutex::new(Arc::new(json!({ "widgets": tool.into_iter().collect::<Vec<_>>() }))), all: OnceLock::new(), file });
    let all = Arc::new(Features::new(app.clone(), Played::new(game, "Mirage")));
    app.all.set(Arc::downgrade(&all)).unwrap();
    let h = all.add(Mechanics::default);
    all.settings(&|_| true);
    all.log_opened(Opened { path: "a".into(), poe2: game == Game::Poe2, id: 1, at: n });
    (app, all, h)
}
fn line(t: &str) -> String { format!("2026/12/24 20:00:00 1 abc [DEBUG Client 1] {t}") }
fn hears(all: &Features, t: &str) { all.log_lines("a", &[line(t)], |_| Some(woke_base::time::now_ms()), 99) }
fn until(what: &str, h: &Handle<Mechanics>, f: impl Fn(&State) -> bool) -> Arc<State> {
    let end = Instant::now() + Duration::from_secs(60);
    loop {
        if let Some(s) = h.state().filter(|s| f(s)) { return s }
        assert!(Instant::now() < end, "{what}");
        std::thread::sleep(Duration::from_millis(2));
    }
}
fn here(s: &State) -> Option<&str> { s.here.map(|m| &*m.id) }

#[test]
fn an_evening_in_poe1() {
    let tool = json!({ "wmId": 1, "wmType": KIND, "tab": "delve", "autoSwitch": true, "hidden": ["blight"], "betrayalStars": ["Aisling|0"], "betrayalOverrides": {}, "mine": 7 });
    // The app was started in a logbook.
    let (app, all, h) = start(Some(tool), Game::Poe1, &["Generating level 83 area \"ExpeditionLogBook_Coast\" with seed 5"]);
    all.prices(book(false, &[("Artifact", "Exotic Coinage", 2.), ("Artifact", "Burial Medallion", 3.), ("Fossil", "Hollow Fossil", 90.), ("Oil", "Golden Oil", 9.)]));
    let s = until("read back", &h, |s| here(s) == Some("expedition") && s.card.as_ref().is_some_and(|v| v.groups[0].rows.len() == 2));
    assert_eq!(s.prefs.tab, "delve", "what was read back leaves the window alone");
    // The window is shut, and what it opens with is ready.
    let ready = s.open.clone().unwrap();
    assert_eq!((&*ready.of.id, &*ready.groups[0].rows[0].of.name), ("delve", "Hollow Fossil"));
    assert!(!s.looked_at && s.vendor.is_none() && s.slots.is_empty());
    hears(&all, "Tujen, the Haggler: Hail and well met.");
    // It goes along with you while it's shut too.
    let ready = until("the vendor", &h, |s| s.vendor.as_deref() == Some("Tujen") && s.open.as_ref().is_some_and(|v| v.of.id == "expedition")).open.clone().unwrap();

    h.act(Do::Open(true));
    let s = until("the window", &h, |s| s.looked_at);
    assert!(Arc::ptr_eq(&ready, s.open.as_ref().unwrap()), "nothing is worked out again for its opening");
    h.act(Do::OpenHere);
    let s = until("where you are", &h, |s| s.prefs.tab == "expedition" && s.open.as_ref().is_some_and(|v| v.of.id == "expedition"));
    assert_eq!((&*s.open.as_ref().unwrap().of.id, &*s.open.as_ref().unwrap().groups[0].rows[0].of.name), ("expedition", "Burial Medallion"));
    // Another one is looked at; the place stays what it is, and the next place takes the window along.
    h.act(Do::Edit(Edit::Tab("betrayal".into())));
    let s = until("betrayal", &h, |s| s.open.as_ref().is_some_and(|v| v.of.id == "betrayal"));
    assert!(s.slots.iter().any(|x| x.starred && x.member == "Aisling" && x.division == 0) && here(&s) == Some("expedition"));
    h.act(Do::Edit(Edit::Star("Aisling|0".into())));
    until("no star", &h, |s| s.slots.iter().all(|x| !x.starred));
    h.act(Do::Edit(Edit::Star("Aisling|0".into())));
    until("its star", &h, |s| s.slots.iter().any(|x| x.starred));
    hears(&all, "Generating level 83 area \"Delve_Main\" with seed 9");
    let s = until("delve", &h, |s| here(s) == Some("delve") && s.vendor.is_none() && s.open.as_ref().is_some_and(|v| v.of.id == "delve"));
    assert!(Arc::ptr_eq(s.open.as_ref().unwrap(), s.card.as_ref().unwrap()), "worked out once for the two");
    // A hidden one shows no icon and leaves the window alone.
    hears(&all, "Generating level 83 area \"MapWorldsBlightedTown\" with seed 9");
    let s = until("no icon", &h, |s| s.here.is_none());
    assert_eq!((&*s.prefs.tab, s.card.is_none()), ("delve", true));
    // Never again, and back.
    hears(&all, "Generating level 83 area \"HarvestLeagueBoss\" with seed 9");
    until("harvest", &h, |s| here(s) == Some("harvest"));
    h.act(Do::HideHere);
    until("hidden", &h, |s| s.here.is_none() && s.prefs.hidden.len() == 2);
    h.act(Do::Edit(Edit::Unhide("harvest".into())));
    until("back", &h, |s| here(s) == Some("harvest"));
    h.act(Do::Edit(Edit::At { member: "Aisling".into(), division: 3 }));
    let s = until("where they are", &h, |s| !s.prefs.at.is_empty());
    assert_eq!(s.prefs.at["Aisling"], 3);
    let kept = app.settings()["widgets"][0].clone();
    assert_eq!((&kept["mine"], &kept["hidden"], &kept["betrayalStars"]), (&json!(7), &json!(["blight"]), &json!(["Aisling|0"])));
    // The game shuts: nowhere.
    all.played(Played { running: true, ..Played::new(Game::Poe1, "Mirage") });
    all.played(Played { running: false, ..Played::new(Game::Poe1, "Mirage") });
    until("shut", &h, |s| s.here.is_none());
    // Back through the portal: who spoke there still counts. A new start of the game is nowhere again.
    all.played(Played { running: true, ..Played::new(Game::Poe1, "Mirage") });
    hears(&all, "Generating level 83 area \"MapWorldsStrand\" with seed 77");
    hears(&all, "Einhar, Beastmaster: Haha! You are captured, stupid beast.");
    until("a hunter", &h, |s| here(s) == Some("bestiary"));
    all.log_lines("a", &["2026/12/24 21:00:00 ***** LOG FILE OPENING *****".into()], |_| Some(woke_base::time::now_ms()), 99);
    until("started again", &h, |s| s.here.is_none());
    hears(&all, "Generating level 83 area \"MapWorldsStrand\" with seed 77");
    until("the hunter's map", &h, |s| here(s) == Some("bestiary"));
    h.act(Do::Open(false));
    until("closed", &h, |s| !s.looked_at);
    // New prices while it's shut: it opens with those.
    all.prices(book(false, &[("Fossil", "Hollow Fossil", 70.), ("Beast", "Craicic Chimeral", 50.)]));
    h.act(Do::Edit(Edit::Tab("delve".into())));
    let s = until("the new price", &h, |s| s.open.as_ref().is_some_and(|v| v.of.id == "delve" && v.groups[0].rows.iter().any(|r| r.chaos == 70.)));
    assert!(!s.looked_at);
    assert!(all.stop(Duration::from_secs(60)));
}
#[test]
fn an_evening_in_poe2() {
    let tool = json!({ "wmId": 1, "wmType": KIND, "tab": "delve", "autoSwitch": false, "hidden": ["breach"] });
    let (app, all, h) = start(Some(tool), Game::Poe2, &[]);
    all.prices(book(true, &[("Currency", "Exotic Coinage", 2.), ("Breach", "Tul's Catalyst", 3.), ("Currency", "Divine Orb", 100.)]));
    h.act(Do::Open(true));
    // PoE 1's pick isn't there: the first that isn't the league's own.
    until("the first", &h, |s| s.open.as_ref().is_some_and(|v| v.of.id == "breach" && v.groups[0].rows.len() == 1));
    all.prices(book(true, &[("Breach", "Tul's Catalyst", 5.), ("Currency", "Divine Orb", 100.)]));
    until("its new price", &h, |s| s.open.as_ref().is_some_and(|v| v.groups[0].rows[0].chaos == 5.));
    // What PoE 1 hides shows here. It doesn't go along with the place.
    hears(&all, "Generating level 80 area \"BreachDomain_01\" with seed 5");
    until("breach", &h, |s| here(s) == Some("breach"));
    hears(&all, "Generating level 80 area \"ExpeditionLogBook_Swamp\" with seed 5");
    let s = until("expedition", &h, |s| here(s) == Some("expedition"));
    assert_eq!(&*s.open.as_ref().unwrap().of.id, "breach");
    h.act(Do::OpenHere);
    until("opened there", &h, |s| s.open.as_ref().is_some_and(|v| v.of.id == "expedition"));
    h.act(Do::HideHere);
    until("hidden", &h, |s| s.here.is_none());
    assert_eq!((&app.settings()["widgets"][0]["hidden"], &app.settings()["widgets"][0]["poe2Hidden"]), (&json!(["breach"]), &json!(["expedition"])));
    // The other game has none of it.
    all.played(Played::new(Game::Poe1, "Mirage"));
    let s = until("the other game", &h, |s| !s.poe2);
    assert!(s.here.is_none() && s.prefs.hidden == ["breach"]);
    assert!(all.stop(Duration::from_secs(60)));
}
/// It was never opened: the icon still tells, and nothing is written down.
#[test]
fn without_a_window_of_its_own() {
    let (app, all, h) = start(None, Game::Poe1, &["Generating level 83 area \"Delve_Main\" with seed 9"]);
    until("the icon", &h, |s| here(s) == Some("delve"));
    h.act(Do::HideHere);
    h.act(Do::Edit(Edit::Tips(true)));
    std::thread::sleep(Duration::from_millis(30));
    assert_eq!(*app.settings(), json!({ "widgets": [] }));
    assert!(all.stop(Duration::from_secs(60)));
}
