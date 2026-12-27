//! The icons and cards over the game, off screen, on an evening of the comparison
//! with today's app: `campaign_dock <out folder>`. On Linux.
#[cfg(not(target_os = "linux"))]
fn main() {}
#[cfg(target_os = "linux")]
mod made;
#[cfg(target_os = "linux")]
fn main() { linux::main() }
#[cfg(target_os = "linux")]
mod linux {
use super::made::{Fake, evening};
use gpui::*;
use serde_json::{Value, json};
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use woke_base::time::now_ms;
use woke_campaign::feature::{Card, Do, GUIDE, Levelling, TIMER};
use woke_campaign::lab::Lab;
use woke_campaign::labs::{self, LAB, Labs, Picture};
use woke_campaign::ui::dock::{GuideIcon, LabIcon, TimerIcon};
use woke_dock::play::{Core, Id, Play};
use woke_feature::log::Opened;
use woke_feature::*;
use woke_settings::{Game, Settings};
use woke_ui::look::{self, Look};
use woke_ui::places;

struct Stage(Option<Entity<Play>>);
impl Render for Stage {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement { div().size_full().bg(rgb(0x30363c)).children(self.0.clone().map(|p| look::window(look::now().panel_zoom(1080.), p))) }
}
struct Scene { app: Arc<Fake>, all: Features, runs: Handle<Levelling>, labs: Handle<Labs>, play: Entity<Play> }
fn scene(game: Game, which: i64, part: f64, pins: Value, eye: &mut Eye) -> Scene {
    let poe2 = game == Game::Poe2;
    let lines = evening(if poe2 { "poe2" } else { "poe1" }, which, part);
    let since = lines[0].1 - 2000;
    let of = |id: i64, kind: &str, more: Value| {
        let part = json!({ "route": { "leagueStart": true, "library": true, "bandit": "kill" }, "state": { "updatedAt": since }, "lastLogAt": since });
        let mut e = part.clone();
        for (k, v) in more.as_object().unwrap() { e[k] = v.clone() }
        (e["wmId"], e["wmType"], e["wmWants"], e["poe2"]) = (id.into(), kind.into(), "hide".into(), part);
        e
    };
    let guide = of(18, GUIDE, json!({ "pins": pins, "cardBehind": 2, "cardSteps": 4, "showBuild": true, "hotkeyNext": "Alt + 2", "hotkeyPrev": "Alt + 1", "actNotes": { "1": "Buy a movement skill." } }));
    let pob = json!({ "wmId": 21, "wmType": "woke-pob-builds", "activeBuild": "Showcase.xml", "buildsDir": "builds", "loadouts": {}, "wmWants": "hide" });
    let build = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../testing/fixtures/pob/Showcase.xml")).unwrap();
    let config = json!({ "widgets": [guide, of(19, TIMER, json!({})), of(20, LAB, json!({ "notes": "Izaro's fountain first, then the font." })), pob], "woke": { "modules": {} } });
    let app = Arc::new(Fake { settings: Mutex::new(config.clone()), docs: Mutex::default(), links: Mutex::default(), build, layout: Mutex::new(Ok(format!("https://www.poelab.com/labfiles/{}_uber.jpg", woke_base::time::utc_date(now_ms() as f64)))), lines });
    let all = Features::new(app.clone(), Played::new(game, "Mirage"));
    let (runs, labs) = (all.add(Levelling::default), all.add(Labs::default));
    let none: woke_on_tree::feature::Source = Arc::new(|| Err(woke_on_tree::feature::No::Picked(String::new())));
    let draws = all.add(move || woke_on_tree::feature::OnTree::new(Arc::new(NoTree), woke_on_tree::feature::Sources { build: none.clone(), atlas: none.clone() }));
    all.settings(&|_| true);
    all.log_opened(Opened { path: "log".into(), poe2, id: 1, at: app.lines.len() as u64 });
    let play = eye.win.update(&mut eye.cx, |st, _, cx| {
        let play = cx.new(|cx| {
            let mut p = Play::new(Rc::new(RefCell::new(Settings::new(game, config))), 0., cx);
            p.add(&runs, move |h, _| Some(Box::new(GuideIcon::new(h, draws.clone()))), cx);
            p.add(&runs, |h, _| Some(Box::new(TimerIcon::new(h))), cx);
            p.add(&labs, |h, game| (game == Game::Poe1).then(|| Box::new(LabIcon::new(h)) as _), cx);
            p.state(true, false, false, cx);
            p
        });
        st.0 = Some(play.clone());
        cx.notify();
        play
    }).unwrap();
    eye.settle();
    Scene { app, all, runs, labs, play }
}
struct NoTree;
impl woke_on_tree::feature::Outside for NoTree { fn draw(&self, _: Value) {} fn say(&self, _: &str, _: std::time::Duration) {} }
struct Eye { cx: HeadlessAppContext, win: WindowHandle<Stage>, out: PathBuf }
impl Eye {
    fn new(out: PathBuf) -> Eye {
        std::fs::create_dir_all(&out).unwrap();
        places::on();
        let text = Arc::new(gpui_renderer_wgpu::CosmicTextSystem::new("IBM Plex Sans"));
        let mut cx = HeadlessAppContext::with_platform(text, Arc::new(()), gpui_platform::current_headless_renderer);
        cx.allow_parking();
        cx.update(|cx| { woke_ui::init(concat!(env!("CARGO_MANIFEST_DIR"), "/../../out/assets").as_ref(), cx); cx.set_reduce_motion(true); look::set(Look::from_env(), cx) });
        let win = cx.open_window(size(px(1600.), px(1080.)), |_, cx| cx.new(|_| Stage(None))).unwrap();
        Eye { cx, win, out }
    }
    fn raw(&mut self, f: impl FnOnce(&mut Window, &mut gpui::App)) { let w: AnyWindowHandle = self.win.into(); self.cx.update(|cx| w.update(cx, |_, w, cx| { w.draw(cx).clear(cx); f(w, cx) }).unwrap()); self.cx.run_until_parked() }
    fn settle(&mut self) { for _ in 0..4 { std::thread::sleep(Duration::from_millis(30)); self.cx.advance_clock(Duration::from_millis(20)); self.cx.run_until_parked(); self.raw(|w, _| w.refresh()) } }
    fn play<R>(&mut self, s: &Scene, f: impl FnOnce(&mut Core) -> R) -> R { let p = s.play.clone(); let r = self.cx.update(|cx| p.update(cx, |p, cx| p.with(cx, f))); self.settle(); r }
    fn at(&mut self, name: &str) -> Bounds<Pixels> {
        let mut found = vec![];
        for _ in 0..3 { self.raw(|w, cx| { w.refresh(); let _ = places::taken(); w.draw(cx).clear(cx); }); }
        let [areas, words] = places::taken();
        // They're told in the screen's own pixels.
        let mut scale = 1.;
        self.raw(|w, _| scale = w.scale_factor());
        found.extend(areas.iter().chain(&words).filter(|a| a.0 == name).map(|(_, b)| Bounds::new(point(px(b[0] as f32 / scale), px(b[1] as f32 / scale)), size(px(b[2] as f32 / scale), px(b[3] as f32 / scale)))));
        found.pop().unwrap_or_else(|| panic!("no \"{name}\""))
    }
    /// Bigger text can leave a button below the card's fold.
    fn has(&mut self, name: &str) -> bool { self.raw(|w, cx| { let _ = places::taken(); w.draw(cx).clear(cx); }); places::taken()[0].iter().any(|a| a.0 == name) }
    fn click(&mut self, name: &str) {
        let position = self.at(name).center();
        self.raw(|w, cx| {
            w.dispatch_event(PlatformInput::MouseMove(MouseMoveEvent { position, pressed_button: None, modifiers: Default::default() }), cx);
            w.draw(cx).clear(cx);
            w.dispatch_event(PlatformInput::MouseDown(MouseDownEvent { button: MouseButton::Left, position, modifiers: Default::default(), click_count: 1, first_mouse: false }), cx);
            w.draw(cx).clear(cx);
            w.dispatch_event(PlatformInput::MouseUp(MouseUpEvent { button: MouseButton::Left, position, modifiers: Default::default(), click_count: 1 }), cx);
        });
        self.settle();
    }
    fn shot(&mut self, name: &str) {
        self.settle();
        let all = self.cx.capture_screenshot(self.win.into()).unwrap();
        let ground = *all.get_pixel(0, 0);
        let (mut x, mut y) = ((all.width(), 0), (all.height(), 0));
        for (px, py, p) in all.enumerate_pixels() { if *p != ground { x = (x.0.min(px), x.1.max(px + 1)); y = (y.0.min(py), y.1.max(py + 1)) } }
        image::imageops::crop_imm(&all, x.0, y.0, x.1.saturating_sub(x.0).max(1), y.1.saturating_sub(y.0).max(1)).to_image().save(self.out.join(format!("{name}.png"))).unwrap();
    }
    fn icons(&mut self, s: &Scene) -> Vec<Id> { self.play(s, |c| c.groups().iter().map(|g| g.host.id).collect()) }
    fn card(&mut self, s: &Scene, id: Id, held: bool) { self.play(s, |c| { c.close(); if held { c.click(id) } else { c.show_card(id) } }) }
}
/// The evening goes on until this is so.
fn until(eye: &mut Eye, game: Game, which: i64, f: impl Fn(&Card) -> bool) -> Scene {
    for part in 8..100 {
        let s = scene(game, which, f64::from(part) / 100., json!(["run", "delta", "zone", "level", "step", "hint"]), eye);
        if s.runs.state().is_some_and(|s| s.guide.as_ref().is_some_and(|c| c.shows && f(c))) { return s }
        assert!(s.all.stop(Duration::from_secs(5)));
    }
    panic!("the evening has no such moment")
}
fn guide(eye: &mut Eye, tag: &str, game: Game, which: i64, f: impl Fn(&Card) -> bool) {
    let s = until(eye, game, which, f);
    let c = s.runs.state().unwrap().guide.clone().unwrap();
    println!("{tag}: {:?}, {} in act {:?}, {:?}", eye.icons(&s), c.zone, c.act, c.badge);
    eye.shot(&format!("{tag}-icons"));
    eye.card(&s, "campaign", false);
    eye.shot(&format!("{tag}-card"));
    eye.card(&s, "campaign", true);
    eye.shot(&format!("{tag}-held"));
    let at = || s.runs.state().unwrap().guide.as_ref().unwrap().progress.unwrap().0;
    let was = at();
    if eye.has("on") { eye.click("on"); assert_eq!(at(), was + 1, "its button moves the step") } else { eye.play(&s, |c| c.act("campaign", "wheel", "1")) }
    eye.play(&s, |c| c.act("campaign", "wheel", "-1"));
    assert_eq!(at(), was, "the wheel moves it back");
    if let Some(b) = c.plan.as_ref().and_then(|p| p.buys.first().cloned()).filter(|_| eye.has("bought-0")) {
        eye.click("bought-0");
        assert!(s.runs.state().unwrap().guide.as_ref().unwrap().got.contains(&b.name), "a gem that was bought");
        eye.shot(&format!("{tag}-bought"));
    }
    // Its icon put away: the run timer has its own.
    eye.play(&s, |c| { c.close(); c.world.settings.borrow_mut().value["woke"]["dock"]["hidden"] = json!(["campaign"]); c.look_again() });
    assert_eq!(eye.icons(&s), ["run-timer"]);
    eye.card(&s, "run-timer", false);
    eye.shot(&format!("{tag}-timer"));
    s.runs.act(Do::Pause);
    eye.shot(&format!("{tag}-timer-paused"));
    if game == Game::Poe1 { lab(eye, &s) }
    assert!(s.all.stop(Duration::from_secs(5)));
}
fn lab(eye: &mut Eye, s: &Scene) {
    let held = |eye: &mut Eye| eye.play(s, |c| c.is_open("lab"));
    let up = |s: &Scene| s.labs.state().is_some_and(|s| s.layout.as_ref().is_some_and(|l| matches!(l.picture, Picture::Here(_))));
    s.labs.act(labs::Do::Hold);
    while !up(s) { eye.settle() }
    for _ in 0..10 { eye.settle() }
    eye.shot("lab");
    assert!(held(eye), "its key holds the card");
    *s.app.layout.lock().unwrap() = Err("poelab answered 503".into());
    s.labs.act(labs::Do::Open(Lab::Cruel));
    eye.shot("lab-failed");
    *s.app.layout.lock().unwrap() = Ok("https://www.poelab.com/labfiles/2020-01-01_old.jpg".into());
    eye.click("again");
    assert!(up(s), "tried again");
    for _ in 0..10 { eye.settle() }
    eye.shot("lab-old");
    s.labs.act(labs::Do::Hold);
    eye.settle();
    assert!(!held(eye) && !eye.icons(s).contains(&"lab"), "let go of, it's gone");
}
pub fn main() {
    let out = PathBuf::from(std::env::args().nth(1).expect("campaign_dock <out folder>"));
    let picture = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../../testing/fixtures/lab-layout.jpg");
    woke_ui::art::set_fetch(move |url| url.contains("poelab.com").then(|| std::fs::read(&picture).ok()).flatten());
    let mut eye = Eye::new(out);
    guide(&mut eye, "poe1-town", Game::Poe1, 8, |c| c.plan.as_ref().is_some_and(|p| !p.buys.is_empty() && !p.rewards.is_empty()));
    guide(&mut eye, "poe1-zone", Game::Poe1, 8, |c| c.plan.as_ref().is_some_and(|p| p.next.is_some()) && !c.crafts.is_empty() && !c.behind.is_empty());
    guide(&mut eye, "poe2", Game::Poe2, 4, |c| !c.behind.is_empty() && c.pill.is_some());
    println!("all steps");
    std::process::exit(0);
}
}
