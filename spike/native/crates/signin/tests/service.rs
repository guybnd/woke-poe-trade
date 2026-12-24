//! The login's whole life against a made-up site.
mod rig;
mod site;
use rig::*;
use site::*;
use std::sync::Arc;
use std::time::Duration;
use woke_net::cookies::Jar;
use woke_net::http::Request;
use woke_signin::*;

const WWW: &str = "www.pathofexile.com";

/// Every file under `dir` with its bytes and when it was written.
fn files(dir: &std::path::Path) -> Vec<(String, Vec<u8>, std::time::SystemTime)> {
    let mut out = vec![];
    for e in std::fs::read_dir(dir).unwrap().flatten() {
        if e.path().is_dir() { out.extend(files(&e.path())) } else { out.push((e.path().display().to_string(), std::fs::read(e.path()).unwrap(), e.metadata().unwrap().modified().unwrap())) }
    }
    out.sort();
    out
}

#[test]
fn a_login_from_before_is_taken_up_and_left_alone() {
    let site = Site::new();
    site.session("from-before", Some("Made#0001"));
    let dir = folder("before");
    keep(&dir, "from-before");
    let was = files(&dir);
    let r = start(&site, dir.clone(), QUICK);
    assert_eq!(r.login.status(), Status::Kept);
    // Taking it up asks the site nothing.
    assert!(site.asked("").is_empty());
    assert_eq!(r.carries().as_deref(), Some("from-before"));
    assert_eq!(r.login.sign_in(), Ended::Already("Made#0001".into()));
    assert_eq!((r.login.status(), r.shown.count().0), (me(), 0));
    let r = r.again();
    assert_eq!(r.login.check(), me());
    assert_eq!(files(&dir), was);
    // Nor by one that has ended, or while the site is down.
    site.set(|w| w.mood = Mood::Down);
    let r = r.again();
    assert_eq!(r.login.check(), Status::Kept);
    site.set(|w| { w.mood = Mood::Fine; w.sessions.clear() });
    assert_eq!(r.login.check(), Status::Expired);
    assert_eq!(files(&dir), was);
}

#[test]
fn an_unreadable_login_is_said_and_not_deleted() {
    let site = Site::new();
    let dir = folder("unreadable");
    std::fs::write(dir.join("login.bin"), [0xff, 0xfe]).unwrap();
    let r = start(&site, dir.clone(), QUICK);
    assert_eq!(r.login.status(), Status::Out);
    assert!(matches!(&r.events.lock().unwrap()[..], [Event::Log(_)]));
    assert!(dir.join("login.bin").exists());
}

#[test]
fn signing_in_with_the_window() {
    let site = Site::new();
    let r = start(&site, folder("window"), QUICK);
    let over = r.asks();
    r.window(1);
    until("focus", || r.shown.focused.load(std::sync::atomic::Ordering::SeqCst) == 1);
    // A visitor's cookie comes first; no call of the app ever carries it.
    site.session("visitor", None);
    site.set(|w| w.holds = Some("/my-account".into()));
    r.shown.says(Seen::Login("visitor".into()));
    site.until_held();
    assert_eq!(r.carries(), None);
    site.set(|w| w.holds = None);
    // The same cookie is the player's once they signed in.
    site.session("visitor", Some("Made#0001"));
    r.shown.says(Seen::Account);
    r.shown.says(Seen::Login("visitor".into()));
    assert_eq!(over.join().unwrap(), Ended::Done("Made#0001".into()));
    assert_eq!((r.login.status(), r.kept().as_deref(), r.carries().as_deref()), (me(), Some("visitor"), Some("visitor")));
    assert_eq!(r.shown.count(), (1, 1));
    assert!(r.events.lock().unwrap().contains(&Event::Window(7)) && r.events.lock().unwrap().contains(&Event::Changed));
    // Kept over a restart.
    let r = r.again();
    assert_eq!((r.login.check(), r.carries().as_deref()), (me(), Some("visitor")));
}

#[test]
fn asked_twice_there_is_one_window() {
    let r = start(&Site::new(), folder("twice"), QUICK);
    let (a, b) = (r.asks(), r.asks());
    r.window(1);
    let c = r.asks();
    std::thread::sleep(Duration::from_millis(100));
    r.site.session("new", Some("Made#0001"));
    r.shown.says(Seen::Login("new".into()));
    for over in [a, b, c] { assert_eq!(over.join().unwrap(), Ended::Done("Made#0001".into())) }
    assert_eq!(r.shown.count(), (1, 1));
}

