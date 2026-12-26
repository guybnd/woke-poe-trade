// Throwaway: Settings > About off screen on Windows. Not committed.
mod fake;
use fake::Fake;
use gpui::{prelude::*, *};
use serde_json::{Value, json};
use std::time::Duration;
use woke_feature::*;
use woke_settings::Game;
use woke_settings_window::{feature::{KIND, Options}, ui::SettingsWindow};
use woke_window::Windows;
struct Stage { all: Entity<Windows>, _f: Features }
impl Render for Stage { fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement { let f = self.all.read(cx).frame(9001).cloned(); div().size_full().bg(rgb(0x0b0b0b)).children(f) } }
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (out, poe2) = (a[1].clone(), a[2] == "poe2");
    gpui_platform::application().run(move |cx| {
        woke_ui::init(std::path::Path::new("out/assets"), cx);
        woke_ui::look::set(woke_ui::look::Look::from_env(), cx); cx.set_reduce_motion(true);
        let full = size(px(1280.), px(1000.));
        let opts = WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds(point(px(0.), px(0.)), full))), titlebar: None, focus: false, show: false, kind: WindowKind::PopUp, ..Default::default() };
        let opening = cx.open_window(opts, move |w, cx| {
            let app = Fake::new(poe2);
            let f = Features::new(app.clone(), Played::new(if poe2 { Game::Poe2 } else { Game::Poe1 }, "Mirage"));
            let h = f.add(Options::new); f.settings(&|_| true);
            let mut e = <SettingsWindow as woke_window::Body>::first(poe2);
            for (k, v) in json!({ "wmId": 9001, "wmType": KIND, "wmWants": "show" }).as_object().unwrap() { e[k] = v.clone() }
            let all = cx.new(|_| { let mut x = Windows::new(poe2); x.add(move |at, w, cx| SettingsWindow::new(at, h.clone(), w, cx)); x });
            let to: Value = json!({ "page": "about" });
            assert!(all.update(cx, |x, cx| { x.see(true, cx); x.open(&e, Some(&to), w, cx) }));
            cx.new(|_| Stage { all, _f: f })
        });
        cx.spawn(async move |cx| {
            let any: AnyWindowHandle = opening.await.unwrap().into();
            any.update(cx, |_, w, _| w.resize(full)).unwrap();
            for _ in 0..5 { any.update(cx, |_, w, cx| { w.refresh(); w.draw(cx).clear(cx) }).unwrap(); cx.background_executor().timer(Duration::from_millis(400)).await; }
            any.update(cx, |_, w, cx| { w.refresh(); w.draw(cx).clear(cx); w.render_to_image().unwrap().save(&out).unwrap() }).unwrap();
            cx.update(|cx| cx.quit());
        }).detach();
    });
}
