//! Another site in a tool's window: it goes where its pane is drawn, whatever
//! moves the window, and comes back when the browser went.
use futures::FutureExt as _;
use gpui::{AppContext as _, Context, Entity, EventEmitter, FocusHandle, Focusable, IntoElement, Pixels, Render, TestAppContext, VisualTestContext, Window, div, point, prelude::*, px, size};
use serde_json::{Value, json};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;
use std::sync::Arc;
use woke_feature::{App, Asked, Cx, Feature, Features, Played, Sound};
use woke_pages::sites::{Ask, Heard, Placed};
use woke_settings::Game;
use woke_ui::text_input::Field;
use woke_window::site::{self, Front, News, Site, SiteEvent, Wish, bar, pane};
use woke_window::{Body, Say, Spec, Tall, Windows};

const KIND: &str = "woke-made-up";
struct Tool { site: Entity<Site>, shows: bool, /** Something of its own lies over the pane. */ covers: bool, filter: Entity<Field>, focus: FocusHandle }
impl EventEmitter<Say> for Tool {}
impl Focusable for Tool { fn focus_handle(&self, _: &gpui::App) -> FocusHandle { self.focus.clone() } }
impl Render for Tool {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().flex().flex_col().flex_1().min_h_0().child(div().absolute().left(px(-200.)).w(px(150.)).h(px(24.)).child(self.filter.clone())).children(self.shows.then(|| bar(&self.site, vec![], cx))).children(self.shows.then(|| div().relative().flex_1().min_h_0().child(pane(&self.site, cx)).children(self.covers.then(|| div().absolute().top(px(40.)).left(px(40.)).size(px(60.)).child(site::over())))))
    }
}
impl Body for Tool {
    const KIND: &'static str = KIND;
    fn spec(_: bool) -> Spec { Spec { title: "Made up", width: 400., tall: Tall::Px(300.), ..Spec::default() } }
    fn search_box(&self) -> Option<Entity<Field>> { Some(self.filter.clone()) }
}
/// The overlay in small.
struct Root { all: Entity<Windows>, front: Vec<gpui::Bounds<Pixels>> }
impl Render for Root {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        site::begin();
        let me = cx.entity();
        div().size_full().children([1, 2].map(|id| self.all.read(cx).frame(id).cloned()).into_iter().flatten()).child(gpui::canvas(|_, _, _| (), move |_, _, w, cx| w.defer(cx, move |_, cx| {
            let at = me.read_with(cx, |r, cx| site::placed(r.all.read(cx), |_| Front { at: r.front.clone(), named: vec![] }, 2., cx));
            site::place(&at, cx)
        })).size_0())
    }
}
type Made = Rc<RefCell<Option<(Entity<Site>, Entity<Tool>)>>>;
type Wants = Rc<RefCell<Vec<(u64, Ask)>>>;
struct Run<'a> { root: Entity<Root>, site: Entity<Site>, tool: Entity<Tool>, asked: Wants, up: Rc<Cell<bool>>, /** By the last window opened. */ made: Made, cx: &'a mut VisualTestContext }
fn start(cx: &mut TestAppContext, up: bool, poe2: bool) -> Run<'_> {
    let (asked, up): (Wants, _) = (Rc::default(), Rc::new(Cell::new(up)));
    let (to, is_up) = (asked.clone(), up.clone());
    cx.update(|cx| site::connect(move |id, ask, _| { if is_up.get() { to.borrow_mut().push((id, ask)) } is_up.get() }, cx));
    let made: Made = Rc::default();
    let keep = made.clone();
    let (root, cx) = cx.add_window_view(|w, cx| {
        let all = cx.new(|cx| {
            let mut all = Windows::new(poe2);
            all.add::<Tool>(move |_, w, cx| {
                let site = Site::new(KIND, cx);
                cx.observe(&site, |_, _, cx| cx.notify()).detach();
                *keep.borrow_mut() = Some((site.clone(), cx.entity()));
                Tool { site, shows: true, covers: false, filter: cx.new(|cx| Field::new("Filter", w, cx)), focus: cx.focus_handle() }
            });
            all.see(true, cx);
            all.open(&json!({ "wmId": 1, "wmType": KIND, "wmWants": "show", "anchor": { "pos": "tl", "x": 10., "y": 10. } }), None, Duration::ZERO, w, cx);
            all
        });
        Root { all, front: vec![] }
    });
    cx.simulate_resize(size(px(1000.), px(800.)));
    cx.run_until_parked();
    let (site, tool) = made.borrow_mut().take().unwrap();
    Run { root, site, tool, asked, up, made, cx }
}
impl Run<'_> {
    fn took(&self) -> Vec<Ask> { self.asked.borrow_mut().drain(..).map(|a| a.1).collect() }
    fn hears(&mut self, what: Heard) { let id = self.id(); self.cx.update(|_, cx| site::heard(id, what, cx)); self.cx.run_until_parked() }
    fn id(&mut self) -> u64 { self.cx.update(|_, cx| site::kinds(cx)[0].0) }
    fn act<R>(&mut self, f: impl FnOnce(&mut Site, &mut Context<Site>) -> R) -> R { let r = self.cx.update(|_, cx| self.site.update(cx, f)); self.cx.run_until_parked(); r }
    fn follow(&mut self) -> Rc<RefCell<Vec<SiteEvent>>> {
        let to: Rc<RefCell<Vec<SiteEvent>>> = Rc::default();
        let into = to.clone();
        self.cx.update(|_, cx| cx.subscribe(&self.site, move |_, e: &SiteEvent, _| into.borrow_mut().push(e.clone())).detach());
        to
    }
}
fn at(a: &Ask) -> Placed { match a { Ask::Place(Some(p)) => p.clone(), a => panic!("no place: {a:?}") } }
const WIKI: &str = "https://www.poewiki.net/";

