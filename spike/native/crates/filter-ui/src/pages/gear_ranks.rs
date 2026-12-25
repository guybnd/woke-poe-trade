//! Base ranks (BaseRanks.vue): a paper doll picks the slot, lanes on the left
//! filter and take bases, and each row carries its ranks to click.
use woke_ui::parts::moves::Folds as _;
use woke_ui::places::Placed as _;
use super::PageCx;
use crate::base_ranks::{self, Bases, DEFENCES, DOLL, Lane, ORDER, Row, choices, defence_ink, extra_of, groups, kind_label, lane_of_key, lane_tip, needs, put_extra, reset, same_extra, signed, weapons};
use crate::look::*;
use crate::parts::bits::{NONE, icon_button};
use crate::parts::extra_score::{Extra, extra_ink, extra_score};
use crate::parts::item::name_tip;
use crate::parts::number::points;
use crate::parts::on;
use crate::parts::reach::ByKey;
use crate::parts::rank_glyph::rank_glyph;
use gpui::{AnyElement, AnyView, App, Bounds, Context, Entity, FocusHandle, KeyDownEvent, MouseButton, Pixels, Point, Rgba, ScrollHandle, SharedString, Window, canvas, div, linear_color_stop, linear_gradient, prelude::*, px, relative};
use std::cell::Cell;
use std::collections::HashSet;
use std::rc::Rc;
use woke_loot::Str;
use woke_loot::weight_settings::Wk;
use woke_loot::weights::gear_classes;
use woke_ui::text_input::{Field, FieldEvent};
use woke_ui::widgets::{button, item_picture, tip};

pub fn view(p: &PageCx, window: &mut Window, cx: &mut App) -> AnyView {
    let p = p.clone();
    cx.new(|cx| Ranks::new(p, window, cx)).into()
}
const ROW: f32 = 30.;
/// The columns between a base's name and its ranks.
const LEVEL: f32 = 32.;
const DOTS: f32 = 30.;
const EXTRA: f32 = 34.;
const MOST: usize = 300;

struct Ranks {
    p: PageCx,
    find: Entity<Field>,
    focus: FocusHandle,
    key: Option<(u64, usize)>,
    bases: Option<Bases>,
    lanes: Vec<Lane>,
    own: Vec<(Str, Wk)>,
    /// Your extra scores, classes first; none while the score is off.
    own_extra: Vec<(Str, f64, bool)>,
    /// The classes the list is on, when a slot or a kind is picked.
    classes: Vec<Str>,
    scored: bool,
    /// How wide the ranks are: exotic bases have one more.
    wide: f32,
    /// Bases your build has no use for, and whose build that is.
    off_build: (Vec<usize>, String),
    /// Show me asked for the extra score of a class.
    asked: bool,
    moves: usize,
    defence: Option<&'static str>,
    level: u16,
    slot: Option<&'static str>,
    kind: Option<&'static str>,
    /// One lane's rows only.
    only: Option<Lane>,
    open: HashSet<String>,
    cap: usize,
    /// What the view covers, what of it shows, and its rows.
    scope: Vec<usize>,
    shown: Vec<usize>,
    rows: Vec<Row>,
    picked: Vec<usize>,
    anchor: Option<usize>,
    brush: Option<Lane>,
    /// While painting, rows keep the places they had.
    frozen: Option<Vec<Lane>>,
    scroll: ScrollHandle,
    /// Where the rows are, and a box being drawn over them.
    area: Rc<Cell<Bounds<Pixels>>>,
    marquee: Option<(Point<Pixels>, Point<Pixels>)>,
}

