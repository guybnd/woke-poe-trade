//! PoE 2's tablets: the mechanic's own mods beside those every tablet can roll, each with how much
//! you want it, and the search made of them or of a few lines picked for once.
use super::bits::*;
use super::side::code;
use super::tablet_looks::{ENCOUNTERS, Encounter, Look, Part, look, tone};
use super::{Filter, MapModsWindow, Now, Tab};
use crate::feature::{Do, List};
use crate::library;
use crate::poe2::{juice, tablet_tip};
use crate::tablets::{Level, Light, Recipe, of_tablets, rolls_on};
use crate::token::{MAX_SEARCH, Search};
use gpui::{AnyElement, App, ClickEvent, Context, Div, FontWeight, HighlightStyle, MouseButton, MouseDownEvent, Rgba, ScrollHandle, SharedString, Stateful, StyledText, Window, div, prelude::*, px};
use std::collections::HashMap;
use std::sync::Arc;
use woke_price::maps::poe2::Family;
use woke_ui::parts::bits::{ghost, icon_button};
use woke_ui::parts::choose::{segmented, segmented_told};
use woke_ui::parts::item::{Named, art};
use woke_ui::parts::look::*;
use woke_ui::parts::on;
use woke_ui::parts::popup::{item, open_menu};
use woke_ui::parts::reach::ByKey as _;
use woke_ui::parts::states::chip_button;
use woke_ui::places::{Placed as _, word};
use woke_ui::text_input::well;
use woke_ui::theme::tick_box;
use woke_ui::widgets::tip;

const MUST: Rgba = c(0xffe2a0);
const BEST: Rgba = c(0x5ec8c0);
const PIC: f32 = 20.;
/// A column is never narrower: on a small window they stand under each other.
const COLUMN: f32 = 290.;

/// A saved search opened again: its mods are changed here, your own levels stay as they are.
/// `was`: as it was opened. `picks`: it was made of picked lines, and is nothing without them.
struct Draft { name: String, recipe: Recipe, was: Recipe, picks: bool }
/// What the levels are in the order of. Another one, and the order is made anew: a mod being rated doesn't jump from under the mouse.
type Shown = (Option<String>, String, Filter, Option<String>);
#[derive(Default)]
pub(super) struct Tablets {
    draft: Option<Draft>,
    picks: Vec<String>, all: bool,
    /// Where a Shift-click starts from.
    last: Option<String>,
    order: Option<(Shown, HashMap<String, Level>)>,
    /// The mods drawn, from the top.
    drawn: Vec<String>,
    /// The search of picks, or of a saved one that's open.
    made: Option<(Recipe, usize, Arc<Search>)>,
    scroll: ScrollHandle,
}
impl Tablets {
    pub(super) fn sort_anew(&mut self) { self.order = None }
    /// One step back out of what is going on here.
    pub(super) fn back_out(&mut self) -> bool {
        if !self.picks.is_empty() { self.clear(); return true }
        // One you changed stays as it is: only its own Close lets go of it.
        if self.draft.as_ref().is_some_and(|d| d.recipe == d.was) { self.draft = None; return true }
        false
    }
    fn clear(&mut self) { self.picks.clear(); self.last = None; self.none_left() }
    fn none_left(&mut self) { if self.picks.is_empty() && self.draft.as_ref().is_some_and(|d| d.picks) { self.draft = None } }
    /// Whether the search on the screen is that of your own levels, which the paste key types.
    pub(super) fn is_own(&self) -> bool { self.draft.is_none() && self.picks.is_empty() }
    fn pick(&mut self, key: &str) { match self.picks.iter().position(|p| p == key) { Some(i) => { self.picks.remove(i); } None => self.picks.push(key.into()) } self.last = Some(key.into()); self.none_left() }
    /// Everything between the last one and this.
    fn pick_to(&mut self, key: &str) {
        let at = |k: &str| self.drawn.iter().position(|d| d == k);
        let (Some(to), Some(from)) = (at(key), self.last.as_deref().and_then(at)) else { return self.pick(key) };
        for k in &self.drawn[from.min(to)..=from.max(to)] { if !self.picks.contains(k) { self.picks.push(k.clone()) } }
    }
}

