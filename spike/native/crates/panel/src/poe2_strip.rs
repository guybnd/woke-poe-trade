//! PoE 2's strip on a waystone or tablet, and on a Logbook or Saga: whether to
//! run it, its four numbers, and the mods you rated.
use woke_ui::places::Placed as _;
use super::Panel;
use super::map_strip::verdict_colour;
use super::maps::*;
use gpui::{AnyElement, Context, div, prelude::*, px};
use woke_price::maps::check::Verdict;
use woke_price::maps::num;
use woke_price::maps::poe2::Side;
use woke_ui::theme::*;
use woke_ui::widgets::tip;

const NUMBERS: [(char, gpui::Rgba, &str, &str); 4] = [
    ('\u{f3a5}', c(0xe3b95a), "%", "Item Rarity at least this, in %"), ('\u{f0c0}', UP, "%", "Pack Size at least this, in %"),
    ('\u{f279}', c(0x9cc2e6), "%", "Waystone Drop Chance at least this, in %"), ('\u{f004}', c(0xe06a6a), "", "Revives Available at least this many"),
];

impl Panel {
    pub(crate) fn poe2_strip(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let f = self.maps.poe2.clone()?;
        let tone = verdict_colour(f.verdict);
        let words = match f.verdict { Some(Verdict::Skip) => DOWN, Some(Verdict::Careful) => WARN, _ => FG };
        let note = |s: &'static str| div().text_size(XS).text_color(DIM).child(s);
        let head = div().flex().items_center().gap(px(8.))
            .child(div().flex_none().px(px(6.)).py(px(1.)).rounded(px(2.)).text_size(XS).line_height(px(15.)).semibold().text_color(ON_ACCENT).bg(tone.unwrap_or(ACCENT)).child(f.badge))
            .child(div().placed("headline").flex_1().min_w_0().truncate().text_size(SM).text_color(words).tooltip(tip(f.headline.clone())).child(f.headline.clone()))
            .map(|d| match &f.side {
                Side::Numbers(n) => d.child(div().flex().flex_none().gap(px(8.)).num(XS).children(NUMBERS.iter().zip(n).enumerate().map(|(i, ((sign, colour, unit, title), v))|
                    div().placed(("number", i)).flex().items_center().gap(px(3.)).tooltip(tip(*title)).child(icon(*sign, px(10.)).text_color(*colour)).child(div().when_some(f.meets[i], |d, met| d.text_color(if met { UP } else { DOWN })).child(format!("{}{unit}", num(*v))))))),
                Side::Uses(n) => d.child(div().flex_none().text_size(XS).text_color(DIM).child(format!("{} {} left", num(*n), if *n == 1. { "use" } else { "uses" }))),
                Side::None => d,
            });
        Some(div().flex().flex_col().gap(px(2.)).px(px(6.)).py(px(4.)).border_1().border_color(LINE).rounded(px(4.)).bg(RAISED).label(MD).text_color(FG)
            .child(head).children(f.note.map(note))
            .children(f.rows.iter().enumerate().map(|(i, r)| div().flex().items_center().gap(px(8.)).text_size(SM)
                .child(self.rate_chip_for(("rate", i), Rated::Poe2(f.tab, r.key.clone()), r.rating, None, cx))
                .child(div().placed(("line", i)).flex_1().min_w_0().truncate().tooltip(mod_tip(r.head, &r.tip, vec![r.rating.title()])).child(r.text.clone()))))
            .into_any_element())
    }
}
