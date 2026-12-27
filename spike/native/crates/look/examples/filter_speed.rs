//! How long the loot filter's window takes, in a real window with real threads,
//! on the prices its checks use: `speed [poe1|poe2]`. For each thing you do:
//! when the screen shows it, when all it changes is done, and the longest the
//! window stood still. testing/perf/loot-filter-speed.spec.ts times today's app.
use gpui::*;
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};
use woke_core::{Game, GameData};
use woke_filter_ui::edit::{Do, Scope};
use woke_filter_ui::nav::{Gear, Loot, Tab};
use woke_filter_ui::{Disk, Editor, Filter, Market, SIZE};
use woke_loot::Str;
use woke_loot::cats::Kind;
use woke_loot::clusters::NinjaLine;
use woke_loot::compose::Snapshot;
use woke_loot::economy::{Price, Prices2};
use woke_loot::style::{Colour, Patch};
use woke_loot::tuning::Game as LootGame;
use woke_loot::weight_settings::Wk;

type Line = (Str, Str, Str, f64, f64);
#[derive(serde::Deserialize)]
struct One { items: Vec<Line>, clusters: Vec<NinjaLine> }
#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct Two { divine_chaos: f64, items: Vec<Line> }
fn prices(public: &Path, poe2: bool) -> Snapshot {
    if poe2 {
        let d: Two = woke_loot::ranks::json(&public.join("data/poe2/day1-prices.json")).unwrap();
        let item: std::collections::HashMap<Str, f64> = d.items.iter().filter(|r| r.2.is_empty()).map(|r| (r.1.clone(), r.3 * d.divine_chaos)).collect();
        let unique = item.iter().map(|(k, v)| (k.clone(), vec![(Str::new(), *v)])).collect();
        return Snapshot { divine: Some(d.divine_chaos), two: Prices2 { item, unique }, ..Default::default() };
    }
    let c: One = serde_json::from_slice(&std::fs::read(public.join("../../testing/fixtures/drops/poe1-prices.json")).unwrap()).unwrap();
    let items = c.items.into_iter().map(|(kind, name, variant, chaos, gaps)| Price { kind, name, variant, chaos, gaps: Some(gaps), ..Price::default() }).collect();
    Snapshot { divine: Some(174.), items, clusters: woke_loot::clusters::read(&c.clusters), ..Default::default() }
}

struct Stage(Option<AnyView>);
impl Render for Stage { fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement { div().size_full().children(self.0.clone()) } }

