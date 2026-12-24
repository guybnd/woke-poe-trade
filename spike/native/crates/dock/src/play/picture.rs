//! A card laid out by today's page, drawn here: boxes, texts, signs and
//! pictures with their places (dock/native-card.ts). A click goes back by its number.
use super::view::Ink;
use gpui::{AnyElement, Image, ImageFormat, ImageSource, Rgba, SharedString, div, img, prelude::*, px, relative, rgba};
use serde::{Deserialize, Deserializer};
use std::sync::Arc;
use woke_ui::theme::*;
use woke_ui::widgets::{picture_or, tip};

type Place = (f32, f32, f32, f32);
fn colour(s: &str) -> Option<Rgba> { u32::from_str_radix(s.strip_prefix('#')?, 16).ok().map(rgba) }
fn one<'de, D: Deserializer<'de>>(d: D) -> Result<Rgba, D::Error> { Ok(colour(&String::deserialize(d)?).unwrap_or(rgba(0))) }
fn maybe<'de, D: Deserializer<'de>>(d: D) -> Result<Option<Rgba>, D::Error> { Ok(Option::<String>::deserialize(d)?.and_then(|s| colour(&s))) }
fn line<'de, D: Deserializer<'de>>(d: D) -> Result<Option<(Rgba, [f32; 4])>, D::Error> {
    Ok(Option::<(String, f32, f32, f32, f32)>::deserialize(d)?.and_then(|(c, t, r, b, l)| Some((colour(&c)?, [t, r, b, l]))))
}
fn drawing<'de, D: Deserializer<'de>>(d: D) -> Result<Arc<Image>, D::Error> { Ok(Arc::new(Image::from_bytes(ImageFormat::Svg, String::deserialize(d)?.into_bytes()))) }

#[derive(Clone, PartialEq, Debug, Deserialize)]
#[serde(tag = "k", rename_all = "lowercase")]
pub enum Part {
    Box { r: Place, #[serde(default, deserialize_with = "maybe")] bg: Option<Rgba>, #[serde(default, deserialize_with = "line")] line: Option<(Rgba, [f32; 4])>, #[serde(default)] round: f32 },
    Text {
        r: Place, t: SharedString, f: String, s: f32, #[serde(deserialize_with = "one")] c: Rgba,
        #[serde(default)] b: bool, #[serde(default)] cut: bool, #[serde(default)] under: bool, #[serde(default)] through: bool,
    },
    Sign { r: Place, t: SharedString, s: f32, #[serde(deserialize_with = "one")] c: Rgba },
    Img { r: Place, src: String, o: Option<f32> },
    Svg { r: Place, #[serde(deserialize_with = "drawing")] src: Arc<Image> },
    /// A box to type in: `u` is its name, `on` it has the keyboard.
    Field { r: Place, u: u32, n: u32, v: String, #[serde(default)] ph: String, s: f32, #[serde(deserialize_with = "one")] c: Rgba, #[serde(default)] num: bool, #[serde(default)] right: bool, #[serde(default)] on: bool },
    Hit { r: Place, n: u32, tip: Option<SharedString>, #[serde(default)] off: bool },
}
#[derive(Clone, PartialEq, Debug, Default, Deserialize)]
pub struct Picture { /** As wide as this in a pin; else as its card. */ #[serde(default)] pub w: Option<f32>, pub h: f32, pub parts: Vec<Part>, /** It has a box to type in: that needs its window. */ #[serde(default)] pub rich: bool }

impl Picture {
    /// The box the page gave the keyboard.
    pub fn asks(&self) -> Option<&Part> { self.parts.iter().find(|p| matches!(p, Part::Field { on: true, .. })) }
    pub fn draw(&self, ink: &Ink) -> AnyElement {
        let at = |r: &Place| div().absolute().left(ink.px(r.0)).top(ink.px(r.1)).w(ink.px(r.2)).h(ink.px(r.3));
        div().relative().map(|d| match self.w { Some(w) => d.w(ink.px(w)), None => d.w_full() }).h(ink.px(self.h)).children(self.parts.iter().map(|p| match p {
            Part::Box { r, bg, line, round } => {
                let mut d = at(r).rounded(ink.px(*round));
                if let Some(bg) = bg { d = d.bg(*bg) }
                match line {
                    // Lines on some sides only: thin boxes, or the corners would bend.
                    Some((c, w)) if w.contains(&0.) => d.children([(w[0], 0), (w[1], 1), (w[2], 2), (w[3], 3)].into_iter().filter(|s| s.0 > 0.).map(|(w, side)| {
                        let l = div().absolute().bg(*c);
                        match side { 0 => l.top_0().left_0().w_full().h(px(w)), 1 => l.right_0().top_0().h_full().w(px(w)), 2 => l.bottom_0().left_0().w_full().h(px(w)), _ => l.left_0().top_0().h_full().w(px(w)) }
                    })),
                    Some((c, w)) => { d = d.border_color(*c); d.style().border_widths = gpui::EdgesRefinement { top: Some(px(w[0]).into()), right: Some(px(w[1]).into()), bottom: Some(px(w[2]).into()), left: Some(px(w[3]).into()) }; d }
                    None => d,
                }.into_any_element()
            }
            Part::Text { r, t, f, s, c, b, cut, under, through } => {
                let size = ink.px(*s);
                // Our letters may be a hair wider than the page's: only a text it cut is cut here.
                let d = at(r).line_height(relative(1.)).flex().items_center().whitespace_nowrap().text_color(*c);
                let d = match f.as_str() { "num" => d.num(size), "label" => d.label(size), "mono" => d.font_family("Consolas").text_size(size), _ => d.body(size) };
                let d = if *b { d.bold() } else { d };
                let d = if *under { d.underline() } else { d };
                let d = if *through { d.line_through() } else { d };
                let words = div().flex_none().child(t.clone());
                if *cut { d.child(words.w_full().truncate()) } else { d.child(words) }.into_any_element()
            }
            Part::Sign { r, t, s, c } => at(r).flex().items_center().justify_center().text_color(*c).children(t.chars().next().map(|g| icon(g, ink.px(*s)))).into_any_element(),
            Part::Img { r, src, o } => at(r).flex().items_center().justify_center().opacity(o.unwrap_or(1.)).child(picture_or(src, r.2.min(r.3) * ink.z, || div().into_any_element())).into_any_element(),
            Part::Svg { r, src } => at(r).child(img(ImageSource::Image(src.clone())).size_full()).into_any_element(),
            Part::Field { r, u, n, v, ph, s, c, right, .. } => {
                let d = at(r).px(ink.px(4.)).flex().items_center().overflow_hidden().num(ink.px(*s)).text_color(*c).whitespace_nowrap().when(*right, |d| d.justify_end());
                if let Some(f) = ink.typing(*u) { return d.child(f).into_any_element() }
                let words = if v.is_empty() { div().text_color(FAINT).child(ph.clone()) } else { div().child(v.clone()) };
                ink.does(d.block_mouse_except_scroll().child(words), ("box", *u), "click", &n.to_string()).cursor_text().into_any_element()
            }
            Part::Hit { r, n, tip: words, off } => {
                let d = at(r).rounded(px(2.)).block_mouse_except_scroll();
                if *off { return d.into_any_element() }
                let d = ink.does(d, ("hit", *n), "click", &n.to_string()).hover(|s| s.bg(ACCENT_SOFT));
                match words { Some(w) => d.tooltip(tip(w.clone())), None => d }.into_any_element()
            }
        })).into_any_element()
    }
}
