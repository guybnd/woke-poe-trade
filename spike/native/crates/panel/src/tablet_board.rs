//! The search box of a PoE 2 tablet: its type, your saved searches, its mods,
//! how many of them a tablet needs, and the list to add more from. Nothing here searches.
use super::map_board::{Seen as _, heading, holds_wheel, rating_word, three_names};
use super::maps::*;
use super::numbers::{AddBox, Num, NumberBox};
use super::{Panel, PanelEvent};
use gpui::{AnyElement, Context, Entity, ListAlignment, ListState, MouseButton, MouseDownEvent, ScrollDelta, ScrollEvent, Subscription, Window, div, list, prelude::*, px};
use std::rc::Rc;
use woke_price::maps::settings::{MapMods, Rating, TabletSearch};
use woke_price::maps::tablet::{self, At, Facts, Item, Line, Strip, Want};
use woke_price::maps::{count, num};
use woke_ui::beside::Beside as _;
use woke_ui::look;
use woke_ui::places::Placed as _;
use woke_ui::text_input::{Field, FieldEvent};
use woke_ui::theme::*;
use woke_ui::widgets::{chip, tip};

const HELP: &str = "Tunes this price check's search. Nothing is searched until you press **Search**.\n- **Must**: every tablet found has it. **Never**: no tablet found has it.\n- **Any**: it is one of a group, and you pick how many of the group a tablet needs.\n- Press a mod to go round: Must, Any, Never, off. Its three buttons do the same.\n- The cross takes the line away.\n- **High value** mods start in the search on every tablet you check. Point at a mod to make it one. Press the chip to stop.\n- The number under the mods is how many Any mods a tablet needs. Press one or scroll over it.\n- **Save this search** keeps the type, the uses and every line. Lines that are off stay too.";
const NEAR: f32 = 26.;
const LIST: f32 = 230.;

/// The box's list of mods while it is open, and what is typed over it.
pub(crate) struct Finder { pub field: Entity<Field>, _events: Subscription, pub items: Rc<Vec<Item>>, by: Option<(String, Option<usize>, Vec<String>)>, state: ListState }
#[cfg(test)]
impl Finder { pub fn scrolled(&self) -> gpui::Pixels { -self.state.scroll_px_offset_for_scrollbar().y } }

fn icon_of(kind: Option<usize>) -> Option<&'static str> { kind.map(|k| tablet::TYPES[k].0) }

impl Panel {
    /// One step of the box, on the open preset.
    fn tablet_edit<R>(&mut self, f: impl FnOnce(&mut Strip, &mut At, &mut MapMods) -> R) -> Option<R> {
        let (kit, i) = (self.kit.clone(), self.at());
        let mods = kit.maps.tablets(&self.data)?;
        let mut at = At { data: &self.data, item: &self.item, mods: &mods, preset: &mut self.presets.presets[i] };
        let strip = &mut self.maps.tablet;
        Some(kit.maps.change(|set| f(strip, &mut at, set)))
    }
    /// `moves`: its lines may stand elsewhere after it, so their number boxes are made anew.
    pub(crate) fn tablet_step(&mut self, moves: bool, cx: &mut Context<Self>, f: impl FnOnce(&mut Strip, &mut At, &mut MapMods)) {
        self.tablet_edit(f);
        if moves { self.boxes.retain(|b, _| !matches!(b, NumberBox::Add(_))) }
        self.changed(cx);
    }
    pub(crate) fn pick_type(&mut self, kind: Option<usize>, cx: &mut Context<Self>) {
        self.maps.kinds_open = false;
        let out = self.tablet_edit(|s, at, _| s.set_kind(at, kind)).unwrap_or(0);
        self.tablet_step(true, cx, |_, _, _| {});
        if out > 0 { self.say(format!("Took out {} this type can't have", count(out, "mod", "mods")), cx) }
        self.beside_type(cx);
    }
    /// The uniques beside the window are those of the type searched.
    fn beside_type(&mut self, cx: &mut Context<Self>) {
        let Some(f) = &self.maps.tablet_facts else { return };
        let all = match f.kind { Some(k) => vec![tablet::TYPES[k].0], None => tablet::TYPES.iter().map(|t| t.0).collect() };
        cx.emit(PanelEvent::Uniques(all));
    }

