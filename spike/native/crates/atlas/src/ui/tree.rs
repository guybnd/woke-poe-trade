//! The atlas tree of a strategy (AtlasTree.vue): click to take, again to refund, a menu for those
//! with a type to pick; step back through the plan; light mechanics. The tree itself is the
//! builds window's board.
use super::bits::{Cut, node_tip};
use crate::feature::{Atlas, Do, Shown};
use crate::loadout::warnings;
use crate::model::Model;
use crate::plan::{Mark, Mechanic, Plan, lit, marks, mechanics};
use crate::strategies::{Edit, Library, Strategy};
use crate::tree::same;
use gpui::{Animation, AnimationExt as _, AnyElement, App, Context, Div, Entity, EventEmitter, FontWeight, IntoElement, KeyDownEvent, Pixels, Point, Render, RenderImage, ScrollHandle, Stateful, Task, Window, div, prelude::*, px, relative};
use std::collections::{HashSet, VecDeque};
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;
use woke_base::text::trim;
use woke_builds::map::Map;
use woke_builds::passives::{Area, Node, fit_box};
use woke_builds::ui::board::{Board, Did, Ring};
use woke_builds::paint::Kept;
use woke_feature::Handle;
use woke_ui::look::tall;
use woke_ui::parts::bits::{NONE, ghost, icon_button};
use woke_ui::parts::look::*;
use woke_ui::parts::on;
use woke_ui::parts::passive;
use woke_ui::parts::popup::{Entry, Popups, item, open_menu};
use woke_ui::parts::reach::ByKey as _;
use woke_ui::parts::search::search;
use woke_ui::parts::slider::{HANDLE, Range, slider};
use woke_ui::parts::states::{Tone, banner};
use woke_ui::places::Placed as _;
use woke_ui::text_input::{Field, FieldEvent, well};
use woke_ui::widgets::{button, tip};

const COPIED: Duration = Duration::from_millis(1200);
/// The furthest and the closest.
const ZOOM: (f64, f64) = (0.02, 0.7);
/// Fewer than this fit the whole tree: a lone point in the middle says nothing.
const FEW: usize = 5;

pub struct TreeView {
    feature: Handle<Atlas>,
    pub id: i64,
    popups: Entity<Popups>,
    art: Arc<Kept>,
    model: Option<Arc<Model>>,
    plan: Plan,
    /// Goes up with each change of the plan.
    rev: u32,
    marks: Rc<Vec<Mark>>,
    mechanics: Rc<Vec<Mechanic>>,
    warnings: Vec<String>,
    /// The link as the settings last had it, and those sent there since.
    seen: String,
    sent: VecDeque<String>,
    /// So many of its points are shown; none: all.
    points: Option<usize>,
    /// The plan's change, the points and the passive under the mouse the map is of.
    map: Option<(u32, usize, Option<u64>)>,
    board: Entity<Board>,
    query: Entity<Field>,
    hits: (String, Vec<u64>),
    /// Of what the mouse is on in the loadout.
    pointed: Vec<u64>,
    /// The mechanic under the mouse.
    preview: Option<String>,
    icons: Cut<String>,
    scroll: ScrollHandle,
    save_as: Option<Entity<Field>>,
    copied: Option<Task<()>>,
}
/// Its X.
pub struct Closed;
impl EventEmitter<Closed> for TreeView {}

/// What fits the window: what's taken, or all of it while that is next to nothing.
fn area(m: &Model, order: &[u64]) -> Area {
    let taken = order.iter().chain([&m.start]).filter_map(|id| m.node(*id));
    let few = order.len() + 1 < FEW;
    (if few { fit_box(m.p.nodes.values(), 300.) } else { fit_box(taken, 900.) }).unwrap_or(Area { x: -7000., y: -14000., w: 14000., h: 14000. })
}

