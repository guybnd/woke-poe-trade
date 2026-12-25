//! The one pathofexile.com login of the app, for everything that needs it in
//! both games: trade searches, travel, stash, sales and your character.
//!
//! It keeps the login, opens the window to sign in, forgets it, and notices
//! when the site has ended it. Everyone else gets a connection
//! ([`Signin::transport`]) whose calls carry the login, and never the login
//! itself. See README.md for how to connect it.
//!
//! Two rules hold it together:
//! - A new login only counts once the site's account page has said whose it is.
//!   It is asked beside the app's own calls, so those never carry a visitor's.
//! - No other answer changes the login. One that looks like an ended login is
//!   a reason to ask the account page about the login held at that moment.
mod ask;
mod disk;
mod once;
pub mod start;
#[cfg(windows)]
pub mod tool;
#[cfg(windows)]
mod win;

pub use disk::{Cipher, Disk, FILES, Files, Gone};
#[cfg(windows)]
pub use win::{CIPHER, Page, pc};

use once::{Finally, Once, lock};
use std::io;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::SeqCst};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, Weak};
use std::time::{Duration, Instant};
use woke_net::cookies::{Jar, Secret};
use woke_net::http::{Request, Response, Transport};
use woke_net::session::Account;
use woke_background::Background;

/// A sign-out that couldn't delete everything.
pub const FINISHES_LATER: &str = "You're signed out, but a file of the login is still in use. The app deletes it at its next start.";
/// Said in the log.
pub const NO_BROWSER: &str = "This start has saved answers, so no browser opens on pathofexile.com.";
/// Nor could it be written down for the next start.
pub const NOT_DELETED: &str = "You're signed out for now, but the login couldn't be deleted from this PC. If the next start signs you in, sign out again.";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Status {
    Out,
    /// A login is kept; the site hasn't said yet whose.
    Kept,
    In(String),
    /// The site has ended it. The player has to sign in again.
    Expired,
}

fn aside(run: impl FnOnce() + Send + 'static) { std::thread::Builder::new().name("sign-in".into()).spawn(run).expect("a thread"); }

impl Status {
    /// What to tell the player, if anything.
    pub fn note(&self) -> Option<&'static str> {
        (*self == Status::Expired).then_some("Your pathofexile.com login has ended. Sign in again.")
    }
    /// Signed in, as far as we know.
    pub fn is_in(&self) -> bool { matches!(self, Status::Kept | Status::In(_)) }
}

/// How a sign-in ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ended {
    /// The login was good: no window was needed.
    Already(String),
    Done(String),
    /// Signed in, though the site never told us the name.
    Unsure,
    /// The player closed it, or it was called off.
    Closed,
    Failed(String),
}

/// Told on the service's own threads: pass it on, and don't wait for a sign-in here.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    /// `status` has something new to say.
    Changed,
    /// The sign-in window opened: the app's own, so having it in front puts nothing away.
    Window(isize),
    /// Words for the player: something they asked for isn't done yet.
    Note(&'static str),
    /// For the app's log. Never holds a login.
    Log(String),
}

/// What the sign-in window says. Not `Debug`: a login must not end up in a log.
pub enum Seen {
    Opened(isize),
    /// The site's cookie, after a page of the site loaded. It may be a visitor's.
    Login(String),
    /// The account page opened, which a visitor is sent away from.
    Account,
    Failed(String),
    Closed,
}
pub type Heard = Box<dyn FnMut(Seen) + Send>;

/// An open sign-in window. Dropping it closes it.
pub trait Window: Send + Sync {
    fn focus(&self);
    fn close(&self);
}
pub type Open = Box<dyn Fn(Heard) -> io::Result<Box<dyn Window>> + Send + Sync>;

#[derive(Clone, Copy)]
pub struct Times {
    /// Until the site is asked again about a cookie it said nothing of.
    pub again: Duration,
    /// A sign-in window left open this long is closed.
    pub patience: Duration,
    /// An answer this young needs no new one.
    pub fresh: Duration,
    /// Between two questions an answer led to; the player's own aren't held back.
    pub gap: Duration,
    /// The same, where the site only gave another cookie.
    pub offer_gap: Duration,
}
impl Default for Times {
    fn default() -> Times {
        let s = Duration::from_secs;
        Times { again: s(3), patience: s(30 * 60), fresh: s(30), gap: s(30), offer_gap: s(600) }
    }
}

