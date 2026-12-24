//! `woke-app sign-in`: the sign-in window on its own, with no game open.
//! `woke-app signed-in`: whether the kept login still counts. Neither says whose it is.
use crate::web::{Web, WebEvent};
use gpui::AppContext as _;
use std::time::Duration;
use woke_net::session::Account;
use woke_panel::SignIn;

pub fn run(check: bool) {
    gpui_platform::application().run(move |cx| {
        crate::overlay::start(false, cx);
        let web = cx.new(Web::new);
        cx.spawn(async move |cx| {
            let Ok(market) = crate::overlay::market(false, || ()) else { println!("no connection"); return cx.update(|cx| cx.quit()) };
            cx.update(|cx| web.update(cx, |w, _| w.connected(&market.client)));
            if check {
                let client = market.client.clone();
                let account = cx.background_executor().spawn(async move { client.account().wait() }).await;
                println!("{}", match account { Ok(Account::In(_)) => "signed in", Ok(_) => "not signed in", Err(_) => "the site didn't answer" });
                return cx.update(|cx| cx.quit());
            }
            let (tell, over) = futures::channel::oneshot::channel();
            let mut tell = Some(tell);
            let _heard = cx.update(|cx| cx.subscribe(&web, move |_, e: &WebEvent, _| match e {
                WebEvent::SignIn(how) => if let Some(t) = tell.take() { let _ = t.send(*how); },
                WebEvent::Log(l) => println!("{l}"),
            }));
            cx.update(|cx| web.update(cx, |w, cx| w.sign_in(cx)));
            println!("{}", match over.await { Ok(SignIn::Done) => "signed in", Ok(SignIn::Already) => "already signed in", _ => "closed without signing in" });
            // The window's own process ends first.
            cx.background_executor().timer(Duration::from_secs(1)).await;
            drop(market);
            cx.update(|cx| cx.quit());
        }).detach();
    });
}
