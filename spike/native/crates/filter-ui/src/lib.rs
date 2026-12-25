//! The loot filter's screens. `Editor` is the window; `Filter` the filter it
//! shows. Pages are in `pages`, what they're made of in `parts`; everything
//! that needs no window (`edit`, `facts`, `price`, `scale`, `store`...) is
//! plain Rust with tests of its own.
pub mod always;
pub mod drops;
pub mod edit;
pub mod facts;
pub mod altf;
pub mod answer;
pub mod areas;
pub mod base_ranks;
pub mod build_art;
pub mod card;
pub mod gear;
pub mod item_facts;
pub mod before;
mod in_game;
mod jump;
pub mod leaving;
pub mod find;
pub mod follow;
pub mod ground;
pub mod ladder;
pub mod level;
pub mod look;
pub mod model;
pub mod move_log;
pub mod my_build;
pub mod names;
pub mod nav;
pub mod new_file;
pub mod notes;
pub mod pages;
pub mod parts;
pub mod pile;
pub mod price;
pub mod review;
pub mod rules;
pub mod scale;
pub mod share_box;
pub mod show_me;
pub mod sound;
pub mod score_card;
pub mod store;
pub mod takes;
pub mod texts;
pub mod ties;
pub mod tour;
mod all_loot;
mod finder;
mod footer;
mod profiles;
mod rail;
mod window;

pub use card::{CardEvent, ItemCard};
pub use follow::Back;
pub use in_game::{GameFilter, GameRun, game_filter};
pub use model::{Filter, FilterEvent, HOTKEYS, STEPS_STAY, Showing};
pub use ladder::LEVEL_SHORT;
pub use notes::{DockNote, DockReload};
pub use store::{Disk, Market, app_version, keep_written};
pub use window::{Editor, EditorEvent, SIZE, SMALL};
pub use footer::woke_reload::Reload;
pub use woke_loot::LEVEL_NAMES;

use woke_ui::places::Placed as _;
use gpui::{Div, ElementId, Stateful, prelude::*};

/// A bar over a page that says what's wrong, with room for a button.
fn warning(text: String) -> Stateful<Div> {
    use look::*;
    use gpui::px;
    gpui::div().placed("banner").flex().flex_none().items_center().gap(px(8.)).px(px(12.)).py(px(6.)).body(SM).text_color(FG)
        .bg(ca(0xe3b341, 0.1)).border_b_1().border_color(ca(0xe3b341, 0.3))
        .child(gpui::div().flex_none().text_color(WARN).child(icon('\u{f06a}', SM))).child(gpui::div().flex_1().min_w_0().children(woke_ui::places::word(|| format!("bar: {text}"))).child(text))
}
/// Its gold button.
/// A window's name in its title bar, as wide as it's drawn: the crest goes round it.
fn title_width(name: &str, w: &gpui::Window) -> f32 { woke_ui::parts::bits::text_width(name, look::LABEL, f32::from(look::LG) * gpui::text_scale(), w) }
fn banner_button(id: impl Into<ElementId>) -> Stateful<Div> { woke_ui::widgets::button(id) }