pub struct Parts {
    pub disk: Disk,
    /// None: a test's start with saved answers, where no browser opens on the site.
    pub open: Option<Open>,
    /// The app's calls go over `main`, questions about a login over `probe`:
    /// two connections with cookies of their own.
    pub main: Arc<dyn Transport>,
    pub probe: Arc<dyn Transport>,
    pub times: Times,
    pub hear: Box<dyn Fn(Event) + Send + Sync>,
}

type Flight = Arc<Once<()>>;

struct Core {
    status: Status,
    /// Counts the logins held. What was found out about an older one is no news.
    turn: u64,
    /// When the site last said whose it is.
    known: Option<Instant>,
    asked: Option<Instant>,
    offered: Option<Instant>,
    /// A cookie the site gave in place of the one held, and hasn't said more of yet.
    spare: Option<Secret>,
    /// The question under way, and the turn it is about.
    flight: Option<(u64, Flight)>,
    attempt: Option<Arc<Attempt>>,
    wiping: bool,
    /// Counts the sign-outs. A page from before one has no say after it.
    outs: u64,
    /// A sign-out left something behind, also where that couldn't be written down.
    left: bool,
}

struct Attempt { stop: AtomicBool, /** The player closed the window. */ gone: AtomicBool, tell: Mutex<Sender<Option<Seen>>>, window: Mutex<Option<Box<dyn Window>>>, done: Once<Ended> }
impl Attempt {
    fn is_stopped(&self) -> bool { self.stop.load(SeqCst) }
    fn stop(&self) {
        self.stop.store(true, SeqCst);
        let _ = lock(&self.tell).send(None);
        // At once, also while the site keeps us waiting for an answer.
        let window = lock(&self.window).take();
        if let Some(w) = window { w.close() }
        self.done.set(Ended::Closed);
    }
}

struct Inner { /** Held while `login.bin` is written or deleted, and taken before `core`: a window's thread may wait for that one, so it is never held for the disk. */ files: Mutex<()>, parts: Parts, core: Mutex<Core>, wiped: Condvar, /** One question at a time; until when the site wants none. */ probe: Mutex<Option<Instant>>, followers: Mutex<Followers> }

/// Who is told what the login is, one after another on a thread of their own:
/// two told at once could end with the older news.
#[derive(Default)]
struct Followers { all: Vec<Weak<Background>>, wake: Option<Sender<()>> }

/// The handle; clones are the same login.
#[derive(Clone)]
pub struct Signin(Arc<Inner>);

impl Signin {
    /// Takes up the kept login. Asks the site nothing.
    pub fn new(parts: Parts) -> Signin {
        let core = Core { status: Status::Out, turn: 0, known: None, asked: None, offered: None, spare: None, flight: None, attempt: None, wiping: false, outs: 0, left: false };
        let me = Signin(Arc::new(Inner { files: Mutex::default(), parts, core: Mutex::new(core), wiped: Condvar::new(), probe: Mutex::default(), followers: Mutex::default() }));
        if me.0.parts.disk.is_unfinished() {
            lock(&me.0.core).wiping = true;
            let it = me.0.clone();
            crate::aside(move || { match it.finish_forgetting() { Ok(None) => {} Ok(Some(left)) => { it.later(&left); } Err(e) => { it.unfinished(&e); } } });
        } else {
            me.0.take_up(&mut lock(&me.0.core));
            if me.0.parts.disk.has_asides() {
                let it = me.0.clone();
                crate::aside(move || if let Err(e) = it.parts.disk.clear_asides() { it.log(format!("left of a sign-out: {e}")) });
            }
            if me.status() == Status::Out && me.0.parts.disk.has_file() { me.0.log("the kept login can't be read".into()) }
        }
        me
    }

    /// Held by a player who doesn't exist, for a test's start with saved answers: no site has this
    /// login, and it isn't written down.
    pub fn made_up(self, name: &str) -> Signin {
        if let Some(login) = Secret::new("made-up") { self.0.hold(&mut lock(&self.0.core), &login, Some(name.into())) }
        self
    }

    pub fn status(&self) -> Status { lock(&self.0.core).status.clone() }
    pub fn is_signing_in(&self) -> bool { lock(&self.0.core).attempt.is_some() }

    /// The connection for everything in the app: its calls carry the login.
    pub fn transport(&self) -> Arc<dyn Transport> { Arc::new(Shared(self.0.clone())) }

    /// Asks the site whose the login is, and waits for the answer. No answer
    /// (offline, busy, a check by Cloudflare) leaves what we knew.
    pub fn check(&self) -> Status { self.0.check() }

