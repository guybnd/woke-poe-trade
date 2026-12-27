use super::*;
use crate::sites::Placed;
use std::cell::RefCell;

const TRADES: [&str; 2] = ["https://www.pathofexile.com/trade/search/L/abc/live", "https://www.pathofexile.com/trade2/search/poe2/L/abc/live"];

#[test]
fn only_the_site_itself() {
    let home = Home::poe();
    for yes in ["https://www.pathofexile.com/", "https://pathofexile.com/trade", "HTTPS://WWW.PathOfExile.com:443/trade2/search/poe2/L?q=1#x", "https://www.pathofexile.com", r"https:\\www.pathofexile.com\trade"].iter().chain(&TRADES) {
        assert!(home.has(yes), "{yes}")
    }
    for no in [
        "http://www.pathofexile.com/", "https://www.pathofexile.com:8443/", "https://www.pathofexile.com.evil.example/", "https://evilpathofexile.com/", "https://www-pathofexile.com/",
        "https://evil.example/www.pathofexile.com", "https://evil.example/?https://www.pathofexile.com/", "https://www.pathofexile.com@evil.example/", "https://evil.example@www.pathofexile.com/",
        "https://a:b@www.pathofexile.com/", "https://evil.example#www.pathofexile.com", "https://www.pathofexile.com./", "https://web.pathofexile.com/", "https://ru.pathofexile.com/", "https://www.pathofexilе.com/",
        "https://www.pathofexile.community/", "https://pathofexile2.com/", "wss://www.pathofexile.com/", "javascript:location='https://www.pathofexile.com'", "about:blank", "", "www.pathofexile.com",
    ] { assert!(!home.has(no), "{no}") }
    for yes in ["https://www.pathofexile.com/login", "https://www.pathofexile.com/login/steam?x"] { assert!(home.is_login(yes), "{yes}") }
    for no in ["https://www.pathofexile.com/logins", "https://www.pathofexile.com/forum/login", "https://evil.example/login", "https://www.pathofexile.com/?/login"] { assert!(!home.is_login(no), "{no}") }
}

/// What an earlier build may have left in the tools' own browser.
#[test]
fn only_the_sites_own_is_dropped() {
    let home = Home::poe();
    for yes in ["www.pathofexile.com", ".pathofexile.com", "pathofexile.com", ".WWW.PathOfExile.com", "ru.pathofexile.com"] { assert!(home.owns_cookie(yes), "{yes}") }
    for no in ["poe.re", ".steamcommunity.com", "evilpathofexile.com", "www-pathofexile.com", "pathofexile.com.evil.example", "pathofexile2.com", "com", ".com", "", "."] { assert!(!home.owns_cookie(no), "{no}") }
    assert_eq!(home.storage(), ["https://www.pathofexile.com", "https://pathofexile.com"].map(|o| json!({ "origin": o, "storageTypes": "all" }).to_string()));
}

#[test]
fn a_sign_ins_address_stays_there() {
    let home = Home::poe();
    assert_eq!(home.told(TRADES[0]), TRADES[0]);
    for (url, told) in [("https://steamcommunity.com/openid/login?openid.sig=made-up", "https://steamcommunity.com/"), ("https://www.pathofexile.com/login/steam?made-up", "https://www.pathofexile.com/"), ("about:blank", "about:blank")] { assert_eq!(home.told(url), told) }
}

