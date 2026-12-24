//! `woke-app look <poe1|poe2> <item.txt> <out.png> [height]`: one real check with its trade search, drawn off screen.
use crate::overlay::{Books, market};
use gpui::*;
use std::time::Duration;
use woke_core::Game;
use woke_panel::Panel;

pub fn run(args: &[String]) {
    let game = if args[0] == "poe2" { Game::Poe2 } else { Game::Poe1 };
    let (file, out) = (args[1].clone(), args[2].clone());
    let height = args.get(3).and_then(|h| h.parse().ok()).unwrap_or(1000.);
    gpui_platform::application().run(move |cx| {
        crate::overlay::start(false, cx);
        woke_panel::item_tip::set_data_root(crate::paths::data());
        let books = Books::read(game).expect("data");
        let market = market(game == Game::Poe2, || ()).expect("trade client");
        crate::web::give_login(&market.client);
        let signed_in = market.client.clone();
        let full = size(px(woke_panel::WIDTH), px(height));
        cx.spawn(async move |cx| {
            println!("signed in: {}", cx.background_spawn(async move { matches!(signed_in.account().wait(), Ok(woke_net::session::Account::In(_))) }).await);
            let client = market.client.clone();
            let leagues = cx.background_spawn(async move { client.leagues().wait() }).await.expect("leagues");
            let ids: Vec<String> = leagues.into_iter().map(|l| l.id).collect();
            let league = woke_net::trade::leagues::fallback(&ids, None).expect("a league");
            println!("league {league} of {ids:?}");
            market.prices.set_league(Some(&league), game == Game::Poe2);
            market.prices.want();
            for _ in 0..100 {
                if !market.prices.is_loading() { break }
                cx.background_executor().timer(Duration::from_millis(100)).await;
            }
            println!("a divine is {:?} chaos", market.prices.book().divine);
            let text = std::fs::read_to_string(&file).unwrap().replace("\r\n", "\n");
            let check = books.check(&text, &league).expect("item");
            let title = league.clone();
            let win = cx.update(|cx| cx.open_window(WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds(point(px(0.), px(0.)), full))),
                titlebar: None, focus: false, show: false, kind: WindowKind::PopUp, ..Default::default()
            }, move |_, cx| cx.new(|cx| { let sources = crate::overlay::sources(&market, || ()); Panel::new(books.kit.clone(), check, title, cx).with_market(market).with_prices(sources, cx) }))).await.unwrap();
            win.update(cx, |p, w, cx| { w.resize(full); p.search(false, false, cx) }).unwrap();
            for _ in 0..200 {
                cx.background_executor().timer(Duration::from_millis(100)).await;
                if win.update(cx, |p, _, cx| p.settled() || p.bulk_settled(cx)).unwrap() { break }
            }
            cx.background_executor().timer(Duration::from_millis(100)).await;
            let any: AnyWindowHandle = win.into();
            any.update(cx, |_, w, cx| {
                w.draw(cx).clear(cx);
                #[cfg(feature = "shots")]
                w.render_to_image().unwrap().save(&out).unwrap();
                let _ = &out;
            }).unwrap();
            cx.update(|cx| cx.quit());
        }).detach();
    });
}