    /// False only when the site has said so: for a caller that was turned
    /// away, to tell an ended login from a private profile. May ask the site.
    pub fn is_good(&self) -> bool {
        {
            let core = lock(&self.0.core);
            if !core.status.is_in() { return false }
            if core.known.is_some_and(|at| at.elapsed() < self.0.parts.times.fresh) { return true }
        }
        self.0.check().is_in()
    }

    /// Opens the window unless the login is good, and waits for the player.
    /// Asked twice, both wait for the one window. Can take half an hour: from
    /// a window's thread, use `start`.
    pub fn sign_in(&self) -> Ended {
        loop {
            let (a, late) = self.0.attempt();
            let how = a.done.wait();
            if !(late && how == Ended::Closed) { return how }
        }
    }
    /// The same, with the result told on another thread.
    pub fn start(&self, then: impl FnOnce(Ended) + Send + 'static) {
        let me = self.clone();
        crate::aside(move || then(me.sign_in()));
    }
    /// Tells it what the login is, now and at every change for as long as it
    /// lives: a sign-in from a price check is one for Net worth too, and the
    /// pages hear of it through its events. Waits for nothing.
    pub fn follow(&self, background: &Arc<Background>) {
        let mut f = lock(&self.0.followers);
        f.all.retain(|b| b.strong_count() > 0);
        f.all.push(Arc::downgrade(background));
        if f.wake.is_none() {
            let (wake, woken) = channel();
            let me = Arc::downgrade(&self.0);
            let run = move || while woken.recv().is_ok() {
                while woken.try_recv().is_ok() {}
                let Some(me) = me.upgrade().map(Signin) else { return };
                let all: Vec<_> = lock(&me.0.followers).all.iter().filter_map(Weak::upgrade).collect();
                for b in &all {
                    // One that breaks keeps the news from no other, nor the next news.
                    if std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| me.tell(b))).is_err() { me.0.log("the login's news broke off".into()) }
                }
            };
            match std::thread::Builder::new().name("login news".into()).spawn(run) {
                Ok(_) => f.wake = Some(wake),
                Err(e) => return self.0.log(format!("nobody is told of the login: {e}")),
            }
        }
        if let Some(w) = &f.wake { let _ = w.send(()); }
    }
    /// The same once, on this thread. Not from `hear` itself.
    pub fn tell(&self, background: &Background) {
        use woke_background::LoginNow;
        match self.status() {
            Status::In(name) => background.login_now(LoginNow::In(&name)),
            Status::Expired => background.login_now(LoginNow::Ended),
            Status::Out => background.login_now(LoginNow::Out),
            Status::Kept => background.login_now(LoginNow::Kept),
        }
    }

    /// For a window with the site in it, on the folder the login is in.
    pub fn pass(&self) -> Pass { Pass { login: self.0.clone(), outs: Arc::default() } }

    /// Calls off a sign-in under way.
    pub fn close(&self) {
        // Taken out, so that the next sign-in is a new one.
        let attempt = lock(&self.0.core).attempt.take();
        if let Some(a) = attempt { a.stop() }
    }

    /// Forgets the login: here, in its file, and in the browser's folder, whose
    /// windows (the trade site's too) are closed. No call carries it from the
    /// moment this starts. The browser can take seconds: not for a window's
    /// thread. An error: something is left, and the next start finishes it.
    pub fn sign_out(&self) -> Result<(), String> {
        let me = &*self.0;
        let attempt = {
            let mut core = me.settled(lock(&me.core));
            core.wiping = true;
            core.outs += 1;
            me.drop_login(&mut core);
            core.attempt.take()
        };
        me.forget_file();
        if let Some(a) = attempt { a.stop() }
        me.hear(Event::Changed);
        match me.finish_forgetting() {
            Ok(None) => Ok(()),
            Ok(Some(left)) => Err(me.later(&left).into()),
            Err(e) => Err(me.unfinished(&e).into()),
        }
    }
}