const LOGIN: &str = "https://www.pathofexile.com/login";
const STEAM: &str = "https://steamcommunity.com/openid/login?x";
/// One address after another, each its own; those that come `Here` arrive.
fn walk(f: &mut Flow, chain: &mut u64, urls: &[(&str, Goes)], now: Instant) {
    for (url, goes) in urls {
        *chain += 1;
        assert_eq!(f.step(*chain, url, now), *goes, "{url}");
        if *goes == Goes::Here { f.arrived(url, true); }
    }
}
#[test]
fn elsewhere_only_for_a_sign_in() {
    use Goes::*;
    let now = Instant::now();
    for trade in TRADES {
        let (mut f, mut n) = (Flow::new(Home::poe()), 0);
        // A link in a forum post, or one that says it is a login.
        walk(&mut f, &mut n, &[(trade, Here), (STEAM, Away), ("https://evil.example/login", Away), ("http://www.pathofexile.com/login", Away), ("file:///c:/x", Nowhere), ("steam://run/1", Nowhere)], now);
        // Steam and its own pages, back, and then nowhere else again.
        walk(&mut f, &mut n, &[(LOGIN, Here), (STEAM, Here), ("https://login.steampowered.com/a", Here), ("https://www.pathofexile.com/login/steam/back", Here)], now);
        walk(&mut f, &mut n, &[(trade, Here), (STEAM, Away)], now);
        // Not over plain http.
        walk(&mut f, &mut n, &[(LOGIN, Here), ("http://steamcommunity.com/", Away)], now);
        // Called off: the tool goes elsewhere on the site.
        walk(&mut f, &mut n, &[(LOGIN, Here), (STEAM, Here)], now);
        f.sent();
        walk(&mut f, &mut n, &[("https://steamcommunity.com/market", Away)], now);
        // Left on Steam for too long.
        walk(&mut f, &mut n, &[(LOGIN, Here), (STEAM, Here)], now);
        walk(&mut f, &mut n, &[("https://steamcommunity.com/market", Here)], now + SIGN_IN - Duration::from_secs(1));
        walk(&mut f, &mut n, &[("https://steamcommunity.com/market", Away), (STEAM, Away)], now + SIGN_IN);
        walk(&mut f, &mut n, &[(trade, Here), (STEAM, Away)], now + SIGN_IN);
    }
}
#[test]
fn sent_on_from_the_login_page() {
    let (mut f, now) = (Flow::new(Home::poe()), Instant::now());
    // A click on the trade page: /login/steam sends on to Steam at once.
    f.step(1, TRADES[0], now);
    f.arrived(TRADES[0], true);
    assert_eq!((f.step(2, "https://www.pathofexile.com/login/steam", now), f.step(2, STEAM, now)), (Goes::Here, Goes::Here));
    assert!(!f.arrived(STEAM, true));
    // Back by the login page, and from there sent on to a stranger: that's no sign-in.
    assert_eq!((f.step(3, "https://www.pathofexile.com/login/steam/back", now), f.step(3, "https://evil.example/", now)), (Goes::Here, Goes::Away));
    // The site's own page at last: now there may be a new login.
    assert_eq!(f.step(4, TRADES[0], now), Goes::Here);
    assert!(f.arrived(TRADES[0], true));
    assert!(!f.arrived(TRADES[0], true));
    // An address by the login page that never arrived opens nothing later.
    assert_eq!((f.step(5, LOGIN, now), f.step(6, STEAM, now)), (Goes::Here, Goes::Away));
    // Signed in with the site's own form.
    f.arrived(LOGIN, true);
    assert!(f.arrived("https://www.pathofexile.com/my-account", true));
    // A look at the login page from the tool, without a sign-in.
    f.arrived(LOGIN, true);
    f.sent();
    assert!(!f.arrived(TRADES[1], true));
}
/// A chain counts by the site's last page on it.
#[test]
fn a_chain_past_the_login_page_leads_nowhere_else() {
    let (mut f, now) = (Flow::new(Home::poe()), Instant::now());
    let evil = "https://evil.example/a?b";
    // Signed in already: the login page sends on to the account, and that to a stranger.
    for (n, url, goes) in [(1, LOGIN, Goes::Here), (1, "https://www.pathofexile.com/my-account", Goes::Here), (1, evil, Goes::Away)] { assert_eq!(f.step(n, url, now), goes, "{url}") }
    f.arrived(LOGIN, true);
    for (url, goes) in [("https://www.pathofexile.com/my-account", Goes::Here), (evil, Goes::Away)] { assert_eq!(f.step(2, url, now), goes, "{url}") }
    // A page that asks for a login.
    f.arrived(TRADES[0], true);
    for (url, goes) in [("https://www.pathofexile.com/my-account", Goes::Here), (LOGIN, Goes::Here), (STEAM, Goes::Here)] { assert_eq!(f.step(3, url, now), goes, "{url}") }
}
#[test]
fn a_sign_in_of_nothing_but_redirects_counts() {
    let (mut f, now) = (Flow::new(Home::poe()), Instant::now());
    f.arrived(TRADES[1], true);
    assert!(!f.arrived(TRADES[1], true));
    // Steam knows the player, and sends on at once.
    for url in ["https://www.pathofexile.com/login/steam", STEAM, "https://www.pathofexile.com/login/steam/back", TRADES[1]] { assert_eq!(f.step(1, url, now), Goes::Here, "{url}") }
    // The old page changes its address meanwhile: that isn't it.
    assert!(!f.arrived(TRADES[1], false));
    assert!(f.arrived(TRADES[1], true));
}
#[test]
fn what_leaves_a_sign_in_is_only_a_site() {
    let (mut f, now) = (Flow::new(Home::poe()), Instant::now());
    let video = "https://www.youtube.com/watch?v=made-up";
    f.arrived(TRADES[0], true);
    assert_eq!((f.step(1, STEAM, now), f.leaves(STEAM)), (Goes::Away, STEAM.to_string()));
    for url in [LOGIN, STEAM] { f.step(2, url, now); f.arrived(url, true); }
    // Too late, from Steam's page.
    assert_eq!((f.step(3, video, now + SIGN_IN), f.leaves(video)), (Goes::Away, "https://www.youtube.com/".into()));
    // Back on the site: a video is a video, and Steam's old address still holds a pass.
    f.step(4, TRADES[0], now + SIGN_IN);
    f.arrived(TRADES[0], true);
    assert_eq!((f.step(5, video, now + SIGN_IN), f.leaves(video)), (Goes::Away, video.into()));
    assert_eq!((f.step(6, STEAM, now + SIGN_IN), f.leaves(STEAM)), (Goes::Away, "https://steamcommunity.com/".into()));
}

