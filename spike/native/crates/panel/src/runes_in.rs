//! PoE 2: what iron runes in its sockets would make of an item, as a button beside its DPS and defences. Turned on,
//! the whole check goes by those numbers. And "Stop showing", for this button and the roll percentage beside it.
use super::Panel;
use super::tooltip::{Marked as _, Pop};
use super::tooltip_line::{Tag, num_width};
use gpui::{AnyElement, Context, Div, MouseButton, MouseDownEvent, MouseUpEvent, Rgba, Stateful, Window, canvas, div, prelude::*, px};
use std::sync::Arc;
use woke_choices::Pick;
use woke_core::parser::item::ParsedItem;
use woke_core::parser::meta::ItemCategory;
use woke_price::actions::runes_in::{self, ByHand, RunesIn};
use woke_price::look::order::is_socket_box;
use woke_price::look::tooltip::{TipLine, Words};
use woke_price::*;
use woke_ui::text_input::wheel;
use woke_ui::theme::*;
use woke_ui::widgets::{item_picture, tip};

/// A number that added runes raised, and the ring around one.
pub(crate) const ADDED: Rgba = c(0xffb52e);
const SIZE: f32 = 11.5;
const ART: f32 = 15.;

/// What a right click can take off every item's lines.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Shown { Percent, Runes }

struct Offer { runes: RunesIn, /** What each number is with none of them in it, and with each step's. */ with: Vec<(u32, Vec<StatFilter>)> }
#[derive(Default)]
pub(crate) struct Added {
    /// The item `offer` is about.
    of: Option<Arc<ParsedItem>>,
    offer: Option<Offer>,
    /// How many of its sockets hold something, and how many sockets the search asks for: what `offer` goes by.
    used: Option<u32>,
    asked: u32,
    n: u32,
    by_hand: ByHand,
    /// The item with them in it.
    item: Option<Arc<ParsedItem>>,
}

fn id_of(f: &StatFilter) -> &str { f.trade_id.first().map_or("", String::as_str) }

impl Panel {
    /// What could go in its sockets is known, if only that nothing can.
    pub(crate) fn knows_runes(&self) -> bool { self.tooltip.runes.of.as_ref().is_some_and(|i| Arc::ptr_eq(i, &self.item)) }
    /// `used`: how many of its sockets hold something. None: it can't be told.
    pub(crate) fn offer_runes(&mut self, used: Option<u32>) {
        if self.knows_runes() { return }
        let asked = self.sockets_asked();
        self.tooltip.runes = Added { of: Some(self.item.clone()), offer: self.offer_for(used, asked), used, asked, ..Added::default() };
    }
    fn offer_for(&self, used: Option<u32>, asked: u32) -> Option<Offer> {
        runes_in::offer(&self.data, &self.kit.tables, &self.item, used, asked).map(|runes| {
            let with = std::iter::once(0).chain(runes.steps.iter().copied()).map(|n| (n, self.numbers_with(&runes, n))).collect();
            Offer { runes, with }
        })
    }
    /// The search is for one with so many sockets or more. 0: it doesn't say.
    fn sockets_asked(&self) -> u32 {
        self.stats().iter().map(FilterOrGroup::head).find(|f| is_socket_box(f) && !f.disabled && !f.not).and_then(|f| f.roll.as_ref()?.min).map_or(0, |n| n.max(0.) as u32)
    }
    /// What could go in it goes by the sockets that are asked for.
    fn fit_offer(&mut self) {
        let asked = self.sockets_asked();
        if !self.knows_runes() || asked == self.tooltip.runes.asked { return }
        let offer = self.offer_for(self.tooltip.runes.used, asked);
        (self.tooltip.runes.offer, self.tooltip.runes.asked) = (offer, asked);
    }
    /// After a change: with other sockets asked for, as many runes as those hold. Fewer that were picked stay so many.
    pub(crate) fn runes_follow_sockets(&mut self) {
        let (n, was) = (self.runes_added(), self.tooltip.runes.offer.as_ref().map(|o| o.runes.clone()));
        let asked = self.tooltip.runes.asked;
        self.fit_offer();
        let Some(was) = was.filter(|_| n > 0 && asked != self.tooltip.runes.asked) else { return };
        let to = if n == was.most() { self.most_runes() } else { n };
        self.move_runes(&was, n, to);
    }
    fn numbers_with(&self, runes: &RunesIn, n: u32) -> Vec<StatFilter> { runes.numbers(&self.data, &self.kit.tables, &self.item, n, self.kit.player().stat_range) }
    pub(crate) fn runes_by_hand(&self) -> &ByHand { &self.tooltip.runes.by_hand }
    pub(crate) fn set_by_hand(&mut self, to: ByHand) { self.tooltip.runes.by_hand = to }
    /// How many are added now.
    pub(crate) fn runes_added(&self) -> u32 { self.tooltip.runes.n }
    /// The item as the tooltip shows it.
    pub(crate) fn item_shown(&self) -> &ParsedItem { self.tooltip.runes.item.as_deref().unwrap_or(&self.item) }
    /// So many of them are in it, and its rows say so already.
    pub(crate) fn has_runes(&mut self, n: u32) {
        if n > 0 && !self.knows_runes() {
            let used = runes_in::used(&woke_price::actions::runes::lines_on(&self.data, &self.item).0, &self.item);
            self.offer_runes(used);
        }
        self.fit_offer();
        let made = self.tooltip.runes.offer.as_ref().map(|o| o.runes.fits(n)).filter(|n| *n > 0 && self.knows_runes());
        let item = made.and_then(|n| Some(Arc::new(self.tooltip.runes.offer.as_ref()?.runes.put_in(&self.data, &self.item, n))));
        (self.tooltip.runes.n, self.tooltip.runes.item) = (made.unwrap_or(0), item);
    }
    /// Puts so many in, or takes them out, and every search of the item follows. No change of its own yet.
    pub(crate) fn put_runes(&mut self, n: u32) {
        let was = self.runes_added();
        if n == was { return }
        if !self.knows_runes() { self.has_runes(n) }
        let Some(runes) = self.tooltip.runes.offer.as_ref().map(|o| o.runes.clone()) else { return };
        self.move_runes(&runes, was, n);
    }
    /// From `n` of them, as they were in it, to so many.
    fn move_runes(&mut self, were: &RunesIn, n: u32, to: u32) {
        let by_value = self.is_by_value();
        self.has_runes(to);
        let (was, n) = (self.numbers_with(were, n), self.runes_added());
        // Nothing goes in it any more: then none of them are, by either.
        let runes = self.tooltip.runes.offer.as_ref().map_or(were, |o| &o.runes);
        let now = self.numbers_with(runes, n);
        runes_in::follow(&mut self.presets, &mut self.edits, &mut self.tooltip.runes.by_hand, &was, &now, |f| runes.takes_out(&self.data, f, n));
        if by_value { self.by_value = Some(super::edits::ticks(self.stats())) }
        self.tooltip.tip = None;
    }
    /// The player's: one step to undo.
    pub(crate) fn add_runes(&mut self, n: u32, wheel: bool, cx: &mut Context<Self>) {
        let was = self.runes_added();
        self.before_changes();
        self.put_runes(n);
        if self.runes_added() == was { return }
        self.changes.number = wheel;
        self.changed(cx);
    }
    fn most_runes(&self) -> u32 { self.tooltip.runes.offer.as_ref().map_or(0, |o| o.runes.most()) }
    /// All of them, or none.
    pub(crate) fn turn_runes(&mut self, cx: &mut Context<Self>) { let n = if self.runes_added() > 0 { 0 } else { self.most_runes() }; self.add_runes(n, false, cx) }