#[test]
fn the_player_closes_it_or_it_is_called_off() {
    let r = start(&Site::new(), folder("closes"), QUICK);
    let over = r.asks();
    r.window(1);
    r.site.session("visitor", None);
    r.shown.says(Seen::Login("visitor".into()));
    r.shown.says(Seen::Closed);
    assert_eq!(over.join().unwrap(), Ended::Closed);
    assert_eq!((r.login.status(), r.kept(), r.login.is_signing_in()), (Status::Out, None, false));

    let over = r.asks();
    r.window(2);
    r.login.close();
    assert_eq!(over.join().unwrap(), Ended::Closed);

    // It could not open.
    let over = r.asks();
    r.window(3);
    r.shown.says(Seen::Failed("no engine".into()));
    r.shown.says(Seen::Closed);
    assert_eq!(over.join().unwrap(), Ended::Failed("no engine".into()));
}

#[test]
fn closed_just_as_the_login_came() {
    let r = start(&Site::new(), folder("just"), QUICK);
    let over = r.asks();
    r.window(1);
    r.site.session("new", Some("Made#0001"));
    r.shown.says(Seen::Login("new".into()));
    r.shown.says(Seen::Closed);
    assert_eq!(over.join().unwrap(), Ended::Done("Made#0001".into()));
}

#[test]
fn a_window_left_open_closes() {
    let r = start(&Site::new(), folder("patience"), Times { patience: Duration::from_millis(80), ..QUICK });
    assert_eq!(r.asks().join().unwrap(), Ended::Closed);
    assert_eq!(r.shown.count(), (1, 1));
}

#[test]
fn a_site_that_does_not_answer_us_while_the_browser_is_let_in() {
    for mood in [Mood::Challenge, Mood::Down] {
        let r = start(&Site::new(), folder("unsure"), QUICK);
        r.site.set(|w| w.account_mood = Some(mood));
        let over = r.asks();
        r.window(1);
        // Without the account page seen, it could be anyone's.
        r.site.session("new", Some("Made#0001"));
        r.shown.says(Seen::Login("new".into()));
        until("asked again", || r.site.asked("/my-account").len() >= 4);
        assert!(!over.is_finished());
        r.shown.says(Seen::Account);
        assert_eq!(over.join().unwrap(), Ended::Unsure);
        assert_eq!((r.login.status(), r.kept().as_deref()), (Status::Kept, Some("new")));
        r.site.set(|w| w.account_mood = None);
        assert_eq!(r.login.check(), me());
    }
}

#[test]
fn only_a_real_end_signs_out() {
    let r = signed_in("ends");
    let site = &r.site;
    for mood in [Mood::Limited, Mood::Challenge, Mood::Blocked, Mood::Down, Mood::Maintenance] {
        site.set(|w| w.mood = mood);
        for path in ["/character-window/get-characters", "/api/trade/fetch/i0", "/api/trade2/history/L", "/my-account"] { let _ = r.login.transport().send(&Request::get(WWW, path).stay()); }
        assert_eq!(r.login.check(), me(), "{mood:?}");
        assert!(r.login.is_good());
    }
    // A wait the site asked for is kept to: nothing goes there meanwhile.
    site.set(|w| w.mood = Mood::Limited);
    std::thread::sleep(Duration::from_millis(1100));
    r.login.check();
    let n = site.asked("/my-account").len();
    site.set(|w| w.mood = Mood::Fine);
    assert_eq!((r.login.check(), site.asked("/my-account").len()), (me(), n));
    std::thread::sleep(Duration::from_millis(1100));

    // A private profile refuses as an ended login does.
    site.set(|w| w.private = true);
    let asked = site.asked("/my-account").len();
    assert_eq!(r.login.transport().send(&Request::get(WWW, "/character-window/get-items").stay()).unwrap().status, 403);
    until("the site was asked", || site.asked("/my-account").len() > asked);
    assert_eq!(r.login.check(), me());
    assert_eq!(r.kept().as_deref(), Some("good"));

    // And a real end is noticed by the first call turned away.
    site.set(|w| w.private = false);
    site.end("good");
    let _ = r.login.transport().send(&Request::get(WWW, "/character-window/get-items").stay());
    until("noticed", || r.login.status() == Status::Expired);
    assert_eq!(r.login.status().note(), Some("Your pathofexile.com login has ended. Sign in again."));
    until("told", || r.events.lock().unwrap().last() == Some(&Event::Changed));
    assert!(!r.login.is_good());
    // Still said after a restart, and a site that was wrong is believed again.
    let r = r.again();
    assert_eq!(r.login.check(), Status::Expired);
    r.site.session("good", Some("Made#0001"));
    assert_eq!(r.login.check(), me());
}

