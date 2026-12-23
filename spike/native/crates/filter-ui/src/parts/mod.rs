//! The pieces every page is made of. Each is a function that draws from what it
//! is given and calls back; none of them knows a page.
pub mod bits;
pub mod choose;
pub mod can_be;
pub mod drag;
pub mod ink;
pub mod item;
pub mod label;
pub mod look_box;
pub mod needle_ruler;
pub mod number;
pub mod points_ruler;
pub mod popup;
pub mod rank_glyph;
pub mod rank_pick;
pub mod ruler;
pub mod score_row;
pub mod search;
pub mod section;
pub mod slider;
pub mod spark;
pub mod state_chip;
pub mod step_pop;
pub mod style_editor;
pub mod tick;

use gpui::{App, Window};
use std::rc::Rc;

/// What a piece calls when you change something in it.
pub type On<T> = Rc<dyn Fn(T, &mut Window, &mut App)>;
pub fn on<T>(f: impl Fn(T, &mut Window, &mut App) + 'static) -> On<T> { Rc::new(f) }