    /// Runes change this row's number.
    fn with_runes(&self, f: &StatFilter, n: u32) -> Option<(f64, f64)> {
        let o = self.tooltip.runes.offer.as_ref().filter(|_| self.knows_runes() && runes_in::raises(f))?;
        let of = |n: u32| Some(runes_in::same_number(&o.with.iter().find(|w| w.0 == n)?.1, f)?.roll.as_ref()?.value);
        let (none, with) = (of(0)?, of(n)?);
        (with.trunc() > none.trunc()).then_some((none, with))
    }
    pub(crate) fn raised_by_runes(&self, f: &StatFilter) -> bool { self.runes_added() > 0 && self.with_runes(f, self.runes_added()).is_some() }
    /// The added rune's picture where a socket has one: they go in the empty ones, after those that hold something, or in all but those whose rune stays.
    pub(crate) fn rune_in(&self, ring: usize) -> Option<&str> {
        let (added, o) = (self.runes_added() as usize, self.tooltip.runes.offer.as_ref()?);
        let used = o.runes.held(added as u32) as usize;
        (ring > used && ring <= used + added).then_some(o.runes.icon.as_str())
    }

    /// The button after a number: what it would be with all of them, or what it is with those in it. `short`: not how many.
    pub(crate) fn runes_chip(&self, l: &TipLine, f: Option<&StatFilter>, short: bool, w: &Window, cx: &mut Context<Self>) -> Option<Tag> {
        let (f, Words::Prop { label, key, .. }) = (f?, &l.words) else { return None };
        // With some in, it stays: nothing else takes them out.
        if !self.kit.player().runes_added && self.runes_added() == 0 { return None }
        let runes = &self.tooltip.runes.offer.as_ref()?.runes;
        let (added, most) = (self.runes_added(), runes.most());
        let n = if added > 0 { added } else { most };
        let (none, with) = self.with_runes(f, n)?;
        // A weapon's goes by all its damage.
        let is_total = |f: &StatFilter| id_of(f) == "item.total_dps";
        let weapon = self.item.category.as_ref().is_some_and(ItemCategory::is_weapon);
        let total = || self.tooltip.tip.iter().flat_map(|t| t.lines()).any(|l| l.row.and_then(|r| self.stats().get(r)).is_some_and(|s| is_total(s.head())));
        if weapon && !is_total(f) && total() { return None }

        // With them in, the line has the number itself: then it says what they add.
        let say = |n: u32, v: f64, on: bool| {
            let v = if on { format!("+{}", v.trunc() - none.trunc()) } else { v.trunc().to_string() };
            if short { v } else { format!("{n} = {v}") }
        };
        let words = say(n, with, added > 0);
        // As wide for any number of them: what stands beside it stays.
        let wide = runes.steps.iter().filter_map(|n| Some((*n, self.with_runes(f, *n)?.1))).flat_map(|(n, v)| [false, true].map(|on| num_width(&say(n, v, on), SIZE, w))).fold(0., f32::max).ceil() + ART + 3. + 12.;
        let (ink, edge) = if added > 0 { (ADDED, c(0xa8843e)) } else { (c(0xa89a7c), c(0x4a3d28)) };
        let many = format!("{n} {}{}", runes.rune, if n == 1 { "" } else { "s" });
        let (some, them) = (runes.steps.len() > 1, if n == 1 { "it" } else { "them" });
        let held = if runes.replaces(n) { "in place of its own" } else { "in the empty sockets" };
        let held = runes.more_sockets(n).map_or(held.into(), |s| format!("{held}, as if it had {s} sockets"));
        let help = if added > 0 { format!("{label} with {many} {held}. Without {them} it is {}.\n[[Click]] to take {them} out", none.trunc()) }
            else { format!("{label} with {many} {held}\n[[Click]] to price it like that") };
        let help = if some { format!("{help}\n[[Scroll]] for fewer or more") } else { help };
        let chip = div().marked(gpui::SharedString::from(format!("runes-in-{key}"))).relative().flex().flex_none().items_center().gap(px(3.)).h(px(18.)).w(px(wide)).px(px(5.)).rounded(px(2.)).border_1().border_color(edge).bg(if added > 0 { c(0x2a1f0c) } else { c(0x0a0806) })
            .num(px(SIZE)).semibold().line_height(px(16.)).text_color(ink).whitespace_nowrap().cursor_pointer().hover(|s| s.border_color(FRAME_LIT))
            .child(item_picture(&runes.icon, ART)).child(words).tooltip(tip(help))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_mouse_down(MouseButton::Middle, |_, _, cx| cx.stop_propagation())
            .on_click(cx.listener(|this, _, _, cx| { cx.stop_propagation(); this.turn_runes(cx) }))
            .on_scroll(cx.listener(|this, e: &gpui::ScrollEvent, _, cx| if let Some(up) = wheel::notch("runes-in", e, cx) {
                let n = this.runes_added();
                let to = this.tooltip.runes.offer.as_ref().map_or(n, |o| o.runes.step(n, up));
                this.add_runes(to, true, cx)
            }));
        let chip = self.can_stop(Pop::Stop(Shown::Runes, key), chip, cx);
        Some((wide + 6., div().ml(px(6.)).h(px(self.line_high())).flex().items_center().child(chip).into_any_element()))
    }

