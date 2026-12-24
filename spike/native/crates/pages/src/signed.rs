//! pathofexile.com inside a tool: the one site that is shown by another
//! browser, the one that has the player's login. Which addresses go there, how
//! long a sign-in may lead elsewhere, which scripts may run there, and when its
//! page sleeps and ends. Nothing here is Windows' own; `windows.rs` and
//! crates/signin (`tool.rs`) do what it says.
//!
//! The login never leaves that browser. Every other site is shown by the
//! tools' own browser, which has none, whichever way a link leads.
use crate::sites::{self, Ask, may_show};
use serde_json::json;
use std::time::{Duration, Instant};
use url::{Origin, Url};

/// The site whose login it is, by its exact addresses.
#[derive(Clone)]
pub struct Home(Vec<Origin>);
impl Home {
    pub fn poe() -> Home { Home::of(&["https://www.pathofexile.com", "https://pathofexile.com"]) }
    /// Scheme, host and port, each as it is given here.
    pub fn of(all: &[&str]) -> Home { Home(all.iter().filter_map(|u| Url::parse(u).ok()).map(|u| u.origin()).collect()) }
    fn read(&self, url: &str) -> Option<Url> {
        let u = Url::parse(url).ok()?;
        // "https://www.pathofexile.com@elsewhere" is elsewhere, and the other way round is a trick too.
        (u.username().is_empty() && u.password().is_none() && self.0.contains(&u.origin())).then_some(u)
    }
    pub fn has(&self, url: &str) -> bool { self.read(url).is_some() }
    /// The address as the tool may know it: on a sign-in's way it can hold a pass, so only its site.
    pub fn told(&self, url: &str) -> String {
        if url.is_empty() || url == "about:blank" || self.has(url) && !self.is_login(url) { return url.into() }
        Url::parse(url).map(|u| format!("{}/", u.origin().ascii_serialization())).unwrap_or_default()
    }
    /// The tests' own, on this PC: it has no https.
    fn is_made_up(&self) -> bool { self.0.iter().any(|o| matches!(o, Origin::Tuple(s, url::Host::Ipv4(ip), _) if s == "http" && ip.is_loopback())) }
    fn is_login(&self, url: &str) -> bool { self.read(url).is_some_and(|u| u.path() == "/login" || u.path().starts_with("/login/")) }
}

/// Where an address belongs that a page is about to go to.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Goes { Here, /** To the tools' browser. */ Away, Nowhere }

/// A sign-in that leads elsewhere (Steam) and back may take this long.
pub const SIGN_IN: Duration = Duration::from_secs(10 * 60);

/// What the page with the login is in the middle of. Another site is only shown
/// there on the way from the site's own login page and back to it.
pub struct Flow {
    home: Home,
    /// The page that is there now is the login page.
    at_login: bool,
    /// Elsewhere for a sign-in, since then.
    since: Option<Instant>,
    /// The address under way, and whether it came by the login page or back from elsewhere.
    chain: (u64, bool, bool),
    /// It was at the login page or elsewhere since the last page of the site.
    was: bool,
}
impl Flow {
    pub fn new(home: Home) -> Flow { Flow { home, at_login: false, since: None, chain: (0, false, false), was: false } }
    /// The page is about to go there. `chain`: the browser's number of it, the
    /// same for each address one is sent on to.
    pub fn step(&mut self, chain: u64, url: &str, now: Instant) -> Goes {
        if chain != self.chain.0 { self.chain = (chain, false, false) }
        if !may_show(url) { return Goes::Nowhere }
        if self.home.has(url) {
            // Back: from here on it is a page of the site as any other.
            if self.since.take().is_some() { self.chain.2 = true }
            self.chain.1 |= self.home.is_login(url);
            return Goes::Here
        }
        if url.is_empty() || url == "about:blank" { return Goes::Here }
        self.since = self.since.filter(|s| now.duration_since(*s) < SIGN_IN);
        let from_login = (self.at_login || self.chain.1) && !self.chain.2;
        if !(url.to_ascii_lowercase().starts_with("https://") || self.home.is_made_up()) || !from_login && self.since.is_none() { return Goes::Away }
        self.since.get_or_insert(now);
        Goes::Here
    }
    /// The page is there. True: one of the site's, right after a sign-in may have gone well.
    pub fn arrived(&mut self, url: &str) -> bool {
        self.at_login = self.home.is_login(url);
        let past = self.home.has(url) && !self.at_login;
        if past { self.since = None }
        std::mem::replace(&mut self.was, !past) && past
    }
    /// The tool sends it somewhere itself: a sign-in under way is over.
    pub fn sent(&mut self) { (self.at_login, self.since, self.was) = (false, None, false) }
}

