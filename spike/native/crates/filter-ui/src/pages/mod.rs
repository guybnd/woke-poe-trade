//! Every page of the editor, each in its own file with a `view`. A page that
//! isn't built yet says so there; nothing else changes when it is.
mod always_on;
mod can_be;
mod card_ruler;
mod chancing;
mod flasks;
mod gear;
mod gear_legend;
mod gear_preview;
mod gear_ranks;
mod gear_rares;
mod history;
pub(crate) mod item_card;
mod legend;
mod levelling;
mod own_rules;
mod preview;
mod priced;
mod prices;
mod recipes;
mod style;
mod uniques;
mod waystones;

use crate::model::Filter;
use crate::nav::{Loot, Nav, Tab};
use crate::parts::bits::empty;
use crate::parts::popup::Popups;
use gpui::{AnyView, App, Context, Entity, SharedString, Window, div, prelude::*};

/// A chase look's name by its id.
pub fn chase_name(id: &str) -> Option<&'static str> { priced::chase_name(id) }

/// What every page gets: the filter to read and edit, the one popup, and
/// where you are (with what is typed in the search box).
#[derive(Clone)]
pub struct PageCx { pub filter: Entity<Filter>, pub popups: Entity<Popups>, pub nav: Entity<Nav> }

/// Makes a page; it's kept while the editor is open.
pub fn view(tab: Tab, loot: Loot, p: &PageCx, window: &mut Window, cx: &mut App) -> AnyView {
    match tab {
        Tab::Loot => match loot {
            Loot::OwnRules => own_rules::view(p, window, cx),
            Loot::AlwaysOn => always_on::view(p, window, cx),
            Loot::Priced(kind) => priced::view(p, kind, window, cx),
            Loot::Chancing => chancing::view(p, window, cx),
            Loot::Recipes => recipes::view(p, window, cx),
            Loot::Levelling => levelling::view(p, window, cx),
            Loot::Waystones => waystones::view(p, window, cx),
            Loot::Charms => flasks::view(p, true, window, cx),
            Loot::Flasks => flasks::view(p, false, window, cx),
        },
        Tab::Gear => gear::view(p, window, cx),
        Tab::Style => style::view(p, window, cx),
        Tab::Prices => prices::view(p, window, cx),
        Tab::Preview => preview::view(p, window, cx),
        Tab::Legend => legend::view(p, window, cx),
        Tab::History => history::view(p, window, cx),
    }
}

struct Soon(SharedString);
impl Render for Soon {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement { div().flex().size_full().child(empty(self.0.clone())) }
}
/// The empty state of a page that isn't built yet.
fn soon(name: &str, cx: &mut App) -> AnyView {
    let text = format!("{name}: not in this version yet. Your settings for it still count in the filter.");
    cx.new(|_| Soon(text.into())).into()
}