impl Inner {
    fn wake(&self) { if let Some(w) = &lock(&self.followers).wake { let _ = w.send(()); } }
    fn hear(&self, e: Event) {
        if e == Event::Changed { self.wake() }
        (self.parts.hear)(e)
    }
    fn log(&self, line: String) { self.hear(Event::Log(line)) }
    fn give(&self, login: Option<&Secret>) {
        if let Some(jar) = self.parts.main.jar() { jar.set_session(login) }
    }
    /// Once no sign-out is under way.
    fn settled<'a>(&self, core: MutexGuard<'a, Core>) -> MutexGuard<'a, Core> {
        self.wiped.wait_while(core, |c| c.wiping).unwrap_or_else(|e| e.into_inner())
    }

    fn hold(&self, core: &mut Core, login: &Secret, name: Option<String>) {
        core.turn += 1;
        (core.asked, core.offered, core.spare) = (None, None, None);
        core.known = name.is_some().then(Instant::now);
        core.status = name.map_or(Status::Kept, Status::In);
        self.give(Some(login));
    }
    fn take_up(&self, core: &mut Core) {
        if let Some(kept) = self.parts.disk.load().and_then(Secret::new) { self.hold(core, &kept, None) }
    }
    /// Keeps a login just held for the next start. `turn` is its own: one that
    /// was signed out or replaced since isn't written. A sign-out that comes
    /// during the writing waits for it, and then deletes what it wrote.
    fn keep(&self, turn: u64, login: &Secret) {
        let _files = lock(&self.files);
        if lock(&self.core).turn != turn { return }
        let disk = &self.parts.disk;
        if let Err(e) = disk.save(login.expose()).and_then(|_| disk.end_forgetting()) { self.log(format!("the login isn't kept: {e}")) }
    }

    // ---- signing out ----

    fn drop_login(&self, core: &mut Core) {
        core.turn += 1;
        (core.status, core.known, core.asked, core.offered, core.spare) = (Status::Out, None, None, None, None);
        self.give(None);
    }
    /// Quick, and first of all: from here on the next start doesn't take it up.
    fn forget_file(&self) {
        let _files = lock(&self.files);
        let disk = &self.parts.disk;
        if let Err(e) = disk.begin_forgetting().and(disk.forget()) { self.log(format!("signing out: {e}")) }
    }
    /// Tells the player, and gives the words.
    fn unfinished(&self, e: &io::Error) -> &'static str {
        let words = if self.parts.disk.is_unfinished() { FINISHES_LATER } else { NOT_DELETED };
        self.log(format!("signing out isn't finished: {e}"));
        self.hear(Event::Note(words));
        words
    }
    /// Signed out, and signing in works: only files put aside are still to go.
    fn later(&self, left: &str) -> &'static str {
        self.log(format!("signed out, with files put aside: {left}"));
        self.hear(Event::Note(FINISHES_LATER));
        FINISHES_LATER
    }
    /// The slow part; `wiping` is set by the caller. With words: what was put aside.
    fn finish_forgetting(&self) -> io::Result<Option<String>> {
        let _over = Finally(|| {
            lock(&self.core).wiping = false;
            self.wiped.notify_all();
        });
        let disk = &self.parts.disk;
        // Both, whatever the first one says.
        let named = |what: &'static str| move |e: io::Error| io::Error::new(e.kind(), format!("{what}: {e}"));
        let file = { let _files = lock(&self.files); disk.forget().map_err(named("login.bin")) };
        let folder = disk.wipe().map_err(named("the browser's folder"));
        // Each with its own word: that one is gone matters when the other isn't.
        let done = match (file, folder) {
            (Ok(()), Ok(aside)) => disk.end_forgetting().map_err(named("the note of it")).map(|()| aside),
            (Ok(()), Err(e)) => Err(io::Error::new(e.kind(), format!("login.bin is gone; {e}"))),
            (Err(e), Ok(_)) => Err(e),
            (Err(e), Err(f)) => Err(io::Error::new(e.kind(), format!("{e}; {f}"))),
        };
        lock(&self.core).left = done.is_err();
        done
    }
    /// Once no sign-out is under way, what an earlier one left is deleted.
    fn cleared(&self) -> io::Result<()> {
        let mut core = self.settled(lock(&self.core));
        if !core.left {
            if !self.parts.disk.is_unfinished() { return Ok(()) }
            // Signed in since, and only the note stayed: this login isn't the one to delete.
            if core.status != Status::Out {
                drop(core);
                let _files = lock(&self.files);
                // A sign-out just begun writes its own once this is let go of.
                if lock(&self.core).wiping { return Ok(()) }
                if let Err(e) = self.parts.disk.end_forgetting() { self.log(format!("the note of a sign-out is still there: {e}")) }
                return Ok(())
            }
        }
        core.wiping = true;
        drop(core);
        if let Some(left) = self.finish_forgetting()? { self.later(&left); }
        Ok(())
    }

    // ---- whose login it is ----

    /// The site's word on this login, and another cookie it gave along with it.
    fn ask(&self, login: &Secret) -> (Account, Option<Secret>) {
        let mut quiet = lock(&self.probe);
        if quiet.is_some_and(|until| Instant::now() < until) { return (Account::Unknown, None) }
        let jar = self.parts.probe.jar();
        if let Some(j) = jar { j.set_session(Some(login)) }
        let answer = self.parts.probe.send(&ask::request());
        let newer = jar.and_then(Jar::take_offer).flatten();
        if let Some(j) = jar { j.set_session(None) }
        let Ok(answer) = answer else { return (Account::Unknown, None) };
        *quiet = ask::wait(&answer).map(|s| Instant::now() + Duration::from_secs_f64(s));
        (ask::read(&answer), newer)
    }
    /// The login as it is to be kept, and its owner. The site may have replaced
    /// it with its answer: the new one counts if the site knows it too, and is
    /// a spare while the site doesn't say.
    fn find_out(&self, login: Secret) -> (Account, Secret, Option<Secret>) {
        match self.ask(&login) {
            (Account::In(name), Some(newer)) => match self.ask(&newer) {
                (Account::In(name), _) => (Account::In(name), newer, None),
                (Account::Out, _) => (Account::In(name), login, None),
                (Account::Unknown, _) => (Account::In(name), login, Some(newer)),
            },
            (account, _) => (account, login, None),
        }
    }

    fn check(&self) -> Status {
        let (turn, login, flight) = {
            let mut core = lock(&self.core);
            let Some(login) = self.parts.main.jar().and_then(Jar::session) else { return core.status.clone() };
            if let Some((turn, f)) = core.flight.clone().filter(|(t, _)| *t == core.turn) {
                drop(core);
                f.wait();
                let core = lock(&self.core);
                // Another login meanwhile: this answer was about the old one.
                debug_assert!(core.turn >= turn);
                return core.status.clone();
            }
            let flight: Flight = Arc::new(Once::new());
            core.flight = Some((core.turn, flight.clone()));
            core.asked = Some(Instant::now());
            (core.turn, login, flight)
        };
        let landed = |core: &mut Core| if core.flight.as_ref().is_some_and(|(_, f)| Arc::ptr_eq(f, &flight)) { core.flight = None };
        let _over = Finally(|| {
            landed(&mut lock(&self.core));
            flight.set(());
        });
        let (mut account, mut found, mut spare) = self.find_out(login.clone());
        if account == Account::Out {
            // The site may have replaced it in an answer to another call, or
            // another run of the app may have signed in.
            let kept = lock(&self.core).spare.clone();
            let others = [kept, self.parts.main.jar().and_then(Jar::take_offer).flatten(), self.parts.disk.load().and_then(Secret::new)];
            for other in others.into_iter().flatten().filter(|o| *o != login) {
                if lock(&self.core).turn != turn { break }
                match self.find_out(other.clone()) {
                    (Account::In(name), theirs, newer) => { (account, found, spare) = (Account::In(name), theirs, newer); break }
                    // Not over while the site hasn't said so of each.
                    (Account::Unknown, ..) => (account, spare) = (Account::Unknown, Some(other)),
                    (Account::Out, ..) => {}
                }
            }
        }
        let (mut changed, mut adopted) = (false, None);
        let status = {
            let mut core = lock(&self.core);
            // Whoever asks from here on, as on hearing the news, asks the site anew.
            landed(&mut core);
            // Signed out or in again meanwhile: this is no news.
            if core.turn == turn {
                let before = core.status.clone();
                let account_said = account != Account::Unknown;
                match account {
                    Account::In(name) if found == login => {
                        // Another cookie that came along was a visitor's.
                        if let Some(j) = self.parts.main.jar() { j.take_offer(); }
                        (core.status, core.known) = (Status::In(name), Some(Instant::now()));
                    }
                    Account::In(name) => {
                        self.hold(&mut core, &found, Some(name));
                        adopted = Some(core.turn);
                    }
                    // It stays kept: should the site have been wrong, a later look finds it good again.
                    Account::Out => (core.status, core.known) = (Status::Expired, None),
                    Account::Unknown => {}
                }
                if account_said || spare.is_some() { core.spare = spare }
                changed = core.status != before;
            }
            core.status.clone()
        };
        if let Some(turn) = adopted { self.keep(turn, &found) }
        if changed { self.hear(Event::Changed) }
        status
    }

    /// An answer to one of the app's calls gave a reason to ask.
    fn suspect(self: &Arc<Self>, refused: bool) {
        {
            let mut core = lock(&self.core);
            let times = &self.parts.times;
            let is_soon = |at: Option<Instant>, gap: Duration| at.is_some_and(|at| at.elapsed() < gap);
            if !core.status.is_in() || core.flight.is_some() || is_soon(core.asked, times.gap) { return }
            if !refused {
                if is_soon(core.offered, times.offer_gap) { return }
                core.offered = Some(Instant::now());
            }
            // Before its thread runs, so that ten refusals at once ask once.
            core.asked = Some(Instant::now());
        }
        let me = self.clone();
        crate::aside(move || { me.check(); });
    }

    // ---- signing in ----

    /// The sign-in under way, or a new one. True: its window was closed before
    /// we asked, and that is no answer to us. Of our own that is never so,
    /// however quickly it is closed: it would open again by itself.
    fn attempt(self: &Arc<Self>) -> (Arc<Attempt>, bool) {
        let mut core = lock(&self.core);
        if let Some(a) = core.attempt.clone() {
            let late = a.gone.load(SeqCst);
            drop(core);
            if let Some(w) = &*lock(&a.window) { w.focus() }
            return (a, late);
        }
        let (tell, seen) = channel();
        let a = Arc::new(Attempt { stop: AtomicBool::new(false), gone: AtomicBool::new(false), tell: Mutex::new(tell), window: Mutex::default(), done: Once::new() });
        core.attempt = Some(a.clone());
        drop(core);
        let (me, mine) = (self.clone(), a.clone());
        let run = move || {
            let _over = Finally(|| {
                let mut core = lock(&me.core);
                if core.attempt.as_ref().is_some_and(|now| Arc::ptr_eq(now, &mine)) { core.attempt = None }
                drop(core);
                mine.done.set(Ended::Failed("The sign-in stopped".into()));
            });
            let how = me.run(&mine, &seen);
            // The window goes first, then whoever waits is told.
            let window = lock(&mine.window).take();
            if let Some(w) = window { w.close() }
            {
                let mut core = lock(&me.core);
                if core.attempt.as_ref().is_some_and(|now| Arc::ptr_eq(now, &mine)) { core.attempt = None }
            }
            mine.done.set(how);
        };
        if let Err(e) = std::thread::Builder::new().name("sign in".into()).spawn(run) {
            lock(&self.core).attempt = None;
            a.done.set(Ended::Failed(e.to_string()));
        }
        (a, false)
    }

    /// The login that is there already, if the site knows it.
    fn already(&self) -> Option<String> {
        {
            // Read with nothing held; one deleted meanwhile isn't taken up.
            let before = { let core = lock(&self.core); (core.status == Status::Out && !core.wiping).then_some(core.turn) };
            let kept = before.and_then(|_| self.parts.disk.load()).and_then(Secret::new);
            let mut core = lock(&self.core);
            if let Some(kept) = kept.filter(|_| Some(core.turn) == before && !core.wiping) { self.hold(&mut core, &kept, None) }
            if let Status::In(name) = &core.status
                && core.known.is_some_and(|at| at.elapsed() < self.parts.times.fresh)
            {
                return Some(name.clone());
            }
        }
        match self.check() { Status::In(name) if lock(&self.core).known.is_some_and(|at| at.elapsed() < self.parts.times.fresh) => Some(name), _ => None }
    }

    /// The player signed in, unless it was called off or they signed out since.
    fn welcome(&self, a: &Arc<Attempt>, login: &Secret, name: Option<String>, spare: Option<Secret>) -> bool {
        let turn = {
            let mut core = lock(&self.core);
            if a.is_stopped() || !core.attempt.as_ref().is_some_and(|now| Arc::ptr_eq(now, a)) { return false }
            self.hold(&mut core, login, name);
            core.spare = spare;
            core.turn
        };
        self.keep(turn, login);
        self.hear(Event::Changed);
        // Signed out or called off while it was saved: nobody is told they're in.
        lock(&self.core).attempt.as_ref().is_some_and(|now| Arc::ptr_eq(now, a))
    }

    fn run(&self, a: &Arc<Attempt>, seen: &Receiver<Option<Seen>>) -> Ended {
        // Else the window would open signed in as whoever just signed out.
        let cleared = self.cleared();
        if a.is_stopped() { return Ended::Closed }
        if let Err(e) = cleared { return Ended::Failed(format!("The last login could not be deleted: {e}")) }
        if let Some(name) = self.already() { return if a.is_stopped() { Ended::Closed } else { Ended::Already(name) } }
        if a.is_stopped() { return Ended::Closed }
        let Some(open) = &self.parts.open else { return Ended::Failed(NO_BROWSER.into()) };
        let tell = lock(&a.tell).clone();
        let mine = Arc::downgrade(a);
        let heard = move |s| {
            if matches!(s, Seen::Closed) && let Some(a) = mine.upgrade() { a.gone.store(true, SeqCst) }
            let _ = tell.send(Some(s));
        };
        match open(Box::new(heard)) {
            // Called off meanwhile: whoever did has looked for a window already.
            Ok(w) => {
                *lock(&a.window) = Some(w);
                if a.is_stopped() { return Ended::Closed }
            }
            Err(e) => return Ended::Failed(e.to_string()),
        }

        let times = self.parts.times;
        let end = Instant::now() + times.patience;
        /// The cookies the site hasn't given its word on, the newest last. The
        /// browser can hold two of the name (for the host and for the domain),
        /// and only one of them is the player's: each is asked about.
        struct Pending { logins: Vec<Secret>, tries: u32, next: Instant }
        const MOST: usize = 4;
        let mut pending: Option<Pending> = None;
        let (mut account_opened, mut failure, mut closed) = (false, None, false);
        loop {
            let until = pending.as_ref().map_or(end, |p| p.next.min(end));
            let mut next = match seen.recv_timeout(until.saturating_duration_since(Instant::now())) {
                Ok(s) => Some(s),
                Err(RecvTimeoutError::Timeout) => None,
                Err(RecvTimeoutError::Disconnected) => return Ended::Closed,
            };
            // All that came meanwhile.
            while let Some(s) = next {
                match s {
                    None => return Ended::Closed,
                    Some(Seen::Opened(window)) => {
                        self.hear(Event::Window(window));
                        if let Some(w) = &*lock(&a.window) { w.focus() }
                    }
                    Some(Seen::Login(value)) => if let Some(login) = Secret::new(value) {
                        let mut logins = pending.take().map_or(vec![], |p| p.logins);
                        logins.retain(|l| *l != login);
                        if logins.len() == MOST { logins.remove(0); }
                        logins.push(login);
                        // Asked anew: signing in can keep a visitor's cookie and change whose it is.
                        pending = Some(Pending { logins, tries: 0, next: Instant::now() });
                    },
                    Some(Seen::Account) => account_opened = true,
                    Some(Seen::Failed(e)) => failure = Some(e),
                    Some(Seen::Closed) => closed = true,
                }
                next = seen.try_recv().ok();
            }
            if let Some(mut p) = pending.take_if(|p| closed || p.next <= Instant::now()) {
                let mut unsaid = vec![];
                while let Some(login) = p.logins.pop() {
                    if a.is_stopped() { return Ended::Closed }
                    match self.find_out(login.clone()) {
                        (Account::In(name), login, spare) => return if self.welcome(a, &login, Some(name.clone()), spare) { Ended::Done(name) } else { Ended::Closed },
                        // A visitor's.
                        (Account::Out, ..) => {}
                        (Account::Unknown, ..) => unsaid.push(login),
                    }
                }
                p.tries += 1;
                if let Some(login) = unsaid.first() {
                    // The browser was let in, and only we can't hear whose it is.
                    // Should it be the other one: that stays a spare.
                    if account_opened && (closed || p.tries >= 3) {
                        return if self.welcome(a, login, None, unsaid.get(1).cloned()) { Ended::Unsure } else { Ended::Closed };
                    }
                    unsaid.reverse();
                    pending = Some(Pending { logins: unsaid, tries: p.tries, next: Instant::now() + times.again * p.tries.min(5) });
                }
            }
            if closed { return failure.map_or(Ended::Closed, Ended::Failed) }
            if Instant::now() >= end { return Ended::Closed }
        }
    }
}

