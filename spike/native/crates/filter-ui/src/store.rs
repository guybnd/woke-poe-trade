//! Tables, builds and files, without a window. Everything is written below one
//! folder of the app's own: settings.json, history.json, hold.json, filters/.
use crate::areas::Areas;
use crate::move_log::{self, Logged, Who};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};
use woke_loot::compose::{Built, Config, HoldInput, Input, Mods, Snapshot, build};
use woke_loot::history::{self, Part, Timeline};
use woke_loot::id_mods::AffixTable;
use woke_loot::price_review;
use woke_loot::profiles::Profiles;
use woke_loot::rows::Row;
use woke_loot::step_hold::{self, StepHold};
use woke_loot::tuning::Game;
use woke_loot::{GameTables, dust, files, ranks, validate};
use woke_net::prices::book::PriceBook;

pub fn now() -> f64 { SystemTime::now().duration_since(UNIX_EPOCH).map_or(0., |d| d.as_millis() as f64) }

/// What a build reads from the app's own files: slow to load, then shared.
pub struct Tables { pub game: GameTables, pub affixes: Option<AffixTable>, pub areas: Areas, dust: Option<dust::Table> }
impl Tables {
    /// `public`: the app's public folder; the filter's own tables lie beside it, in `src`.
    pub fn load(public: &Path, game: Game) -> io::Result<Tables> {
        let one = game == Game::Poe1;
        Ok(Tables {
            game: GameTables::load(public.parent().unwrap_or(public), game)?,
            areas: Areas::load(public, !one),
            affixes: if one { ranks::json(&public.join("data/affix-tiers.json")).ok() } else { None },
            dust: if one { dust::Table::load(public).ok() } else { None },
        })
    }
}

/// Prices as the app has them now.
#[derive(Clone, Default)]
pub struct Market {
    pub prices: Option<Arc<Snapshot>>,
    pub league: String,
    /// When the prices are from, in ms since 1970.
    pub at: Option<f64>,
    /// League start mode's cap (`compose::league_start`), and the days left of it.
    pub start: Option<(usize, u32)>,
    /// poe.ninja's own rows: a price's week, and whether to doubt it.
    pub book: Option<Arc<PriceBook>>,
}

impl Market {
    /// Without league start mode when it's turned off for this league.
    pub fn heeding(mut self, cfg: &Config) -> Market {
        if cfg.presets.currency.start_off.as_deref() == Some(self.league.as_str()) { self.start = None }
        self
    }
}

pub fn make(t: &Tables, cfg: &Config, m: &Market, hold: Option<&StepHold>, start: bool, now: f64) -> Built {
    let doubt = |r: &Row| m.book.as_deref().is_some_and(|b| price_review::doubtful(r, b));
    build(&t.game, cfg, &Input {
        prices: m.prices.as_deref(),
        build: None,
        mods: t.affixes.as_ref().map(|table| Mods { table, seed: None }),
        hold: m.prices.as_ref().map(|_| HoldInput { hold, league: &m.league, now, doubt: Some(&doubt) }),
        start: m.start.map(|s| s.0).filter(|_| start),
        dust: t.dust.as_ref(),
    })
}
/// The text to write, or why the game would reject it.
pub fn checked(b: &Built) -> Result<String, String> {
    match validate::problems(b.game, &b.doc).first() {
        Some(p) => Err(p.to_string()),
        None => Ok(b.text()),
    }
}