/// The other browser: what was asked of it, page by page.
#[derive(Default)]
struct Fake { asked: Rc<RefCell<Vec<String>>>, refuses: std::cell::Cell<bool> }
struct Page(Rc<RefCell<Vec<String>>>, u64);
impl Page { fn put(&self, what: String) { self.0.borrow_mut().push(format!("{} {what}", self.1)) } }
impl View for Page {
    fn go(&self, url: &str) { self.put(format!("go {url}")) }
    fn reload(&self) { self.put("reload".into()) }
    fn place(&self, size: Option<(i32, i32)>) { self.put(size.map_or("hide".into(), |(w, h)| format!("show {w}x{h}"))) }
    fn run(&self, call: u64, _: &str) { self.put(format!("run {call}")) }
    fn sleep(&self) { self.put("sleep".into()) }
    fn scroll(&self, [x, y]: [i32; 2]) { self.put(format!("scroll {x} {y}")) }
}
impl Drop for Page { fn drop(&mut self) { self.put("close".into()) } }
impl Opener for Fake {
    fn home(&self) -> Home { Home::poe() }
    fn open(&self, _: u64, turn: u64, _: isize, url: &str) -> Option<Box<dyn View>> {
        if self.refuses.get() { return None }
        let p = Page(self.asked.clone(), turn);
        p.put(format!("open {url}"));
        Some(Box::new(p))
    }
    fn later(&self, what: Box<dyn FnOnce() + Send>) { what() }
}
impl Fake { fn took(&self) -> Vec<String> { std::mem::take(&mut self.asked.borrow_mut()) } }
fn at(w: i32, h: i32) -> Ask { Ask::Place(Some(Placed { at: [5, 5, w, h], cuts: vec![] })) }
type Said = Rc<RefCell<Vec<String>>>;
fn tab(o: &Fake, turns: u64, url: &str, seen: bool, now: Instant, said: &Said) -> Tab {
    let said = said.clone();
    Tab::new(o, Where { id: 1, turns, frame: 9, seen, open: true }, url, Rc::new(move |w| said.borrow_mut().push(w)), now)
}
fn overs(said: &Said) -> usize { said.borrow().iter().filter(|w| w.contains(sites::OVER)).count() }
const READ: &str = SCRIPTS[0];
fn read(call: u64) -> Ask { Ask::Run { call, code: READ.into() } }
fn s(n: u64) -> Duration { Duration::from_secs(n) }

