//! A gem in the tooltip look: its level as the game words it, its quality and its sockets, each a line that is searched,
//! and in the bar what a Vaal Orb can do to it. What each of them asks for is `woke_price::vaal_gem`.
use super::Panel;
use super::frame::text_width;
use super::item_tip::gem::{skill_icon, skill_scene};
use super::item_tip::text::{LINE_FACE, Span, span};
use super::numbers::Num;
use super::tooltip::{LineId, Marked as _};
use super::tooltip_line::{Tag, TipRow, chip_width, tag_chip};
use gpui::{AnyElement, Bounds, Context, MouseButton, Pixels, Rgba, Window, canvas, div, prelude::*, px};
use std::rc::Rc;
use woke_core::parser::meta::ItemCategory;
use woke_net::prices::gems::GemForms;
use woke_net::trade::listing::Listing;
use woke_price::look::tooltip::Part;
use woke_price::vaal_gem::{Vaal, VaalGem, is_gem_sockets};
use woke_price::*;
use woke_ui::art;
use woke_ui::parts::item_bar;
use woke_ui::places;
use woke_ui::text_input::show_number;
use woke_ui::theme::*;
use woke_ui::widgets::{item_picture, picture, tip};

const LABEL_INK: Rgba = c(0x8f8778);
const VALUE: Rgba = c(0xffffff);
const RAISED: Rgba = c(0x8888ff);
/// What only corruption gives.
const VAAL_INK: Rgba = c(0xff9a8a);
const VAAL_LINE: Rgba = c(0x8a3a30);
/// The room of a socket's ring, and the most a gem has.
const RING: f32 = 17.;
const RINGS: usize = 5;
const PLATE: f32 = 38.;
/// PoE 2's bar, the picture in it and how far in that is.
const BAR: f32 = 58.;
const PICTURE: f32 = 45.;
const BAR_LEFT: f32 = 19.;
/// The skill's numbers that Alt shows: what it costs and how fast it is.
fn is_shown(label: &str) -> bool { label.ends_with("Cost") || label.starts_with("Reservation") || label.starts_with("Cooldown") || label.ends_with("Cast Time") || label.starts_with("Attack Speed") || label.starts_with("Attack Time") }
/// "+1", "−1".
pub(crate) fn signed(n: f64) -> String { format!("{}{}", if n < 0. { '\u{2212}' } else { '+' }, show_number(n.abs())) }

/// What the listings of a search were looked through for: the level from corruption, and the total that was asked for.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(crate) struct GemWant { pub vaal: GemVaal, pub total: Option<f64> }
impl GemWant {
    pub fn fits(&self, l: &Listing) -> bool { self.vaal.is_none() || self.vaal.fits(l.corrupt_level, l.twice_corrupted) }
    /// "19 +1".
    fn level(&self) -> Option<String> { self.vaal.by.zip(self.total).map(|(by, all)| if by == 0. { show_number(all) } else { format!("{} {}", show_number(all - by), signed(by)) }) }
    /// "4 of 10 shown · 6 are 20 from the gem". None: nothing was left out.
    pub fn left_out<'a>(&self, all: impl Iterator<Item = &'a Listing>) -> Option<String> {
        if self.vaal.is_none() { return None }
        let all: Vec<&Listing> = all.collect();
        let out: Vec<&&Listing> = all.iter().filter(|l| !self.fits(l)).collect();
        if out.is_empty() { return None }
        let level = out.iter().filter(|l| !self.vaal.fits_level(l.corrupt_level)).count();
        let once = out.len() - level;
        let own = out.iter().all(|l| l.corrupt_level.is_none());
        let mut why = vec![];
        if level > 0 { why.push(match self.total.filter(|_| own) {
            Some(n) => format!("{level} {} {} from the gem", if level == 1 { "is" } else { "are" }, show_number(n)),
            None => format!("{level} {} {}", if level == 1 { "isn't" } else { "aren't" }, self.level().unwrap_or_default()),
        }) }
        if once > 0 { why.push(format!("{once} corrupted only once")) }
        Some(format!("{} of {} shown \u{b7} {}", all.len() - out.len(), all.len(), why.join(", ")))
    }
}

