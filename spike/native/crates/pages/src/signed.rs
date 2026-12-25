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
use std::rc::Rc;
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
    /// A cookie of this domain can be sent to the site, or is one of its other addresses'.
    pub fn owns_cookie(&self, domain: &str) -> bool {
        let domain = domain.trim_start_matches('.').to_ascii_lowercase();
        self.0.iter().any(|o| matches!(o, Origin::Tuple(_, host, _) if { let host = host.to_string(); domain == host || domain.strip_suffix(&host).is_some_and(|sub| sub.ends_with('.')) }))
    }
    /// What the browser is asked for to clear the site's storage: `Storage.clearDataForOrigin`, one for each address.
    pub fn storage(&self) -> Vec<String> { self.0.iter().map(|o| json!({ "origin": o.ascii_serialization(), "storageTypes": "all" }).to_string()).collect() }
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
    /// The page that is there now is another site's.
    is_abroad: bool,
    /// Elsewhere for a sign-in, since then.
    since: Option<Instant>,
    chain: Chain,
    /// It was at the login page or elsewhere since the last page of the site.
    was: bool,
    /// The sites that sign-ins led to: their addresses can hold a pass.
    met: Vec<Origin>,
}
/// The address under way, with all that it is sent on to.
#[derive(Default)]
struct Chain { id: u64, /** The site's last page on it is the login page. */ by_login: Option<bool>, /** It came back from elsewhere. */ is_back: bool }
impl Flow {
    pub fn new(home: Home) -> Flow { Flow { home, at_login: false, is_abroad: false, since: None, chain: Chain::default(), was: false, met: vec![] } }
    /// The page is about to go there. `chain`: the browser's number of it, the
    /// same for each address one is sent on to.
    pub fn step(&mut self, chain: u64, url: &str, now: Instant) -> Goes {
        if chain != self.chain.id { self.chain = Chain { id: chain, ..Chain::default() } }
        if !may_show(url) { return Goes::Nowhere }
        if self.home.has(url) {
            // Back: from here on it is a page of the site as any other.
            self.chain.is_back |= self.since.take().is_some();
            let login = self.home.is_login(url);
            self.chain.by_login = Some(login);
            self.was |= login;
            return Goes::Here
        }
        if url.is_empty() || url == "about:blank" { return Goes::Here }
        self.since = self.since.filter(|s| now.duration_since(*s) < SIGN_IN);
        let from_login = self.chain.by_login.unwrap_or(self.at_login) && !self.chain.is_back;
        if !(url.to_ascii_lowercase().starts_with("https://") || self.home.is_made_up()) || !from_login && self.since.is_none() { return Goes::Away }
        self.since.get_or_insert(now);
        self.was = true;
        if let Ok(u) = Url::parse(url) && !self.met.contains(&u.origin()) { self.met.push(u.origin()) }
        Goes::Here
    }
    /// An address that is `Away`, as the tool may know it: out of a sign-in only its site.
    pub fn leaves(&self, url: &str) -> String {
        let private = self.is_abroad || self.at_login || self.chain.by_login == Some(true) || self.chain.is_back || Url::parse(url).is_ok_and(|u| self.met.contains(&u.origin()));
        if private { self.home.told(url) } else { url.into() }
    }
    /// The page is there; `new`: not the same one under another address.
    /// True: one of the site's, right after a sign-in may have gone well.
    pub fn arrived(&mut self, url: &str, new: bool) -> bool {
        (self.at_login, self.is_abroad) = (self.home.is_login(url), !self.home.has(url));
        if !new { return false }
        let past = !self.is_abroad && !self.at_login;
        if past { self.since = None }
        std::mem::replace(&mut self.was, !past) && past
    }
    /// The tool sends it somewhere itself: a sign-in under way is over.
    pub fn sent(&mut self) { (self.at_login, self.since, self.was) = (false, None, false) }
}

/// How many results a live search lists, and the newest three, in one go: Trade
/// searches' own window asks this.
pub const LIVE_ROWS: &str = "(() => { const all = document.querySelectorAll('.resultset > .row[data-id]'); const words = (r, at) => ((r.querySelector(at) || {}).innerText || '').replace(/\\s+/g, ' ').trim(); \
    return { count: all.length, latest: Array.from(all).slice(0, 3).map(r => ({ name: words(r, '.itemName'), price: words(r, '[data-field=\"price\"]') })) } })()";
