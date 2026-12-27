//! Tables, builds and files, without a window. Everything is written below one
//! folder of the app's own: settings.json, history.json, hold.json, filters/.
use crate::areas::Areas;
use crate::move_log::{self, Logged, Who};
use crate::before::{self, Place, Wrote};
use crate::sound;
use serde_json::{Value, json};
use std::collections::HashMap;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};
use woke_loot::build_rules::{BuildInput, Switches};
use woke_loot::compose::{Built, Config, HoldInput, Input, Mods, Snapshot, build};
use woke_loot::history::{self, Part, Timeline};
use woke_loot::id_mods::AffixTable;
use woke_loot::price_review;
use woke_loot::profiles::Profiles;
use woke_loot::rows::Row;
use woke_loot::step_hold::{self, StepHold};
use woke_loot::tuning::Game;
use woke_loot::{GameTables, dust, files, js, ranks, validate};
use woke_net::prices::book::PriceBook;
use woke_base::sync::Anyway;

pub fn now() -> f64 { SystemTime::now().duration_since(UNIX_EPOCH).map_or(0., |d| d.as_millis() as f64) }

/// What a build reads from the app's own files: slow to load, then shared.
pub struct Tables { pub game: GameTables, pub affixes: Option<AffixTable>, pub areas: Areas, /** What an update changes under your settings: another one, and a saved filter is written again. */ pub stamp: String, dust: Option<dust::Table> }
static VERSION: OnceLock<String> = OnceLock::new();
/// The app's version, told once at the start: each update writes a saved filter once.
pub fn app_version(v: &str) { let _ = VERSION.set(v.into()); }
/// A default that must reach the file without an update (defaults-stamp.ts).
const DEFAULTS_V: u32 = 2;
fn stamp(r: &ranks::Ranks, app: Option<&str>) -> String {
    let mut v = vec![json!(DEFAULTS_V), json!(r.x1), json!(r.x2), json!(r.r1), json!(r.r2), json!(r.r3)];
    v.extend(app.map(|a| json!(a)));
    js::base36(js::hash(&Value::Array(v).to_string()))
}
impl Tables {
    /// `public`: the app's public folder; the filter's own tables lie beside it, in `src`.
    pub fn load(public: &Path, game: Game) -> io::Result<Tables> {
        let one = game == Game::Poe1;
        let tables = GameTables::load(public.parent().unwrap_or(public), game)?;
        Ok(Tables {
            stamp: stamp(&tables.ranks, VERSION.get().map(|v| v.as_str())),
            game: tables,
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
    /// The build in use, as its rules read it: none in use is `Some(None)`,
    /// and `None` that nobody has looked yet.
    pub build: Option<Option<Arc<BuildInput>>>,
}

impl Market {
    /// Without league start mode when it's turned off for this league.
    pub fn heeding(mut self, cfg: &Config) -> Market {
        // A median move crossing the line again must not switch the mode on and off.
        static SETTLED: Mutex<std::collections::BTreeSet<String>> = Mutex::new(std::collections::BTreeSet::new());
        let mut settled = SETTLED.lock().anyway();
        if self.start.is_none() && self.prices.as_ref().is_some_and(|p| woke_loot::compose::settled(&p.items)) { settled.insert(self.league.clone()); }
        if settled.contains(&self.league) { self.start = None }
        if cfg.presets.currency.start_off.as_deref() == Some(self.league.as_str()) { self.start = None }
        self
    }
    /// Another build in use, or another switch of its rules, is another mark (store.ts, `buildSig`).
    pub fn build_mark(&self, on: &Switches) -> String {
        let said = self.build.as_ref().and_then(|b| b.as_deref()).map_or_else(|| "null".into(), |b| serde_json::to_string(&(b, on)).unwrap_or_default());
        js::base36(js::hash(&said))
    }
    /// A filter saved with a build isn't written again before that one is read.
    pub fn build_waits(&self, saved: &LastSave) -> bool { self.build.is_none() && saved.build.as_deref().is_some_and(|b| b != self.build_mark(&Switches::default())) }
}

pub fn make(t: &Tables, cfg: &Config, m: &Market, hold: Option<&StepHold>, start: bool, now: f64) -> Built {
    let doubt = |r: &Row| m.book.as_deref().is_some_and(|b| price_review::doubtful(r, b));
    build(&t.game, cfg, &Input {
        prices: m.prices.as_deref(),
        build: m.build.as_ref().and_then(|b| b.as_deref()),
        mods: t.affixes.as_ref().map(|table| Mods { table, seed: None }),
        hold: m.prices.as_ref().map(|_| HoldInput { hold, league: &m.league, now, doubt: Some(&doubt) }),
        start: m.start.map(|s| s.0).filter(|_| start),
        dust: t.dust.as_ref(),
    })
}
/// The text to write, or why the game would reject it.
pub fn checked(b: &Built) -> Result<String, String> {
    validate::why_not(b.game, &b.doc).map_or_else(|| Ok(b.text()), Err)
}

/// The folder, and an order for its writes: they run on other threads, and an
/// older one never lands on a newer.
#[derive(Clone)]
pub struct Disk { pub dir: PathBuf, games: Option<Games>, turns: Arc<Turns> }
/// `home`: where the game keeps its settings, and filters unless you named another folder.
#[derive(Clone)]
struct Games { home: PathBuf, filters: PathBuf }
impl Games {
    fn at(home: PathBuf, named: Option<PathBuf>) -> Games {
        let filters = named.unwrap_or_else(|| home.clone());
        woke_home::allow("the folder for filters", &filters);
        Games { home, filters }
    }
}
/// `done` is held for as long as a write takes; the window's thread only ever asks for `given`.
#[derive(Default)]
struct Turns { given: Mutex<HashMap<String, u64>>, done: Mutex<HashMap<String, u64>>, /** The newest that is sure to be written: those before it needn't be. */ sure: Mutex<HashMap<String, u64>> }
impl Turns {
    /// One line for a folder, however often it's opened: a rewrite with no window open lands before what the window writes next.
    fn of(kept: &Path, game: Game) -> Arc<Turns> {
        static ALL: Mutex<Option<HashMap<(PathBuf, bool), Arc<Turns>>>> = Mutex::new(None);
        ALL.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_default().entry((kept.into(), game == Game::Poe2)).or_default().clone()
    }
}
const SETTINGS: &str = "settings.json";
/// As they were at the last start that could read them.
const BACKUP: &str = "settings.backup.json";
pub struct Turn { disk: Disk, name: String, n: u64 }
impl Disk {
    /// `kept`: the app's own folder.
    pub fn new(kept: &Path, game: Game) -> Disk {
        Disk { dir: kept.join("loot").join(if game == Game::Poe2 { "poe2" } else { "poe1" }), games: None, turns: Turns::of(kept, game) }
    }
    /// The app's own folder, as it was given.
    pub fn kept(&self) -> &Path { self.dir.parent().and_then(Path::parent).unwrap_or(&self.dir) }
    /// Filters go into the game's own folder, all else stays in the app's.
    /// `home`: its folder in Documents\My Games. The filter folder in your
    /// settings comes first; neither is ever made here.
    pub fn for_game(kept: &Path, game: Game, home: PathBuf) -> Disk {
        let disk = Disk::new(kept, game);
        let named = disk.read("settings.json")["folder"].as_str().map(str::trim).filter(|f| !f.is_empty()).map(PathBuf::from).filter(|f| woke_made_up::may(f));
        Disk { games: Some(Games::at(home, named)), ..disk }
    }
    /// The same, with filters in another folder, or where the game has them.
    pub fn in_folder(&self, named: Option<&str>) -> Disk {
        let games = self.games.as_ref().map(|g| Games::at(g.home.clone(), named.map(str::trim).filter(|f| !f.is_empty() && woke_made_up::may(Path::new(f))).map(PathBuf::from)));
        Disk { games, ..self.clone() }
    }
    pub fn home(&self) -> Option<PathBuf> { Some(self.games.as_ref()?.home.clone()) }
    pub fn in_game(&self) -> bool { self.games.is_some() }
    pub fn filters(&self) -> PathBuf { self.games.as_ref().map_or_else(|| self.dir.join("filters"), |g| g.filters.clone()) }
    /// Codes and filters saved for other players, and theirs to read.
    pub fn shared(&self) -> PathBuf { self.dir.join("shared") }
    /// What nobody misses: null when it isn't there, or can't be read.
    pub fn read(&self, name: &str) -> Value { self.strict(name).unwrap_or(Value::Null) }
    /// Null when it isn't there. One that is and can't be read is an error: nothing is written over it.
    pub fn strict(&self, name: &str) -> io::Result<Value> {
        let Some(bytes) = woke_base::file::read(&self.dir.join(name))? else { return Ok(Value::Null) };
        serde_json::from_slice(&bytes).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, format!("{name}: {e}")))
    }
    /// The same, with a damaged one put aside for you: null then, and true.
    pub fn mended(&self, name: &str) -> io::Result<(Value, bool)> {
        match self.strict(name) {
            Err(e) if e.kind() == io::ErrorKind::InvalidData => {
                let file = self.dir.join(name);
                std::fs::rename(&file, woke_base::file::broken(&file))?;
                Ok((Value::Null, true))
            }
            v => Ok((v?, false)),
        }
    }
    /// Your settings, or those of the last start when the file is damaged, with what to say then.
    fn settings(&self) -> io::Result<(Value, Option<&'static str>)> {
        let v = match self.strict(SETTINGS) {
            Err(e) if e.kind() == io::ErrorKind::InvalidData => {
                let (file, old) = (self.dir.join(SETTINGS), self.read(BACKUP));
                if !old.is_object() {
                    self.mended(SETTINGS)?;
                    return Ok((Value::Null, Some("Your filter settings file was damaged, so the filter starts afresh. The damaged file is kept beside it.")));
                }
                // The damaged one stays until the other is on the disk: whatever fails here, the next try finds it again.
                std::fs::copy(&file, woke_base::file::broken(&file))?;
                woke_base::file::keep(&file, old.to_string().as_bytes())?;
                return Ok((old, Some("Your filter settings file was damaged, so these are the ones from the last start. The damaged file is kept beside it.")));
            }
            v => v?,
        };
        if v.is_object() { let _ = woke_base::file::cache(&self.dir.join(BACKUP), v.to_string().as_bytes()); }
        Ok((v, None))
    }
    /// Takes a place in line, on the thread that knows the order.
    pub fn turn(&self, name: &str) -> Turn {
        let mut given = self.turns.given.lock().unwrap_or_else(|e| e.into_inner());
        let n = given.entry(name.into()).or_default();
        *n += 1;
        Turn { n: *n, disk: self.clone(), name: name.into() }
    }
    /// The same for a write that is on its way for certain: older ones still in line give way to it.
    pub fn sure_turn(&self, name: &str) -> Turn {
        let t = self.turn(name);
        self.turns.sure.lock().unwrap_or_else(|e| e.into_inner()).insert(t.name.clone(), t.n);
        t
    }
}
impl Turn {
    pub fn write(self, text: &str) -> io::Result<()> {
        let mut done = self.disk.turns.done.lock().unwrap_or_else(|e| e.into_inner());
        let later = |m: &HashMap<String, u64>| m.get(&self.name).is_some_and(|n| *n > self.n);
        if later(&done) || later(&self.disk.turns.sure.lock().unwrap_or_else(|e| e.into_inner())) { return Ok(()) }
        woke_base::file::keep(&self.disk.dir.join(&self.name), text.as_bytes())?;
        done.insert(self.name, self.n);
        Ok(())
    }
}
/// The versions of our files the game still runs, by path: what each held before
/// a write the game wasn't told of. For as long as the app runs, since a file is
/// also kept up with prices while no window has its filter open.
static HELD: Mutex<Option<HashMap<String, (Arc<str>, Why)>>> = Mutex::new(None);
/// What a write nobody asked for brought (auto-note.ts).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Why { pub prices: bool, pub update: bool }
impl Why {
    /// Next to the last save.
    pub fn since(last: &LastSave, stamp: &str, prices_at: Option<f64>) -> Why { Why { prices: prices_at.is_some() && prices_at != last.prices_at, update: last.defaults.as_deref() != Some(stamp) } }
    pub fn note(self) -> &'static str {
        match (self.prices, self.update) {
            (true, true) => "Loot filter updated with new prices and an app update.",
            (true, false) => "Loot filter updated with new prices.",
            (false, true) => "Loot filter updated with an app update.",
            _ => "Loot filter updated.",
        }
    }
}
pub fn held(disk: &Disk, name: &str) -> Option<Arc<str>> { HELD.lock().anyway().as_ref()?.get(&before::key(&disk.filters().join(name))).map(|h| h.0.clone()) }
pub fn held_why(disk: &Disk, name: &str) -> Option<Why> { HELD.lock().anyway().as_ref()?.get(&before::key(&disk.filters().join(name))).map(|h| h.1) }
/// The game has read the file as it is now.
pub fn unhold(disk: &Disk, name: &str) { unhold_at(&disk.filters().join(name)) }
pub(crate) fn unhold_at(path: &Path) { if let Some(h) = HELD.lock().anyway().as_mut() { h.remove(&before::key(path)); } }