impl Ranks {
    fn new(p: PageCx, window: &mut Window, cx: &mut Context<Self>) -> Ranks {
        cx.observe(&p.filter, |this, _, cx| this.heard(cx)).detach();
        cx.observe(&p.nav, |this, _, cx| this.heard(cx)).detach();
        let find = cx.new(|cx| Field::new("Find a base…", window, cx));
        cx.subscribe(&find, |this, _, e: &FieldEvent, cx| if matches!(e, FieldEvent::Changed) { this.fresh(cx) }).detach();
        let mut out = Ranks {
            p, find, focus: cx.focus_handle(), key: None, bases: None, lanes: vec![], own: vec![], own_extra: vec![], classes: vec![], scored: false, wide: 122., off_build: Default::default(), asked: false, moves: 0, defence: None, level: 0, slot: None, kind: None, only: None, open: HashSet::from(["Helmet".to_string()]), cap: MOST,
            scope: vec![], shown: vec![], rows: vec![], picked: vec![], anchor: None, brush: None, frozen: None, scroll: ScrollHandle::new(), area: Rc::default(), marquee: None,
        };
        out.heard(cx);
        out.read(cx);
        out
    }
    fn heard(&mut self, cx: &mut Context<Self>) {
        if !self.p.nav.read(cx).on_gear(crate::nav::Gear::Ranks) { return }
        // Show me: a class, where the number for all of it shows.
        if self.p.nav.read(cx).focus == Some(crate::nav::Focus::ExtraScore) {
            self.p.nav.update(cx, |n, _| n.focus = None);
            (self.slot, self.kind, self.key, self.asked) = (Some("weapon"), Some("Bow"), None, true);
        }
        self.read(cx)
    }
    fn read(&mut self, cx: &mut Context<Self>) {
        let f = self.p.filter.read(cx);
        if self.key == Some(f.stamp()) { return }
        let Some(c) = f.ctx() else { return };
        let (gear, w) = (&f.cfg.presets.gear, &f.cfg.presets.weights);
        let bases = self.bases.get_or_insert_with(|| Bases::new(&c, |n| f.icon(n).map(|i| i.to_string())));
        self.lanes = bases.lanes(gear, w);
        self.moves = base_ranks::moved_count(gear, w);
        self.off_build = f.build().map(|x| (bases.off_build(&self.lanes, &x.rare_bases, f.poe2()), x.build_name.to_string())).unwrap_or_default();
        self.scored = w.on;
        self.own_extra = if w.on { w.extra.iter().map(|x| (x.0.clone(), x.1, gear_classes(&c).contains(&x.0))).collect() } else { vec![] };
        self.own_extra.sort_by_key(|x| (!x.2, x.0.to_lowercase()));
        self.own = w.ranks.iter().filter(|r| !r.0.ends_with(" Flask") && !r.0.ends_with(" Tincture")).cloned().collect();
        self.own.sort_by_key(|r| r.0.to_lowercase());
        self.key = Some(f.stamp());
        self.lay(cx);
    }
    /// Another view: from its top, 300 rows at most.
    fn fresh(&mut self, cx: &mut Context<Self>) { self.cap = MOST; self.lay(cx) }
    fn lay(&mut self, cx: &mut Context<Self>) {
        cx.notify();
        let poe2 = self.p.filter.read(cx).poe2();
        let query = self.find.read(cx).text().trim().to_lowercase();
        let Some(b) = &self.bases else { return };
        self.scope = match (self.kind, self.slot) {
            (Some(k), _) => b.in_cats(&[k]),
            (_, Some(s)) => b.in_cats(DOLL.iter().find(|d| d.key == s).map_or(&[], |d| d.cats(poe2))),
            _ => (0..b.list.len()).collect(),
        };
        self.classes.clear();
        if let Some(c) = self.p.filter.read(cx).ctx().filter(|_| self.slot.is_some() || self.kind.is_some()) {
            for i in &self.scope {
                if let Some(x) = b.list[*i].class.as_ref().filter(|x| gear_classes(&c).contains(x) && !self.classes.contains(x)) { self.classes.push(x.clone()) }
            }
        }
        self.shown = self.scope.iter().copied().filter(|i| b.passes(*i, &query, self.defence, self.level) && self.only.is_none_or(|l| self.lanes[*i] == l)).collect();
        self.wide = self.shown.iter().map(|i| choices(b.list[*i].exotic).len()).max().unwrap_or(5) as f32 * 24. + 2.;
        let order = self.frozen.as_ref().unwrap_or(&self.lanes);
        self.rows = if self.slot.is_some() || self.kind.is_some() || self.only.is_some() || !query.is_empty() { b.fold(self.shown.clone(), order, "one", &self.open) } else {
            groups(poe2).into_iter().flat_map(|cat| {
                let mine: Vec<usize> = self.shown.iter().copied().filter(|i| b.list[*i].cat == cat).collect();
                if mine.is_empty() { return vec![] }
                let open = self.open.contains(cat);
                let mut out = vec![Row::Group { cat, open, count: mine.len(), all: b.in_cats(&[cat]) }];
                if open { out.extend(b.fold(mine, order, cat, &self.open)) }
                out
            }).collect()
        };
    }
    fn view_rows(&self) -> &[Row] { &self.rows[..self.rows.len().min(self.cap)] }
    /// The bases on screen, in order: a shut family counts as all of its own.
    fn on_screen(&self) -> Vec<usize> {
        self.view_rows().iter().flat_map(|r| match r { Row::Base { base, .. } => vec![*base], Row::Family { open: false, bases, .. } => bases.clone(), _ => vec![] }).collect()
    }
    fn exotic(&self, i: usize) -> bool { self.bases.as_ref().is_some_and(|b| b.list[i].exotic) }

    // ---- changes ----