    /// A right click on it offers to show it no more.
    pub(crate) fn can_stop(&self, pop: Pop, d: Stateful<Div>, cx: &mut Context<Self>) -> Stateful<Div> {
        let spots = self.tooltip.spots.clone();
        d.child(canvas(move |b, _, _| { spots.borrow_mut().insert(pop, b); }, |_, _, _, _| ()).absolute().top_0().left_0().size_full())
            .on_mouse_down(MouseButton::Right, |_: &MouseDownEvent, _, cx| cx.stop_propagation())
            .on_mouse_up(MouseButton::Right, cx.listener(move |this, _: &MouseUpEvent, w, cx| { cx.stop_propagation(); this.open_pop(pop, w, cx) }))
    }
    pub(crate) fn stop_pop(&self, what: Shown, cx: &mut Context<Self>) -> AnyElement {
        div().p(px(4.)).child(div().marked("stop-showing").px(px(8.)).py(px(4.)).label(px(14.)).line_height(px(18.)).whitespace_nowrap().cursor_pointer().hover(|h| h.bg(ACCENT_SOFT)).child("Stop showing").tooltip(tip("On every item. The gear at the top turns it on again."))
            .on_click(cx.listener(move |this, _, w, cx| { this.shut_pop(w, cx); this.show_or_not(what, false, cx) }))).into_any_element()
    }
    /// Without its button nothing could take the runes out.
    pub(crate) fn show_or_not(&mut self, what: Shown, on: bool, cx: &mut Context<Self>) {
        if what == Shown::Runes && !on { self.add_runes(0, false, cx) }
        self.set_picks(vec![match what { Shown::Percent => Pick::RollPercent(on), Shown::Runes => Pick::RunesAdded(on) }], cx)
    }
}