fn level_ink(l: Level) -> Rgba { match l { Level::Must => MUST, Level::Best => BEST, Level::Good => UP, Level::None => DIM, Level::Care => WARN, Level::Bad => DOWN } }
fn level_box<T: Styled + FluentBuilder>(d: T, l: Level) -> T {
    let ink = level_ink(l);
    d.flex().flex_none().justify_center().w(px(CHIP)).border_1().rounded(px(2.)).body(XS).line_height(px(16.5)).whitespace_nowrap().map(|d| match l {
        Level::Must => d.bg(MUST).border_color(MUST).text_color(c(0x1a1206)).font_weight(FontWeight::BOLD),
        Level::None => d.text_color(DIM).border_color(gpui::transparent_black()),
        _ => d.text_color(ink).border_color(Rgba { a: 0.55, ..ink }).bg(Rgba { a: 0.14, ..ink }),
    })
}
/// A folder's name for it: "Expedition: additional Verisium Remnant".
fn name_of(r: &Recipe, mods: &[Family], taken: &[library::Entry]) -> String {
    let kind = r.kind.as_deref().unwrap_or("Any tablet");
    let words = |k: &str| mods.iter().find(|m| m.key() == k).map(|m| look(m).words).filter(|w| !w.is_empty()).map(str::to_owned);
    let what = if let Some(p) = r.picks.first() { words(p) } else if r.bad { Some("to skip".into()) } else { r.at(mods, Level::Must).into_iter().min_by_key(|m| m.tablets.is_none()).and_then(|m| words(m.key())) };
    let name = format!("{kind}: {}", what.unwrap_or_else(|| if r.light == Light::Best { "Best".into() } else { "Good".into() }));
    let free = |n: &str| !taken.iter().any(|e| e.name.trim().eq_ignore_ascii_case(n));
    if free(&name) { return name }
    (2..).map(|i| format!("{name} {i}")).find(|n| free(n)).unwrap_or(name)
}
/// "2 must", "3 picked".
fn count_of(r: &Recipe) -> String {
    if !r.picks.is_empty() { return format!("{} picked", r.picks.len()) }
    let n = |l: Level| r.levels.iter().filter(|x| x.1 == l).count();
    if r.bad { return format!("{} bad", n(Level::Bad)) }
    [Level::Must, Level::Best, Level::Good].into_iter().map(|l| (n(l), l)).find(|x| x.0 > 0).map_or(String::new(), |(n, l)| format!("{n} {}", l.word().to_lowercase()))
}
fn kind_pic(kind: &str, size: f32) -> AnyElement { art(&Named::new(format!("{kind} Tablet")), size, '\u{f5fd}') }