/// The folder, and an order for its writes: they run on other threads, and an
/// older one never lands on a newer.
#[derive(Clone)]
pub struct Disk { pub dir: PathBuf, games: Option<PathBuf>, turns: Arc<Mutex<Turns>> }
#[derive(Default)]
struct Turns { given: HashMap<String, u64>, done: HashMap<String, u64> }
pub struct Turn { disk: Disk, name: String, n: u64 }
impl Disk {
    /// `kept`: the app's own folder.
    pub fn new(kept: &Path, game: Game) -> Disk {
        Disk { dir: kept.join("loot").join(if game == Game::Poe2 { "poe2" } else { "poe1" }), games: None, turns: Arc::default() }
    }
    /// Filters go into the game's own folder, all else stays in the app's.
    pub fn for_game(kept: &Path, game: Game, folder: PathBuf) -> Disk { Disk { games: Some(folder), ..Disk::new(kept, game) } }
    pub fn in_game(&self) -> bool { self.games.is_some() }
    pub fn filters(&self) -> PathBuf { self.games.clone().unwrap_or_else(|| self.dir.join("filters")) }
    /// Codes and filters saved for other players, and theirs to read.
    pub fn shared(&self) -> PathBuf { self.dir.join("shared") }
    pub fn read(&self, name: &str) -> Value {
        std::fs::read_to_string(self.dir.join(name)).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or(Value::Null)
    }
    /// Takes a place in line, on the thread that knows the order.
    pub fn turn(&self, name: &str) -> Turn {
        let mut t = self.turns.lock().unwrap();
        let n = t.given.entry(name.into()).or_default();
        *n += 1;
        Turn { n: *n, disk: self.clone(), name: name.into() }
    }
}
impl Turn {
    pub fn write(self, text: &str) -> io::Result<()> {
        let mut t = self.disk.turns.lock().unwrap();
        if t.done.get(&self.name).is_some_and(|d| *d > self.n) { return Ok(()) }
        std::fs::create_dir_all(&self.disk.dir)?;
        let (path, tmp) = (self.disk.dir.join(&self.name), self.disk.dir.join(format!("{}.tmp", self.name)));
        std::fs::write(&tmp, text)?;
        std::fs::rename(tmp, path)?;
        t.done.insert(self.name, self.n);
        Ok(())
    }
}
/// The versions of our files the game still runs, by path: what each held before
/// a write the game wasn't told of. For as long as the app runs, since a file is
/// also kept up with prices while no window has its filter open.
static HELD: Mutex<Option<HashMap<PathBuf, Arc<str>>>> = Mutex::new(None);
pub fn held(disk: &Disk, name: &str) -> Option<Arc<str>> { HELD.lock().unwrap().as_ref()?.get(&disk.filters().join(name)).cloned() }
/// The game has read the file as it is now.
pub fn unhold(disk: &Disk, name: &str) { if let Some(h) = HELD.lock().unwrap().as_mut() { h.remove(&disk.filters().join(name)); } }

/// Writes a filter into its folder. True when the file is new. `keep`: the game
/// runs on with the version there, so that one is held on to.
pub fn write_filter(disk: &Disk, name: &str, text: &str, keep: bool) -> io::Result<bool> {
    std::fs::create_dir_all(disk.filters())?;
    if keep && held(disk, name).is_none() && let Some(old) = files::read(&disk.filters(), name, false).ok().filter(|t| t != text) {
        HELD.lock().unwrap().get_or_insert_default().insert(disk.filters().join(name), old.into());
    }
    files::write(&disk.filters(), name, text)
}

/// Saved settings, or a new player's.
pub struct Saved { pub profiles: Profiles, pub cfg: Config, pub timeline: Timeline, pub saves: Vec<Value>, pub hold: Option<StepHold> }
pub fn history_file(profile: u64) -> String { format!("{}.json", history::doc_key(profile)) }
pub fn read(disk: &Disk, t: &Tables) -> Saved {
    let game = t.game.game;
    let v = disk.read("settings.json");
    let fresh = !v.is_object();
    let mut profiles = Profiles::read(if fresh { json!({}) } else { v }, game);
    let mut cfg = if fresh { Config::fresh(game) } else { profiles.settings().own(game) };
    cfg.settle(&t.game);
    profiles.keep(&cfg);
    let kept = disk.read(&history_file(profiles.active()));
    Saved { timeline: Timeline::read(&kept), saves: history::read_saves(&kept["saves"]), hold: StepHold::read(&disk.read("hold.json")), cfg, profiles }
}