/// Lets one window at a time onto the browser's folder, and hears of a sign-in
/// on the site itself. Clones are for the same window.
#[derive(Clone)]
pub struct Pass { login: Arc<Inner>, /** The sign-outs there had been when it opened. */ outs: Arc<AtomicU64> }
impl Pass {
    /// Waits for a sign-out under way, and finishes one that was cut short.
    /// False: the last login is still in there, and the player is told so. Can
    /// take seconds. False too in a start with saved answers.
    pub fn waits(&self) -> bool {
        if self.login.parts.open.is_none() { self.login.log(NO_BROWSER.into()); return false }
        self.login.cleared().inspect_err(|e| { self.login.unfinished(e); }).is_ok()
    }
    /// Whether it may open now. Asked once the folder is held: a sign-out that
    /// starts later closes the window.
    pub fn is_open(&self) -> bool {
        let core = lock(&self.login.core);
        self.outs.store(core.outs, SeqCst);
        !core.wiping && !core.left && self.login.parts.open.is_some()
    }
    /// The app's login, for the browser that lost its own: only while it counts,
    /// and not for a window from before a sign-out.
    pub fn kept(&self) -> Option<Secret> {
        let core = lock(&self.login.core);
        if core.wiping || core.left || core.outs != self.outs.load(SeqCst) || !matches!(core.status, Status::Kept | Status::In(_)) { return None }
        self.login.parts.main.jar().and_then(Jar::session)
    }
    /// The site says that this other cookie is a visitor's, and there is a login
    /// for its place. Asks the site: not for a window's thread.
    pub fn is_nobodys(&self, value: String) -> bool {
        let Some(other) = Secret::new(value) else { return false };
        self.kept().is_some() && matches!(self.login.find_out(other).0, Account::Out) && self.kept().is_some()
    }
    /// The site's cookie after someone may have signed in on its own page. It
    /// counts once the site has said whose it is, and not after a sign-out.
    /// Asks the site: not for a window's thread.
    pub fn offer(&self, value: String) {
        let Some(login) = Secret::new(value) else { return };
        let me = &*self.login;
        let turn = {
            let core = lock(&me.core);
            if core.wiping || core.outs != self.outs.load(SeqCst) { return }
            core.turn
        };
        if me.parts.main.jar().and_then(Jar::session).as_ref() == Some(&login) {
            me.check();
            return
        }
        for tries in 1..=3 {
            match me.find_out(login.clone()) {
                (Account::In(name), login, spare) => {
                    let turn = {
                        let mut core = lock(&me.core);
                        // Signed out, or in somewhere else, meanwhile.
                        if core.turn != turn || core.wiping { return }
                        me.hold(&mut core, &login, Some(name));
                        core.spare = spare;
                        core.turn
                    };
                    me.keep(turn, &login);
                    return me.hear(Event::Changed)
                }
                (Account::Out, ..) => return,
                (Account::Unknown, ..) => {}
            }
            std::thread::sleep(me.parts.times.again * tries);
            if lock(&me.core).turn != turn { return }
        }
    }
}