/// What this thread has worked so far, in ms: waiting for the screen or another program isn't in it.
fn worked() -> f64 { std::fs::read_to_string("/proc/thread-self/schedstat").ok().and_then(|s| s.split(' ').next()?.parse::<f64>().ok()).unwrap_or(0.) / 1e6 }
/// What Rust holds now, in bytes: neither the graphics driver nor free pieces count.
struct Counted;
static HELD: AtomicUsize = AtomicUsize::new(0);
unsafe impl GlobalAlloc for Counted {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 { HELD.fetch_add(l.size(), Relaxed); unsafe { System.alloc(l) } }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) { HELD.fetch_sub(l.size(), Relaxed); unsafe { System.dealloc(p, l) } }
}
#[global_allocator]
static HEAP: Counted = Counted;
fn held() -> f64 { HELD.load(Relaxed) as f64 / 1048576. }
fn ms(d: Duration) -> f64 { d.as_secs_f64() * 1000. }
/// Two frames on: what changed before is on the screen.
async fn drawn(win: AnyWindowHandle, cx: &mut AsyncApp) {
    for _ in 0..2 {
        let (done, seen) = (Rc::new(Cell::new(false)), Rc::new(Cell::new(false)));
        let d = done.clone();
        win.update(cx, |_, w, _| w.on_next_frame(move |_, _| d.set(true))).unwrap();
        while !done.get() { cx.background_executor().timer(Duration::from_micros(500)).await }
        seen.set(true);
    }
}
struct Run { win: AnyWindowHandle, gap: Rc<Cell<f64>>, tag: &'static str }
impl Run {
    async fn time(&self, cx: &mut AsyncApp, name: &str, go: impl FnOnce(&mut Window, &mut App), done: impl Fn(&App) -> bool) {
        cx.background_executor().timer(Duration::from_millis(120)).await;
        self.gap.set(0.);
        let (at, from) = (Instant::now(), worked());
        self.win.update(cx, |_, w, cx| go(w, cx)).unwrap();
        let handled = ms(at.elapsed());
        drawn(self.win, cx).await;
        let (shown, work) = (ms(at.elapsed()), worked() - from);
        let mut right = shown;
        if !cx.update(|cx| done(cx)) {
            while !cx.update(|cx| done(cx)) { cx.background_executor().timer(Duration::from_millis(1)).await }
            drawn(self.win, cx).await;
            right = ms(at.elapsed());
        }
        let draw = self.win.update(cx, |_, w, cx| { w.refresh(); let t = Instant::now(); w.draw(cx).clear(cx); ms(t.elapsed()) }).unwrap();
        println!("{:<5} {name:<34} shown {shown:7.1}  work {work:6.1}  done {right:7.1}  longest stop {:6.1}  handler {handled:6.1}  full draw {draw:5.1}", self.tag, self.gap.get());
    }
}

fn main() {
    let only = std::env::args().nth(1);
    let folder = |name: &str| PathBuf::from(std::env::var_os(name).unwrap_or_else(|| panic!("{name} isn't set")));
    let (public, assets) = (folder("WOKE_NATIVE_DATA"), folder("WOKE_NATIVE_ASSETS"));
    let kept = std::env::temp_dir().join(format!("woke-loot-speed-{}", std::process::id()));
    let icons = public.join("../../testing/fixtures/icons");
    woke_ui::art::set_fetch(move |url| std::fs::read(icons.join(url.split_once("poecdn.com/")?.1)).ok());
    woke_panel::item_tip::set_data_root(public.clone());
    gpui_platform::application().run(move |cx| {
        woke_ui::init(assets.as_ref(), cx);
        let opening = cx.open_window(WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds(point(px(0.), px(0.)), size(px(SIZE.0), px(SIZE.1))))), ..Default::default() }, |_, cx| cx.new(|_| Stage(None)));
        cx.spawn(async move |cx| {
            let win = opening.await.unwrap();
            let stage = win.update(cx, |_, _, cx| cx.entity()).unwrap();
            let win: AnyWindowHandle = win.into();
            let gap = Rc::new(Cell::new(0.));
            let beat = gap.clone();
            // The longest time between two of these is the longest the window stood still.
            cx.spawn(async move |cx| loop {
                let t = Instant::now();
                cx.background_executor().timer(Duration::from_millis(1)).await;
                beat.set(f64::max(beat.get(), ms(t.elapsed()) - 1.));
            }).detach();
            for poe2 in [false, true] {
                let tag = if poe2 { "poe2" } else { "poe1" };
                if only.as_deref().is_some_and(|o| o != tag) { continue }
                let (core, game) = if poe2 { (Game::Poe2, LootGame::Poe2) } else { (Game::Poe1, LootGame::Poe1) };
                // The app has both of these before any window opens.
                let data = GameData::load(&public, core).ok().map(Arc::new);
                let market = Market { prices: Some(Arc::new(prices(&public, poe2))), league: "Standard".into(), at: Some(woke_filter_ui::store::now()), ..Default::default() };
                let r = Run { win, gap: gap.clone(), tag };
                let (public, disk) = (public.clone(), Disk::new(&kept, game));
                let dir = disk.filters();
                // The whole filter, by price and by score, as for today's app.
                std::fs::create_dir_all(&disk.dir).unwrap();
                std::fs::write(disk.dir.join("settings.json"), r#"{"neversink":{"level":1},"presets":{"currency":{"on":true},"weights":{"on":true}}}"#).unwrap();
                let slot: Rc<std::cell::RefCell<Option<Entity<Editor>>>> = Rc::default();
                let filter: Rc<std::cell::RefCell<Option<Entity<Filter>>>> = Rc::default();
                let still = { let filter = filter.clone(); move |cx: &App| filter.borrow().as_ref().is_some_and(|f| { let f = f.read(cx); f.error.is_some() || f.built.is_some() && !f.building && !f.saving }) };
                let show = |e: Entity<Editor>, cx: &mut App| { e.read(cx).tour().clone().update(cx, |t, cx| t.end(cx)); stage.update(cx, |s, cx| { s.0 = Some(e.into()); cx.notify() }) };
                let before = held();
                r.time(cx, "open, first time", |w, cx| {
                    let f = Filter::open(public, disk, game, data, market, cx);
                    let e = cx.new(|cx| Editor::new(f.clone(), None, w, cx));
                    (*filter.borrow_mut(), *slot.borrow_mut()) = (Some(f), Some(e.clone()));
                    show(e, cx);
                }, &still).await;
                let f = filter.borrow().clone().unwrap();
                println!("{tag:<5} rows {}", cx.update(|cx| f.read(cx).built.as_ref().map_or(0, |b| b.rows.len())));
                r.time(cx, "close", |_, cx| stage.update(cx, |s, cx| { s.0 = None; cx.notify() }), &still).await;
                println!("{tag:<5} holds {:.1} MB opened once and closed, {before:.1} before", held());
                r.time(cx, "open again", |w, cx| { let e = cx.new(|cx| Editor::new(f.clone(), None, w, cx)); *slot.borrow_mut() = Some(e.clone()); show(e, cx) }, &still).await;
                let e = slot.borrow().clone().unwrap();
                let go = |tab: Tab, page: Loot| { let e = e.clone(); move |_: &mut Window, cx: &mut App| e.read(cx).nav().clone().update(cx, |n, cx| if tab == Tab::Loot { n.pick(page, cx) } else { n.pick_tab(tab, cx) }) };
                let gear = |g: Gear| { let e = e.clone(); move |_: &mut Window, cx: &mut App| e.read(cx).nav().clone().update(cx, |n, cx| { n.pick_tab(Tab::Gear, cx); n.pick_gear(g, cx) }) };
                let level = |l: usize| { let f = f.clone(); move |_: &mut Window, cx: &mut App| f.update(cx, |f, cx| f.set_level(l, cx)) };
                let ruler = |d: Do| { let f = f.clone(); move |_: &mut Window, cx: &mut App| f.update(cx, |f, cx| f.ruler_do(Scope::All, d, cx)) };
                let cur = Loot::Priced(Kind::Currency);
                // What each of these times has in it before anything is done: two frames of the same picture.
                r.time(cx, "nothing", |_, _| (), &still).await;
                // What Guy named first: strictness and looks.
                r.time(cx, "strictness, Loot › Currency", level(3), &still).await;
                r.time(cx, "strictness again", level(5), &still).await;
                r.time(cx, "strictness back", level(1), &still).await;
                r.time(cx, "a price step", ruler(Do::Start(2, 30.)), &still).await;
                let look = Patch { font_size: Some(40.), text: Some(Colour::new([255., 200., 90.], 255.)), ..Patch::default() };
                r.time(cx, "a step's look", ruler(Do::StepLook(2, Some(look))), &still).await;
                r.time(cx, "undo", { let f = f.clone(); move |_, cx| f.update(cx, |f, cx| f.undo(cx)) }, &still).await;
                let uniques = Loot::Priced(Kind::Uniques);
                let pages = [("Uniques", Tab::Loot, uniques), ("Cards", Tab::Loot, Loot::Priced(Kind::Cards)), ("Gems", Tab::Loot, Loot::Priced(Kind::Gems)), ("Always on", Tab::Loot, Loot::AlwaysOn), ("Levelling", Tab::Loot, Loot::Levelling), ("Gear", Tab::Gear, cur), ("Style", Tab::Style, cur), ("Price updates", Tab::Prices, cur), ("Preview", Tab::Preview, cur), ("Legend", Tab::Legend, cur), ("History", Tab::History, cur), ("Currency", Tab::Loot, cur)];
                for round in ["first", "again"] {
                    for (name, tab, page) in pages {
                        if poe2 && matches!(page, Loot::Priced(Kind::Cards | Kind::Gems)) { continue }
                        r.time(cx, &format!("{name}, {round}"), go(tab, page), &still).await;
                    }
                    r.time(cx, &format!("Base ranks, {round}"), gear(Gear::Ranks), &still).await;
                }
                r.time(cx, "a base's rank", { let f = f.clone(); move |_, cx| f.update(cx, |f, cx| f.edit(cx, |c| { c.presets.weights.on = true; c.presets.weights.ranks.push(("Iron Ring".into(), Wk::R2)) })) }, &still).await;
                r.time(cx, "strictness, Base ranks", level(4), &still).await;
                r.time(cx, "Rares, again", gear(Gear::Rares), &still).await;
                r.time(cx, "strictness, Rares", level(2), &still).await;
                r.time(cx, "Uniques", go(Tab::Loot, uniques), &still).await;
                r.time(cx, "strictness, Uniques", level(3), &still).await;
                r.time(cx, "Preview", go(Tab::Preview, cur), &still).await;
                r.time(cx, "strictness, Preview", level(1), &still).await;
                r.time(cx, "Currency", go(Tab::Loot, cur), &still).await;
                for t in ["h", "he", "hea", "head", ""] {
                    let e = e.clone();
                    r.time(cx, &format!("search \"{t}\""), move |w, cx| { let find = e.read(cx).search_box().clone(); let h = find.focus_handle(cx); w.focus(&h, cx); find.update(cx, |f, cx| { f.set(t, cx); cx.emit(woke_ui::text_input::FieldEvent::Changed) }) }, &still).await;
                }
                for (name, what) in [("Uniques", Some(uniques)), ("Base ranks", None)] {
                    match what { Some(p) => r.time(cx, name, go(Tab::Loot, p), &still).await, None => r.time(cx, name, gear(Gear::Ranks), &still).await }
                    let (mut times, start) = (vec![], Instant::now());
                    for _ in 0..90 {
                        let t = Instant::now();
                        let done = Rc::new(Cell::new(false));
                        let d = done.clone();
                        win.update(cx, |_, w, cx| {
                            w.dispatch_event(ScrollEvent { position: point(px(600.), px(450.)), delta: ScrollDelta::Pixels(point(px(0.), px(-100.))), ..Default::default() }.to_platform_input(), cx);
                            w.on_next_frame(move |_, _| d.set(true));
                        }).unwrap();
                        while !done.get() { cx.background_executor().timer(Duration::from_micros(300)).await }
                        times.push(ms(t.elapsed()));
                    }
                    times.sort_by(f64::total_cmp);
                    println!("{tag:<5} scroll {name:<27} 90 steps in {:.0} ms, middle {:.1}, slow end {:.1}, worst {:.1}", ms(start.elapsed()), times[45], times[85], times[89]);
                }
                r.time(cx, "save", { let f = f.clone(); move |_, cx| f.update(cx, |f, cx| f.save(cx)) }, &still).await;
                for x in std::fs::read_dir(&dir).into_iter().flatten().flatten().filter(|x| x.path().extension().is_some_and(|e| e == "filter")) { println!("{tag:<5} file {} bytes", x.metadata().unwrap().len()) }
                if let Some(e) = cx.update(|cx| f.read(cx).error.clone()) { println!("{tag}: {e}") }
                let rest = cx.background_executor().clone();
                let settle = || rest.timer(Duration::from_millis(400));
                let open = held();
                r.time(cx, "close, all pages seen", |_, cx| stage.update(cx, |s, cx| { s.0 = None; cx.notify() }), &still).await;
                settle().await;
                let shut = held();
                *slot.borrow_mut() = None;
                drop(e);
                cx.update(|_| ());
                settle().await;
                println!("{tag:<5} holds {open:.1} MB open, {shut:.1} closed, {:.1} with the window's pages gone", held());
                *filter.borrow_mut() = None;
                drop(f);
                cx.update(|_| ());
                settle().await;
                println!("{tag:<5} holds {:.1} MB with the filter gone", held());
            }
            let _ = std::fs::remove_dir_all(&kept);
            cx.update(|cx| cx.quit());
        }).detach();
    });
}
