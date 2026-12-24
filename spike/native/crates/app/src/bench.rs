//! Times item text to drawn window for every item in a folder, off screen.
use crate::overlay::Books;
use gpui::*;
use std::time::{Duration, Instant};
use woke_core::Game;
use woke_panel::Panel;

struct Holder(Option<Entity<Panel>>);
impl Render for Holder {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().children(self.0.clone())
    }
}

pub fn run(args: &[String]) {
    let game = if args[0] == "poe2" { Game::Poe2 } else { Game::Poe1 };
    let mut files: Vec<_> = std::fs::read_dir(&args[1]).expect("items folder").flatten().map(|f| f.path()).filter(|p| p.extension().is_some_and(|e| e == "txt")).collect();
    files.sort();
    let shots = args.get(2).cloned();
    gpui_platform::application().run(move |cx| {
        crate::overlay::start(true, cx);
        woke_panel::item_tip::set_data_root(crate::paths::data());
        let t = Instant::now();
        let books = Books::read(game).expect("data");
        println!("data {:.1} ms", ms(t.elapsed()));
        let full = size(px(woke_panel::WIDTH), px(900.));
        let opening = cx.open_window(WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds(point(px(0.), px(0.)), full))),
            titlebar: None, focus: false, show: false, kind: WindowKind::PopUp, ..Default::default()
        }, |_, cx| cx.new(|_| Holder(None)));
        cx.spawn(async move |cx| {
            let win: AnyWindowHandle = opening.await.unwrap().into();
            win.update(cx, |_, w, _| w.resize(full)).unwrap();
            cx.background_executor().timer(Duration::from_millis(100)).await;
            let mut all = vec![];
            for file in files {
                let text = std::fs::read_to_string(&file).unwrap().replace("\r\n", "\n");
                let name = file.file_stem().unwrap().to_string_lossy().into_owned();
                let t = Instant::now();
                let check = match books.check(&text, "Standard") { Ok(c) => c, Err(e) => { println!("{name}: {e}"); continue } };
                let read = ms(t.elapsed());
                let shots = shots.clone();
                win.update(cx, |view, w, cx| {
                    let panel = cx.new(|cx| Panel::new(books.kit.clone(), check, "Standard".into(), cx));
                    view.downcast::<Holder>().unwrap().update(cx, |h, cx| { h.0 = Some(panel); cx.notify() });
                    w.draw(cx).clear(cx);
                    let drawn = ms(t.elapsed());
                    println!("{name}: read {read:.1} ms, drawn {drawn:.1} ms");
                    all.push(drawn);
                    #[cfg(feature = "shots")]
                    if let Some(dir) = shots { w.render_to_image().unwrap().save(format!("{dir}/{name}.png")).unwrap() }
                    let _ = shots;
                }).unwrap();
            }
            all.sort_by(f64::total_cmp);
            if !all.is_empty() { println!("{} checks: middle {:.1} ms, slowest {:.1} ms", all.len(), all[all.len() / 2], all[all.len() - 1]) }
            cx.update(|cx| cx.quit());
        }).detach();
    });
}

fn ms(d: Duration) -> f64 { d.as_secs_f64() * 1000. }