impl TreeView {
    pub fn new(feature: Handle<Atlas>, id: i64, popups: Entity<Popups>, art: Arc<Kept>, w: &mut Window, cx: &mut Context<Self>) -> TreeView {
        woke_window::follow(&feature, cx);
        let query = cx.new(|cx| Field::new("Find a passive", w, cx));
        cx.subscribe(&query, |this: &mut Self, _, e, cx| if matches!(e, FieldEvent::Changed) { this.find(cx); cx.notify() }).detach();
        let me = cx.weak_entity();
        let board = cx.new(|cx| Board::new(ZOOM, true, art.clone(), Rc::new(move |d, n, cx| match me.upgrade() { Some(t) => t.read(cx).dress(d, n), None => d.into_any_element() }), cx));
        cx.subscribe(&board, |this, _, e: &Did, cx| match e { Did::Hovered => cx.notify(), Did::Clicked(n, at) => this.clicked(&n.clone(), *at, cx) }).detach();
        cx.on_release(|this, cx| this.icons.let_go(cx)).detach();
        TreeView {
            art, feature, id, popups, model: None, plan: Plan::default(), rev: 0, marks: Rc::default(), mechanics: Rc::default(), warnings: vec![], seen: String::new(), sent: VecDeque::new(), points: None, map: None, board, query, hits: Default::default(), pointed: vec![], preview: None, icons: Cut::default(), scroll: ScrollHandle::new(), save_as: None, copied: None,
        }
    }
    /// The strategy as it is now. What this window sent there itself comes back later, and is no news.
    fn hear(&mut self, l: &Library, s: &Strategy, m: &Arc<Model>, cx: &mut Context<Self>) {
        let url = l.tree_of(s);
        let other = self.model.as_ref().is_none_or(|o| !Arc::ptr_eq(o, m));
        if self.model.is_none() { self.points = l.points_of(self.id) }
        let mut read = other;
        if url != self.seen {
            self.seen = url.into();
            match self.sent.iter().position(|u| same(u, url)) {
                Some(i) => { self.sent.drain(..=i); }
                None => { self.sent.clear(); if !other { self.whole() } read = true }
            }
        }
        if !read { return }
        // Another tree's data can come while a change is on its way there.
        self.plan = Plan::read(m, self.sent.back().unwrap_or(&self.seen));
        self.model = Some(m.clone());
        self.board.update(cx, |b, cx| { b.let_go(cx); b.refit() });
        self.counted();
        self.find(cx);
    }
    fn counted(&mut self) {
        let Some(m) = &self.model else { return };
        self.rev += 1;
        (self.marks, self.mechanics) = (Rc::new(marks(m, &self.plan.now.order)), Rc::new(mechanics(m, &self.plan.now.order)));
    }
    /// All of its points again.
    fn whole(&mut self) { if self.points.take().is_some() { self.feature.act(Do::Edit(Edit::Points(self.id, None))) } }
    fn changed(&mut self, cx: &mut Context<Self>) {
        self.whole();
        self.counted();
        let link = self.plan.link();
        self.sent.push_back(link.clone());
        self.feature.act(Do::Edit(Edit::Draft(self.id, link)));
        cx.notify()
    }
    fn at(&self) -> usize { self.points.unwrap_or(usize::MAX).min(self.plan.now.order.len()) }
    fn stepping(&self) -> bool { self.at() < self.plan.now.order.len() }
    fn slide(&mut self, n: usize, cx: &mut Context<Self>) {
        let to = (n < self.plan.now.order.len()).then_some(n);
        if to != self.points { self.points = to; self.feature.act(Do::Edit(Edit::Points(self.id, to))) }
        cx.notify()
    }
    fn undo(&mut self, back: bool, cx: &mut Context<Self>) { if if back { self.plan.undo() } else { self.plan.redo() } { self.changed(cx) } }
    fn find(&mut self, cx: &mut Context<Self>) {
        let typed = trim(self.query.read(cx).text()).to_lowercase();
        let has = |t: &str| t.to_lowercase().contains(&typed);
        let hits = match &self.model {
            Some(m) if typed.chars().count() >= 2 => m.p.nodes.values().filter(|n| m.takes(n.id) && (has(&n.name) || n.stats.iter().any(|s| has(s)) || m.variants.get(&n.id).is_some_and(|v| v.iter().any(|v| has(&v.text))))).map(|n| n.id).collect(),
            _ => vec![],
        };
        self.hits = (typed, hits);
    }
    pub fn point_at(&mut self, ids: Vec<u64>, cx: &mut Context<Self>) { if ids != self.pointed { self.pointed = ids; cx.notify() } }
    pub fn look_at(&mut self, id: u64, cx: &mut Context<Self>) { self.board.update(cx, |b, cx| b.look_at(id, cx)) }
    /// Escape.
    pub fn back_out(&mut self, cx: &mut Context<Self>) -> bool {
        let out = self.save_as.take().is_some();
        if out { cx.notify() }
        out
    }
    fn clicked(&mut self, n: &Arc<Node>, at: Point<Pixels>, cx: &mut Context<Self>) {
        let Some(m) = self.model.clone().filter(|m| m.takes(n.id) && self.plan.unreadable.is_none()) else { return };
        // A click into a tree that's shown in part would change what isn't seen.
        if self.stepping() { self.whole(); return cx.notify() }
        let (id, has) = (n.id, self.plan.has(n.id));
        let far = if has { 0 } else { m.way(&self.plan.now.order, id).len() };
        if !has && far == 0 { return }
        let Some(types) = m.variants.get(&id) else {
            if if has { self.plan.refund(&m, id) } else { self.plan.take(&m, id, None) } { self.changed(cx) }
            return
        };
        let me = cx.weak_entity();
        let does = |f: fn(&mut TreeView, &Model, u64, u64) -> bool, effect: u64| { let (me, m) = (me.clone(), m.clone()); on(move |(), _: &mut Window, cx: &mut App| { let _ = me.update(cx, |t, cx| if f(t, &m, id, effect) { t.changed(cx) }); }) };
        let picked = self.plan.now.picks.get(&id).filter(|_| has).copied();
        let title = if has { format!("{}: change the type", n.name) } else { format!("{}: pick a type ({})", n.name, super::bits::plural(far, "point")) };
        let mut all = vec![Entry::Head(title.into())];
        all.extend(types.iter().map(|v| item(v.text.clone(), does(|t, m, id, e| if t.plan.has(id) { t.plan.now.picks.get(&id) != Some(&e) && t.plan.pick(id, e) } else { t.plan.take(m, id, Some(e)) }, v.effect)).title(v.text.clone()).checked(picked == Some(v.effect)).into()));
        if has { all.extend([Entry::Line, item("Refund", does(|t, m, id, _| t.plan.refund(m, id), 0)).sign('\u{f0e2}').into()]) }
        open_menu("atlas-type", all, at, &self.popups, cx)
    }
    fn dress(&self, d: Stateful<Div>, n: &Arc<Node>) -> AnyElement {
        let Some(m) = &self.model else { return d.into_any_element() };
        let points = |n: usize| super::bits::plural(n, "point");
        let typed = m.variants.contains_key(&n.id);
        let picked = m.variant(n.id, self.plan.now.picks.get(&n.id).copied()).map(|v| v.text.as_str());
        let says = if !m.takes(n.id) { None } else if self.stepping() {
            Some(self.plan.now.order.iter().position(|o| *o == n.id).map_or("Click to show the whole plan".into(), |i| format!("Point {} of the plan{}. Click to show the whole plan", i + 1, if i >= self.at() { ", still to take" } else { "" })))
        } else if self.plan.has(n.id) { Some(if typed { format!("Type: {}. Click to change or refund", picked.unwrap_or("none picked")) } else { "Taken. Click to refund".into() }) }
        else { match m.way(&self.plan.now.order, n.id).len() { 0 => Some("Out of reach".into()), far => Some(format!("Click to {}: {}", if typed { "pick a type" } else { "take" }, points(far))) } };
        let note = [m.mechanic.get(&n.id).map(|m| m.to_string()), says.filter(|_| self.plan.unreadable.is_none())].into_iter().flatten().collect::<Vec<_>>().join(" · ");
        d.cursor(woke_ui::cursors::ROW).tooltip_show_delay(std::time::Duration::ZERO).tooltip(passive::tip(false, node_tip(n, picked, note))).into_any_element()
    }
    /// The tree as it is after `at` points, with the way to the passive under the mouse.
    fn draw(&mut self, at: usize, cx: &mut Context<Self>) {
        let Some(m) = &self.model else { return };
        let order = &self.plan.now.order;
        let over = self.board.read(cx).hovered().map(|n| n.id).filter(|id| at == order.len() && self.plan.unreadable.is_none() && m.takes(*id) && !order.contains(id));
        let now = (self.rev, at, over);
        if self.map == Some(now) { return }
        let from: HashSet<u64> = order[..at].iter().copied().chain([m.start]).collect();
        let to = from.iter().copied().chain(over.into_iter().flat_map(|id| m.way(order, id))).collect();
        let map = Arc::new(Map::plain(&m.p, from, to, 0x7fb5d6));
        // Fitting it shows the whole plan, however far it's stepped back.
        let area = area(m, order);
        self.board.update(cx, |b, cx| b.show(map, area, None, cx));
        self.map = Some(now);
    }
    fn rings(&self, l: &[String], at: usize) -> Vec<Ring> {
        let Some(m) = &self.model else { return vec![] };
        let ring = |id: u64, ink: gpui::Rgba, grow: f64, width: f32| Ring { id, ink, grow, width, dashed: false };
        let order = &self.plan.now.order;
        let shown = self.lit(l);
        let of = |n: &str| gpui::rgb(lit(&shown, n));
        let mechs = m.mechanic.iter().filter(|(_, n)| shown.iter().any(|s| s == &***n)).map(|(id, n)| ring(*id, of(n), 2., 2.5));
        let later = order[at..].iter().map(|id| Ring { dashed: true, ..ring(*id, gpui::Rgba { a: 0.55, ..ACCENT }, 1., 1.5) });
        let typed = order[..at].iter().filter(|id| m.variants.contains_key(id)).map(|id| ring(*id, ACCENT, 1., 1.5));
        mechs.chain(later).chain(typed).chain(self.hits.1.iter().map(|id| ring(*id, INFO, 3., 2.5))).chain(self.pointed.iter().map(|id| ring(*id, FG, 4., 2.5))).collect()
    }
    /// Those switched on, and the one under the mouse.
    fn lit(&self, l: &[String]) -> Vec<String> { l.iter().cloned().chain(self.preview.clone().filter(|p| !l.contains(p))).collect() }
    fn save_as(&mut self, cx: &mut Context<Self>) {
        let Some(name) = self.save_as.as_ref().map(|f| trim(f.read(cx).text()).to_string()).filter(|n| !n.is_empty()) else { return };
        self.save_as = None;
        self.feature.act(Do::SaveAs(self.id, name));
        cx.notify()
    }
    fn ask_name(&mut self, shown: &str, w: &mut Window, cx: &mut Context<Self>) {
        let field = cx.new(|cx| { let mut f = Field::new("New strategy name", w, cx); f.set(format!("{shown} (new)"), cx); f.select_all_text(cx); f });
        cx.subscribe(&field, |this: &mut Self, _, e, cx| match e { FieldEvent::Submit => this.save_as(cx), FieldEvent::Changed => cx.notify(), _ => {} }).detach();
        w.focus(&gpui::Focusable::focus_handle(field.read(cx), cx), cx);
        self.save_as = Some(field);
        cx.notify()
    }
    fn copy(&mut self, link: String, cx: &mut Context<Self>) {
        if !woke_ui::copy(link, cx) { return self.feature.act(Do::Say(woke_ui::NOT_COPIED.into())) }
        self.copied = Some(cx.spawn(async move |this, cx| { cx.background_executor().timer(COPIED).await; let _ = this.update(cx, |this, cx| { this.copied = None; cx.notify() }); }));
        cx.notify()
    }
    fn key(&mut self, e: &KeyDownEvent, dirty: bool, cx: &mut Context<Self>) {
        let k = &e.keystroke;
        if !k.modifiers.control || k.modifiers.alt { return }
        match (k.key.as_str(), k.modifiers.shift) {
            ("z", false) => self.undo(true, cx),
            ("y", _) | ("z", true) => self.undo(false, cx),
            ("s", _) => if dirty { self.feature.act(Do::Edit(Edit::Save(self.id))) },
            _ => return,
        }
        cx.stop_propagation()
    }