#[gpui::test]
fn it_goes_where_its_pane_is(cx: &mut TestAppContext) { goes(cx, false) }
#[gpui::test]
fn in_poe2s_window_too(cx: &mut TestAppContext) { goes(cx, true) }
fn goes(cx: &mut TestAppContext, poe2: bool) {
    let mut r = start(cx, true, poe2);
    assert!(r.took().is_empty(), "no address, no page");
    r.act(|s, cx| s.go(WIKI, cx));
    let first = r.took();
    assert_eq!(first[0], Ask::Open(WIKI.into()));
    let one = at(&first[1]);
    assert!(first.len() == 2 && one.cuts.is_empty() && one.at[2] > 500 && one.at[3] > 300, "{first:?}");
    // A frame like the last one asks nothing.
    r.cx.update(|w, _| w.refresh());
    r.cx.run_until_parked();
    assert!(r.took().is_empty());
    // The window is dragged by its title.
    let from = point(px(one.at[0] as f32 / 2. + 60.), px(one.at[1] as f32 / 2. - 36.));
    r.cx.simulate_mouse_down(from, gpui::MouseButton::Left, Default::default());
    r.cx.simulate_mouse_move(from + point(px(100.), px(50.)), gpui::MouseButton::Left, Default::default());
    r.cx.simulate_mouse_up(from + point(px(100.), px(50.)), gpui::MouseButton::Left, Default::default());
    r.cx.run_until_parked();
    let two = at(r.took().last().unwrap());
    assert_eq!([two.at[0] - one.at[0], two.at[1] - one.at[1], two.at[2], two.at[3]], [200, 100, one.at[2], one.at[3]]);
    // Something in front of it, and beside it.
    let over = |x, y| gpui::Bounds::new(point(px(x), px(y)), size(px(50.), px(40.)));
    r.root.clone().update(r.cx, |root, cx| { root.front = vec![over(250., 250.), over(900., 700.)]; cx.notify() });
    r.cx.run_until_parked();
    assert_eq!(at(&r.took()[0]).cuts, [[500, 500, 100, 80]]);
    // Another tab: away, and back with the same page.
    r.tool.clone().update(r.cx, |t, cx| { t.shows = false; cx.notify() });
    r.cx.run_until_parked();
    assert_eq!(r.took(), [Ask::Place(None)]);
    r.tool.clone().update(r.cx, |t, cx| { t.shows = true; cx.notify() });
    r.cx.run_until_parked();
    assert!(matches!(r.took()[..], [Ask::Place(Some(_))]));
}

