//! Rare gear (WeightsTab.vue): Strictness and the score ruler on top, every
//! mark as a card of points under it, the test drops in a panel at the right.
use woke_ui::places::Placed as _;
use super::PageCx;
use super::gear::change;
use super::gear_legend::legend;
use super::gear_preview::{Decided, Drop, Side, Source};
use crate::gear::{self, Group};
use crate::item_facts::item_facts;
use crate::look::*;
use crate::parts::bits::{icon_button, info, toggle};
use crate::parts::drag::held;
use crate::parts::item::picture;
use crate::parts::number::points;
use crate::parts::on;
use crate::parts::points_ruler::{GEAR_CSS, PointsRuler, points_ruler};
use crate::parts::score_row::{NEG, RowDo, ScoreRow, score_row};
use gpui::{AnyElement, AnyView, App, Context, FocusHandle, SharedString, Window, canvas, div, linear_color_stop, linear_gradient, prelude::*, px};
use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;
use woke_loot::compose::{case_pts, case_step};
use woke_loot::currency::STEP_NAMES;
use woke_loot::tables::SetRow;
use woke_loot::weight_settings::{Channel, Look, NEED_MAX, NEED_MIN, TYPE, Weights, Wk, default_mult, from_pts, pts, rung, set_line, set_loud, with_line};
use woke_loot::weights::score::{self, Item, SAMPLES, Scorer, points_text};
use woke_loot::weights::{BaseRow, base_rows, loud_at, step_of};
use woke_loot::{LEVEL_NAMES, Str, js};
use woke_ui::widgets::{item_picture, tip};

