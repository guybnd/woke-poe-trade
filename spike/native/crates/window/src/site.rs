//! Another site inside a tool's window: the trade site beside your searches, the
//! wiki in Item lookup. `Site` is the page, `pane` its place in the window. The
//! page goes where its pane is drawn and hides when no pane is; no tool puts it
//! anywhere. It is a real browser, in the window that today's pages are in
//! (crates/pages, `windows.rs`), over the overlay: what we draw lies under it,
//! but for menus, tooltips, notes and windows in front, which get a hole.
use futures::channel::oneshot;
use crate::Windows;
use gpui::{AnyElement, App, AppContext as _, Bounds, Context, Div, Entity, EntityId, EventEmitter, Global, Pixels, SharedString, Subscription, Task, WeakEntity, Window, canvas, div, prelude::*, px};
use serde_json::Value;
use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::rc::Rc;
use std::time::Duration;
use woke_feature::{Feature, Handle};
use woke_pages::sites::{Ask, Heard, OURS, Placed};
use woke_ui::parts::bits::icon_button;
use woke_ui::parts::look::*;
use woke_ui::parts::states::{empty_with, sign};
use woke_ui::widgets::button;

/// Passes a site's wish to the browser. False: there is none yet.
type Tell = Rc<dyn Fn(u64, Ask, &mut App) -> bool>;
#[derive(Default)]
struct Hub { tell: Option<Tell>, count: u64, calls: u64, all: BTreeMap<u64, (&'static str, WeakEntity<Site>)>, /** Those that are read. */ read: BTreeSet<u64>, /** By its tool, and the number of one that is there twice. */ led: HashMap<(&'static str, Option<i64>), (Entity<Site>, Subscription)> }
impl Global for Hub {}

/// A pane as it was drawn, on the screen.
#[derive(Clone, Debug)]
struct Drawn { id: u64, /** The window it is in. */ frame: Option<EntityId>, at: Bounds<Pixels> }
/// Something of ours over a pane: of the window it is in, or of the part of the overlay with that name.
#[derive(Clone, Debug)]
struct Mark { name: &'static str, frame: Option<EntityId>, at: Bounds<Pixels> }
thread_local! {
    /// In the frame that is being drawn: panes, and what lies over them.
    static FRAME: RefCell<(Vec<Drawn>, Vec<Mark>)> = RefCell::default();
    /// The window that is being laid out.
    static INSIDE: Cell<Option<EntityId>> = const { Cell::new(None) };
}
/// Around what a window draws: panes and marks between the two are of that one, whatever lies in the same place.
pub(crate) fn inside(frame: Option<EntityId>) -> impl IntoElement { canvas(move |_, _, _| INSIDE.set(frame), |_, _, _, _| ()).absolute().size_0() }

/// What a tool hears of its site; `cx.subscribe(&site, ..)`. A new address, title
/// or load only draws it anew (`cx.observe`).
#[derive(Clone, Debug, PartialEq)]
pub enum SiteEvent {
    /// It can be read, after each load.
    Ready,
    Failed,
    /// What the script of `read` answered.
    Read(Value),
    /// The page that was read is gone for good (its browser ended, you signed out). It isn't read any more.
    Over,
    /// The player clicked in it, or typed there.
    Used,
    /// One of `Site::keys` was pressed in it.
    Key(SharedString),
}

struct Reads { code: SharedString, every: Duration, /** Asked, and not answered so many turns since. */ call: Option<(u64, u8)>, _clock: Task<()> }
pub struct Site {
    id: u64,
    /// Where the tool sent it, and where it is since.
    asked: String,
    at: String,
    title: SharedString,
    loads: bool,
    failed: bool,
    back: bool,
    forward: bool,
    /// It has a page in the browser.
    there: bool,
    placed: Option<Placed>,
    calls: HashMap<u64, oneshot::Sender<Result<Value, String>>>,
    reads: Option<Reads>,
    keys: Vec<String>,
}
impl EventEmitter<SiteEvent> for Site {}

impl Site {
    /// `kind`: the wmType of its tool. Costs nothing before `go`.
    pub fn new(kind: &'static str, cx: &mut App) -> Entity<Site> {
        let hub = cx.default_global::<Hub>();
        hub.count += 1;
        let id = OURS + hub.count;
        let it = cx.new(|cx| {
            cx.on_release(|s: &mut Site, cx| { let hub = cx.default_global::<Hub>(); hub.all.remove(&s.id); hub.read.remove(&s.id); s.ask(Ask::Shut, cx); }).detach();
            Site { id, asked: String::new(), at: String::new(), title: SharedString::default(), loads: false, failed: false, back: false, forward: false, there: false, placed: None, calls: HashMap::new(), reads: None, keys: vec![] }
        });
        cx.default_global::<Hub>().all.insert(id, (kind, it.downgrade()));
        it
    }
    /// Its address now, as the browser says.
    pub fn url(&self) -> &str { if self.at.is_empty() { &self.asked } else { &self.at } }
    pub fn title(&self) -> &SharedString { &self.title }
    pub fn loads(&self) -> bool { self.loads }
    pub fn failed(&self) -> bool { self.failed }
    pub fn can_go_back(&self) -> bool { self.back }
    pub fn can_go_forward(&self) -> bool { self.forward }