#[gpui::test]
fn it_waits_for_the_browser_and_comes_back(cx: &mut TestAppContext) {
    let mut r = start(cx, false, false);
    r.act(|s, cx| s.go(WIKI, cx));
    assert!(r.took().is_empty());
    r.up.set(true);
    r.cx.update(|_, cx| site::ready(cx));
    r.cx.run_until_parked();
    assert!(matches!(&r.took()[..], [Ask::Open(u), Ask::Place(Some(_))] if u == WIKI));
    r.hears(Heard::At { url: "about:blank".into(), title: String::new() });
    r.hears(Heard::At { url: format!("{WIKI}wiki/Mageblood"), title: "Mageblood".into() });
    r.hears(Heard::Loads(false));
    r.hears(Heard::History { back: true, forward: false });
    assert_eq!(r.act(|s, _| (s.url().to_string(), s.title().to_string(), s.loads(), s.can_go_back(), s.can_go_forward())), (format!("{WIKI}wiki/Mageblood"), "Mageblood".to_string(), false, true, false));
    r.act(|s, cx| { s.go_back(cx); s.go_forward(cx) });
    assert_eq!(r.took(), [Ask::Back]);
    // The browser ended and is up again: the page it was on.
    r.hears(Heard::Gone);
    assert!(matches!(&r.took()[..], [Ask::Shut, Ask::Open(u), Ask::Place(Some(_))] if *u == format!("{WIKI}wiki/Mageblood")));
    // No page came: it isn't tried for ever.
    r.hears(Heard::Failed);
    r.hears(Heard::Gone);
    assert_eq!(r.took(), [Ask::Shut], "nothing of it stays in the browser window");
    r.act(|s, cx| s.go(WIKI, cx));
    assert!(matches!(&r.took()[..], [Ask::Open(u), Ask::Place(Some(_))] if u == WIKI));
    r.act(|s, cx| s.shut(cx));
    assert_eq!(r.took(), [Ask::Shut]);
}

/// The same tool twice, one over the other.
#[gpui::test]
fn each_window_has_what_lies_over_its_own_page(cx: &mut TestAppContext) {
    let mut r = start(cx, true, false);
    r.act(|s, cx| s.go(WIKI, cx));
    let all = r.root.read_with(r.cx, |root, _| root.all.clone());
    r.cx.update(|w, cx| all.update(cx, |all, cx| all.open(&json!({ "wmId": 2, "wmType": KIND, "wmWants": "show", "anchor": { "pos": "tl", "x": 11., "y": 11. } }), None, Duration::ZERO, w, cx)));
    r.cx.run_until_parked();
    let ids: Vec<u64> = r.cx.update(|_, cx| site::kinds(cx)).into_iter().map(|k| k.0).collect();
    let second = r.made.borrow_mut().take().unwrap().0;
    r.cx.update(|_, cx| second.update(cx, |s, cx| s.go(WIKI, cx)));
    r.cx.run_until_parked();
    assert_eq!(r.cx.update(|_, cx| ids.iter().map(|id| site::window_of(*id, all.read(cx))).collect::<Vec<_>>()), [Some(1), Some(2)]);
    r.took();
    r.tool.clone().update(r.cx, |t, cx| { t.covers = true; cx.notify() });
    r.cx.run_until_parked();
    let told: Vec<_> = r.asked.borrow_mut().drain(..).collect();
    let [(id, place)] = &told[..] else { panic!("only one has something over it: {told:?}") };
    assert_eq!((*id, at(place).cuts.len()), (ids[0], 1));
}

