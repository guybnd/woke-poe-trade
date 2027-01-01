//! PoE 2: what iron runes in its sockets would make of an item, as a button beside its DPS and defences. Turned on,
//! the whole check goes by those numbers. And "Stop showing", for this button and the roll percentage beside it.
use super::Panel;
use super::tooltip::{Marked as _, Pop};
use super::tooltip_line::{Tag, num_width};
use gpui::{AnyElement, Context, Div, ScrollHandle, MouseButton, MouseDownEvent, MouseUpEvent, Rgba, Stateful, Window, canvas, div, prelude::*, px};
use std::rc::Rc;
use std::sync::Arc;
use woke_choices::Pick as Choose;
use woke_core::parser::item::ParsedItem;
use woke_core::parser::meta::ItemCategory;
use woke_price::actions::runes_in::{self, ByHand, Choice, Filled, Parked, Pick, RunesIn};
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

struct Offer { runes: RunesIn, /** What each number is with the picked ones alone, and with each step's beside them. */ with: Vec<(u32, Vec<StatFilter>)> }
#[derive(Default)]
pub(crate) struct Added {
    /// The item `offer` is about.
    of: Option<Arc<ParsedItem>>,
    offer: Option<Offer>,
    /// Its numbers as it is.
    bare: Vec<StatFilter>,
    /// The first socket a rune can be put in.
    first: Option<u32>,
    /// How many of its sockets hold something, and how many sockets the search asks for: what `offer` goes by.
    used: Option<u32>,
    asked: u32,
    filled: Filled,
    by_hand: ByHand,
    /// What runes that are out for now asked for.
    parked: Parked,
    /// Before other sockets were asked for: how many those were, how many of the best ones were in, and how many that left.
    before: Option<(u32, u32, u32)>,
    /// The item with them in it.
    item: Option<Arc<ParsedItem>>,
    /// The open list for a socket.
    list: Option<Rc<SocketList>>,
}
/// What goes in one socket: those that change the item's numbers first, each with the numbers it makes.
struct SocketList { ring: u32, /** What the socket holds without a picked one. */ back: &'static str, rows: Vec<(Choice, String)>, scroll: ScrollHandle }

fn id_of(f: &StatFilter) -> &str { f.trade_id.first().map_or("", String::as_str) }

impl Panel {
    /// What could go in its sockets is known, if only that nothing can.
    pub(crate) fn knows_runes(&self) -> bool { self.tooltip.runes.of.as_ref().is_some_and(|i| Arc::ptr_eq(i, &self.item)) }
    /// `used`: how many of its sockets hold something. None: it can't be told.
    pub(crate) fn offer_runes(&mut self, used: Option<u32>) {
        if self.knows_runes() { return }
        let (asked, own) = (self.sockets_asked(), self.item.rune_mods.clone().unwrap_or_default());
        let bare = runes_in::numbers(&self.data, &self.kit.tables, &self.item, &own, self.kit.player().stat_range);
        self.tooltip.runes = Added { of: Some(self.item.clone()), offer: self.offer_for(used, asked, &[]), bare, used, asked, first: runes_in::first_free(&self.data, &self.kit.tables, &self.item), ..Added::default() };
    }
    fn offer_for(&self, used: Option<u32>, asked: u32, picks: &[Pick]) -> Option<Offer> {
        runes_in::offer(&self.data, &self.kit.tables, &self.item, used, asked, picks).map(|runes| {
            let with = std::iter::once(0).chain(runes.steps.iter().copied()).map(|n| (n, self.numbers_with(&runes, n))).collect();
            Offer { runes, with }
        })
    }
    /// The search is for one with so many sockets or more. 0: it doesn't say.
    fn sockets_asked(&self) -> u32 {
        self.stats().iter().map(FilterOrGroup::head).find(|f| is_socket_box(f) && !f.disabled && !f.not).and_then(|f| f.roll.as_ref()?.min).map_or(0, |n| n.max(0.) as u32)
    }
    /// After a change: with other sockets asked for, as many runes as those hold. Fewer that were picked stay so many, and
    /// the item's own stay in where they were.
    pub(crate) fn runes_follow_sockets(&mut self) {
        let asked = self.sockets_asked();
        if !self.knows_runes() || asked == self.tooltip.runes.asked { return }
        let (now, was, r) = (self.filled().clone(), self.rune_rows_now(), &self.tooltip.runes);
        let (before, had) = (r.before, r.asked);
        let of = r.offer.as_ref().filter(|_| now.n > 0);
        let (full, replaced) = (of.is_some_and(|o| now.n == o.runes.most()), of.is_some_and(|o| o.runes.replaces(now.n)));
        self.has_runes(&Filled { n: 0, ..now.clone() });
        // Back at the sockets it came from.
        let back = before.filter(|b| b.0 == asked && b.2 == now.n).map(|b| b.1);
        let n = back.unwrap_or(if full { u32::MAX } else { now.n });
        let n = self.tooltip.runes.offer.as_ref().map_or(0, |o| if replaced || back.is_some() { o.runes.fits(n) } else { o.runes.fits_beside(n) });
        self.has_runes(&Filled { n, ..now.clone() });
        self.tooltip.runes.before = Some((had, now.n, n));
        self.rows_follow(was);
    }
    fn numbers_with(&self, runes: &RunesIn, n: u32) -> Vec<StatFilter> { runes.numbers(&self.data, &self.kit.tables, &self.item, n, self.kit.player().stat_range) }
    /// The numbers with what is in it now, and what the search asks for because of it.
    fn rune_rows_now(&self) -> (Vec<StatFilter>, Vec<AddedMod>) {
        let (r, n) = (&self.tooltip.runes, self.filled().n);
        match r.offer.as_ref() {
            Some(o) => (self.numbers_with(&o.runes, n), o.runes.asks(&self.data, &self.kit.tables, &self.item, n)),
            // The range can be another one since.
            None => (runes_in::numbers(&self.data, &self.kit.tables, &self.item, self.item.rune_mods.as_deref().unwrap_or_default(), self.kit.player().stat_range), vec![]),
        }
    }
    pub(crate) fn runes_by_hand(&self) -> &ByHand { &self.tooltip.runes.by_hand }
    pub(crate) fn set_by_hand(&mut self, to: ByHand) { self.tooltip.runes.by_hand = to }
    /// What the player put in its sockets.
    pub(crate) fn filled(&self) -> &Filled { &self.tooltip.runes.filled }
    /// The item as the tooltip shows it.
    pub(crate) fn item_shown(&self) -> &ParsedItem { self.tooltip.runes.item.as_deref().unwrap_or(&self.item) }
    /// This is in it, as far as it fits, and its rows say so already.
    pub(crate) fn has_runes(&mut self, to: &Filled) {
        if !to.is_empty() && !self.knows_runes() {
            let used = runes_in::used(&woke_price::actions::runes::lines_on(&self.data, &self.item).0, &self.item);
            self.offer_runes(used);
        }
        if !self.knows_runes() { return }
        let (asked, r) = (self.sockets_asked(), &self.tooltip.runes);
        if asked != r.asked || to.picks != r.filled.picks {
            let offer = self.offer_for(r.used, asked, &to.picks);
            (self.tooltip.runes.offer, self.tooltip.runes.asked) = (offer, asked);
        }
        let r = &mut self.tooltip.runes;
        // Those picked for a socket that isn't asked for now wait for it.
        r.filled = Filled { n: r.offer.as_ref().map_or(0, |o| o.runes.fits(to.n)), picks: to.picks.clone() };
        let n = r.filled.n;
        r.item = r.offer.as_ref().filter(|o| n > 0 || o.runes.picks().next().is_some()).map(|o| Arc::new(o.runes.put_in(&self.data, &self.item, n)));
    }
    /// Puts these in, or takes them out, and every search of the item follows. No change of its own yet.
    pub(crate) fn put_runes(&mut self, to: &Filled) {
        if to == self.filled() { return }
        let was = self.rune_rows_now();
        self.has_runes(to);
        self.rows_follow(was);
    }
    fn rows_follow(&mut self, (was, asked): (Vec<StatFilter>, Vec<AddedMod>)) {
        let by_value = self.is_by_value();
        let (now, asks) = self.rune_rows_now();
        runes_in::follow(&mut self.presets, &mut self.edits, &mut self.tooltip.runes.by_hand, &was, &now);
        for p in &mut self.presets.presets { runes_in::asks_follow(p.id, &mut p.filters.added_mods, &asked, &asks, &mut self.tooltip.runes.parked) }
        if by_value { self.by_value = Some(super::edits::ticks(self.stats())) }
        self.tooltip.tip = None;
    }
    /// The player's: one step to undo.
    pub(crate) fn fill_runes(&mut self, to: &Filled, wheel: bool, cx: &mut Context<Self>) {
        let was = self.filled().clone();
        self.before_changes();
        self.tooltip.runes.parked.clear();
        self.put_runes(to);
        if *self.filled() == was { return }
        self.changes.number = wheel;
        self.changed(cx);
    }
    fn most_runes(&self) -> u32 { self.tooltip.runes.offer.as_ref().map_or(0, |o| o.runes.most()) }
    /// So many of the best ones, beside those picked for a socket.
    pub(crate) fn add_runes(&mut self, n: u32, wheel: bool, cx: &mut Context<Self>) { let to = Filled { n, ..self.filled().clone() }; self.fill_runes(&to, wheel, cx) }
    /// Where its number has some in it they all go, else all the best ones go in.
    pub(crate) fn turn_runes(&mut self, lit: bool, cx: &mut Context<Self>) { if lit { self.fill_runes(&Filled::default(), false, cx) } else { self.add_runes(self.most_runes(), false, cx) } }
    /// One fewer or one more. With none left but picked ones, the last of those goes.
    fn step_runes(&mut self, up: bool, cx: &mut Context<Self>) {
        let now = self.filled().clone();
        let Some(o) = &self.tooltip.runes.offer else { return };
        if !up && now.n == 0 {
            let Some(last) = o.runes.picks().map(|p| p.0).max() else { return };
            return self.fill_runes(&Filled { n: 0, picks: now.picks.into_iter().filter(|p| p.ring != last).collect() }, true, cx)
        }
        let n = o.runes.step(now.n, up);
        self.add_runes(n, true, cx)
    }

