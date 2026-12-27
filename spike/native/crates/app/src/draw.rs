//! `woke-app draw <poe1|poe2> <item.txt> <out.png> <height> [step ...]`: one check drawn off
//! screen after the steps (see `Panel::show`). Asks only for item pictures. `name:Map` instead of a
//! file: the item as Ctrl search makes it.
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

pub fn run(args: &[String]) {
    let game = args[0].clone();
    let (file, out, steps) = (args[1].clone(), args[2].clone(), args[4..].to_vec());
    let full = size(px(woke_panel::WIDTH), px(args[3].parse().unwrap_or(1000.)));
    gpui_platform::application().run(move |cx| {
        let books = begin(&game, cx);
        books.read_tiers().expect("tiers");
        let check = match file.strip_prefix("name:") {
            Some(name) => books.check_asked("VIRTUAL_ITEM", &serde_json::json!({ "info": { "refName": name, "namespace": "ITEM" } }), "Standard"),
            None => books.check(&item(&file), "Standard"),
        }.expect("item");
        let opening = cx.open_window(hidden(full), move |_, cx| cx.new(|cx| Panel::new(books.kit.clone(), check, "Standard".into(), cx)));
        cx.spawn(async move |cx| {
            let win = opening.await.unwrap();
            win.update(cx, |p, w, cx| { w.resize(full); for s in &steps { p.show(s, w, cx) } }).unwrap();
            let any: AnyWindowHandle = win.into();
            // The first drawing asks for the pictures.
            any.update(cx, |_, w, cx| w.draw(cx).clear(cx)).unwrap();
            cx.background_executor().timer(Duration::from_millis(1500)).await;
            // A list that filled meanwhile is painted past its foot for a moment, and only a window
            // that shows cuts that off. The picture is of the drawing after it.
            any.update(cx, |_, w, cx| w.draw(cx).clear(cx)).unwrap();
            cx.background_executor().timer(Duration::from_millis(400)).await;
            save(any, &out, cx);
            cx.update(|cx| cx.quit());
        }).detach();
    });
}
