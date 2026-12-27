//! The work today's app does behind its browser windows. See README.md for
//! the messages, how to connect it, and what has to run all the time.
mod files;
mod game;
mod json;
pub mod log;
mod scan;
mod site;

pub use json::parse;
pub use log::{line_time, read_between};
pub use game::{Game, game_of_path, path_for_game};
pub use site::{Clock, Login, LoginNow, PcClock, SignIn, Signed, Stopped, Tool, TradeKind};

use json::Out;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Sender, channel};
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::sync::{Arc, Condvar, Mutex, Weak};
use std::thread::JoinHandle;
use std::time::Duration;
use woke_base::sync::Anyway;

/// Given by the app: takes an event's name and payload to the windows, as
/// today's page expects them. Called from this crate's own threads.
pub trait Events: Send + Sync {
    fn send(&self, name: &str, payload: Value);

    /// Opens the folder of a file just written (the maps CSV) with it picked out.
    fn show_file(&self, file: &Path) {
        files::show_in_folder(file)
    }

    /// A line for the app's own log: "warn [stash-reader] ...".
    fn log(&self, _line: &str) {}

    /// The game's log opened, or opened again: it's followed from `at` on, the
    /// start of a line. Before any line from it. `id`: the file's own number.
    fn log_opened(&self, _path: &str, _id: u64, _at: u64) {}

    /// Lines just written to it, up to `to`.
    fn log_lines(&self, _path: &str, _lines: &[String], _to: u64) {}
}

impl<F: Fn(&str, Value) + Send + Sync> Events for F {
    fn send(&self, name: &str, payload: Value) {
        self(name, payload)
    }
}

/// `Number(v)` for a value from a message; None is `undefined`.
pub(crate) fn number(v: Option<&Value>) -> f64 {
    match v {
        None | Some(Value::Array(_) | Value::Object(_)) => f64::NAN,
        Some(Value::Null) => 0.,
        Some(Value::Bool(b)) => f64::from(u8::from(*b)),
        Some(Value::Number(n)) => n.as_f64().unwrap_or(f64::NAN),
        Some(Value::String(s)) => woke_core::js::number(s),
    }
}

/// Each of a long list on a few threads, at least `least` to a thread, in the
/// list's order.
pub(crate) fn spread<T: Sync, R: Send>(list: &[T], least: usize, each: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let mut parts = spread_parts(list, least, |part| part.iter().map(&each).collect::<Vec<R>>());
    if parts.len() == 1 { parts.remove(0) } else { parts.into_iter().flatten().collect() }
}

/// The list in a few pieces, a thread for each but the last, which this one does.
pub(crate) fn spread_parts<T: Sync, R: Send>(list: &[T], least: usize, each: impl Fn(&[T]) -> R + Sync) -> Vec<R> {
    let threads = std::thread::available_parallelism().map_or(2, |n| n.get().div_ceil(2)).min(4).min(list.len() / least);
    if threads < 2 {
        return vec![each(list)];
    }
    std::thread::scope(|s| {
        let each = &each;
        let mut pieces: Vec<&[T]> = list.chunks(list.len().div_ceil(threads)).collect();
        let mine = pieces.pop().unwrap_or(&[]);
        let others: Vec<_> = pieces.into_iter().map(|c| s.spawn(move || each(c))).collect();
        let last = each(mine);
        others.into_iter().map(|p| p.join().expect("a part")).chain([last]).collect()
    })
}

/// Old price snapshots go a minute in, out of the way of the app's start.
const TRIM_AFTER: Duration = Duration::from_secs(60);

/// What a game's windows save, also while the other game is played: sessions,
/// trades, deaths, prices. None: not one of these.
pub fn files_of(kept: &Path, game: Game, op: &str, args: &Value) -> Option<Result<String, String>> {
    files::Files::shared(kept, game).answer(op, args, &files::show_in_folder).map(|r| r.map(Out::text))
}

/// Starts nothing by itself: no thread, no look at a file and no timer until
/// `start`, or `config` or `follow_log` asks for the log. Dropping it stops
/// everything.
pub struct Background {
    game: Game,
    kept: PathBuf,
    events: Arc<dyn Events>,
    files: Arc<files::Files>,
    log: Arc<log::Follower>,
    site: Option<Arc<site::Personal>>,
    /// Answers under way, for `flush`.
    busy: Mutex<usize>,
    idle: Condvar,
    later: Mutex<Option<(Sender<()>, JoinHandle<()>)>>,
    /// Another one was started for the same folder.
    left: Arc<AtomicBool>,
}

