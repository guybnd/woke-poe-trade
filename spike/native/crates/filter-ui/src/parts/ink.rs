//! The colour picker of crates/ui for the filter's colours: how solid one is stays as it was.
use super::bits::Spot;
use super::popup::Popups;
use super::{On, on};
use gpui::{App, ClickEvent, Entity, Window};
use woke_loot::style::Colour;

/// Opens the picker under `spot`. `moved` as it's dragged, `done` once it rests.
pub fn opens(spot: &Spot, popups: &Entity<Popups>, id: String, now: Colour, moved: On<Colour>, done: On<Colour>) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
    let solid = now.values().get(3).copied().unwrap_or(255.);
    let with = move |to: On<Colour>| on(move |c, w: &mut Window, cx: &mut App| to(Colour::new(c, solid), w, cx));
    woke_ui::parts::ink::opens(spot, popups, id, now.rgb(), with(moved), with(done))
}
