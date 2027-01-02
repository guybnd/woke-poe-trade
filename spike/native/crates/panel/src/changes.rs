//! Takes changes to a check back: the last one, or all of them.
use super::edits::Tick;
use super::Panel;
use super::unique_base::Swapped;
use gpui::Context;
use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};
use woke_core::ParsedItem;
use woke_price::actions::Edits;
use woke_price::filters::types::ItemFilters;
use woke_price::maps::{strip, tablet, valdo};
use woke_price::{Presets, RowId};

/// A number that goes on within this long is still one change.
const GOES_ON: Duration = Duration::from_millis(700);
const MOST: usize = 100;
/// Clicks this close together are searched for once.
const RESTS: Duration = Duration::from_millis(900);

/// What the search asks, to see whether a click changed it.
#[derive(Clone, PartialEq)]
struct Asks { preset: &'static str, filters: ItemFilters, stats: String }
#[derive(Clone)]
struct Kept {
    asks: Asks,
    presets: Presets,
    /// A unique can be searched on another base than the copied one.
    item: Arc<ParsedItem>,
    swapped: Option<Swapped>,
    edits: Edits,
    runes: woke_price::actions::runes_in::Filled,
    by_hand: woke_price::actions::runes_in::ByHand,
    by_value: Option<Vec<Tick>>,
    raw: Option<HashMap<RowId, [super::tooltip::Ends; 2]>>,
    gone: Vec<RowId>,
    tablet_was: Vec<(usize, tablet::Want)>,
    strips: (strip::Strip, tablet::Strip, valdo::Strip),
}

/// The changes made to this check by hand.
#[derive(Default)]
pub(crate) struct Changes {
    /// As it opened, and as it is.
    ends: Option<Box<(Kept, Kept)>>,
    before: Vec<Kept>,
    /// The change that runs moves a number.
    pub number: bool,
    last: Option<(Instant, bool)>,
    /// How many changes a search was to follow.
    turn: usize,
}

impl Panel {
    fn kept_now(&self) -> Kept {
        let p = self.preset();
        let asks = Asks { preset: self.presets.active, filters: p.filters.clone(), stats: format!("{:?}", p.stats) };
        Kept {
            asks, presets: self.presets.clone(), item: self.item.clone(), swapped: self.swapped.clone(), edits: self.edits.clone(), runes: self.filled().clone(), by_hand: self.runes_by_hand().clone(), by_value: self.by_value.clone(), raw: self.tooltip.raw.clone(), gone: self.tooltip.gone.clone(),
            tablet_was: self.tooltip.tablet_was.clone(), strips: (self.maps.strip.clone(), self.maps.tablet.clone(), self.maps.valdo.clone()),
        }
    }
    /// The mouse is over the filters: how they are now is where the changes start from.
    pub(crate) fn before_changes(&mut self) {
        if self.changes.ends.is_none() { let now = self.kept_now(); self.changes.ends = Some(Box::new((now.clone(), now))) }
    }
    /// After a change. One number on its way is one change, however many steps it takes.
    pub(crate) fn note_change(&mut self, cx: &mut Context<Self>) {
        let number = std::mem::take(&mut self.changes.number);
        if self.changes.ends.is_none() { return }
        let (now, at, dragged) = (self.kept_now(), cx.background_executor().now(), self.drag.is_some());
        let c = &mut self.changes;
        let Some(ends) = c.ends.as_mut() else { return };
        let same = ends.1.asks == now.asks;
        let was = std::mem::replace(&mut ends.1, now);
        if same { return }
        let goes_on = c.last.is_some_and(|(last, drag)| number && (drag && dragged || at.saturating_duration_since(last) < GOES_ON));
        if !goes_on {
            if c.before.len() == MOST { c.before.remove(0); }
            c.before.push(was);
        }
        c.last = number.then_some((at, dragged));
        self.search_after_clicks(cx);
    }
    /// "Search again after a click": once the clicks rest, and only a check that was searched.
    fn search_after_clicks(&mut self, cx: &mut Context<Self>) {
        if self.listings.is_none() || !self.kit.player().search_again { return }
        self.changes.turn += 1;
        let turn = self.changes.turn;
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(RESTS).await;
            let _ = this.update(cx, |this, cx| {
                if this.changes.turn != turn { return }
                if this.drag.is_some() { return this.search_after_clicks(cx) }
                if let Some(bulk) = this.listings.as_ref().map(|l| l.is_bulk()).filter(|_| this.can_search()) { this.search(bulk, false, cx) }
            });
        }).detach();
    }
    /// A currency picked on its chip is no change to the filters: taking one of those back leaves it.
    pub(crate) fn keep_currency(&mut self, to: Option<String>) {
        let active = self.presets.active;
        let c = &mut self.changes;
        for k in c.ends.iter_mut().flat_map(|e| [&mut e.0, &mut e.1]).chain(&mut c.before) {
            if k.asks.preset == active { k.asks.filters.trade.currency = to.clone() }
            for p in k.presets.presets.iter_mut().filter(|p| p.id == active) { p.filters.trade.currency = to.clone() }
        }
    }
    /// It isn't as it opened.
    pub(crate) fn is_changed(&self) -> bool { self.changes.ends.as_ref().is_some_and(|e| e.0.asks != e.1.asks) }
    /// Ctrl + Z: the last change is taken back. False: there is none.
    pub fn undo_change(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(to) = self.changes.before.pop() else { return false };
        self.put_kept(to, cx);
        true
    }
    /// "Reset": as it opened. Ctrl + Z takes that back too.
    pub(crate) fn reset_changes(&mut self, cx: &mut Context<Self>) {
        let Some((first, now)) = self.changes.ends.as_deref().cloned() else { return };
        self.changes.before.push(now);
        self.put_kept(first, cx);
    }
    fn put_kept(&mut self, to: Kept, cx: &mut Context<Self>) {
        let base = !Arc::ptr_eq(&to.item, &self.item);
        (self.item, self.swapped) = (to.item, to.swapped);
        let other = to.presets.active != self.presets.active;
        self.shut_menu();
        self.boxes.clear();
        (self.drag, self.tooltip.pop) = (None, None);
        (self.presets, self.edits, self.by_value) = (to.presets, to.edits, to.by_value);
        (self.tooltip.raw, self.tooltip.gone, self.tooltip.tablet_was) = (to.raw, to.gone, to.tablet_was);
        self.has_runes(&to.runes);
        self.set_by_hand(to.by_hand);
        // Nothing takes them out there.
        if !self.as_tooltip() { self.put_runes(&Default::default()) }
        (self.maps.strip, self.maps.tablet, self.maps.valdo) = to.strips;
        if other { self.ceilings = self.start_ceilings(); self.league_follows(cx) }
        let ends = self.changes.ends.take();
        self.changed(cx);
        if base { self.priced_anew(cx) }
        self.changes.last = None;
        self.changes.ends = ends.map(|mut e| { e.1 = self.kept_now(); e });
        self.search_after_clicks(cx);
    }
}