/// The scripts today's tools run on pathofexile.com, to the letter: how many
/// results a live search has and its newest, and a profile's challenges. No
/// other script runs on a page with the login. `they_are_todays` keeps them the same.
pub const SCRIPTS: [&str; 3] = [
    "document.querySelectorAll('.resultset > .row[data-id]').length",
    r#"JSON.stringify(Array.from(document.querySelectorAll('.resultset > .row[data-id]')).slice(0, 3).map(r => ({
  name: (r.querySelector('.itemName') || {}).innerText || '',
  price: ((r.querySelector('[data-field="price"]') || {}).innerText || '').replace(/\s+/g, ' ').trim()
})))"#,
    r#"({
  rows: Array.from(document.querySelectorAll('.achievement')).map((a) => {
    const name = a.querySelector('h2:not(.completion-detail)');
    const count = /(\d+)\s*\/\s*(\d+)/.exec(a.querySelector('.completion-detail')?.textContent ?? '');
    return {
      name: name ? name.textContent.trim() : '',
      have: count ? Number(count[1]) : null,
      need: count ? Number(count[2]) : null,
      done: !a.classList.contains('incomplete')
    };
  }),
  notFound: /Resource Not Found/.test(document.body.innerText)
})"#,
];
pub fn may_run(code: &str) -> bool { SCRIPTS.contains(&code) }

/// The page in the other browser. Dropping it closes it, also while it loads.
pub trait View {
    fn go(&self, url: &str);
    fn reload(&self);
    /// Its size in the frame; none hides it.
    fn place(&self, size: Option<(i32, i32)>);
    fn run(&self, call: u64, code: &str);
    /// Until anything else is asked of it.
    fn sleep(&self);
    /// The window around it moved.
    fn moved(&self) {}
}
/// Opens pages in the browser with the login.
pub trait Opener {
    fn home(&self) -> Home;
    /// `frame`: the window it goes in. Its news comes with `id` and `turn`, through `later`.
    fn open(&self, id: u64, turn: u64, frame: isize, url: &str) -> Option<Box<dyn View>>;
    /// Runs it on this thread, after what is under way.
    fn later(&self, what: Box<dyn FnOnce() + Send>);
}
/// With no login to be had at all: every site is shown by the tools' browser.
pub struct Never;
impl Opener for Never {
    fn home(&self) -> Home { Home(vec![]) }
    fn open(&self, _: u64, _: u64, _: isize, _: &str) -> Option<Box<dyn View>> { None }
    fn later(&self, _: Box<dyn FnOnce() + Send>) {}
}
/// What a page says, on the tools' thread.
#[derive(Clone, Debug, PartialEq)]
pub enum News {
    /// Words for the tool.
    Say(String),
    /// It shows this address of the site.
    At(String),
    /// A link leads out of the site.
    Away(String),
    /// It broke, or may not be opened. `Closed` follows.
    Failed,
    Closed,
}

/// Out of sight this long with nothing asked of it: it sleeps.
pub const IDLE: Duration = Duration::from_secs(5);

