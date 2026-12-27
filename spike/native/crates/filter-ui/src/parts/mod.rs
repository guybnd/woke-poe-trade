//! The pieces every page is made of. Each is a function that draws from what it
//! is given and calls back; none of them knows a page.
pub mod bits;
pub mod extra_score;
pub mod ink;
pub mod item;
pub mod label;
pub mod points_ruler;
pub mod rank_glyph;
pub mod rank_pick;
pub mod ruler;
pub mod score_row;
pub mod section;
pub mod state_chip;
pub mod step_pop;
pub mod style_editor;

/// What every tool's window is made of.
pub use woke_ui::parts::{On, choose, drag, in_sight, number, on, popup, reach, search, slider, spark, tick};
