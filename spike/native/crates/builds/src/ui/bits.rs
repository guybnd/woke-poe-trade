//! Small things the build's tabs share.
use gpui::{Div, Rgba, SharedString, div, prelude::*, px};
use woke_ui::parts::look::*;
use woke_ui::widgets::tip;

/// Words are in the game's font (`body`), whatever their size. Only numbers that stand alone are in `num`.
/// A heading over some rows.
pub fn caps(text: impl Into<SharedString>) -> Div { caps_row().child(text.into()) }
pub fn caps_row() -> Div { div().flex().flex_none().items_center().gap(px(5.)).pt(px(8.)).pb(px(2.)).label(MD).spaced(0.08).text_color(FAINT) }
/// Small print.
pub fn small(text: impl Into<SharedString>) -> Div { div().body(SM).text_color(FAINT).child(text.into()) }
pub fn dim(text: impl Into<SharedString>) -> Div { div().body(SM).text_color(DIM).child(text.into()) }

pub fn colour(c: &str) -> Rgba { match c { "r" => gpui::rgb(0xc8463d), "g" => gpui::rgb(0x59a64a), "b" => gpui::rgb(0x4a78d0), _ => gpui::rgb(0xd9d4c8) } }
/// Sockets linked to each other, as dots on a bar.
pub fn dots(id: impl Into<gpui::ElementId>, all: &[String]) -> gpui::Stateful<Div> {
    let name = |c: &String| match c.as_str() { "r" => "red", "g" => "green", "b" => "blue", _ => "white" };
    let title = all.iter().map(name).collect::<Vec<_>>().join(" - ");
    div().id(id).flex().flex_none().items_center().children(all.iter().enumerate().flat_map(|(i, c)| {
        [(i > 0).then(|| div().w(px(4.)).h(px(2.)).bg(FAINT)), Some(div().size(px(8.)).rounded_full().bg(colour(c)))]
    }).flatten()).tooltip(tip(title))
}