    fn rank(&mut self, list: &[usize], to: Lane, keep: bool, cx: &mut Context<Self>) {
        let f = self.p.filter.read(cx);
        let (mut gear, mut w) = (f.cfg.presets.gear.clone(), f.cfg.presets.weights.clone());
        if !keep { self.unpick() }
        if self.bases.as_ref().is_some_and(|b| b.rank(list, to, &self.lanes, &mut gear, &mut w)) {
            self.p.filter.update(cx, |f, cx| f.edit(cx, |c| (c.presets.gear, c.presets.weights) = (gear, w)));
        }
        cx.notify();
    }
    fn names(&self, list: &[usize]) -> Vec<Str> { self.bases.as_ref().map(|b| list.iter().map(|i| b.list[*i].name.clone()).collect()).unwrap_or_default() }
    /// An extra score for bases or whole classes, one undo step however many.
    fn extra(&self, names: &[Str], to: Extra, cx: &mut Context<Self>) {
        self.p.filter.update(cx, |f, cx| f.edit(cx, |c| put_extra(&mut c.presets.weights, names, |now| match to { Extra::Set(n) => n, Extra::Step(by) => now + by })));
    }
    fn unpick(&mut self) { self.picked.clear(); self.anchor = None }
    fn add(&mut self, list: impl IntoIterator<Item = usize>) { for i in list { if !self.picked.contains(&i) { self.picked.push(i) } } }
    /// The picked ones when it is one of them, else itself.
    fn with(&self, i: usize) -> Vec<usize> { if self.picked.contains(&i) { self.picked.clone() } else { vec![i] } }
    fn click(&mut self, i: usize, shift: bool, cx: &mut Context<Self>) {
        if let Some(b) = self.brush { return self.rank(&[i], b, true, cx) }
        let list = self.on_screen();
        let run = self.anchor.filter(|_| shift).and_then(|a| Some((list.iter().position(|x| *x == a)?, list.iter().position(|x| *x == i)?)));
        match run {
            Some((a, z)) => self.add(list[a.min(z)..=a.max(z)].to_vec()),
            None => if let Some(at) = self.picked.iter().position(|x| *x == i) { self.picked.remove(at); } else { self.picked.push(i) },
        }
        self.anchor = Some(i);
        cx.notify();
    }
    fn toggle(&mut self, key: &str, cx: &mut Context<Self>) { if !self.open.remove(key) { self.open.insert(key.into()); } self.lay(cx) }
    fn use_brush(&mut self, l: Lane, cx: &mut Context<Self>) {
        if !self.picked.is_empty() { let list = self.picked.clone(); return self.rank(&list, l, false, cx) }
        self.brush = (self.brush != Some(l)).then_some(l);
        self.frozen = self.brush.map(|_| self.lanes.clone());
        self.lay(cx);
    }
    fn key(&mut self, e: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        if self.find.read(cx).is_focused(window) { return }
        let (k, m) = (e.keystroke.key.as_str(), e.keystroke.modifiers);
        if m.control && k == "a" { let l = self.on_screen(); self.add(l); cx.notify(); return cx.stop_propagation() }
        if k == "escape" {
            if self.picked.is_empty() && self.brush.is_none() { return }
            self.unpick();
            (self.brush, self.frozen) = (None, None);
            self.lay(cx);
            return cx.stop_propagation();
        }
        if m.control || m.alt || self.picked.is_empty() { return }
        let Some(l) = lane_of_key(k, m.shift) else { return };
        let list = self.picked.clone();
        self.rank(&list, l, false, cx);
        cx.stop_propagation();
    }
    fn box_done(&mut self, shift: bool, cx: &mut Context<Self>) {
        let Some((a, b)) = self.marquee.take() else { return };
        cx.notify();
        let (top, low) = (a.y.min(b.y), a.y.max(b.y));
        if (a.x - b.x).abs() < px(4.) && low - top < px(4.) { return }
        let start = self.area.get().top() + self.scroll.offset().y;
        let hit: Vec<usize> = self.view_rows().iter().enumerate().filter(|(i, _)| { let y = start + px(*i as f32 * ROW); y + px(ROW) > top && y < low }).filter_map(|(_, r)| match r { Row::Base { base, .. } => Some(*base), _ => None }).collect();
        if !shift { self.unpick() }
        self.add(hit);
    }

    // ---- drawing ----