    // ---- drawing ----

    fn head(&self, dirty: bool, l: &Library, name: &str, cx: &mut Context<Self>) -> Div {
        let (name, open, feature) = (name.to_string(), !l.mechanics_hidden, self.feature.clone());
        let step = |id: &'static str, sign: char, says: &'static str, can: bool, back: bool| icon_button(id, sign, says).when(!can, |d| d.opacity(0.35).cursor_default()).on_click(cx.listener(move |this, _, _, cx| this.undo(back, cx)));
        div().flex().flex_none().items_center().gap(px(2.)).h(px(32.)).pl(px(12.)).pr(px(8.)).border_b_1().border_color(LINE).child(div().min_w_0().truncate().label(LG).text_color(GOLD).child("Atlas tree")).child(div().flex_1())
            .children(dirty.then(|| icon_button("save-as", '\u{f24d}', "Save as a new strategy, leaving this one as it was").on_click(cx.listener(move |this, _, w, cx| this.ask_name(&name, w, cx)))))
            .child(icon_button("mechanics", '\u{f03a}', "Mechanics: light a mechanic's passives").when(open, |d| d.text_color(ACCENT)).on_click(move |_, _, _| feature.act(Do::Edit(Edit::HideMechanics(open)))))
            .child(step("tree-undo", '\u{f0e2}', "Undo (Ctrl + Z)", self.plan.can_undo(), true)).child(step("tree-redo", '\u{f01e}', "Redo (Ctrl + Y)", self.plan.can_redo(), false))
            .child(icon_button("tree-fit", '\u{f78c}', "Fit the allocated part (or double-click the tree)").on_click(cx.listener(|this, _, _, cx| this.board.update(cx, |b, cx| b.fit(cx)))))
            .child(icon_button("tree-close", '\u{f00d}', "Hide the tree").on_click(cx.listener(|_, _, _, cx| cx.emit(Closed))))
    }
    /// How far it's shown now, and the row that says and sets it.
    fn steps(&self, points: usize, w: &mut Window, cx: &mut Context<Self>) -> (usize, Div, Option<Stateful<Div>>) {
        let long = self.plan.now.order.len();
        let row = div().flex().flex_none().items_center().gap(px(12.));
        let (mut at, mut track) = (self.at(), None);
        if long > 1 || self.stepping() {
            let me = cx.weak_entity();
            let set = on(move |n: f64, _: &mut Window, cx: &mut App| { let _ = me.update(cx, |t, cx| t.slide(n as usize, cx)); });
            let (now, el) = slider(("steps", self.id as u64), at as f64, Range { min: 0., max: long.max(1) as f64, step: 1. }, false, set, w, cx);
            at = (now as usize).min(long);
            // One under the slider at each notable's point, where the handle's middle is then.
            let marks = self.marks.iter().map(|m| div().absolute().bottom_0().left(relative(m.at as f32 / long as f32)).ml(px(-4.)).child(icon('\u{f219}', px(7.)).text_color(gpui::Rgba { a: if m.key || m.at <= at { 1. } else { 0.6 }, ..if m.key { GOLD_HI } else { gpui::rgb(0x8a6d36) } })));
            track = Some(div().id("steps-box").relative().flex().flex_col().flex_none().w(px(160.)).h(px(24.)).child(div().flex().h(px(18.)).child(el))
                .child(div().absolute().top_0().bottom_0().left(px(HANDLE / 2.)).right(px(HANDLE / 2.)).children(marks)).tooltip(tip("Step back through the plan: the tree as it is after this many points")));
        }
        let (stepping, over) = (at < long, long > points);
        let row = row.child(div().placed("points").flex_none().min_w(woke_ui::look::wide(140.)).num(SM).whitespace_nowrap().text_color(if over { DOWN } else { DIM }).child(format!("{}{long} / {points} points", if stepping { format!("{at} of ") } else { String::new() })).when(over, |d| d.tooltip(tip("More points than the atlas has")))).children(track);
        let reach = stepping.then(|| {
            let (last, next) = (self.marks.iter().rev().find(|m| m.at <= at), self.marks.iter().find(|m| m.at > at));
            let said = [last.map(|m| format!("Last: {}", m.name)), next.map(|m| format!("next: {} at {}", m.name, m.at))].into_iter().flatten().collect::<Vec<_>>().join(" · ");
            div().placed("reach").flex_1().min_w_0().truncate().body(SM).child(said).when_some(next, |d, m| d.tooltip(tip(format!("Next notable: {} at point {}", m.name, m.at))))
        });
        (at, row, reach)
    }
    fn tools(&self, link: String, w: &mut Window, cx: &mut Context<Self>) -> Div {
        let row = div().flex().flex_none().items_center().gap(px(6.)).ml_auto();
        if let Some(f) = &self.save_as {
            let (off, focused) = (trim(f.read(cx).text()).is_empty(), f.read(cx).is_focused(w));
            return row.child(well(focused).placed("new-name").flex().items_center().w(px(176.)).h(tall(24.)).px(px(8.)).child(div().flex_1().min_w_0().child(f.clone())))
                .child(primary("save-as-go").when(off, |d| d.opacity(0.5).cursor_default()).child("Save as").on_click(cx.listener(|this, _, _, cx| this.save_as(cx)))).child(ghost("save-as-no").child("Cancel").on_click(cx.listener(|this, _, _, cx| { this.back_out(cx); })))
        }
        let (web, copied) = (link.clone(), self.copied.is_some());
        row.child(div().w(px(176.)).child(search(&self.query, 0., w, cx)))
            .child(button("copy-link").reach().h(tall(22.)).gap(px(5.)).when(link.is_empty(), |d| d.opacity(0.5).cursor_default()).child(if copied { icon('\u{f00c}', XS) } else { outline_icon('\u{f0c5}', XS) }).child("Copy link").on_click(cx.listener(move |this, _, _, cx| if !link.is_empty() { this.copy(link.clone(), cx) })))
            .children((!web.is_empty()).then(|| button("website").reach().h(tall(22.)).gap(px(5.)).child(icon('\u{f35d}', XS)).child("Website").tooltip(tip("Open on pathofexile.com")).on_click(move |_, _, cx| woke_ui::open_link(&web, cx))))
    }
    /// The mechanics there are: a click lights one's passives, each in a colour of its own.
    fn list(&mut self, m: &Arc<Model>, on_now: &[String], dirty: bool, cx: &mut Context<Self>) -> Stateful<Div> {
        let art = self.art.clone();
        self.icons.ask(m, m.icons.values().cloned(), cx, |t| &mut t.icons, move |m, names| art.with(&m.p, woke_ui::art::fetched, |a| woke_builds::paint::cuts(&m.p, a, "masteryInactive", &names)));
        let shown = self.lit(on_now);
        let clear = self.feature.clone();
        let rows = self.mechanics.iter().enumerate().map(|(i, x)| {
            let name = x.name.to_string();
            let ink = shown.contains(&name).then(|| gpui::rgb(lit(&shown, &name)));
            let next: Vec<String> = if on_now.contains(&name) { on_now.iter().filter(|n| **n != name).cloned().collect() } else { on_now.iter().cloned().chain([name.clone()]).collect() };
            let (feature, over) = (self.feature.clone(), name.clone());
            div().placed(("mechanic", i)).flex().flex_none().items_center().gap(px(6.)).px(px(6.)).py(px(2.)).rounded(px(2.)).body(SM).text_color(if ink.is_some() { FG } else { DIM }).cursor_pointer().reach_row().when(ink.is_some(), |d| d.bg(PANEL_2)).hover(|s| s.text_color(FG).bg(LINE_SOFT))
                .child(div().flex().flex_none().items_center().justify_center().size(px(26.)).rounded_full().border_2().border_color(ink.unwrap_or(NONE)).children(m.icons.get(&x.name).and_then(|n| self.icons.get(n)).map(|i| whole_picture(i, 22.))))
                .child(div().flex_1().min_w_0().truncate().child(super::bits::short(&name).to_string()))
                .child(div().flex().flex_none().num(SM).child(div().when(x.taken > 0, |d| d.text_color(ACCENT)).child(x.taken.to_string())).child(format!("/{}", x.all)))
                .tooltip(tip(format!("{name}: {} of {} passives taken", x.taken, x.all)))
                .on_hover(cx.listener(move |this, on: &bool, _, cx| { if *on { this.preview = Some(over.clone()) } else if this.preview.as_ref() == Some(&over) { this.preview = None } cx.notify() }))
                .on_click(move |_, _, _| feature.act(Do::Edit(Edit::Lit(next.clone()))))
        });
        div().placed("mechanics-list").absolute().left(px(8.)).top(px(if dirty { 56. } else { 8. })).bottom(px(8.)).w(px(200.)).flex().flex_col().occlude().bg(ca(0x0a0806, 0.88)).border_1().border_color(LINE).rounded(px(2.))
            .child(div().flex().flex_none().items_center().justify_between().px(px(8.)).py(px(4.)).label(MD).spaced(0.08).text_color(FAINT).border_b_1().border_color(LINE).child("Mechanics")
                .children((!on_now.is_empty()).then(|| div().placed("mechanics-clear").text_color(DIM).cursor_pointer().reach_row().hover(|s| s.text_color(FG)).child("Clear").on_click(move |_, _, _| clear.act(Do::Edit(Edit::Lit(vec![])))))))
            .child(div().placed("mechanics-rows").flex().flex_col().flex_1().min_h_0().p(px(2.)).overflow_y_scroll().track_scroll(&self.scroll).children(rows))
    }
    /// Changes that aren't saved: a gold frame round it all, and this in the tree's corner; nothing moves.
    fn stamp(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        let act = |what: Edit| { let f = self.feature.clone(); move |_: &gpui::ClickEvent, _: &mut Window, _: &mut App| f.act(Do::Edit(what.clone())) };
        div().placed("unsaved").absolute().left(px(8.)).top(px(8.)).flex().items_center().gap(px(8.)).px(px(8.)).py(px(5.)).occlude().bg(ca(0x0a0806, 0.9)).border_1().border_color(ACCENT).rounded(px(2.)).whitespace_nowrap().tooltip(tip("The tree has changes you haven't saved"))
            .child(div().flex_none().size(px(8.)).rounded_full().bg(ACCENT).with_animation("unsaved-dot", Animation::new(Duration::from_millis(2400)).repeat(), |d, t| d.opacity(1. - 0.65 * (1. - (2. * t - 1.).abs()))))
            .child(div().label(MD).font_weight(FontWeight::SEMIBOLD).text_color(ACCENT).child("Unsaved"))
            .child(primary("tree-save").gap(px(5.)).child(icon('\u{f0c7}', XS)).child("Save").child(div().mono(px(10.)).opacity(0.75).child("Ctrl S")).tooltip(tip("Save the tree to this strategy (Ctrl + S)")).on_click(act(Edit::Save(self.id))))
            .child(ghost("tree-discard").child("Discard").tooltip(tip("Discard: go back to the saved tree")).on_click(cx.listener(|this, _, _, cx| { cx.stop_propagation(); this.sent.clear(); this.feature.act(Do::Edit(Edit::Discard(this.id))) })))
    }
}
pub(super) fn primary(id: impl Into<gpui::ElementId>) -> Stateful<Div> { button(id).reach().h(tall(22.)).bg(BEVEL_PRIMARY).border_color(FRAME_LIT).text_color(GOLD_HI) }
/// A cut picture in a square.
pub(super) fn whole_picture(i: Arc<RenderImage>, size: f32) -> gpui::Img { gpui::img(i).flex_none().size(px(size)).object_fit(gpui::ObjectFit::Contain) }