#[test]
fn offline_says_nothing_about_the_login() {
    let site = Site::new();
    let dir = folder("offline");
    keep(&dir, "good");
    let off = || Arc::new(Offline(Jar::default()));
    let r = start_on(&site, dir, QUICK, off(), off());
    assert!(r.login.transport().send(&Request::get(WWW, "/")).is_err());
    assert_eq!(r.login.check(), Status::Kept);
    assert!(r.login.is_good());
    assert_eq!(r.kept().as_deref(), Some("good"));
}

#[test]
fn an_old_refusal_after_a_fresh_sign_in() {
    let r = signed_in("old-refusal");
    // Turned away with the old login, and the answer is slow.
    r.site.end("good");
    r.site.set(|w| w.holds = Some("/character-window/".into()));
    let t = r.login.transport();
    let slow = std::thread::spawn(move || t.send(&Request::get(WWW, "/character-window/get-items").stay()).unwrap().status);
    r.site.until_held();
    assert_eq!(r.login.check(), Status::Expired);
    let over = r.asks();
    r.window(1);
    r.site.session("fresh", Some("Made#0001"));
    r.shown.says(Seen::Login("fresh".into()));
    assert_eq!(over.join().unwrap(), Ended::Done("Made#0001".into()));
    // It also tries to set a visitor's cookie.
    r.site.set(|w| w.holds = None);
    assert_eq!(slow.join().unwrap(), 403);
    assert_eq!(r.login.check(), me());
    assert_eq!((r.carries().as_deref(), r.kept().as_deref()), (Some("fresh"), Some("fresh")));
}

#[test]
fn an_old_question_after_a_fresh_sign_in() {
    let r = signed_in("old-question");
    r.site.end("good");
    r.site.set(|w| w.holds = Some("/my-account".into()));
    let l = r.login.clone();
    let slow = std::thread::spawn(move || l.check());
    r.site.until_held();
    // Signed out and in again before its answer: the disk stands in for the window.
    r.login.sign_out().unwrap();
    r.site.session("fresh", Some("Made#0001"));
    let over = r.asks();
    r.window(1);
    r.shown.says(Seen::Login("fresh".into()));
    r.site.set(|w| w.holds = None);
    slow.join().unwrap();
    assert_eq!(over.join().unwrap(), Ended::Done("Made#0001".into()));
    assert_eq!((r.login.status(), r.carries().as_deref()), (me(), Some("fresh")));
}

#[test]
fn signing_out_clears_everything() {
    let r = signed_in("out");
    r.login.sign_out().unwrap();
    assert_eq!((r.login.status(), r.kept(), r.carries()), (Status::Out, None, None));
    assert!(!r.dir.join("web").exists() && !r.dir.join("sign-out-unfinished").exists());
    let r = r.again();
    assert_eq!((r.login.status(), r.carries()), (Status::Out, None));
}

#[test]
fn signing_out_during_a_call_brings_nothing_back() {
    for path in ["/api/trade/fetch/i0", "/my-account"] {
        let r = signed_in("during");
        r.site.set(|w| { w.holds = Some(path.into()); w.gives = Some((path.into(), "newer".into())); w.sessions.insert("newer".into(), Some("Made#0001".into())); });
        let (t, l) = (r.login.transport(), r.login.clone());
        let slow = std::thread::spawn(move || { if path == "/my-account" { l.check(); } else { t.send(&Request::get(WWW, path)).unwrap(); } });
        r.site.until_held();
        r.login.sign_out().unwrap();
        r.site.set(|w| w.holds = None);
        slow.join().unwrap();
        std::thread::sleep(Duration::from_millis(30));
        assert_eq!((r.login.status(), r.kept(), r.carries()), (Status::Out, None, None), "{path}");
    }
}

#[test]
fn signing_out_during_a_sign_in() {
    let r = start(&Site::new(), folder("both"), QUICK);
    let over = r.asks();
    r.window(1);
    r.site.session("new", Some("Made#0001"));
    r.site.set(|w| w.holds = Some("/my-account".into()));
    r.shown.says(Seen::Login("new".into()));
    r.site.until_held();
    r.login.sign_out().unwrap();
    r.site.set(|w| w.holds = None);
    assert_eq!(over.join().unwrap(), Ended::Closed);
    assert_eq!((r.login.status(), r.kept(), r.carries()), (Status::Out, None, None));
    // And the next one works.
    let over = r.asks();
    r.window(2);
    r.shown.says(Seen::Login("new".into()));
    assert_eq!(over.join().unwrap(), Ended::Done("Made#0001".into()));
}

