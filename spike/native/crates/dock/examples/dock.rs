//! Draws the dock off screen: `dock <out folder> [part of a picture's name]`.
use gpui::*;
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Duration;
use woke_dock::{Dock, Popup};
use woke_settings::{Book, Game, Settings};

struct Stage(Option<Entity<Dock>>);
impl Render for Stage {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement { div().size_full().bg(woke_ui::look::Look::behind(0x30363c)).children(self.0.clone()) }
}
type Setup = fn(&mut Settings);
struct Shot { name: &'static str, game: Game, setup: Setup, open: Option<fn(&Settings) -> Popup>, update: Option<woke_dock::Update> }

fn placed(s: &mut Settings) {
    for k in ["woke-market-tracker", "woke-boss-runs", "woke-map-mods", "woke-loot-filter", "woke-trade"] { if s.book().tool(k).is_some() { let id = s.place(k); if !s.pinned().contains(&id) && k != "woke-trade" { s.toggle_pin(id) } } }
    let id = s.widget("woke-loot-filter")["wmId"].as_i64().unwrap();
    s.set_open(id, true);
    if let Some(id) = s.widget("woke-trade")["wmId"].as_i64() { s.set_open(id, true) }
}
fn flat(s: &mut Settings) { placed(s); s.set_dock_flat(true); s.set_dock_size("m") }
fn right(s: &mut Settings) { placed(s); s.set_dock_place(96.5, 20.) }
fn menu(s: &Settings) -> Popup { Popup::Menu(s.widget("woke-map-mods")["wmId"].as_i64().unwrap()) }

/// Windows: a hidden window, as the app draws it.
#[cfg(not(target_os = "linux"))]
fn run(go: impl FnOnce(&mut App) + 'static) { gpui_platform::application().run(go) }
/// Linux: no display needed. Drawn by Vulkan (Mesa's software one will do).
#[cfg(target_os = "linux")]
fn run(go: impl FnOnce(&mut App) + 'static) {
    let text = std::sync::Arc::new(gpui_renderer_wgpu::CosmicTextSystem::new("IBM Plex Sans"));
    let mut cx = HeadlessAppContext::with_platform(text, std::sync::Arc::new(()), gpui_platform::current_headless_renderer);
    cx.allow_parking();
    cx.update(go);
    loop {
        cx.run_until_parked();
        // Threads that ask for prices and pictures don't follow this clock.
        std::thread::sleep(Duration::from_millis(10));
        cx.advance_clock(Duration::from_millis(10));
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let (out, only) = (PathBuf::from(&args[1]), args.get(2).cloned().unwrap_or_default());
    std::fs::create_dir_all(&out).unwrap();
    let assets = PathBuf::from(std::env::var_os("WOKE_NATIVE_ASSETS").expect("WOKE_NATIVE_ASSETS"));
    let icons = PathBuf::from(std::env::var_os("WOKE_NATIVE_DATA").expect("WOKE_NATIVE_DATA")).join("../../testing/fixtures/icons");
    woke_ui::art::set_fetch(move |url| std::fs::read(icons.join(url.split_once("poecdn.com/")?.1)).ok());
    let mut shots = vec![];
    for (game, n) in [(Game::Poe1, 0), (Game::Poe2, 1)] {
        let mut add = |names: [&'static str; 2], setup: Setup, open| shots.push(Shot { name: names[n], game, setup, open, update: None });
        add(["rail-poe1", "rail-poe2"], placed, None);
        add(["flat-poe1", "flat-poe2"], flat, None);
        add(["launcher-poe1", "launcher-poe2"], placed, Some(|_| Popup::Launcher));
        add(["launcher-right-poe1", "launcher-right-poe2"], right, Some(|_| Popup::Launcher));
        add(["layout-poe1", "layout-poe2"], placed, Some(|_| Popup::Layout));
        add(["menu-poe1", "menu-poe2"], placed, Some(menu));
        let v = || "2.0.3".to_string();
        for (names, setup, update) in [
            (["update-start-poe1", "update-start-poe2"], placed as Setup, woke_dock::Update::Fetching { version: v(), part: None }),
            (["update-half-poe1", "update-half-poe2"], placed as Setup, woke_dock::Update::Fetching { version: v(), part: Some(0.55) }),
            (["update-ready-poe1", "update-ready-poe2"], placed as Setup, woke_dock::Update::Ready { version: v() }),
            (["update-flat-poe1", "update-flat-poe2"], flat as Setup, woke_dock::Update::Fetching { version: v(), part: Some(0.55) }),
        ] { shots.push(Shot { name: names[n], game, setup, open: None, update: Some(update) }) }
    }
    run(move |cx| {
        woke_ui::init(assets.as_ref(), cx);
        woke_ui::look::set(woke_ui::look::Look::from_env(), cx);
        let full = size(px(1600.), px(900.));
        let opening = cx.open_window(WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds(point(px(0.), px(0.)), full))),
            titlebar: None, focus: false, show: false, kind: WindowKind::PopUp, ..Default::default()
        }, |_, cx| cx.new(|_| Stage(None)));
        cx.spawn(async move |cx| {
            let win: AnyWindowHandle = opening.await.unwrap().into();
            for shot in shots.iter().filter(|s| s.name.contains(&only)) {
                win.update(cx, |view, w, cx| {
                    w.resize(full);
                    let mut s = Settings::new(shot.game, Book::of(shot.game).default.clone());
                    s.migrate_dock();
                    (shot.setup)(&mut s);
                    let popup = shot.open.map(|f| f(&s));
                    let dock = cx.new(|cx| Dock::new(Rc::new(RefCell::new(s)), w, cx));
                    dock.update(cx, |d, cx| d.set_update(shot.update.clone(), cx));
                    if let Some(p) = popup { dock.update(cx, |d, cx| d.show(p, point(px(90.), px(330.)), w, cx)) }
                    view.downcast::<Stage>().unwrap().update(cx, |st, cx| { st.0 = Some(dock); cx.notify() });
                }).unwrap();
                for wait in [300, 60, 60] {
                    cx.background_executor().timer(Duration::from_millis(wait)).await;
                    win.update(cx, |_, w, cx| { w.refresh(); w.draw(cx).clear(cx) }).unwrap();
                }
                let img = win.update(cx, |_, w, _| w.render_to_image()).unwrap().unwrap();
                img.save(out.join(format!("{}.png", shot.name))).unwrap();
                println!("{} {}x{}", shot.name, img.width(), img.height());
            }
            cx.update(|cx| cx.quit());
        }).detach();
    });
}
