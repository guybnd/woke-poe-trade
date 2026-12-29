//! A map or waystone in the tooltip look: what its lines ask for and how you rated them, its tier, "8 mods", its verdict
//! and your saved searches. All of it is the map box's own search (`woke_price::maps::board`), on the item's lines.
use super::Panel;
use super::frame::text_width;
use super::item_tip::text::{LINE_FACE, Span, span};
use super::map_board::rating_word;
use super::map_strip::verdict_colour;
use super::maps::MapMenu;
use super::numbers::{Num, NumberBox};
use super::tooltip::{Marked as _, Pop};
use super::tooltip_item::word;
use super::tooltip_line::{Tag, chip_width, tag_chip};
use gpui::{AnyElement, Context, MouseButton, MouseDownEvent, Pixels, Point, Rgba, Window, div, prelude::*, px};
use std::collections::HashMap;
use std::rc::Rc;
use woke_price::RowId;
use woke_price::maps::State;
use woke_price::maps::board::{self, Facts, Farm, Pick, Row};
use woke_price::maps::settings::Rating;
use woke_ui::places;
use woke_ui::theme::*;
use woke_ui::widgets::tip;

/// Above this a tier is no tier.
const BAD: Rgba = c(0xe0675a);
const CARE: Rgba = c(0xe3b341);
const GOOD: Rgba = c(0x6fbf5a);
/// How wide a saved search's name is while it's typed, and the most it is on the bar.
const NAMING: f32 = 96.;

/// A rating's sign and colour. None for a mod you haven't rated.
pub(crate) fn rated_as(r: Rating) -> Option<(char, Rgba)> {
    match r { Rating::Deadly => Some(('\u{f54c}', BAD)), Rating::Warn => Some(('\u{f071}', CARE)), Rating::Good => Some(('\u{f164}', GOOD)), Rating::Ok => None }
}

/// The map's own mods by their rows. A mod of several lines has the same on each: false for all but its first.
pub(crate) type MapRows = HashMap<RowId, (Row, bool)>;

impl Panel {
    /// The map's search, while its item is drawn as the tooltip.
    pub(crate) fn map_tip(&self) -> Option<Rc<Facts>> { self.maps.board.clone().filter(|b| !b.by_name && !b.bulk) }
    /// Worked out with each drawing, for the lines and the clicks on them.
    pub(crate) fn find_map_rows(&mut self) {
        let mut out = MapRows::new();
        if let Some(f) = self.map_tip() {
            let of = |id: RowId| f.own.iter().chain(&f.must).chain(&f.never).find(|r| r.pick == Some(Pick::Own(id)));
            let mut last: Option<Row> = None;
            for id in self.tip_rows() {
                if let Some(r) = of(id) { last = Some(r.clone()); out.insert(id, (r.clone(), true)); continue }
                // The mod's other lines ask for it again: they go with its first.
                let other = f.owned.contains(&id) && self.row(id).is_some_and(|r| woke_price::maps::strip::label_of(r).is_none());
                match last.clone().filter(|_| other) { Some(r) => { out.insert(id, (r, false)); } None => last = None }
            }
        }
        self.tooltip.map_rows = out;
    }
    pub(crate) fn map_row(&self, id: RowId) -> Option<&(Row, bool)> { self.tooltip.map_rows.get(&id) }
    /// Where a mod of the map is in the search.
    pub(crate) fn map_state(&self, r: &Row) -> State {
        match r.pick { Some(Pick::Own(id)) => self.row(id).map_or(State::Any, woke_price::maps::strip::state_of), _ => State::Any }
    }
    /// Sends a mod of the map somewhere else. False: this line is none of its mods.
    pub(crate) fn turn_map_row(&mut self, id: RowId, to: impl FnOnce(State) -> State, cx: &mut Context<Self>) -> bool {
        let Some((r, _)) = self.map_row(id).cloned() else { return false };
        let to = to(self.map_state(&r));
        if let Some(pick) = r.pick { self.move_mod(pick, to, cx) }
        true
    }
    /// One of the map's numbers. One it hasn't got starts at what's usual.
    pub(crate) fn turn_map_number(&mut self, id: RowId, cx: &mut Context<Self>) -> bool {
        let Some(label) = self.map_tip().and_then(|_| woke_price::maps::strip::label_of(self.row(id)?)) else { return false };
        self.press_tile(label, cx);
        true
    }
    /// The same for a mod added by hand, by its place. False: not on a map.
    pub(crate) fn turn_map_added(&mut self, at: usize, to: impl FnOnce(State) -> State, cx: &mut Context<Self>) -> bool {
        if self.map_tip().is_none() { return false }
        let now = self.added_state(at);
        self.move_mod(Pick::Added(at), to(now), cx);
        true
    }
    pub(crate) fn added_state(&self, at: usize) -> State {
        let f = &self.preset().filters;
        match f.added_mods.get(at) { Some(m) if m.disabled => State::Any, Some(m) if self.stands_out(m, &woke_price::add::groups_of(f)) => State::Not, Some(_) => State::Has, None => State::Any }
    }
    /// How you rated a mod that was added, and what that is saved under.
    pub(crate) fn added_rating(&self, at: usize) -> Option<(String, Rating)> {
        let (list, m) = (self.maps.list.as_ref()?, self.preset().filters.added_mods.get(at)?);
        let known = list.find(&m.trade_id, &m.stat_ref)?;
        Some((known.key.clone(), list.rating(known, &self.kit.maps.set())))
    }

