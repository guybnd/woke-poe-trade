//! What every item's tooltip and right-click menu needs of the app: prices for
//! an item known by its name, and the menu's buttons that reach other tools.
use super::Market;
use super::edits::Kit;
use super::prices::Sources;
use gpui::{App, Global};
use std::rc::Rc;
use std::sync::Arc;

/// Puts back what a click changed.
pub type Undo = Rc<dyn Fn(&mut App)>;

/// The menu's buttons that lead out of the price check.
pub trait MenuTies {
    /// Types the name into the stash's own search.
    fn stash(&self, name: &str);
    /// Ctrl + Space's own keys, "" for none. None: it's switched off.
    fn search_keys(&self) -> Option<String>;
    fn search(&self, name: &str, cx: &mut App);
    /// Whether Market watches it. `kind`: poe.ninja's word for it. None: Market is off.
    fn watched(&self, kind: &str, name: &str) -> Option<bool>;
    fn watch(&self, kind: &str, name: &str, on: bool, cx: &mut App) -> Undo;
}

#[derive(Default)]
pub struct Ties { pub market: Option<Market>, pub sources: Option<Sources>, pub kit: Option<Arc<Kit>>, pub menu: Option<Rc<dyn MenuTies>> }
impl Global for Ties {}

pub(crate) fn menu(cx: &App) -> Option<Rc<dyn MenuTies>> { cx.try_global::<Ties>()?.menu.clone() }
