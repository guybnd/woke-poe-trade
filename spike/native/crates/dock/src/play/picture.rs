//! A card laid out by today's page, drawn here: boxes, texts, signs and
//! pictures with their places (dock/native-card.ts). A click goes back by its number.
use super::view::{Ink, Lies};
use gpui::{AnyElement, Bounds, Image, ImageFormat, ImageSource, Rgba, SharedString, canvas, div, img, linear_color_stop, linear_gradient, point, prelude::*, px, relative, rgba};
use serde::{Deserialize, Deserializer};
use std::sync::Arc;
use woke_ui::art;
use woke_ui::theme::*;
use crate::FAINT;
use woke_ui::widgets::{Act, picture_or, tip_acts};

type Place = (f32, f32, f32, f32);
fn colour(s: &str) -> Option<Rgba> { u32::from_str_radix(s.strip_prefix('#')?, 16).ok().map(rgba) }
fn one<'de, D: Deserializer<'de>>(d: D) -> Result<Rgba, D::Error> { Ok(colour(&String::deserialize(d)?).unwrap_or(rgba(0))) }
fn maybe<'de, D: Deserializer<'de>>(d: D) -> Result<Option<Rgba>, D::Error> { Ok(Option::<String>::deserialize(d)?.and_then(|s| colour(&s))) }
fn line<'de, D: Deserializer<'de>>(d: D) -> Result<Option<(Rgba, [f32; 4])>, D::Error> {
    Ok(Option::<(String, f32, f32, f32, f32)>::deserialize(d)?.and_then(|(c, t, r, b, l)| Some((colour(&c)?, [t, r, b, l]))))
}
fn drawing<'de, D: Deserializer<'de>>(d: D) -> Result<Arc<Image>, D::Error> { Ok(Arc::new(Image::from_bytes(ImageFormat::Svg, String::deserialize(d)?.into_bytes()))) }

fn stops<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<(f32, Rgba)>, D::Error> { Ok(Vec::<(f32, String)>::deserialize(d)?.into_iter().filter_map(|(at, c)| Some((at, colour(&c)?))).collect()) }