/// One place in a tool that shows the site. It has a page there only while the
/// tool is open, or a live search in it is being read.
pub struct Tab {
    id: u64,
    frame: isize,
    view: Option<Box<dyn View>>,
    /// Counts its pages: what an earlier one still says is no news.
    turn: u64,
    url: String,
    /// Its place in the tool; and whether the tools are on screen at all.
    size: Option<(i32, i32)>,
    seen: bool,
    /// As the view was last told.
    told: Option<(i32, i32)>,
    tool_open: bool,
    /// It broke: not opened again until the tool asks for it or shows it anew.
    broken: bool,
    failed: bool,
    asleep: bool,
    hid: Instant,
    ran: Option<Instant>,
    /// When it broke while it was read, the last few minutes.
    ends: Vec<Instant>,
}
impl Tab {
    /// `turns`: beyond any that another one of this `id` had, whose last words may still come.
    pub fn new(o: &dyn Opener, id: u64, turns: u64, frame: isize, url: &str, seen: bool, now: Instant) -> Tab {
        let mut t = Tab { id, frame, view: None, turn: turns, url: url.into(), size: None, seen, told: None, tool_open: true, broken: false, failed: false, asleep: false, hid: now, ran: None, ends: vec![] };
        t.start(o, now);
        t
    }
    pub fn moved(&self) { if let Some(v) = &self.view { v.moved() } }
    pub fn has_page(&self) -> bool { self.view.is_some() }
    fn shows(&self) -> Option<(i32, i32)> { self.size.filter(|_| self.seen) }
    fn start(&mut self, o: &dyn Opener, now: Instant) {
        // The old one first: never two of one place.
        self.view = None;
        self.turn += 1;
        (self.failed, self.broken, self.asleep, self.told, self.hid) = (false, false, false, None, now);
        self.view = o.open(self.id, self.turn, self.frame, &self.url);
        self.broken = self.view.is_none();
        if let (Some(v), Some(size)) = (&self.view, self.shows()) { v.place(Some(size)); self.told = Some(size) }
    }
    fn is_read(&self, now: Instant) -> bool { self.ran.is_some_and(|at| now.duration_since(at) < IDLE) }

    /// What its page asks of it; `Open` and `Shut` are the caller's.
    pub fn ask(&mut self, o: &dyn Opener, ask: Ask, now: Instant, say: &dyn Fn(String)) {
        match ask {
            Ask::Go(url) => {
                self.url = url;
                match &self.view { Some(v) => { self.asleep = false; v.go(&self.url) } None => self.start(o, now) }
            }
            Ask::Reload => match &self.view { Some(v) => { self.asleep = false; v.reload() } None => self.start(o, now) },
            Ask::Place(p) => {
                self.size = p.map(|p| (p.at[2], p.at[3]));
                self.settle(o, now);
            }
            Ask::Run { call, code } => {
                if !may_run(&code) { return say(sites::failed(self.id, call, "Not on this site")) }
                // One the tool reads again after all; one that can't be is over, and says so.
                if self.view.is_none() && !self.broken { self.start(o, now) }
                let Some(v) = &self.view else {
                    say(sites::failed(self.id, call, "The page is closed"));
                    return self.over(say)
                };
                (self.ran, self.asleep) = (Some(now), false);
                v.run(call, &code)
            }
            Ask::Open(_) | Ask::Shut => {}
        }
    }
    /// The tools are on screen, or away.
    pub fn seen(&mut self, o: &dyn Opener, on: bool, now: Instant) { self.seen = on; self.settle(o, now) }
    /// Its tool was opened, or closed.
    pub fn tool(&mut self, o: &dyn Opener, open: bool, now: Instant) {
        let opened = !std::mem::replace(&mut self.tool_open, open) && open;
        if opened && self.view.is_none() && !self.broken { self.start(o, now) }
        self.settle(o, now)
    }
    /// Every second or so.
    pub fn tick(&mut self, o: &dyn Opener, now: Instant) { self.settle(o, now) }

