//! What is played now: the one value everything that depends on a game or a
//! league is given, instead of being told of each by hand.
use crate::Game;
use std::sync::Arc;

/// Never changed: another game or league is another one. Something kept for a
/// league is kept under `key`, so what was found for one can't show in another.
#[derive(Clone, Debug, PartialEq)]
pub struct Played {
    pub game: Game,
    /// As poe.ninja and the trade site name it; empty until it's known.
    pub league: Arc<str>,
    /// The league poe.ninja's prices are for. None: it has none for this one (a private or
    /// Ruthless league).
    pub priced: Option<Arc<str>>,
    /// When the league began, in milliseconds.
    pub league_start: Option<i64>,
    /// The game's window is there.
    pub running: bool,
}
impl Played {
    pub fn new(game: Game, league: &str) -> Played {
        let league: Arc<str> = league.into();
        Played { game, priced: (!league.is_empty()).then(|| league.clone()), league, league_start: None, running: false }
    }
    pub fn poe2(&self) -> bool { self.game == Game::Poe2 }
    pub fn key(&self) -> (Game, Arc<str>) { (self.game, self.league.clone()) }
    /// The same game and league, whatever else changed.
    pub fn same_place(&self, other: &Played) -> bool { self.game == other.game && self.league == other.league }
}
