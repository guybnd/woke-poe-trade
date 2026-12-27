//! The icons drawn natively. Each needs nothing but the settings and the
//! game's log, or what the app tells it. The rest come from today's page.
use super::{Tool, World};

pub mod filter;
pub mod past;
mod regexes;
mod toolkit;
pub mod update;
pub mod whatsnew;

pub fn all() -> Vec<Box<dyn Tool>> {
    vec![Box::<toolkit::Toolkit>::default(), Box::<update::Update>::default(), Box::<regexes::Regexes>::default(), Box::<whatsnew::WhatsNew>::default(), Box::<filter::LootFilter>::default(), Box::<past::LastSearches>::default()]
}

/// A tool's own window, by its kind.
fn window(w: &World, kind: &'static str) -> super::look::Window { w.window(kind) }
