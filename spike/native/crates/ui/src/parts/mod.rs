//! What the windows are made of. Each is a function that draws from what it is
//! given and calls back; none of them knows a tool.
pub mod bars;
pub mod bits;
pub mod blocks;
pub mod carved;
pub mod chart;
pub mod choose;
pub mod drag;
pub mod draw;
pub mod entry;
pub mod fit;
pub mod help;
pub mod hotkey;
pub mod in_sight;
pub mod ink;
pub mod item;
pub mod item_bar;
pub mod item_text;
pub mod look;
mod mark_labels;
pub(crate) mod menu_signs;
pub mod moves;
pub mod number;
pub mod passive;
pub mod picker;
pub mod popup;
pub mod price;
pub mod profit;
pub mod reach;
pub mod roll;
pub mod saved_tree;
pub mod scrollbar;
pub mod search;
pub mod slider;
pub mod spark;
pub mod states;
pub mod strip;
pub mod table;
pub mod tabs;
pub mod trace;
pub mod tick;
pub mod tiles;
pub mod zoomable;

pub use carved::{group, slot};
use gpui::{App, Window};
use std::rc::Rc;

/// What a piece calls when you change something in it.
pub type On<T> = Rc<dyn Fn(T, &mut Window, &mut App)>;
pub fn on<T>(f: impl Fn(T, &mut Window, &mut App) + 'static) -> On<T> { Rc::new(f) }