/// The tool's keys go to its page each time that opens, and only those come back.
#[gpui::test]
fn the_tools_keys_with_the_keyboard_on_the_page(cx: &mut TestAppContext) {
    let mut r = start(cx, false, true);
    let heard = r.follow();
    let keys = || Ask::Keys(vec!["Alt + W".into()]);
    r.act(|s, cx| { s.keys(vec!["Alt + W".into()], cx); s.go(WIKI, cx) });
    r.up.set(true);
    r.act(|_, cx| cx.notify());
    let took = r.took();
    let opened = took.iter().position(|a| matches!(a, Ask::Open(_))).expect("it opens");
    assert_eq!(took[opened + 1], keys());
    r.act(|s, cx| s.keys(vec!["Alt + W".into()], cx));
    assert!(!r.took().contains(&keys()), "the same ones aren't told again");
    r.hears(Heard::Key("Alt + W".into()));
    r.hears(Heard::Key("Alt + X".into()));
    assert_eq!(heard.borrow_mut().split_off(0), [SiteEvent::Key("Alt + W".into())]);
}

/// A click in the page after typing in the filter: Escape is for the page's window at once, and what was typed stays.
#[gpui::test]
fn escape_in_the_page_is_not_the_filters(cx: &mut TestAppContext) {
    for poe2 in [false, true] {
        let r = start(cx, true, poe2);
        let (all, field) = r.cx.update(|w, cx| {
            let field = r.tool.read(cx).filter.clone();
            field.update(cx, |f, cx| f.set("belt", cx));
            w.focus(&field.focus_handle(cx), cx);
            (r.root.read(cx).all.clone(), field)
        });
        r.cx.run_until_parked();
        r.cx.update(|w, cx| {
            assert!(field.read(cx).is_focused(w));
            all.update(cx, |a, cx| a.page_held(1, w, cx));
            assert!(!all.update(cx, |a, cx| a.back_out(1, w, cx)), "nothing is left to go back from");
            assert_eq!(field.read(cx).text(), "belt");
            // Clicked again, the filter has its own Escape.
            w.focus(&field.focus_handle(cx), cx);
            assert!(all.update(cx, |a, cx| a.back_out(1, w, cx)) && field.read(cx).text().is_empty());
        });
    }
}

/// Its browser ends, or another takes its place: that is told once for all, whoever still talks.
#[gpui::test]
fn all_go_with_their_browser(cx: &mut TestAppContext) {
    let every = Duration::from_millis(1500);
    let mut r = start(cx, true, false);
    let heard = r.follow();
    r.act(|s, cx| { s.go(WIKI, cx); s.read(Some(("count", every)), cx) });
    r.took();
    r.up.set(false);
    r.cx.update(|_, cx| site::gone_all(cx));
    r.cx.run_until_parked();
    assert_eq!(heard.borrow_mut().split_off(0), [SiteEvent::Over]);
    assert!(!r.cx.update(|_, cx| site::any_read(cx)) && r.took().is_empty());
    // None comes by itself: it waits for the player.
    r.act(|s, cx| s.read(Some(("count", every)), cx));
    r.cx.update(|_, cx| site::fail_all(cx));
    r.cx.run_until_parked();
    assert_eq!(heard.borrow_mut().split_off(0), [SiteEvent::Over], "one that is read says so");
    assert!(!r.cx.update(|_, cx| site::any_read(cx)));
    r.up.set(true);
    r.cx.update(|_, cx| site::ready(cx));
    r.cx.run_until_parked();
    assert!(r.took().is_empty() && r.act(|s, _| s.failed()));
    r.act(|s, cx| s.go(WIKI, cx));
    assert!(matches!(&r.took()[..], [Ask::Open(u), Ask::Place(Some(_))] if u == WIKI));
}