impl MapModsWindow {
    /// What is on the screen: a saved search that's open, or your own levels; with the lines picked.
    fn recipe(&self, n: &Now) -> Recipe {
        let t = &self.tablets;
        let r = t.draft.as_ref().map_or_else(|| n.own.tablet(), |d| d.recipe.clone());
        Recipe { picks: t.picks.clone(), all: t.all, trim: Some(r.trim.unwrap_or_else(|| n.own.trim("tablet"))), ..r }
    }
    fn tablet_search(&mut self, n: &Now, r: &Recipe, mods: &[Family]) -> Option<Arc<Search>> {
        if self.tablets.is_own() { return n.s.search(List::Tablets).cloned() }
        let at = mods.as_ptr() as usize;
        if let Some((of, was, s)) = &self.tablets.made && of == r && *was == at { return Some(s.clone()) }
        let s = Arc::new(of_tablets(mods, r, r.trim == Some(true)));
        self.tablets.made = Some((r.clone(), at, s.clone()));
        Some(s)
    }
    fn set_level(&mut self, key: &str, to: Level, cx: &mut Context<Self>) {
        match &mut self.tablets.draft { Some(d) => d.recipe.rate(key, to), None => self.feature.act(Do::Level(key.into(), to)) }
        cx.notify();
    }
    /// The type, the switches: in a saved search that's open they are its own.
    fn set_recipe(&mut self, change: impl FnOnce(&mut Recipe), else_do: Do, cx: &mut Context<Self>) {
        match &mut self.tablets.draft { Some(d) => change(&mut d.recipe), None => self.feature.act(else_do) }
        cx.notify();
    }
    /// Ctrl adds a line to the picked ones, Shift all up to it.
    fn press_line(&mut self, key: &str, e: &ClickEvent, cx: &mut Context<Self>) -> bool {
        let m = e.modifiers();
        if m.shift { self.tablets.pick_to(key) } else if m.control { self.tablets.pick(key) } else { return false }
        cx.notify();
        true
    }
    fn level_menu(&self, key: &str, now: Level, e: &MouseDownEvent, cx: &mut Context<Self>) {
        cx.stop_propagation();
        let me = cx.weak_entity();
        let entries = Level::PICK.into_iter().chain([Level::None]).map(|l| {
            let (me, key) = (me.clone(), key.to_owned());
            item(if l == Level::None { "Not rated" } else { l.word() }, on(move |(), _: &mut Window, cx: &mut App| if l != now { let _ = me.update(cx, |this, cx| this.set_level(&key, l, cx)); })).checked(l == now).into()
        }).collect();
        open_menu("rate", entries, e.position, &self.at.popups, cx);
    }
    /// A click makes it the next level, a right-click picks one.
    fn level_chip(&self, id: String, key: &str, now: Level, cx: &mut Context<Self>) -> Stateful<Div> {
        let (press, menu) = (key.to_owned(), key.to_owned());
        level_box(div().placed(SharedString::from(id)), now).cursor_pointer().reach().when(now == Level::None, |d| d.hover(|s| s.border_color(LINE_STRONG).text_color(FG)))
            .child(now.word()).tooltip(tip(format!("{}. Click for the next: Good, Best, Must, Bad, none; right-click to pick.", now.title())))
            .on_click(cx.listener(move |this, e, _, cx| { cx.stop_propagation(); if !this.press_line(&press, e, cx) { this.set_level(&press, now.next(), cx) } }))
            .on_mouse_down(MouseButton::Right, cx.listener(move |this, e, _, cx| this.level_menu(&menu, now, e, cx)))
    }
    fn tablet_row(&self, m: &Family, l: &Look, now: Level, s: &Search, cx: &mut Context<Self>) -> AnyElement {
        let key = m.key().to_owned();
        let picked = self.tablets.picks.contains(&key);
        let ink = tone(m, l);
        let line = juice::tablet_line(m);
        let looks = line.find(l.words).filter(|_| !l.words.is_empty()).map(|i| (i..i + l.words.len(), HighlightStyle { color: Some(ink.into()), ..Default::default() })).into_iter().collect::<Vec<_>>();
        let trimmed = s.dropped.contains(&key);
        let mut t = tablet_tip(m);
        t.notes.push(match s.token(&key) { Some(x) => format!("Searched as \"{x}\""), None if trimmed => "Left out to fit the search".into(), None => "Not in the search".into() });
        t.notes.push("Ctrl-click or Shift-click lines for a search of just those".into());
        let group: SharedString = format!("row-{key}").into();
        let (press, tick) = (key.clone(), key.clone());
        let words: SharedString = line.clone().into();
        let four = Level::PICK.map(|x| {
            let key = key.clone();
            let lit = x == now;
            level_box(div().placed(SharedString::from(format!("{}-{key}", x.word()))), if lit { x } else { Level::None }).when(!lit, |d| d.border_color(LINE_STRONG).bg(PANEL_3).hover(move |s| s.text_color(level_ink(x)).border_color(level_ink(x)))).cursor_pointer().child(x.word())
                .on_click(cx.listener(move |this, e, _, cx| { cx.stop_propagation(); if !this.press_line(&key, e, cx) { this.set_level(&key, if lit { Level::None } else { x }, cx) } }))
        });
        div().placed(SharedString::from(format!("tablet-{key}"))).group(group.clone()).relative().flex().w_full().items_center().gap(px(8.)).min_h(px(27.)).px(px(PAD)).py(px(2.)).border_b_1().border_color(LINE_SOFT)
            .map(|d| if picked { d.bg(ACCENT_SOFT).child(div().absolute().left_0().top_0().bottom_0().w(px(2.)).bg(ACCENT)) } else { d.hover(|s| s.bg(PANEL_2)) })
            .child(self.level_chip(format!("level-{key}"), &key, now, cx))
            .child(div().flex().flex_none().justify_center().w(px(PIC)).when(now == Level::None, |d| d.opacity(0.75)).child(l.pic.draw(PIC)))
            .child(div().id(SharedString::from(format!("words-{key}"))).flex_1().min_w_0().body(MD).line_height(px(17.5)).text_color(if matches!(now, Level::None | Level::Bad) { DIM } else { FG }).children(word(|| words.clone())).child(StyledText::new(line).with_highlights(looks)).tooltip(woke_panel::mod_tip(t.head.clone(), &t.text.join("\n"), t.notes.clone())))
            .when(trimmed, |d| d.child(div().flex_none().body(XS).text_color(WARN).child("trimmed")))
            .child(div().absolute().right(px(PAD)).top_0().bottom_0().flex().items_center().gap(px(3.)).pl(px(10.)).bg(PANEL_2).opacity(0.).group_hover(group, |s| s.opacity(1.))
                .child(div().placed(SharedString::from(format!("pick-{key}"))).flex().items_center().px(px(3.)).cursor_pointer().text_color(if picked { ACCENT } else { DIM }).hover(|s| s.text_color(GOLD_HI)).child(tick_box(picked, px(14.)))
                    .on_click(cx.listener(move |this, e: &ClickEvent, _, cx| { cx.stop_propagation(); if e.modifiers().shift { this.tablets.pick_to(&tick) } else { this.tablets.pick(&tick) } cx.notify() })))
                .children(four))
            .on_click(cx.listener(move |this, e, _, cx| { this.press_line(&press, e, cx); })).into_any_element()
    }
    /// An encounter's two mods on one line: a higher chance, and one for sure.
    fn encounter(&self, e: &Encounter, both: [&Family; 2], r: &Recipe, s: &Search, cx: &mut Context<Self>) -> AnyElement {
        let chips = both.into_iter().enumerate().map(|(i, m)| {
            let (key, now) = (m.key().to_owned(), r.level(m.key()));
            let picked = self.tablets.picks.contains(&key);
            let words = if i == 0 { m.rolls.first().map_or("chance".into(), |x| format!("{}-{}% chance", x.0, x.1)) } else { "1 extra".into() };
            let ink = level_ink(now);
            let mut t = tablet_tip(m);
            t.notes.push(format!("{}. Click for the next level, right-click to pick, Ctrl-click for a search of a few", now.title()));
            if let Some(x) = s.token(&key) { t.notes.push(format!("Searched as \"{x}\"")) }
            let (press, menu) = (key.clone(), key.clone());
            div().placed(SharedString::from(format!("tablet-{key}"))).flex().flex_none().justify_center().gap(px(4.)).min_w(woke_ui::look::wide(if i == 0 { 96. } else { 50. })).px(px(6.)).border_1().rounded(px(2.)).body(XS).line_height(px(17.)).whitespace_nowrap().cursor_pointer().reach()
                .map(|d| match now { Level::None => d.text_color(DIM).border_color(LINE).bg(PANEL_2).hover(|s| s.text_color(FG).border_color(LINE_STRONG)), Level::Must => d.text_color(c(0x1a1206)).bg(MUST).border_color(MUST), _ => d.text_color(ink).border_color(Rgba { a: 0.55, ..ink }).bg(Rgba { a: 0.14, ..ink }) })
                .when(picked, |d| d.border_color(GOLD_HI).border_b_2()).when(now != Level::None, |d| d.child(div().font_weight(FontWeight::BOLD).child(now.word()))).child(words)
                .tooltip(woke_panel::mod_tip(t.head.clone(), &t.text.join("\n"), t.notes.clone()))
                .on_click(cx.listener(move |this, e, _, cx| { cx.stop_propagation(); if !this.press_line(&press, e, cx) { this.set_level(&press, now.next(), cx) } }))
                .on_mouse_down(MouseButton::Right, cx.listener(move |this, e, _, cx| this.level_menu(&menu, now, e, cx)))
        }).collect::<Vec<_>>();
        div().flex().w_full().items_center().gap(px(6.)).min_h(px(26.)).px(px(PAD)).border_b_1().border_color(LINE_SOFT).child(div().flex().flex_none().justify_center().w(px(PIC)).child(e.pic.draw(PIC))).child(div().flex_1().min_w_0().truncate().text_color(DIM).child(e.name)).children(chips).into_any_element()
    }
    fn heading(pic: Option<AnyElement>, words: &str, n: usize, ink: Rgba) -> AnyElement {
        div().flex().items_center().gap(px(7.)).px(px(PAD)).pt(px(8.)).pb(px(3.)).children(pic).child(group(words.to_owned()).text_color(ink)).child(div().num(XS).text_color(FAINT).child(n.to_string())).into_any_element()
    }