/// The domain the site gives its login cookie: every address of it.
pub fn wide(site: &str) -> String {
    let host = site.split_once("://").map_or(site, |s| s.1).split(['/', ':']).next().unwrap_or_default();
    // A bare address, as the tests' own, has only itself.
    if host.parse::<std::net::IpAddr>().is_ok() { host.into() } else { format!(".{}", host.strip_prefix("www.").unwrap_or(host)) }
}

/// The app's connection. It has no cookies to show: only the service sees the login.
struct Shared(Arc<Inner>);
impl Transport for Shared {
    fn send(&self, req: &Request) -> Result<Response, String> {
        let main = &self.0.parts.main;
        let answer = main.send(req)?;
        if req.host == ask::HOST {
            // Not known yet whose it is, as after a start without internet: the site is back.
            let unknown = || lock(&self.0.core).status == Status::Kept;
            if ask::is_refusal(&answer) { self.0.suspect(true) } else if main.jar().is_some_and(Jar::has_offer) || unknown() { self.0.suspect(false) }
        }
        Ok(answer)
    }
}

/// The background work's side of it.
impl woke_background::Login for Signin {
    fn sign_in(&self) -> woke_background::SignIn {
        match Signin::sign_in(self) {
            Ended::Already(name) | Ended::Done(name) => woke_background::SignIn::As(name),
            Ended::Unsure => woke_background::SignIn::Unsure,
            Ended::Closed => woke_background::SignIn::Closed,
            Ended::Failed(e) => {
                self.0.log(format!("the sign-in window: {e}"));
                woke_background::SignIn::Closed
            }
        }
    }
    fn close(&self) { Signin::close(self) }
    fn sign_out(&self) { let _ = Signin::sign_out(self); }
    fn is_good(&self) -> bool { Signin::is_good(self) }
    fn tell_again(&self) { self.0.wake() }
}
