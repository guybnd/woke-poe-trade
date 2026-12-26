//! `woke-app draw <poe1|poe2> <item.txt> <out.png> <height> [step ...]`: one check drawn off
//! screen after the steps (see `Panel::show`). Asks only for item pictures.
use crate::overlay::Books;
use gpui::*;
use std::time::Duration;
use woke_core::Game;
use woke_panel::Panel;

/// What a check drawn off screen needs of the app: its look, and one game's data.
pub(crate) fn begin(game: &str, cx: &mut App) -> Books {
    crate::overlay::start(false, cx);
    woke_panel::item_tip::set_data_root(crate::paths::data());
    Books::read(if game == "poe2" { Game::Poe2 } else { Game::Poe1 }).expect("data")
}
/// A window nobody sees.
pub(crate) fn hidden(full: Size<Pixels>) -> WindowOptions {
    WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds(point(px(0.), px(0.)), full))), titlebar: None, focus: false, show: false, kind: WindowKind::PopUp, ..Default::default() }
}
pub(crate) fn item(file: &str) -> String { std::fs::read_to_string(file).expect("item file").replace("\r\n", "\n") }
/// Draws it once more, and saves that in a build with pictures.
pub(crate) fn save(win: AnyWindowHandle, out: &str, cx: &mut AsyncApp) {
    win.update(cx, |_, w, cx| {
        w.draw(cx).clear(cx);
        #[cfg(feature = "shots")]
        w.render_to_image().unwrap().save(out).unwrap();
        let _ = out;
    }).unwrap();
}

struct Site;
impl woke_net::http::Transport for Site {
    fn send(&self, req: &woke_net::http::Request) -> Result<woke_net::http::Response, String> {
        let give = |v: serde_json::Value| Ok(woke_net::http::Response { status: 200, body: v.to_string().into_bytes(), ..Default::default() });
        if req.path.contains("/search/") { return give(serde_json::json!({ "id": "Q", "total": 20, "result": (0..20).map(|i| i.to_string()).collect::<Vec<_>>() })) }
        let Some(ids) = req.path.split("/fetch/").nth(1) else { return Ok(woke_net::http::Response { status: 404, ..Default::default() }) };
        let who = ["Ana", "Ben", "Ana", "Ana", "Cleo", "Dov", "Ben", "Eli", "Fay", "Ana", "Gus", "Hal", "Ivy", "Ana", "Jo", "Kai", "Lea", "Mo", "Ben", "Nia"];
        let asks = [5, 5, 6, 6, 6, 7, 7, 7, 8, 8, 8, 9, 9, 10, 10, 10, 11, 12, 12, 13];
        give(serde_json::json!({ "result": ids.split('?').next().unwrap().split(',').map(|id| {
            let n = id.parse::<usize>().unwrap();
            serde_json::json!({ "id": id, "item": { "ilvl": 80 + n % 5, "identified": true, "corrupted": n % 4 == 0 }, "listing": { "indexed": "2026-12-26T01:00:00Z", "price": { "type": "~price", "amount": asks[n], "currency": "chaos" },
                "account": { "name": format!("{}#1234", who[n]), "lastCharacterName": who[n], "online": {} }, "whisper": "@x hi", "hideout_token": format!("t{n}"), "fee": 1 } })
        }).collect::<Vec<_>>() }))
    }
}
struct Now(std::time::Instant);
impl woke_net::client::Clock for Now {
    fn now(&self) -> f64 { self.0.elapsed().as_secs_f64() * 1000. }
    fn wall(&self) -> f64 { 1_798_300_000_000. + self.now() }
    fn sleep(&self, ms: f64) { std::thread::sleep(Duration::from_secs_f64(ms / 1000.)) }
}
fn made_up(poe2: bool) -> woke_panel::Market {
    let client = woke_net::Client::with(woke_net::client::ClientOptions { poe2, ..Default::default() }, Box::new(Site), Box::new(Now(std::time::Instant::now())));
    let kept = std::env::temp_dir().join(format!("woke-draw-{}", std::process::id()));
    let prices = woke_net::prices::store::Prices::new(&client, kept, crate::paths::data().join("data"), || {});
    woke_panel::Market { client, prices: std::sync::Arc::new(prices) }
}

pub fn run(args: &[String]) {
    let game = args[0].clone();
    let (file, out, steps) = (args[1].clone(), args[2].clone(), args[4..].to_vec());
    let full = size(px(woke_panel::WIDTH), px(args[3].parse().unwrap_or(1000.)));
    gpui_platform::application().run(move |cx| {
        let books = begin(&game, cx);
        books.read_tiers().expect("tiers");
        let check = books.check(&item(&file), "Standard").expect("item");
        let poe2 = game == "poe2";
        let (steps, later): (Vec<_>, Vec<_>) = steps.into_iter().partition(|s| !s.starts_with("seller-opens") && !s.starts_with("bulk-on"));
        let opening = cx.open_window(hidden(full), move |_, cx| cx.new(|cx| Panel::new(books.kit.clone(), check, "Standard".into(), cx).with_market(made_up(poe2))));
        cx.spawn(async move |cx| {
            let win = opening.await.unwrap();
            win.update(cx, |p, w, cx| { w.resize(full); for s in &steps { p.show(s, w, cx) } }).unwrap();
            let any: AnyWindowHandle = win.into();
            // The first drawing asks for the pictures.
            any.update(cx, |_, w, cx| w.draw(cx).clear(cx)).unwrap();
            cx.background_executor().timer(Duration::from_millis(1500)).await;
            cx.background_executor().timer(Duration::from_millis(6000)).await;
            win.update(cx, |p, w, cx| for s in &later { p.show(s, w, cx) }).unwrap();
            // A list that filled meanwhile is painted past its foot for a moment, and only a window
            // that shows cuts that off. The picture is of the drawing after it.
            any.update(cx, |_, w, cx| w.draw(cx).clear(cx)).unwrap();
            cx.background_executor().timer(Duration::from_millis(400)).await;
            save(any, &out, cx);
            cx.update(|cx| cx.quit());
        }).detach();
    });
}
