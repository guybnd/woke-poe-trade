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
mod tests;
