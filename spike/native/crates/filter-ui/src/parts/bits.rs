//! The small things of crates/ui, and the filter's own steps, colours and icon shapes.
pub use woke_ui::parts::bits::*;
use gpui::Rgba;
use woke_loot::style::Colour;
use crate::look::*;

/// A switch and its words, as the filter's window has them: they slide.
pub fn toggle(id: impl Into<gpui::ElementId>, is_on: bool, words: impl Into<gpui::SharedString>, set: woke_ui::parts::On<bool>) -> gpui::Stateful<gpui::Div> {
    use gpui::prelude::*;
    use woke_ui::{parts::reach::ByKey as _, places::Placed as _};
    gpui::div().placed(id).flex().flex_none().items_center().gap(gpui::px(8.)).body(MD).text_color(FG).cursor_pointer().reach()
        .on_click(move |_, w, cx| set(!is_on, w, cx)).child(slide("switch", is_on)).child(words.into())
}

/// A square chip in small capitals (WChip): lit when it's on.
pub fn square_chip(id: impl Into<gpui::ElementId>, lit: bool) -> gpui::Stateful<gpui::Div> {
    use gpui::prelude::*;
    use woke_ui::parts::reach::ByKey as _;
    still_chip(id).cursor_pointer().reach().when(lit, |d| d.border_color(FRAME_HI).text_color(GOLD_HI).bg(CHIP_ON)).hover(|s| s.text_color(GOLD_HI).border_color(FRAME_HI))
}
/// The same chip that only says something: no click, so nothing under the mouse.
pub fn still_chip(id: impl Into<gpui::ElementId>) -> gpui::Stateful<gpui::Div> {
    use gpui::prelude::*;
    use woke_ui::places::Placed as _;
    gpui::div().placed(id).flex().flex_none().items_center().gap(gpui::px(4.)).h(woke_ui::look::tall(20.)).px(gpui::px(7.)).rounded(gpui::px(2.)).border_1().label(MD).spaced(0.03).whitespace_nowrap()
        .border_color(CHIP_LINE).text_color(DIM).bg(CHIP_GROUND)
}
/// Each step's bar colour (LOOT_STEP_CSS).
pub const STEP_CSS: [Rgba; 6] = [c(0x3b372f), c(0x6d6250), c(0xa08d5e), c(0xcdb27a), c(0xffe196), c(0xff4040)];

pub const COLOURS: [(&str, Rgba); 11] = [
    ("Red", c(0xe0453a)), ("Green", c(0x4bc35b)), ("Blue", c(0x4a7fe0)), ("Brown", c(0x9a6a3a)), ("White", c(0xf0f0f0)), ("Yellow", c(0xf0d64a)),
    ("Cyan", c(0x4ad8e0)), ("Grey", c(0x9a9a9a)), ("Orange", c(0xf08a2a)), ("Pink", c(0xf07ac8)), ("Purple", c(0xa45ae0)),
];
pub const SHAPES: [(&str, &str); 12] = [
    ("Circle", "●"), ("Diamond", "◆"), ("Hexagon", "⬢"), ("Square", "■"), ("Star", "★"), ("Triangle", "▲"),
    ("Cross", "✚"), ("Moon", "☾"), ("Raindrop", "⬮"), ("Kite", "⬥"), ("Pentagon", "⬟"), ("UpsideDownHouse", "⌂"),
];
pub fn game_colour(name: &str) -> Rgba { COLOURS.iter().find(|x| x.0 == name).map_or(c(0x999999), |x| x.1) }
pub fn glyph(shape: &str) -> &'static str { SHAPES.iter().find(|x| x.0 == shape).map_or("●", |x| x.1) }
pub fn css(v: &Colour) -> Rgba {
    let at = |i: usize, or: f64| (v.values().get(i).copied().unwrap_or(or) / 255.) as f32;
    Rgba { r: at(0, 0.), g: at(1, 0.), b: at(2, 0.), a: at(3, 255.) }
}
