//! What stays for as long as the app runs, whatever game starts in between.
//! The app makes a new `Background` for each game started; today's app has one
//! reader for the whole run. The site counts by player and address, not by
//! game or by how often we began anew, so what it told us is kept here.
use super::limit::{FETCH, Limiter, MAP_TAB, Options, SALES, SEARCH, STASH};
use super::prefs::Prefs;
use super::trade::{Allowance, Traffic};
use super::{poe2, sales};
use crate::game::Game;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use woke_base::sync::Anyway;

/// How often one game's parts have asked, and when.
#[derive(Default)]
pub struct Times {
    pub sales: Arc<Mutex<sales::Times>>,
    pub poe2: Arc<Mutex<poe2::Times>>,
    /// Of the last quiet read of the stash, also one that failed, so that it
    /// isn't tried at every hideout.
    pub stash: Arc<Mutex<f64>>,
    /// Of the last read of the character.
    pub character: Arc<Mutex<f64>>,
}

impl Times {
    /// Turned off and on again, it starts over, as in today's app. The site's
    /// own limits stay.
    pub fn forget(&self) {
        *self.sales.lock().anyway() = sales::Times::default();
        *self.poe2.lock().anyway() = poe2::Times::default();
        *self.stash.lock().anyway() = 0.;
        *self.character.lock().anyway() = 0.;
    }
}

pub type Shared = Arc<Mutex<Limiter>>;

pub struct AppRun {
    pub prefs: Arc<Prefs>,
    pub traffic: Arc<Traffic>,
    pub allowance: Arc<Allowance>,
    pub stash: Shared,
    pub map_tab: Shared,
    pub character: Shared,
    pub sales: Shared,
    pub search: Shared,
    pub fetch: Shared,
    times: [Times; 2],
}

/// One for each folder: the app has one, each test its own.
static RUNS: Mutex<Option<HashMap<PathBuf, Arc<AppRun>>>> = Mutex::new(None);

impl AppRun {
    pub fn of(kept: &Path) -> Arc<AppRun> {
        let limiter = |o: Options| Arc::new(Mutex::new(Limiter::new(o)));
        let new = || AppRun {
            prefs: Arc::new(Prefs::new(kept)),
            traffic: Arc::default(),
            allowance: Arc::default(),
            stash: limiter(STASH),
            map_tab: limiter(MAP_TAB),
            character: limiter(STASH),
            sales: limiter(SALES),
            search: limiter(SEARCH),
            fetch: limiter(FETCH),
            times: Default::default(),
        };
        RUNS.lock().anyway().get_or_insert_default().entry(kept.into()).or_insert_with(|| Arc::new(new())).clone()
    }

    pub fn times(&self, game: Game) -> &Times {
        &self.times[usize::from(game == Game::Poe2)]
    }
}