/// Opened and closed again and again: a minute later nothing of any of them is left to run.
#[gpui::test]
fn a_closed_window_leaves_nothing_running(cx: &mut TestAppContext) { for poe2 in [false, true] { leaves_nothing(cx, poe2) } }
fn leaves_nothing(cx: &mut TestAppContext, poe2: bool) {
    let every = Duration::from_millis(1500);
    let r = start(cx, true, poe2);
    let all = r.root.read_with(r.cx, |root, _| root.all.clone());
    let mut gone = vec![];
    for id in 2..12 {
        r.cx.update(|w, cx| all.update(cx, |all, cx| all.open(&json!({ "wmId": id, "wmType": KIND, "wmWants": "show" }), None, Duration::ZERO, w, cx)));
        r.cx.run_until_parked();
        let (site, tool) = r.made.borrow_mut().take().unwrap();
        r.cx.update(|_, cx| site.update(cx, |s, cx| { s.go(WIKI, cx); s.read(Some(("count", every)), cx) }));
        gone.push((site.downgrade(), tool.downgrade()));
        r.cx.update(|_, cx| all.update(cx, |all, cx| all.shut(id, cx)));
        r.cx.run_until_parked();
    }
    r.cx.executor().advance_clock(Duration::from_secs(61));
    r.cx.run_until_parked();
    r.cx.update(|w, _| w.refresh());
    r.cx.run_until_parked();
    assert!(gone.iter().all(|(s, t)| s.upgrade().is_none() && t.upgrade().is_none()));
    r.took();
    r.cx.executor().advance_clock(every * 3);
    r.cx.run_until_parked();
    assert!(r.took().is_empty() && !r.cx.update(|_, cx| site::any_read(cx)));
}

#[gpui::test]
fn it_is_read_out_of_sight(cx: &mut TestAppContext) {
    let every = Duration::from_millis(1500);
    let mut r = start(cx, true, true);
    let heard = r.follow();
    r.tool.clone().update(r.cx, |t, cx| { t.shows = false; cx.notify() });
    r.act(|s, cx| { s.go("https://www.pathofexile.com/trade2/search/poe2/L/abc/live", cx); s.read(Some(("count", every)), cx) });
    assert!(matches!(r.took()[..], [Ask::Open(_)]), "it loads with no pane");
    assert!(r.cx.update(|_, cx| site::any_read(cx)));
    let turn = |r: &mut Run| { r.cx.executor().advance_clock(every); r.cx.run_until_parked(); r.took() };
    let [Ask::Run { call, code }] = &turn(&mut r)[..] else { panic!("not read") };
    assert_eq!(code, "count");
    assert!(turn(&mut r).is_empty(), "not asked twice");
    r.hears(Heard::Answer(*call, Ok(json!(3))));
    r.hears(Heard::Answer(*call, Ok(json!(4))));
    assert_eq!(heard.borrow_mut().split_off(0), [SiteEvent::Read(json!(3))]);
    // A script of the tool's own, beside it.
    let answer: gpui::Task<Result<Value, String>> = r.act(|s, cx| s.run("x", cx));
    let Some(Ask::Run { call, .. }) = r.took().pop() else { panic!("not run") };
    r.hears(Heard::Answer(call, Err("no".into())));
    r.cx.run_until_parked();
    assert_eq!(answer.now_or_never().unwrap(), Err("no".into()));
    let answer = r.act(|s, cx| s.run("x", cx));
    r.took();
    r.hears(Heard::Gone);
    assert_eq!(r.took(), [Ask::Shut]);
    assert_eq!(heard.borrow_mut().split_off(0), [SiteEvent::Over]);
    r.cx.run_until_parked();
    assert_eq!(answer.now_or_never().unwrap(), Err("The page is closed".into()));
    assert!(!r.cx.update(|_, cx| site::any_read(cx)));
    assert!(turn(&mut r).is_empty(), "it isn't opened again by itself");
}

// ---- a page that a feature leads ----