#[test]
fn a_sign_out_that_could_not_finish() {
    let r = signed_in("locked");
    let lock = r.dir.join("web/locked");
    std::fs::write(&lock, "").unwrap();
    assert_eq!(r.login.sign_out(), Err(FINISHES_LATER.to_string()));
    assert!(r.events.lock().unwrap().contains(&Event::Note(FINISHES_LATER)));
    assert_eq!((r.login.status(), r.kept(), r.carries()), (Status::Out, None, None));
    assert!(r.dir.join("web").exists());
    // The browser would sign the last player in again: no window until that is gone.
    assert!(matches!(r.login.sign_in(), Ended::Failed(_)));
    assert_eq!(r.shown.count().0, 0);
    // The next start finishes it, and a login that turned up since isn't used.
    std::fs::remove_file(&lock).unwrap();
    let r = r.again();
    until("finished", || !r.dir.join("sign-out-unfinished").exists());
    assert!(!r.dir.join("web").exists());
    let over = r.asks();
    r.window(1);
    r.site.session("next", Some("Next#0002"));
    r.shown.says(Seen::Login("next".into()));
    assert_eq!(over.join().unwrap(), Ended::Done("Next#0002".into()));
    let r = r.again();
    assert_eq!(r.login.check(), Status::In("Next#0002".into()));
}

#[test]
fn a_cookie_the_site_gives() {
    let r = signed_in("gives");
    // A stray visitor's one: the login stays.
    r.site.session("stray", None);
    r.site.set(|w| w.gives = Some(("/fetch/".into(), "stray".into())));
    let asked = r.site.asked("/my-account").len();
    r.login.transport().send(&Request::get(WWW, "/api/trade/fetch/i0")).unwrap();
    until("asked", || r.site.asked("/my-account").len() > asked);
    r.login.check();
    assert_eq!((r.login.status(), r.carries().as_deref(), r.kept().as_deref()), (me(), Some("good"), Some("good")));
    // One that replaces the login, whose old value is over.
    r.site.session("replaced", Some("Made#0001"));
    r.site.set(|w| w.gives = Some(("/fetch/".into(), "replaced".into())));
    r.site.end("good");
    r.login.transport().send(&Request::get(WWW, "/api/trade2/fetch/i0")).unwrap();
    until("taken over", || r.kept().as_deref() == Some("replaced"));
    assert_eq!((r.login.check(), r.carries().as_deref()), (me(), Some("replaced")));
    // One given along with the account page.
    r.site.session("newer", Some("Made#0001"));
    r.site.set(|w| w.gives = Some(("/my-account".into(), "newer".into())));
    assert_eq!(r.login.check(), me());
    assert_eq!((r.carries().as_deref(), r.kept().as_deref()), (Some("newer"), Some("newer")));
}

#[test]
fn many_refusals_ask_once() {
    let r = signed_in_with("once", Times { gap: Duration::from_millis(300), ..QUICK });
    std::thread::sleep(Duration::from_millis(350));
    r.site.set(|w| w.private = true);
    let asked = r.site.asked("/my-account").len();
    let calls: Vec<_> = (0..20).map(|_| { let t = r.login.transport(); std::thread::spawn(move || t.send(&Request::get(WWW, "/character-window/get-items").stay()).unwrap()) }).collect();
    calls.into_iter().for_each(|c| drop(c.join().unwrap()));
    std::thread::sleep(Duration::from_millis(50));
    assert_eq!(r.site.asked("/my-account").len(), asked + 1);
}

#[test]
fn another_run_of_the_app_signed_in() {
    let r = signed_in("other-run");
    r.site.end("good");
    r.site.session("theirs", Some("Made#0001"));
    keep(&r.dir, "theirs");
    assert_eq!((r.login.check(), r.carries().as_deref()), (me(), Some("theirs")));
}

#[test]
fn the_login_goes_nowhere_else_and_into_no_words() {
    let r = signed_in("nowhere");
    let t = r.login.transport();
    for host in ["poe.ninja", "web.poecdn.com", "pathofexile.tw", "poe.kakaogames.com", "api.poeplanner.com", "evilpathofexile.com", "pathofexile.com.evil.example"] {
        let _ = t.send(&Request::get(host, "/elsewhere"));
    }
    assert_eq!(r.site.asked("/elsewhere").len(), 7);
    assert!(r.site.asked("/elsewhere").iter().all(|a| a.cookie.is_none()));
    assert!(t.jar().is_none(), "the app's side can see the cookies");
    r.site.session("secret-made-up-value", Some("Made#0001"));
    r.site.end("good");
    r.login.check();
    let over = r.asks();
    r.window(1);
    r.shown.says(Seen::Login("secret-made-up-value".into()));
    over.join().unwrap();
    // Not even when it can't be deleted: a folder is in its place.
    let file = r.dir.join("login.bin");
    let _ = std::fs::remove_file(&file);
    std::fs::create_dir(&file).unwrap();
    let _ = r.login.sign_out();
    let said = format!("{:?} {:?}", r.events.lock().unwrap(), r.login.status());
    assert!(!said.contains("secret-made-up") && said.contains("Log("), "{said}");
    let _ = std::fs::remove_dir_all(&r.dir);
}