impl Panel {
    /// The gem's search, while its item is drawn as the tooltip.
    pub(crate) fn gem_tip(&self) -> Option<Rc<VaalGem>> { self.tooltip.gem.clone().filter(|_| self.as_tooltip()) }
    /// Asks for the gem as it is, from the start.
    pub(crate) fn pick_gem(&mut self) {
        if self.item.category != Some(ItemCategory::Gem) || !self.as_tooltip() || self.tooltip.gem.is_some() { return }
        let forms = GemForms::of(&self.data, &self.item).and_then(|f| Some((f.base, f.vaal?)));
        let (item, poe2) = (self.item.clone(), self.data.is_poe2());
        self.tooltip.gem = Some(Rc::new(VaalGem::new(&item, self.preset_mut(), poe2, forms)));
    }
    /// The usual layout again, which has no place for what only this one asks.
    pub(crate) fn leave_gem(&mut self) { if let Some(g) = self.tooltip.gem.take() { g.leave(self.preset_mut()) } }
    pub(crate) fn gem_wants(&self) -> GemWant {
        let f = &self.preset().filters;
        GemWant { vaal: f.gem_vaal, total: f.gem_level.filter(|l| !l.disabled).map(|l| l.value) }
    }

    /// One of the header's numbers this look has for a gem: its own levels, and those from corruption.
    pub(crate) fn gem_part(&self, n: Num) -> Option<FilterNumeric> {
        let (own, by) = self.tooltip.gem.as_ref()?.parts(self.preset())?;
        Some(FilterNumeric { value: if n == Num::OwnLevel { own } else { by }, max: None, disabled: self.preset().filters.gem_vaal.by.is_none(), suggested: false })
    }
    pub(crate) fn set_gem_part(&mut self, n: Num, v: f64) {
        let Some(g) = self.tooltip.gem.clone() else { return };
        let (own, by) = if n == Num::OwnLevel { (Some(v), None) } else { (None, Some(v)) };
        g.set_parts(self.preset_mut(), own, by);
    }
    /// A click on one of the level's lines. False: it's no line of a gem.
    pub(crate) fn switch_gem(&mut self, n: Num, cx: &mut Context<Self>) -> bool {
        let Some(g) = self.gem_tip() else { return false };
        match n { Num::OwnLevel | Num::VaalLevel => g.press_parts(self.preset_mut()), Num::GemLevel => g.press_total(self.preset_mut()), _ => return false }
        self.changed(cx);
        true
    }
    pub(crate) fn press_vaal(&mut self, v: Vaal, cx: &mut Context<Self>) {
        let Some(g) = self.gem_tip() else { return };
        g.press(self.preset_mut(), v);
        self.changed(cx);
    }
    /// Just this number, not this or more: a quality or a level that only corruption gives.
    pub(crate) fn is_just(&self, n: Num) -> bool {
        matches!(n, Num::OwnLevel | Num::VaalLevel) || matches!(n, Num::GemLevel | Num::Quality) && self.tooltip.gem.is_some() && self.num(n).is_some_and(|f| f.max == Some(f.value))
    }

    // ---- drawn ----

