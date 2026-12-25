//! Draws tooltips of listed items side by side, off screen:
//! `tip <poe1|poe2> <items.json> <out.png> [width] [height] [scale]`.
use gpui::*;
use serde_json::Value;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};
use woke_core::{Game, GameData};
use woke_panel::item_tip::{has_item_tip, item_tip, passive_tip, set_data_root};

struct Sheet { tips: Vec<AnyView>, wide: f32, up: f32 }
impl Render for Sheet {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        // Each tooltip brings its own 15px round it: 16px between them in all.
        div().size_full().overflow_hidden().bg(rgb(0x14181c)).child(div().absolute().left_0().top(px(-self.up)).w(px(self.wide)).flex().flex_wrap().items_start().content_start().pt(px(1.)).pl(px(1.)).pr(px(15.))
            .children(self.tips.iter().map(|t| div().mr(px(-14.)).mb(px(-14.)).child(t.clone()))))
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
        }, move |_, cx| cx.new(|_| Sheet { tips: vec![], wide: full.width.into(), up: 0. }));
        cx.spawn(async move |cx| {
            let win: AnyWindowHandle = opening.await.unwrap().into();
            win.update(cx, |_, w, _| w.resize(full)).unwrap();
            cx.background_executor().timer(Duration::from_millis(100)).await;
            win.update(cx, |view, w, cx| {
                w.set_scale_factor(scale);
                let mut tips = vec![];
                for item in items {
                    let name = format!("{} {}", item["name"].as_str().unwrap_or(""), item["typeLine"].as_str().unwrap_or(""));
                    // { "name", "stats", "frame", "note" }: a passive's.
                    if let Some(frame) = item["frame"].as_str() {
                        use woke_ui::parts::passive::{Frame, Passive};
                        let frame = match frame { "keystone" => Frame::Keystone, "notable" => Frame::Notable, _ => Frame::Small };
                        let stats = item["stats"].as_array().unwrap().iter().map(|s| s.as_str().unwrap().into()).collect();
                        tips.push(passive_tip(game == Game::Poe2, &Passive { name: name.trim().to_owned().into(), stats, frame, note: item["note"].as_str().unwrap_or("").into() }, w, cx));
                        continue
                    }
                    if !has_item_tip(&data, &item) { println!("{name}: none"); continue }
                    let t = Instant::now();
                    tips.push(item_tip(data.clone(), Arc::new(item))(w, cx));
                    println!("{name}: {:.1} ms", t.elapsed().as_secs_f64() * 1000.);
                }
                view.downcast::<Sheet>().unwrap().update(cx, |s, cx| { s.tips = tips; cx.notify() });
            }).unwrap();
            // A window can't be taller than the screen: drawn in strips and put together.
            let strip = 800.;
            let (wide, high) = ((f32::from(full.width) * scale) as u32, (f32::from(full.height) * scale) as u32);
            let mut sheet = image::RgbaImage::new(wide, high);
            let mut up = 0.;
            while up < f32::from(full.height) {
                let t = Instant::now();
                win.update(cx, |view, w, cx| {
                    view.downcast::<Sheet>().unwrap().update(cx, |s, _| s.up = up);
                    w.refresh();
                    w.draw(cx).clear(cx);
                }).unwrap();
                println!("draw at {up}: {:.1} ms", t.elapsed().as_secs_f64() * 1000.);
                let part = win.update(cx, |_, w, _| w.render_to_image()).unwrap().unwrap();
                let part = image::imageops::crop_imm(&part, 0, 0, wide, (strip * scale) as u32).to_image();
                image::imageops::replace(&mut sheet, &part, 0, (up * scale) as i64);
                up += strip;
            }
            sheet.save(&out).unwrap();
            println!("saved {out} {wide}x{high}");
            cx.update(|cx| cx.quit());
        }).detach();
    });
}
