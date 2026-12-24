//! The icons drawn natively. Each needs nothing but the settings, the game's
//! log and prices, or what the app tells it. The rest come from today's page.
use super::{Tool, World};
use woke_settings::Game;

pub mod bosses;
mod challenges;
pub mod filter;
mod regexes;
mod toolkit;
pub mod whatsnew;
pub mod wickerman;

pub fn all(game: Game) -> Vec<Box<dyn Tool>> {
    let mut all: Vec<Box<dyn Tool>> = vec![Box::<toolkit::Toolkit>::default(), Box::<regexes::Regexes>::default(), Box::<bosses::Bosses>::default(), Box::<whatsnew::WhatsNew>::default(), Box::<filter::LootFilter>::default()];
    if game == Game::Poe1 { all.extend([Box::<wickerman::Wickerman>::default() as Box<dyn Tool>, Box::<challenges::Challenges>::default()]) }
    all
}

/// A tool's own window, by its kind.
fn window(w: &World, kind: &str) -> Option<i64> { w.settings.borrow().widget(kind)["wmId"].as_i64() }