/// Writes a filter into its folder. In the game's, what someone else wrote there is
/// kept first (before.rs). `keep`: the game runs on with the version there, so that
/// one is held on to, with why. `place`: taken where the order of writes is known.
pub fn write_filter(disk: &Disk, name: &str, text: &str, keep: Option<Why>, place: Place) -> io::Result<Wrote> { write_with(disk, name, text, keep, place, || ()) }
/// The same. `sounds` puts what it plays beside it in the game's folder: once the copy
/// of what was there is safe, before the filter. Not for a filter that isn't written.
pub fn write_with(disk: &Disk, name: &str, text: &str, keep: Option<Why>, place: Place, sounds: impl FnOnce()) -> io::Result<Wrote> {
    let dir = disk.filters();
    if !disk.in_game() {
        std::fs::create_dir_all(&dir)?;
        return files::write(&dir, name, text).map(|new| Wrote { new, ..Wrote::default() });
    }
    if !dir.is_dir() { return Err(io::Error::new(io::ErrorKind::NotFound, format!("there is no filter folder at {}", dir.display()))) }
    before::put(disk, &files::filter_path(&dir, name)?, text, place, || { sounds(); if let Some(why) = keep {
        let at = before::key(&dir.join(name));
        let old = if held(disk, name).is_none() { files::read(&dir, name, false).ok().filter(|t| t != text) } else { None };
        let mut held = HELD.lock().anyway();
        let held = held.get_or_insert_default();
        if let Some(old) = old { held.insert(at.clone(), (old.into(), Why::default())); }
        if let Some((_, w)) = held.get_mut(&at) { *w = Why { prices: w.prices || why.prices, update: w.update || why.update } }
    } })
}