    /// The game's own bar: the skill's picture in its frame, the name beside it and what kind of skill it is.
    pub(crate) fn gem_plate(&self, name: String, wide: f32, window: &Window) -> AnyElement {
        let fits = |sizes: &[f32], text: &str, room: f32| sizes.iter().copied().find(|s| text_width(text, px(*s), window) < room);
        let words = |size: f32, name: String| div().relative().label(px(size)).line_height(px(24.)).whitespace_nowrap().text_color(GEM).children(places::word(|| name.clone())).child(name);
        if !self.data.is_poe2() {
            let size = fits(&[19., 18., 17., 16., 15., 14.], &name, wide - 150.).unwrap_or(13.);
            return div().marked("plate").relative().w(px(wide)).h(px(PLATE)).flex().items_center().justify_center().gap(px(8.))
                .child(item_bar::name_bar(Some("gem"), false, false, GEM))
                .child(div().marked("tip-gem-picture").relative().child(item_picture(&self.item.info.icon, 30.)))
                .child(words(size, name)).into_any_element();
        }
        let room = wide - BAR_LEFT - PICTURE - 24.;
        let size = fits(&[21., 20., 19., 18., 17., 16., 15., 14.], &name, room).unwrap_or(13.);
        let kinds = self.item.raw_text.split("--------").nth(1).and_then(|s| s.lines().map(str::trim).find(|l| !l.is_empty())).filter(|l| !l.contains(':')).map(String::from);
        let kinds = kinds.and_then(|k| Some((fits(&[13.5, 13., 12.5, 12., 11.5, 11.], &k, room)?, k)));
        // A support has no picture of a skill: the gem itself.
        let art = match skill_icon(&self.item.info.ref_name) {
            Some(i) => div().size(px(PICTURE)).border_1().border_color(c(0x5b4e2c)).bg(c(0)).child(picture(&i, PICTURE - 2.)),
            None => div().size(px(PICTURE)).child(item_picture(&self.item.info.icon, PICTURE)),
        };
        div().marked("plate").relative().w(px(wide)).h(px(BAR)).pl(px(BAR_LEFT)).flex().items_center().gap(px(10.))
            .child(canvas(|_, _, _| (), |b: Bounds<Pixels>, _, w, _| if let Some(img) = art::image("item-frame/poe2/skill-title.png") {
                let wide = f32::from(b.size.width).min(755. * BAR / 118.);
                art::part(w, &img, (0., 0., wide * 118. / BAR, 118.), art::rect(f32::from(b.origin.x), f32::from(b.origin.y), wide, BAR));
            }).absolute().top_0().left_0().size_full())
            .child(art.marked("tip-gem-picture").relative().flex_none())
            .child(div().relative().flex().flex_col().child(words(size, name))
                .children(kinds.map(|(size, k)| div().label(px(size)).line_height(px(17.)).whitespace_nowrap().text_color(c(0x6e9a97)).child(k)))).into_any_element()
    }
    /// The game's painting of the skill, behind the lines. Most skills have none, there either.
    pub(crate) fn gem_scene(&self, wide: f32) -> Option<AnyElement> {
        let img = art::image(&skill_scene(&self.item.info.ref_name).filter(|_| self.data.is_poe2())?)?;
        let s = img.size(0);
        let w = wide * 0.74;
        Some(gpui::img(img).absolute().top_0().right_0().w(px(w)).h(px(w * s.height.0 as f32 / s.width.0 as f32)).opacity(0.6).into_any_element())
    }
    /// Its numbers, and its sockets under them.
    pub(crate) fn gem_rows(&mut self, g: &VaalGem, alt: bool, window: &Window, cx: &mut Context<Self>) -> Vec<(Part, Vec<TipRow>)> {
        let words = |label: &str, value: String, ink: Rgba| vec![span(format!("{label}: "), LINE_FACE, LABEL_INK), span(value, LINE_FACE, ink)];
        let mut out = vec![];
        if let Some(l) = self.num(Num::GemLevel) {
            let total = self.item.gem_level.unwrap_or(l.value);
            let on = !l.disabled && (g.by.is_none() || self.preset().filters.gem_vaal.by.is_none());
            out.push(self.gem_line(Num::GemLevel, words("Level", show_number(total), if g.by.is_some() { RAISED } else { VALUE }), on, l));
            if let Some(by) = g.by {
                let levels = |n: f64| if n.abs() == 1. { "Level" } else { "Levels" };
                let own: Vec<Span> = vec![span(show_number(total - by), LINE_FACE, VALUE), span(format!(" {} from Gem", levels(total - by)), LINE_FACE, LABEL_INK)];
                let from = vec![span(format!("{} {} from Corruption", signed(by), levels(by)), LINE_FACE, RAISED)];
                for (n, words) in [(Num::OwnLevel, own), (Num::VaalLevel, from)] {
                    if let Some(f) = self.num(n) { out.push(self.gem_line(n, words, !f.disabled, f)) }
                }
            }
        }
        if let Some((q, own)) = self.num(Num::Quality).zip(self.item.quality.filter(|q| *q > 0.)) {
            let mut row = self.gem_line(Num::Quality, words("Quality", format!("+{}%", show_number(own)), RAISED), !q.disabled, q);
            if own > 20. { row.tags.push((chip_width("Vaal", window), tag_chip("tip-over", "Vaal", VAAL_INK, VAAL_LINE).cursor_default().tooltip(tip("Only corruption gives more than 20%")).into_any_element())) }
            out.push(row);
        }
        if alt {
            let raw = self.item.raw_text.clone();
            let first = raw.split("--------").nth(1).unwrap_or_default();
            out.extend(first.lines().filter_map(|l| l.trim().split_once(": ")).filter(|(l, _)| is_shown(l)).map(|(l, v)| TipRow::plain(words(l, v.trim_end_matches(" (augmented)").into(), VALUE))));
        }
        let mut all = vec![(Part::Props, out)];
        if let Some(row) = self.gem_sockets(g, cx) { all.push((Part::Props, vec![row])) }
        all.retain(|p| !p.1.is_empty());
        all
    }
    fn gem_line(&mut self, n: Num, words: Vec<Span>, on: bool, f: FilterNumeric) -> TipRow {
        let exact = self.is_just(n);
        TipRow { exact, ..self.number_line(LineId::Head(n), words, on, [Some(f.value), f.max.filter(|_| !exact)]) }
    }
    /// A ring for each socket, and faint ones for those it could have: a click asks for that many.
    fn gem_sockets(&mut self, g: &VaalGem, cx: &mut Context<Self>) -> Option<TipRow> {
        let own = g.sockets? as usize;
        let f = self.stats().iter().map(FilterOrGroup::head).find(|f| is_gem_sockets(f))?;
        let (id, on, r) = (f.id, !f.disabled && !f.not, f.roll.clone()?);
        if self.tooltip.gone.contains(&id) { return None }
        let after = self.rings(id, own, RINGS.max(own), r.min.filter(|_| on).unwrap_or(0.), cx);
        Some(TipRow { not: f_not(self, id), after: Some(after), ..self.number_line(LineId::Row(id), vec![span("Sockets: ", LINE_FACE, LABEL_INK)], on, [r.min, r.max]) })
    }
    /// `own` of them bright, and lit up to what's asked for.
    pub(crate) fn rings(&self, id: RowId, own: usize, rings: usize, asked: f64, cx: &mut Context<Self>) -> Tag {
        let art = div().pl(px(5.)).flex().items_center().h(px(self.line_high())).children((1..=rings).map(|n| {
            let (has, lit) = (n <= own, n as f64 <= asked);
            let ring = div().marked(("tip-ring", n)).w(px(RING)).h_full().flex().items_center().justify_center().cursor_pointer().group("tip-ring")
                .when_some(self.rune_in(n), |d, art| d.child(div().marked(("added-rune", n)).absolute().size(px(RING - 1.)).flex().items_center().justify_center().rounded_full().border_1().border_dashed().border_color(super::runes_in::ADDED).child(item_picture(art, RING - 4.))))
                .when(self.rune_in(n).is_none(), |d| d.child(self.tooltip.motion.pops(("ring pops", n), lit, n, div().size(px(11.)).rounded_full().border_2().border_color(if lit { GOLD_HI } else if has { GEM } else { ca(0x1ba29b, 0.28) }).group_hover("tip-ring", |s| s.border_color(FRAME_LIT)))))
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_click(cx.listener(move |this, _, _, cx| { cx.stop_propagation(); this.ask_sockets(id, n as f64, cx) }));
            self.can_fill(n as u32, ring, cx)
        }));
        (RING * rings as f32 + 5., art.into_any_element())
    }
    /// So many sockets or more. The same ring again: any number.
    fn ask_sockets(&mut self, id: RowId, n: f64, cx: &mut Context<Self>) {
        if let Some(f) = self.row_mut(id) {
            let same = !f.disabled && !f.not && f.roll.as_ref().is_some_and(|r| r.min == Some(n));
            (f.disabled, f.not) = (same, false);
            if let Some(r) = &mut f.roll { r.min = Some(n); if r.max.is_some_and(|m| m < n) { r.max = None } }
        }
        self.changed(cx);
    }