/// Called off while the site keeps us waiting: over at once, and the next one is new.
#[test]
fn called_off_during_a_slow_answer() {
    let r = start(&Site::new(), folder("slow"), QUICK);
    let one = r.asks();
    r.window(1);
    r.site.set(|w| w.holds = Some("/my-account".into()));
    r.shown.says(Seen::Login("visitor".into()));
    r.site.until_held();
    r.login.close();
    assert_eq!((one.join().unwrap(), r.shown.count()), (Ended::Closed, (1, 1)));
    let two = r.asks();
    r.window(2);
    r.site.session("new", Some("Made#0001"));
    r.site.set(|w| w.holds = None);
    r.shown.says(Seen::Login("new".into()));
    assert_eq!(two.join().unwrap(), Ended::Done("Made#0001".into()));
}

/// The player closes the window during a slow answer and asks again: a new window.
#[test]
fn asked_again_after_closing_it() {
    let r = start(&Site::new(), folder("closed-slow"), QUICK);
    let one = r.asks();
    r.window(1);
    r.site.set(|w| w.holds = Some("/my-account".into()));
    r.shown.says(Seen::Login("visitor".into()));
    r.site.until_held();
    r.shown.says(Seen::Closed);
    let two = r.asks();
    std::thread::sleep(Duration::from_millis(100));
    r.site.set(|w| w.holds = None);
    assert_eq!(one.join().unwrap(), Ended::Closed);
    r.window(2);
    r.login.close();
    assert_eq!(two.join().unwrap(), Ended::Closed);
}

/// The site put another cookie in the login's place, and is busy when asked about it.
#[test]
fn a_replaced_login_outlasts_a_busy_site() {
    let r = signed_in("replaced");
    r.site.session("next", Some("Made#0001"));
    r.site.set(|w| { w.gives = Some(("/carries".into(), "next".into())); w.sessions.remove("good"); w.busy_for = Some("next".into()) });
    r.carries();
    until("asked about it", || r.site.asked("/my-account").iter().any(|a| a.cookie.as_deref() == Some("next")));
    for _ in 0..3 { assert_ne!(r.login.check(), Status::Expired) }
    r.site.set(|w| w.busy_for = None);
    assert_eq!(r.login.check(), me());
    assert_eq!((r.carries().as_deref(), r.kept().as_deref()), (Some("next"), Some("next")));
}

/// The browser holds two cookies of the name, the player's first or last.
#[test]
fn two_login_cookies() {
    for order in [["visitor", "new"], ["new", "visitor"]] {
        let r = start(&Site::new(), folder("two"), QUICK);
        r.site.session("new", Some("Made#0001"));
        let over = r.asks();
        r.window(1);
        for c in order { r.shown.says(Seen::Login(c.into())) }
        assert_eq!(over.join().unwrap(), Ended::Done("Made#0001".into()), "{order:?}");
        assert_eq!((r.carries().as_deref(), r.kept().as_deref()), (Some("new"), Some("new")));
        assert!(r.site.asked("").iter().filter(|a| a.cookie.is_some()).all(|a| a.host == WWW));
    }
}

/// The site says nothing of either, though the browser was let in: whichever
/// was taken, the right one is found once it answers.
#[test]
fn two_login_cookies_and_a_busy_site() {
    for order in [["visitor", "new"], ["new", "visitor"]] {
        let r = start(&Site::new(), folder("two-busy"), QUICK);
        r.site.session("new", Some("Made#0001"));
        r.site.set(|w| w.account_mood = Some(Mood::Down));
        let over = r.asks();
        r.window(1);
        for c in order { r.shown.says(Seen::Login(c.into())) }
        r.shown.says(Seen::Account);
        assert_eq!(over.join().unwrap(), Ended::Unsure);
        r.site.set(|w| w.account_mood = None);
        assert_eq!(r.login.check(), me(), "{order:?}");
        assert_eq!((r.carries().as_deref(), r.kept().as_deref()), (Some("new"), Some("new")));
    }
}