/// Saved settings, or a new player's.
pub struct Saved { pub profiles: Profiles, pub cfg: Config, pub timeline: Timeline, pub saves: Vec<Value>, pub hold: Option<StepHold>, /** What to say when the settings file was damaged. */ pub damaged: Option<&'static str> }
pub fn history_file(profile: u64) -> String { format!("{}.json", history::doc_key(profile)) }
/// Fails when what is there can't be read just now: a new player's settings must not go over yours.
pub fn read(disk: &Disk, t: &Tables) -> io::Result<Saved> {
    let game = t.game.game;
    let (v, damaged) = disk.settings()?;
    let fresh = !v.is_object();
    let mut profiles = Profiles::read(if fresh { json!({}) } else { v }, game);
    let mut cfg = if fresh { Config::fresh(game) } else { profiles.settings().own(game) };
    cfg.settle(&t.game);
    profiles.keep(&cfg);
    let kept = disk.mended(&history_file(profiles.active()))?.0;
    let hold = StepHold::read(&disk.mended("hold.json")?.0);
    Ok(Saved { timeline: Timeline::read(&kept), saves: history::read_saves(&kept["saves"]), hold, cfg, profiles, damaged })
}

/// What the last save wrote, kept in the settings.
#[derive(Debug, Clone, PartialEq)]
pub struct LastSave { pub settings: Part, pub level: usize, pub step: f64, pub prices_at: Option<f64>, pub league: Option<String>, pub defaults: Option<String>, /** `Market::build_mark`. */ pub build: Option<String> }
pub fn last_save(rest: &serde_json::Map<String, Value>) -> Option<LastSave> {
    Some(LastSave {
        settings: rest.get("savedSettings")?.as_object()?.clone(),
        level: rest.get("savedLevel").and_then(Value::as_u64).unwrap_or(1).min(6) as usize,
        step: rest.get("savedStepTs").and_then(Value::as_f64).unwrap_or(0.),
        prices_at: rest.get("savedPricesAt").and_then(Value::as_f64),
        league: rest.get("savedPricesLeague").and_then(Value::as_str).map(Into::into),
        defaults: rest.get("savedDefaultsSig").and_then(Value::as_str).map(Into::into),
        build: rest.get("savedBuildSig").and_then(Value::as_str).map(Into::into),
    })
}
pub fn put_last_save(rest: &mut serde_json::Map<String, Value>, s: Option<LastSave>) {
    let (a, b, c, d, e, f, g) = match s {
        Some(s) => (Value::Object(s.settings), json!(s.level), json!(s.step), json!(s.prices_at), json!(s.league), json!(s.defaults), json!(s.build)),
        None => Default::default(),
    };
    for (k, v) in [("savedSettings", a), ("savedLevel", b), ("savedStepTs", c), ("savedPricesAt", d), ("savedPricesLeague", e), ("savedDefaultsSig", f), ("savedBuildSig", g)] { rest.insert(k.into(), v); }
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
/// needs and drops it again. False when nothing was ever saved there, which costs
/// one small read. Slow: never on the window's thread.
pub fn keep_written(public: &Path, disk: &Disk, game: Game, m: &Market) -> io::Result<bool> {
    let (stamp, place) = (disk.turn("settings.json"), before::place(false));
    let v = disk.strict("settings.json")?;
    if m.prices.is_none() || !v["savedSettings"].is_object() || crate::Filter::too_old(m.at) { return Ok(false) }
    let mut kept = v.clone();
    let profiles = Profiles::read(v, game);
    if before::waits_for_save(disk, &profiles.file(profiles.active())).is_some() { return Ok(false) }
    let Some(cfg) = as_saved(&profiles, game) else { return Ok(false) };
    // Another build than it was saved with waits for Save, as your changes do.
    let saved = kept.as_object().and_then(last_save);
    if saved.as_ref().is_some_and(|s| m.build_waits(s) || m.build.is_some() && s.build.as_ref().is_some_and(|b| *b != m.build_mark(&cfg.build_rules))) { return Ok(false) }
    let t = Tables::load(public, game)?;
    let m = &m.clone().heeding(&cfg);
    let hold = StepHold::read(&disk.strict("hold.json")?);
    let turn = disk.turn("hold.json");
    let b = make(&t, &cfg, m, hold.as_ref(), true, now());
    let why = saved.map(|s| Why::since(&s, &t.stamp, m.at)).unwrap_or_default();
    let text = checked(&b).map_err(io::Error::other)?;
    let wrote = write_with(disk, &profiles.file(profiles.active()), &text, disk.in_game().then_some(why), place, || { let _ = sound::install_all(public, &disk.filters(), &b.doc); })?;
    // Newer things were said meanwhile.
    if wrote.late || wrote.waits { return Ok(false) }
    // Whose prices the file has now, for the dock's note about old ones.
    (kept["savedPricesAt"], kept["savedPricesLeague"], kept["savedDefaultsSig"]) = (json!(m.at), json!(m.league), json!(t.stamp));
    // What the safety net goes by when prices are missing.
    if let Some(l) = &b.net_fresh {
        if !kept["safetyNet"].is_object() { kept["safetyNet"] = json!({}) }
        kept["safetyNet"]["last"] = json!(l);
    }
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
    /// Settings that can't be read are never taken for a new player's.
    #[test]
    fn settings_outlive_a_bad_read() {
        for game in [Game::Poe1, Game::Poe2] {
            let dir = temp(&format!("bad-{}", game == Game::Poe2));
            let d = Disk::new(&dir, game);
            let file = d.dir.join(SETTINGS);
            assert_eq!(d.settings().unwrap(), (Value::Null, None));
            d.turn(SETTINGS).write(r#"{"mine":1}"#).unwrap();
            assert_eq!(d.settings().unwrap(), (json!({ "mine": 1 }), None));
            // Damaged: put aside, and those of the last start are in use.
            std::fs::write(&file, "{ half").unwrap();
            assert!(d.strict(SETTINGS).is_err());
            assert!(matches!(d.settings().unwrap(), (v, Some(_)) if v == json!({ "mine": 1 })));
            // The next start has them too.
            assert_eq!(d.settings().unwrap(), (json!({ "mine": 1 }), None));
            assert!(std::fs::read_dir(&d.dir).unwrap().any(|f| std::fs::read(f.unwrap().path()).unwrap() == b"{ half"));
            // There, and not to be read.
            std::fs::remove_file(&file).unwrap();
            std::fs::create_dir(&file).unwrap();
            assert!(d.settings().is_err() && file.is_dir());
            std::fs::remove_dir_all(dir).unwrap();
        }
    }
    #[test]
    fn the_version_the_game_runs_is_held() {
        let dir = temp("held");
        let d = Disk::for_game(&dir, Game::Poe1, dir.join("game"));
        let held = || held(&d, "a.filter").map(|t| t.to_string());
        let p = Why { prices: true, ..Why::default() };
        // The game's folder is never made here.
        assert!(write_filter(&d, "a.filter", "1", None, before::place(true)).is_err() && !dir.join("game").exists());
        std::fs::create_dir_all(dir.join("game")).unwrap();
        assert!(d.in_game() && write_filter(&d, "a.filter", "1", Some(p), before::place(true)).unwrap().new);
        assert_eq!(held(), None);
        // Two writes the game wasn't told of: it still runs the first.
        write_filter(&d, "a.filter", "1", Some(p), before::place(true)).unwrap();
        assert_eq!(held(), None);
        write_filter(&d, "a.filter", "2", Some(p), before::place(true)).unwrap();
        write_filter(&d, "a.filter", "3", Some(Why { update: true, ..Why::default() }), before::place(true)).unwrap();
        assert_eq!(held_why(&d, "a.filter").unwrap().note(), "Loot filter updated with new prices and an app update.");
        assert_eq!(held().as_deref(), Some("1"));
        assert_eq!(std::fs::read_to_string(dir.join("game/a.filter")).unwrap(), "3");
        unhold(&d, "a.filter");
        assert_eq!(held(), None);
        assert!(!Disk::new(&dir, Game::Poe1).in_game());
        std::fs::remove_dir_all(dir).unwrap();
    }
    /// A test that names a real folder, in the page's settings or the filter's own, ends there and then.
    #[test]
    fn a_test_never_saves_outside_its_own_folders() {
        const PART: &str = "WOKE_FILTERS_WHERE";
        let two = |g: &str| if g == "poe2" { Game::Poe2 } else { Game::Poe1 };
        if let Ok(part) = std::env::var(PART) {
            let (how, game) = part.split_once(' ').unwrap();
            let (home, kept) = (woke_home::at("Documents/My Games/PoE").unwrap(), PathBuf::from(std::env::var_os(woke_home::KEPT).unwrap()));
            let outside = kept.parent().unwrap().join("the player's");
            let disk = Disk::new(&kept, two(game));
            if how == "saved" { disk.turn("settings.json").write(&json!({ "folder": outside }).to_string()).unwrap() }
            let disk = Disk::for_game(&kept, two(game), if how == "home" { outside.clone() } else { home });
            if how == "named" { disk.in_folder(outside.to_str()); }
            return;
        }
        let dir = temp("outside");
        for d in ["home/Documents/My Games/PoE", "kept", "the player's"] { std::fs::create_dir_all(dir.join(d)).unwrap() }
        for game in ["poe1", "poe2"] {
            for (how, code) in [("fine", 0), ("named", woke_home::REFUSED), ("saved", woke_home::REFUSED), ("home", woke_home::REFUSED)] {
                let run = std::process::Command::new(std::env::current_exe().unwrap()).args(["--exact", "store::tests::a_test_never_saves_outside_its_own_folders", "--nocapture"])
                    .env(PART, format!("{how} {game}")).env(woke_home::HOME, dir.join("home")).env(woke_home::KEPT, dir.join("kept")).env_remove("WOKE_APP_ID").output().unwrap();
                assert_eq!(run.status.code(), Some(code), "{how} {game}: {}", String::from_utf8_lossy(&run.stderr));
                let _ = std::fs::remove_dir_all(dir.join("kept/loot"));
            }
        }
        std::fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn a_save_is_remembered() {
        let mut rest = serde_json::Map::new();
        assert_eq!(last_save(&rest), None);
        let s = LastSave { settings: Part::new(), level: 3, step: 5., prices_at: None, league: None, defaults: Some("x".into()), build: Some("y".into()) };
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
