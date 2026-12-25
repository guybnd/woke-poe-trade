//! A passive's tooltip, as the game draws it, on any tree's node or a name in a list.
//! What draws it comes from outside, as `item`'s does.
use gpui::{AnyView, App, SharedString, Window, prelude::*};
use std::cell::Cell;

/// As the game frames each kind: keystones as uniques, notables, sockets and an
/// ascendancy's named ones as rares.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Frame { #[default] Small, Notable, Jewel, Ascendancy, Keystone }
/// `stats`: its lines, as the tree has them. `note`: your own words under them, a line each.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Passive { pub name: SharedString, pub stats: Vec<String>, pub frame: Frame, pub note: String }
pub type Draw = fn(poe2: bool, of: &Passive, w: &mut Window, cx: &mut App) -> AnyView;
thread_local! { static DRAW: Cell<Option<Draw>> = const { Cell::new(None) }; }
/// Once, as the app starts.
pub fn set(draw: Draw) { DRAW.set(Some(draw)) }
/// For `.tooltip(passive::tip(poe2, Passive { .. }))`.
pub fn tip(poe2: bool, of: Passive) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    move |w, cx| match DRAW.get() { Some(draw) => draw(poe2, &of, w, cx), None => cx.new(|_| gpui::Empty).into() }
}