    // ---- a line's chip ----

    /// What you do with a mod is one chip at its left: Want or Not, else how you rated it.
    pub(crate) fn map_chip(&self, id: (&'static str, usize), state: State, rating: Rating, key: Option<String>, alt: bool, w: &Window, cx: &mut Context<Self>, swap: impl Fn(&mut Panel, State, &mut Context<Panel>) + 'static) -> Option<Tag> {
        let sign = rated_as(rating);
        let said = sign.map(|_| format!("\nYou rated it {}", rating_word(rating))).unwrap_or_default();
        if state == State::Any {
            let (art, ink) = sign?;
            let word = rating_word(rating);
            let chip = tag_chip(id, word, ink, Rgba { a: 0.55, ..ink }).tooltip(tip(format!("You rated this {word}. Click to change it"))).child(icon(art, px(9.)))
                .on_click(cx.listener(move |this, e: &gpui::ClickEvent, _, cx| { cx.stop_propagation(); if let Some(key) = key.clone() { this.open_rating(key, rating, e.position(), cx) } }));
            return Some((chip_width(word, w) + 13., chip.into_any_element()))
        }
        let want = state == State::Has;
        let (word, ink, edge, help) = if want { ("Want", GOLD_HI, FRAME_HI, "Only maps with this mod. Click to leave it out instead") } else { ("Not", BAD_FG, BAD_LINE, "Only maps without this mod. Click to want it instead") };
        let help = if self.data.is_poe2() { help.replace("maps", "waystones") } else { help.to_owned() };
        // With Alt its tier stands beside it: a sign takes less room there.
        let (wide, chip) = if alt { (20., tag_chip(id, "", ink, edge).gap(px(0.)).child(icon(if want { '\u{f00c}' } else { '\u{f05e}' }, px(10.)))) } else { (chip_width(word, w), tag_chip(id, word, ink, edge)) };
        let chip = chip.when_some(sign, |d, (art, ink)| d.child(icon(art, px(9.)).text_color(ink))).tooltip(tip(help + &said))
            .on_click(cx.listener(move |this, _, _, cx| { cx.stop_propagation(); swap(this, if want { State::Not } else { State::Has }, cx) }));
        Some((wide + if sign.is_some() { 13. } else { 0. }, chip.into_any_element()))
    }
    /// How wide the chips of a map's mod get as it is clicked through, with what else stands there.
    pub(crate) fn map_room(&self, id: RowId, alt: bool, l: &woke_price::look::tooltip::TipLine, w: &Window) -> f32 {
        let (Some((r, true)), Some(f)) = (self.map_row(id), self.row(id)) else { return 0. };
        let sign = if rated_as(r.rating).is_some() { 13. } else { 0. };
        let rated = if sign > 0. { chip_width(rating_word(r.rating), w) + 13. } else { 0. };
        let own = if alt { 20. } else { chip_width("Want", w).max(chip_width("Not", w)) } + sign;
        let any = r.any_of.as_ref().map_or(0., |a| chip_width(&format!("any {}", a.label), w) + 5.);
        let tier = woke_price::look::kind::tier(f);
        let tier = if alt && l.adds.is_none() && !tier.is_empty() { super::tooltip_line::num_width("P1", 11., w) + if woke_price::look::kind::is_top_tier(&tier) { 8. } else { 0. } + 5. } else { 0. };
        own.max(rated) + any + tier
    }
    pub(crate) fn map_line_tags(&self, id: RowId, alt: bool, w: &Window, cx: &mut Context<Self>) -> Vec<Tag> {
        let Some((r, true)) = self.map_row(id) else { return vec![] };
        let mut out: Vec<Tag> = self.map_chip(("tip-map", id.0 as usize), self.map_state(r), r.rating, r.key.clone(), alt, w, cx, move |this, to, cx| { this.turn_map_row(id, |_| to, cx); }).into_iter().collect();
        if let Some(a) = &r.any_of {
            let word = format!("any {}", a.label);
            out.push((chip_width(&word, w), tag_chip(("tip-any-of", id.0 as usize), word, if a.on { GOLD_HI } else { DIM }, if a.on { FRAME_HI } else { FRAME }).tooltip(tip(a.title.clone()))
                .on_click(cx.listener(move |this, _, _, cx| { cx.stop_propagation(); this.toggle_any_of(id, cx) })).into_any_element()));
        }
        out
    }
    /// The whole of a mod, what it gives and its rating.
    pub(crate) fn map_help(&self, id: RowId) -> Option<String> {
        let r = &self.map_row(id)?.0;
        let mut out = r.text.clone();
        if !r.gives.is_empty() { out += &format!("\nGives {}", r.gives) }
        if r.rare_only { out += "\nOnly on rare maps" }
        if r.rating != Rating::Ok { out += &format!("\nYou rated it {}", rating_word(r.rating)) }
        Some(out)
    }
    /// The menu of ratings, from a right click. False: nothing to rate there.
    pub(crate) fn rate_line(&mut self, id: super::tooltip::LineId, at: Point<Pixels>, cx: &mut Context<Self>) -> bool {
        use super::tooltip::LineId;
        if self.tablet_tip().is_some() { if let LineId::Added(i) = id { self.rate_tablet_line(i, at, cx) } return true }
        if !self.keeps() || self.map_tip().is_none() { return false }
        let of = match id {
            LineId::Row(id) => self.map_row(id).and_then(|r| Some((r.0.key.clone()?, r.0.rating))),
            LineId::Added(i) => self.added_rating(i),
            _ => None,
        };
        let Some((key, now)) = of else { return false };
        self.open_rating(key, now, at, cx);
        true
    }
    pub(crate) fn open_rating(&mut self, key: String, now: Rating, at: Point<Pixels>, cx: &mut Context<Self>) {
        if !self.keeps() { return }
        self.maps.menu = Some(MapMenu::Rate { at, of: self.rated(&key), now });
        cx.notify();
    }

    // ---- the plate ----

    /// "Waystone (Tier = 15)": the word turns the tier on and off, the sign goes from only this one to this or higher.
    pub(crate) fn tier_words(&mut self, name: &str, window: &mut Window, cx: &mut Context<Self>) -> Option<Vec<AnyElement>> {
        self.map_tip()?;
        let f = self.num(Num::MapTier)?;
        let on = !f.disabled;
        let bare = name.split(" (Tier").next().unwrap_or(name).to_owned();
        let top = self.ceiling(Num::MapTier);
        let what = if self.data.is_poe2() { "waystones" } else { "maps" };
        let mut out = vec![div().pl(px(4.)).child(format!("{bare} (")).into_any_element()];
        out.push(word("tier", on).px(px(2.)).child(if on { "Tier".to_owned() } else { format!("Tier {}", f.value) }).tooltip(tip(if on { format!("Click for {what} of any tier") } else { format!("Any tier. Click for {what} of this one") }))
            .on_click(cx.listener(|this, _, _, cx| this.switch_num(Num::MapTier, cx))).into_any_element());
        if on {
            let id = NumberBox::Head(Num::MapTier, false);
            let up = f.max.is_some();
            let field = self.number_box(id, "", window, cx);
            field.update(cx, |f, _| { f.set_colour(GOLD_HI); f.set_align(gpui::TextAlign::Center) });
            out.push(div().marked("tier-sign").ml(px(3.)).w(px(16.)).h(px(17.)).flex().items_center().justify_center().rounded(px(2.)).num(px(13.)).semibold().text_color(FRAME_HI).cursor_pointer().hover(|s| s.bg(CHIP_ON).text_color(GOLD_HI))
                .children(places::word(|| if up { "tier or higher" } else { "tier only" })).child(if up { "\u{2265}" } else { "=" })
                .tooltip(tip(if up { "This tier or higher. Click for only this one" } else { "Only this tier. Click for this one or higher" }))
                .on_click(cx.listener(move |this, _, _, cx| { this.edit_num(Num::MapTier, |f| f.max = if up { None } else { Some(top.max(f.value)) }); this.changed(cx) })).into_any_element());
            out.push(div().marked("tier-box").w(px(24.)).h(px(18.)).flex().items_center().rounded(px(2.)).border_1().border_color(gpui::transparent_black()).num(px(13.)).semibold().hover(|s| s.bg(WELL).border_color(FRAME)).cursor(woke_ui::cursors::NUMBER)
                .child(field).on_scroll(cx.listener(move |this, e, _, cx| this.wheel(id, e, cx))).into_any_element());
        }
        out.push(div().child(")").into_any_element());
        Some(out)
    }

    // ---- the Corrupted line ----

    /// Safe, Risky or Dangerous, by your ratings: at the left end.
    pub(crate) fn verdict_word(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        self.map_tip()?;
        let (verdict, badge, words, _) = self.map_verdict()?;
        let ink = verdict_colour(verdict).map_or(DIM, |_| match badge { _ if verdict == Some(woke_price::maps::check::Verdict::Skip) => BAD, _ if verdict == Some(woke_price::maps::check::Verdict::Careful) => CARE, _ => GOOD });
        Some(div().marked("tip-verdict").px(px(3.)).rounded(px(2.)).cursor_pointer().hover(|s| s.bg(CHIP_ON)).label(px(14.)).text_color(ink).children(places::word(|| badge)).child(badge)
            .tooltip(tip(if words.is_empty() { "What this one's mods come to, by your ratings. Click for all of them".to_owned() } else { format!("{words}\nClick for all your ratings") }))
            .on_click(cx.listener(|_, _, _, cx| cx.emit(super::PanelEvent::MapMods))).into_any_element())
    }
    /// "8 mods", which only corrupting gives. No Tier 16 waystone has more than six: seen there only to take it off.
    pub(crate) fn many_word(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let on = self.map_tip()?.many?;
        let never = board::never_many(&self.preset().filters, self.data.is_poe2());
        if never && !on { return None }
        let what = if self.data.is_poe2() { "waystones" } else { "maps" };
        let help = if never { "Only waystones with 8 mods or more. A Tier 16 has six at most, so this finds nothing there.".to_owned() }
            else if on { format!("Only {what} with 8 mods or more. Click to find any number.") } else { format!("Click for {what} with 8 mods or more. Only corrupting gives that many, so Not Corrupted goes off.") };
        Some(div().marked("many-mods").ml(px(8.)).h(px(20.)).px(px(5.)).flex().items_center().gap(px(4.)).label(px(13.)).whitespace_nowrap().rounded(px(2.)).border_1().cursor_pointer()
            .map(|d| if on { d.bg(CHIP_ON).border_color(ACCENT).text_color(GOLD_HI) } else { d.bg(WELL).border_color(FRAME).text_color(DIM).hover(|s| s.text_color(GOLD_HI).border_color(FRAME_LIT)) })
            .child(self.orb("Vaal Orb", 16.)).child("8 mods").tooltip(tip(help)).on_click(cx.listener(|this, _, _, cx| this.toggle_many(cx))).into_any_element())
    }

    // ---- the bar ----

    /// How many of the map's numbers and mods are searched, and of how many.
    pub(crate) fn map_counted(&self) -> Option<(usize, usize)> {
        let f = self.map_tip()?;
        let numbers = f.tiles.iter().filter(|t| t.on).count();
        let has = f.tiles.iter().filter(|t| t.on || t.value.is_some_and(|v| v > 0.)).count();
        Some((numbers + f.must.len() + f.never.len(), has + f.own.len() + f.must.len() + f.never.len()))
    }
    /// The saved searches in place of the rolls: as many as fit, the one in use always, the rest in a menu.
    pub(crate) fn farm_parts(&mut self, room: f32, window: &mut Window, cx: &mut Context<Self>) -> Option<Vec<AnyElement>> {
        let tablet = self.tablet_farms();
        let is_tablet = tablet.is_some();
        let farms = match tablet { Some(t) => t, None => self.map_tip()?.farms.clone() };
        let keeps = self.keeps();
        let naming = self.maps.naming.as_ref().map(|n| (n.field.clone(), n.of.clone()));
        let new = naming.as_ref().is_some_and(|n| n.1.is_none());
        let wide = |b: &Farm| if naming.as_ref().is_some_and(|n| n.1.as_ref() == Some(&b.id)) { NAMING + 13. } else { text_width(&b.name, px(13.), window).min(150.).ceil() + 17. };
        let save = if !keeps { 0. } else if new { NAMING + 13. } else { text_width("+ Save", px(13.), window).ceil() + 17. };
        let shown = fitting(&farms.iter().map(|b| (wide(b), b.on || naming.as_ref().is_some_and(|n| n.1.as_ref() == Some(&b.id)))).collect::<Vec<_>>(), room - save, 44.);
        let mut out: Vec<AnyElement> = vec![];
        for (i, b) in farms.iter().enumerate().filter(|(i, _)| shown.contains(i)) {
            let part = super::tooltip_bar::part(("tip-farm", i), b.on);
            out.push(match naming.as_ref().filter(|n| n.1.as_ref() == Some(&b.id)) {
                Some(n) => part.child(self.farm_name(n.0.clone(), window, cx)).into_any_element(),
                None => self.farm_does_on(part, b, cx).child(div().max_w(px(150.)).truncate().child(b.name.clone())).into_any_element(),
            });
        }
        let rest = farms.len() - shown.len();
        if rest > 0 {
            let part = super::tooltip_bar::part("tip-farms", false).gap(px(4.)).child(format!("+{rest}")).child(icon('\u{f078}', px(8.))).tooltip(tip("Your other saved searches"));
            out.push(self.opens(Pop::Farms, part, cx));
        }
        if keeps {
            let part = super::tooltip_bar::part("tip-save", false);
            out.push(match naming.filter(|_| new) {
                Some(n) => part.child(self.farm_name(n.0, window, cx)).into_any_element(),
                None => part.text_color(GOLD).child("+ Save").tooltip(tip("Save this search: its numbers, what you want and what you don't")).on_click(cx.listener(move |this, _, w, cx| if is_tablet { this.name_tablet(None, w, cx) } else { this.start_naming(None, w, cx) })).into_any_element(),
            });
        }
        self.tooltip.farms = farms.into_iter().enumerate().filter(|(i, _)| !shown.contains(i)).map(|(_, b)| b).collect();
        Some(out)
    }
    fn farm_name(&self, field: gpui::Entity<woke_ui::text_input::Field>, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let lit = field.read(cx).is_focused(window);
        div().marked("farm-name").on_click(|_, _, cx| cx.stop_propagation()).w(px(NAMING)).h(px(18.)).px(px(3.)).flex().items_center().num(px(12.)).border_1().border_color(if lit { ACCENT } else { FRAME }).rounded(px(2.)).bg(WELL).text_color(FG).child(field).into_any_element()
    }
    /// A click searches it, a right click has what can be done with it.
    pub(crate) fn farm_does_on(&self, d: gpui::Stateful<gpui::Div>, b: &Farm, cx: &mut Context<Self>) -> gpui::Stateful<gpui::Div> {
        let (id, on, of, poe2, tablet) = (b.id.clone(), b.on, b.clone(), self.data.is_poe2(), self.tablet_tip().is_some());
        d.tooltip(tip(b.title.clone()))
            .on_click(cx.listener(move |this, _, w, cx| { this.shut_pop(w, cx); if tablet { return this.load_tablet(&id, cx) } this.pick_farm(if on && poe2 { board::NONE } else { &id }, cx) }))
            .when(self.keeps(), |d| d.on_mouse_down(MouseButton::Right, cx.listener(move |this, e: &MouseDownEvent, w, cx| {
                cx.stop_propagation();
                this.shut_pop(w, cx);
                this.maps.menu = Some(if tablet { MapMenu::Tablet { at: e.position, id: of.id.clone() } } else { MapMenu::Farm { at: e.position, of: of.clone() } });
                cx.notify();
            })))
    }
    pub(crate) fn farms_pop(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let farms = self.tooltip.farms.clone();
        div().marked("farms-menu").p(px(4.)).max_h(px(320.)).overflow_y_scroll().flex().flex_col().children(farms.iter().enumerate().map(|(i, b)| {
            self.farm_does_on(div().marked(("tip-more-farm", i)).px(px(8.)).py(px(4.)).label(px(14.)).line_height(px(18.)).cursor_pointer().text_color(FG).hover(|h| h.bg(ACCENT_SOFT)), b, cx).child(div().truncate().child(b.name.clone()))
        })).into_any_element()
    }

    /// Under the bar: the map's kind, how much it gives, and what was just deleted.
    pub(crate) fn map_extras(&mut self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        if self.map_tip().is_none() { return vec![] }
        let juice = self.map_verdict().and_then(|v| v.3).map(|j| div().marked("juice").flex().items_center().gap(px(4.)).px(px(4.)).tooltip(tip("Juice: how much this map gives, by your weights in Map mods")).child(div().text_size(XS).text_color(DIM).child("Juice")).child(div().num(MD).semibold().text_color(ACCENT).child(woke_price::maps::num(j))).into_any_element());
        self.kind_chip(cx).into_iter().chain(juice).chain(self.undo_line(cx)).collect()
    }
    /// "Item Rarity: " and "+56%": one of the map's numbers it has no line for.
    pub(crate) fn number_words(text: &str, not: bool) -> Vec<Span> {
        let (label, value) = text.split_once(": ").unwrap_or((text, ""));
        vec![span(format!("{label}: "), LINE_FACE, if not { BAD_FG } else { c(0x8f8778) }), span(value.to_owned(), LINE_FACE, c(0xffffff))]
    }
}

/// Which of these fit in the room, each with its width and whether it must stay. `more`: what the menu of the rest takes.
fn fitting(all: &[(f32, bool)], room: f32, more: f32) -> Vec<usize> {
    let sum = |of: &[usize]| of.iter().map(|i| all[*i].0).sum::<f32>();
    let mut shown: Vec<usize> = (0..all.len()).collect();
    while sum(&shown) + if shown.len() < all.len() { more } else { 0. } > room {
        let Some(at) = shown.iter().rposition(|i| !all[*i].1) else { break };
        shown.remove(at);
    }
    shown
}

#[cfg(test)]
#[test]
fn the_search_in_use_stays_on_the_bar() {
    let all = [(60., false), (60., false), (60., true), (60., false)];
    assert_eq!(fitting(&all, 240., 40.), [0, 1, 2, 3]);
    assert_eq!(fitting(&all, 230., 40.), [0, 1, 2]);
    assert_eq!(fitting(&all, 170., 40.), [0, 2]);
    assert_eq!(fitting(&all, 20., 40.), [2]);
    assert_eq!(fitting(&[], 100., 40.), [0usize; 0]);
}