/// A profile's challenges: Challenges' own page, never shown.
pub const PROFILE: &str = r#"({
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
})"#;
/// The scripts today's tools run on pathofexile.com, to the letter: how many
/// results a live search has and its newest, and a profile's challenges;
/// `they_are_todays` keeps them the same. And those of our own windows. No
/// other script runs on a page with the login.
pub const SCRIPTS: [&str; 4] = [
    "document.querySelectorAll('.resultset > .row[data-id]').length",
    r#"JSON.stringify(Array.from(document.querySelectorAll('.resultset > .row[data-id]')).slice(0, 3).map(r => ({
  name: (r.querySelector('.itemName') || {}).innerText || '',
  price: ((r.querySelector('[data-field="price"]') || {}).innerText || '').replace(/\s+/g, ' ').trim()
})))"#,
    PROFILE,
    LIVE_ROWS,
];
pub fn may_run(code: &str) -> bool { SCRIPTS.contains(&code) }

/// The page in the other browser. Dropping it closes it, also while it loads.
pub trait View {
    fn go(&self, url: &str);
    fn reload(&self);
    fn back(&self) {}
    fn forward(&self) {}
    /// Its size in the frame; none hides it.
    fn place(&self, size: Option<(i32, i32)>);
    fn run(&self, call: u64, code: &str);
    /// Until anything else is asked of it.
    fn sleep(&self);
    /// To where it was scrolled before.
    fn scroll(&self, to: [i32; 2]);
    /// The window around it moved.
    fn moved(&self) {}
}
/// Opens pages in the browser with the login.
pub trait Opener {
    fn home(&self) -> Home;
    /// `frame`: the window it goes in. Its news comes with `id` and `turn`, through `later`.
    fn open(&self, id: u64, turn: u64, frame: isize, url: &str) -> Option<Box<dyn View>>;
    /// Out of sight this long, a page the player did nothing on is closed.
    fn closes(&self) -> Duration { CLOSES }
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
    /// The words that answer a script.
    Answer(u64, String),
    /// It can be read (`dom-ready`).
    Ready,
    /// It ended by itself, and loads again.
    Again,
    /// It shows this address of the site.
    At(String),
    /// It shows another site, for a sign-in; or no longer.
    Abroad(bool),
    /// A link leads out of the site.
    Away(String),
    /// It has the keyboard, as after any click on it; or no longer.
    Held(bool),
    /// How far it was scrolled when it was sent to sleep.
    Scrolled([i32; 2]),
    /// Whether it does sleep.
    Slept(bool),
    /// It broke, or may not be opened. `Closed` follows.
    Failed,
    Closed,
}

/// Out of sight this long with nothing asked of it: it sleeps.
pub const IDLE: Duration = Duration::from_secs(5);
/// And this long, with nothing done on it since it loaded: it is closed, and
/// opened again at the same address when it is looked at. Asleep it still holds 85 MB.
pub const CLOSES: Duration = Duration::from_secs(5 * 60);
/// One the browser won't let sleep is asked again after this, then after twice as long, and so on.
const AWAKE: Duration = Duration::from_secs(30);
/// A page that can't be read after this long is taken as it is.
pub const LOAD: Duration = Duration::from_secs(60);

/// A live search, as the tool sees it (`isLiveSearch` in trade-searches/widget.ts).
fn is_live(url: &str) -> bool { Url::parse(url).is_ok_and(|u| u.path().trim_end_matches('/').ends_with("/live")) }