/// CSS's "0% 50%" or "auto 24px": how much of `whole`; none for "auto".
fn share(css: Option<&str>, whole: f32) -> Option<f32> {
    let css = css?;
    match css.strip_suffix('%') { Some(p) => Some(p.parse::<f32>().ok()? / 100. * whole), None => css.strip_suffix("px")?.parse().ok() }
}
/// How big one copy of a ground is, and where the first stands. All before zoom.
pub(super) fn ground(area: (f32, f32), natural: (f32, f32), size: &str, at: &str) -> ((f32, f32), (f32, f32)) {
    let (mut s, mut a) = (size.split(' '), at.split(' '));
    let (w, h) = (share(s.next(), area.0), share(s.next(), area.1));
    let one = match (w, h) {
        (Some(w), Some(h)) => (w, h),
        (Some(w), None) => (w, w * natural.1 / natural.0),
        (None, Some(h)) => (h * natural.0 / natural.1, h),
        (None, None) => natural,
    };
    (one, (share(a.next(), area.0 - one.0).unwrap_or(0.), share(a.next(), area.1 - one.1).unwrap_or(0.)))
}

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
    /// A picture as a ground, its size, place and repeating as CSS says them.
    Back { r: Place, src: String, size: String, at: String, rep: String },
    /// A picture stretched between its two ends.
    Plate { r: Place, src: String, slice: f32, end: f32 },
    /// Colours fading into each other, each with its place from 0 to 1.
    Fade { r: Place, #[serde(deserialize_with = "stops")] stops: Vec<(f32, Rgba)>, #[serde(default)] down: bool, #[serde(default)] round: f32 },
    /// `over`: the page is told when the mouse comes and goes. `still`: it's no button.
    /// `acts`: what the mouse does with it, "click:Fold|right:Menu"; `keys`: its shortcut.
    Hit { r: Place, n: u32, tip: Option<SharedString>, #[serde(default)] acts: String, keys: Option<SharedString>, #[serde(default)] off: bool, #[serde(default)] over: bool, #[serde(default)] still: bool, /** It follows the mouse on it: a chart. */ #[serde(default, rename = "move")] moves: bool },
    /// The wheel here is the icon's own, while its card has nothing to scroll.
    Wheel { r: Place },
}
#[derive(Clone, PartialEq, Debug, Default, Deserialize)]
pub struct Picture { /** As wide as this in a pin; else as its card. */ #[serde(default)] pub w: Option<f32>, pub h: f32, pub parts: Vec<Part>, /** It has a box to type in: that needs its window. */ #[serde(default)] pub rich: bool }

impl Picture {
    /// The box the page gave the keyboard.
    pub fn asks(&self) -> Option<&Part> { self.parts.iter().find(|p| matches!(p, Part::Field { on: true, .. })) }
    /// To look at only: nothing in it reaches the page any more.
    pub fn still(&mut self) { self.parts.retain(|p| !matches!(p, Part::Hit { .. } | Part::Wheel { .. })) }
    /// Without what is lowest in it.
    pub fn cut(&mut self, foot: f32) {
        self.h -= foot;
        let end = self.h;
        self.parts.retain_mut(|p| match p {
            Part::Box { r, .. } | Part::Fade { r, .. } | Part::Plate { r, .. } | Part::Back { r, .. } => { r.3 = r.3.min(end - r.1); r.3 > 0. }
            Part::Text { r, .. } | Part::Sign { r, .. } | Part::Img { r, .. } | Part::Svg { r, .. } => r.1 < end,
            _ => true,
        });
    }
    /// Its lines of text with where they are: what stands side by side is one.
    pub fn lines(&self) -> Vec<(String, Place)> {
        let mut all: Vec<(String, Place)> = vec![];
        for p in &self.parts {
            let Part::Text { r, t, .. } = p else { continue };
            match all.iter_mut().find(|(_, o)| (o.1 + o.3 / 2. - r.1 - r.3 / 2.).abs() < o.3.min(r.3) / 2.) {
                Some((words, o)) => {
                    words.push(' ');
                    words.push_str(t);
                    let (right, foot) = ((o.0 + o.2).max(r.0 + r.2), (o.1 + o.3).max(r.1 + r.3));
                    (o.0, o.1) = (o.0.min(r.0), o.1.min(r.1));
                    (o.2, o.3) = (right - o.0, foot - o.1);
                }
                None => all.push((t.to_string(), *r)),
            }
        }
        all
    }
    /// The page measured its text with "Text size" already in it.
    pub fn draw(&self, ink: &Ink) -> AnyElement { gpui::with_text(1., self.drawn(ink)).into_any_element() }
    fn drawn(&self, ink: &Ink) -> AnyElement {
        let at = |r: &Place| div().absolute().left(ink.px(r.0)).top(ink.px(r.1)).w(ink.px(r.2)).h(ink.px(r.3));
        div().relative().map(|d| match self.w { Some(w) => d.w(ink.px(w)), None => d.w_full() }).h(ink.px(self.h)).when(ink.lies == Lies::InCard, |d| d.child(ink.presses())).children(ink.words.as_ref().map(|w| w.of(self.parts.iter().filter_map(|p| match p {
            Part::Text { r, t, .. } => Some((t.clone(), Bounds::new(point(ink.px(r.0), ink.px(r.1)), gpui::size(ink.px(r.2), ink.px(r.3))))),
            _ => None,
        }).collect()))).children(self.parts.iter().map(|p| match p {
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
            Part::Back { r, src, size, at: spot, rep } => {
                let Some(image) = src.strip_prefix("/images/").and_then(art::image) else { return at(r).into_any_element() };
                let natural = image.size(0);
                let (one, from) = ground((r.2, r.3), (natural.width.0 as f32, natural.height.0 as f32), size, spot);
                let (z, across, down) = (ink.z, !matches!(rep.as_str(), "no-repeat" | "repeat-y"), !matches!(rep.as_str(), "no-repeat" | "repeat-x"));
                at(r).overflow_hidden().child(canvas(|_, _, _| (), move |b, _, w, _| {
                    // Not repeated: the area ends where the one copy does.
                    let line = |go: bool, from: f32, one: f32, whole: gpui::Pixels| if go { (px(0.), whole, from * z) } else { (px(from * z), px(one * z), 0.) };
                    let ((x, wide, fx), (y, tall, fy)) = (line(across, from.0, one.0, b.size.width), line(down, from.1, one.1, b.size.height));
                    art::tile(w, &image, Bounds::new(b.origin + point(x, y), gpui::size(wide, tall)), (one.0 * z, one.1 * z), (fx, fy));
                }).size_full()).into_any_element()
            }
            Part::Plate { r, src, slice, end } => {
                let Some(image) = src.strip_prefix("/images/").and_then(art::image) else { return at(r).into_any_element() };
                let (slice, end) = (*slice, *end * ink.z);
                at(r).child(canvas(|_, _, _| (), move |b, _, w, _| art::plate(w, &image, b, slice, end)).size_full()).into_any_element()
            }
            Part::Fade { r, stops, down, round } => {
                let whole = if *down { r.3 } else { r.2 } * ink.z;
                let d = at(r).rounded(ink.px(*round)).overflow_hidden();
                // Whole pixels where two meet, or the seam would show.
                d.children(stops.windows(2).filter(|s| s[1].0 > s[0].0).map(|s| {
                    let (from, to) = ((s[0].0 * whole).round(), (s[1].0 * whole).round());
                    let (from, to) = (if s[0].0 <= 0. { 0. } else { from }, if s[1].0 >= 1. { whole } else { to });
                    let bg = linear_gradient(if *down { 180. } else { 90. }, linear_color_stop(s[0].1, 0.), linear_color_stop(s[1].1, 1.));
                    let d = div().absolute().bg(bg);
                    if *down { d.left_0().w_full().top(px(from)).h(px(to - from)) } else { d.top_0().h_full().left(px(from)).w(px(to - from)) }
                })).into_any_element()
            }
            Part::Field { r, u, n, v, ph, s, c, right, .. } => {
                let d = at(r).px(ink.px(4.)).flex().items_center().overflow_hidden().num(ink.px(*s)).text_color(*c).whitespace_nowrap().when(*right, |d| d.justify_end());
                if let Some(f) = ink.typing(*u) { return d.child(f).into_any_element() }
                let words = if v.is_empty() { div().text_color(FAINT).child(ph.clone()) } else { div().child(v.clone()) };
                ink.over(ink.does(d.block_mouse_except_scroll().child(words), ("box", *u), "click", &n.to_string()), None).cursor_text().into_any_element()
            }
            Part::Wheel { r } => ink.steps(at(r)).into_any_element(),
            Part::Hit { r, n, tip: words, acts, keys, off, over, still, moves } => {
                let d = at(r).rounded(px(2.)).block_mouse_except_scroll();
                let d = if *off { d.id(("hit", *n)) } else {
                    let d = ink.does(d, ("hit", *n), "click", &n.to_string());
                    if *still { d.cursor_default() } else if *moves { d } else { d.hover(|s| s.bg(ACCENT_SOFT)) }
                };
                let d = ink.over(d, over.then_some(*n)).when(*moves, |d| d.child(ink.follows(*n)));
                match words { Some(w) => d.tooltip(tip_acts(w.clone(), Act::read(acts), keys.clone())), None => d }.into_any_element()
            }
        })).into_any_element()
    }
}