impl Render for TreeView {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let out = div().placed("tree").relative().flex().flex_col().size_full().min_w_0().min_h_0().body(MD);
        let Some(s) = self.feature.state().filter(|s| !s.poe2) else { return out };
        let l = s.library.clone();
        let Some(of) = l.get(self.id) else { return out };
        let Some(m) = s.tree.clone() else { return out.child(self.head(false, &l, of.shown(), cx)).child(waiting(&s, &self.feature)) };
        self.hear(&l, of, &m, cx);
        let dirty = l.is_dirty(of);
        let (at, steps, reach) = self.steps(m.points, w, cx);
        self.draw(at, cx);
        let warned = warnings(Some(&m), &self.plan.now.order, &of.threads);
        self.warnings = warned;
        let mut link = self.plan.link();
        // One that can't be read here is still shown on the site it's of.
        if self.plan.unreadable.is_some() { let u = l.tree_of(of); link = if u.contains("pathofexile.com") { u.into() } else { String::new() } }
        let rings = self.rings(&l.lit, at);
        self.board.update(cx, |b, cx| b.ring(rings, cx));
        let why = self.plan.unreadable.clone().map(|why| banner(Tone::Warn, format!("This tree can't be edited here: {why}. It stays as it is until you start over."), vec![button("start-over").reach().child("Start over").on_click(cx.listener(|this, _, _, cx| { this.plan.start_over(); this.changed(cx) })).into_any_element()]).placed("unreadable"));
        let list = (!l.mechanics_hidden).then(|| self.list(&m, &l.lit, dirty, cx));
        out.child(self.head(dirty, &l, of.shown(), cx)).children(why)
            .child(div().flex().flex_none().flex_wrap().items_center().gap_x(px(12.)).gap_y(px(6.)).px(px(12.)).py(px(6.)).border_b_1().border_color(LINE)
                .child(steps).children(reach).children(self.warnings.iter().enumerate().map(|(i, t)| div().placed(("warning", i)).flex().min_w_0().items_center().gap(px(4.)).body(SM).text_color(WARN).child(icon('\u{f071}', XS)).child(div().min_w_0().truncate().child(t.clone())).tooltip(tip(t.clone())))).child(self.tools(link, w, cx)))
            .child(div().id("tree-map").relative().flex_1().min_h_0().w_full().on_key_down(cx.listener(move |this, e, _, cx| this.key(e, dirty, cx))).child(self.board.clone()).children(list).children(dirty.then(|| self.stamp(cx))))
            .children(dirty.then(|| div().absolute().top_0().left_0().size_full().border_2().border_color(ACCENT)))
    }
}

