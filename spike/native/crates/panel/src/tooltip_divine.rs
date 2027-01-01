//! How good the rolls behind a DPS or a defence are, as a button after its line, and the card it shows on hover: the range
//! its mods can roll, what each would add as a high roll, and how high 30% quality takes it.
use super::Panel;
use super::item_tip::text::{Face, LINE_FACE, lay};
use super::row::kind_colour;
use super::runes_in::Shown;
use super::tooltip::{Marked as _, Pop};
use super::tooltip_item::inked;
use super::tooltip_line::{Tag, num_width};
use gpui::{AnyElement, App, Context, Render, Rgba, Window, div, prelude::*, px};
use std::rc::Rc;
use woke_price::look::divine::Divine;
use woke_price::look::kind::Kind;
use woke_price::look::text;
use woke_price::look::tooltip::{TipLine, Words};
use super::ninja::coin_file;
use woke_ui::theme::*;
use woke_ui::widgets::tip_frame;

const ORB: f32 = 15.;
const SIZE: f32 = 11.5;
/// Of the card's words.
const WIDE: f32 = 440.;
const PLAIN: Rgba = c(0xc8c0ae);
const QUIET: Rgba = c(0x8d8472);
const WORTH: Rgba = c(0xdc8a7c);
const NUMBER: Rgba = c(0xffe2a0);

/// Redder the further under 50% it is, greener the further over.
fn tone(percent: f64) -> Rgba {
    const MID: [f64; 3] = [190., 178., 154.];
    let end = if percent < 50. { [217., 100., 90.] } else { [122., 182., 104.] };
    let k = ((percent - 50.).abs() / 50.).powf(0.7);
    let [r, g, b] = [0, 1, 2].map(|i| ((MID[i] + (end[i] - MID[i]) * k) / 255.) as f32);
    Rgba { r, g, b, a: 1. }
}
/// `orb`: its picture, and whether one can be used.
fn badge(percent: f64, orb: Option<(&'static str, bool)>) -> gpui::Div {
    let ink = tone(percent);
    div().flex().flex_none().items_center().gap(px(3.)).h(px(18.)).px(px(5.)).rounded(px(2.)).border_1().border_color(Rgba { a: 0.5, ..ink }).bg(c(0x0a0806)).num(px(SIZE)).semibold().line_height(px(16.)).text_color(ink).whitespace_nowrap()
        .children(orb.and_then(|(file, can)| woke_ui::art::image(file).map(|img| gpui::img(img).size(px(ORB)).flex_none().grayscale(!can).when(!can, |d| d.opacity(0.7)))))
        .child(format!("{percent}%"))
}

struct Card { of: Box<Divine>, title: String, dps: bool, orb: &'static str }
impl Card {
    fn number(&self, v: f64) -> String { format!("{}{}", v.round(), if self.dps { " dps" } else { "" }) }
    fn adds(&self, v: f64) -> String { if v.round() > 0. { format!("+{}", self.number(v)) } else { "high roll".into() } }
}
fn line(left: impl IntoElement, right: String) -> gpui::Div {
    div().flex().items_center().justify_between().gap(px(14.)).py(px(2.)).child(left).child(div().flex_none().num(px(13.)).semibold().text_color(NUMBER).child(right))
}
fn said(words: impl Into<gpui::SharedString>) -> gpui::Div { div().label(px(15.)).line_height(px(22.)).text_color(PLAIN).child(words.into()) }
fn part(heading: &'static str) -> gpui::Div {
    div().flex().flex_col().mt(px(6.)).pt(px(6.)).border_t_1().border_color(c(0x3a2e1a)).when(!heading.is_empty(), |d| d.child(div().num(px(12.)).text_color(QUIET).child(heading)))
}
impl Render for Card {
    fn render(&mut self, w: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let (d, percent) = (&self.of, self.of.percent);
        let note = match d.stuck { Some(why) => Some((format!("{why}, can\u{2019}t be divined"), QUIET)), None if d.worth_it() => Some(("Worth divining".into(), WORTH)), None => None };
        let bold = |v: f64| div().semibold().text_color(NUMBER).child(v.round().to_string());
        let mods: Vec<AnyElement> = d.mods.iter().map(|(words, adds)| {
            let mut pieces = vec![];
            text::words(words, &mut pieces);
            let words = Rc::new(lay(&inked(pieces, kind_colour(Kind::Explicit), false), Face { lead: 22. / 15., ..LINE_FACE }, WIDE - 90., true, w));
            line(div().w(px(words.w)).h(px(words.h)).flex_none().child(words.draw()), self.adds(*adds)).into_any_element()
        }).collect();
        tip_frame().debug_selector(|| "divine-card".into()).w(px(WIDE + 30.)).flex().flex_col()
            .child(div().flex().items_center().gap(px(9.)).mb(px(5.)).child(div().label(px(16.)).line_height(px(22.)).text_color(c(0xfff3d6)).child(self.title.clone())).child(badge(percent, Some((self.orb, d.stuck.is_none()))))
                .children(note.map(|(words, ink)| div().num(px(12.5)).text_color(ink).when(d.stuck.is_none(), |d| d.semibold()).child(words))))
            .child(div().flex().flex_wrap().gap_x(px(4.)).num(px(13.)).line_height(px(18.)).text_color(PLAIN).child("Depending on the rolls, these mods give from").child(bold(d.least)).child("to").child(div().flex().child(bold(d.most)).child(if d.below_20 { " at 20% quality." } else { "." })))
            .child(part("If only this mod was a high roll").children(mods))
            .child(part("").child(line(said("Perfect roll"), self.adds(d.most - d.now))))
            .children(d.quality.map(|[now, most]| part("At 30% quality").child(line(said("With these rolls"), self.number(now))).child(line(said("Perfect roll"), self.number(most)))))
            .children(d.base.as_ref().map(|b| part("").child(line(
                div().flex().items_center().gap(px(8.)).child(said(format!("Base {}({}-{}), with a Sacred Orb", b.now.round(), b.least, b.most))).child(badge(b.percent(), None)),
                if b.adds.round() > 0. { format!("up to +{}", b.adds.round()) } else { "high roll".into() }))))
    }
}

impl Panel {
    /// The button after a number's words.
    pub(crate) fn divine_chip(&self, l: &TipLine, w: &Window, cx: &mut Context<Self>) -> Option<Tag> {
        if !self.kit.player().roll_percent { return None }
        let (of, Words::Prop { label, key, .. }) = (l.divine.clone()?, &l.words) else { return None };
        let percent = of.percent;
        let orb = coin_file("div", self.data.is_poe2());
        let chip = badge(percent, Some((orb, of.stuck.is_none())));
        let (title, dps) = (format!("{label}: {}", of.now.round()), matches!(*key, "dps" | "phys" | "ele" | "chaos"));
        let wide = num_width(&format!("{percent}%"), SIZE, w).ceil() + ORB + 3. + 12.;
        let chip = div().marked(gpui::SharedString::from(format!("divine-{key}"))).relative().h(px(self.line_high())).flex().items_center().child(chip)
            .tooltip(move |_: &mut Window, cx: &mut App| cx.new(|_| Card { of: of.clone(), title: title.clone(), dps, orb }).into());
        let chip = self.can_stop(Pop::Stop(Shown::Percent, key), chip, cx);
        Some((wide + 8., div().ml(px(8.)).child(chip).into_any_element()))
    }
}