    fn mix(&self, list: &[usize]) -> Vec<gpui::Div> {
        let n = list.len().max(1) as f32;
        // Exotic lanes first, as the legend has them.
        ORDER.iter().filter_map(|l| { let k = list.iter().filter(|i| self.lanes[**i] == *l).count(); (k > 0).then(|| div().h_full().w(relative(k as f32 / n)).bg(l.ink())) }).collect()
    }
    fn own_ranks(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if self.own.is_empty() && self.own_extra.is_empty() { return None }
        let word = |k: Wk| match k { Wk::X1 => "X1", Wk::X2 => "X2", Wk::R1 => "Rank 1", Wk::R2 => "Rank 2", Wk::R3 => "Rank 3", Wk::Rj => "Don't care", _ => "Rank –" };
        let chips = self.own.iter().map(|(n, k)| {
            let name = n.clone();
            div().placed(SharedString::from(n.to_string())).flex().items_center().gap(px(4.)).pl(px(6.)).pr(px(2.)).py(px(1.)).rounded(px(2.)).bg(PANEL_2).child(n.to_string()).child(div().text_color(GOLD_HI).child(word(*k)))
                .tooltip(name_tip(&self.p.filter, n.to_string(), "normal", None))
                .child(div().placed("x").px(px(3.)).text_color(DIM).cursor_pointer().hover(|s| s.text_color(FG)).child(icon('\u{f00d}', px(9.))).tooltip(tip(format!("Back to the filter's rank for {n}")))
                    .on_click(cx.listener(move |this, _, _, cx| this.p.filter.update(cx, |f, cx| f.edit(cx, |c| c.presets.weights.ranks.retain(|r| r.0 != name))))))
        }).collect::<Vec<_>>();
        let extras = self.own_extra.iter().map(|(n, p, class)| {
            let name = n.clone();
            div().placed(SharedString::from(format!("x:{n}"))).flex().items_center().gap(px(4.)).pl(px(6.)).pr(px(2.)).py(px(1.)).rounded(px(2.)).bg(PANEL_2).child(if *class { format!("All {n}") } else { n.to_string() }).child(div().text_color(extra_ink(*p)).child(signed(*p)))
                .when(!class, |d| d.tooltip(name_tip(&self.p.filter, n.to_string(), "normal", None)))
                .child(div().placed("x").px(px(3.)).text_color(DIM).cursor_pointer().hover(|s| s.text_color(FG)).child(icon('\u{f00d}', px(9.))).tooltip(tip(format!("No extra score for {n}")))
                    .on_click(cx.listener(move |this, _, _, cx| this.extra(std::slice::from_ref(&name), Extra::Set(0.), cx))))
        }).collect::<Vec<_>>();
        Some(div().flex().flex_none().flex_wrap().items_center().gap(px(5.)).body(XS)
            .child(div().placed("yours").flex().items_center().gap(px(4.)).text_color(DIM).child(icon('\u{f007}', px(9.))).child("Your ranks").tooltip(tip("Ranks you set on a test drop in Rare gear, and your extra scores"))).children(chips).children(extras)
            .child(div().placed("all-back").flex().items_center().gap(px(4.)).text_color(DIM).cursor_pointer().hover(|s| s.text_color(FG)).child(icon('\u{f0e2}', px(9.))).child("All").tooltip(tip("Back to the filter's ranks, no extra scores"))
                .on_click(cx.listener(|this, _, _, cx| this.p.filter.update(cx, |f, cx| f.edit(cx, |c| {
                    let w = &mut c.presets.weights;
                    w.ranks.retain(|r| r.0.ends_with(" Flask") || r.0.ends_with(" Tincture"));
                    if w.on { w.extra.clear() }
                }))))).into_any_element())
    }
    fn bar(&self, poe2: bool, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let field = woke_ui::text_input::well(false).flex().items_center().w(px(160.)).h(woke_ui::look::tall(24.)).px(px(7.)).child(div().flex_1().min_w_0().child(self.find.clone()));
        let tool = |id: &'static str, title: &'static str| div().placed(id).flex().flex_none().items_center().justify_center().min_w(px(24.)).h(woke_ui::look::tall(24.)).px(px(4.)).border_1().border_color(LINE).rounded(px(2.)).bg(PANEL_2).text_color(DIM).tooltip(tip(title));
        let mut kinds = vec![seg("every", self.defence.is_none(), true).child("All").tooltip(tip("Every armour")).on_click(cx.listener(|this, _, _, cx| { this.defence = None; this.fresh(cx) })).into_any_element()];
        kinds.extend(DEFENCES.map(|d| seg(d, self.defence == Some(d), false).children(d.split('/').map(dot)).child(d).tooltip(tip(format!("{d} armour: needs {}. Weapons and jewellery stay as they are.", needs(d))))
            .on_click(cx.listener(move |this, _, _, cx| { this.defence = (this.defence != Some(d)).then_some(d); this.fresh(cx) })).into_any_element()));
        let n = self.picked.len();
        let extra = (n > 0 && self.scored).then(|| {
            let names = self.names(&self.picked);
            let now = same_extra(&self.p.filter.read(cx).cfg.presets.weights, &names);
            let me = cx.entity();
            extra_score("bulk-extra", now, if now.is_none() { "Extra score: the picked have different ones" } else { "Extra score, on top of the rank" }, on(move |e, _, cx: &mut App| me.update(cx, |this, cx| this.extra(&names, e, cx))), window, cx)
        });
        let bulk = (n > 0).then(|| {
            let list = choices(self.picked.iter().all(|i| self.exotic(*i)));
            div().flex().flex_none().items_center().gap(px(6.)).pl(px(8.)).pr(px(4.)).py(px(1.)).border_1().border_color(c(0xc8a45c)).bg(ca(0xc8a45c, 0.1)).label(SM).text_color(GOLD_HI).child(format!("{n} picked"))
                .child(group().children(list.iter().enumerate().map(|(i, l)| { let l = *l; seg(l.label(), false, i == 0).child(rank_glyph(l, l.ink())).tooltip(tip(lane_tip(l, &format!("{} · {}", l.label(), l.key()), poe2))).on_click(cx.listener(move |this, _, _, cx| { let list = this.picked.clone(); this.rank(&list, l, false, cx) })) })))
                .children(extra)
                .child(tool("bulk-clear", "Clear the picks · Esc").cursor_pointer().child(icon('\u{f00d}', XS)).on_click(cx.listener(|this, _, _, cx| { this.unpick(); cx.notify() })))
        });
        let off_build = (n == 0 && !self.off_build.0.is_empty()).then(|| {
            let (list, name) = &self.off_build;
            button("off-build").child(format!("{} off-build to Never", list.len())).tooltip(tip(format!("Not for {name}: {}", self.names(&list[..list.len().min(12)]).join(", "))))
                .on_click(cx.listener(|this, _, _, cx| { let list = this.off_build.0.clone(); this.rank(&list, Lane::Never, false, cx) }))
        });
        div().flex().flex_none().flex_wrap().items_center().gap(px(6.)).child(field).child(group().children(kinds)).child(div().flex_1()).children(bulk).children(off_build)
            .child(tool("reset", "Reset ranks").child(icon('\u{f0e2}', XS)).map(|d| if self.moves == 0 { d.opacity(0.4) } else { d.cursor_pointer().hover(|s| s.text_color(GOLD_HI).border_color(ACCENT)).on_click(cx.listener(|this, _, _, cx| this.p.filter.update(cx, |f, cx| f.edit(cx, |c| reset(&mut c.presets.gear, &mut c.presets.weights))))) }))
            .into_any_element()
    }
    fn doll(&self, poe2: bool, cx: &mut Context<Self>) -> AnyElement {
        const U: f32 = 30.;
        let Some(b) = &self.bases else { return div().into_any_element() };
        let cell = |id: SharedString, lit: bool| div().placed(id).absolute().flex().items_center().justify_center().border_1().bg(ca(0x080a18, 0.7)).cursor_pointer().overflow_hidden()
            .border_color(if lit { GOLD_HI } else { c(0x3a3026) }).when(lit, |d| d.shadow(vec![shadow(0., 0., 10., 0., ca(0xe6c88a, 0.45), false), shadow(0., 0., 10., 0., ca(0xe6c88a, 0.25), true)])).when(!lit, |d| d.hover(|s| s.border_color(c(0xc8c8c8))));
        let all = cell("all".into(), self.slot.is_none() && self.kind.is_none()).left(px(6.)).top(px(6.)).w(px(56.)).h(px(26.)).label(SM).text_color(GOLD_HI).child("All").tooltip(tip(format!("All gear · {}", b.list.len())))
            .on_click(cx.listener(|this, _, _, cx| { (this.slot, this.kind) = (None, None); this.fresh(cx) }));
        let slots = DOLL.iter().enumerate().map(|(i, d)| {
            let (x, y, w, h) = d.at;
            let mine = b.in_cats(d.cats(poe2));
            let art = if d.key == "weapon" { b.kind_art(if poe2 { "Two Hand Sword" } else { "Two-Handed Sword" }) } else { b.top_art(&mine, &self.lanes) };
            let lit = if d.key == "weapon" { self.slot == Some("weapon") || self.kind.is_some_and(|k| weapons(poe2).contains(&k)) } else { self.kind.is_none() && self.slot == Some(d.key) };
            let key = d.key;
            cell(format!("slot-{i}").into(), lit).left(px(6. + x * U)).top(px(6. + y * U)).w(px(w * U - 2.)).h(px(h * U - 2.)).children(art.map(|a| item_picture(a, w.min(h).max(w.max(h) * 0.72) * U - 8.)))
                .child(div().absolute().left_0().right_0().bottom_0().h(px(3.)).flex().children(self.mix(&mine))).tooltip(tip(format!("{} · {}", d.label(poe2), mine.len())))
                .on_click(cx.listener(move |this, _, _, cx| { this.slot = if this.slot == Some(key) && this.kind.is_none() { None } else { Some(key) }; this.kind = None; this.fresh(cx) }))
        }).collect::<Vec<_>>();
        div().relative().flex_none().w(px(252.)).h(px(224.)).border_1().border_color(c(0x4a3a26)).bg(vertical(c(0x1f1a12), c(0x0b0907))).child(all).children(slots).into_any_element()
    }
    fn kinds(&self, poe2: bool, cx: &mut Context<Self>) -> AnyElement {
        let Some(b) = &self.bases else { return div().into_any_element() };
        let tiles = weapons(poe2).iter().copied().chain(["Quiver"]).map(|k| {
            let lit = self.kind == Some(k);
            div().placed(k).h(px(30.)).flex().items_center().justify_center().border_1().border_color(if lit { GOLD_HI } else { c(0x2e261c) }).bg(ca(0x080a18, 0.6)).cursor_pointer().overflow_hidden().hover(|s| s.border_color(ACCENT)).children(b.kind_art(k).map(|a| item_picture(a, 25.)))
                .tooltip(tip(format!("{} · {}", kind_label(poe2, k), b.in_cats(&[k]).len()))).on_click(cx.listener(move |this, _, _, cx| {
                    this.kind = (this.kind != Some(k)).then_some(k);
                    this.slot = if weapons(poe2).contains(&k) { Some("weapon") } else if this.kind.is_some() { None } else { this.slot };
                    this.fresh(cx);
                }))
        }).collect::<Vec<_>>();
        div().grid().grid_cols(8).gap(px(3.)).w(px(252.)).children(tiles).into_any_element()
    }
    fn legend(&self, poe2: bool, cx: &mut Context<Self>) -> AnyElement {
        let lanes = ORDER.map(|l| {
            let (label, ink) = (l.label(), l.ink());
            let n = self.scope.iter().filter(|i| self.lanes[**i] == l).count();
            let (lit, painting) = (self.only == Some(l), self.brush == Some(l));
            let brush = div().placed("brush").flex().flex_none().items_center().justify_center().w(px(22.)).h(woke_ui::look::tall(20.)).border_1().border_color(if painting { ink } else { NONE }).text_color(if painting { ink } else { c(0x6d6458) }).map(|d| {
                let says = if self.picked.is_empty() { format!("Paint {label}: click or sweep bases · key {}", l.key()) } else { format!("Rank the {} picked {label}", self.picked.len()) };
                d.cursor_pointer().hover(|s| s.text_color(ink).border_color(c(0x3a3026))).child(icon('\u{f1fc}', XS)).tooltip(tip(says)).on_click(cx.listener(move |this, _, _, cx| { cx.stop_propagation(); this.use_brush(l, cx) }))
            });
            div().placed(label).flex().items_center().gap(px(6.)).pl(px(7.)).pr(px(2.)).py(px(1.)).border_1().border_l(px(3.)).border_color(if lit { ink } else { Rgba { a: 0.55, ..ink } }).bg(if lit { Rgba { a: 0.14, ..ink } } else { c(0x100d0a) }).label(SM).text_color(ink).cursor_pointer().hover(|s| s.bg(c(0x18130d)))
                .drag_over::<Dragged>(|s, _, _, _| s.border_color(GOLD_HI)).on_drop(cx.listener(move |this, d: &Dragged, _, cx| this.rank(&d.list, l, false, cx)))
                .child(rank_glyph(l, ink)).child(label).child(div().flex_1()).child(div().body(XS).text_color(DIM).child(n.to_string())).child(brush)
                .tooltip(tip(lane_tip(l, &if lit { "Show every rank".to_string() } else { format!("Show only {label}") }, poe2))).on_click(cx.listener(move |this, _, _, cx| { this.only = (this.only != Some(l)).then_some(l); this.fresh(cx) }))
        });
        div().flex().flex_col().gap(px(2.)).w(px(252.)).children(lanes).into_any_element()
    }
    /// The ranks to click at a row's end.
    fn ranks(&self, exotic: bool, now: Option<Lane>, title: impl Fn(Lane) -> String, act: impl Fn(&mut Self, Lane, &mut Context<Self>) + Clone + 'static, cx: &mut Context<Self>) -> AnyElement {
        div().flex().flex_none().w(px(self.wide)).justify_end().child(group().placed("choices").on_click(|_, _, cx| cx.stop_propagation()).children(choices(exotic).iter().enumerate().map(|(i, l)| {
            let (l, lit, act) = (*l, now == Some(*l), act.clone());
            seg(l.label(), lit, i == 0).when(lit, |d| d.border_b_2().border_color(l.ink())).child(rank_glyph(l, if lit { l.ink() } else { c(0x8a7a60) })).tooltip(tip(title(l))).on_click(cx.listener(move |this, _, _, cx| { cx.stop_propagation(); act(this, l, cx) }))
        }))).into_any_element()
    }
    fn row(&self, at: usize, r: &Row, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let Some(b) = &self.bases else { return div().into_any_element() };
        let f = self.p.filter.read(cx);
        let poe2 = f.poe2();
        let line = |ink: Rgba| div().placed(at).reach().flex().flex_none().items_center().gap(px(6.)).h(px(ROW)).pl(px(5.)).pr(px(8.)).border_l(px(3.)).border_color(ink).cursor(woke_ui::cursors::ROW).hover(|s| s.bg(ca(0xffffff, 0.04)));
        let art = |a: Option<&str>| match a { Some(a) => item_picture(a, 26.), None => div().flex_none().size(px(26.)).into_any_element() };
        let name = |open: bool, words: &'static str, n: usize| div().flex().flex_1().min_w_0().items_center().gap(px(6.)).label(MD).text_color(GOLD_HI).child(icon(if open { '\u{f0d7}' } else { '\u{f0da}' }, XS).w(px(9.))).child(words).child(div().body(XS).text_color(FAINT).child(n.to_string()));
        let picked = |d: gpui::Stateful<gpui::Div>| d.bg(ca(0xe6c88a, 0.12)).shadow(vec![shadow(0., 0., 0., 1., GOLD_HI, true)]);
        match r {
            Row::Group { cat, open, count, all } => {
                let key = *cat;
                line(c(0x5a4630)).folds(*open).bg(linear_gradient(90., linear_color_stop(ca(0xc8a45c, 0.08), 0.), linear_color_stop(ca(0xc8a45c, 0.), 0.6))).child(art(b.top_art(all, &self.lanes))).child(name(*open, kind_label(f.poe2(), key), *count))
                    .child(div().flex().flex_none().w(px(160.)).h(px(5.)).border_1().border_color(c(0)).children(self.mix(all))).on_click(cx.listener(move |this, _, _, cx| this.toggle(key, cx))).into_any_element()
            }
            Row::Family { key, label, open, bases } => {
                let lane = self.lanes[bases[0]];
                let same = bases.iter().all(|i| self.lanes[*i] == lane).then_some(lane);
                let (key, mine, of) = (key.clone(), bases.clone(), bases.clone());
                let n = bases.len();
                line(lane.ink()).folds(*open).when(bases.iter().all(|i| self.picked.contains(i)), picked).child(art(b.list[bases[0]].icon.as_deref())).child(name(*open, label, n))
                    .child(self.ranks(bases.iter().all(|i| b.list[*i].exotic), same, |l| lane_tip(l, &format!("{}: all {n}", l.label()), poe2), move |this, l, cx| this.rank(&of, l, false, cx), cx))
                    .tooltip(tip(format!("{label}: {n} bases. Click to open; its ranks set them all.")))
                    .when(self.brush.is_none(), |d| d.on_drag(Dragged { list: mine.clone(), words: format!("{n} bases").into() }, |d, _, _, cx| cx.new(|_| d.clone())))
                    .on_click(cx.listener(move |this, _, _, cx| match this.brush { Some(l) => this.rank(&mine, l, true, cx), None => this.toggle(&key, cx) })).into_any_element()
            }
            Row::Base { base, kid } => {
                let (i, x, lane, w) = (*base, &b.list[*base], self.lanes[*base], &f.cfg.presets.weights);
                let drag = self.with(i);
                let words: SharedString = if drag.len() > 1 { format!("{} bases", drag.len()) } else { x.name.to_string() }.into();
                let parts: Vec<&str> = match x.defence { None => vec![], Some("All") => vec!["AR", "EV", "ES"], Some(d) => d.split('/').collect() };
                let note = b.note(i, lane, &f.cfg.presets.gear, w);
                let own = extra_of(w, &x.name);
                let (me, hover) = (cx.entity(), SharedString::from(format!("base-{at}")));
                let extra = self.scored.then(|| points(format!("extra-{at}"), own, on(move |n: Option<f64>, _, cx: &mut App| me.update(cx, |this, cx| { let names = this.names(&this.with(i)); this.extra(&names, Extra::Set(n.unwrap_or(0.)), cx) })), window, cx));
                let lit = self.picked.contains(&i);
                line(lane.ink()).group(hover.clone()).when(*kid, |d| d.pl(px(19.)).bg(ca(0xc8a45c, 0.04))).when(self.picked.contains(&i), picked).child(art(x.icon.as_deref()))
                    .child(div().flex_1().min_w_0().truncate().body(SM).text_color(NORMAL).child(x.name.to_string()))
                    .child(div().flex().flex_none().w(px(LEVEL)).justify_end().body(XS).text_color(FAINT).child(if x.drop > 0 { x.drop.to_string() } else { String::new() }))
                    .child(div().flex().flex_none().w(px(DOTS)).children(parts.into_iter().map(dot)))
                    .child(div().placed("extra").flex().flex_none().w(px(EXTRA)).justify_end().body(SM).text_color(extra_ink(own)).when(own == 0. && !lit, |d| d.opacity(0.).group_hover(hover, |s| s.opacity(1.))).children(extra).tooltip(tip("Extra score, on top of the rank")).on_click(|_, _, cx| cx.stop_propagation()))
                    .child(self.ranks(x.exotic, Some(lane), |l| lane_tip(l, l.label(), poe2), move |this, l, cx| { let list = this.with(i); this.rank(&list, l, false, cx) }, cx))
                    .tooltip(name_tip(&self.p.filter, x.name.to_string(), "normal", Some(note)))
                    .when(self.brush.is_none(), |d| d.on_drag(Dragged { list: drag, words }, |d, _, _, cx| cx.new(|_| d.clone())))
                    .on_mouse_move(cx.listener(move |this, e: &gpui::MouseMoveEvent, _, cx| if let Some(l) = this.brush.filter(|l| e.pressed_button == Some(MouseButton::Left) && this.lanes[i] != *l) { this.rank(&[i], l, true, cx) }))
                    .on_click(cx.listener(move |this, e: &gpui::ClickEvent, _, cx| this.click(i, e.modifiers().shift, cx))).into_any_element()
            }
        }
    }
    fn ladder(&self, poe2: bool, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let Some(b) = &self.bases else { return div().into_any_element() };
        let title = match (self.kind, self.slot) { (Some(k), _) => kind_label(poe2, k), (_, Some(s)) => DOLL.iter().find(|d| d.key == s).map_or("", |d| d.label(poe2)), _ => "All gear" };
        let art = if title == "All gear" { None } else { b.top_art(&self.scope, &self.lanes) };
        let all = (self.scored && !self.classes.is_empty()).then(|| {
            let (now, names, me) = (same_extra(&self.p.filter.read(cx).cfg.presets.weights, &self.classes), self.classes.clone(), cx.entity());
            let says = if now.is_none() { "These classes have different extra scores".to_string() } else { format!("Extra score for every base in {}. A base's own adds to it.", names.iter().map(|n| n.to_string()).collect::<Vec<_>>().join(", ")) };
            div().relative().child(crate::tour::mark(crate::show_me::EXTRA)).flex().flex_none().items_center().gap(px(6.)).child(div().body(XS).text_color(DIM).whitespace_nowrap().child("Extra score for all"))
                .child(extra_score("class-extra", now, says, on(move |e, _, cx: &mut App| me.update(cx, |this, cx| this.extra(&names, e, cx))), window, cx))
        });
        let needs_score = (self.asked && !self.scored).then(|| div().relative().child(crate::tour::mark(crate::show_me::EXTRA)).body(XS).text_color(DIM).child("Extra scores need Rare gear's score on"));
        let head = div().flex().flex_none().items_center().gap(px(8.)).px(px(8.)).py(px(4.)).min_h(px(36.)).border_b_1().border_color(c(0x2a2218)).bg(vertical(c(0x1c1710), c(0x120e0a))).children(art.map(|a| item_picture(a, 28.))).child(div().label(MD).text_color(GOLD_HI).child(title)).child(div().body(XS).text_color(FAINT).child(format!("{} bases", self.shown.len()))).child(div().flex_1()).children(needs_score).children(all)
            .child(icon_button("pick-all", '\u{f5fd}', "Pick every base shown · Ctrl+A").border_1().border_color(LINE).on_click(cx.listener(|this, _, _, cx| { let l = this.on_screen(); this.add(l); cx.notify() })))
            .child(group().children([0u16, 60, 68].into_iter().enumerate().map(|(i, v)| seg(["All", "60+", "68+"][i], self.level == v, i == 0).child(["All", "60+", "68+"][i]).tooltip(tip("Drop level")).on_click(cx.listener(move |this, _, _, cx| { this.level = v; this.fresh(cx) })))));
        // Only the rows in sight are made; the rest is room.
        let rows = self.view_rows();
        let seen = self.area.get().size.height.max(px(600.));
        let (from, to) = self.scroll.in_reach(cx);
        let first = ((f32::from(from) / ROW).floor().max(0.) as usize).saturating_sub(3).min(rows.len());
        let last = (first + (f32::from(seen.max(to - from)) / ROW) as usize + 8).min(rows.len());
        let made: Vec<_> = (first..last).map(|i| self.row(i, &rows[i], window, cx)).collect();
        let (area, more) = (self.area.clone(), self.rows.len().saturating_sub(self.cap));
        let body = div().placed("rows").size_full().overflow_y_scroll().track_scroll(&self.scroll)
            .on_mouse_down(MouseButton::Left, cx.listener(|this, e: &gpui::MouseDownEvent, _, cx| {
                let under = f32::from(e.position.y - this.area.get().top() - this.scroll.offset().y) / ROW;
                if this.brush.is_none() && under >= this.view_rows().len() as f32 { this.marquee = Some((e.position, e.position)); cx.notify() }
            }))
            .child(div().flex_none().h(px(first as f32 * ROW))).children(made).child(div().flex_none().h(px((rows.len() - last) as f32 * ROW)))
            .when(more > 0, |d| d.child(div().placed("more").mx(px(8.)).my(px(4.)).px(px(10.)).py(px(2.)).border_1().border_dashed().border_color(c(0x3a3026)).body(SM).text_color(GOLD_HI).cursor_pointer().child(format!("+{more}")).on_click(cx.listener(|this, _, _, cx| { this.cap += MOST; cx.notify() }))))
            .when(self.rows.is_empty(), |d| d.child(div().p(px(8.)).body(XS).text_color(FAINT).child("No bases here.")));
        // The buttons' room, so the heads sit over their columns.
        let ranks = self.wide;
        let cols = rows.iter().any(|r| matches!(r, Row::Base { .. })).then(|| {
            let col = |id: &'static str, w: f32, words: &'static str, says: &'static str| div().placed(id).flex().flex_none().w(px(w)).justify_end().child(words).when(!says.is_empty(), |d| d.tooltip(tip(says)));
            div().flex().flex_none().items_center().gap(px(6.)).h(woke_ui::look::tall(22.)).pl(px(8.)).pr(px(8.) + self.scroll.bar_room()).bg(c(0x14100c)).body(XS).text_color(DIM).whitespace_nowrap()
                .child(div().flex_none().w(px(26.))).child(div().flex_1().child("Base")).child(col("level", LEVEL, "Level", "Drop level: the lowest area level it drops in")).child(div().flex_none().w(px(DOTS)))
                .child(col("extra", EXTRA, if self.scored { "Extra" } else { "" }, if self.scored { "Extra score in points, on top of the rank" } else { "" })).child(col("rank", ranks, "Rank", "Its rank in the filter").justify_center())
        });
        div().flex().flex_col().flex_1().min_w_0().h_full().border_1().border_color(c(0x4a3a26)).bg(c(0x0d0b08)).child(head).children(cols)
            .child(div().relative().flex_1().min_h_0().when_some(self.brush, |d, l| d.shadow(vec![shadow(0., 0., 0., 1., l.ink(), true)]).cursor(gpui::CursorStyle::Crosshair)).child(canvas(move |b, _, _| area.set(b), |_, _, _, _| ()).absolute().top_0().left_0().size_full()).child(body)).into_any_element()
    }
}
/// Bases under the mouse, on the way to a lane.
#[derive(Clone)]
struct Dragged { list: Vec<usize>, words: SharedString }
impl Render for Dragged { fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement { div().px(px(8.)).py(px(3.)).border_1().border_color(ACCENT).rounded(px(2.)).bg(PANEL).body(XS).text_color(FG).child(self.words.clone()) } }
fn dot(part: &str) -> gpui::Div { div().flex_none().size(px(7.)).rounded_full().mr(px(2.)).bg(defence_ink(part)) }
fn group() -> gpui::Div { div().flex().flex_none().items_center().border_1().border_color(CHIP_LINE).bg(CHIP_GROUND).rounded(px(2.)).overflow_hidden() }
fn seg(id: impl Into<gpui::ElementId>, lit: bool, first: bool) -> gpui::Stateful<gpui::Div> {
    div().placed(id).flex().items_center().justify_center().h(woke_ui::look::tall(22.)).min_w(px(24.)).px(px(5.)).body(XS).cursor_pointer().text_color(if lit { GOLD_HI } else { DIM }).when(!first, |d| d.border_l_1().border_color(CHIP_LINE)).when(lit, |d| d.bg(CHIP_ON)).hover(|s| s.text_color(GOLD_HI))
}