    /// To this address, also when it is there already. The page loads once its pane is
    /// drawn, or at once if it is there or read.
    pub fn go(&mut self, url: impl Into<String>, cx: &mut Context<Self>) {
        self.asked = url.into();
        (self.at, self.title, self.failed) = (String::new(), SharedString::default(), false);
        // What the page before still answers isn't the new one's.
        if let Some(r) = &mut self.reads { r.call = None }
        if self.there { self.loads = self.ask(Ask::Go(self.asked.clone()), cx) } else if self.reads.is_some() { self.open(cx); }
        cx.notify();
    }
    /// Keys that are the tool's also with the keyboard on the page: `SiteEvent::Key`. Escape and the overlay's own are the app's by themselves.
    pub fn keys(&mut self, keys: Vec<String>, cx: &mut App) {
        if self.keys == keys { return }
        self.keys = keys;
        self.ask(Ask::Keys(self.keys.clone()), cx);
    }
    pub fn reload(&mut self, cx: &mut Context<Self>) {
        self.failed = false;
        if self.there { self.ask(Ask::Reload, cx); }
        cx.notify();
    }
    pub fn go_back(&mut self, cx: &mut Context<Self>) { if self.back { self.ask(Ask::Back, cx); } }
    pub fn go_forward(&mut self, cx: &mut Context<Self>) { if self.forward { self.ask(Ask::Forward, cx); } }
    /// Its page is closed, until the next `go`.
    pub fn shut(&mut self, cx: &mut Context<Self>) {
        self.read(None, cx);
        if self.there { self.ask(Ask::Shut, cx); }
        self.asked.clear();
        self.left();
        cx.notify();
    }
    /// Runs a script on the page, seen or not. On pathofexile.com only those in
    /// `woke_pages::signed::SCRIPTS` may.
    pub fn run(&mut self, code: impl Into<String>, cx: &mut Context<Self>) -> Task<Result<Value, String>> {
        let (tell, answer) = oneshot::channel();
        if self.there {
            let call = Site::call(cx);
            self.calls.insert(call, tell);
            self.ask(Ask::Run { call, code: code.into() }, cx);
        }
        cx.background_executor().spawn(async move { answer.await.unwrap_or_else(|_| Err("The page is closed".into())) })
    }
    /// Runs a script again and again, seen or not, also with the overlay away: `SiteEvent::Read`
    /// has its answers. The page stays loaded for as long. None ends it.
    pub fn read(&mut self, what: Option<(&str, Duration)>, cx: &mut Context<Self>) {
        if self.reads.as_ref().map(|r| (r.code.as_ref(), r.every)) == what { return }
        self.reads = what.map(|(code, every)| Reads { code: code.to_string().into(), every, call: None, _clock: cx.spawn(async move |this, cx| loop {
            cx.background_executor().timer(every).await;
            if this.update(cx, |s, cx| s.look(cx)).is_err() { return }
        }) });
        // Said before it opens: the browser may not go now.
        let read = &mut cx.default_global::<Hub>().read;
        if self.reads.is_some() { read.insert(self.id); self.open(cx); } else { read.remove(&self.id); }
    }
    fn look(&mut self, cx: &mut Context<Self>) {
        if !self.there { self.open(cx); return }
        let Some(r) = &mut self.reads else { return };
        // A page that is slow isn't asked twice, but one lost answer doesn't end it.
        if let Some((_, turns)) = &mut r.call && *turns < 10 { *turns += 1; return }
        let (call, code) = (Site::call(cx), r.code.to_string());
        r.call = Some((call, 0));
        self.ask(Ask::Run { call, code }, cx);
    }
    fn call(cx: &mut App) -> u64 { let hub = cx.default_global::<Hub>(); hub.calls += 1; hub.calls }

