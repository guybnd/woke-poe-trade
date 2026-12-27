//! Draws the icons over the game off screen, from what today's page said in
//! each scene (goldens/dock/dock-cards.spec.ts): `play <out folder> [part of a name]`.
//! Where windows can't be read back WOKE_PLAY_SHOT is a program that takes the
//! screen's picture into the file it's given. WOKE_DOCK_GROUND=<rrggbb>: what lies behind.
//! With WOKE_PLAY_TIME=<seconds> it draws no pictures: it leaves each scene alone that
//! long, the page saying the same every second, and counts how often it was drawn;
//! then it times a frame with the icons and one without.
use gpui::*;
use serde_json::Value;
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Duration;
use woke_dock::play::{Id, Play};
use woke_settings::{Game, Settings};
use woke_ui::look::{self, Look};

/// What lies behind, as dock-cards.spec.ts has it.
fn ground() -> u32 { std::env::var("WOKE_DOCK_GROUND").map_or(0x30363c, |g| u32::from_str_radix(&g, 16).expect("six digits")) }
struct Stage(Option<Entity<Play>>);
impl Render for Stage {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement { div().size_full().bg(rgb(ground())).children(self.0.clone().map(|p| look::window(look::now().panel_zoom(1080.), p))) }
}

fn staged(scene: &Value, still: bool, cx: &mut App) -> Entity<Play> {
    let big = |k: &str| scene["look"][k].as_f64().unwrap_or(100.) as f32;
    look::set(Look { ui_size: big("size"), text: big("text"), ..Look::default() }, cx);
    let game = if scene["game"] == "poe2" { Game::Poe2 } else { Game::Poe1 };
    let settings = Rc::new(RefCell::new(Settings::new(game, if scene["config"].is_null() { woke_settings::Book::of(game).default.clone() } else { scene["config"].clone() })));
    cx.new(|cx| {
        let mut p = Play::new(settings, 0., cx);
        if scene["update"].is_object() { p.tell("update", "state", &scene["update"], cx) }
        if still { p.still = scene["now"].as_f64() }
        p.state(true, false, false, cx);
        let lines: Vec<String> = scene["lines"].as_array().unwrap().iter().map(|l| l.as_str().unwrap().to_owned()).collect();
        p.log(&lines, cx);
        p.from_page(scene["said"].clone(), cx);
        p
    })
}
/// On Linux the pictures need no screen; they are twice as big.
#[cfg(target_os = "linux")]
fn unseen(assets: &std::path::Path, scenes: &[(String, Value)], out: &std::path::Path) {
    let text = std::sync::Arc::new(gpui_renderer_wgpu::CosmicTextSystem::new("IBM Plex Sans"));
    let mut cx = HeadlessAppContext::with_platform(text, std::sync::Arc::new(()), gpui_platform::current_headless_renderer);
    cx.allow_parking();
    cx.update(|cx| { woke_ui::init(assets, cx); cx.set_reduce_motion(true) });
    let win = cx.open_window(size(px(1920.), px(1080.)), |_, cx| cx.new(|_| Stage(None))).unwrap();
    for (name, scene) in scenes {
        let play = win.update(&mut cx, |st, _, cx| { let p = staged(scene, true, cx); st.0 = Some(p.clone()); cx.notify(); p }).unwrap();
        let ids: Vec<Id> = cx.update(|cx| play.read(cx).core().groups().iter().map(|g| g.host.id).collect());
        println!("{name}: {ids:?}");
        for open in std::iter::once(None).chain(ids.iter().map(|i| Some(*i))) {
            cx.update(|cx| play.update(cx, |p, cx| p.with(cx, |c| { c.close(); if let Some(id) = open { c.show_card(id) } })));
            for _ in 0..4 { std::thread::sleep(Duration::from_millis(30)); cx.advance_clock(Duration::from_millis(60)); cx.run_until_parked(); cx.update_window(win.into(), |_, w, cx| { w.refresh(); w.draw(cx).clear(cx) }).unwrap() }
            cx.capture_screenshot(win.into()).unwrap().save(out.join(format!("{name}{}.png", open.map_or(String::new(), |i| format!("--{i}"))))).unwrap();
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let (out, only) = (PathBuf::from(&args[1]), args.get(2).cloned().unwrap_or_default());
    std::fs::create_dir_all(&out).unwrap();
    let assets = PathBuf::from(std::env::var_os("WOKE_NATIVE_ASSETS").expect("WOKE_NATIVE_ASSETS"));
    let icons = PathBuf::from(std::env::var_os("WOKE_NATIVE_DATA").expect("WOKE_NATIVE_DATA")).join("../../testing/fixtures/icons");
    woke_ui::art::set_fetch(move |url| std::fs::read(icons.join(url.split_once("poecdn.com/")?.1)).ok());
    let mut scenes: Vec<(String, Value)> = std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../../goldens/dock/out/page")).expect("run dock-cards.spec.ts first")
        .filter_map(|f| { let p = f.ok()?.path(); Some((p.file_stem()?.to_str()?.to_owned(), serde_json::from_slice(&std::fs::read(p).ok()?).ok()?)) }).filter(|(n, _)| n.contains(&only)).collect();
    scenes.sort_by(|a, b| a.0.cmp(&b.0));
    let shot = std::env::var_os("WOKE_PLAY_SHOT");
    let time: Option<u64> = std::env::var("WOKE_PLAY_TIME").ok().and_then(|s| s.parse().ok());
    #[cfg(target_os = "linux")]
    if time.is_none() && shot.is_none() { return unseen(&assets, &scenes, &out) }
    gpui_platform::application().run(move |cx| {
        woke_ui::init(assets.as_ref(), cx);
        let full = size(px(1920.), px(1080.));
        let opening = cx.open_window(WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds(point(px(0.), px(0.)), full))),
            titlebar: None, focus: false, show: time.is_some() || shot.is_some(), kind: WindowKind::PopUp, ..Default::default()
        }, |_, cx| cx.new(|_| Stage(None)));
        cx.spawn(async move |cx| {
            let win: AnyWindowHandle = opening.await.unwrap().into();
            for (name, scene) in &scenes {
                let play = win.update(cx, |view, w, cx| {
                    w.resize(full);
                    let play = staged(scene, time.is_none(), cx);
                    view.downcast::<Stage>().unwrap().update(cx, |st, cx| { st.0 = Some(play.clone()); cx.notify() });
                    play
                }).unwrap();
                if let Some(secs) = time {
                    cx.background_executor().timer(Duration::from_secs(2)).await;
                    let before = play.read_with(cx, |p, _| p.drawn.get());
                    for _ in 0..secs {
                        cx.background_executor().timer(Duration::from_secs(1)).await;
                        play.update(cx, |p, cx| p.from_page(scene["said"].clone(), cx));
                    }
                    let idle = play.read_with(cx, |p, _| p.drawn.get()) - before;
                    let mut frame = |with: bool| {
                        win.update(cx, |view, _, cx| view.downcast::<Stage>().unwrap().update(cx, |st, _| st.0 = with.then(|| play.clone()))).unwrap();
                        let mut ms: Vec<f64> = (0..60).map(|_| win.update(cx, |_, w, cx| { w.refresh(); let t = std::time::Instant::now(); w.draw(cx).clear(cx); t.elapsed().as_secs_f64() * 1000. }).unwrap()).collect();
                        ms.sort_by(f64::total_cmp);
                        ms[30]
                    };
                    let (with, without) = (frame(true), frame(false));
                    println!("{name}: drawn {idle} times in {secs} s; a frame {with:.2} ms with the icons, {without:.2} ms without");
                    continue;
                }
                let ids: Vec<Id> = win.update(cx, |_, _, cx| play.read(cx).core().groups().iter().map(|g| g.host.id).collect()).unwrap();
                println!("{name}: {ids:?}");
                for open in std::iter::once(None).chain(ids.iter().map(|i| Some(*i))) {
                    win.update(cx, |_, _, cx| play.update(cx, |p, cx| p.with(cx, |c| { c.close(); if let Some(id) = open { c.show_card(id) } }))).unwrap();
                    for wait in [150, 60, 60] {
                        cx.background_executor().timer(Duration::from_millis(wait)).await;
                        win.update(cx, |_, w, cx| { w.refresh(); w.draw(cx).clear(cx) }).unwrap();
                    }
                    let file = out.join(format!("{name}{}.png", open.map_or(String::new(), |i| format!("--{i}"))));
                    if let Some(shot) = &shot {
                        cx.background_executor().timer(Duration::from_millis(400)).await;
                        assert!(std::process::Command::new(shot).arg(file).status().unwrap().success());
                        continue;
                    }
                    win.update(cx, |_, w, _| w.render_to_image()).unwrap().unwrap().save(file).unwrap();
                }
            }
            cx.update(|cx| cx.quit());
        }).detach();
    });
}
