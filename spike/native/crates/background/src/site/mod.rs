//! What pathofexile.com knows about you: stash, sales, character, and the
//! PoE 2 stash. It asks the site nothing until you sign in. Ported from
//! main/src/woke/personal/index.ts. UNTESTED against the live site.
mod character;
mod history;
mod items;
mod limit;
mod poe2;
mod prefs;
mod run;
mod sales;
mod stash;
mod tabs;
mod trade;

pub use trade::{Tool, TradeKind};

use crate::Events;
use crate::files::{Turns, now_ms, write};
use crate::game::Game;
use crate::json::{Out, parse, text};
use items::{jn, re, s};
use prefs::Prefs;
use run::AppRun;
use sales::Mode;
use serde_json::{Map, Value, json};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::SeqCst};
use std::sync::mpsc::{Receiver, channel};
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;
use trade::{Allowance, Traffic};
use woke_core::js::trim;
use woke_net::http::{Headers, Request, Transport};
use woke_net::session::{Account, read_account};
use woke_base::sync::Anyway;

const SITE: &str = "www.pathofexile.com";
const ACCOUNT_PAGE: &str = "/my-account";
const SIGNED_OUT: &str = "Signed out of pathofexile.com. Sign in again in Settings › Game & league.";
const NO_ANSWER: &str = "pathofexile.com did not answer.";
/// A read that ended in a panic.
const BROKE: &str = "Something went wrong while reading. Try again.";