    fn ask(&self, what: Ask, cx: &mut App) -> bool {
        if !self.there && !matches!(what, Ask::Open(_)) { return false }
        let tell = cx.default_global::<Hub>().tell.clone();
        tell.is_some_and(|tell| tell(self.id, what, cx))
    }
    /// True: it has a page.
    fn open(&mut self, cx: &mut Context<Self>) -> bool {
        if !self.there && !self.failed && !self.asked.is_empty() {
            // Where it was when its browser went, but not on the way of a sign-in elsewhere.
            let host = |u: &str| u.split('/').nth(2).map(str::to_string);
            let to = if !self.at.is_empty() && host(&self.at) == host(&self.asked) { self.at.clone() } else { self.asked.clone() };
            self.there = self.ask(Ask::Open(to), cx);
            self.loads = self.there;
            if !self.keys.is_empty() { self.ask(Ask::Keys(self.keys.clone()), cx); }
            if self.there { cx.notify() }
        }
        self.there
    }
    /// Its page is gone.
    fn left(&mut self) {
        (self.there, self.placed, self.loads, self.back, self.forward) = (false, None, false, false, false);
        self.calls.clear();
    }
    /// Where its pane is in this frame.
    fn stand(&mut self, to: Option<Placed>, cx: &mut Context<Self>) {
        let to = to.filter(|_| self.open(cx));
        if to != self.placed { self.ask(Ask::Place(to.clone()), cx); self.placed = to }
    }
    fn over(&mut self, cx: &mut Context<Self>) { if self.reads.is_some() { self.read(None, cx); cx.emit(SiteEvent::Over) } }
    fn went(&mut self, cx: &mut Context<Self>) { self.left(); self.over(cx); cx.notify() }
    fn heard(&mut self, what: Heard, cx: &mut Context<Self>) {
        // Shut meanwhile, or gone: old news.
        if !self.there { return }
        match what {
            Heard::At { url, title } => {
                // What it starts on, and what comes before the address it was sent to.
                if !url.is_empty() && url != "about:blank" { (self.at, self.title) = (url, title.into()) }
            }
            Heard::Loads(on) => { self.loads = on; if on { self.failed = false } }
            Heard::Ready => cx.emit(SiteEvent::Ready),
            Heard::Failed => { self.failed = true; cx.emit(SiteEvent::Failed) }
            Heard::History { back, forward } => (self.back, self.forward) = (back, forward),
            Heard::Answer(call, answer) => {
                if let Some(tell) = self.calls.remove(&call) { let _ = tell.send(answer); return }
                if let Some(r) = self.reads.as_mut().filter(|r| r.call.is_some_and(|c| c.0 == call)) {
                    r.call = None;
                    // None: the page was changing.
                    if let Ok(answer) = answer { cx.emit(SiteEvent::Read(answer)) }
                }
                return
            }
            Heard::Over => self.over(cx),
            Heard::Gone => {
                // What it leaves in the browser window goes too: its place, and the page that broke.
                self.ask(Ask::Shut, cx);
                self.went(cx)
            }
            Heard::Held(on) => { if on { cx.emit(SiteEvent::Used) } return }
            Heard::Key(key) => { if self.keys.contains(&key) { cx.emit(SiteEvent::Key(key.into())) } return }
        }
        cx.notify();
    }
}

// ---- drawn by a tool ----

/// The page's place: it fills what it is put in, `div().flex_1().min_h_0().child(pane(&site, cx))`.
pub fn pane(site: &Entity<Site>, cx: &App) -> Div {
    let s = site.read(cx);
    let id = s.id;
    // Seen only while there is no page over it.
    let under = if s.failed && !s.there {
        let again = site.clone();
        Some(empty_with(Some(sign('\u{f071}')), "The page didn't load.", vec![button("site-again").child("Try again").on_click(move |_, _, cx| again.update(cx, |s, cx| { let to = s.url().to_string(); s.go(to, cx) })).into_any_element()]))
    } else { (!s.asked.is_empty()).then(|| empty_with(None, "Loading the page", vec![])) };
    let gives_way = s.failed && !s.there;
    div().relative().size_full().overflow_hidden().flex().items_center().justify_center().children(under)
        .child(canvas(move |b, w, _| {
            let seen = b.intersect(&w.content_mask().bounds);
            if !gives_way && seen.size.width > px(1.) && seen.size.height > px(1.) { let at = seen.map(|v| v * w.zoom()); FRAME.with(|f| f.borrow_mut().0.push(Drawn { id, frame: INSIDE.get(), at })) }
        }, |_, _, _, _| ()).absolute().top_0().left_0().size_full())
}
/// A child of something of ours that lies over a pane, in the same window and no menu or tooltip
/// (they need nothing): the page gets a hole there. Its parent is `relative()` or `absolute()`.
pub fn over() -> impl IntoElement { over_as("") }
/// The same for a part of the overlay that no tool's window has: `placed` is told by this name when it lies in front.
pub fn over_as(name: &'static str) -> impl IntoElement {
    canvas(move |b, w, _| { let at = b.map(|v| v * w.zoom()); FRAME.with(|f| f.borrow_mut().1.push(Mark { name, frame: INSIDE.get(), at })) }, |_, _, _, _| ()).absolute().top_0().left_0().size_full()
}
/// The line over a pane: back, forward, load again, the page's title, and what the
/// tool adds at its end. A gold line runs under it while the page loads.
pub fn bar(site: &Entity<Site>, ends: Vec<AnyElement>, cx: &App) -> Div { bar_as(site, None, ends, cx) }
/// The same with a title of the tool's own.
pub fn bar_as(site: &Entity<Site>, title: Option<SharedString>, ends: Vec<AnyElement>, cx: &App) -> Div {
    let s = site.read(cx);
    let act = |f: fn(&mut Site, &mut Context<Site>)| { let site = site.clone(); move |_: &gpui::ClickEvent, _: &mut Window, cx: &mut App| site.update(cx, f) };
    let (url, words) = (s.url().to_string(), if let Some(t) = title { t } else if s.title.is_empty() { SharedString::from(s.url().to_string()) } else { s.title.clone() });
    div().relative().flex().flex_none().items_center().gap(px(4.)).h(px(28.)).px(px(8.)).border_b_1().border_color(LINE)
        .child(icon_button("site-back", '\u{f060}', "Back").when(!s.back, |d| d.opacity(0.35).cursor_default()).on_click(act(Site::go_back)))
        .child(icon_button("site-forward", '\u{f061}', "Forward").when(!s.forward, |d| d.opacity(0.35).cursor_default()).on_click(act(Site::go_forward)))
        .child(icon_button("site-reload", '\u{f2f9}', "Load again").on_click(act(Site::reload)))
        .child(div().flex_1().min_w_0().truncate().body(SM).text_color(DIM).child(words))
        .children((!url.is_empty()).then(|| icon_button("site-out", '\u{f35d}', "Open in your browser").on_click(move |_, _, cx| woke_ui::open_link(&url, cx))))
        .children(ends)
        .children(s.loads.then(|| div().absolute().bottom(px(-1.)).left_0().right_0().h(px(2.)).bg(gpui::Rgba { a: 0.6, ..ACCENT })))
}

// ---- a feature's page ----

/// The page a feature wants. Another `visit` loads anew, at the same address too.
#[derive(Clone, Debug, PartialEq)]
pub struct Wish { pub url: String, pub visit: u32, pub reads: Option<(&'static str, Duration)> }
/// For the feature, of the page of that visit.
pub enum News { Read(Value), Over }

/// A page that goes by its feature's state, with its window open or not: a live search is
/// read while you play. One line in `sites` of crates/app/src/features.rs; the window draws
/// `of(&handle)`. `wish`: none is no page. A tool that is there twice (`OWN_COPY`) has a page each.
pub fn led_by<F: Feature>(handle: &Handle<F>, wish: fn(&F::State) -> Option<Wish>, tell: fn(u32, News) -> Option<F::Do>, cx: &mut App) { lead(None, handle, wish, tell, cx) }
fn lead<F: Feature>(id: Option<i64>, handle: &Handle<F>, wish: fn(&F::State) -> Option<Wish>, tell: fn(u32, News) -> Option<F::Do>, cx: &mut App) {
    let kind = F::KINDS[0];
    let site = Site::new(kind, cx);
    let had: Rc<RefCell<Option<Wish>>> = Rc::default();
    let (visit, to) = (had.clone(), handle.clone());
    let heard = cx.subscribe(&site, move |_, e: &SiteEvent, _| {
        let news = match e { SiteEvent::Read(v) => News::Read(v.clone()), SiteEvent::Over => News::Over, _ => return };
        if let Some(what) = visit.borrow().as_ref().and_then(|w| tell(w.visit, news)) { to.act(what) }
    });
    let (mut rings, handle, it) = (handle.watch(), handle.clone(), site.downgrade());
    cx.default_global::<Hub>().led.insert((kind, id), (site, heard));
    cx.spawn(async move |cx| {
        use futures::StreamExt;
        loop {
            if id.is_none() {
                let new: Vec<_> = handle.others().into_iter().filter(|(n, _)| cx.update(|cx| !cx.default_global::<Hub>().led.contains_key(&(kind, Some(*n))))).collect();
                for (n, h) in new { cx.update(|cx| lead(Some(n), &h, wish, tell, cx)) }
            }
            // One that the first speaks for has none: its window shows the first's.
            let now = (id == handle.apart()).then(|| handle.state()).flatten().and_then(|s| wish(&s));
            let was = had.replace(now.clone());
            if was != now {
                let done = it.update(cx, |s, cx| match now {
                    None => s.shut(cx),
                    Some(w) => {
                        if was.is_none_or(|was| (was.visit, &was.url) != (w.visit, &w.url)) {
                            // What still comes of the page before isn't the new one's.
                            s.read(None, cx);
                            s.go(w.url, cx)
                        }
                        s.read(w.reads, cx)
                    }
                });
                if done.is_err() { return }
            }
            if rings.next().await.is_none() { return }
        }
    }).detach();
}
/// The page of `led_by`, for the window's `pane` and `bar`.
pub fn of<F: Feature>(handle: &Handle<F>, cx: &App) -> Option<Entity<Site>> { cx.try_global::<Hub>()?.led.get(&(F::KINDS[0], handle.apart())).map(|l| l.0.clone()) }

// ---- for the app ----

/// Joins them to the browser.
pub fn connect(tell: impl Fn(u64, Ask, &mut App) -> bool + 'static, cx: &mut App) { cx.default_global::<Hub>().tell = Some(Rc::new(tell)) }
/// A frame begins: nothing of it is drawn yet.
pub fn begin() { INSIDE.set(None); FRAME.with(|f| *f.borrow_mut() = Default::default()) }
/// Whether the last frame had any.
pub fn any_drawn() -> bool { FRAME.with(|f| !f.borrow().0.is_empty()) }
/// Where a page would show through.
pub struct Front { /** On the screen. */ pub at: Vec<Bounds<Pixels>>, /** Parts drawn with `over_as`. */ pub named: Vec<&'static str> }
/// The pages of this frame, in real pixels, each with the holes for what lies over it. `front`: what
/// is in front of that window; without a number, of a pane that is in none.
pub fn placed(windows: &Windows, front: impl Fn(Option<i64>) -> Front, scale: f32, cx: &App) -> Vec<(u64, Placed)> {
    let (panes, marks) = FRAME.with(|f| f.borrow().clone());
    let real = |b: Bounds<Pixels>| {
        // Edge to edge, so that a page and a hole beside it leave no line between them.
        let edge = |v: Pixels| (f32::from(v) * scale).round() as i32;
        let (x, y) = (edge(b.origin.x), edge(b.origin.y));
        [x, y, edge(b.right()) - x, edge(b.bottom()) - y]
    };
    panes.into_iter().map(|p| {
        let owner = p.frame.and_then(|f| windows.of_frame(f));
        let mut over = front(owner);
        over.at.extend(marks.iter().filter(|m| if m.name.is_empty() { m.frame == p.frame } else { over.named.contains(&m.name) }).map(|m| m.at));
        over.at.extend(owner.and_then(|id| windows.frame(id)?.read(cx).place(cx).1));
        (p.id, Placed { at: real(p.at), cuts: over.at.into_iter().filter(|o| o.intersects(&p.at)).map(real).collect() })
    }).collect()
}
fn all(cx: &App) -> Vec<Entity<Site>> { cx.try_global::<Hub>().map(|h| h.all.values().filter_map(|s| s.1.upgrade()).collect()).unwrap_or_default() }
/// Where they stand from here on; those not named hide.
pub fn place(at: &[(u64, Placed)], cx: &mut App) {
    for s in all(cx) { s.update(cx, |s, cx| { let to = at.iter().find(|a| a.0 == s.id).map(|a| a.1.clone()); s.stand(to, cx) }) }
}
pub fn heard(id: u64, what: Heard, cx: &mut App) {
    let site = cx.try_global::<Hub>().and_then(|h| h.all.get(&id)?.1.upgrade());
    if let Some(s) = site { s.update(cx, |s, cx| s.heard(what, cx)) }
}
/// The browser ended, or goes now: every page went with it. What it still says of them is
/// nobody's news, so this is told by who lets go of it.
pub fn gone_all(cx: &mut App) { for s in all(cx) { s.update(cx, |s, cx| if s.there { s.went(cx) }) } }
/// There is no browser for them, and none comes by itself: each offers another try, and one that is read isn't any more.
pub fn fail_all(cx: &mut App) { for s in all(cx) { s.update(cx, |s, cx| if !s.there && !s.asked.is_empty() { s.failed = true; s.over(cx); cx.notify() }) } }
/// The browser is there: those that wait for it open.
pub fn ready(cx: &mut App) {
    for s in all(cx) { s.update(cx, |s, cx| { if s.reads.is_some() { s.open(cx); } cx.notify() }) }
}
/// One of them is read: the browser may not end or sleep.
pub fn any_read(cx: &App) -> bool { cx.try_global::<Hub>().is_some_and(|h| !h.read.is_empty()) }
/// The tools with a page there, on screen or not.
pub fn there(cx: &App) -> Vec<&'static str> { cx.try_global::<Hub>().map(|h| h.all.values().filter(|s| s.1.upgrade().is_some_and(|s| s.read(cx).there)).map(|s| s.0).collect()).unwrap_or_default() }
/// The window it was last drawn in.
pub fn window_of(id: u64, windows: &Windows) -> Option<i64> { FRAME.with(|f| f.borrow().0.iter().find(|d| d.id == id)?.frame).and_then(|f| windows.of_frame(f)) }
/// Each with its tool.
pub fn kinds(cx: &App) -> Vec<(u64, &'static str)> { cx.try_global::<Hub>().map(|h| h.all.iter().map(|(id, s)| (*id, s.0)).collect()).unwrap_or_default() }