/// Where a `Tab` is.
pub struct Where {
    pub id: u64,
    /// Beyond any that another one of this `id` had, whose last words may still come.
    pub turns: u64,
    /// The window it goes in.
    pub frame: isize,
    /// The tools are on screen.
    pub seen: bool,
    /// Its tool is open.
    pub open: bool,
}
/// One place in a tool that shows the site. It has a page there only while the
/// tool is open, or a live search in it is being read.
pub struct Tab {
    id: u64,
    frame: isize,
    /// To the tool's page.
    say: Rc<dyn Fn(String)>,
    view: Option<Box<dyn View>>,
    /// Counts its pages: what an earlier one still says is no news.
    turn: u64,
    url: String,
    /// The tool opened a live search: its dock icon is on until it hears `OVER`.
    live: bool,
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
    /// Not sent to sleep before; and the wait after that, should it be refused.
    nap: (Instant, Duration),
    /// The player clicked on this page, so they may have typed or changed
    /// something: it says nothing of either. Any click gives it the keyboard.
    touched: bool,
    held: bool,
    scroll: Option<[i32; 2]>,
    /// It was closed to give its memory back: where it was scrolled.
    back: Option<[i32; 2]>,
    /// It loads, since then.
    loads: Option<Instant>,
    ran: Option<Instant>,
    /// Scripts with no answer yet.
    calls: Vec<u64>,
    /// At another site for a sign-in, since then.
    abroad: Option<Instant>,
    /// When it broke while it was read, the last few minutes.
    ends: Vec<Instant>,
}
impl Tab {
    pub fn new(o: &dyn Opener, at: Where, url: &str, say: Rc<dyn Fn(String)>, now: Instant) -> Tab {
        let Where { id, turns, frame, seen, open } = at;
        let mut t = Tab {
            id, frame, say, view: None, turn: turns, url: url.into(), live: is_live(url), size: None, seen, told: None, tool_open: open, broken: false, failed: false, asleep: false,
            hid: now, nap: (now, AWAKE), touched: false, held: false, scroll: None, back: None, loads: None, ran: None, calls: vec![], abroad: None, ends: vec![],
        };
        // In a closed tool a link of a page's own opens nothing, until the tool is.
        if open || t.live { t.start(o, now) }
        t
    }
    pub fn moved(&self) { if let Some(v) = &self.view { v.moved() } }
    /// The page it has: each has another number.
    pub fn page(&self) -> Option<u64> { self.view.as_ref().map(|_| self.turn) }
    /// In a closed tool nothing does, whether or not the page has said so yet.
    fn shows(&self) -> Option<(i32, i32)> { self.size.filter(|_| self.seen && self.tool_open) }
    fn start(&mut self, o: &dyn Opener, now: Instant) {
        // The old one first: never two of one place.
        self.end();
        self.turn += 1;
        (self.failed, self.broken, self.asleep, self.told, self.hid, self.loads) = (false, false, false, None, now, Some(now));
        (self.touched, self.held, self.scroll, self.nap) = (false, false, None, (now, AWAKE));
        self.view = o.open(self.id, self.turn, self.frame, &self.url);
        if self.view.is_none() { return self.fail(o) }
        if let (Some(v), Some(size)) = (&self.view, self.shows()) { v.place(Some(size)); self.told = Some(size) }
    }
    /// Lets go of its page. Whoever waits for an answer of it gets none.
    fn end(&mut self) {
        self.view = None;
        (self.loads, self.abroad) = (None, None);
        self.unanswered();
    }
    fn unanswered(&mut self) { for call in std::mem::take(&mut self.calls) { (self.say)(sites::failed(self.id, call, "The page is closed")) } }
    /// It broke, and stays so.
    fn fail(&mut self, o: &dyn Opener) {
        self.end();
        self.broken = true;
        let url = o.home().told(&self.url);
        (self.say)(sites::event(self.id, "did-fail-load", &url, "", json!({ "errorCode": -2, "isMainFrame": true })));
        (self.say)(sites::event(self.id, "did-stop-loading", &url, "", json!({})));
        self.over_if_read(o);
        // A native window's: it offers another try, and that opens a new one.
        if let Some(words) = sites::gone(self.id) { (self.say)(words) }
    }
    /// Nothing reads it from here on: the tool ends its live search, dock icon and all.
    fn over(&mut self, o: &dyn Opener) {
        (self.ran, self.live) = (None, false);
        (self.say)(sites::event(self.id, sites::OVER, &o.home().told(&self.url), "", json!({})))
    }
    fn over_if_read(&mut self, o: &dyn Opener) { if self.live || self.ran.is_some() { self.over(o) } }

    fn was_read(&self, now: Instant) -> bool { self.ran.is_some_and(|at| now.duration_since(at) < IDLE) }
    fn is_loading(&self, now: Instant) -> bool { self.loads.is_some_and(|at| now.duration_since(at) < LOAD) }
    /// A live search can't be read before it is there.
    fn is_read(&self, now: Instant) -> bool { self.was_read(now) || self.live && self.is_loading(now) }