#[derive(Default)]
struct Nothing(std::sync::Mutex<Arc<Value>>);
impl App for Nothing {
    fn settings(&self) -> Arc<Value> { self.0.lock().unwrap().clone() }
    fn change(&self, _: &mut dyn FnMut(&mut Value)) {}
    fn ask(&self, _: Option<Game>, _: &str, _: &Value) -> Asked { Err("made up".into()) }
    fn read_back(&self, _: &str, _: Option<i64>, _: u64, _: u64) -> Vec<(String, Option<i64>)> { vec![] }
    fn chat(&self, _: &str) -> u32 { 0 }
    fn search_stash(&self, _: &str) {}
    fn sound(&self, _: Sound) {}
    fn open(&self, _: &str, _: Value) {}
    fn link(&self, _: &str) {}
    fn alert(&self, _: &str, _: &str) {}
    fn tell_page(&self, _: &str, _: Value) {}
    fn overlay_up(&self) -> bool { false }
    fn log(&self, _: &str) {}
}
#[derive(Default)]
struct Search { wish: Option<Wish>, heard: Vec<String> }
enum Do { Want(Option<Wish>), Rows(u32, Value), Over(u32) }
impl Feature for Search {
    const KINDS: &'static [&'static str] = &[KIND];
    const OWN_COPY: bool = true;
    type State = (Option<Wish>, Vec<String>);
    type Do = Do;
    fn state(&self) -> Self::State { (self.wish.clone(), self.heard.clone()) }
    fn act(&mut self, what: Do, cx: &mut Cx<Self>) {
        match what { Do::Want(w) => self.wish = w, Do::Rows(visit, rows) => self.heard.push(format!("{visit} {rows}")), Do::Over(visit) => self.heard.push(format!("{visit} over")) }
        cx.changed()
    }
}
#[gpui::test]
fn it_goes_by_a_feature(cx: &mut TestAppContext) {
    let asked: Wants = Rc::default();
    let to = asked.clone();
    let all = Features::new(Arc::new(Nothing::default()), Played::new(Game::Poe2, "made up"));
    let handle = all.add(Search::default);
    all.settings(&|_| true);
    cx.executor().allow_parking();
    cx.update(|cx| {
        site::connect(move |id, ask, _| { to.borrow_mut().push((id, ask)); true }, cx);
        site::led_by(&handle, |s| s.0.clone(), |visit, news| Some(match news { News::Read(v) => Do::Rows(visit, v), News::Over => Do::Over(visit) }), cx);
    });
    let every = Duration::from_millis(1500);
    let wish = |visit| Wish { url: "https://www.pathofexile.com/trade2/x/live".into(), visit, reads: Some(("count", every)) };
    // The feature works on a thread of its own.
    let mut until = |what: &str, ok: &dyn Fn(&mut TestAppContext) -> bool| {
        for _ in 0..400 { cx.run_until_parked(); if ok(cx) { return } std::thread::sleep(Duration::from_millis(5)) }
        panic!("never: {what}")
    };
    let took = |n: usize| { let a = asked.clone(); move |_: &mut TestAppContext| a.borrow().len() == n };
    handle.act(Do::Want(Some(wish(1))));
    until("it opens with no window", &took(1));
    until("it is asked", &|cx| { cx.executor().advance_clock(every); asked.borrow().len() == 2 });
    let (id, Ask::Run { call, .. }) = asked.borrow()[1].clone() else { panic!("not read") };
    until("its answer", &|cx| { cx.update(|cx| site::heard(id, Heard::Answer(call, Ok(json!(7))), cx)); handle.state().is_some_and(|s| s.1 == ["1 7"]) });
    // The same search again is a new load.
    handle.act(Do::Want(Some(wish(2))));
    until("a new load", &took(3));
    assert!(matches!(asked.borrow()[2].1, Ask::Go(_)));
    until("its end", &|cx| { cx.update(|cx| site::heard(id, Heard::Gone, cx)); handle.state().is_some_and(|s| s.1.last().is_some_and(|l| l == "2 over")) });
    handle.act(Do::Want(None));
    until("no page", &|cx| cx.update(|cx| site::of(&handle, cx).unwrap().read(cx).url().is_empty()));
    assert!(asked.borrow().len() == 4 && asked.borrow()[3].1 == Ask::Shut, "shut once, as it was gone: {:?}", asked.borrow());
    all.stop(Duration::from_secs(1));
}

