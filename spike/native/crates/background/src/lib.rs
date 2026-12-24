//! The work today's app does behind its browser windows. See README.md for
//! the messages, how to connect it, and what has to run all the time.
mod game;
pub mod log;
mod time;

pub use game::{Game, game_of_path, path_for_game};

use serde_json::{Value, json};
use std::path::PathBuf;
use std::sync::Arc;

/// Given by the app: takes an event's name and payload to the windows, as
/// today's page expects them. Called from this crate's own threads.
pub trait Events: Send + Sync {
    fn send(&self, name: &str, payload: Value);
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

/// Starts nothing by itself: no thread, no look at a file and no timer until
/// `config` or `follow_log` asks for the log. Dropping it stops everything.
pub struct Background {
    game: Game,
    log: log::Follower,
}

impl Background {
    /// `kept`: the app's own folder, where today's app has its userData.
    pub fn new(_kept: PathBuf, game: Game, events: Arc<dyn Events>) -> Self {
        Background { game, log: log::Follower::new(game, events) }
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
        self.log.follow(path_for_game(path, self.game));
    }

    /// The game's window appeared.
    pub fn game_started(&self) {
        self.log.game_started();
    }

    /// Stops the log. `config` or `follow_log` starts it again.
    pub fn stop_log(&self) {
        self.log.stop();
    }

    /// None: not one of these. Any thread may ask, and the answer may take
    /// a while: the biggest reads go through megabytes of log.
    pub fn answer(&self, op: &str, args: &Value) -> Option<Result<Value, String>> {
        Some(Ok(match op {
            "game-log-tail" => {
                let path = self.log.path();
                let since = Some(number(args.get("since")));
                let lines = path.as_deref().and_then(|p| log::read_tail(p, args["bytes"].as_f64(), since));
                json!({ "path": lines.as_ref().and(path), "lines": lines.unwrap_or_default() })
            }
            "game-log-range" => {
                let path = self.log.path();
                let (from, to) = (number(args.get("from")), number(args.get("to")));
                let lines = path.as_deref().and_then(|p| log::read_range(p, from, to, args["sessions"] == json!(true)));
                json!({ "path": lines.as_ref().and(path), "lines": lines.unwrap_or_default() })
            }
            "setup-game-logs" => {
                let game = args["game"].as_str().and_then(Game::from_id).unwrap_or(self.game);
                log::find_logs(args["quick"] == json!(true), game, self.game).iter().map(log::Found::json).collect()
            }
            _ => return None,
        }))
    }

    /// For the app's own "game-files" answer, which also names the game's settings file.
    pub fn log_path(&self) -> Option<String> {
        self.log.path()
    }
}
