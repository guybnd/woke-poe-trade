//! Draws tooltips of listed items side by side, off screen:
//! `tip <poe1|poe2> <items.json> <out.png> [width] [height] [scale]`.
use gpui::*;
use serde_json::Value;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};
use woke_core::{Game, GameData};
use woke_panel::item_tip::{has_item_tip, item_tip, set_data_root};

struct Sheet(Vec<AnyView>);
impl Render for Sheet {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        // Each tooltip brings its own gap round it.
        div().size_full().bg(rgb(0x14181c)).flex().flex_wrap().items_start().content_start().p(px(1.)).children(self.0.clone())
    }
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let at = |i: usize, or: f32| a.get(i).map_or(or, |v| v.parse().unwrap());
    let (game, out) = (if a[1] == "poe2" { Game::Poe2 } else { Game::Poe1 }, a[3].clone());
    let full = size(px(at(4, 1640.)), px(at(5, 2000.)));
    let public = PathBuf::from(std::env::var_os("WOKE_NATIVE_DATA").expect("WOKE_NATIVE_DATA"));
    let assets = PathBuf::from(std::env::var_os("WOKE_NATIVE_ASSETS").expect("WOKE_NATIVE_ASSETS"));
    let items: Vec<Value> = serde_json::from_str(&std::fs::read_to_string(&a[2]).unwrap()).unwrap();
    let data = Arc::new(GameData::load(&public, game).unwrap());
    set_data_root(public);
    let scale = at(6, 1.);
    gpui_platform::application().run(move |cx| {
        woke_ui::init(&assets, cx);
        let opening = cx.open_window(WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds(point(px(0.), px(0.)), full))),
            titlebar: None, focus: false, show: false, kind: WindowKind::PopUp, ..Default::default()
        }, |_, cx| cx.new(|_| Sheet(vec![])));
        cx.spawn(async move |cx| {
            let win: AnyWindowHandle = opening.await.unwrap().into();
            win.update(cx, |_, w, _| w.resize(full)).unwrap();
            cx.background_executor().timer(Duration::from_millis(100)).await;
            win.update(cx, |view, w, cx| {
                w.set_scale_factor(scale);
                let mut tips = vec![];
                for item in items {
                    let name = format!("{} {}", item["name"].as_str().unwrap_or(""), item["typeLine"].as_str().unwrap_or(""));
                    if !has_item_tip(&data, &item) { println!("{name}: none"); continue }
                    let t = Instant::now();
                    tips.push(item_tip(data.clone(), Arc::new(item))(w, cx));
                    println!("{name}: {:.1} ms", t.elapsed().as_secs_f64() * 1000.);
                }
                view.downcast::<Sheet>().unwrap().update(cx, |s, cx| { s.0 = tips; cx.notify() });
            }).unwrap();
            for pass in 0..3 {
                let t = Instant::now();
                win.update(cx, |_, w, cx| { w.refresh(); w.draw(cx).clear(cx) }).unwrap();
                println!("draw {pass}: {:.1} ms", t.elapsed().as_secs_f64() * 1000.);
            }
            let img = win.update(cx, |_, w, _| w.render_to_image()).unwrap().unwrap();
            img.save(&out).unwrap();
            println!("saved {out} {}x{}", img.width(), img.height());
            cx.update(|cx| cx.quit());
        }).detach();
    });
}