#[test]
fn a_search_left_for_the_game_is_as_it_was() {
    for url in TRADES {
        let (o, t0, said) = (Fake::default(), Instant::now(), Said::default());
        let mut t = tab(&o, 0, url, true, t0, &said);
        t.ask(&o, at(800, 600), t0);
        assert_eq!(o.took(), [format!("1 open {url}"), "1 show 800x600".into()]);
        // The overlay goes, for minutes; the tool stays open.
        t.seen(&o, false, t0);
        t.tick(&o, t0 + s(1));
        assert_eq!(o.took(), ["1 hide"]);
        for n in 5..600 { t.tick(&o, t0 + s(n)) }
        assert_eq!(o.took(), ["1 sleep"]);
        t.seen(&o, true, t0 + s(600));
        t.tick(&o, t0 + s(700));
        assert_eq!(o.took(), ["1 show 800x600"]);
        // The same when another window of the page hides it.
        t.ask(&o, Ask::Place(None), t0 + s(700));
        t.tick(&o, t0 + s(705));
        t.ask(&o, at(700, 600), t0 + s(706));
        assert_eq!(o.took(), ["1 hide", "1 sleep", "1 show 700x600"]);
    }
}
#[test]
fn closed_with_its_tool() {
    let (o, t0, said) = (Fake::default(), Instant::now(), Said::default());
    let mut t = tab(&o, 0, "https://www.pathofexile.com/trade/search/L/abc", true, t0, &said);
    t.ask(&o, at(8, 6), t0);
    t.heard(&o, 1, News::At("https://www.pathofexile.com/trade/search/L/new".into()), t0);
    o.took();
    // The word that the tool is shut can come before the page has hidden it, or after:
    // with the overlay up nothing else says that it is out of sight.
    t.tool(&o, false, t0);
    assert_eq!(o.took(), ["1 hide", "1 close"]);
    t.ask(&o, Ask::Place(None), t0);
    assert!(t.page().is_none());
    t.tick(&o, t0 + s(9));
    // What it still said on its way out is no news.
    assert_eq!(t.heard(&o, 1, News::Closed, t0), None);
    assert_eq!(o.took(), [""; 0]);
    // Opened again: at the address it was left on, once.
    t.tool(&o, true, t0 + s(20));
    t.ask(&o, at(8, 6), t0 + s(20));
    assert_eq!(o.took(), ["2 open https://www.pathofexile.com/trade/search/L/new", "2 show 8x6"]);
    // Or the page is there first.
    t.ask(&o, Ask::Place(None), t0 + s(30));
    t.tool(&o, false, t0 + s(30));
    t.ask(&o, at(8, 6), t0 + s(40));
    t.tool(&o, true, t0 + s(40));
    assert_eq!(o.took(), ["2 hide", "2 close", "3 open https://www.pathofexile.com/trade/search/L/new", "3 show 8x6"]);
    // Gone from the tool, also while it loads.
    drop(t);
    assert_eq!(o.took(), ["3 close"]);
}
#[test]
fn a_live_search_is_read_on() {
    let (o, t0, said) = (Fake::default(), Instant::now(), Said::default());
    let mut t = tab(&o, 0, TRADES[1], true, t0, &said);
    t.ask(&o, at(8, 6), t0);
    t.ask(&o, Ask::Place(None), t0);
    o.took();
    let poll = |t: &mut Tab, from: u64, to: u64| for n in from..to {
        t.ask(&o, Ask::Run { call: n, code: SCRIPTS[0].into() }, t0 + s(n));
        t.tick(&o, t0 + s(n));
    };
    poll(&mut t, 0, 60);
    t.tool(&o, false, t0 + s(60));
    poll(&mut t, 60, 120);
    assert!(o.took().iter().all(|w| w.contains(" run ")));
    // No longer read: gone with its tool.
    t.tick(&o, t0 + s(123));
    assert!(t.page().is_some());
    t.tick(&o, t0 + s(124));
    assert_eq!(o.took(), ["1 close"]);
    // Read again after all, as after a stop of the tools' own page.
    poll(&mut t, 200, 201);
    assert_eq!(o.took(), [format!("2 open {}", TRADES[1]), "2 run 200".into()]);
}
/// The dock icon is on for as long as the tool believes its live search runs.
#[test]
fn a_live_search_that_is_gone_says_so() {
    for url in TRADES { for tool_open in [true, false] {
        let t0 = Instant::now();
        let live = || {
            let (o, said) = (Fake::default(), Said::default());
            let mut t = tab(&o, 0, url, false, t0, &said);
            t.heard(&o, 1, News::Ready, t0);
            t.ask(&o, read(1), t0);
            t.tool(&o, tool_open, t0);
            o.took();
            (o, t, said)
        };
        // Signed out: it stops, and isn't opened again.
        let (o, mut t, said) = live();
        t.heard(&o, 1, News::Closed, t0);
        for n in 0..60 { t.tick(&o, t0 + s(n)) }
        assert_eq!((o.took(), overs(&said)), (vec!["1 close".to_string()], 1));
        // Should the tool read on, it hears it again.
        t.ask(&o, read(2), t0);
        assert_eq!((o.took().len(), overs(&said)), (0, 2));
        // Crashed: it runs on in a new page, but not for ever.
        let (o, mut t, said) = live();
        for turn in 1..=4 {
            assert_eq!(overs(&said), 0);
            t.heard(&o, turn, News::Ready, t0);
            t.heard(&o, turn, News::Failed, t0);
            t.heard(&o, turn, News::Closed, t0);
            assert_eq!(t.page().is_some(), turn < 4);
        }
        assert_eq!(overs(&said), 1);
        // No longer read, as when the tools' own page stands still: only a closed tool's goes.
        let (o, mut t, said) = live();
        t.tick(&o, t0 + s(5));
        assert_eq!((t.page().is_none(), overs(&said)), (!tool_open, usize::from(!tool_open)));
        // It can't be opened at all.
        let (o, said) = (Fake::default(), Said::default());
        o.refuses.set(true);
        let t = tab(&o, 0, url, false, t0, &said);
        assert_eq!((t.page(), overs(&said)), (None, 1));
    } }
}
const PLAIN: [&str; 2] = ["https://www.pathofexile.com/trade/search/L/abc", "https://www.pathofexile.com/trade2/search/poe2/L/abc"];
/// Shown, there, and out of sight since `t0`.
fn left(o: &Fake, url: &str, t0: Instant, said: &Said) -> Tab {
    let mut t = tab(o, 0, url, true, t0, said);
    t.ask(o, at(8, 6), t0);
    t.heard(o, 1, News::Ready, t0);
    t
}
/// Out of sight for so many seconds, as the browser answers: where it is scrolled first.
fn away(o: &Fake, t: &mut Tab, turn: u64, from: Instant, secs: u64) {
    t.seen(o, false, from);
    for n in 0..=secs {
        t.tick(o, from + s(n));
        if o.asked.borrow().last().is_some_and(|w| w.ends_with(" sleep")) && n < 20 { t.heard(o, turn, News::Scrolled([0, 340]), from + s(n)); }
    }
}
#[test]
fn one_nobody_touched_gives_its_memory_back() {
    let wait = CLOSES.as_secs();
    for url in PLAIN {
        let (o, t0, said) = (Fake::default(), Instant::now(), Said::default());
        let mut t = left(&o, url, t0, &said);
        o.took();
        away(&o, &mut t, 1, t0, wait - 1);
        assert_eq!(o.took(), ["1 hide", "1 sleep"]);
        t.tick(&o, t0 + CLOSES);
        assert_eq!((o.took(), t.page()), (vec!["1 close".to_string()], None));
        for n in 1..99 { t.tick(&o, t0 + CLOSES + s(n)) }
        // Looked at: the same address, scrolled as it was, and the tool heard of no failure.
        let t1 = t0 + CLOSES + s(100);
        t.seen(&o, true, t1);
        t.heard(&o, 2, News::Ready, t1);
        assert_eq!(o.took(), [format!("2 open {url}"), "2 show 8x6".into(), "2 scroll 0 340".into()]);
        assert!(said.borrow().is_empty());
        // Its next page isn't scrolled.
        t.heard(&o, 2, News::Ready, t1);
        assert_eq!(o.took(), [""; 0]);
        // Closed, and the tool sends it elsewhere meanwhile: from the top.
        away(&o, &mut t, 2, t1, wait);
        assert_eq!(o.took(), ["2 hide", "2 sleep", "2 close"]);
        t.ask(&o, Ask::Go(PLAIN[0].into()), t1 + CLOSES);
        t.heard(&o, 3, News::Ready, t1 + CLOSES);
        assert_eq!(o.took(), [format!("3 open {}", PLAIN[0])]);
        // Its tool shut and opened while it was closed: once.
        away(&o, &mut t, 3, t1 + CLOSES, wait);
        o.took();
        t.tool(&o, false, t1 + CLOSES * 2);
        t.tool(&o, true, t1 + CLOSES * 2);
        assert_eq!(o.took(), [format!("4 open {}", PLAIN[0])]);
    }
}
#[test]
fn one_that_may_have_changed_stays() {
    let wait = CLOSES.as_secs() * 2;
    let stays = |what: &str, url: &str, does: &dyn Fn(&Fake, &mut Tab, Instant)| {
        let (o, t0, said) = (Fake::default(), Instant::now(), Said::default());
        let mut t = left(&o, url, t0, &said);
        does(&o, &mut t, t0);
        away(&o, &mut t, 1, t0, wait);
        assert_eq!(t.page(), Some(1), "{what}");
        assert!(!o.took().contains(&"1 close".to_string()), "{what}");
    };
    for (plain, live) in PLAIN.into_iter().zip(TRADES) {
        let click = |o: &Fake, t: &mut Tab, now| { t.heard(o, 1, News::Held(true), now); t.heard(o, 1, News::Held(false), now); };
        stays("clicked on", plain, &click);
        // A search from the page itself only changes its address: typed after it, nobody would know.
        stays("searched", plain, &|o, t, now| { click(o, t, now); t.heard(o, 1, News::At(format!("{plain}x")), now); });
        // The click that led to this page still has the keyboard on it.
        stays("clicked through to", plain, &|o, t, now| { t.heard(o, 1, News::Held(true), now); t.heard(o, 1, News::Ready, now); t.heard(o, 1, News::Held(false), now); });
        stays("a live search", live, &|_, _, _| ());
        stays("a live search begun on the page", plain, &|o, t, now| { t.heard(o, 1, News::At(live.into()), now); });
        stays("at Steam", plain, &|o, t, now| { t.heard(o, 1, News::Abroad(true), now); });
        stays("at the login page", LOGIN, &|_, _, _| ());
    }
    // Nobody knows where it is scrolled.
    let (o, t0, said) = (Fake::default(), Instant::now(), Said::default());
    let mut t = left(&o, PLAIN[0], t0, &said);
    t.seen(&o, false, t0);
    for n in 0..wait { t.tick(&o, t0 + s(n)) }
    assert_eq!(t.page(), Some(1));
    // Read all the while.
    let mut t = left(&o, PLAIN[0], t0, &said);
    t.seen(&o, false, t0);
    t.heard(&o, 1, News::Scrolled([0, 0]), t0);
    for n in 0..wait { t.ask(&o, read(n), t0 + s(n)); t.tick(&o, t0 + s(n)) }
    assert_eq!(t.page(), Some(1));
    // A new page after the click: that one is untouched.
    let mut t = left(&o, PLAIN[0], t0, &said);
    for news in [News::Held(true), News::Held(false), News::Ready] { t.heard(&o, 1, news, t0); }
    o.took();
    away(&o, &mut t, 1, t0, wait);
    assert_eq!(t.page(), None);
}
#[test]
fn a_sign_in_left_at_steam_ends_by_itself() {
    let (o, t0, said) = (Fake::default(), Instant::now(), Said::default());
    let mut t = tab(&o, 0, "https://www.pathofexile.com/trade", true, t0, &said);
    t.ask(&o, at(8, 6), t0);
    o.took();
    t.heard(&o, 1, News::Abroad(true), t0);
    // Its next page there is the same sign-in.
    t.heard(&o, 1, News::Abroad(true), t0 + s(500));
    t.tick(&o, t0 + SIGN_IN - s(1));
    assert_eq!(o.took(), [""; 0]);
    t.tick(&o, t0 + SIGN_IN);
    t.tick(&o, t0 + SIGN_IN + s(1));
    assert_eq!(o.took(), ["1 go https://www.pathofexile.com/trade"]);
    // Back in time.
    t.heard(&o, 1, News::Abroad(true), t0 + s(1000));
    t.heard(&o, 1, News::Abroad(false), t0 + s(1100));
    t.tick(&o, t0 + s(5000));
    assert_eq!(o.took(), [""; 0]);
}
#[test]
fn each_script_has_an_answer() {
    let (o, t0, said) = (Fake::default(), Instant::now(), Said::default());
    let mut t = tab(&o, 0, TRADES[0], true, t0, &said);
    let gone = |call| sites::failed(1, call, "The page is closed");
    for call in 1..=3 { t.ask(&o, read(call), t0) }
    t.heard(&o, 1, News::Answer(2, "two".into()), t0);
    assert_eq!(*said.borrow(), ["two"]);
    // Its page ended and loads again.
    t.heard(&o, 1, News::Again, t0);
    assert_eq!(said.borrow()[1..], [gone(1), gone(3)]);
    // Said already.
    t.heard(&o, 1, News::Answer(1, "one".into()), t0);
    t.ask(&o, read(4), t0);
    assert_eq!(said.borrow().len(), 3);
    t.heard(&o, 1, News::Closed, t0);
    assert_eq!(said.borrow()[3], gone(4));
}
#[test]
fn no_other_script() {
    let (o, t0, said) = (Fake::default(), Instant::now(), Said::default());
    let mut t = tab(&o, 0, TRADES[0], true, t0, &said);
    o.took();
    t.ask(&o, Ask::Run { call: 3, code: "document.cookie".into() }, t0);
    assert_eq!(*said.borrow(), [sites::failed(1, 3, "Not on this site")]);
    assert!(o.took().is_empty());
}
#[test]
fn a_sign_out_closes_it_and_it_comes_back() {
    let (o, t0, said) = (Fake::default(), Instant::now(), Said::default());
    let mut t = tab(&o, 0, TRADES[0], true, t0, &said);
    t.ask(&o, at(8, 6), t0);
    o.took();
    t.heard(&o, 1, News::Closed, t0);
    assert_eq!(o.took(), ["1 close".to_string(), format!("2 open {}", TRADES[0]), "2 show 8x6".into()]);
    // Out of sight it comes back when it is looked at.
    t.seen(&o, false, t0);
    o.took();
    t.heard(&o, 2, News::Closed, t0);
    t.tick(&o, t0 + s(9));
    assert_eq!(o.took(), ["2 close"]);
    t.seen(&o, true, t0 + s(9));
    assert_eq!(o.took(), [format!("3 open {}", TRADES[0]), "3 show 8x6".into()]);
}
#[test]
fn one_that_broke_waits_to_be_asked() {
    let (o, t0, said) = (Fake::default(), Instant::now(), Said::default());
    let mut t = tab(&o, 0, TRADES[0], true, t0, &said);
    t.ask(&o, at(8, 6), t0);
    o.took();
    t.heard(&o, 1, News::Failed, t0);
    t.heard(&o, 1, News::Closed, t0);
    assert!(said.borrow().len() == 3 && overs(&said) == 1 && said.borrow()[0].contains("did-fail-load"));
    for n in 0..60 { t.tick(&o, t0 + s(n)) }
    t.ask(&o, at(9, 6), t0);
    assert_eq!(o.took(), ["1 close"]);
    t.ask(&o, Ask::Reload, t0);
    assert_eq!(o.took(), [format!("2 open {}", TRADES[0]), "2 show 9x6".into()]);
}