    // ---- a rune for one socket ----

    /// A socket that says what is put in it, and opens the list on a right click.
    pub(crate) fn can_fill(&self, ring: u32, d: Stateful<Div>, cx: &mut Context<Self>) -> Stateful<Div> {
        if !self.fills_sockets(ring) { return d }
        let runes = self.tooltip.runes.offer.as_ref().map(|o| &o.runes);
        let rune = runes.and_then(|r| r.picks().find(|p| p.0 == ring).map(|p| p.1.rune.clone()).or_else(|| r.rings(self.filled().n).contains(&ring).then(|| r.rune.clone())));
        let help = format!("{}[[Click]] to search for {ring} or more\n[[Right-click]] to choose its rune", rune.map(|r| format!("Priced with {r}\n")).unwrap_or_default());
        let spots = self.tooltip.spots.clone();
        d.relative().child(canvas(move |b, _, _| { spots.borrow_mut().insert(Pop::Socket(ring), b); }, |_, _, _, _| ()).absolute().top_0().left_0().size_full())
            .tooltip(tip(help))
            .on_mouse_down(MouseButton::Right, |_: &MouseDownEvent, _, cx| cx.stop_propagation())
            .on_mouse_up(MouseButton::Right, cx.listener(move |this, _: &MouseUpEvent, w, cx| { cx.stop_propagation(); this.open_socket(ring, w, cx) }))
    }
    /// What can go in it.
    pub(crate) fn open_socket(&mut self, ring: u32, w: &mut Window, cx: &mut Context<Self>) {
        if !self.fills_sockets(ring) { return }
        let choices = runes_in::choices(&self.data, &self.kit.tables, &self.item);
        let (now, used, asked) = (self.runes_apart(), self.tooltip.runes.used, self.tooltip.runes.asked.max(self.sockets_for(ring)));
        let others: Vec<Pick> = now.into_iter().filter(|p| p.ring != ring).collect();
        let mut rows: Vec<(f64, Choice, String)> = choices.into_iter().map(|c| {
            if !c.counts { return (0., c, String::new()) }
            let picks: Vec<Pick> = others.iter().cloned().chain([Pick { ring, rune: c.rune.clone() }]).collect();
            let Some(o) = runes_in::offer(&self.data, &self.kit.tables, &self.item, used, asked, &picks) else { return (0., c, String::new()) };
            let (with, rows) = (o.put_in(&self.data, &self.item, 0), self.numbers_with(&o, 0));
            (runes_in::worth(&self.data, &with), c, self.makes(&rows))
        }).collect();
        rows.sort_by(|a, b| b.1.counts.cmp(&a.1.counts).then(b.0.total_cmp(&a.0)).then_with(|| a.1.rune.cmp(&b.1.rune)));
        let back = if runes_in::holds_own(&self.data, &self.kit.tables, &self.item, used, &others, ring) { "Original rune" } else { "Empty socket" };
        self.tooltip.runes.list = Some(Rc::new(SocketList { ring, back, rows: rows.into_iter().map(|r| (r.1, r.2)).collect(), scroll: ScrollHandle::new() }));
        self.open_pop(Pop::Socket(ring), w, cx)
    }
    /// The sockets to search for so that it has this one. The site doesn't count one whose rune never leaves it.
    fn sockets_for(&self, ring: u32) -> u32 { ring + 1 - self.tooltip.runes.first.unwrap_or(1).min(ring) }
    pub(crate) fn fills_sockets(&self, ring: u32) -> bool { self.knows_runes() && self.tooltip.runes.first.is_some_and(|f| ring >= f) }
    #[cfg(test)]
    pub(crate) fn in_list(&self, rune: &str) -> usize { self.tooltip.runes.list.as_ref().unwrap().rows.iter().position(|r| r.0.rune == rune).unwrap_or_else(|| panic!("no {rune}")) }
    /// What was put in, each in its own socket.
    fn runes_apart(&self) -> Vec<Pick> { self.tooltip.runes.offer.as_ref().map_or(vec![], |o| o.runes.apart(self.filled().n)) }
    /// The item's numbers of these rows that runes can change, in words.
    fn makes(&self, rows: &[StatFilter]) -> String {
        // As its rows do: one kind of damage that gets another has no total of its own.
        let of = |id: &str| rows.iter().filter(|_| self.tooltip.runes.bare.iter().any(|b| id_of(b) == id)).find(|f| id_of(f) == id).and_then(|f| f.roll.as_ref()).map(|r| r.value.trunc());
        let weapon = [("item.total_dps", "DPS"), ("item.physical_dps", "DPS"), ("item.elemental_dps", "DPS")].into_iter().find_map(|(id, w)| Some(format!("{} {w}", of(id)?)));
        weapon.unwrap_or_else(|| [("item.armour", "AR"), ("item.evasion_rating", "EV"), ("item.energy_shield", "ES"), ("item.ward", "Ward")].into_iter().filter_map(|(id, w)| Some(format!("{} {w}", of(id)?))).collect::<Vec<_>>().join(" \u{b7} "))
    }
    /// That one in the socket, or None: what is in it on the item. A socket it doesn't have is asked for.
    pub(crate) fn pick_rune(&mut self, ring: u32, rune: Option<String>, cx: &mut Context<Self>) {
        let mut picks = self.runes_apart();
        // Those that wait for their socket still do.
        picks.extend(self.filled().picks.iter().filter(|p| !picks.iter().any(|a| a.ring == p.ring)).cloned().collect::<Vec<_>>());
        picks.retain(|p| p.ring != ring);
        let asks = self.sockets_for(ring);
        let more = rune.is_some() && ring > self.item.rune_sockets.unwrap_or(0) && asks > self.tooltip.runes.asked;
        picks.extend(rune.map(|rune| Pick { ring, rune }));
        picks.sort_by_key(|p| p.ring);
        self.before_changes();
        if more && let Some(f) = self.stats().iter().map(FilterOrGroup::head).find(|f| is_socket_box(f)).map(|f| f.id).and_then(|id| self.row_mut(id)) {
            (f.disabled, f.not) = (false, false);
            if let Some(r) = &mut f.roll { r.min = Some(f64::from(asks)); if r.max.is_some_and(|m| m < f64::from(asks)) { r.max = None } }
        }
        self.tooltip.runes.parked.clear();
        self.put_runes(&Filled { n: 0, picks });
        self.changed(cx);
    }
    pub(crate) fn socket_pop(&self, ring: u32, cx: &mut Context<Self>) -> AnyElement {
        let Some(list) = self.tooltip.runes.list.as_ref().filter(|l| l.ring == ring) else { return div().into_any_element() };
        let now = self.runes_apart().into_iter().find(|p| p.ring == ring).map(|p| p.rune);
        let head = |words: &'static str| div().flex_none().px(px(8.)).pt(px(6.)).pb(px(2.)).label(px(12.)).text_color(c(0xa0978a)).child(words);
        let row = |id: (&'static str, usize), on: bool| div().marked(id).flex_none().flex().items_center().gap(px(8.)).px(px(8.)).py(px(3.)).cursor_pointer().hover(|h| h.bg(ACCENT_SOFT)).when(on, |d| d.bg(ca(0xd4a64a, 0.18)));
        let back = now.is_some().then(|| row(("socket-back", 0), false).label(px(14.)).line_height(px(20.)).child(list.back)
            .on_click(cx.listener(move |this, _, w, cx| { this.shut_pop(w, cx); this.pick_rune(ring, None, cx) })));
        let counted = list.rows.iter().take_while(|r| r.0.counts).count();
        let rows = list.rows.iter().enumerate().flat_map(|(i, (rune, makes))| {
            let title = if i == 0 && counted > 0 { Some(head("Modifies base stats")) } else if i == counted { Some(head("Adds modifiers")) } else { None };
            let name = rune.rune.clone();
            let one = self.names_item(row(("socket-rune", i), now.as_ref() == Some(&rune.rune)), rune.rune.clone())
                .child(div().flex_none().child(item_picture(&rune.icon, 22.)))
                .child(div().flex_1().min_w_0().flex().flex_col().child(div().truncate().label(px(14.)).line_height(px(17.)).child(rune.rune.clone())).children(rune.words().map(|l| div().text_size(px(11.5)).line_height(px(14.)).text_color(c(0x8f8fd8)).child(l.replace('\n', " ")))))
                .when(!makes.is_empty(), |d| d.child(div().marked(("socket-makes", i)).flex_none().num(px(12.)).semibold().text_color(ADDED).child(makes.clone())))
                .on_click(cx.listener(move |this, _, w, cx| { this.shut_pop(w, cx); this.pick_rune(ring, Some(name.clone()), cx) }));
            title.map(|t| t.into_any_element()).into_iter().chain([one.into_any_element()])
        }).collect::<Vec<_>>();
        div().p(px(4.)).flex().flex_col().children(back).child(div().marked("socket-list").flex().flex_col().max_h(px(330.)).overflow_y_scroll().track_scroll(&list.scroll).on_scroll(|_, _, _| wheel::elsewhere()).children(rows)).into_any_element()
    }

    /// Runes change this row's number: as it is, and with the picked ones and `n` more.
    fn with_runes(&self, f: &StatFilter, n: u32) -> Option<(f64, f64)> {
        let (r, value) = (&self.tooltip.runes, |rows: &[StatFilter]| Some(runes_in::same_number(rows, f)?.roll.as_ref()?.value));
        let o = r.offer.as_ref().filter(|_| self.knows_runes() && runes_in::raises(f))?;
        let (bare, with) = (value(&r.bare)?, value(&o.with.iter().find(|w| w.0 == n)?.1)?);
        (with.trunc() != bare.trunc()).then_some((bare, with))
    }
    pub(crate) fn raised_by_runes(&self, f: &StatFilter) -> bool { !self.filled().is_empty() && self.with_runes(f, self.filled().n).is_some() }
    /// The picture of the rune that was put in a socket.
    pub(crate) fn rune_in(&self, ring: usize) -> Option<&str> {
        let runes = &self.tooltip.runes.offer.as_ref()?.runes;
        let ring = ring as u32;
        runes.picks().find(|p| p.0 == ring).map(|p| p.1.icon.as_str()).or_else(|| runes.rings(self.filled().n).contains(&ring).then_some(runes.icon.as_str()))
    }

    /// The button after a number: what it would be with all of them, or what it is with those in it. `short`: not how many.
    pub(crate) fn runes_chip(&self, l: &TipLine, f: Option<&StatFilter>, short: bool, w: &Window, cx: &mut Context<Self>) -> Option<Tag> {
        let (f, Words::Prop { label, key, .. }) = (f?, &l.words) else { return None };
        let offer = self.tooltip.runes.offer.as_ref()?;
        let runes = &offer.runes;
        let (now, most) = (self.filled().n, runes.most());
        let counted: Vec<&str> = runes.picks().filter(|p| p.1.counts).map(|p| p.1.rune.as_str()).collect();
        let number = |rows: &[StatFilter]| Some(runes_in::same_number(rows, f).filter(|_| runes_in::raises(f))?.roll.as_ref()?.value);
        let at = |n: u32| number(&offer.with.iter().find(|w| w.0 == n)?.1);
        let (none, with_now) = (number(&self.tooltip.runes.bare)?, at(now)?);
        // No rune does anything to this one.
        if offer.with.iter().all(|w| number(&w.1).is_none_or(|v| v.trunc() == none.trunc())) { return None }
        // With some in, it stays whatever they come to.
        let lit = now > 0 || !counted.is_empty();
        if !lit && !self.kit.player().runes_added { return None }
        let n = if lit { now } else { most };
        let with = at(n)?;
        // Not lit it offers more, never less.
        if !lit && with.trunc() <= with_now.trunc() { return None }
        // A weapon's goes by all its damage.
        let is_total = |f: &StatFilter| id_of(f) == "item.total_dps";
        let weapon = self.item.category.as_ref().is_some_and(ItemCategory::is_weapon);
        let total = || self.tooltip.tip.iter().flat_map(|t| t.lines()).any(|l| l.row.and_then(|r| self.stats().get(r)).is_some_and(|s| is_total(s.head())));
        if weapon && !is_total(f) && total() { return None }

        // With them in, the line has the number itself: then it says what they add.
        let say = |n: u32, v: f64, on: bool| {
            let v = if on { format!("{:+}", v.trunc() - none.trunc()) } else { v.trunc().to_string() };
            if short { v } else { format!("{} = {v}", n + counted.len() as u32) }
        };
        let words = say(n, with, lit);
        // As wide for any number of them: what stands beside it stays.
        let wide = runes.steps.iter().filter_map(|n| Some((*n, at(*n)?))).flat_map(|(n, v)| [false, true].map(|on| num_width(&say(n, v, on), SIZE, w))).fold(num_width(&words, SIZE, w), f32::max).ceil() + ART + 3. + 12.;
        let (ink, edge) = if lit { (ADDED, c(0xa8843e)) } else { (c(0xa89a7c), c(0x4a3d28)) };
        let mut of: Vec<(&str, u32)> = vec![];
        for rune in counted.iter().copied().chain(std::iter::repeat_n(runes.rune.as_str(), n as usize)) { match of.iter_mut().find(|o| o.0 == rune) { Some(o) => o.1 += 1, None => of.push((rune, 1)) } }
        let many = of.iter().map(|(rune, n)| format!("{n} {rune}{}", if *n == 1 { "" } else { "s" })).collect::<Vec<_>>().join(" and ");
        let them = if of.iter().map(|o| o.1).sum::<u32>() == 1 { "it" } else { "them" };
        let some = runes.steps.len() > 1 || !self.filled().picks.is_empty();
        let held = if !counted.is_empty() { "" } else if runes.replaces(n) { " in place of its own" } else { " in the empty sockets" };
        let held = runes.more_sockets(n).map_or(held.into(), |s| format!("{held}, as if it had {s} sockets"));
        let help = if lit { format!("{label} with {many}{held}. Without {them} it is {}.\n[[Click]] to take {} out", none.trunc(), if runes.picks().count() > counted.len() { "all runes you added" } else { them }) }
            else { format!("{label} with {many}{held}\n[[Click]] to price it like that") };
        let help = if some { format!("{help}\n[[Scroll]] for fewer or more") } else { help };
        let icon = if n == 0 { runes.picks().find(|p| p.1.counts).map_or(runes.icon.as_str(), |p| p.1.icon.as_str()) } else { runes.icon.as_str() };
        let chip = div().marked(gpui::SharedString::from(format!("runes-in-{key}"))).relative().flex().flex_none().items_center().gap(px(3.)).h(px(18.)).w(px(wide)).px(px(5.)).rounded(px(2.)).border_1().border_color(edge).bg(if lit { c(0x2a1f0c) } else { c(0x0a0806) })
            .num(px(SIZE)).semibold().line_height(px(16.)).text_color(ink).whitespace_nowrap().cursor_pointer().hover(|s| s.border_color(FRAME_LIT))
            .child(item_picture(icon, ART)).child(words).tooltip(tip(help))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_mouse_down(MouseButton::Middle, |_, _, cx| cx.stop_propagation())
            .on_click(cx.listener(move |this, _, _, cx| { cx.stop_propagation(); this.turn_runes(lit, cx) }))
            .on_scroll(cx.listener(|this, e: &gpui::ScrollEvent, _, cx| if let Some(up) = wheel::notch("runes-in", e, cx) {
                this.step_runes(up, cx)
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
        if what == Shown::Runes && !on { self.fill_runes(&Filled::default(), false, cx) }
        self.set_picks(vec![match what { Shown::Percent => Choose::RollPercent(on), Shown::Runes => Choose::RunesAdded(on) }], cx)
    }
}