re!(WINDOW, r#""wmType":(?:[^\S\x{85}]|\x{feff})*"woke-net-worth""#);
re!(AREA, r#"Generating level [0-9]+ area "[^"]+""#);
re!(HIDEOUT, r#"Generating level [0-9]+ area "Hideout[^"]*""#);

/// How the app's sign-in window ended.
pub enum SignIn {
    /// The site said who it is.
    As(String),
    /// The account page opened in it, but we never heard the name.
    Unsure,
    Closed,
}

/// The app's part: its sign-in window and the login itself, which this crate
/// never sees. Only a player's click leads here.
pub trait Login: Send + Sync {
    /// Shows the window, and waits until it is done. Asked twice, both wait
    /// for the one window.
    fn sign_in(&self) -> SignIn;
    fn close(&self);
    /// Forgets the login, everywhere it is kept.
    fn sign_out(&self);
    /// A call was turned away. Whether the login still counts all the same, as
    /// for a private profile. May ask the site. Today's app takes it as ended.
    fn is_good(&self) -> bool {
        false
    }
    /// Asks for `login_now` once more, from another thread: something here was
    /// just changed that newer news may have come before.
    fn tell_again(&self) {}
}

/// What became of the login elsewhere in the app.
#[derive(Clone, Copy, Debug)]
pub enum LoginNow<'a> {
    In(&'a str),
    /// There is one, and the site hasn't said whose.
    Kept,
    /// The site has ended it.
    Ended,
    /// The player signed out.
    Out,
}

/// Set once, when the reader is turned off or the app ends.
#[derive(Default)]
pub struct Stopped(Mutex<bool>, Condvar);

impl Stopped {
    fn set(&self) {
        *self.0.lock().anyway() = true;
        self.1.notify_all();
    }
    pub fn is(&self) -> bool {
        *self.0.lock().anyway()
    }
    /// Sleeps this long, or until it is set.
    pub fn wait(&self, ms: f64) {
        let on = self.0.lock().anyway();
        let _ = self.1.wait_timeout_while(on, Duration::from_secs_f64(ms.max(0.) / 1000.), |stopped| !*stopped).anyway();
    }
}

/// The time, and waiting for it. The comparison puts its own in place.
pub trait Clock: Send + Sync {
    fn now(&self) -> f64 {
        now_ms() as f64
    }
    fn sleep(&self, ms: f64, stopped: &Stopped) {
        stopped.wait(ms)
    }
}
pub struct PcClock;
impl Clock for PcClock {}

/// What the app gives for the parts that ask pathofexile.com.
pub struct Signed {
    /// Its calls carry the login. `crates/net`'s own, so that one login and
    /// one connection serve everything.
    pub transport: Arc<dyn Transport>,
    pub login: Arc<dyn Login>,
    pub clock: Arc<dyn Clock>,
}

/// Why a read stopped, as the windows know it.
#[derive(Clone)]
struct Fail {
    kind: &'static str,
    message: String,
    retry_at: Option<f64>,
}

impl Fail {
    fn new(kind: &'static str, message: impl AsRef<str>) -> Self {
        Fail { kind, message: message.as_ref().into(), retry_at: None }
    }
    fn until(mut self, at: f64) -> Self {
        self.retry_at = Some(at).filter(|at| *at != 0.);
        self
    }
    fn json(&self) -> Value {
        let mut out = json!({ "kind": self.kind, "message": self.message });
        if let Some(at) = self.retry_at {
            out["retryAt"] = jn(at);
        }
        out
    }
}

struct Reply {
    status: u16,
    headers: Headers,
    body: String,
    /// Turned away, though the login is good: it is this one thing that is refused.
    only_this: bool,
}

/// A 401, a redirect (to the login), or a 403 of the site's own. Cloudflare's
/// page says nothing about the login.
fn is_signed_out(r: &Reply) -> bool {
    !r.only_this && looks_signed_out(r.status, &r.body)
}
fn looks_signed_out(status: u16, body: &str) -> bool {
    matches!(status, 401 | 300..=399) || status == 403 && !trim(body).starts_with('<')
}

/// The site as one turned-on reader sees it.
struct Site {
    transport: Arc<dyn Transport>,
    login: Arc<dyn Login>,
    clock: Arc<dyn Clock>,
    events: Arc<dyn Events>,
    stopped: Stopped,
    /// Nothing is sent before the player has signed in.
    may_ask: AtomicBool,
}

impl Site {
    fn now(&self) -> f64 {
        self.clock.now()
    }
    fn sleep(&self, ms: f64) {
        if ms > 0. {
            self.clock.sleep(ms, &self.stopped);
        }
    }
    fn live(&self) -> bool {
        !self.stopped.is()
    }
    fn may_ask(&self) -> bool {
        self.may_ask.load(SeqCst)
    }
    /// Turned off, it says nothing more.
    fn event(&self, topic: &str, data: Value) {
        if self.live() {
            self.events.send("MAIN->CLIENT::woke-event", json!({ "topic": topic, "data": data }));
        }
    }
    fn log(&self, line: &str) {
        self.events.log(line);
    }
    fn send(&self, req: Request) -> Result<Reply, String> {
        if !self.may_ask() {
            return Ok(Reply { status: 401, headers: Headers::default(), body: String::new(), only_this: false });
        }
        // JSON for most of it, HTML for the account page.
        let req = if req.body.is_none() { req.with("Accept", "application/json, text/html;q=0.9") } else { req };
        let req = req.stay();
        let r = self.transport.send(&req)?;
        let body = String::from_utf8(r.body).unwrap_or_else(|e| items::body(e.as_bytes()).into_owned());
        let only_this = req.path != ACCOUNT_PAGE && looks_signed_out(r.status, &body) && self.login.is_good();
        Ok(Reply { status: r.status, headers: r.headers, body, only_this })
    }
    fn ask_account(&self) -> Result<Reply, String> {
        self.send(Request::get(SITE, ACCOUNT_PAGE))
    }
}

/// The reader while it is on.
struct Reader {
    site: Site,
    game: Game,
    forced: bool,
    prefs: Arc<Prefs>,
    login: Arc<dyn Login>,
    traffic: Arc<Traffic>,
    allowance: Arc<Allowance>,
    stash: stash::Stash,
    tabs: tabs::Choices,
    character: character::Character,
    sales: sales::Sales,
    poe2: poe2::Poe2,
    account_file: PathBuf,
    /// One at a time says who is signed in, in memory, the file and to the windows.
    saving: Mutex<()>,
    /// Whether the windows were last told "signed in".
    told: AtomicBool,
    /// So that an answer on its way can't undo a sign-out.
    sign_outs: AtomicU64,
    poe2_league: Mutex<Option<String>>,
    /// The league sales were last asked for: PoE 2 has no Net worth that
    /// sets the reader's.
    sales_league: Mutex<Option<String>>,
}

fn state(on: bool, forced: bool, prefs: &Prefs) -> Value {
    let p = prefs.get();
    json!({ "on": on, "forced": forced, "unlocked": forced || p.experimental, "signedIn": on && (forced || p.signed_in) })
}

/// A text that says something.
fn filled(v: &Value) -> Option<String> {
    v.as_str().filter(|t| !t.is_empty()).map(str::to_string)
}

impl Reader {
    fn account(&self) -> Option<String> {
        self.stash.any_account()
    }
    fn excluded(&self) -> Vec<&'static str> {
        poe2::clean_exclusions(&self.prefs.get().exclude)
    }

    /// The player is this one: just signed in, or, with `sign_outs`, as the
    /// site answered when there had been that many. False: signed out or turned off since, and nothing is
    /// changed: a sign-out waits for the same lock before it writes "nobody".
    fn is_in(&self, name: &str, sign_outs: Option<u64>) -> Result<bool, String> {
        let _one = self.saving.lock().anyway();
        if !self.site.live() || sign_outs.is_some_and(|n| self.sign_outs.load(SeqCst) != n) {
            return Ok(false);
        }
        // The name before the flag: who hears "signed in" may ask who it is.
        self.stash.name(name);
        if sign_outs.is_none() {
            self.set_signed_in(true);
        }
        // Before the reader says so: the windows ask for your sales on that.
        self.sales.signed_in();
        self.stash.signed_in(self, name);
        write(&self.account_file, &text(&json!({ "account": name }))).map(|_| true)
    }

    /// Signed out, here and in the file at once: between the two an answer
    /// on its way (`is_in`) could still put its name back.
    fn nobody(&self) -> Result<(), String> {
        let _one = self.saving.lock().anyway();
        self.stash.signed_out(self);
        write(&self.account_file, &text(&json!({ "account": null })))
    }

    /// A call was turned away: the login is over.
    fn login_lost(&self) {
        if self.site.live() && self.stash.account().is_some() {
            let _ = self.nobody();
        }
    }

    fn set_signed_in(&self, yes: bool) {
        if !self.site.live() {
            return;
        }
        self.site.may_ask.store(self.forced || yes, SeqCst);
        if self.prefs.get().signed_in != yes {
            self.prefs.set(move |p| p.signed_in = yes);
        }
        // The switches are the whole run's: another reader may have set it.
        if self.told.swap(yes, SeqCst) != yes {
            self.site.event("personal", state(true, self.forced, &self.prefs));
        }
    }

    fn trade_reply(&self, kind: TradeKind, status: u16, headers: &Headers, tool: Tool, category: Option<&str>) {
        if let Some(now) = self.allowance.record(kind, status, headers, tool, category, self.site.now()) {
            self.site.event("trade-allowance", parse(now.as_bytes()).expect("our own JSON"));
        }
    }

    fn who(&self) -> Value {
        let account = self.stash.account();
        json!({ "signedIn": account.is_some(), "account": account })
    }

    fn check_login(&self) -> Result<Value, String> {
        if self.site.may_ask() {
            let before = self.sign_outs.load(SeqCst);
            let reply = self.site.ask_account();
            if !self.site.live() || self.sign_outs.load(SeqCst) != before {
                return Ok(json!({ "signedIn": false, "account": null }));
            }
            // No answer (offline, busy): what we knew.
            match reply.map(|r| read_account(r.status, &r.body)) {
                Ok(Account::Out) if !self.login.is_good() => {
                    let saved = self.nobody();
                    self.login.tell_again();
                    saved?;
                }
                Ok(Account::In(name)) => {
                    if !self.is_in(&name, Some(before))? {
                        return Ok(json!({ "signedIn": false, "account": null }));
                    }
                }
                _ => {}
            }
        }
        Ok(self.who())
    }

    fn sign_in(&self) -> Value {
        let how = self.login.sign_in();
        if !self.site.live() {
            return json!({ "signedIn": false, "account": null });
        }
        match how {
            SignIn::As(name) => {
                let _ = self.is_in(&name, None);
                self.login.tell_again();
                return json!({ "signedIn": true, "account": name });
            }
            SignIn::Unsure => self.set_signed_in(true),
            SignIn::Closed => {}
        }
        self.who()
    }

    /// The login changed elsewhere in the app.
    fn login_now(&self, now: LoginNow) {
        match now {
            LoginNow::In(name) if self.site.may_ask() && self.stash.account().as_deref() == Some(name) => {}
            LoginNow::In(name) => {
                let _ = self.is_in(name, None);
            }
            LoginNow::Kept => {
                self.set_signed_in(true);
                self.stash.may_be_in(self);
            }
            LoginNow::Ended => if self.stash.account().is_some() { self.login_lost() } else if self.site.may_ask() { self.stash.is_out(self) },
            LoginNow::Out => if self.site.may_ask() || self.stash.account().is_some() { let _ = self.signed_out(|| ()); },
        }
    }

    fn sign_out(&self) -> Result<Value, String> {
        let out = self.signed_out(|| self.login.sign_out());
        self.login.tell_again();
        out
    }
    fn signed_out(&self, forget: impl FnOnce()) -> Result<Value, String> {
        self.sign_outs.fetch_add(1, SeqCst);
        self.poe2.signed_out();
        self.set_signed_in(false);
        forget();
        self.nobody()?;
        Ok(json!({ "signedIn": false, "account": null }))
    }

    fn tab_list(&self) -> Result<Value, String> {
        let no = |e: &str| Ok(json!({ "error": e }));
        if !self.site.may_ask() {
            return no("Sign in to pathofexile.com first.");
        }
        let list = self.stash.list_tabs(self)?;
        if !self.site.live() {
            return no("The stash reader is off.");
        }
        let (league, tabs) = match list {
            Ok(l) => l,
            Err(e) => return no(&e),
        };
        if self.stash.league().as_ref() != Some(&league) {
            return no("The league changed. Open it again.");
        }
        let ids = |t: &str| -> Vec<&Value> { tabs.iter().filter(|tab| tabs::fits(t, tab)).map(|tab| &tab["id"]).collect() };
        let fits: Map<String, Value> = tabs::TEMPLATES.iter().map(|t| (t.to_string(), json!(ids(t)))).collect();
        let saved = self.tabs.read(&league);
        Ok(json!({ "league": league, "tabs": tabs, "fits": fits, "choice": saved["choice"], "sets": saved["sets"] }))
    }

    /// The picker names the league it was showing: only that one is written.
    fn same_league(&self, args: &Value) -> Option<String> {
        self.stash.league().filter(|l| args["league"].as_str() == Some(l))
    }

    fn answer(self: &Arc<Self>, op: &str, args: &Value) -> Option<Result<Out, String>> {
        let value = |v: Value| Ok(Out::Value(v));
        let named = |v: &Value| v.as_str().map(str::to_string);
        Some(match op {
            "stash-auth-status" => if args["verify"] == json!(true) { self.check_login() } else { Ok(self.who()) }.map(Out::Value),
            "stash-sign-in" => value(self.sign_in()),
            "stash-sign-out" => self.sign_out().map(Out::Value),
            "stash-reader-config" => {
                self.stash.set_fallback(filled(&trim(s(&args["accountName"])).into()));
                self.stash.set_league(self, filled(&args["league"]));
                value(self.stash.status())
            }
            "stash-reader-status" => value(self.stash.status()),
            "stash-reader-read" => value(if self.site.may_ask() { self.stash.read(self, false) } else { self.stash.status() }),
            "stash-cache" => {
                let league = named(&args["league"]).or_else(|| self.stash.league()).filter(|l| !l.is_empty());
                Ok(league.and_then(|l| self.stash.cache(&l)).map_or(Out::Value(Value::Null), Out::Text))
            }
            "stash-tab-list" => self.tab_list().map(Out::Value),
            "stash-tab-choice" => match self.same_league(args).filter(|_| tabs::is_template(&args["template"])) {
                Some(l) => self.tabs.choose(&l, args).map(Out::Value),
                None => value(Value::Null),
            },
            "stash-tab-set-save" => match self.same_league(args).zip(args["name"].as_str()) {
                Some((l, name)) => self.tabs.save_set(&l, name, tabs::strings(&args["ids"]), args["restoreAt"].as_f64()).map(Out::Value),
                None => value(Value::Null),
            },
            "stash-tab-set-delete" => match self.same_league(args).zip(args["name"].as_str()) {
                Some((l, name)) => self.tabs.delete_set(&l, name).map(Out::Value),
                None => value(Value::Null),
            },
            "trade-history" => {
                let Some(league) = filled(&args["league"]).or_else(|| self.stash.league()) else { return Some(value(Value::Null)) };
                *self.sales_league.lock().anyway() = Some(league.clone());
                let mode = match args["read"].as_str().filter(|_| self.site.may_ask()) {
                    Some("manual") => Mode::Manual,
                    Some("auto") => Mode::Auto,
                    _ => Mode::Saved,
                };
                self.sales.read(self, &league, mode).map(Out::Text)
            }
            "character-sync" => {
                let hint = trim(s(&args["character"]));
                self.character.told(Some(hint).filter(|h| !h.is_empty()), args["auto"].as_bool());
                let now = self.site.may_ask() && args["read"] == json!("now");
                value(if now { self.character.read(self, true) } else { self.character.status(self) })
            }
            _ => return self.poe2_answer(op, args),
        })
    }

    fn poe2_answer(self: &Arc<Self>, op: &str, args: &Value) -> Option<Result<Out, String>> {
        let on = self.prefs.get().poe2;
        let value = |v: Value| Ok(Out::Value(v));
        Some(match op {
            "poe2-stash" => {
                if !on {
                    return Some(value(json!({ "off": true })));
                }
                let league = {
                    let mut last = self.poe2_league.lock().anyway();
                    *last = filled(&args["league"]).or(last.take());
                    last.clone()
                };
                let Some(league) = league else { return Some(value(Value::Null)) };
                // Takes minutes: answered now, and the rest comes as events.
                let manual = self.site.may_ask() && args["read"] == json!("manual");
                let begun = if manual { self.start_poe2(&league, true) } else { None };
                Ok(Out::Text(self.poe2.reply(self, &league, self.account().as_deref(), begun)))
            }
            "poe2-stash-history" if !on => value(json!({ "off": true })),
            "poe2-stash-history" => match filled(&args["league"]) {
                Some(league) => self.poe2.history(&league, &args["point"]).map(Out::Value),
                None => value(Value::Null),
            },
            "poe2-stash-tabs" => match (filled(&args["league"]), self.account()) {
                (Some(league), Some(account)) if args["out"].is_array() => self.poe2.pick_tabs(&league, &account, args).map(Out::Value),
                (Some(_), None) if args["out"].is_array() => Err("sign in to pathofexile.com first".into()),
                (Some(league), account) => value(self.poe2.tabs(&league, account.as_deref())),
                _ => value(Value::Null),
            },
            "poe2-sync-exclusions" => {
                let set = |keys: Vec<&'static str>| self.prefs.set(move |p| p.set_exclude(keys.iter().map(|k| (*k).into()).collect()));
                if let Some(keys) = args["exclude"].as_array() {
                    set(poe2::clean_exclusions(keys));
                } else if let (Some(key), Some(out)) = (args["category"].as_str(), args["excluded"].as_bool()) {
                    let mut keys: Vec<Value> = self.excluded().into_iter().filter(|k| *k != key).map(Value::from).collect();
                    if out {
                        keys.push(key.into());
                    }
                    set(poe2::clean_exclusions(&keys));
                }
                let options: Vec<Value> = poe2::exclusions().map(|(key, label)| json!({ "key": key, "label": label })).collect();
                value(json!({ "excluded": self.excluded(), "options": options }))
            }
            "poe2-stash-sync-pause" => {
                if let Some(minutes) = args["minutes"].as_f64().map(|m| m.clamp(0., 24. * 60.)) {
                    self.poe2.pause(if minutes > 0. { self.site.now() + minutes * 60_000. } else { 0. });
                }
                value(json!({ "pausedUntil": self.poe2.paused_until(self.site.now()).map(jn) }))
            }
            "poe2-stash-sync-set" => {
                let on = args["on"] == json!(true);
                self.prefs.set(move |p| p.poe2 = on);
                self.poe2.cancel(!on);
                value(json!({ "on": on }))
            }
            _ => return None,
        })
    }

    /// None: not due.
    fn start_poe2(self: &Arc<Self>, league: &str, manual: bool) -> Option<(poe2::Status, Receiver<()>)> {
        let account = self.account()?;
        if !self.poe2.begin(self, league, &account, manual) {
            return None;
        }
        let status = self.poe2.status(league);
        let (tell, opened) = channel();
        let league = league.to_string();
        self.later("PoE 2 stash", move |r| r.poe2.run(r, &league, &account, tell));
        Some((status, opened))
    }

    /// On a thread of its own, which ends with its work.
    fn later(self: &Arc<Self>, name: &str, work: impl FnOnce(&Reader) + Send + 'static) {
        let me = self.clone();
        std::thread::Builder::new().name(name.into()).spawn(move || work(&me)).expect("a thread");
    }

    /// New lines of the game log: entering an area is when to read quietly.
    fn lines(self: &Arc<Self>, lines: &[String]) {
        if !self.site.may_ask() || !lines.iter().any(|l| AREA.is_match(l)) {
            return;
        }
        if self.character.auto() {
            self.later("character", |r| drop(r.character.read(r, false)));
        }
        if self.game == Game::Poe2 && poe2::enters_hub(lines) && self.prefs.get().poe2 {
            let league = self.poe2_league.lock().anyway().clone();
            if let Some(l) = league {
                self.start_poe2(&l, false);
            }
        }
        if !lines.iter().any(|l| HIDEOUT.is_match(l)) {
            return;
        }
        let league = self.stash.league().or_else(|| self.sales_league.lock().anyway().clone());
        if let Some(league) = league.filter(|_| self.stash.account().is_some()) {
            self.later("sales", move |r| {
                let before = r.sales.last_fetch();
                let read = r.sales.read(r, &league, Mode::Auto);
                // One skipped (too soon) says nothing.
                if let Ok(v) = read.and_then(|t| Out::Text(t).value())
                    && r.sales.last_fetch() != before
                {
                    r.site.event("trade-history", v);
                }
            });
        }
        if self.stash.quiet_due(self.site.now()) {
            self.later("stash", |r| {
                r.stash.read(r, true);
                if let Some(e) = r.stash.error().filter(|e| e.kind != "signed-out") {
                    r.site.log(&format!("warn [stash-reader] {}", e.message));
                }
            });
        }
    }
}

/// The reader's switch, and the trade allowance, which is always there.
pub struct Personal {
    kept: PathBuf,
    game: Game,
    events: Arc<dyn Events>,
    signed: Signed,
    /// Of this run of the app, whichever game was started before.
    run: Arc<AppRun>,
    prefs: Arc<Prefs>,
    /// Another game was started since, with a reader of its own.
    left: AtomicBool,
    /// None until something first needs it.
    forced: Mutex<Option<bool>>,
    on: Mutex<Option<Arc<Reader>>>,
    /// Held while it goes on or off, never while the site or a window is waited for.
    switching: Mutex<()>,
    /// One turning on or off at a time, to its end, in the order they came.
    turns: Turns,
}

impl Personal {
    pub fn new(kept: &Path, game: Game, events: Arc<dyn Events>, signed: Signed) -> Self {
        let run = AppRun::of(kept);
        run.prefs.log_to(&events);
        Personal {
            prefs: run.prefs.clone(),
            run,
            left: AtomicBool::new(false),
            kept: kept.into(),
            game,
            events,
            signed,
            forced: Mutex::default(),
            on: Mutex::default(),
            switching: Mutex::default(),
            turns: Turns::default(),
        }
    }

    /// personal.flag keeps the reader on.
    fn forced(&self) -> bool {
        let mut first = false;
        let forced = *self.forced.lock().anyway().get_or_insert_with(|| {
            first = true;
            self.kept.join("personal.flag").is_file()
        });
        if first && (forced || self.prefs.get().reader) {
            self.turn_on(forced);
        }
        forced
    }

    fn reader(&self) -> Option<Arc<Reader>> {
        let _one = self.switching.lock().anyway();
        self.forced();
        self.on.lock().anyway().clone()
    }

    fn state(&self) -> Value {
        let forced = self.forced();
        state(self.on.lock().anyway().is_some(), forced, &self.prefs)
    }

    fn turn_on(&self, forced: bool) {
        if self.on.lock().anyway().is_some() {
            return;
        }
        // PoE 1 keeps the folder it always had. One account for both games: there.
        let own = self.kept.join(if self.game == Game::Poe2 { "woke-personal-poe2" } else { "woke-personal" });
        let r = Arc::new(Reader {
            site: Site {
                transport: self.signed.transport.clone(),
                login: self.signed.login.clone(),
                clock: self.signed.clock.clone(),
                events: self.events.clone(),
                stopped: Stopped::default(),
                may_ask: AtomicBool::new(forced || self.prefs.get().signed_in),
            },
            game: self.game,
            forced,
            prefs: self.prefs.clone(),
            login: self.signed.login.clone(),
            traffic: self.run.traffic.clone(),
            allowance: self.run.allowance.clone(),
            stash: stash::Stash::new(own.join("stash"), self.game, &self.run),
            tabs: tabs::Choices::new(own.join("tabs.json")),
            character: character::Character::new(self.kept.join("woke-character"), self.game, &self.run),
            sales: sales::Sales::new(own.join("sales"), self.game, &self.run),
            poe2: poe2::Poe2::new(own.join("poe2-stash"), self.game, &self.run),
            account_file: self.kept.join("woke-personal/account.json"),
            saving: Mutex::default(),
            told: AtomicBool::new(self.prefs.get().signed_in),
            sign_outs: AtomicU64::new(0),
            poe2_league: Mutex::default(),
            sales_league: Mutex::default(),
        });
        *self.on.lock().anyway() = Some(r.clone());
        r.site.log(&format!("info [personal] stash reader on{}.", if forced { " (personal.flag)" } else { "" }));
        if let Some(account) = stash::saved_account(&r.account_file) {
            r.set_signed_in(true);
            r.stash.restore(&r, account);
        }
    }

    /// Nothing more is read, said or written. A call under way ends by itself.
    pub fn stop(&self) {
        self.take();
        self.prefs.finish();
    }

    /// Another game was started, and what is made for it reads by itself from
    /// now on. This one still answers a window that kept it.
    pub fn leave(&self) {
        self.left.store(true, SeqCst);
        let on = self.on.lock().anyway().clone();
        if let Some(r) = on {
            r.poe2.leave();
        }
        self.prefs.finish();
    }

    /// Writes what couldn't be written yet.
    pub fn finish(&self) {
        self.prefs.finish();
    }

    fn take(&self) -> Option<Arc<Reader>> {
        let r = self.on.lock().anyway().take()?;
        r.site.stopped.set();
        Some(r)
    }

    fn set_on(&self, on: bool) -> Value {
        let _turn = self.turns.wait();
        let one = self.switching.lock().anyway();
        let mut off = None;
        if !self.forced() {
            // Off signs out, so on again starts signed out.
            self.prefs.set(move |p| {
                p.set_reader(on);
                p.signed_in &= on;
            });
            if on {
                self.turn_on(false);
                // It may have been signed in all along.
                self.signed.login.tell_again();
            } else {
                off = self.take();
                self.run.times(self.game).forget();
            }
        }
        // Its login's window and the browser's folder can take seconds: the
        // game log and every other question go on meanwhile.
        drop(one);
        if let Some(r) = off {
            r.login.close();
            r.login.sign_out();
            let _ = r.nobody();
            r.site.log("info [personal] stash reader off.");
        }
        let _one = self.switching.lock().anyway();
        self.state()
    }

    pub fn answer(&self, op: &str, args: &Value) -> Option<Result<Out, String>> {
        let value = |v: Value| Some(Ok(Out::Value(v)));
        match op {
            "trade-allowance" => Some(Ok(Out::Text(self.run.allowance.snapshot(self.signed.clock.now())))),
            "personal-flag" => {
                let _one = self.switching.lock().anyway();
                value(self.state())
            }
            "personal-set" => value(self.set_on(args["on"] == json!(true))),
            "experimental-set" => {
                let _one = self.switching.lock().anyway();
                let unlocked = args["unlocked"] == json!(true);
                if !self.forced() {
                    self.prefs.set(move |p| p.experimental = unlocked);
                }
                value(self.state())
            }
            _ if OPS.contains(&op) => self.reader()?.answer(op, args),
            _ => None,
        }
    }

    pub fn lines(&self, lines: &[String]) {
        // Most lines are nothing to us, and a file is only looked at for one that is.
        if !self.left.load(SeqCst)
            && lines.iter().any(|l| l.contains("Generating level"))
            && let Some(r) = self.reader()
        {
            r.lines(lines);
        }
    }

    pub fn login_now(&self, now: LoginNow) {
        if let Some(r) = self.reader() {
            r.login_now(now);
        }
    }

    pub fn trade_started(&self) -> u64 {
        self.run.traffic.started(self.signed.clock.now())
    }

    pub fn trade_ended(&self, token: u64, reply: Option<(TradeKind, u16, &Headers)>, tool: Tool, item: Option<&str>) {
        let now = self.signed.clock.now();
        self.run.traffic.ended(token, now);
        let Some((kind, status, headers)) = reply else { return };
        if let Some(data) = self.run.allowance.record(kind, status, headers, tool, item, now) {
            let data = parse(data.as_bytes()).expect("our own JSON");
            self.events.send("MAIN->CLIENT::woke-event", json!({ "topic": "trade-allowance", "data": data }));
        }
        let on = self.on.lock().anyway().clone();
        if let Some(r) = on {
            r.poe2.on_trade(kind, status, headers, now);
        }
    }
}

/// Those that change something the player set, and are done once it is written
/// (or, signing out, forgotten): `flush` waits for them. A read of the site,
/// which can take minutes, saves whole files as it goes.
pub fn saves(op: &str) -> bool {
    const SAVES: [&str; 11] = [
        "personal-set",
        "experimental-set",
        "stash-sign-out",
        "stash-tab-choice",
        "stash-tab-set-save",
        "stash-tab-set-delete",
        "poe2-stash-history",
        "poe2-stash-sync-set",
        "poe2-stash-sync-pause",
        "poe2-sync-exclusions",
        "poe2-stash-tabs",
    ];
    SAVES.contains(&op)
}

const OPS: [&str; 19] = [
    "stash-auth-status",
    "stash-sign-in",
    "stash-sign-out",
    "stash-reader-config",
    "stash-reader-status",
    "stash-reader-read",
    "stash-cache",
    "stash-tab-list",
    "stash-tab-choice",
    "stash-tab-set-save",
    "stash-tab-set-delete",
    "character-sync",
    "trade-history",
    "poe2-stash",
    "poe2-stash-history",
    "poe2-stash-sync-set",
    "poe2-sync-exclusions",
    "poe2-stash-sync-pause",
    "poe2-stash-tabs",
];