    fn settle(&mut self, o: &dyn Opener, now: Instant) {
        let shows = self.shows();
        if shows.is_none() && self.told.is_some() { self.hid = now }
        if shows != self.told {
            let anew = self.told.is_none();
            self.told = shows;
            match &self.view {
                Some(v) => { self.asleep &= shows.is_none(); v.place(shows) }
                None if anew => return self.start(o, now),
                None => {}
            }
        }
        if shows.is_some() || self.is_read(now) { return }
        if !self.tool_open { self.view = None; return }
        if !self.asleep && now.duration_since(self.hid) >= IDLE && let Some(v) = &self.view {
            self.asleep = true;
            v.sleep()
        }
    }
    /// Nothing reads it from here on: the tool ends its live search, dock icon and all.
    fn over(&mut self, say: &dyn Fn(String)) {
        self.ran = None;
        say(sites::event(self.id, sites::OVER, &self.url, "", json!({})))
    }
    /// The address to show in the tools' own browser instead, if it leaves.
    pub fn heard(&mut self, o: &dyn Opener, turn: u64, news: News, now: Instant, say: &dyn Fn(String)) -> Option<String> {
        if turn != self.turn || self.view.is_none() { return None }
        match news {
            News::Say(words) => say(words),
            News::At(url) => if o.home().has(&url) { self.url = url },
            News::Away(url) => return Some(url),
            News::Failed => self.failed = true,
            News::Closed => {
                self.view = None;
                if self.failed && self.is_read(now) {
                    self.ends.retain(|e| now.duration_since(*e) < Duration::from_secs(300));
                    self.ends.push(now);
                    if self.ends.len() <= 3 { self.start(o, now) } else { self.broken = true }
                    if self.broken { self.over(say) }
                } else if self.failed {
                    self.broken = true;
                    say(sites::event(self.id, "did-fail-load", &self.url, "", json!({ "errorCode": -2, "isMainFrame": true })));
                    say(sites::event(self.id, "did-stop-loading", &self.url, "", json!({})));
                } else if self.is_read(now) {
                    // A sign-out closed it, and the site runs a live search only for those signed in.
                    self.broken = true;
                    self.over(say)
                } else if self.shows().is_some() {
                    // The new one waits until all is deleted, and is a visitor's.
                    self.start(o, now)
                }
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sites::Placed;
    use std::cell::RefCell;
    use std::rc::Rc;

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
            if *goes == Goes::Here { f.arrived(url); }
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
        f.arrived(TRADES[0]);
        assert_eq!((f.step(2, "https://www.pathofexile.com/login/steam", now), f.step(2, STEAM, now)), (Goes::Here, Goes::Here));
        assert!(!f.arrived(STEAM));
        // Back by the login page, and from there sent on to a stranger: that's no sign-in.
        assert_eq!((f.step(3, "https://www.pathofexile.com/login/steam/back", now), f.step(3, "https://evil.example/", now)), (Goes::Here, Goes::Away));
        // The site's own page at last: now there may be a new login.
        assert_eq!(f.step(4, TRADES[0], now), Goes::Here);
        assert!(f.arrived(TRADES[0]));
        assert!(!f.arrived(TRADES[0]));
        // An address by the login page that never arrived opens nothing later.
        assert_eq!((f.step(5, LOGIN, now), f.step(6, STEAM, now)), (Goes::Here, Goes::Away));
        // Signed in with the site's own form.
        f.arrived(LOGIN);
        assert!(f.arrived("https://www.pathofexile.com/my-account"));
        // A look at the login page from the tool, without a sign-in.
        f.arrived(LOGIN);
        f.sent();
        assert!(!f.arrived(TRADES[1]));
    }

    #[test]
    fn they_are_todays() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../renderer/src/web/woke");
        let read = |f: &str| std::fs::read_to_string(root.join(f)).unwrap().replace('\r', "");
        // As the page has it: in these the only escape is a backslash.
        let script = |text: &str, name: &str, quote: char| text.split_once(&format!("const {name} = {quote}")).unwrap().1.split(quote).next().unwrap().replace("\\\\", "\\");
        let trade = read("trade-searches/WidgetTradeSearches.vue");
        assert_eq!(script(&trade, "ROWS_JS", '"'), SCRIPTS[0]);
        assert_eq!(script(&trade, "LATEST_JS", '`'), SCRIPTS[1]);
        assert_eq!(script(&read("challenges/widget.ts"), "READ_PROFILE_JS", '`'), SCRIPTS[2]);
        for no in ["document.cookie", "", "document.querySelectorAll('.resultset > .row[data-id]').length;fetch('/my-account')"] { assert!(!may_run(no)) }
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
    fn mute(_: String) {}
    fn s(n: u64) -> Duration { Duration::from_secs(n) }

    #[test]
    fn a_search_left_for_the_game_is_as_it_was() {
        for url in TRADES {
            let (o, t0) = (Fake::default(), Instant::now());
            let mut t = Tab::new(&o, 1, 0, 9, url, true, t0);
            t.ask(&o, at(800, 600), t0, &mute);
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
            t.ask(&o, Ask::Place(None), t0 + s(700), &mute);
            t.tick(&o, t0 + s(705));
            t.ask(&o, at(700, 600), t0 + s(706), &mute);
            assert_eq!(o.took(), ["1 hide", "1 sleep", "1 show 700x600"]);
        }
    }
    #[test]
    fn closed_with_its_tool() {
        let (o, t0) = (Fake::default(), Instant::now());
        let mut t = Tab::new(&o, 1, 0, 9, TRADES[0], true, t0);
        t.ask(&o, at(8, 6), t0, &mute);
        t.heard(&o, 1, News::At("https://www.pathofexile.com/trade/search/L/new".into()), t0, &mute);
        o.took();
        // The word that the tool is shut can come before the page has hidden it, or after.
        t.tool(&o, false, t0);
        assert_eq!(o.took(), [""; 0]);
        t.ask(&o, Ask::Place(None), t0, &mute);
        assert_eq!(o.took(), ["1 hide", "1 close"]);
        assert!(!t.has_page());
        t.tick(&o, t0 + s(9));
        // What it still said on its way out is no news.
        assert_eq!(t.heard(&o, 1, News::Closed, t0, &|w| panic!("{w}")), None);
        assert_eq!(o.took(), [""; 0]);
        // Opened again: at the address it was left on, once.
        t.tool(&o, true, t0 + s(20));
        t.ask(&o, at(8, 6), t0 + s(20), &mute);
        assert_eq!(o.took(), ["2 open https://www.pathofexile.com/trade/search/L/new", "2 show 8x6"]);
        // Or the page is there first.
        t.ask(&o, Ask::Place(None), t0 + s(30), &mute);
        t.tool(&o, false, t0 + s(30));
        t.ask(&o, at(8, 6), t0 + s(40), &mute);
        t.tool(&o, true, t0 + s(40));
        assert_eq!(o.took(), ["2 hide", "2 close", "3 open https://www.pathofexile.com/trade/search/L/new", "3 show 8x6"]);
        // Gone from the tool, also while it loads.
        drop(t);
        assert_eq!(o.took(), ["3 close"]);
    }
    #[test]
    fn a_live_search_is_read_on() {
        let (o, t0) = (Fake::default(), Instant::now());
        let mut t = Tab::new(&o, 1, 0, 9, TRADES[1], true, t0);
        t.ask(&o, at(8, 6), t0, &mute);
        t.ask(&o, Ask::Place(None), t0, &mute);
        o.took();
        let poll = |t: &mut Tab, from: u64, to: u64| for n in from..to {
            t.ask(&o, Ask::Run { call: n, code: SCRIPTS[0].into() }, t0 + s(n), &mute);
            t.tick(&o, t0 + s(n));
        };
        poll(&mut t, 0, 60);
        t.tool(&o, false, t0 + s(60));
        poll(&mut t, 60, 120);
        assert!(o.took().iter().all(|w| w.contains(" run ")));
        // No longer read: gone with its tool.
        t.tick(&o, t0 + s(123));
        assert!(t.has_page());
        t.tick(&o, t0 + s(124));
        assert_eq!(o.took(), ["1 close"]);
        // Read again after all, as after a stop of the tools' own page.
        poll(&mut t, 200, 201);
        assert_eq!(o.took(), [format!("2 open {}", TRADES[1]), "2 run 200".into()]);
    }
    /// The dock icon is on for as long as the tool believes its live search runs.
    #[test]
    fn a_live_search_that_is_gone_says_so() {
        for tool_open in [true, false] {
            let live = |o: &Fake, t0| {
                let mut t = Tab::new(o, 1, 0, 9, TRADES[0], false, t0);
                t.ask(o, Ask::Run { call: 1, code: SCRIPTS[0].into() }, t0, &mute);
                t.tool(o, tool_open, t0);
                o.took();
                t
            };
            let (t0, said) = (Instant::now(), RefCell::new(vec![]));
            let say = |w: String| said.borrow_mut().push(w);
            let overs = || said.borrow().iter().filter(|w| w.contains(sites::OVER)).count();
            // Signed out: it stops, and isn't opened again.
            let o = Fake::default();
            let mut t = live(&o, t0);
            t.heard(&o, 1, News::Closed, t0, &say);
            for n in 0..60 { t.tick(&o, t0 + s(n)) }
            assert_eq!((o.took(), overs()), (vec!["1 close".to_string()], 1));
            // Should the tool read on, it hears it again.
            t.ask(&o, Ask::Run { call: 2, code: SCRIPTS[0].into() }, t0, &say);
            assert_eq!((o.took().len(), overs()), (0, 2));
            // Crashed: it runs on in a new page, but not for ever.
            said.borrow_mut().clear();
            let mut t = live(&o, t0);
            for turn in 1..=4 {
                assert_eq!(overs(), 0);
                t.ask(&o, Ask::Run { call: 9, code: SCRIPTS[0].into() }, t0, &say);
                t.heard(&o, turn, News::Failed, t0, &say);
                t.heard(&o, turn, News::Closed, t0, &say);
                assert_eq!(t.has_page(), turn < 4);
            }
            assert_eq!(overs(), 1);
            // It can't be opened at all.
            drop(t);
            said.borrow_mut().clear();
            o.refuses.set(true);
            let mut t = Tab::new(&o, 1, 0, 9, TRADES[0], false, t0);
            t.ask(&o, Ask::Run { call: 1, code: SCRIPTS[0].into() }, t0, &say);
            assert_eq!(overs(), 1);
            drop(t);
        }
    }
    /// A link out of the site and one back, quicker than a browser ends.
    #[test]
    fn an_earlier_ones_end_is_no_news() {
        let (o, t0) = (Fake::default(), Instant::now());
        let was = Tab::new(&o, 1, 0, 9, TRADES[0], true, t0);
        drop(was);
        let mut t = Tab::new(&o, 1, 1 << 20, 9, TRADES[0], true, t0);
        t.heard(&o, 1, News::Closed, t0, &|w| panic!("{w}"));
        assert!(t.has_page());
    }
    #[test]
    fn no_other_script() {
        let (o, t0) = (Fake::default(), Instant::now());
        let mut t = Tab::new(&o, 1, 0, 9, TRADES[0], true, t0);
        o.took();
        let said = RefCell::new(String::new());
        t.ask(&o, Ask::Run { call: 3, code: "document.cookie".into() }, t0, &|w| *said.borrow_mut() = w);
        assert_eq!(*said.borrow(), sites::failed(1, 3, "Not on this site"));
        assert!(o.took().is_empty());
    }
    #[test]
    fn a_sign_out_closes_it_and_it_comes_back() {
        let (o, t0) = (Fake::default(), Instant::now());
        let mut t = Tab::new(&o, 1, 0, 9, TRADES[0], true, t0);
        t.ask(&o, at(8, 6), t0, &mute);
        o.took();
        t.heard(&o, 1, News::Closed, t0, &|w| panic!("{w}"));
        assert_eq!(o.took(), ["1 close".to_string(), format!("2 open {}", TRADES[0]), "2 show 8x6".into()]);
        // Out of sight it comes back when it is looked at.
        t.seen(&o, false, t0);
        o.took();
        t.heard(&o, 2, News::Closed, t0, &mute);
        t.tick(&o, t0 + s(9));
        assert_eq!(o.took(), ["2 close"]);
        t.seen(&o, true, t0 + s(9));
        assert_eq!(o.took(), [format!("3 open {}", TRADES[0]), "3 show 8x6".into()]);
    }
    #[test]
    fn one_that_broke_waits_to_be_asked() {
        let (o, t0) = (Fake::default(), Instant::now());
        let mut t = Tab::new(&o, 1, 0, 9, TRADES[0], true, t0);
        t.ask(&o, at(8, 6), t0, &mute);
        o.took();
        let said = RefCell::new(vec![]);
        let say = |w: String| said.borrow_mut().push(w);
        t.heard(&o, 1, News::Failed, t0, &say);
        t.heard(&o, 1, News::Closed, t0, &say);
        assert!(said.borrow().len() == 2 && said.borrow()[0].contains("did-fail-load"));
        for n in 0..60 { t.tick(&o, t0 + s(n)) }
        t.ask(&o, at(9, 6), t0, &mute);
        assert_eq!(o.took(), ["1 close"]);
        t.ask(&o, Ask::Reload, t0, &mute);
        assert_eq!(o.took(), [format!("2 open {}", TRADES[0]), "2 show 9x6".into()]);
    }
    #[test]
    fn a_link_out_of_the_site_is_handed_on() {
        let (o, t0) = (Fake::default(), Instant::now());
        let mut t = Tab::new(&o, 1, 0, 9, TRADES[0], true, t0);
        assert_eq!(t.heard(&o, 1, News::Away("https://poedb.tw/".into()), t0, &mute), Some("https://poedb.tw/".into()));
        assert_eq!(t.heard(&o, 0, News::Away("https://poedb.tw/".into()), t0, &mute), None);
    }
}