    /// What a Vaal Orb can do to it: each a button, and those that go together can both be lit.
    pub(crate) fn gem_parts(&self, cx: &mut Context<Self>) -> Option<Vec<AnyElement>> {
        let g = self.gem_tip()?;
        let p = self.preset();
        Some(g.buttons(p).into_iter().enumerate().map(|(i, v)| {
            let (word, help) = match v {
                Vaal::Clean => ("Clean".to_owned(), "Not corrupted".to_owned()),
                Vaal::Level(n) => (format!("{} Lvl", signed(f64::from(n))), format!("Corrupted, {} level{}", signed(f64::from(n)), if n.abs() == 1 { "" } else { "s" })),
                Vaal::Quality => ("21%+".into(), "Corrupted, more than 20% quality".into()),
                Vaal::Socket => { let n = show_number(g.sockets.unwrap_or(0.) + 1.); (format!("{n} Sockets"), format!("Corrupted, {n} sockets or more")) }
                Vaal::Form => { let name = g.form().unwrap_or_default().to_owned(); (name.clone(), name) }
            };
            super::tooltip_bar::part(("tip-vaal", i), g.is_on(p, v)).relative().children(places::word(|| word.clone())).child(div().max_w(px(150.)).truncate().child(word)).tooltip(tip(help))
                .on_click(cx.listener(move |this, _, _, cx| this.press_vaal(v, cx))).into_any_element()
        }).collect())
    }
    /// Tests and pictures: the button that starts with these words.
    pub(crate) fn vaal_step(&mut self, text: &str, cx: &mut Context<Self>) {
        let Some(g) = self.gem_tip() else { return };
        let v = match text { "clean" => Vaal::Clean, "quality" => Vaal::Quality, "sockets" => Vaal::Socket, "form" => Vaal::Form, n => Vaal::Level(n.parse().unwrap_or(1)) };
        assert!(g.buttons(self.preset()).contains(&v), "no button {text}");
        self.press_vaal(v, cx)
    }
}
fn f_not(p: &Panel, id: RowId) -> bool { p.row(id).is_some_and(|f| f.not && !f.disabled) }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_says_what_was_left_out() {
        let l = |by: Option<f64>, twice: bool| Listing { corrupt_level: by, twice_corrupted: twice, ..Default::default() };
        let want = |by, twice| GemWant { vaal: GemVaal { by, twice }, total: Some(20.) };
        let all = [l(Some(1.), false), l(None, false), l(None, true), l(Some(1.), true)];
        assert_eq!(want(Some(1.), false).left_out(all.iter()).as_deref(), Some("2 of 4 shown \u{b7} 2 are 20 from the gem"));
        assert_eq!(want(Some(-1.), false).left_out(all[..2].iter()).as_deref(), Some("0 of 2 shown \u{b7} 2 aren't 21 \u{2212}1"));
        assert_eq!(want(Some(1.), true).left_out(all.iter()).as_deref(), Some("1 of 4 shown \u{b7} 2 aren't 19 +1, 1 corrupted only once"));
        assert_eq!((want(Some(1.), false).left_out(all[..1].iter()), GemWant::default().left_out(all.iter())), (None, None));
    }
}