/// What the last save wrote, kept in the settings.
#[derive(Debug, Clone, PartialEq)]
pub struct LastSave { pub settings: Part, pub level: usize, pub step: f64, pub prices_at: Option<f64>, pub league: Option<String> }
pub fn last_save(rest: &serde_json::Map<String, Value>) -> Option<LastSave> {
    Some(LastSave {
        settings: rest.get("savedSettings")?.as_object()?.clone(),
        level: rest.get("savedLevel").and_then(Value::as_u64).unwrap_or(1).min(6) as usize,
        step: rest.get("savedStepTs").and_then(Value::as_f64).unwrap_or(0.),
        prices_at: rest.get("savedPricesAt").and_then(Value::as_f64),
        league: rest.get("savedPricesLeague").and_then(Value::as_str).map(Into::into),
    })
}
pub fn put_last_save(rest: &mut serde_json::Map<String, Value>, s: Option<LastSave>) {
    let (a, b, c, d, e) = match s {
        Some(s) => (Value::Object(s.settings), json!(s.level), json!(s.step), json!(s.prices_at), json!(s.league)),
        None => Default::default(),
    };
    for (k, v) in [("savedSettings", a), ("savedLevel", b), ("savedStepTs", c), ("savedPricesAt", d), ("savedPricesLeague", e)] { rest.insert(k.into(), v); }
}
/// The settings the file in the game was written with.
fn as_saved(profiles: &Profiles, game: Game) -> Option<Config> {
    let mut v = profiles.config.clone();
    let s = last_save(v.as_object()?)?;
    history::put(&mut v, &s.settings);
    let mut cfg = Config::read(&v, game).own(game);
    cfg.level = s.level;
    Some(cfg)
}
/// Rewrites the saved filter at new prices with no window open: loads what it
/// needs and drops it again. False when nothing was ever saved, which costs
/// one small read. Slow: never on the window's thread.
pub fn keep_written(public: &Path, disk: &Disk, game: Game, m: &Market) -> io::Result<bool> {
    let stamp = disk.turn("settings.json");
    let v = disk.read("settings.json");
    if m.prices.is_none() || !v["savedSettings"].is_object() || crate::Filter::too_old(m.at) { return Ok(false) }
    let mut kept = v.clone();
    let profiles = Profiles::read(v, game);
    let Some(cfg) = as_saved(&profiles, game) else { return Ok(false) };
    let t = Tables::load(public, game)?;
    let m = &m.clone().heeding(&cfg);
    let hold = StepHold::read(&disk.read("hold.json"));
    let turn = disk.turn("hold.json");
    let b = make(&t, &cfg, m, hold.as_ref(), true, now());
    write_filter(disk, &profiles.file(profiles.active()), &checked(&b).map_err(io::Error::other)?, disk.in_game())?;
    // Whose prices the file has now, for the dock's note about old ones.
    (kept["savedPricesAt"], kept["savedPricesLeague"]) = (json!(m.at), json!(m.league));
    stamp.write(&kept.to_string())?;
    if let Some(h) = &b.hold {
        // Before the hold: the next build no longer sees them as moves. A log that can't be written holds nothing up.
        let _ = move_log::append(disk, &h.league, &b.moved.iter().map(|m| Logged::moved(m, Who::Auto, m.at)).collect::<Vec<_>>());
        turn.write(&step_hold::save(h, game == Game::Poe2).to_string())?;
    }
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn temp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("woke-filter-ui-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        d
    }
    #[test]
    fn an_older_write_never_lands_on_a_newer() {
        let dir = temp("turns");
        let d = Disk::new(&dir, Game::Poe1);
        let (a, b) = (d.turn("x.json"), d.turn("x.json"));
        b.write("2").unwrap();
        a.write("1").unwrap();
        assert_eq!(d.read("x.json"), 2);
        assert!(!dir.join("loot/poe2").exists());
        std::fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn the_version_the_game_runs_is_held() {
        let dir = temp("held");
        let d = Disk::for_game(&dir, Game::Poe1, dir.join("game"));
        let held = || held(&d, "a.filter").map(|t| t.to_string());
        assert!(d.in_game() && write_filter(&d, "a.filter", "1", true).unwrap());
        assert_eq!(held(), None);
        // Two writes the game wasn't told of: it still runs the first.
        write_filter(&d, "a.filter", "1", true).unwrap();
        assert_eq!(held(), None);
        write_filter(&d, "a.filter", "2", true).unwrap();
        write_filter(&d, "a.filter", "3", true).unwrap();
        assert_eq!(held().as_deref(), Some("1"));
        assert_eq!(std::fs::read_to_string(dir.join("game/a.filter")).unwrap(), "3");
        unhold(&d, "a.filter");
        assert_eq!(held(), None);
        assert!(!Disk::new(&dir, Game::Poe1).in_game());
        std::fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn a_save_is_remembered() {
        let mut rest = serde_json::Map::new();
        assert_eq!(last_save(&rest), None);
        let s = LastSave { settings: Part::new(), level: 3, step: 5., prices_at: None, league: None };
        put_last_save(&mut rest, Some(s.clone()));
        assert_eq!(last_save(&rest), Some(s));
        put_last_save(&mut rest, None);
        assert_eq!(last_save(&rest), None);
    }
    #[test]
    fn nothing_saved_nothing_loaded() {
        let d = Disk::new(&temp("none"), Game::Poe2);
        let m = Market { prices: Some(Arc::default()), ..Market::default() };
        // The folder isn't there: loading any table would fail.
        assert!(!keep_written(Path::new("nowhere/public"), &d, Game::Poe2, &m).unwrap());
    }
}