    /// What its page asks of it; `Open` and `Shut` are the caller's.
    pub fn ask(&mut self, o: &dyn Opener, ask: Ask, now: Instant) {
        match ask {
            Ask::Go(url) => {
                (self.live, self.url, self.back) = (is_live(&url), url, None);
                if self.view.is_none() { return self.start(o, now) }
                self.go(now)
            }
            Ask::Reload => match &self.view {
                Some(v) => {
                    v.reload();
                    (self.asleep, self.loads) = (false, Some(now))
                }
                None => self.start(o, now),
            },
            Ask::Back | Ask::Forward => match &self.view {
                Some(v) => {
                    if ask == Ask::Back { v.back() } else { v.forward() }
                    self.asleep = false
                }
                // Where it was before went with the page.
                None => self.start(o, now),
            },
            Ask::Place(p) => {
                self.size = p.map(|p| (p.at[2], p.at[3]));
                self.settle(o, now);
            }
            Ask::Run { call, code } => {
                if !may_run(&code) { return (self.say)(sites::failed(self.id, call, "Not on this site")) }
                // One the tool reads again after all; one that can't be is over, and says so.
                if self.view.is_none() && !self.broken { self.start(o, now) }
                let Some(v) = &self.view else {
                    (self.say)(sites::failed(self.id, call, "The page is closed"));
                    return self.over(o)
                };
                v.run(call, &code);
                self.calls.push(call);
                (self.ran, self.asleep) = (Some(now), false)
            }
            Ask::Open(_) | Ask::Shut | Ask::Keys(_) => {}
        }
    }
    /// Its page goes to its address.
    fn go(&mut self, now: Instant) {
        if let Some(v) = &self.view { v.go(&self.url) }
        (self.asleep, self.loads, self.abroad) = (false, Some(now), None)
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
    pub fn tick(&mut self, o: &dyn Opener, now: Instant) {
        // Left at Steam for too long: a sign-in is over, and the site is back.
        if self.abroad.is_some_and(|at| now.duration_since(at) >= SIGN_IN) { self.go(now) }
        self.settle(o, now)
    }

    fn settle(&mut self, o: &dyn Opener, now: Instant) {
        let shows = self.shows();
        if shows.is_none() && self.told.is_some() { (self.hid, self.nap, self.scroll) = (now, (now, AWAKE), None) }
        if shows != self.told {
            let anew = self.told.is_none();
            self.told = shows;
            match &self.view {
                Some(v) => { self.asleep &= shows.is_none(); v.place(shows) }
                None if anew => return self.start(o, now),
                None => {}
            }
        }
        if shows.is_some() || self.is_read(now) || self.view.is_none() { return }
        if !self.tool_open {
            self.end();
            return self.over_if_read(o)
        }
        if self.may_close(o, now) {
            self.back = self.scroll.take();
            return self.end()
        }
        if !self.asleep && !self.is_loading(now) && now >= self.nap.0 && now.duration_since(self.hid) >= IDLE && let Some(v) = &self.view {
            self.asleep = true;
            v.sleep()
        }
    }
    /// Nothing on it is lost, and nothing runs: its address and where it was scrolled are all of it.
    fn may_close(&self, o: &dyn Opener, now: Instant) -> bool {
        now.duration_since(self.hid) >= o.closes() && self.scroll.is_some() && !self.touched && !self.held && self.abroad.is_none() && !self.is_loading(now)
            && !self.live && !is_live(&self.url) && !self.was_read(now) && o.home().has(&self.url) && !o.home().is_login(&self.url)
    }
    /// The address to show in the tools' own browser instead, if it leaves.
    pub fn heard(&mut self, o: &dyn Opener, turn: u64, news: News, now: Instant) -> Option<String> {
        if turn != self.turn || self.view.is_none() { return None }
        match news {
            News::Say(words) => (self.say)(words),
            News::Answer(call, words) => if let Some(i) = self.calls.iter().position(|c| *c == call) {
                self.calls.swap_remove(i);
                (self.say)(words)
            },
            News::Ready => {
                self.loads = None;
                // A new page. One that came by a click on a link still has the keyboard.
                self.touched = self.held;
                if let (Some(at), Some(v)) = (self.back.take(), &self.view) { v.scroll(at) }
                // From here on the tool has its time to begin.
                if self.live { self.ran = Some(now) }
            }
            News::Again => {
                self.loads = Some(now);
                self.unanswered()
            }
            News::At(url) => if o.home().has(&url) { self.url = url },
            News::Abroad(on) => self.abroad = on.then(|| self.abroad.unwrap_or(now)),
            News::Away(url) => return Some(url),
            News::Held(on) => { self.held = on; self.touched |= on }
            News::Scrolled(at) => if self.shows().is_none() { self.scroll = Some(at) },
            News::Slept(true) => {}
            News::Slept(false) => if std::mem::take(&mut self.asleep) { self.nap = (now + self.nap.1, self.nap.1 * 2) },
            News::Failed => self.failed = true,
            News::Closed if self.failed => {
                if !self.was_read(now) { self.fail(o); return None }
                self.ends.retain(|e| now.duration_since(*e) < Duration::from_secs(300));
                self.ends.push(now);
                if self.ends.len() <= 3 { self.start(o, now) } else { self.fail(o) }
            }
            // A sign-out closed it, and the site runs a live search only for those signed in.
            News::Closed => {
                let read = self.is_read(now);
                self.end();
                self.over_if_read(o);
                // The new one waits until all is deleted, and is a visitor's.
                if self.shows().is_some() { self.start(o, now) } else { self.broken = read }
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
    /// A native window offers another try then; today's page has its own way.
    #[test]
    fn one_that_never_opens_is_gone() {
        for id in [1, sites::OURS + 1] {
            let (o, said) = (Fake::default(), Said::default());
            o.refuses.set(true);
            let to = said.clone();
            let t = Tab::new(&o, Where { id, turns: 0, frame: 9, seen: true, open: true }, TRADES[0], Rc::new(move |w| to.borrow_mut().push(w)), Instant::now());
            assert!(t.page().is_none());
            assert_eq!(said.borrow().iter().filter_map(|w| sites::ours(w)?.1).filter(|h| *h == sites::Heard::Gone).count(), usize::from(id >= sites::OURS));
        }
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
    /// The tool can only read it from `dom-ready` on, and its icon is on before.
    #[test]
    fn a_live_search_that_never_was_there_says_so() {
        for url in TRADES {
            let t0 = Instant::now();
            let new = |shown: bool| {
                let (o, said) = (Fake::default(), Said::default());
                let mut t = tab(&o, 0, url, true, t0, &said);
                if shown { t.ask(&o, at(8, 6), t0) }
                (o, t, said)
            };
            // The tool is closed while it loads: it loads on, and then is read.
            let (o, mut t, said) = new(false);
            t.tool(&o, false, t0);
            for n in 0..20 { t.tick(&o, t0 + s(n)) }
            t.heard(&o, 1, News::Ready, t0 + s(20));
            t.tick(&o, t0 + s(24));
            assert_eq!((t.page().is_some(), overs(&said)), (true, 0));
            t.ask(&o, read(1), t0 + s(24));
            t.tick(&o, t0 + s(28));
            assert_eq!((t.page().is_some(), overs(&said)), (true, 0));
            // It never comes.
            let (o, mut t, said) = new(false);
            t.tool(&o, false, t0);
            t.tick(&o, t0 + LOAD - s(1));
            assert_eq!((t.page().is_some(), overs(&said)), (true, 0));
            t.tick(&o, t0 + LOAD);
            assert_eq!((t.page().is_some(), overs(&said)), (false, 1));
            // It may not be opened (a sign-out that isn't finished): once is enough.
            let (o, mut t, said) = new(true);
            t.heard(&o, 1, News::Failed, t0);
            t.heard(&o, 1, News::Closed, t0);
            assert_eq!((t.page().is_some(), overs(&said)), (false, 1));
            // Signed out, on screen and not.
            for shown in [true, false] {
                let (o, mut t, said) = new(shown);
                t.heard(&o, 1, News::Closed, t0);
                assert_eq!((t.page().is_some(), overs(&said)), (shown, 1));
            }
        }
        // A plain search has no icon.
        let (o, t0, said) = (Fake::default(), Instant::now(), Said::default());
        let mut t = tab(&o, 0, "https://www.pathofexile.com/trade/search/L/abc", true, t0, &said);
        t.tool(&o, false, t0);
        assert_eq!((t.page(), overs(&said)), (None, 0));
        for (url, live) in [("https://a.b/trade/x/live/", true), ("https://a.b/live?x#y", true), ("https://a.b/alive", false), ("https://a.b/?/live", false), ("", false)] { assert_eq!(is_live(url), live, "{url}") }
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
    fn one_that_is_refused_its_sleep_is_asked_again() {
        let (o, t0, said) = (Fake::default(), Instant::now(), Said::default());
        let mut t = left(&o, PLAIN[0], t0, &said);
        t.heard(&o, 1, News::Held(true), t0);
        t.seen(&o, false, t0);
        o.took();
        let mut at = vec![];
        for n in 0..600 {
            t.tick(&o, t0 + s(n));
            if !o.took().is_empty() { at.push(n); if at.len() < 4 { t.heard(&o, 1, News::Slept(false), t0 + s(n)); } else { t.heard(&o, 1, News::Slept(true), t0 + s(n)); } }
        }
        assert_eq!(at, [5, 35, 95, 215]);
        // Looked at before the answer came: that one is about nothing.
        t.seen(&o, true, t0 + s(600));
        t.heard(&o, 1, News::Slept(false), t0 + s(600));
        t.seen(&o, false, t0 + s(601));
        t.tick(&o, t0 + s(606));
        assert_eq!(o.took(), ["1 show 8x6", "1 hide", "1 sleep"]);
    }
    /// The last tool closes with the overlay still up.
    #[test]
    fn a_closed_tool_keeps_only_a_live_search() {
        for (plain, live) in PLAIN.into_iter().zip(TRADES) { for told in [true, false] {
            let (o, t0, said) = (Fake::default(), Instant::now(), Said::default());
            let mut t = left(&o, plain, t0, &said);
            t.tool(&o, false, t0);
            if told { t.seen(&o, false, t0) }
            assert_eq!(t.page(), None);
            let mut t = left(&o, live, t0, &said);
            t.tool(&o, false, t0);
            if told { t.seen(&o, false, t0) }
            for n in 0..400 { t.ask(&o, read(n), t0 + s(n)); t.tick(&o, t0 + s(n)) }
            assert_eq!(t.page(), Some(1));
            t.tick(&o, t0 + s(399) + IDLE);
            assert_eq!((t.page(), overs(&said)), (None, 1));
        } }
    }
    #[test]
    fn it_loads_before_it_sleeps() {
        let (o, t0, said) = (Fake::default(), Instant::now(), Said::default());
        let mut t = tab(&o, 0, "https://www.pathofexile.com/trade", true, t0, &said);
        t.ask(&o, at(8, 6), t0);
        t.seen(&o, false, t0);
        o.took();
        t.tick(&o, t0 + s(20));
        assert_eq!(o.took(), [""; 0]);
        t.heard(&o, 1, News::Ready, t0 + s(21));
        t.tick(&o, t0 + s(21));
        assert_eq!(o.took(), ["1 sleep"]);
        // Sent on by the tool: the same again. And one that never ends its load sleeps at last.
        t.ask(&o, Ask::Reload, t0 + s(30));
        t.tick(&o, t0 + s(30) + LOAD - s(1));
        assert_eq!(o.took(), ["1 reload"]);
        t.tick(&o, t0 + s(30) + LOAD);
        assert_eq!(o.took(), ["1 sleep"]);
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
    /// A page of a closed tool sends itself to the site.
    #[test]
    fn a_link_in_a_closed_tool_opens_nothing() {
        let (o, t0) = (Fake::default(), Instant::now());
        let new = |url| Tab::new(&o, Where { id: 1, turns: 0, frame: 9, seen: true, open: false }, url, Rc::new(|_| ()), t0);
        let mut t = new("https://www.pathofexile.com/trade");
        t.tick(&o, t0 + s(1));
        assert_eq!(o.took(), [""; 0]);
        t.tool(&o, true, t0 + s(2));
        assert_eq!(o.took(), ["1 open https://www.pathofexile.com/trade"]);
        drop(t);
        o.took();
        // Its icon is on, should the tool have asked for it.
        assert!(new(TRADES[0]).page().is_some());
    }
    /// A link out of the site and one back, quicker than a browser ends.
    #[test]
    fn an_earlier_ones_end_is_no_news() {
        let (o, t0, said) = (Fake::default(), Instant::now(), Said::default());
        let was = tab(&o, 0, TRADES[0], true, t0, &said);
        drop(was);
        let mut t = tab(&o, 1 << 20, TRADES[0], true, t0, &said);
        t.heard(&o, 1, News::Closed, t0);
        assert!(t.page().is_some());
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
    #[test]
    fn a_link_out_of_the_site_is_handed_on() {
        let (o, t0, said) = (Fake::default(), Instant::now(), Said::default());
        let mut t = tab(&o, 0, TRADES[0], true, t0, &said);
        assert_eq!(t.heard(&o, 1, News::Away("https://poedb.tw/".into()), t0), Some("https://poedb.tw/".into()));
        assert_eq!(t.heard(&o, 0, News::Away("https://poedb.tw/".into()), t0), None);
    }
}
