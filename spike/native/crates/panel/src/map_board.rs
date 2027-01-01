//! The search box of a map (PoE 1) or waystone (PoE 2): what you farm, its
//! numbers, the mods it must have or never has, and the list to add more from.
//! Nothing here searches.
use super::maps::*;
use super::map_strip::verdict_colour;
use super::{BOSS_RUNS, Panel, tool_on};
use gpui::{AnyElement, Context, Entity, KeyDownEvent, ListAlignment, ListState, MouseButton, MouseDownEvent, Rgba, ScrollEvent, Subscription, Window, div, list, prelude::*, px};
use std::rc::Rc;
use std::sync::Arc;
use woke_price::maps::board::{self, Facts, Farm, Pick, Row, With};
use woke_price::maps::catalog::{Catalog, Sort, Tab};
use woke_price::maps::check::Verdict;
use woke_price::maps::poe2;
use woke_price::maps::settings::{Goal, MapMods, Rating};
use woke_price::maps::strip::{At, KindFacts, Strip, Tile};
use woke_price::maps::{State, num};
use woke_ui::beside::Beside as _;
use woke_ui::look;
use woke_ui::places::Placed as _;
use woke_ui::text_input::{Field, FieldEvent};
use woke_ui::theme::*;
use woke_ui::widgets::{chip, picture, tip};

const HELP_1: &str = "Pick what to search for, then press **Search**.\n- {up \u{f00c}} **Must**: the map has this mod.\n- {down \u{f05e}} **Never**: the map doesn't have this mod.\n- {dim \u{f00d}} Remove\n\n**Numbers** are minimums. Drag, type or [[Scroll]] to change one.\n\n**Farming buttons** set the numbers for what you farm. [[Right-click]] one to edit it.\n\n[[Right-click]] a mod to rate it, as in **Map Mods**.";
const HELP_2: &str = "Pick what to search for, then press **Search**.\n- {up \u{f00c}} **Must**: the waystone has this mod.\n- {down \u{f05e}} **Never**: the waystone doesn't have this mod.\n- {dim \u{f00d}} Remove\n\n**Numbers** are minimums. Drag, type or [[Scroll]] to change one.\n\n**Save this search** keeps the numbers and mods.\n\n[[Right-click]] a mod to rate it, as in **Map Mods**.";
/// About how high a row of the list is, until it's drawn.
const NEAR: f32 = 30.;
const LIST: f32 = 300.;
/// How wide a farming button's name is while it's typed, and about how wide a letter of it is.
const NAMING: f32 = 96.;
const LETTER: f32 = 7.;

/// The open list of every mod.
pub(crate) struct Picking {
    pub field: Entity<Field>,
    _events: Subscription,
    tab: Tab,
    sort: Sort,
    hits: Rc<Vec<usize>>,
    state: ListState,
    sel: Option<usize>,
}

#[cfg(test)]
impl Picking { pub fn sort(&self) -> Sort { self.sort } }

/// What a rating is called.
pub(crate) fn rating_word(r: Rating) -> &'static str {
    match r { Rating::Deadly => "Bad", Rating::Warn => "Care", Rating::Good => "Good", Rating::Ok => "Not Rated" }
}
/// A part by its name: for the app tests on the screen, and for those of this crate off it.
pub(super) trait Seen: InteractiveElement + ParentElement {
    fn seen(self, id: impl Into<gpui::ElementId>) -> gpui::Stateful<Self> {
        let id = id.into();
        let name = id.clone();
        self.debug_selector(move || name.to_string()).placed(id)
    }
}
impl<E: InteractiveElement + ParentElement> Seen for E {}