    pub(super) fn tablets(&mut self, n: &Now, w: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let Some(book) = n.s.book.clone().filter(|_| n.s.search(List::Tablets).is_some()) else { return waiting(n.s.failed || n.s.book.is_some(), "the tablet mods", &n.tell).into_any_element() };
        let Some(mods) = book.two().and_then(|b| b.mods.as_ref()).map(|m| &m.tablet.mods) else { return waiting(true, "the tablet mods", &n.tell).into_any_element() };
        let r = self.recipe(n);
        let Some(s) = self.tablet_search(n, &r, mods) else { return div().into_any_element() };
        if self.filter != Filter::All && (self.filter != Filter::Trimmed || s.dropped.is_empty()) { self.filter = Filter::All }
        let typed = self.find.read(cx).text().trim().to_lowercase();
        let shown: Shown = (r.kind.clone(), typed.clone(), self.filter, self.tablets.draft.as_ref().map(|d| d.name.clone()));
        if self.tablets.order.as_ref().is_none_or(|o| o.0 != shown) { self.tablets.order = Some((shown, r.levels.iter().cloned().collect())) }

        let mut kinds: Vec<&String> = mods.iter().filter_map(|m| m.tablets.as_ref()).flatten().collect();
        kinds.sort();
        kinds.dedup();
        let chips: Vec<_> = std::iter::once(None).chain(kinds.iter().copied().map(Some)).map(|kind| {
            let to = kind.cloned();
            chip_button(SharedString::from(format!("type-{}", kind.map_or("All", String::as_str))), r.kind.as_ref() == kind).children(kind.map(|k| kind_pic(k, 16.))).child(kind.cloned().unwrap_or_else(|| "All".into()))
                .tooltip(tip(kind.map_or_else(|| "Mods on every tablet type".into(), |k| format!("Mods that roll on a {k} Tablet. The search is made of these alone")))).on_click(cx.listener(move |this, _, _, cx| {
                    this.tablets.clear();
                    this.set_recipe(|r| r.kind = to.clone(), Do::Tablet(to.clone()), cx);
                }))
        }).collect();
        let filters = if s.dropped.is_empty() { vec![] } else { vec![(Filter::All, "All".into()), (Filter::Trimmed, format!("Trimmed {}", s.dropped.len()).into())] };
        let top = div().flex().flex_col().flex_none().gap(px(6.)).px(px(PAD)).py(px(8.)).border_b_1().border_color(LINE).child(self.finder("Find a tablet mod".into(), filters, w, cx)).child(div().flex().flex_wrap().w_full().items_center().gap(px(4.)).children(chips));

        let fits = |m: &&Family| rolls_on(m, r.kind.as_deref()) && (typed.is_empty() || m.lines.join(" ").to_lowercase().contains(&typed)) && (self.filter != Filter::Trimmed || s.dropped.iter().any(|d| d == m.key()));
        let order = |m: &Family| self.tablets.order.as_ref().and_then(|o| o.1.get(m.key()).copied()).unwrap_or_default();
        let mut drawn: Vec<String> = vec![];
        let mut part = |this: &Self, all: Vec<&Family>, pic: Option<AnyElement>, words: &str, ink: Rgba, cx: &mut Context<Self>| -> Vec<AnyElement> {
            if all.is_empty() { return vec![] }
            let mut all: Vec<(&Family, Look)> = all.into_iter().map(|m| (m, look(m))).collect();
            // Among those of one level the starter set goes first, as it's listed.
            all.sort_by_key(|(m, _)| (order(m), woke_price::maps::settings::HIGH_VALUE.iter().position(|k| *k == m.key()).unwrap_or(usize::MAX)));
            drawn.extend(all.iter().map(|m| m.0.key().to_owned()));
            std::iter::once(Self::heading(pic, words, all.len(), ink)).chain(all.iter().map(|(m, l)| this.tablet_row(m, l, r.level(m.key()), &s, cx))).collect()
        };
        let mut left = vec![];
        for k in kinds.iter().filter(|k| r.kind.as_ref().is_none_or(|x| x == **k)) {
            let own: Vec<&Family> = mods.iter().filter(|m| m.tablets.as_ref().is_some_and(|t| t.contains(*k))).filter(fits).collect();
            left.extend(part(self, own, Some(kind_pic(k, PIC)), k, super::tablet_looks::mechanic(k), cx));
        }
        let mut right = vec![];
        for (p, words, ink) in [(Part::Loot, "Loot", GOLD_HI), (Part::Monsters, "Monsters", super::tablet_looks::MONSTERS)] {
            let any: Vec<&Family> = mods.iter().filter(|m| m.tablets.is_none() && look(m).part == p && !ENCOUNTERS.iter().any(|e| e.chance == m.key() || e.extra == m.key())).filter(fits).collect();
            right.extend(part(self, any, None, words, ink, cx));
        }
        let find = |k: &str| mods.iter().find(|m| m.key() == k);
        let pairs: Vec<(&Encounter, [&Family; 2])> = ENCOUNTERS.iter().filter_map(|e| Some((e, [find(e.chance)?, find(e.extra)?]))).filter(|(_, b)| b.iter().any(fits)).collect();
        if !pairs.is_empty() {
            right.push(Self::heading(None, "Encounters", pairs.len(), DIM));
            drawn.extend(pairs.iter().flat_map(|p| p.1).map(|m| m.key().to_owned()));
            right.extend(pairs.into_iter().map(|(e, both)| self.encounter(e, both, &r, &s, cx)));
        }
        let col = div().flex().flex_col().flex_1().min_h_0().child(top);
        self.tablets.drawn = drawn;
        if left.is_empty() && right.is_empty() { return col.child(self.none_here(cx)).into_any_element() }
        // Alone it has the whole width.
        let column = |all: Vec<AnyElement>| div().flex().flex_col().flex_1().min_w(woke_ui::look::wide(COLUMN)).children(all);
        let columns = [left, right].into_iter().filter(|c| !c.is_empty()).map(column);
        col.child(div().placed("tablet-mods").flex_1().min_h_0().overflow_y_scroll().track_scroll(&self.tablets.scroll).child(div().flex().flex_wrap().items_start().w_full().pb(px(8.)).children(columns))).into_any_element()
    }

