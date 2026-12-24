//! Draws the icons over the game off screen, from what today's page said in
//! each scene (goldens/dock/dock-cards.spec.ts): `play <out folder> [part of a name]`.
use gpui::*;
use serde_json::Value;
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Duration;
use woke_dock::play::{Id, Play};
use woke_settings::{Game, Settings};

struct Stage(Option<Entity<Play>>);
impl Render for Stage {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement { div().size_full().bg(rgb(0x30363c)).children(self.0.clone()) }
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
    gpui_platform::application().run(move |cx| {
        woke_ui::init(assets.as_ref(), cx);
        let full = size(px(1600.), px(900.));
        let opening = cx.open_window(WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds(point(px(0.), px(0.)), full))),
            titlebar: None, focus: false, show: false, kind: WindowKind::PopUp, ..Default::default()
        }, |_, cx| cx.new(|_| Stage(None)));
        cx.spawn(async move |cx| {
            let win: AnyWindowHandle = opening.await.unwrap().into();
            for (name, scene) in &scenes {
                let play = win.update(cx, |view, w, cx| {
                    w.resize(full);
                    let game = if scene["game"] == "poe2" { Game::Poe2 } else { Game::Poe1 };
                    let settings = Rc::new(RefCell::new(Settings::new(game, scene["config"].clone())));
                    let play = cx.new(|cx| {
                        let mut p = Play::new(settings, 0., cx);
                        p.still = scene["now"].as_f64();
                        p.state(true, false, false, cx);
                        let lines: Vec<String> = scene["lines"].as_array().unwrap().iter().map(|l| l.as_str().unwrap().to_owned()).collect();
                        p.log(&lines, cx);
                        p.from_page(scene["said"].clone(), cx);
                        p
                    });
                    view.downcast::<Stage>().unwrap().update(cx, |st, cx| { st.0 = Some(play.clone()); cx.notify() });
                    play
                }).unwrap();
                let ids: Vec<Id> = win.update(cx, |_, _, cx| play.read(cx).core().groups().iter().map(|g| g.host.id).collect()).unwrap();
                println!("{name}: {ids:?}");
                for open in std::iter::once(None).chain(ids.iter().map(|i| Some(*i))) {
                    win.update(cx, |_, _, cx| play.update(cx, |p, cx| p.with(cx, |c| { c.close(); if let Some(id) = open { c.show_card(id) } }))).unwrap();
                    for wait in [150, 60, 60] {
                        cx.background_executor().timer(Duration::from_millis(wait)).await;
                        win.update(cx, |_, w, cx| { w.refresh(); w.draw(cx).clear(cx) }).unwrap();
                    }
                    let img = win.update(cx, |_, w, _| w.render_to_image()).unwrap().unwrap();
                    img.save(out.join(format!("{name}{}.png", open.map_or(String::new(), |i| format!("--{i}"))))).unwrap();
                }
            }
            cx.update(|cx| cx.quit());
        }).detach();
    });
}