    // ---- the header's chips ----

    /// The type searched, in the place of the name.
    pub(crate) fn tablet_kind(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let f = self.maps.tablet_facts.as_ref()?;
        let name = |k: Option<usize>| k.map_or("Any type", |k| tablet::TYPES[k].0);
        let kind = f.kind;
        let menu = || div().placed("tablet-types").border_1().border_color(LINE_STRONG).rounded(px(2.)).bg(RAISED).py(px(2.))
            .shuts_beside(cx, |this, _| { let open = this.maps.kinds_open; this.maps.shut_lists(); open })
            .children(std::iter::once(None).chain((0..tablet::TYPES.len()).map(Some)).enumerate().map(|(i, k)| {
                let word = k.map_or("Any type", tablet::short);
                div().seen(("tablet-type", i)).flex().items_center().gap(px(6.)).h(look::tall(24.)).px(px(8.)).text_size(MD).cursor_pointer().hover(|s| s.bg(CHIP_GROUND)).when(k == kind, |d| d.bg(ACCENT_SOFT).text_color(ACCENT))
                    .child(match icon_of(k) { Some(n) => self.orb(n, 18.), None => div().flex_none().w(px(18.)).into_any_element() }).child(word)
                    .on_click(cx.listener(move |this, _, _, cx| this.pick_type(k, cx)))
            }));
        Some(div().relative().child(chip("tablet-kind", kind.is_some()).debug_selector(|| "tablet-kind".into()).tooltip(tip("The type of tablet searched. Press to pick another.")).gap(px(5.))
                .children(icon_of(kind).map(|n| self.orb(n, 18.))).child(name(kind)).child(icon('\u{f0d7}', px(10.)).text_color(DIM))
                .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| { this.maps.kinds_open = !this.maps.just_shut(); cx.notify() })))
            .when(self.maps.kinds_open, |d| d.child(gpui::deferred(div().absolute().top_full().left_0().mt(px(3.)).w(px(170.)).occlude().body(SM).text_color(FG).child(super::frame::felt(&self.frame.reach())).child(menu())).with_priority(5)))
            .into_any_element())
    }
    pub(crate) fn tablet_chips(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let mut out = vec![];
        if let Some((least, on)) = self.maps.tablet_facts.as_ref().and_then(|f| f.uses) {
            out.push(chip("tablet-uses", on).debug_selector(|| "tablet-uses".into()).relative().children(super::flash::mark("uses-box")).tooltip(tip("Only tablets with this many uses left or more. Scroll to change it.")).child(format!("{}+ uses left", num(least)))
                .on_scroll(cx.listener(|this, e: &ScrollEvent, _, cx| this.wheel(NumberBox::Head(Num::Uses, false), e, cx)))
                .on_click(cx.listener(|this, _, _, cx| this.switch_num(Num::Uses, cx))).into_any_element());
        }
        out
    }

    // ---- the box ----

    pub(crate) fn tablet_board(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let f = self.maps.tablet_facts.clone()?;
        let mut zone = zone().seen("tablet-board").gap(px(7.)).p(px(8.)).child(self.tablet_saved(&f, window, cx));
        for (words, id, lines) in [("On this tablet", "tablet-own", &f.own), ("Added", "tablet-added", &f.added)] {
            if lines.is_empty() { continue }
            let rows: Vec<AnyElement> = lines.iter().map(|l| self.tablet_line(l, window, cx)).collect();
            zone = zone.child(div().seen(id).flex().flex_col().gap(px(3.)).child(div().flex().items_end().justify_between().pr(px(24.)).child(heading(words, GOLD)).child(three_names())).children(rows));
        }
        zone = zone.child(self.tablet_need(&f, cx)).children(tablet::too_many(&f).map(|t| div().seen("tablet-too-many").text_size(SM).text_color(DIM).child(t)));
        let zone = zone.child(self.tablet_list(&f, window, cx));
        // As a map's: a press in the box, or in a menu that hangs out of it, keeps the list open.
        Some(if self.maps.finder.is_some() { zone.shuts_beside(cx, |this, _| this.maps.menu.is_none() && this.maps.finder.take().is_some()).into_any_element() } else { zone.into_any_element() })
    }

    fn tablet_saved(&mut self, f: &Facts, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let keeps = self.keeps();
        let naming = self.maps.naming.as_ref().map(|n| (n.field.clone(), n.of.clone()));
        let part = |id: gpui::ElementId| div().seen(id).max_w_full().h(look::tall(24.)).px(px(7.)).flex().items_center().gap(px(4.)).label(px(12.)).line_height(px(16.)).border_1().border_color(LINE_STRONG).rounded(px(2.)).text_color(DIM).bg(RAISED);
        let field = |n: Entity<Field>| {
            let lit = n.read(cx).is_focused(window);
            div().seen("tablet-name").on_click(|_, _, cx| cx.stop_propagation()).flex_none().w(px(110.)).h(look::tall(18.)).px(px(3.)).num(XS).border_1().border_color(if lit { ACCENT } else { LINE_STRONG }).rounded(px(2.)).bg(ZONE).text_color(FG).child(n).into_any_element()
        };
        let mut row = div().flex().flex_wrap().items_center().gap(px(4.));
        for (i, s) in f.saved.iter().enumerate() {
            let (id, of, on) = (s.id.clone(), s.id.clone(), s.on);
            let renamed = naming.as_ref().filter(|(_, of)| of.as_ref() == Some(&s.id)).map(|(n, _)| field(n.clone()));
            row = row.child(part(("tablet-search", i).into()).cursor_pointer().map(|d| if on { d.border_color(ACCENT).bg(ACCENT_SOFT).text_color(FG) } else { d.hover(|s| s.text_color(FG).bg(CHIP_GROUND)) })
                .tooltip(tip("Your saved search. Right-click to replace, rename or delete it."))
                .children(icon_of(s.kind).map(|n| self.orb(n, 18.))).child(renamed.unwrap_or_else(|| div().min_w_0().truncate().child(s.name.clone()).into_any_element()))
                .on_click(cx.listener(move |this, _, _, cx| this.load_tablet(&id, cx)))
                .when(keeps, |d| d.on_mouse_down(MouseButton::Right, cx.listener(move |this, e: &MouseDownEvent, _, cx| {
                    cx.stop_propagation();
                    this.maps.menu = Some(MapMenu::Tablet { at: e.position, id: of.clone() });
                    cx.notify();
                }))));
        }
        if keeps {
            let new = naming.filter(|(_, of)| of.is_none()).map(|(n, _)| field(n));
            let save = part("save-tablet".into()).border_dashed().children(icon_of(f.kind).map(|n| self.orb(n, 18.)).filter(|_| new.is_some()));
            row = row.child(match new {
                Some(n) => save.child(n),
                None => save.cursor_pointer().hover(|s| s.text_color(FG).bg(CHIP_GROUND)).tooltip(tip("Save the type, the uses and every mod, also those that are off")).child(icon('\u{2b}', px(10.)).text_color(GOLD)).child("Save this search")
                    .on_click(cx.listener(|this, _, w, cx| this.name_tablet(None, w, cx))),
            });
        }
        div().flex().items_start().gap(px(6.)).child(row.flex_1().min_w_0()).child(help("tablet-help", HELP)).into_any_element()
    }
    pub(crate) fn load_tablet(&mut self, id: &str, cx: &mut Context<Self>) {
        self.tablet_step(true, cx, |s, at, set| if let Some(t) = set.poe2.tablet_searches.iter().find(|t| t.id == id).cloned() { s.load(at, &t) });
        self.beside_type(cx);
    }
    /// `of`: the saved one to rename; none for a new one.
    pub(crate) fn name_tablet(&mut self, of: Option<String>, window: &mut Window, cx: &mut Context<Self>) {
        self.maps.menu = None;
        let name = self.tablet_edit(|s, at, set| of.as_ref().and_then(|id| set.poe2.tablet_searches.iter().find(|t| t.id == *id)).map_or_else(|| s.new_name(at, set), |t| t.name.clone())).unwrap_or_default();
        let field = cx.new(|cx| { let mut f = Field::new("", window, cx); f.set(name, cx); f });
        let events = cx.subscribe(&field, |this: &mut Panel, _, e: &FieldEvent, cx| if matches!(e, FieldEvent::Submit | FieldEvent::Blur) { this.keep_tablet(cx) });
        window.focus(&gpui::Focusable::focus_handle(&field, cx), cx);
        field.update(cx, |f, cx| f.select_all_text(cx));
        self.maps.naming = Some(Naming { field, _events: events, of });
        cx.notify();
    }
    fn keep_tablet(&mut self, cx: &mut Context<Self>) {
        let Some(Naming { field, of, .. }) = self.maps.naming.take() else { return };
        let name: String = field.read(cx).text().trim().chars().take(24).collect();
        match of {
            Some(id) => { if !name.is_empty() { self.kit.maps.change(|set| if let Some(t) = set.poe2.tablet_searches.iter_mut().find(|t| t.id == id) { t.name = name }) } self.changed(cx) }
            None => self.save_tablet(&name, cx),
        }
    }
    pub(crate) fn save_tablet(&mut self, name: &str, cx: &mut Context<Self>) {
        let id = format!("s{}", woke_base::time::now_ms() as u64);
        self.tablet_step(false, cx, |s, at, set| {
            let name = if name.is_empty() { s.new_name(at, set) } else { name.to_owned() };
            let all = &set.poe2.tablet_searches;
            // One of the same name is replaced, in its place.
            let there = all.iter().position(|t| t.name == name);
            let Some(t) = s.as_saved(at, there.map_or(id, |i| all[i].id.clone()), name) else { return };
            match there { Some(i) => set.poe2.tablet_searches[i] = t, None => set.poe2.tablet_searches.push(t) }
        });
    }
    pub(crate) fn tablet_does(&mut self, does: usize, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.maps.menu = None;
        match does {
            0 => self.tablet_step(false, cx, |s, at, set| if let Some(i) = set.poe2.tablet_searches.iter().position(|t| t.id == id) && let Some(t) = s.as_saved(at, id.to_owned(), set.poe2.tablet_searches[i].name.clone()) { set.poe2.tablet_searches[i] = t }),
            1 => self.name_tablet(Some(id.to_owned()), window, cx),
            _ => {
                let gone: Option<(usize, TabletSearch)> = self.kit.maps.change(|set| { let i = set.poe2.tablet_searches.iter().position(|t| t.id == id)?; Some((i, set.poe2.tablet_searches.remove(i))) });
                self.changed(cx);
                let Some((i, t)) = gone else { return };
                let me = cx.entity().downgrade();
                self.say_with(format!("{} deleted", t.name), Some(Rc::new(move |cx| {
                    let t = t.clone();
                    let _ = me.update(cx, |this, cx| {
                        this.kit.maps.change(|set| if !set.poe2.tablet_searches.iter().any(|o| o.id == t.id) { let i = i.min(set.poe2.tablet_searches.len()); set.poe2.tablet_searches.insert(i, t) });
                        this.changed(cx);
                    });
                })), cx);
            }
        }
    }

    // ---- its mods ----

    pub(crate) fn tablet_rating(&self, listed: Option<usize>) -> (Option<String>, Rating) {
        let Some(m) = self.kit.maps.tablets(&self.data).and_then(|all| listed.map(|i| all.mods[i].clone())) else { return (None, Rating::Ok) };
        let now = self.kit.maps.set().poe2.tablet.ratings.get(&m.key).unwrap_or_default();
        (Some(m.key), now)
    }
    /// "High value": it starts in the search. Unlit it shows under the mouse only.
    fn high_chip(&self, id: usize, key: String, now: Rating, cx: &mut Context<Self>) -> AnyElement {
        let on = now == Rating::Good;
        div().seen(("high-value", id)).flex_none().px(px(5.)).border_1().rounded(px(2.)).text_size(XS).line_height(px(14.)).whitespace_nowrap().cursor_pointer()
            .map(|d| if on { d.border_color(GOLD_FADE).text_color(GOLD_HI) } else { d.absolute().top_0().right_0().bg(RAISED).border_color(LINE_STRONG).text_color(DIM).opacity(0.).group_hover("tablet-mod", |s| s.opacity(1.)).hover(|s| s.text_color(FG)) })
            .tooltip(tip(if on { "Starts in the search on every tablet you check. Press to stop that." } else { "Press to have it start in the search on every tablet you check." })).child("High value")
            .on_click(cx.listener(move |this, _, _, cx| { cx.stop_propagation(); this.rate(&Rated::Poe2(tablet::TAB, key.clone()), if on { Rating::Ok } else { Rating::Good }, cx) }))
            .into_any_element()
    }
    /// What a line of the box and one of the list share.
    #[allow(clippy::too_many_arguments)]
    fn tablet_row(&self, id: (&'static str, usize), text: String, prefix: Option<bool>, now: Want, waits: bool, listed: Option<usize>, cx: &mut Context<Self>) -> gpui::Stateful<gpui::Div> {
        let (key, rating) = self.tablet_rating(listed);
        let keeps = self.keeps();
        let tint = match now { Want::Must => Some(UP), Want::Some => Some(ACCENT), Want::Never => Some(DOWN), Want::Off => None };
        let edge = match rating { Rating::Deadly => DOWN, Rating::Warn => WARN, _ => LINE_STRONG };
        let head = match prefix { Some(true) => "Prefix", Some(false) => "Suffix", None => "Tablet mod" };
        let mut notes = vec!["Press to go round: Must, Any, Never, off".to_owned()];
        if keeps && key.is_some() { notes.push(if rating == Rating::Ok { "Right-click to rate it".into() } else { format!("Rated {}. Right-click to change it.", rating_word(rating)) }) }
        let rated = key.clone().filter(|_| keeps);
        div().seen(id).group("tablet-mod").flex().items_center().gap(px(6.)).pl(px(7.)).pr(px(4.)).py(px(2.)).min_h(px(23.)).text_size(MD).line_height(px(17.)).border_l(px(3.)).border_color(tint.unwrap_or(edge)).cursor(woke_ui::cursors::ROW)
            .map(|d| match tint { Some(t) => d.bg(faint(t, 0.13)), None => d.hover(|s| s.bg(CHIP_GROUND)) })
            .child(div().flex_none().w(px(9.)).num(XS).text_color(DIM).child(match prefix { Some(true) => "P", Some(false) => "S", None => "" }))
            .child(div().relative().flex_1().min_w_0().flex().flex_wrap().items_center().gap_x(px(6.))
                .child(div().min_w_0().text_color(if waits { DIM } else { FG }).when(now == Want::Never, |d| d.line_through()).id(("tablet-text", id.1 + if id.0 == "tablet-listed" { 1000 } else { 0 })).tooltip(mod_tip(head, &text, notes)).child(text.replace('\n', ", ")))
                .children(rated.clone().map(|k| self.high_chip(id.1 + if id.0 == "tablet-listed" { 1000 } else { 0 }, k, rating, cx))))
            .when_some(rated, |d, key| d.on_mouse_down(MouseButton::Right, cx.listener(move |this, e: &MouseDownEvent, _, cx| {
                cx.stop_propagation();
                this.maps.menu = Some(MapMenu::Rate { at: e.position, of: Rated::Poe2(tablet::TAB, key.clone()), now: rating });
                cx.notify();
            })))
    }
    fn tablet_line(&mut self, l: &Line, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let i = l.at;
        let least = (l.number && l.state != Want::Never).then(|| self.box_of(NumberBox::Add(AddBox::Min(i)), "any", if l.state == Want::Off { DIM } else { ACCENT }, window, cx));
        self.tablet_row(("tablet-mod", i), l.text.clone(), l.prefix, l.state, l.state == Want::Off, l.listed, cx)
            .on_click(cx.listener(move |this, _, _, cx| this.press_tablet(i, cx)))
            .children(least.map(|b| div().seen(("tablet-min", i)).flex().flex_none().items_center().gap(px(2.)).num(SM).text_color(DIM).tooltip(tip("At least this much. Drag it, type or scroll.")).child("\u{2265}")
                .child(b.w(look::tall(36.)).h(look::tall(18.)).border_1().border_color(LINE_STRONG).rounded(px(2.)).bg(ZONE)).on_click(|_, _, cx| cx.stop_propagation())))
            .child(self.three_buttons(("tablet-set", i), l.state, cx, move |this, to, cx| this.tablet_step(false, cx, |s, at, _| s.set(at, i, to))))
            .child(div().seen(("tablet-drop", i)).flex().flex_none().items_center().justify_center().w(px(18.)).h(px(19.)).text_color(DIM).cursor_pointer().hover(|s| s.text_color(FG)).tooltip(tip("Take this line away")).child(icon('\u{f00d}', px(11.)))
                .on_click(cx.listener(move |this, _, _, cx| { cx.stop_propagation(); this.drop_tablet(i, cx) })))
            .into_any_element()
    }
    fn three_buttons(&self, id: (&'static str, usize), now: Want, cx: &mut Context<Self>, set: impl Fn(&mut Panel, Want, &mut Context<Panel>) + Clone + 'static) -> AnyElement {
        div().flex().flex_none().gap(px(4.)).children([
            (Want::Must, '\u{f00c}', UP, "Must: every tablet found has this mod"),
            (Want::Some, '\u{f03a}', ACCENT, "Any: one of a group. You pick how many of the group a tablet needs."),
            (Want::Never, '\u{f05e}', DOWN, "Never: no tablet found has this mod"),
        ].into_iter().enumerate().map(|(n, (to, sign, ink, title))| {
            let (on, set) = (now == to, set.clone());
            div().seen((id.0, id.1 * 3 + n)).flex().flex_none().items_center().justify_center().w(px(24.)).h(px(19.)).border_1().rounded(px(2.)).cursor_pointer()
                .map(|d| if on { d.border_color(ink).bg(faint(ink, 0.45)).text_color(FG) } else { d.border_color(LINE_STRONG).bg(RAISED).text_color(ink).hover(move |s| s.border_color(ink).bg(faint(ink, 0.16))) })
                .tooltip(tip(if on { "Click to switch it off" } else { title })).child(icon(sign, px(11.)))
                .on_click(cx.listener(move |this, _, _, cx| { cx.stop_propagation(); set(this, if on { Want::Off } else { to }, cx) }))
        })).into_any_element()
    }
    fn tablet_need(&self, f: &Facts, cx: &mut Context<Self>) -> AnyElement {
        let words = |s: String| div().seen("tablet-need").min_h(look::tall(22.)).flex().items_center().text_size(MD).text_color(DIM).child(s).into_any_element();
        match (f.some, f.must) {
            (0, 0) => return words("No mods picked yet.".into()),
            (0, 1) => return words("Shows tablets with your 1 Must mod.".into()),
            (0, n) => return words(format!("Shows tablets with all {n} Must mods.")),
            _ => {}
        }
        let first = match f.must { 0 => "Tablet needs".to_owned(), n => format!("{} and at least", count(n, "Must mod", "Must mods")) };
        div().seen("tablet-need").flex().items_center().gap(px(6.)).text_size(MD).child(first)
            .child(segment().placed("tablet-count").children((1..=f.room.max(1)).map(|n| div().seen(("tablet-count", n)).px(px(8.)).py(px(1.)).num(SM).cursor_pointer().when(n > 1, |d| d.border_l_1().border_color(LINE))
                .map(|d| if n == f.need { d.bg(ACCENT_SOFT).text_color(FG) } else { d.text_color(DIM).hover(|s| s.text_color(FG)) }).child(n.to_string())
                .on_click(cx.listener(move |this, _, _, cx| this.tablet_step(false, cx, |s, at, _| s.set_need(at, n))))))
                .on_scroll(cx.listener(|this, e: &ScrollEvent, _, cx| {
                    cx.stop_propagation();
                    let y: f32 = match e.delta { ScrollDelta::Lines(l) => l.y, ScrollDelta::Pixels(p) => p.y.into() };
                    if y != 0. { this.tablet_step(false, cx, |s, at, _| s.step_need(at, y > 0.)) }
                })))
            .child(format!("of {}", count(f.some, "Any mod", "Any mods"))).into_any_element()
    }

    // ---- the list ----

    fn tablet_list(&mut self, f: &Facts, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let line = || div().seen("tablet-find").relative().children(super::flash::mark("add-mod")).flex().items_center().gap(px(6.)).h(look::tall(26.)).px(px(8.)).border_1().rounded(px(2.)).num(MD);
        if self.maps.finder.is_none() {
            return line().border_dashed().border_color(LINE_STRONG).text_color(DIM).italic().cursor_pointer().hover(|s| s.text_color(FG).border_color(ACCENT)).child("+ Add a mod\u{2026}")
                .on_click(cx.listener(|this, _, w, cx| this.open_finder(w, cx))).into_any_element();
        }
        let Some(all) = self.kit.maps.tablets(&self.data) else { return div().into_any_element() };
        let set = self.kit.maps.set();
        let Some(p) = &mut self.maps.finder else { return div().into_any_element() };
        let good = set.poe2.tablet.ratings.iter().filter(|r| r.1 == Rating::Good).map(|r| r.0.to_owned()).collect();
        let by = (p.field.read(cx).text().to_owned(), f.kind, good);
        if p.by.as_ref() != Some(&by) {
            p.items = Rc::new(all.list(&by.0, by.1, &set));
            // A rating moves one line: the list stays where it is.
            if p.by.as_ref().is_some_and(|was| (&was.0, was.1) == (&by.0, by.1)) { p.state.splice(0..p.state.item_count(), p.items.len()) } else { p.state.reset_with_uniform_height(p.items.len(), px(NEAR)) }
            p.by = Some(by);
        }
        drop(set);
        let (field, items, state) = (p.field.clone(), p.items.clone(), p.state.clone());
        let (n, me) = (items.len(), cx.entity().downgrade());
        let body = if n == 0 { div().px(px(6.)).py(px(4.)).text_size(MD).text_color(DIM).child("No mod like that on this type.").into_any_element() } else {
            holds_wheel(&state.clone(), div()).h(px((n as f32 * NEAR).min(LIST))).flex().flex_col().child(list(state, move |i, _, cx| {
                let Some(it) = items.get(i).cloned() else { return div().into_any_element() };
                me.update(cx, |this, cx| this.tablet_listed(&it, i == 0, cx)).unwrap_or_else(|_| div().into_any_element())
            }).flex_1().min_h_0()).into_any_element()
        };
        let lit = field.read(cx).is_focused(window);
        div().seen("tablet-list").flex().flex_col()
            .child(line().border_color(if lit { ACCENT } else { GOLD_FADE })
                .child(icon('\u{2b}', px(10.)).text_color(GOLD)).child(div().flex_1().min_w_0().child(field))
                .child(div().seen("tablet-shut").flex_none().text_color(DIM).cursor_pointer().hover(|s| s.text_color(FG)).tooltip(tip("Close the list")).child(icon('\u{f00d}', px(12.))).on_click(cx.listener(|this, _, _, cx| { this.maps.finder = None; cx.notify() }))))
            .child(div().p(px(6.)).border_1().border_t_0().border_color(GOLD_FADE).when(n > 0, |d| d.child(div().flex().justify_end().pr(px(15.)).child(three_names()))).child(body)).into_any_element()
    }
    pub(crate) fn open_finder(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let field = cx.new(|cx| Field::new("Type to narrow the list\u{2026}", window, cx));
        let events = cx.subscribe(&field, |_: &mut Panel, _, _: &FieldEvent, cx| cx.notify());
        window.focus(&gpui::Focusable::focus_handle(&field, cx), cx);
        self.maps.finder = Some(Finder { field, _events: events, items: Rc::default(), by: None, state: ListState::new(0, ListAlignment::Top, px(200.)) });
        cx.notify();
    }
    /// For off-screen drawing: `must=Rarity`, `any=Pack Size`, `need=2`, `list`.
    pub(crate) fn tablet_steps(&mut self, what: &str, text: &str, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let to = match what {
            "must" => Want::Must, "any" => Want::Some, "never" => Want::Never, "off" => Want::Off,
            "need" => { if let Ok(n) = text.parse() { self.tablet_step(false, cx, |s, at, _| s.set_need(at, n)) } return true }
            "list" => { if self.as_tooltip() { self.finder_step("find", "", window, cx) } else { self.open_finder(window, cx) } return true }
            "save" => { self.save_tablet(text, cx); return true }
            "type" => { self.pick_type((0..tablet::TYPES.len()).find(|k| tablet::short(*k) == text), cx); return true }
            _ => return false,
        };
        match self.kit.maps.tablets(&self.data).and_then(|all| all.mods.iter().position(|m| m.text.contains(text))) { Some(i) => self.put_tablet(i, to, cx), None => self.say(format!("no such mod: {text}"), cx) }
        true
    }
    fn tablet_listed(&mut self, it: &Item, first: bool, cx: &mut Context<Self>) -> AnyElement {
        let i = match it { Item::Head(h) => return div().pt(px(if first { 0. } else { 7. })).pb(px(2.)).label(MD).text_color(GOLD).child(h.clone()).into_any_element(), Item::Mod(i) => *i };
        let Some(m) = self.kit.maps.tablets(&self.data).map(|all| all.mods[i].clone()) else { return div().into_any_element() };
        let now = self.tablet_edit(|s, at, _| s.state_of(at, i)).flatten().unwrap_or(Want::Off);
        div().w_full().pb(px(2.)).child(self.tablet_row(("tablet-listed", i), m.text.clone(), Some(m.prefix), now, false, Some(i), cx)
            .on_click(cx.listener(move |this, _, _, cx| this.put_tablet(i, now.next(), cx)))
            .child(self.three_buttons(("tablet-put", i), now, cx, move |this, to, cx| this.put_tablet(i, to, cx)))).into_any_element()
    }
    pub(crate) fn press_tablet(&mut self, i: usize, cx: &mut Context<Self>) { self.tablet_step(false, cx, |s, at, _| s.press(at, i)) }
    pub(crate) fn drop_tablet(&mut self, i: usize, cx: &mut Context<Self>) { self.tablet_step(true, cx, |s, at, _| s.remove(at, i)) }
    pub(crate) fn put_tablet(&mut self, listed: usize, to: Want, cx: &mut Context<Self>) { self.tablet_step(true, cx, |s, at, _| s.put_listed(at, listed, to)) }
}