/// Until its data is here: rings that breathe outward from the middle, or why there is none.
fn waiting(s: &Shown, feature: &Handle<Atlas>) -> Div {
    let out = div().relative().flex().flex_col().flex_1().min_h_0();
    if let Some(e) = &s.no_tree {
        let feature = feature.clone();
        return out.child(banner(Tone::Error, "Atlas tree didn't load", vec![button("tree-again").reach().child("Try again").on_click(move |_, _, _| feature.act(Do::Need { again: true })).into_any_element()]).placed("no-tree")).child(div().p(px(24.)).text_center().text_color(DIM).child(e.clone()))
    }
    out.items_center().justify_center().child(div().placed("tree-loading").relative().size(px(300.)).children((0..4u32).map(|i| {
        let wide = 0.22 * (i + 1) as f32;
        div().absolute().left(relative((1. - wide) / 2.)).top(relative((1. - wide) / 2.)).size(relative(wide)).rounded_full().border_1().border_color(LINE_STRONG)
            .with_animation(("tree-ring", i), Animation::new(Duration::from_millis(2400)).repeat(), move |d, t| { let t = (t - i as f32 / 8.).rem_euclid(1.); d.opacity(0.25 + 0.75 * (1. - (2. * t - 1.).abs())) })
    })))
}