/// A test on the PC reads what a note says by where its words are.
#[gpui::test]
fn a_note_tells_its_words(cx: &mut TestAppContext) {
    woke_ui::places::on();
    for poe2 in [false, true] {
        let r = start(cx, true, poe2);
        let _ = woke_ui::places::taken();
        r.cx.update(|_, cx| r.tool.update(cx, |_, cx| cx.emit(Say::Note("The live search stopped".into(), None))));
        r.cx.run_until_parked();
        let [areas, words] = woke_ui::places::taken();
        let [note, says] = [(&areas, "note"), (&words, "The live search stopped")].map(|(all, name)| all.iter().find(|p| p.0 == name).unwrap_or_else(|| panic!("no {name}: {all:?}")).1);
        assert!(says[0] >= note[0] && says[1] >= note[1] && says[0] + says[2] <= note[0] + note[2] && says[1] + says[3] <= note[1] + note[3], "{says:?} in {note:?}");
    }
}

/// Older settings can have a tool twice: each has its page, and hears of that one only.
#[gpui::test]
fn a_tool_that_is_there_twice_has_two(cx: &mut TestAppContext) {
    let asked: Wants = Rc::default();
    let to = asked.clone();
    let app = Arc::new(Nothing::default());
    let all = Features::new(app.clone(), Played::new(Game::Poe2, "made up"));
    let first = all.add(Search::default);
    let put = |ids: &[i64]| { *app.0.lock().unwrap() = Arc::new(json!({ "widgets": ids.iter().map(|id| json!({ "wmId": id, "wmType": KIND })).collect::<Vec<_>>() })); all.settings(&|_| true) };
    put(&[3]);
    cx.executor().allow_parking();
    cx.update(|cx| {
        site::connect(move |id, ask, _| { to.borrow_mut().push((id, ask)); true }, cx);
        site::led_by(&first, |s| s.0.clone(), |visit, news| Some(match news { News::Read(v) => Do::Rows(visit, v), News::Over => Do::Over(visit) }), cx);
    });
    let every = Duration::from_millis(1500);
    let wish = |url: &str| Do::Want(Some(Wish { url: url.into(), visit: 1, reads: Some(("count", every)) }));
    let mut until = |what: &str, ok: &dyn Fn(&mut TestAppContext) -> bool| {
        for _ in 0..400 { cx.run_until_parked(); if ok(cx) { return } std::thread::sleep(Duration::from_millis(5)) }
        panic!("never: {what}")
    };
    // It comes later: a backup was put back.
    put(&[3, 9]);
    let two = first.of(9);
    until("both run", &|_| first.state().is_some() && two.state().is_some());
    first.act(wish("https://a/"));
    two.act(wish("https://b/"));
    until("both open", &|_| asked.borrow().iter().filter(|a| matches!(a.1, Ask::Open(_))).count() == 2);
    let page = |url: &str| asked.borrow().iter().find(|a| a.1 == Ask::Open(url.into())).unwrap().0;
    let (a, b) = (page("https://a/"), page("https://b/"));
    assert_ne!(a, b);
    let shows = |cx: &mut TestAppContext, h: &woke_feature::Handle<Search>| cx.update(|cx| site::of(h, cx).unwrap().read(cx).url().to_string());
    until("each its own", &|cx| (shows(cx, &first), shows(cx, &two)) == ("https://a/".into(), "https://b/".into()));
    until("asked", &|cx| { cx.executor().advance_clock(every); asked.borrow().iter().any(|q| q.0 == b && matches!(q.1, Ask::Run { .. })) });
    let call = asked.borrow().iter().find_map(|q| match &q.1 { Ask::Run { call, .. } if q.0 == b => Some(*call), _ => None }).unwrap();
    until("its rows", &|cx| { cx.update(|cx| site::heard(b, Heard::Answer(call, Ok(json!(7))), cx)); two.state().is_some_and(|s| s.1 == ["1 7"]) });
    assert!(first.state().unwrap().1.is_empty(), "nobody else's");
    // The first is removed: the other is the tool's first now, and its window has that one's page.
    put(&[9]);
    until("its own is shut", &|_| asked.borrow().iter().any(|q| q.0 == b && q.1 == Ask::Shut));
    until("the first's", &|cx| shows(cx, &two) == "https://a/");
    all.stop(Duration::from_secs(1));
}