    // ---- beside them ----

    pub(super) fn tablets_side(&mut self, n: &Now, w: &mut Window, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let Some(book) = n.s.book.clone() else { return vec![] };
        let Some(mods) = book.two().and_then(|b| b.mods.as_ref()).map(|m| &m.tablet.mods) else { return vec![] };
        let r = self.recipe(n);
        let Some(s) = self.tablet_search(n, &r, mods) else { return vec![] };
        self.keep_saving(&s, "Tablets");
        let me = cx.weak_entity();
        let picking = !r.picks.is_empty();
        let head = div().flex().flex_col().items_start().gap(px(6.)).child(group("Stash search"))
            .children(self.tablets.draft.as_ref().map(|d| div().placed("open-search").flex().w_full().items_center().gap(px(6.)).px(px(8.)).py(px(4.)).rounded(px(2.)).border_1().border_color(ACCENT).bg(ACCENT_SOFT).body(SM)
                .child(icon('\u{f304}', XS).text_color(ACCENT)).child(div().flex_1().min_w_0().truncate().child(d.name.clone())).child(ghost("close-search").child("Close").tooltip(tip("Back to your own levels, which stayed as they were")).on_click(cx.listener(|this, _, _, cx| { this.tablets.draft = None; this.tablets.clear(); cx.notify() })))));
        let head = if picking {
            head.child(div().placed("picked").flex().w_full().items_center().gap(px(8.)).body(MD).child(div().text_color(GOLD_HI).child(format!("{} picked", r.picks.len()))).child(div().flex_1()).child(ghost("clear-picks").child("Clear").tooltip(tip("Back to the search of your levels")).on_click(cx.listener(|this, _, _, cx| { this.tablets.clear(); cx.notify() }))))
                .child(segmented_told("any-all", r.all, &[(false, "Any of them", "One of the picked mods is enough"), (true, "All of them", "Only tablets with every picked mod")], on(move |to: bool, _: &mut Window, cx: &mut App| { let _ = me.update(cx, |this, cx| { this.tablets.all = to; cx.notify() }); })))
        } else {
            let to_light = me.clone();
            let head = head.child(segmented("highlight", r.bad, &[(false, "Tablets to use", None, GOLD_HI), (true, "Tablets to skip", None, GOLD_HI)], on(move |to: bool, _: &mut Window, cx: &mut App| { let _ = me.update(cx, |this, cx| this.set_recipe(|r| r.bad = to, Do::Bad(List::Tablets, to), cx)); })));
            if r.bad { head } else {
                head.child(div().flex().items_center().gap(px(8.)).body(SM).text_color(DIM).child("Light up").child(segmented_told("light", r.light, &[
                    (Light::Must, "Must", "Tablets with every Must, whatever else they have"), (Light::Best, "Best", "Tablets with every Must and at least one Best"), (Light::Good, "Good", "Tablets with every Must and at least one Best or Good"),
                ], on(move |to: Light, _: &mut Window, cx: &mut App| { let _ = to_light.update(cx, |this, cx| this.set_recipe(|r| r.light = to, Do::Light(to), cx)); }))))
            }
        };
        let none = if r.bad { "Rate a mod Bad to find tablets to skip" } else if r.light == Light::Must { "No mod is set to Must yet" } else if r.light == Light::Best { "No mod is set to Must or Best yet" } else { "Rate mods to build a search" };
        let folder = library::within(&n.s.settings, true, "Tablets");
        let name = self.tablets.draft.as_ref().filter(|d| d.picks == picking).map_or_else(|| name_of(&r, mods, &folder), |d| d.name.clone());
        // Lines you picked are never left out.
        let trim = r.trim.filter(|_| !picking);
        let card = part(true).child(head).child(self.search_text(&s, none)).children(self.problems(&s, cx))
            .children(r.too_much(mods).map(|t| div().placed("too-much").flex().items_start().gap(px(6.)).body(SM).text_color(WARN).child(warn()).child(div().flex_1().min_w_0().child(t))))
            .child(if self.saving.is_some() { self.save_box(n, w, cx).into_any_element() } else { self.actions(n, List::Tablets, &s, trim, name, "Tablets", cx).into_any_element() });
        std::iter::once(card).chain(self.kept_searches(n, folder, cx)).map(|d| d.flex_none().into_any_element()).collect()
    }
    /// The Regex library's Tablets folder: a press pastes one, the pen opens it with its mods.
    fn kept_searches(&self, n: &Now, all: Vec<library::Entry>, cx: &mut Context<Self>) -> Option<Div> {
        if all.is_empty() || !library::is_on(&n.s.settings) { return None }
        let rows = all.into_iter().enumerate().map(|(i, e)| {
            let made: Option<Recipe> = serde_json::from_value(n.own.raw["poe2"]["tablet"]["made"][e.text.trim()].clone()).ok();
            let (tell, text) = (n.tell.clone(), e.text.clone());
            let pic = made.as_ref().and_then(|m| m.kind.as_ref()).map_or_else(|| div().flex().flex_none().justify_center().w(px(16.)).text_color(DIM).child(icon('\u{f02e}', XS)).into_any_element(), |k| kind_pic(k, 16.));
            div().placed(("kept", i)).flex().w_full().items_center().gap(px(7.)).min_h(px(25.)).px(px(4.)).border_b_1().border_color(LINE_SOFT).cursor_pointer().reach_row().hover(|s| s.bg(PANEL_2)).body(SM)
                .child(pic).child(div().flex_1().min_w_0().truncate().child(e.name.clone())).children(made.as_ref().map(|m| div().flex_none().body(XS).text_color(FAINT).child(count_of(m))))
                .tooltip(tip(format!("Paste in stash: {}{}", e.text, if made.is_none() { "\nSaved without its mods, so it can't be opened here" } else { "" })))
                .children(made.map(|m| icon_button(("open-kept", i), '\u{f304}', "Open it with its mods, to change them. Your own levels stay").on_click(cx.listener(move |this, _, _, cx| { cx.stop_propagation(); this.open_kept(&e.name, m.clone(), cx) }))))
                .on_click(move |_, _, _| tell(Do::Paste(text.clone())))
        }).collect::<Vec<_>>();
        Some(part(false).child(group("Saved")).child(div().placed("kept-searches").flex().flex_col().children(rows)))
    }
    fn open_kept(&mut self, name: &str, mut r: Recipe, cx: &mut Context<Self>) {
        let t = &mut self.tablets;
        (t.picks, t.all, t.last, t.order) = (std::mem::take(&mut r.picks), r.all, None, None);
        // A search of a few lines has no levels of its own.
        if !t.picks.is_empty() && let Some(n) = self.now() { r.levels = n.own.tablet().levels }
        self.tablets.draft = Some(Draft { name: name.into(), was: r.clone(), recipe: r, picks: !self.tablets.picks.is_empty() });
        self.saving = None;
        self.list_all("", cx);
    }
    pub(super) fn set_trim(&mut self, list: List, to: bool, cx: &mut Context<Self>) {
        if list == List::Tablets { self.set_recipe(|r| r.trim = Some(to), Do::Trim(list, to), cx) } else { self.feature.act(Do::Trim(list, to)) }
    }
    /// What the search being saved was made of.
    pub(super) fn made_of(&self, n: &Now) -> Option<serde_json::Value> {
        let book = n.s.book.clone()?;
        let r = self.recipe(n).kept(&book.two()?.mods.as_ref()?.tablet.mods);
        serde_json::to_value(r).ok()
    }
    /// It's saved: back to your own levels.
    pub(super) fn let_go(&mut self) { self.tablets.draft = None; self.tablets.clear() }
    /// The search in its box, with how long it is.
    pub(super) fn search_text(&self, s: &Search, none: &str) -> Div {
        let tone = if s.too_long { DOWN } else { UP };
        let long = s.len();
        let bar = div().flex().items_center().gap(px(8.)).num(XS).child(meter(long as f32 / MAX_SEARCH as f32, 3., tone))
            .child(div().id("length").flex_none().text_color(if s.too_long { DOWN } else { DIM }).child(format!("{long}/{MAX_SEARCH}")).tooltip(tip(format!("{long} of the {MAX_SEARCH} characters the stash search box takes"))));
        div().flex().flex_col().child(well(false).placed("stash-search").flex().flex_col().gap(px(5.)).px(px(8.)).pt(px(6.)).pb(px(4.)).when(s.too_long, |d| d.border_color(Rgba { a: 0.6, ..DOWN })).child(code(&s.text, none)).child(bar))
    }
    pub(super) fn on_tablets(&self, n: &Now) -> bool { self.tab(&n.own) == Tab::Mods(List::Tablets) }
}
