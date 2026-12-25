//! The real sign-in window and Windows' encryption on a made-up site on this
//! PC. No call leaves it, nobody signs in, and it keeps to folders of its own.
//! `cargo run -p woke-signin --example window`. Ends with "all good", or with a
//! list of what isn't. Names after it run only those parts.
#[cfg(windows)]
mod parts;
#[cfg(windows)]
#[path = "../tests/site/mod.rs"]
mod site;

#[cfg(not(windows))]
fn main() { println!("Only on Windows.") }

#[cfg(windows)]
fn main() {
    use parts::{Part, SLOW, check, comes, wait};
    use std::path::Path;
    use std::time::Instant;
    use woke_signin::{CIPHER, Disk, Ended, Page, Parts, Signin, Status, Times};
    use woke_web::{Browser, Event, Options, Place};

    fn start(kept: &Path, site: &site::Site) -> Signin {
        let disk = Disk::new(kept.into(), CIPHER);
        let open = Page { site: format!("http://127.0.0.1:{}", site.1), data: disk.browser() }.opener();
        Signin::new(Parts { disk, open: Some(open), main: site.wire(), probe: site.wire(), times: Times::default(), hear: Box::new(|e| println!("  {e:?}")) })
    }
    fn made_up() -> site::Site {
        let site = site::Site::new();
        // The made-up sign-in page goes on by itself and gives this cookie.
        site.session("made-up-login", Some("Made#0001"));
        site
    }
    let me = || Ended::Done("Made#0001".into());

    let signs_in = move |kept: &Path| {
        let site = made_up();
        let login = start(kept, &site);
        assert_eq!(login.status(), Status::Out);
        assert_eq!(login.sign_in(), me());
        check("signed in through the window, which closed by itself", true);
        let file = std::fs::read(kept.join("login.bin")).expect("a kept login");
        check("the login is kept encrypted", !file.windows(7).any(|w| w == b"made-up"));
        drop(login);
        let login = start(kept, &site);
        check("a second start has it", login.status() == Status::Kept);
        check("and knows whose it is, with no window", login.sign_in() == Ended::Already("Made#0001".into()));
    };
    let signs_out = move |kept: &Path| {
        let site = made_up();
        let login = start(kept, &site);
        assert_eq!(login.sign_in(), me());
        // As the trade site beside a price check: open while you sign out.
        let trade = Browser::open(Options {
            title: "Trade".into(), url: format!("http://127.0.0.1:{}/trade/search/L/abc", site.1), place: Place::Middle { w: 500, h: 400 }, data: kept.join("web"), new_windows_here: false, login: None, own: None,
        }, |_| ()).expect("a window");
        wait("the trade site, signed in", || site.asked("/trade/").iter().any(|c| c.cookie.is_some()));
        check("signed out with a trade window open", login.sign_out() == Ok(()) && login.status() == Status::Out);
        check("nothing left on the disk", parts::is_signed_out(kept));
        drop(trade);
        check("signed in again after it", login.sign_in() == me());
        check("and out", login.sign_out() == Ok(()));
        check("nothing left then either", parts::is_signed_out(kept));
    };
    // The tools' page asleep, then lean, as with no tool open: it still hears each word, in order.
    let sleeps = |kept: &Path| {
        let ((tell, heard), (leans, lean)) = (std::sync::mpsc::channel(), std::sync::mpsc::channel());
        let page = "<script>const w = chrome.webview; w.addEventListener('message', e => w.postMessage(e.data)); w.postMessage('here')</script>";
        let desk = move |_| woke_web::page::Answer::new(200, "text/html", page.into());
        // As the app opens it. With no script of its own, which the app always has.
        let own = woke_web::Own { desk: std::sync::Arc::new(desk), script: String::new(), waits: false };
        let tools = Browser::open(Options::tools(kept, [100, 100, 400, 300], own), move |e| match e {
            Event::Said(words) => { let _ = tell.send(words); }
            Event::Lean => { let _ = leans.send(()); }
            Event::Failed(why) => println!("  the tools' window: {why}"),
            _ => {}
        }).expect("a window");
        assert_eq!(heard.recv_timeout(SLOW).expect("the page's words"), "here");
        let is_asleep = || {
            let (tell, told) = std::sync::mpsc::channel();
            tools.page(move |_, v| { let _ = tell.send(woke_web::is_asleep(v)); });
            told.recv_timeout(SLOW).unwrap_or(false)
        };
        for asleep in [true, false] {
            tools.rest(asleep);
            if asleep { check("the page fell asleep", comes(is_asleep)) }
            tools.lean(true);
            check("it gave its memory back", lean.recv_timeout(SLOW).is_ok());
            for news in ["signed in", "ended", "signed out"] { tools.mouth().say(news) }
            let (end, mut got) = (Instant::now() + SLOW, vec![]);
            while got.len() < 3 && let Ok(w) = heard.recv_timeout(end.saturating_duration_since(Instant::now())) { got.push(w) }
            check(if asleep { "a sleeping page heard of all three, in order" } else { "a resting page did too" }, got == ["signed in", "ended", "signed out"]);
        }
    };
    let part = |name: &str, run: Box<dyn Fn(&Path)>| Part { name: name.into(), needs: None, secs: 180, run };
    parts::run("signin-window", vec![part("signs-in", Box::new(signs_in)), part("signs-out", Box::new(signs_out)), part("sleeps", Box::new(sleeps))]);
}