fn edge(r: Rating) -> Rgba { match r { Rating::Deadly => DOWN, Rating::Warn => WARN, Rating::Good => UP, Rating::Ok => LINE_STRONG } }
/// What a number is called where there's little room.
fn short(label: &'static str) -> &'static str { match label { "Waystones" => "Stones", "Mon. Rarity" => "Monsters", _ => board::tile_name(label) } }
/// The names over a mod's two buttons.
pub(super) fn two_names() -> gpui::Div {
    // Each as near its button's middle as leaves a gap: "Never" is wider than one.
    let name = |word: &'static str, ink: Rgba| div().flex().flex_none().whitespace_nowrap().text_color(ink).child(word);
    div().flex().flex_none().w(px(52.)).text_size(XS).line_height(px(14.)).child(name("Must", UP).w(px(21.)).justify_end()).child(name("Never", DOWN).pl(px(5.)))
}
/// The same over a tablet's three buttons.
pub(super) fn three_names() -> gpui::Div {
    let name = |word: &'static str, ink: Rgba| div().w(px(24.)).flex().flex_none().justify_center().whitespace_nowrap().text_color(ink).child(word);
    div().flex().flex_none().gap(px(4.)).text_size(XS).line_height(px(14.)).child(name("Must", UP)).child(name("Any", ACCENT)).child(name("Never", DOWN))
}
/// The wheel over a list with more than it shows is the list's, at its ends too: the check under it stays put.
pub(super) fn holds_wheel(state: &ListState, list: gpui::Div) -> gpui::Div {
    let state = state.clone();
    list.on_scroll_wheel(move |_, _, cx| if state.max_offset_for_scrollbar().y > px(0.) { woke_ui::text_input::wheel::elsewhere(); cx.stop_propagation() })
}
pub(super) fn heading(words: &'static str, ink: Rgba) -> gpui::Div { div().label(MD).text_color(ink).child(words) }

impl Panel {
    /// One step of the box, on the open preset.
    fn board_edit<R>(&mut self, f: impl FnOnce(&mut Strip, &mut At, &With, &mut MapMods, &dyn Fn(&woke_price::StatFilter) -> bool) -> R) -> Option<R> {
        let (kit, list) = (self.kit.clone(), self.maps.list.clone()?);
        let i = self.at();
        let check = self.maps.check.as_ref()?;
        let with = With { list: &list, families: self.data.is_poe2().then(|| kit.maps.waystone()).flatten() };
        let mut at = At { data: &self.data, item: &self.item, check, preset: &mut self.presets.presets[i] };
        let strip = &mut self.maps.strip;
        Some(kit.maps.change(|set| f(strip, &mut at, &with, set, &|f| kit.choices.get(f).is_some())))
    }
    fn board_step(&mut self, cx: &mut Context<Self>, f: impl FnOnce(&mut Strip, &mut At, &With, &mut MapMods, &dyn Fn(&woke_price::StatFilter) -> bool)) {
        self.board_edit(f);
        self.changed(cx);
    }
    pub(crate) fn press_tile(&mut self, label: &'static str, cx: &mut Context<Self>) { self.board_step(cx, |s, at, _, _, _| s.press_tile(at, label)) }
    pub(crate) fn toggle_any_of(&mut self, id: woke_price::RowId, cx: &mut Context<Self>) { self.board_step(cx, |s, at, _, _, _| s.toggle_any_of(at, id)) }
    /// Every number and mod off, and the same ones back.
    pub(crate) fn toggle_plain(&mut self, cx: &mut Context<Self>) { self.board_step(cx, |s, at, _, _, _| s.toggle_base(at)) }
    /// Every mod you rated Bad is left out.
    pub(crate) fn leave_bad_out(&mut self, cx: &mut Context<Self>) { self.board_step(cx, |s, at, with, set, _| s.never_unwanted(at, with, set)) }
    pub(crate) fn pick_farm(&mut self, id: &str, cx: &mut Context<Self>) {
        self.maps.picked_since = true;
        self.board_step(cx, |s, at, with, set, kept| s.pick_farm(at, with, set, id, kept));
    }
    pub(crate) fn replace_farm(&mut self, id: &str, cx: &mut Context<Self>) {
        self.maps.menu = None;
        self.board_step(cx, |s, at, with, set, _| s.replace_farm(at, with, set, id));
    }
    pub(crate) fn farm_does(&mut self, does: FarmDo, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.maps.menu = None;
        match does {
            FarmDo::Replace => self.replace_farm(id, cx),
            FarmDo::Rename => self.start_naming(Some(id.to_owned()), window, cx),
            FarmDo::Delete => self.drop_template(id, cx),
            FarmDo::Default_ => {
                let poe2 = self.data.is_poe2();
                self.kit.maps.change(|set| set.farms_mut(poe2).delete_template(id));
                self.pick_farm(id, cx);
            }
        }
    }
    /// The map's kind, among the header's chips.
    pub(crate) fn kind_chip(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let k: &KindFacts = self.maps.board.as_ref()?.kinds.as_ref()?;
        let shown = k.shown.map(|i| &k.choices[i]);
        let any = k.current.as_deref() == Some("any");
        Some(div().relative().child(chip("kind", !any).tooltip(tip(k.title.clone())).gap(px(5.))
                .children(shown.map(|c| self.kind_icons(k, &c.key)).unwrap_or_default()).child(shown.map_or("Your pick".to_owned(), |c| c.label.clone())).child(icon('\u{f0d7}', px(10.)).text_color(DIM))
                .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| { this.maps.kinds_open = !this.maps.just_shut(); cx.notify() })))
            .when(self.maps.kinds_open, |d| d.child(gpui::deferred(div().absolute().top_full().left_0().mt(px(3.)).w(px(320.)).occlude().body(SM).text_color(FG).child(super::frame::felt(&self.frame.reach())).child(self.kind_menu(k, cx))).with_priority(5)))
            .into_any_element())
    }
    /// "8 mods": maps with eight mods or more, which corrupting gives.
    pub(crate) fn many_chip(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let on = self.maps.board.as_ref()?.many?;
        // A Tier 16 has six at most: not offered there, and seen only to take it off.
        let never = board::never_many(&self.preset().filters, self.data.is_poe2());
        if never && !on { return None }
        let title = if never { "Only waystones with 8 mods or more. A Tier 16 has six at most, so this finds nothing there." }
            else if on { "Only maps with 8 mods or more\n[[Click]] to find any number" } else { "Only maps with 8 mods or more. Only corrupting gives that many, so Not corrupted goes off" };
        Some(chip("many-mods", on).debug_selector(|| "many-mods".into()).tooltip(tip(title)).gap(px(5.)).child(self.orb("Exalted Orb", 16.)).child("8 Mods").on_click(cx.listener(|this, _, _, cx| this.toggle_many(cx))).into_any_element())
    }
    pub(crate) fn save_farm(&mut self, name: &str, ms: u64) { self.board_edit(|s, at, with, set, _| s.save_farm(at, with, set, name, ms)); }
    pub(crate) fn move_mod(&mut self, pick: Pick, to: State, cx: &mut Context<Self>) { self.board_step(cx, |s, at, _, _, _| s.move_pick(at, pick, to)) }
    fn put_listed(&mut self, i: usize, to: State, cx: &mut Context<Self>) {
        let Some(list) = self.maps.list.clone() else { return };
        let Some(m) = list.mods.get(i) else { return };
        self.board_step(cx, |s, at, _, _, _| s.set_mod(at, m, to));
    }
    pub(crate) fn toggle_many(&mut self, cx: &mut Context<Self>) { self.board_step(cx, |s, at, _, _, _| s.toggle_many(at)) }

    pub(crate) fn map_board(&mut self, worth: Option<AnyElement>, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let Some(f) = self.maps.board.clone() else { return div().into_any_element() };
        let open = self.mods_open();
        let mut zone = zone().seen("map-board").gap(px(7.)).p(px(8.));
        zone = zone.children(self.board_head(&f, open, cx));
        let picking = self.maps.picking.is_some() && open;
        if !f.bulk {
            // PoE 1's buttons each set several numbers; PoE 2 has only your saved ones, under them.
            let farms = (!picking).then(|| self.farm_buttons(&f, window, cx)).flatten();
            let undo = if picking { None } else { self.undo_line(cx) };
            let tiles = self.number_tiles(&f, window, cx);
            zone = if self.data.is_poe2() { zone.child(tiles).children(farms).children(undo) } else { zone.children(farms).children(undo).child(tiles) };
        }
        if !open {
            let n = f.own.len() + f.must.len() + f.never.len();
            zone = zone.child(div().seen("unfold").py(px(3.)).flex().items_center().justify_center().gap(px(6.)).text_size(SM).border_1().border_dashed().border_color(LINE_STRONG).rounded(px(2.)).cursor_pointer()
                .hover(|s| s.bg(CHIP_GROUND)).child(icon('\u{f078}', XS).text_color(ACCENT)).child("Show the Map Mods").when(n > 0, |d| d.child(div().text_color(DIM).child(n.to_string())))
                .on_click(cx.listener(|this, _, _, cx| this.open_mods(true, cx))));
        } else {
            zone = zone.children(self.picked_mods(&f, cx));
            for g in &f.groups { zone = zone.child(self.board_group(g, window, cx)) }
            if !f.own.is_empty() {
                let words = if self.data.is_poe2() { "On This Waystone" } else { "On This Map" };
                zone = zone.child(div().flex().flex_col().gap(px(3.)).child(div().flex().items_end().justify_between().pr(px(4.)).child(heading(words, GOLD)).child(two_names())).children(f.own.iter().enumerate().map(|(i, r)| self.picked_row("own", i, r, State::Any, cx))));
            }
            if !f.bulk { zone = zone.child(self.mod_list(&f, window, cx)) }
        }
        // A press anywhere in the box, or in a menu that hangs out of it, keeps the list open: mods are moved while more are picked.
        let zone = if picking { zone.shuts_beside(cx, |this, _| this.maps.menu.is_none() && this.maps.picking.take().is_some()).into_any_element() } else { zone.into_any_element() };
        div().flex().flex_col().gap(px(6.)).child(zone).children(worth).into_any_element()
    }

    /// A copied one's verdict, and the plain map's button.
    fn board_head(&self, f: &Facts, open: bool, cx: &mut Context<Self>) -> Option<AnyElement> {
        if f.by_name { return None }
        let (verdict, badge, words, juice) = self.map_verdict()?;
        let tone = verdict_colour(verdict);
        let words_ink = match verdict { Some(Verdict::Skip) => DOWN, Some(Verdict::Careful) => WARN, _ => DIM };
        let fold = self.is_nightmare() && tool_on(BOSS_RUNS);
        let behind = self.behind_verdict();
        let (many, listed) = (!behind.is_empty(), self.maps.why_open);
        let head = div().seen("map-head").flex().items_center().gap(px(8.))
            .child(div().flex_none().px(px(6.)).py(px(1.)).rounded(px(2.)).text_size(XS).line_height(px(15.)).semibold().map(|d| match tone { Some(t) => d.bg(t).text_color(ON_ACCENT), None => d.bg(HIGH).text_color(DIM) }).child(badge))
            .child(div().seen("headline").flex_1().min_w_0().truncate().text_size(SM).text_color(words_ink).when(!words.is_empty(), |d| d.tooltip(tip(if many { "The mods behind this, each with its rating" } else { "What this one's mods come to, by your ratings" })))
                .when(many, |d| d.flex().items_center().gap(px(5.)).cursor_pointer().hover(|s| s.text_color(FG)).on_click(cx.listener(|this, _, _, cx| { cx.stop_propagation(); this.maps.why_open = !this.maps.why_open; cx.notify() })))
                .child(div().min_w_0().truncate().child(words.clone())).when(many, |d| d.child(chevron(listed))))
            .when_some(juice, |d, j| d.child(div().seen("juice").flex().items_center().gap(px(4.)).tooltip(tip("Juice: how much this map gives, by your weights in Map Mods")).child(div().text_size(XS).text_color(DIM).child("Juice")).child(div().num(MD).semibold().text_color(ACCENT).child(num(j)))))
            .when_some(f.base, |d, (on, title)| d.child(tool("base-map", on).tooltip(tip(title)).child(self.plain_map(16.)).child(if self.data.is_poe2() { "Plain Waystone" } else { "Plain Map" })
                .on_click(cx.listener(|this, _, _, cx| this.board_step(cx, |s, at, _, _, _| s.toggle_base(at))))))
            .child(help("map-help", if self.data.is_poe2() { HELP_2 } else { HELP_1 }))
            .when(fold, |d| d.cursor_pointer().child(chevron(open)).on_click(cx.listener(move |this, _, _, cx| this.open_mods(!open, cx))));
        Some(div().flex().flex_col().gap(px(3.)).child(head).when(listed, |d| d.children(behind.into_iter().enumerate().map(|(i, (text, rating, of))| {
            let ink = edge(rating);
            div().seen(("why", i)).flex().items_center().gap(px(6.)).pl(px(7.)).pr(px(4.)).py(px(2.)).min_h(px(23.)).text_size(MD).line_height(px(17.)).border_l(px(3.)).border_color(ink).bg(faint(ink, 0.08))
                .child(div().seen(("why-text", i)).flex_1().min_w_0().text_color(FG).tooltip(mod_tip(rating.title(), &text, Vec::<&str>::new())).child(text.replace('\n', ", "))).child(self.rate_tag(("why-rate", i), of, rating, cx))
        }))).into_any_element())
    }
    /// What its mods come to by your ratings: how bad, in a word, in more, and PoE 1's juice.
    pub(crate) fn map_verdict(&self) -> Option<(Option<Verdict>, &'static str, String, Option<f64>)> {
        let (verdict, badge, words, juice) = match (&self.maps.poe2, self.maps.check.as_ref()) {
            (Some(p), _) => (p.verdict, p.badge, p.headline.clone(), None),
            (None, Some(c)) if !self.data.is_poe2() => ((!c.unsure()).then_some(c.verdict), c.badge(), headline(c), c.juice),
            _ => return None,
        };
        // A plain copy has no mods to go by: it isn't safe for that.
        Some(if self.item.mods_lost { (None, "?", "Copied without its mods".to_owned(), juice) } else { (verdict, badge, words, juice) })
    }
    /// The mods that make it risky or worse, the worst first.
    fn behind_verdict(&self) -> Vec<(String, Rating, Rated)> {
        if self.item.mods_lost { return vec![] }
        let mut out: Vec<(String, Rating, Rated)> = match (&self.maps.poe2, &self.maps.check) {
            (Some(p), _) => p.rows.iter().map(|r| (r.tip.clone(), r.rating, Rated::Poe2(p.tab, r.key.clone()))).collect(),
            (None, Some(c)) if !self.data.is_poe2() => c.mods.iter().map(|m| (m.text.clone(), m.rating, Rated::Map(m.matcher.clone()))).collect(),
            _ => vec![],
        };
        out.retain(|r| r.1 < Rating::Good);
        out.sort_by_key(|r| r.1);
        out
    }
    /// A mod's rating, which opens the menu of all four. Without one it shows under the mouse only.
    fn rate_tag(&self, id: (&'static str, usize), of: Rated, now: Rating, cx: &mut Context<Self>) -> AnyElement {
        rating_box(div().seen(id), now).w(px(44.)).flex().items_center().justify_center().gap(px(3.)).cursor_pointer().child(if now == Rating::Ok { "Rate" } else { rating_word(now) }).child(icon('\u{f0d7}', px(8.)))
            .when(now == Rating::Ok, |d| d.border_color(LINE_STRONG).opacity(0.).group_hover("rated-mod", |s| s.opacity(1.)).hover(|s| s.text_color(FG)))
            .tooltip(tip(if now == Rating::Ok { "Rate this mod" } else { "Change its rating" }))
            .shuts_again(cx, { let of = of.clone(); move |this| this.rating_open(&of) })
            .on_click(cx.listener(move |this, e: &gpui::ClickEvent, _, cx| { cx.stop_propagation(); if !woke_ui::beside::was_open() { this.maps.menu = Some(MapMenu::Rate { at: e.position(), of: of.clone(), now }); cx.notify() } }))
            .into_any_element()
    }
    pub(crate) fn plain_map(&self, size: f32) -> AnyElement { if self.data.is_poe2() { self.orb("Waystone (Tier 15)", size) } else { picture(super::map_strip::PLAIN_MAP, size) } }

    // ---- farming ----

    /// With the Map mods tool off nothing is saved or rated: neither is offered.
    pub(super) fn keeps(&self) -> bool { self.kit.maps.set().on }
    fn goal_icon(&self, g: Option<Goal>, size: f32) -> AnyElement {
        match g {
            Some(Goal::Atlas) => self.prop_icon("Maps", size),
            Some(Goal::Currency) => self.prop_icon("Currency", size),
            _ => picture("maps/sign-saved.png", size),
        }
    }
    /// One joined bar, as one of them is in use at a time; saved ones that don't fit go on another below.
    fn farm_buttons(&mut self, f: &Facts, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (keeps, poe2) = (self.keeps(), self.data.is_poe2());
        if f.farms.is_empty() && !keeps { return None }
        let naming = self.maps.naming.as_ref().map(|n| (n.field.clone(), n.of.clone()));
        let part = |id: gpui::ElementId| div().seen(id).min_w_0().h(look::tall(24.)).px(px(5.)).flex().items_center().justify_center().gap(px(4.)).label(px(12.)).line_height(px(16.)).text_color(DIM);
        let field = |field: Entity<Field>| {
            let lit = field.read(cx).is_focused(window);
            div().seen("farm-name").on_click(|_, _, cx| cx.stop_propagation()).flex_none().w(px(NAMING)).h(look::tall(18.)).px(px(3.)).num(XS).border_1().border_color(if lit { ACCENT } else { LINE_STRONG }).rounded(px(2.)).bg(ZONE).text_color(FG).child(field).into_any_element()
        };
        // Each with about how wide it is.
        let mut cells: Vec<(f32, gpui::Stateful<gpui::Div>)> = vec![];
        for (i, b) in f.farms.iter().enumerate() {
            let (id, menu, on) = (b.id.clone(), b.clone(), b.on);
            let renamed = naming.as_ref().filter(|(_, of)| of.as_ref() == Some(&b.id)).map(|(n, _)| field(n.clone()));
            let more = if b.goal.is_none() { "[[Right-click]] to replace, rename or delete" } else { "[[Right-click]] to change what it asks for" };
            let pictured = b.goal != Some(Goal::Any);
            let wide = 11. + if pictured { 20. } else { 0. } + if renamed.is_some() { NAMING } else { b.name.chars().count() as f32 * LETTER * gpui::text_scale() };
            cells.push((wide, part(("farm", i).into()).cursor_pointer()
                .map(|d| if on { d.bg(ACCENT).text_color(ON_ACCENT) } else { d.bg(RAISED).hover(|s| s.text_color(FG).bg(CHIP_GROUND)) })
                .tooltip(tip(if keeps { format!("{}\n\n{more}", b.title) } else { b.title.clone() }))
                // The signs are gold: on a gold button they stand on a dark plate.
                .when(pictured, |d| d.child(div().flex_none().rounded(px(2.)).when(on, |d| d.bg(ZONE)).child(self.goal_icon(b.goal, 16.))))
                .child(renamed.unwrap_or_else(|| div().min_w_0().truncate().child(b.name.clone()).into_any_element()))
                // PoE 2 has no Any: the lit one goes off again.
                .on_click(cx.listener(move |this, _, _, cx| this.pick_farm(if on && poe2 { board::NONE } else { &id }, cx)))
                .when(keeps, |d| d.on_mouse_down(MouseButton::Right, cx.listener(move |this, e: &MouseDownEvent, _, cx| {
                    cx.stop_propagation();
                    this.maps.menu = Some(MapMenu::Farm { at: e.position, of: menu.clone() });
                    cx.notify();
                })))));
        }
        if keeps {
            let new = naming.as_ref().filter(|(_, of)| of.is_none()).map(|(n, _)| field(n.clone()));
            let save = part("save-template".into()).bg(RAISED).tooltip(tip("Save this search (numbers, Must have, Never and the chips) as a button"))
                .child(icon('\u{2b}', px(12.)).text_color(GOLD));
            cells.push(match new {
                Some(n) => (30. + NAMING, save.child(n)),
                None if poe2 => (30. + 17. * LETTER * gpui::text_scale(), save.px(px(7.)).child("Save This Search").cursor_pointer().hover(|s| s.text_color(FG).bg(CHIP_GROUND)).on_click(cx.listener(|this, _, w, cx| this.start_naming(None, w, cx)))),
                None => (30., save.px(px(9.)).cursor_pointer().hover(|s| s.bg(CHIP_GROUND)).on_click(cx.listener(|this, _, w, cx| this.start_naming(None, w, cx)))),
            });
        }
        let mut bars: Vec<Vec<gpui::Stateful<gpui::Div>>> = vec![];
        for (bar, (_, cell)) in bars_of(&cells.iter().map(|c| c.0).collect::<Vec<_>>(), self.frame.inner() - if poe2 { 66. } else { 20. }, keeps).into_iter().zip(cells) {
            if bar == bars.len() { bars.push(vec![]) }
            bars[bar].push(cell);
        }
        let bars = div().min_w_0().flex().flex_col().gap(px(4.)).children(bars.into_iter().enumerate().map(|(n, bar)| {
            // PoE 1's first is as wide as the box, the others as their words.
            let n = if poe2 { n + 1 } else { n };
            div().seen(("farm-bar", n)).flex().when(n > 0, |d| d.self_start()).max_w_full().border_1().border_color(LINE_STRONG).rounded(px(2.)).overflow_hidden()
                .children(bar.into_iter().enumerate().map(|(i, d)| d.map(|d| if n == 0 { d.flex_auto() } else { d.flex_initial() }).when(i > 0, |d| d.border_l_1().border_color(LINE_STRONG))))
        }));
        Some(if poe2 { div().flex().gap(px(6.)).child(div().flex_none().w(px(40.)).pt(px(4.)).text_size(SM).text_color(DIM).child("Saved")).child(bars).into_any_element() } else { bars.into_any_element() })
    }

    // ---- numbers ----

    fn number_tiles(&mut self, f: &Facts, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let cells = f.tiles.iter().map(|t| self.number_tile(t, f.by_name, window, cx)).collect();
        rows_of(cells, 3)
    }

    /// Its own number stays in sight beside the least searched for. By name there is none, so that one is a single line.
    fn number_tile(&mut self, t: &Tile, by_name: bool, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let label = t.label;
        let unit = if label == "Revives" { "" } else { "%" };
        let min = t.on.then(|| self.min_box(label, t.min, true, window, cx));
        let on = t.on;
        // As high as you want it, by Map mods.
        let meets = ["Rarity", "Pack", "Waystones", "Revives"].iter().position(|l| *l == label).and_then(|i| self.maps.poe2.as_ref()?.meets[i]);
        let own = t.value.filter(|v| *v > 0.).map(|v| format!("{}{unit}", num(v)));
        let good = meets == Some(true);
        let name = div().flex_1().min_w_0().truncate().child(if by_name { short(label) } else { board::tile_name(label) });
        let sign = self.prop_icon(label, 16.);
        // Off, it can be dragged on.
        let number = match min {
            Some(m) => div().flex_none().w(look::tall(44.)).child(m).into_any_element(),
            None => div().placed(gpui::SharedString::from(format!("off-{label}"))).flex_none().w(look::tall(44.)).h(look::tall(18.)).px(px(4.)).flex().items_center().justify_center().num(SM).border_1().border_color(LINE).rounded(px(2.)).bg(ZONE).child("any")
                .cursor(woke_ui::cursors::NUMBER).on_mouse_down(MouseButton::Left, cx.listener(move |this, e, _, cx| this.press(super::numbers::NumberBox::Map(label), e, cx))).into_any_element(),
        };
        let tile = div().seen(label).flex_1().min_w_0().pl(px(5.)).pr(px(3.)).text_size(SM).border_1().rounded(px(2.)).bg(RAISED).cursor_pointer().tooltip(tip(t.title.clone()))
            .map(|d| if on { d.border_color(ACCENT).text_color(FG) } else { d.border_color(LINE_STRONG).text_color(DIM).hover(|s| s.text_color(FG)) });
        let line = || div().flex().items_center().min_w_0().gap(px(4.));
        let tile = if by_name { tile.h(look::tall(26.)).flex().items_center().gap(px(4.)).child(sign).child(name).child(number) } else {
            let has = div().seen(gpui::SharedString::from(format!("own-{label}"))).flex_1().min_w_0().truncate().num(XS).map(|d| match own { Some(v) => d.text_color(if good { UP } else { FG }).child(format!("has {v}")), None => d.text_color(DIM).child("has none") });
            tile.py(px(3.)).flex().flex_col().gap(px(2.)).child(line().child(sign).child(name)).child(line().child(has).child(number))
        };
        tile.on_click(cx.listener(move |this, _, _, cx| this.board_step(cx, |s, at, _, _, _| s.press_tile(at, label))))
            .on_scroll(cx.listener(move |this, e: &ScrollEvent, _, cx| this.wheel_number(label, e, cx)))
            .into_any_element()
    }

    /// Said when nothing was found: which number to lower first.
    pub(crate) fn lower_first(&self) -> Option<String> {
        let b = self.maps.board.as_ref()?;
        let t = board::lower_first(&b.tiles, self.data.is_poe2())?;
        let unit = if t.label == "Revives" { "" } else { "%" };
        let own = match t.value.filter(|v| *v > 0.) { Some(v) => format!(", and this one has {}{unit}", num(v)), None if b.by_name => String::new(), None => ", and this one has none".into() };
        Some(format!("Try a lower {} first: you asked for {}{unit}{own}.", board::tile_name(t.label), num(t.min?)))
    }

    // ---- the picked mods ----

    fn picked_mods(&self, f: &Facts, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let mut out = vec![];
        if !f.must.is_empty() {
            out.push(div().seen("must-have").flex().flex_col().gap(px(3.)).child(heading("Must Have", UP)).children(f.must.iter().enumerate().map(|(i, r)| self.picked_row("must", i, r, State::Has, cx))).into_any_element());
        }
        // A blank search offers what it never wants from the start.
        if !f.never.is_empty() || f.by_name && !f.bulk && self.keeps() {
            let (all, left) = f.unwanted;
            let title = match (all, left) {
                (0, _) => "No mod is rated Bad yet\n[[Right-click]] a mod to rate it".to_owned(),
                (_, 0) => "Every mod you rated Bad is in Never".to_owned(),
                (_, n) => format!("Puts the {} you rated Bad in Never", woke_price::maps::count(n, "mod", "mods")),
            };
            let button = tool("my-unwanted", false).debug_selector(|| "my-unwanted".into()).num(XS).tooltip(tip(title)).child("+ Mods I rated bad")
                .map(|d| if left == 0 { d.opacity(0.5) } else { d.on_click(cx.listener(|this, _, _, cx| this.board_step(cx, |s, at, with, set, _| s.never_unwanted(at, with, set)))) });
            out.push(div().seen("never").flex().flex_col().gap(px(3.))
                .child(div().flex().items_center().justify_between().child(heading("Never", DOWN)).when(self.keeps(), |d| d.child(button)))
                .children(f.never.iter().enumerate().map(|(i, r)| self.picked_row("never", i, r, State::Not, cx))).into_any_element());
        }
        out
    }
    /// Its ratings are open.
    pub(crate) fn rating_open(&self, of: &Rated) -> bool { matches!(&self.maps.menu, Some(MapMenu::Rate { of: open, .. }) if open == of) }
    pub(crate) fn rated(&self, key: &str) -> Rated { if self.data.is_poe2() { Rated::Poe2(poe2::Tab::Waystone, key.into()) } else { Rated::Map(key.into()) } }
    /// The two buttons of a mod: the lit one says where it is, and takes it out again.
    pub(super) fn two_buttons(&self, id: (&'static str, usize), now: State, cx: &mut Context<Self>, set: impl Fn(&mut Panel, State, &mut Context<Panel>) + Clone + 'static) -> AnyElement {
        let button = |n: usize, to: State, sign: char, ink: Rgba, title: &'static str| {
            let (on, set) = (now == to, set.clone());
            div().seen((id.0, id.1 * 2 + n)).flex().flex_none().items_center().justify_center().w(px(24.)).h(px(19.)).border_1().rounded(px(2.)).cursor_pointer()
                .map(|d| if on { d.border_color(ink).bg(faint(ink, 0.45)).text_color(FG) } else { d.border_color(LINE_STRONG).bg(RAISED).text_color(ink).hover(move |s| s.border_color(ink).bg(faint(ink, 0.16))) })
                .tooltip(tip(title)).child(icon(sign, px(11.)))
                .on_click(cx.listener(move |this, _, _, cx| { cx.stop_propagation(); set(this, if on { State::Any } else { to }, cx) }))
        };
        div().flex().flex_none().gap(px(4.))
            .child(button(0, State::Has, '\u{f00c}', UP, if now == State::Has { "Take out of Must have" } else { "Must have: only maps with this mod" }))
            .child(button(1, State::Not, '\u{f05e}', DOWN, if now == State::Not { "Take out of Never" } else { "Never: only maps without this mod" }))
            .into_any_element()
    }
    fn picked_row(&self, list: &'static str, i: usize, r: &Row, state: State, cx: &mut Context<Self>) -> AnyElement {
        let tint = match state { State::Has => Some(UP), State::Not => Some(DOWN), State::Any => None };
        let mut notes: Vec<String> = vec![];
        if !r.gives.is_empty() { notes.push(format!("Gives {}", r.gives)) }
        if r.rare_only { notes.push("Only on rare maps".into()) }
        let rated = r.key.clone().filter(|_| self.keeps());
        if rated.is_some() { notes.push(if r.rating == Rating::Ok { "[[Right-click]] to rate it".into() } else { format!("Rated {}\n[[Right-click]] to change it", rating_word(r.rating)) }) }
        let head = if self.data.is_poe2() { "Waystone Mod" } else { "Map Mod" };
        let ids = match list { "must" => ("must-set", "must-text", "must-drop"), "never" => ("never-set", "never-text", "never-drop"), _ => ("map-state", "map-mod-text", "own-drop") };
        let row = match list { "must" => ("must-mod", i), "never" => ("never-mod", i), _ => ("map-mod", i) };
        let (pick, key, rating) = (r.pick, rated.map(|k| self.rated(&k)), r.rating);
        let tag = key.clone().map(|of| self.rate_tag((match list { "must" => "must-rate", "never" => "never-rate", _ => "own-rate" }, i), of, rating, cx));
        div().seen(row).group("rated-mod").flex().items_center().gap(px(6.)).pl(px(7.)).pr(px(4.)).py(px(2.)).min_h(px(23.)).text_size(MD).line_height(px(17.)).border_l(px(3.)).border_color(tint.unwrap_or(edge(rating)))
            .map(|d| match tint { Some(t) => d.bg(faint(t, 0.13)), None => d.hover(|s| s.bg(CHIP_GROUND)) })
            .when_some(key, |d, of| d.on_mouse_down(MouseButton::Right, cx.listener(move |this, e: &MouseDownEvent, _, cx| {
                cx.stop_propagation();
                this.maps.menu = Some(MapMenu::Rate { at: e.position, of: of.clone(), now: rating });
                cx.notify();
            })))
            .when(r.rare_only, |d| d.child(div().seen(("rare-only", i)).flex_none().tooltip(tip("Only on rare maps")).child(picture("rareonly.png", 14.))))
            .child(div().seen((ids.1, i)).flex_1().min_w_0().text_color(FG).tooltip(mod_tip(head, &r.text, notes)).child(r.text.replace('\n', ", ")))
            .when_some(r.any_of.as_ref().zip(pick), |d, (a, pick)| d.child(div().seen(("any-of", i)).flex().flex_none().items_center().gap(px(3.)).text_size(XS).text_color(if a.on { FG } else { DIM }).whitespace_nowrap().cursor(woke_ui::cursors::ROW)
                .tooltip(tip(a.title.clone())).child(tick_box(a.on, px(12.)).when(a.on, |d| d.text_color(ACCENT))).child(format!("any {}", a.label))
                .on_click(cx.listener(move |this, _, _, cx| { cx.stop_propagation(); if let Pick::Own(id) = pick { this.board_step(cx, |s, at, _, _, _| s.toggle_any_of(at, id)) } }))))
            .children(tag)
            .when_some(pick, |d, pick| d.child(self.two_buttons((ids.0, i), state, cx, move |this, to, cx| this.move_mod(pick, to, cx)))
                .when(state != State::Any, |d| d.child(div().seen((ids.2, i)).flex().flex_none().items_center().justify_center().w(px(18.)).h(px(19.)).text_color(DIM).cursor_pointer().hover(|s| s.text_color(FG))
                    .tooltip(tip("Remove")).child(icon('\u{f00d}', px(11.))).on_click(cx.listener(move |this, _, _, cx| { cx.stop_propagation(); this.move_mod(pick, State::Any, cx) })))))
            .into_any_element()
    }

    // ---- the list ----

    pub(crate) fn open_picking(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let field = cx.new(|cx| Field::new("Type to narrow the list\u{2026}", window, cx));
        let events = cx.subscribe_in(&field, window, |this: &mut Panel, _, e: &FieldEvent, _, cx| match e {
            FieldEvent::Changed => { if let Some(p) = &mut this.maps.picking { p.sel = None } this.narrow(true, cx) }
            FieldEvent::Submit => if let Some(i) = this.maps.picking.as_ref().and_then(|p| p.hits.get(p.sel?).copied()) { this.put_listed(i, State::Has, cx) },
            _ => cx.notify(),
        });
        window.focus(&gpui::Focusable::focus_handle(&field, cx), cx);
        // By the number searched for.
        let sort = Sort::first(self.data.is_poe2(), self.map_numbers().iter().filter(|t| t.on).map(|t| t.label));
        self.maps.picking = Some(Picking { field, _events: events, tab: Tab::All, sort, hits: Rc::default(), state: ListState::new(0, ListAlignment::Top, px(200.)), sel: None });
        self.narrow(true, cx);
    }
    /// `top`: other mods are asked for, so it starts over.
    pub(crate) fn narrow(&mut self, top: bool, cx: &mut Context<Self>) {
        let Some(list) = self.maps.list.clone() else { return };
        let Some(p) = &mut self.maps.picking else { return };
        let set = self.kit.maps.set();
        let mut hits = list.list(p.field.read(cx).text(), p.tab, &set);
        list.sort(&mut hits, p.sort, &set);
        drop(set);
        if top || *p.hits != hits { p.state.reset_with_uniform_height(hits.len(), px(NEAR)); p.hits = Rc::new(hits) }
        cx.notify();
    }
    pub(crate) fn pick_tab(&mut self, tab: Tab, cx: &mut Context<Self>) {
        if let Some(p) = &mut self.maps.picking { (p.tab, p.sel) = (tab, None) }
        self.narrow(true, cx);
    }
    pub(crate) fn pick_sort(&mut self, sort: Sort, cx: &mut Context<Self>) {
        if let Some(p) = &mut self.maps.picking { (p.sort, p.sel) = (sort, None) }
        self.narrow(true, cx);
    }
    /// The buttons that put the list in order, each number by its own sign.
    fn sorts(&self, now: Sort, cx: &mut Context<Self>) -> Option<AnyElement> {
        let poe2 = self.data.is_poe2();
        // Nothing is rated with Map mods off.
        let all: Vec<Sort> = Sort::of(poe2).iter().copied().filter(|s| *s != Sort::Rating || self.keeps()).collect();
        if all.len() < 2 { return None }
        Some(div().flex().items_center().gap(px(6.)).child(div().flex_none().text_size(XS).text_color(DIM).child("Sort by"))
            .child(segment().children(all.into_iter().enumerate().map(|(i, s)| {
                let (word, title) = match s { Sort::Adds(l) => (short(l), format!("The mods that add the most {} first", board::tile_name(l))), Sort::Name => ("Name", "By name".into()), Sort::Rating => ("Rating", "The ones you rated Good first, Bad last".into()) };
                div().seen(("mod-sort", i)).flex().items_center().gap(px(3.)).px(px(5.)).py(px(1.)).text_size(XS).text_color(DIM).cursor_pointer().when(i > 0, |d| d.border_l_1().border_color(LINE))
                    .map(|d| if s == now { d.bg(ACCENT_SOFT).text_color(FG) } else { d.hover(|s| s.text_color(FG)) }).tooltip(tip(title))
                    .when_some(match s { Sort::Adds(l) => Some(l), _ => None }, |d, l| d.child(self.prop_icon(l, 13.))).child(word)
                    .on_click(cx.listener(move |this, _, _, cx| this.pick_sort(s, cx)))
            }))).into_any_element())
    }
    fn list_key(&mut self, e: &KeyDownEvent, cx: &mut Context<Self>) {
        let Some(p) = &mut self.maps.picking else { return };
        let n = p.hits.len();
        if n == 0 { return }
        let to = match e.keystroke.key.as_str() { "down" => p.sel.map_or(0, |s| (s + 1).min(n - 1)), "up" => p.sel.map_or(n - 1, |s| s.saturating_sub(1)), _ => return };
        p.sel = Some(to);
        p.state.scroll_to_reveal_item(to);
        cx.stop_propagation();
        cx.notify();
    }
    fn mod_list(&mut self, f: &Facts, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let line = |id: &'static str| div().seen(id).relative().children(super::flash::mark("add-mod")).flex().items_center().gap(px(6.)).h(look::tall(26.)).px(px(8.)).border_1().rounded(px(2.)).num(MD);
        let Some((field, tab, sort, hits, state, sel)) = self.maps.picking.as_ref().map(|p| (p.field.clone(), p.tab, p.sort, p.hits.clone(), p.state.clone(), p.sel)) else {
            return line("add-map-mod").border_dashed().border_color(LINE_STRONG).text_color(DIM).italic().cursor_pointer().hover(|s| s.text_color(FG).border_color(ACCENT)).child("+ Add a mod\u{2026}")
                .on_click(cx.listener(|this, _, w, cx| this.open_picking(w, cx))).into_any_element();
        };
        let poe2 = self.data.is_poe2();
        // Without Map mods nothing is rated.
        let keeps = self.keeps();
        let tabs = segment().children(Tab::of(poe2).iter().filter(|t| keeps || !matches!(t, Tab::Unwanted | Tab::Wanted)).enumerate().map(|(i, &t)| div().seen(("mod-tab", i)).px(px(if poe2 { 6. } else { 8. })).py(px(1.)).text_size(SM).text_color(DIM).cursor_pointer().when(i > 0, |d| d.border_l_1().border_color(LINE))
            .map(|d| if t == tab { d.bg(ACCENT_SOFT).text_color(FG) } else { d.hover(|s| s.text_color(FG)) }).tooltip(tip(t.title())).child(t.label())
            .on_click(cx.listener(move |this, _, _, cx| this.pick_tab(t, cx)))));
        let none = match tab {
            Tab::Unwanted if field.read(cx).text().is_empty() => "No mod is rated Bad yet. Right-click one to rate it.",
            Tab::Wanted if field.read(cx).text().is_empty() => "No mod is rated Good yet. Right-click one to rate it.",
            _ => "No mod matches",
        };
        let me = cx.entity().downgrade();
        let n = hits.len();
        let body = if n == 0 { div().px(px(6.)).py(px(4.)).text_size(MD).text_color(DIM).child(none).into_any_element() } else {
            // As high as its rows, to a point: a few matches leave no empty box.
            let high = (n as f32 * if poe2 { 38. } else { NEAR }).min(LIST);
            holds_wheel(&state.clone(), div()).h(px(high)).flex().flex_col().child(list(state, move |i, _, cx| {
                let Some(&at) = hits.get(i) else { return div().into_any_element() };
                me.update(cx, |this, cx| this.listed_row(i, at, sel == Some(i), cx)).unwrap_or_else(|_| div().into_any_element())
            }).flex_1().min_h_0()).into_any_element()
        };
        let foot = |id: &'static str, title: &'static str, words: &'static str| div().seen(id).px(px(6.)).border_1().border_dashed().border_color(GOLD_FADE).rounded(px(2.)).text_color(GOLD).cursor_pointer().hover(|s| s.text_color(GOLD_HI)).tooltip(tip(title)).child(words);
        div().seen("mod-list").flex().flex_col().on_key_down(cx.listener(|this, e: &KeyDownEvent, _, cx| this.list_key(e, cx)))
            .child(line("add-map-mod").border_color(if field.read(cx).is_focused(window) { ACCENT } else { GOLD_FADE }).child(icon('\u{2b}', px(10.)).text_color(GOLD)).child(div().flex_1().min_w_0().child(field))
                .child(div().seen("shut-list").flex_none().text_color(DIM).cursor_pointer().hover(|s| s.text_color(FG)).tooltip(tip("Close the list")).child(icon('\u{f00d}', px(12.))).on_click(cx.listener(|this, _, _, cx| { this.maps.picking = None; cx.notify() }))))
            .child(div().flex().flex_col().gap(px(5.)).p(px(6.)).border_1().border_t_0().border_color(GOLD_FADE).child(div().flex().child(tabs)).children(self.sorts(sort, cx))
                .when(n > 0, |d| d.child(div().flex().items_end().gap(px(6.)).pr(px(15.)).child(div().flex_1())
                    .when_some(match sort { Sort::Adds(l) => Some(l), _ => None }, |d, l| d.child(div().flex_none().mr(px(6.)).text_size(XS).line_height(px(14.)).text_color(ACCENT).child(short(l)))).child(two_names())))
                .child(body)
                .child(div().flex().items_center().gap(px(6.)).pt(px(5.)).border_t_1().border_color(LINE).text_size(XS).text_color(DIM)
                    .child(foot("new-group", "Another group, like the trade site's: Count, If, Weighted sum\u{2026}", "+ group").on_click(cx.listener(|this, _, _, cx| this.new_map_group(cx))))
                    .when(f.threads, |d| d.child(foot("add-threads", "Ask for More Threads as well", "+ Threads").on_click(cx.listener(|this, _, _, cx| this.board_step(cx, |s, at, _, _, _| s.press_tile(at, "Threads"))))))
                    .child(div().flex_1()).child(woke_price::maps::count(n, "mod", "mods"))))
            .into_any_element()
    }
    fn listed_row(&mut self, i: usize, at: usize, sel: bool, cx: &mut Context<Self>) -> AnyElement {
        let Some(list) = self.maps.list.clone() else { return div().into_any_element() };
        let Some(m) = list.mods.get(at) else { return div().into_any_element() };
        // The number it goes by has a column of its own; the others stand small under the mod.
        let by = self.maps.picking.as_ref().and_then(|p| match p.sort { Sort::Adds(l) => Some(l), _ => None });
        let rest: Vec<(&'static str, f64)> = m.adds.iter().copied().filter(|a| Some(a.0) != by).collect();
        let rating = list.rating(m, &self.kit.maps.set());
        let state = self.board_edit(|s, a, _, _, _| s.state_of_mod(a, m)).unwrap_or(State::Any);
        let tint = match state { State::Has => Some(UP), State::Not => Some(DOWN), State::Any => None };
        let of = self.rated(&m.key);
        let kind = match (m.prefix, m.desecrated) { (Some(true), true) => "Desecrated Prefix", (Some(true), _) => "Prefix", (Some(false), true) => "Desecrated Suffix", (Some(false), _) => "Suffix", _ => "Map Mod" };
        let mut notes: Vec<String> = vec![];
        if !m.gives.is_empty() { notes.push(format!("Gives {}", m.gives)) }
        let keeps = self.keeps();
        if keeps { notes.push(if rating == Rating::Ok { "[[Right-click]] to rate it".into() } else { format!("Rated {}\n[[Right-click]] to change it", rating_word(rating)) }) }
        div().w_full().pb(px(2.)).child(div().seen(("listed", i)).flex().items_center().gap(px(6.)).pl(px(7.)).pr(px(2.)).py(px(3.)).text_size(MD).line_height(px(17.)).border_l(px(3.)).border_color(edge(rating))
            .map(|d| match tint { Some(t) => d.bg(faint(t, 0.13)), None if sel => d.bg(ACCENT_SOFT), None => d.hover(|s| s.bg(CHIP_GROUND)) })
            .when(keeps, |d| d.on_mouse_down(MouseButton::Right, cx.listener(move |this, e: &MouseDownEvent, _, cx| {
                cx.stop_propagation();
                this.maps.menu = Some(MapMenu::Rate { at: e.position, of: of.clone(), now: rating });
                cx.notify();
            })))
            .child(div().seen(("listed-text", i)).flex_1().min_w_0().tooltip(mod_tip(kind, &m.text, notes)).child(div().text_color(FG).child(m.text.replace('\n', ", ")))
                .when(!rest.is_empty(), |d| d.child(div().flex().flex_wrap().gap_x(px(8.)).text_size(XS).line_height(px(14.)).text_color(DIM)
                    .children(rest.iter().map(|(l, v)| div().flex().items_center().gap(px(3.)).child(self.prop_icon(l, 11.)).child(format!("{}% {}", num(*v), short(l))))))))
            .when_some(by, |d, l| d.child(div().seen(("listed-adds", i)).flex_none().w(px(36.)).text_right().num(MD).map(|d| match m.added(l) { v if v > 0. => d.semibold().text_color(ACCENT).child(format!("{}%", num(v))), _ => d.text_color(FAINT).child("\u{2013}") })))
            .child(self.two_buttons(("listed-set", i), state, cx, move |this, to, cx| this.put_listed(at, to, cx)))).into_any_element()
    }

    /// For off-screen drawing: a step of the box. False: not one of its.
    pub(crate) fn board_steps(&mut self, what: &str, text: &str, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.maps.tablet_facts.is_some() { return self.tablet_steps(what, text, window, cx) }
        let Some(f) = self.maps.board.clone() else { return false };
        let has = |s: &str| s.contains(text);
        let find = || f.own.iter().chain(&f.must).chain(&f.never).find(|r| has(&r.text)).cloned();
        let farm = |f: &Facts| f.farms.iter().find(|b| b.name == text).cloned();
        let at_row = |this: &Panel| this.frame.at.get().origin + gpui::point(px(60.), px(180.));
        match what {
            "has" | "not" | "drop" => {
                let to = match what { "has" => State::Has, "not" => State::Not, _ => State::Any };
                let listed = self.maps.list.as_ref().and_then(|l| l.mods.iter().position(|m| has(&m.text)));
                match (find().and_then(|r| r.pick), listed) { (Some(p), _) => self.move_mod(p, to, cx), (_, Some(i)) => self.put_listed(i, to, cx), _ => self.say(format!("no such mod: {text}"), cx) }
            }
            "bad" | "want" => {
                let key = find().and_then(|r| r.key).or_else(|| self.maps.list.as_ref()?.mods.iter().find(|m| has(&m.text)).map(|m| m.key.clone()));
                match key { Some(k) => { let of = self.rated(&k); self.rate(&of, if what == "bad" { Rating::Deadly } else { Rating::Good }, cx) } None => self.say(format!("no such mod: {text}"), cx) }
            }
            "tile" => if let Some(l) = f.tiles.iter().map(|t| t.label).find(|l| *l == text || board::tile_name(l) == text) { self.board_step(cx, |s, at, _, _, _| s.press_tile(at, l)) },
            "goal" => if let Some(b) = farm(&f) { self.pick_farm(&b.id, cx) },
            "farm-menu" => if let Some(of) = farm(&f) { self.maps.menu = Some(MapMenu::Farm { at: at_row(self), of }) },
            "replace" => if let Some(b) = farm(&f) { self.replace_farm(&b.id, cx) },
            "save" => { self.save_farm(text, 1 + f.farms.len() as u64); self.changed(cx) }
            "unwanted" => self.board_step(cx, |s, at, with, set, _| s.never_unwanted(at, with, set)),
            "sort" => if let Some(s) = Sort::of(self.data.is_poe2()).iter().find(|s| matches!(s, Sort::Adds(l) if short(l) == text) || format!("{s:?}") == text) { self.pick_sort(*s, cx) },
            // `min=Stones 120`, higher than its own too.
            "min" => if let Some((name, n)) = text.rsplit_once(' ') && let Ok(n) = n.parse() && let Some(l) = f.tiles.iter().map(|t| t.label).find(|l| short(l) == name) { self.set_number(super::numbers::NumberBox::Map(l), Some(n), cx) },
            "many" => self.toggle_many(cx),
            "base" => self.board_step(cx, |s, at, _, _, _| s.toggle_base(at)),
            "list" => {
                self.open_picking(window, cx);
                if let Some(t) = Tab::of(self.data.is_poe2()).iter().find(|t| t.label() == text) { self.pick_tab(*t, cx) }
                else if !text.is_empty() && let Some(p) = &self.maps.picking { let field = p.field.clone(); field.update(cx, |f, cx| f.set(text.to_owned(), cx)); self.narrow(true, cx) }
            }
            _ => return false,
        }
        true
    }
}

/// What a farming button's menu says, and does.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum FarmDo { Replace, Rename, Delete, Default_ }
pub(crate) fn farm_menu(b: &Farm) -> Vec<(FarmDo, &'static str)> {
    let mut out = vec![(FarmDo::Replace, "Replace with Current Search")];
    if b.goal.is_none() { out.extend([(FarmDo::Rename, "Rename"), (FarmDo::Delete, "Delete")]) } else if b.changed { out.push((FarmDo::Default_, "Back to Default")) }
    out
}
fn headline(c: &woke_price::maps::check::MapCheck) -> String {
    let n = |r: Rating, one: &str, many: &str| Some(c.rated(r)).filter(|n| *n > 0).map(|n| woke_price::maps::count(n, one, many));
    let unread = Some(c.unknown.len()).filter(|n| *n > 0).map(|n| woke_price::maps::count(n, "mod I couldn't read", "mods I couldn't read"));
    [n(Rating::Deadly, "mod your build can't run", "mods your build can't run"), n(Rating::Warn, "risky mod", "risky mods"), n(Rating::Good, "good mod", "good mods"), unread].into_iter().flatten().collect::<Vec<_>>().join(" \u{b7} ")
}
/// The bar each farming button goes on, by their widths and the room there is.
/// `plus`: the last is the one that saves, which never stands alone.
fn bars_of(wide: &[f32], room: f32, plus: bool) -> Vec<usize> {
    let (mut bar, mut used) = (0, 0f32);
    let mut out: Vec<usize> = wide.iter().map(|&w| {
        if used > 0. && used + w > room { (bar, used) = (bar + 1, 0.) }
        used += w;
        bar
    }).collect();
    if plus && let [.., a, b, c] = &mut out[..] && a == b && b < c { *b = *c }
    out
}
/// Cells of one width, so many to a line; a short last line keeps that width.
fn rows_of(cells: Vec<AnyElement>, wide: usize) -> AnyElement {
    let wide = wide.min(cells.len()).max(1);
    let mut lines: Vec<Vec<AnyElement>> = vec![];
    for c in cells { match lines.last_mut() { Some(l) if l.len() < wide => l.push(c), _ => lines.push(vec![c]) } }
    div().flex().flex_col().gap(px(4.)).children(lines.into_iter().map(|l| { let short = wide - l.len(); div().flex().gap(px(4.)).children(l.into_iter().map(|c| div().flex().flex_1().min_w_0().child(c))).children((0..short).map(|_| div().flex_1().min_w_0())) })).into_any_element()
}
/// The list of every mod, read once a game.
pub(crate) fn catalog(data: &woke_core::GameData, mods: Option<&poe2::WaystoneMods>) -> Option<Arc<Catalog>> {
    Some(Arc::new(if data.is_poe2() { Catalog::poe2(data, mods?) } else { Catalog::poe1(data) }))
}