impl Render for Ranks {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let f = self.p.filter.read(cx);
        let (poe2, score) = (f.poe2(), f.cfg.presets.weights.on);
        let (own, bar) = (self.own_ranks(cx), self.bar(poe2, window, cx));
        let left = div().flex().flex_col().flex_none().w(px(252.)).gap(px(6.)).child(self.doll(poe2, cx)).child(self.kinds(poe2, cx)).child(self.legend(poe2, cx));
        let ladder = self.ladder(poe2, window, cx);
        let marquee = self.marquee.map(|(a, b)| gpui::deferred(gpui::anchored().position(gpui::point(a.x.min(b.x), a.y.min(b.y))).child(div().w((a.x - b.x).abs()).h((a.y - b.y).abs()).border_1().border_color(GOLD_HI).bg(ca(0xe6c88a, 0.12)))));
        div().placed("ranks").track_focus(&self.focus).on_key_down(cx.listener(Self::key))
            .on_mouse_move(cx.listener(|this, e: &gpui::MouseMoveEvent, _, cx| if let Some(m) = &mut this.marquee { if e.pressed_button == Some(MouseButton::Left) { m.1 = e.position } else { this.marquee = None } cx.notify() }))
            .on_mouse_up(MouseButton::Left, cx.listener(|this, e: &gpui::MouseUpEvent, _, cx| this.box_done(e.modifiers.shift, cx)))
            .flex().flex_col().size_full().min_h_0().gap(px(6.)).px(px(10.)).pt(px(6.)).pb(px(8.))
            .when(score, |d| d.child(div().flex_none().px(px(8.)).py(px(4.)).border_l_2().border_color(ACCENT).body(XS).text_color(DIM).child("A move here also sets the base's rank for the score (Gear › Rare gear).")))
            .children(own).child(bar).child(div().flex().flex_1().min_h_0().gap(px(8.)).child(div().placed("doll").h_full().overflow_y_scroll().child(left)).child(ladder)).children(marquee)
    }
}