/// The one that follows the log and reads by itself, by its folder.
static STARTED: Mutex<Vec<Started>> = Mutex::new(vec![]);
struct Started {
    kept: PathBuf,
    left: Arc<AtomicBool>,
    log: Weak<log::Follower>,
    site: Weak<site::Personal>,
}

/// One answer under way, also when it panics.
struct Busy<'a>(&'a Background);
impl<'a> Busy<'a> {
    fn with(b: &'a Background) -> Self {
        *b.busy.lock().anyway() += 1;
        Busy(b)
    }
}
impl Drop for Busy<'_> {
    fn drop(&mut self) {
        *self.0.busy.lock().anyway() -= 1;
        self.0.idle.notify_all();
    }
}

impl Background {
    /// `kept`: the app's own folder, where today's app has its userData.
    pub fn new(kept: PathBuf, game: Game, events: Arc<dyn Events>) -> Self {
        Background {
            game,
            kept: kept.clone(),
            log: Arc::new(log::Follower::new(game, events.clone())),
            files: files::Files::shared(&kept, game),
            events,
            site: None,
            busy: Mutex::new(0),
            idle: Condvar::new(),
            later: Mutex::default(),
            left: Arc::default(),
        }
    }

    /// With the parts that ask pathofexile.com. Without this their messages
    /// are none of ours (`answer` gives None). They ask nothing before you
    /// sign in, and start with the first of their messages or log lines.
    pub fn signed(mut self, signed: Signed) -> Self {
        let site = Arc::new(site::Personal::new(&self.kept, self.game, self.events.clone(), signed));
        let to = site.clone();
        self.log.on_lines(Some(Box::new(move |lines| to.lines(lines))));
        self.site = Some(site);
        self
    }

    /// The player signed in or out, or the site ended the login, somewhere
    /// else in the app. Nothing if this one knows already. Writes a file, and
    /// may send events.
    pub fn login_now(&self, now: LoginNow) {
        if let Some(s) = &self.site {
            let _busy = Busy::with(self);
            s.login_now(now);
        }
    }

    /// Before each call to the trade site, so that the PoE 2 stash sync gives
    /// way to it. Hand the number to `trade_ended`.
    pub fn trade_started(&self) -> u64 {
        self.site.as_ref().map_or(0, |s| s.trade_started())
    }

    /// Its reply (kind, status, headers), or None when none came. `item`: what
    /// kind of item a price check was for.
    pub fn trade_ended(&self, token: u64, reply: Option<(TradeKind, u16, &woke_net::http::Headers)>, tool: Tool, item: Option<&str>) {
        if let Some(s) = &self.site {
            s.trade_ended(token, reply, tool, item);
        }
    }

    /// For the comparison: as if the log had these new lines.
    #[doc(hidden)]
    pub fn lines(&self, lines: &[String]) {
        if let Some(s) = &self.site {
            s.lines(lines);
        }
    }

    /// What today's app does once per run without being asked: a minute from
    /// now, price snapshots past three days go. The log starts with `config`.
    /// One started before for the same folder goes quiet, though something may
    /// still hold it: it follows no log and reads nothing by itself any more.
    pub fn start(&self) {
        let mut later = self.later.lock().anyway();
        if later.is_some() {
            return;
        }
        {
            let me = Started { kept: self.kept.clone(), left: self.left.clone(), log: Arc::downgrade(&self.log), site: self.site.as_ref().map_or(Weak::new(), Arc::downgrade) };
            let mut started = STARTED.lock().anyway();
            let before = started.iter().position(|s| s.kept == me.kept).map(|i| started.swap_remove(i));
            started.push(me);
            drop(started);
            if let Some(b) = before {
                b.left.store(true, SeqCst);
                b.log.upgrade().inspect(|l| l.stop());
                b.site.upgrade().inspect(|s| s.leave());
            }
        }
        let (stop, stopped) = channel::<()>();
        let files = self.files.clone();
        let run = move || {
            if stopped.recv_timeout(TRIM_AFTER) == Err(std::sync::mpsc::RecvTimeoutError::Timeout) {
                files.trim_prices(files::now_ms());
            }
        };
        *later = Some((stop, std::thread::Builder::new().name("old prices".into()).spawn(run).expect("a thread")));
    }