pub fn view(p: &PageCx, _: &mut Window, cx: &mut App) -> AnyView {
    let p = p.clone();
    cx.new(|cx| Rares::new(p, cx)).into()
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Panel { Score, Looks, Legend }

/// What the page shows of the settings, worked out once an edit.
#[derive(Default)]
struct Now { level: usize, pins: Vec<Wk>, need: f64, loud: Vec<f64>, held: bool, weights: Vec<f64>, steps: [usize; 5], rules: (usize, f64), changed: bool, own: Vec<(Str, Wk, Wk)> }

pub(super) struct Rares {
    pub p: PageCx,
    key: Option<(u64, usize)>,
    ranks: Option<(Vec<(Str, Wk)>, Vec<(Str, f64)>)>,
    /// How wide the cards have it, from the last draw.
    width: Rc<Cell<f32>>,
    pub bases: Arc<Vec<BaseRow>>,
    pile: Vec<Item>,
    now: Now,
    panel: Panel,
    pub open: bool,
    pub side: Side,
    pub source: Source,
    pub seed: u64,
    pub pasted: Vec<(BaseRow, Item, woke_loot::matcher::Facts)>,
    pub note: SharedString,
    pub drops: Vec<Drop>,
    pub order: Vec<usize>,
    pub decided: Option<Decided>,
    pub over: usize,
    pub pinned: Option<usize>,
    focus: FocusHandle,
}

impl Rares {
    fn new(p: PageCx, cx: &mut Context<Self>) -> Rares {
        cx.observe(&p.filter, |this, _, cx| this.heard(cx)).detach();
        cx.observe(&p.nav, |this, _, cx| this.heard(cx)).detach();
        let mut out = Rares {
            p, key: None, ranks: None, width: Rc::new(Cell::new(0.)), bases: Arc::default(), pile: vec![], now: Now::default(), panel: Panel::Score, open: false, side: Side::Weights, source: Source::Set, seed: 11,
            pasted: vec![], note: "".into(), drops: vec![], order: vec![], decided: None, over: 0, pinned: None, focus: cx.focus_handle(),
        };
        out.read(cx);
        out
    }
    fn heard(&mut self, cx: &mut Context<Self>) { if self.p.nav.read(cx).on_gear(crate::nav::Gear::Rares) { self.read(cx) } }
    fn read(&mut self, cx: &mut Context<Self>) {
        cx.notify();
        let f = self.p.filter.read(cx);
        if self.key == Some(f.stamp()) { return }
        let (Some(c), Some(eff)) = (f.ctx(), f.eff()) else { return };
        let w = &f.cfg.presets.weights;
        if self.ranks.as_ref().is_none_or(|r| r.0 != w.ranks || r.1 != w.extra) {
            self.bases = Arc::new(base_rows(&c, w));
            self.pile = score::pile(&c, &self.bases, 2000, 7).into_iter().map(|x| x.1).collect();
            self.ranks = Some((w.ranks.clone(), w.extra.clone()));
        }
        let wl = with_line(&c, w, eff.level);
        let s = Scorer::new(c, &wl);
        let mut steps = [0; 5];
        for it in &self.pile { steps[s.step(it) as usize] += 1 }
        let blocks: Vec<_> = f.built.as_ref().map(|b| b.doc.blocks().filter(|b| b.kind == TYPE).collect()).unwrap_or_default();
        let mut own: Vec<(Str, Wk, Wk)> = self.bases.iter().filter_map(|b| Some((b.name.clone(), b.was?, b.rank))).collect();
        own.sort_by_key(|r| r.0.to_lowercase());
        self.now = Now {
            level: eff.level, pins: s.pins().to_vec(), need: wl.need, loud: wl.loud.clone(), held: rung(&c, eff.level).0.is_none(), weights: self.pile.iter().map(|it| s.weight(it)).collect(), steps,
            rules: gear::rules(&blocks), changed: gear::is_changed(w, &Weights::defaults(f.game), f.currency(), f.game), own,
        };
        self.key = Some(f.stamp());
        self.read_drops(cx);
    }
    /// The test drops and their scores.
    pub(super) fn read_drops(&mut self, cx: &mut Context<Self>) {
        let f = self.p.filter.read(cx);
        let (Some(c), Some(eff)) = (f.ctx(), f.eff()) else { return };
        let s = Scorer::new(c, &with_line(&c, &f.cfg.presets.weights, eff.level));
        let live = |row: &BaseRow| self.bases.iter().find(|b| b.name == row.name).cloned().unwrap_or_else(|| row.clone());
        let mine = self.pasted.iter().map(|(row, it, facts)| { let row = live(row); (row.clone(), Item { rank: row.rank, extra: row.extra, ..it.clone() }, facts.clone()) });
        let made: Vec<(BaseRow, Item)> = match self.source {
            Source::Set => SAMPLES.iter().filter_map(|x| score::sample_on(&c, x, &self.bases)).collect(),
            Source::Random => score::pile(&c, &self.bases, 40, self.seed).into_iter().map(|(i, it)| (self.bases[i].clone(), it)).collect(),
            Source::Pasted => vec![],
        };
        let all: Vec<_> = mine.chain(made.into_iter().map(|(row, it)| { let facts = gear::facts_of(&c, &row, &it); (row, it, facts) })).collect();
        self.drops = all.into_iter().map(|(row, it, facts)| {
            let counted = s.counted(&it);
            let terms = score::terms(&c, &it).into_iter().map(|k| (k, counted.contains(&k))).collect();
            Drop { pts: pts(s.weight(&it)), step: s.step(&it), terms, live: s.mult, row, it, facts }
        }).collect();
        self.order = (0..self.drops.len()).collect();
        self.order.sort_by(|a, b| self.drops[*b].pts.total_cmp(&self.drops[*a].pts));
        self.decided = None;
        if self.open { self.decide(cx) }
        cx.notify();
    }
    pub(super) fn paste(&mut self, cx: &mut Context<Self>) {
        self.open = true;
        let text = cx.read_from_clipboard().and_then(|c| c.text()).unwrap_or_default();
        let f = self.p.filter.read(cx);
        let Some(c) = f.ctx() else { return };
        let mut facts = item_facts(&c, &text, None);
        match score::copied(&c, &facts, &self.bases) {
            Some((row, it)) => {
                facts.area_level = Some(83.);
                self.note = "".into();
                self.pasted.insert(0, (row, it, facts));
                self.pasted.truncate(40);
                (self.pinned, self.over) = (None, 0);
            }
            None => self.note = match (&facts.base_type, facts.rarity.as_deref()) { (Some(b), r) if !b.is_empty() => format!("{}: {b}", if r != Some("Rare") { "Not a rare" } else { "Base not in the table" }), _ => "No item text on the clipboard".into() }.into(),
        }
        self.read_drops(cx);
    }
    fn show(&mut self, panel: Panel, cx: &mut Context<Self>) {
        self.panel = if self.panel == panel { Panel::Score } else { panel };
        if self.panel != Panel::Score { self.open = false }
        cx.notify();
    }

    // ---- over the cards ----

    fn top(&self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let ladder = crate::all_loot::strictness(&self.p, false, window, cx);
        let f = self.p.filter.read(cx);
        let w = &f.cfg.presets.weights;
        let (is_on, two, bias, now) = (w.on, f.poe2(), (pts(w.need) - 38.).round(), &self.now);
        let line = points_text(pts(now.need));
        let state = if is_on { format!("{} rules · {}", crate::price::grouped(now.rules.0 as f64), gear::size_text(now.rules.1)) } else { "Off: our own gear rules decide".to_string() };
        let words = format!("Scores white, unidentified magic and unidentified rare gear of item level {}+.\n- Its rarity and base rank give points, plus each thing it has: drop tier, item level, corruption, size, best mark.\n- Under the **line** it hides. Above it, **Normal**, **Big** and **Beam** start where you set them.\n\n{state}. Only this profile; your own rules, build rules and presets still win.", if two { 65 } else { 68 });
        let looks = Channel::ALL.iter().map(|ch| {
            let l = w.look.get(*ch);
            let some = l.iter().take(2).map(|k| k.label().to_lowercase()).collect::<Vec<_>>().join(", ");
            format!("{}: {}", channel(*ch).0.to_lowercase(), if l.is_empty() { "none".into() } else if l.len() > 2 { some + "…" } else { some })
        }).collect::<Vec<_>>().join(" · ");
        let p = self.p.clone();
        let tool = |id: &'static str, sign: char, title: String, lit: bool| icon_button(id, sign, title).border_1().border_color(if lit { ACCENT } else { LINE }).bg(if lit { ACCENT_SOFT } else { PANEL_2 }).when(lit, |d| d.text_color(GOLD_HI));
        div().flex().flex_none().items_center().gap(px(8.))
            .child(toggle("weights-on", is_on, "", on(move |v, _, cx: &mut App| change(&p, cx, |_, w| w.on = v))).tooltip(tip(if is_on { "Weights decide endgame gear" } else { "Off: our own gear rules decide" })))
            .child(info("info", &words)).child(ladder)
            .child(div().placed("bias").body(XS).text_color(DIM).whitespace_nowrap().child(format!("as Strictness{}", if bias != 0. { format!(" {}", points_text(bias)) } else { String::new() }))
                .tooltip(tip(format!("The line is {line} at {}: where Strictness puts it{}. Strictness still moves it.", LEVEL_NAMES[now.level], if bias != 0. { format!(", {} from dragging it", points_text(bias)) } else { String::new() }))))
            .when(bias != 0., |d| d.child(tool("line-back", '\u{f0e2}', "Gear line back to where Strictness puts it".into(), false).on_click(cx.listener(|this, _, _, cx| change(&this.p, cx, |_, w| { w.need = woke_loot::weight_settings::need_default(); w.line_v = 1 })))))
            .child(div().flex_1())
            .child(tool("looks", '\u{f53f}', format!("Looks: {looks}"), self.panel == Panel::Looks).on_click(cx.listener(|this, _, _, cx| this.show(Panel::Looks, cx))))
            .child(tool("legend", '\u{f518}', "Legend: every look a rare can get, and which edge wins".into(), self.panel == Panel::Legend).on_click(cx.listener(|this, _, _, cx| this.show(Panel::Legend, cx))))
            .when(now.changed, |d| d.child(tool("defaults", '\u{f0e2}', "Back to the defaults".into(), false).on_click(cx.listener(|this, _, _, cx| this.p.filter.update(cx, |f, cx| { let g = f.game; f.edit(cx, |c| gear::reset(&mut c.presets.weights, &Weights::defaults(g), &mut c.presets.currency, g)) })))))
            .into_any_element()
    }
    fn ruler(&self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let state = held("gear-ruler-drag", window, cx);
        let now = &self.now;
        let (mut need, mut loud) = (now.need, now.loud.clone());
        if loud.len() < 3 { return div().into_any_element() }
        let clamp_loud = { let l = loud.clone(); move |i: usize, p: f64| js::precision(from_pts(p), 4).max(if i > 0 { l[i - 1] } else { NEED_MIN }).min(if i < 2 { l[i + 1] } else { NEED_MAX * 64. }) };
        let clamp_need = |p: f64| js::precision(from_pts(p), 4).clamp(NEED_MIN, NEED_MAX);
        let drag = state.read(cx).0;
        match drag {
            // Where Small is hidden the line never goes under Normal.
            Some((0, p)) => need = if now.held { clamp_need(p).max(loud[0]) } else { clamp_need(p) },
            Some((i, p)) => loud[i - 1] = clamp_loud(i - 1, p),
            None => {}
        }
        let steps = if drag.is_some() { let mut out = [0; 5]; for x in &now.weights { out[step_of(*x, need, &loud) as usize] += 1 } out } else { now.steps };
        let eff = loud_at(need, &loud);
        let starts = [need, eff[0], eff[1], eff[2]].map(|x| pts(x).round());
        let settled = loud_at(now.need, &now.loud);
        const LOUD: [&str; 3] = ["Normal", "Big", "Beam"];
        let titles = std::array::from_fn(|i| if i == 0 { "Drops under the line are hidden. Drag it to set the Gear line over Strictness; the Strictness slider still moves it.".to_string() } else {
            let i = i - 1;
            let held = settled[i] > now.loud[i];
            format!("Drops scoring {} or more show as {}{}", points_text(pts(settled[i])), LOUD[i], if !held { String::new() } else if i == 0 { ": held at the line, so nothing shows Small".into() } else { format!(": held at {0}, so there's no {0}", LOUD[i - 1]) })
        });
        let (p, level) = (self.p.clone(), now.level);
        let set = on(move |(i, v): (usize, f64), _, cx: &mut App| change(&p, cx, |c, w| if i == 0 { set_line(c, w, clamp_need(v), level) } else { set_loud(c, w, i - 1, clamp_loud(i - 1, v), level) }));
        let all = self.pile.len();
        points_ruler(PointsRuler { id: "gear-ruler", starts, colours: GEAR_CSS, shares: steps.map(|n| gear::share(n, all)), titles }, &state, set, window, cx)
    }

    // ---- the cards ----

    fn row(&self, k: Wk, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let f = self.p.filter.read(cx);
        let Some(c) = f.ctx() else { return div().into_any_element() };
        let r = gear::row(&c, &f.cfg.presets.weights, &self.now.pins, self.now.level, k);
        let (sign, ink) = gear::sign(k);
        let p = self.p.clone();
        let act = on(move |d: RowDo, _, cx: &mut App| change(&p, cx, |c, w| match d {
            RowDo::Set(n) => gear::set_points(&mut w.mult, k, n),
            RowDo::Clear => gear::clear_points(&mut w.mult, k, &default_mult(c.game)),
            RowDo::Pin => gear::flip(&mut w.always, k),
            RowDo::Toggle => gear::flip(&mut w.off, k),
            RowDo::ClearHand => {}
        }));
        let row = ScoreRow { key: k.as_str().into(), label: r.label.into(), short: None, pts: r.pts, sign, ink, art: gear::art(k), moved: r.moved, pinnable: r.pinnable, pinned: r.pinned, title: r.title.map(Into::into), off: r.off, mark: r.mark, clearable: r.clearable, hand: None };
        score_row(&self.p.filter, row, act, window, cx)
    }
    fn case(&self, r: &'static SetRow, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let f = self.p.filter.read(cx);
        let w = &f.cfg.presets.weights;
        // Points you typed since decide over it.
        let step = case_step(w, &f.currency().items, r.name).map(i64::from);
        let pinned = w.case_always.contains(&r.name);
        let hand = step.map(|s| STEP_NAMES[if pinned { s.max(1) } else { s }.clamp(0, 5) as usize]);
        let (sign, ink) = gear::case_sign(r.cat);
        let name = r.name;
        let row = ScoreRow {
            key: format!("case-{name}").into(), label: name.to_string().into(), short: Some(gear::case_short(name).into()), pts: case_pts(w, r), sign, ink, art: gear::case_art(r), moved: false, pinnable: true,
            pinned, hand, off: w.case_off.contains(name), mark: true, clearable: false, title: Some(match hand { Some(h) => format!("{name}: set by hand: {h}, whatever its points. Off: no rule, the rest decides."), None => format!("{name}: its points on this line set its step. Off: no rule, the rest decides.") }.into()),
        };
        let p = self.p.clone();
        let act = on(move |d: RowDo, _, cx: &mut App| if d == RowDo::ClearHand { p.filter.update(cx, |f, cx| f.edit_currency(cx, |c| gear::clear_step(c, name))) } else { change(&p, cx, |_, w| match d {
            RowDo::Set(n) => gear::set_case(w, name, n),
            RowDo::Pin => gear::flip(&mut w.case_always, name.clone()),
            RowDo::Toggle => gear::flip(&mut w.case_off, name.clone()),
            RowDo::Clear | RowDo::ClearHand => {}
        }) });
        score_row(&self.p.filter, row, act, window, cx)
    }
    /// A number on its own in a grid.
    fn cell(&self, k: Wk, title: String, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let v = gear::points_of(&self.p.filter.read(cx).cfg.presets.weights.mult, k).round() + 0.;
        let p = self.p.clone();
        let set = on(move |n: Option<f64>, _: &mut Window, cx: &mut App| change(&p, cx, |c, w| match n { Some(n) => gear::set_points(&mut w.mult, k, n), None => gear::clear_points(&mut w.mult, k, &default_mult(c.game)) }));
        div().placed(k.as_str()).flex().flex_1().min_w_0().justify_center().py(px(1.)).border_1().border_color(LINE).rounded(px(2.)).bg(ca(0, 0.25)).overflow_hidden().text_color(if v < 0. { NEG } else if v == 0. { FAINT } else { GOLD_HI }).tooltip(tip(title))
            .child(points(format!("cell-{}", k.as_str()), v, set, window, cx)).into_any_element()
    }
    fn card(&self, art: Art, title: &'static str, says: &'static str, rows: Vec<AnyElement>, cx: &App) -> Card {
        let height = 28. + 19. * rows.len() as f32 + 6.;
        self.card_of(art, title, says, None, height, div().flex().flex_col().children(rows).into_any_element(), cx)
    }
    fn card_of(&self, art: Art, title: &'static str, says: &'static str, more: Option<AnyElement>, height: f32, body: AnyElement, cx: &App) -> Card {
        let mark = match art { Art::Sign(s) => icon(s, XS).text_color(ACCENT).into_any_element(), Art::Of(a) if a.starts_with('/') => item_picture(a, 14.), Art::Of(a) => picture(self.p.filter.read(cx), a, 14.) };
        let head = div().placed(title).flex().items_center().gap(px(6.)).h(woke_ui::look::tall(22.)).px(px(8.)).mb(px(2.)).border_b_1().border_color(LINE).bg(vertical(ca(0xffffff, 0.04), ca(0xffffff, 0.))).label(XS).text_color(if title == "Veiled" { c(0x00f0be) } else { GOLD_HI })
            .child(mark).child(div().min_w_0().truncate().child(title)).when(!says.is_empty(), |d| d.tooltip(tip(says))).when_some(more, |d, m| d.child(div().flex_1()).child(m));
        (height, div().mb(px(6.)).pb(px(2.)).border_1().border_color(LINE).rounded(px(2.)).bg(ca(0, 0.22)).when(title == "Legacy", |d| d.opacity(0.8)).child(head).child(body).into_any_element())
    }
    fn cards(&self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let f = self.p.filter.read(cx);
        let Some(c) = f.ctx() else { return div().into_any_element() };
        let two = f.poe2();
        // As many as fit at 200 wide, four at most (two in a narrow page).
        let cols = match self.width.get() { w if w <= 0. => 3, w if w <= 760. => 2, w => (((w + 6.) / 206.) as usize).clamp(2, 4) };
        let of = |keys: &'static [Wk]| gear::rows_in(&c, keys).collect::<Vec<_>>();
        let (rank, rarity, ilvl, size, corr, ids, special, links, legacy, quality) = (of(gear::RANK), of(gear::RARITY), of(gear::ILVL), of(gear::SIZE), of(gear::CORR), of(gear::ID_MODS), of(gear::SPECIAL), of(gear::LINKS), of(gear::LEGACY), of(gear::QUALITY));
        let cases = [Group::Kinds, Group::Legacy, Group::Veiled, Group::Temple, Group::League, Group::More].map(|g| gear::cases(&c, g));
        let rows = |this: &Self, keys: Vec<Wk>, window: &mut Window, cx: &mut Context<Self>| keys.into_iter().map(|k| this.row(k, window, cx)).collect::<Vec<_>>();
        let of_cases = |this: &Self, i: usize, window: &mut Window, cx: &mut Context<Self>| cases[i].iter().map(|r| this.case(r, window, cx)).collect::<Vec<_>>();
        let mut top: Vec<Card> = vec![];
        let own = (!self.now.own.is_empty()).then(|| {
            let list = self.now.own.iter().map(|(n, was, to)| format!("{n} {} → {}", gear::rank_text(*was), gear::rank_text(*to))).collect::<Vec<_>>().join(", ");
            let nav = self.p.nav.clone();
            div().placed("own-ranks").flex().items_center().gap(px(3.)).px(px(5.)).border_1().border_color(LINE).rounded(px(2.)).body(XS).text_color(DIM).cursor_pointer().hover(|s| s.text_color(FG)).child(icon('\u{f007}', px(9.))).child(self.now.own.len().to_string())
                .tooltip(tip(format!("Ranks you set: {list}. Click to see them in Base ranks."))).on_click(move |_, _, cx| { cx.stop_propagation(); nav.update(cx, |n, cx| n.pick_gear(crate::nav::Gear::Ranks, cx)) }).into_any_element()
        });
        let h = |n: usize| 28. + 19. * n as f32 + 6.;
        let r = rows(self, rank, window, cx);
        top.push(self.card_of(Art::Sign('\u{f3ed}'), "Base rank", "How good the base is. Set a base's rank in Base ranks, or on a test drop.", own, h(r.len()), div().children(r).into_any_element(), cx));
        let r = rows(self, rarity, window, cx);
        top.push(self.card(Art::Of("Regal Orb"), "Rarity", "", r, cx));
        let r = rows(self, ilvl, window, cx);
        top.push(self.card(Art::Of("Orb of Alchemy"), "Item level", "", r, cx));
        let r = rows(self, size, window, cx);
        top.push(self.card(Art::Sign('\u{f009}'), "Size and age", "", r, cx));
        let r = self.tiers(window, cx);
        top.push(self.card_of(Art::Of("Chaos Orb"), "Drop tier", "The game's drop tier for the base and item level", None, 98., r, cx));
        let r = rows(self, corr, window, cx);
        top.push(self.card(Art::Of("Vaal Orb"), "Corruption", "", r, cx));
        if !two {
            let r = rows(self, ids, window, cx);
            top.push(self.card(Art::Of("Scroll of Wisdom"), "Identified mods", "Mods from Price check's list of valuable mods. Great: a top 5 mod at tier 1. Good: tier 2, or another at tier 1. Fair: one tier lower.", r, cx));
            let r = of_cases(self, 0, window, cx);
            top.push(self.card(Art::Of("Thief's Trinket"), "Item kinds", "Not rare gear: their points are their whole score", r, cx));
        }
        let mut marks: Vec<Card> = vec![];
        let r = rows(self, special, window, cx);
        marks.push(self.card(Art::Of("Fracturing Orb"), "Special", "", r, cx));
        let r = self.quality(quality, window, cx);
        marks.push(self.card_of(Art::Of("Blacksmith's Whetstone"), "Quality", "Points for each % of quality over 20: in order, each at least the one before. Empty a box for the one before's value.", None, 78., r, cx));
        if !two {
            let r = rows(self, links, window, cx);
            marks.push(self.card(Art::Of("Orb of Fusing"), "Sockets", "", r, cx));
            let mut r = rows(self, legacy, window, cx);
            r.extend(of_cases(self, 1, window, cx));
            marks.push(self.card(Art::Of("Simulacrum Splinter"), "Legacy", "Marks from past leagues: still scored when one drops", r, cx));
            for (i, art, title, says) in [(2, gear::VEILED, "Veiled", "Veiled mods"), (3, gear::TEMPLE, "Temple", "Temple mods"), (4, gear::DELVE, "Delve, beasts, mercenaries", "Delve, beast and mercenary mods"), (5, "Vaal Orb", "More special gear", "Special gear's rules for fractured, corrupted, enchanted and influenced gear")] {
                let r = of_cases(self, i, window, cx);
                marks.push(self.card(Art::Of(art), title, says, r, cx));
            }
        }
        div().flex().flex_col().gap(px(6.)).child(columns(top, cols))
            .child(div().relative().pt(px(18.)).px(px(5.)).border_1().border_dashed().border_color(ca(0xc8a565, 0.55)).rounded(px(2.)).bg(ca(0xc8a565, 0.035))
                .child(div().placed("best").absolute().top(px(2.)).left(px(8.)).flex().items_center().gap(px(5.)).label(XS).text_color(GOLD_HI).child(icon('\u{f005}', XS)).child("Best one counts").tooltip(tip("A drop with several of these scores only its biggest. None count on corrupted or mirrored gear.")))
                .child(columns(marks, cols))).into_any_element()
    }
    fn tiers(&self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let line = || div().flex().items_center().gap(px(3.));
        let heads = line().child(div().flex_none().w(woke_ui::look::wide(34.))).children((1..=5).map(|n| div().placed(n as usize).flex().flex_1().justify_center().text_color(FAINT).child(if n == 1 { "None".to_string() } else { format!("T{n}") }).tooltip(tip(if n == 1 { "No drop tier: the label shows no tier".to_string() } else { format!("Tier {n}") }))));
        let rows: Vec<_> = gear::TIERS.iter().map(|(label, ink, keys)| line().child(div().flex_none().w(woke_ui::look::wide(34.)).text_color(c(*ink)).child(*label)).children(keys.iter().map(|k| self.cell(*k, format!("{label}, {}", k.label()), window, cx)).collect::<Vec<_>>())).collect();
        div().flex().flex_col().gap(px(3.)).px(px(8.)).pt(px(3.)).pb(px(4.)).body(XS).child(heads).children(rows).into_any_element()
    }
    fn quality(&self, keys: Vec<Wk>, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let line = || div().flex().items_center().gap(px(2.));
        let heads = line().children(keys.iter().map(|k| div().flex().flex_1().min_w_0().justify_center().text_color(FAINT).child(k.label().replace('%', ""))));
        let cells: Vec<_> = keys.iter().map(|k| self.cell(*k, format!("Quality {}", k.label()), window, cx)).collect();
        div().flex().flex_col().gap(px(2.)).px(px(6.)).pt(px(3.)).pb(px(4.)).body(px(10.)).child(heads).child(line().children(cells)).into_any_element()
    }

    // ---- looks ----

    fn looks(&self, cx: &mut Context<Self>) -> AnyElement {
        let f = self.p.filter.read(cx);
        let Some(c) = f.ctx() else { return div().into_any_element() };
        let look = f.cfg.presets.weights.look.clone();
        let unused: Vec<Look> = Look::ALL.iter().copied().filter(|k| *k != Look::Exotop && score::look_in_game(&c, *k) && !Channel::ALL.iter().any(|ch| look.get(*ch).contains(k))).collect();
        div().flex().flex_col().gap(px(4.)).children(Channel::ALL.iter().map(|ch| {
            let ch = *ch;
            let (name, job) = channel(ch);
            let list = look.get(ch).clone();
            let score_at = list.iter().position(|k| *k == Look::Score);
            let chips = list.iter().copied().enumerate().filter(|(_, k)| score::look_in_game(&c, *k)).map(|(i, k)| {
                let dead = gear::is_dead(&list, ch, i);
                let title = if dead { format!("{}: under the score step, which always sets the background, so it never shows", k.label()) } else {
                    format!("{}: rank {} for {}. Drag to move.{}", k.label(), i + 1, match ch { Channel::Bg => "background", Channel::Text => "text colour", Channel::Border => "border" }, if k != Look::Score && score_at.is_some_and(|at| at > i) { " Above the score step, it doubles the rules or more." } else { "" })
                };
                look_chip(k).placed((ch.as_str(), i)).group("chip").when(dead, |d| d.opacity(0.45)).cursor_grab().tooltip(tip(title)).child(div().text_color(FAINT).child((i + 1).to_string())).child(swatch(k)).child(k.label())
                    .child(div().placed("x").text_color(FAINT).opacity(0.).group_hover("chip", |s| s.opacity(1.)).hover(|s| s.text_color(FG)).child(icon('\u{f00d}', px(9.))).on_click(cx.listener(move |this, _, _, cx| { cx.stop_propagation(); change(&this.p, cx, |_, w| gear::move_look(w, k, None, None)) })))
                    .on_drag(Dragged(k), |d, _, _, cx| cx.new(|_| Dragged(d.0)))
                    .on_drop(cx.listener(move |this, d: &Dragged, _, cx| { let k = d.0; cx.stop_propagation(); change(&this.p, cx, |_, w| gear::move_look(w, k, Some(ch), Some(i))) }))
            }).collect::<Vec<_>>();
            let add = (!unused.is_empty()).then(|| {
                let (spot, popups, p, unused) = (crate::parts::bits::Spot::default(), self.p.popups.clone(), self.p.clone(), unused.clone());
                let at = spot.clone();
                look_chip(Look::Score).placed((ch.as_str(), 99usize)).border_dashed().cursor_pointer().text_color(DIM).hover(|s| s.text_color(FG)).child(spot.mark()).child("+").tooltip(tip(format!("Add to {}", name.to_lowercase())))
                    .on_click(move |_, _, cx| {
                        let (inner, p, unused) = (popups.clone(), p.clone(), unused.clone());
                        popups.update(cx, |x, cx| x.toggle(format!("add-look-{}", ch.as_str()), at.under(), cx, move |_, _| {
                            let entries = unused.iter().map(|k| { let (p, k) = (p.clone(), *k); crate::parts::popup::Entry::from(crate::parts::popup::item(k.label(), on(move |(), _, cx: &mut App| change(&p, cx, |_, w| gear::move_look(w, k, Some(ch), None)))).sign('\u{f0c8}').ink(c_(gear::swatch(k)[0]))) }).collect();
                            crate::parts::popup::menu(&inner, entries)
                        }));
                    })
            });
            div().placed(name).flex().items_start().gap(px(6.)).p(px(3.)).border_1().border_dashed().border_color(crate::parts::bits::NONE).rounded(px(2.)).bg(ca(0, 0.22)).tooltip(tip(job))
                .drag_over::<Dragged>(|s, _, _, _| s.border_color(ACCENT)).on_drop(cx.listener(move |this, d: &Dragged, _, cx| { let k = d.0; change(&this.p, cx, |_, w| gear::move_look(w, k, Some(ch), None)) }))
                .child(div().flex_none().w(px(104.)).body(XS).semibold().text_color(FG).child(name)).child(div().flex().flex_1().flex_wrap().items_center().gap(px(3.)).children(chips).children(add))
        })).into_any_element()
    }
}
type Card = (f32, AnyElement);
#[derive(Clone, Copy)]
enum Art { Sign(char), Of(&'static str) }
fn c_(hex: u32) -> gpui::Rgba { c(hex) }
pub(super) fn channel(ch: Channel) -> (&'static str, &'static str) {
    match ch { Channel::Border => ("Border", "The best special mark"), Channel::Bg => ("Background", "How good it is, at a glance"), Channel::Text => ("Text colour", "What kind of item it is") }
}
pub(super) fn swatch(k: Look) -> gpui::Div {
    let list = gear::swatch(k);
    let d = div().flex().flex_none().size(px(10.)).rounded(px(2.)).overflow_hidden().border_1().border_color(ca(0, 0.5));
    if let [one] = list { return d.bg(c(*one)) }
    d.children(list.windows(2).map(|w| div().flex_1().h_full().bg(linear_gradient(90., linear_color_stop(c(w[0]), 0.), linear_color_stop(c(w[1]), 1.)))))
}
fn look_chip(_: Look) -> gpui::Div { div().relative().flex().flex_none().items_center().gap(px(4.)).body(XS).h(woke_ui::look::tall(18.)).px(px(6.)).rounded(px(2.)).bg(PANEL).border_1().border_color(LINE).whitespace_nowrap() }
/// A look chip under the mouse.
struct Dragged(Look);
impl Render for Dragged { fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement { look_chip(self.0).text_color(FG).child(swatch(self.0)).child(self.0.label()) } }
/// The cards in even columns, in order.
fn columns(cards: Vec<Card>, n: usize) -> gpui::Div {
    let counts = gear::pack(&cards.iter().map(|x| x.0).collect::<Vec<_>>(), n);
    let mut cards = cards.into_iter();
    let mut cols: Vec<_> = counts.iter().map(|k| div().flex().flex_col().flex_1().min_w_0().children(cards.by_ref().take(*k).map(|x| x.1).collect::<Vec<_>>())).collect();
    while cols.len() < n { cols.push(div().flex_1().min_w_0()) }
    div().flex().items_start().gap(px(6.)).children(cols)
}

impl Render for Rares {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let top = self.top(window, cx);
        let ruler = self.ruler(window, cx);
        let body = match self.panel { Panel::Score => self.cards(window, cx), Panel::Looks => self.looks(cx), Panel::Legend => legend(&self.p, &self.bases, cx) };
        let side = if self.open { self.preview(cx) } else { self.ajar(cx) };
        let (width, me) = (self.width.clone(), cx.entity());
        div().track_focus(&self.focus).on_key_down(cx.listener(|this, e: &gpui::KeyDownEvent, _, cx| if e.keystroke.modifiers.control && e.keystroke.key == "v" { this.paste(cx); cx.stop_propagation() }))
            .flex().flex_col().size_full().min_h_0().gap(px(6.)).px(px(10.)).pt(px(6.)).pb(px(8.)).child(top).child(ruler)
            .child(div().relative().flex().flex_col().flex_1().min_h_0()
                .child(div().placed("gear-body").flex_1().min_h_0().overflow_y_scroll().pr(px(64.)).child(div().relative().child(canvas(move |b, _, cx| if (width.get() - f32::from(b.size.width)).abs() > 0.5 { width.set(f32::from(b.size.width)); me.update(cx, |_, cx| cx.notify()) }, |_, _, _, _| ()).absolute().size_full()).child(body))).child(side))
    }
}