    /// The page's `CLIENT->MAIN::update-host-config`: which log to follow, if any.
    pub fn config(&self, cfg: &Value) {
        if cfg["wokeGameLog"] == json!(false) {
            self.log.stop();
        } else {
            self.follow_log(cfg["clientLog"].as_str());
        }
    }

    /// None finds the log by itself. The same as a page's config does, for
    /// when no page has sent one.
    pub fn follow_log(&self, path: Option<&str>) {
        if !self.left.load(SeqCst) {
            let path = path.filter(|p| woke_made_up::may(std::path::Path::new(p)));
            let path = path_for_game(path, self.game);
            if !path.is_empty() { woke_home::allow("the game's log", std::path::Path::new(path)) }
            self.log.follow(path);
            // Should another have been started just now.
            if self.left.load(SeqCst) {
                self.log.stop();
            }
        }
    }

    /// The game's window appeared.
    pub fn game_started(&self) {
        if !self.left.load(SeqCst) {
            self.log.game_started();
        }
    }

    /// Stops the log. `config` or `follow_log` starts it again.
    pub fn stop_log(&self) {
        self.log.stop();
    }

    /// For the app's own "game-files" answer, which also names the game's settings file.
    pub fn log_path(&self) -> Option<String> {
        self.log.path()
    }

    /// `start`'s own work, at once: how many snapshots went.
    pub fn trim_prices(&self, now_ms: i64) -> usize {
        self.files.trim_prices(now_ms)
    }

    /// None: not one of these. Any thread may ask, and the answer may take
    /// a while: it waits for the disk, and for a file another program holds.
    pub fn answer(&self, op: &str, args: &Value) -> Option<Result<Value, String>> {
        self.out(op, args).map(|r| r.and_then(Out::value))
    }

    /// The same as JSON text, to put into the page's message as it is. Quicker
    /// for the answers of megabytes (sessions, price files), which are text
    /// already.
    pub fn answer_text(&self, op: &str, args: &Value) -> Option<Result<String, String>> {
        self.out(op, args).map(|r| r.map(Out::text))
    }

    fn out(&self, op: &str, args: &Value) -> Option<Result<Out, String>> {
        let _busy = site::saves(op).then(|| Busy::with(self));
        if let Some(out) = self.site.as_ref().and_then(|s| s.answer(op, args)) {
            return Some(out);
        }
        let _busy = Busy::with(self);
        self.log_answer(op, args).map(|v| Ok(v.into())).or_else(|| self.files.answer(op, args, &|f| self.events.show_file(f)))
    }

    fn log_answer(&self, op: &str, args: &Value) -> Option<Value> {
        let read = |lines: &dyn Fn(&str) -> Option<Vec<String>>| {
            let path = self.log.path();
            let lines = path.as_deref().and_then(lines);
            json!({ "path": lines.as_ref().and(path), "lines": lines.unwrap_or_default() })
        };
        Some(match op {
            "game-log-tail" => read(&|p| log::read_tail(p, args["bytes"].as_f64(), Some(number(args.get("since"))))),
            "game-log-range" => read(&|p| log::read_range(p, number(args.get("from")), number(args.get("to")), args["sessions"] == json!(true))),
            "setup-game-logs" => {
                let game = args["game"].as_str().and_then(Game::from_id).unwrap_or(self.game);
                log::find_logs(args["quick"] == json!(true), game, self.game).iter().map(log::Found::json).collect()
            }
            _ => return None,
        })
    }

    /// Waits for the answers under way, so that quitting cuts no save short, and
    /// not for a read of the site. False: they took longer than this.
    pub fn flush(&self, within: Duration) -> bool {
        let busy = self.busy.lock().anyway();
        let done = !self.idle.wait_timeout_while(busy, within, |n| *n > 0).anyway().1.timed_out();
        if let Some(s) = &self.site {
            s.finish();
        }
        done
    }
}

impl Drop for Background {
    fn drop(&mut self) {
        self.log.on_lines(None);
        if let Some(s) = &self.site {
            s.stop();
        }
        if let Some((stop, thread)) = self.later.lock().anyway().take() {
            drop(stop);
            let _ = thread.join();
        }
    }
}
