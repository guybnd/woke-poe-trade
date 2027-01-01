//! The item's own controls (CraftSetup.vue), and crafting from scratch (CraftScratch.vue): type and
//! base, rarity, item level and quality.
use super::{CraftWindow, U};
use super::bits::*;
use crate::catalysts;
use crate::engine::{INFUSED, magic_only};
use crate::feature::{Bases, Do, State};
use crate::item::Rarity;
use crate::setup::{CraftBase, CraftType, Defence};
use crate::sim::free_sockets;
use crate::text::s;
use gpui::{AnyElement, App, Context, Div, Entity, FocusHandle, Focusable, Render, ScrollEvent, SharedString, Stateful, Subscription, UniformListScrollHandle, Window, div, prelude::*, px, relative, uniform_list};
use std::rc::Rc;
use std::sync::Arc;
use woke_base::names::by_name;
use woke_net::js::{num, to_fixed};
use woke_ui::look::{row_height, wide};
use woke_ui::parts::bits::{Spot, icon_button, keys};
use woke_ui::parts::choose::{choose, number_box};
use woke_ui::parts::look::*;
use woke_ui::parts::on;
use woke_ui::parts::reach::ByKey as _;
use woke_ui::parts::scrollbar::scrollbar;
use woke_ui::parts::slider::{Range, slider};
use woke_ui::parts::states::chip_button;
use woke_ui::places::{Placed as _, word};
use woke_ui::text_input::{Field, FieldEvent, wheel};
use woke_ui::widgets::{button, tip};

const MAX_LEVEL: i32 = 100;
/// Levels where tiers open.
const TICKS: [i32; 5] = [68, 75, 82, 84, 86];
const QUICK: [i32; 4] = [68, 75, 82, 86];
const TYPES: &str = "craft-types";
const BASES: &str = "craft-bases";

/// What the next item from scratch starts as; nothing yet: the last one's.
#[derive(Default)]
pub struct Start { base: Option<String>, level: Option<i32> }

type Picked = Rc<dyn Fn(&str, &mut Window, &mut App)>;
fn strip_box() -> Div { div().relative().flex().flex_none().flex_wrap().items_center().gap_x(px(8.)).gap_y(px(4.)).px(px(8.)).py(px(4.)).border_1().border_color(FRAME).rounded(px(3.)).bg(BOX_GROUND) }
fn lab(text: &'static str) -> Div { div().flex_none().label(SM).text_color(DIM).whitespace_nowrap().child(text) }
fn turned(e: &ScrollEvent, up: bool) -> i32 { (if up { 1 } else { -1 }) * if e.modifiers.shift { 5 } else { 1 } }

/// One type's bases as rows: its art, level, numbers and implicit; defence toggles, a search, best first or by level.
pub struct Pick { all: Arc<Vec<CraftBase>>, category: String, now: Option<String>, on: Vec<Defence>, by_level: bool, field: Entity<Field>, scroll: UniformListScrollHandle, width: f32, pick: Picked, focus: FocusHandle, _heard: Subscription }
impl Focusable for Pick { fn focus_handle(&self, _: &App) -> FocusHandle { self.focus.clone() } }
impl Pick {
    fn new(all: Arc<Vec<CraftBase>>, category: String, now: Option<String>, width: f32, pick: Picked, w: &mut Window, cx: &mut Context<Self>) -> Pick {
        let field = cx.new(|cx| Field::new("Search bases or implicits…", w, cx));
        let heard = cx.subscribe(&field, |_, _, _: &FieldEvent, cx| cx.notify());
        w.focus(&field.focus_handle(cx), cx);
        Pick { all, category, now, on: vec![], by_level: false, field, scroll: UniformListScrollHandle::new(), width, pick, focus: cx.focus_handle(), _heard: heard }
    }
    fn shown(&self, cx: &App) -> Vec<usize> {
        let words: Vec<String> = self.field.read(cx).text().to_lowercase().split_whitespace().map(String::from).collect();
        let mut out: Vec<usize> = self.all.iter().enumerate().filter(|(_, b)| b.category == self.category && b.fits(&self.on) && words.iter().all(|w| b.name.to_lowercase().contains(w) || b.implicits.iter().any(|l| l.to_lowercase().contains(w)))).map(|x| x.0).collect();
        out.sort_by(|a, b| {
            let (a, b) = (&self.all[*a], &self.all[*b]);
            let (rank, level) = (b.rank.total_cmp(&a.rank), b.level.cmp(&a.level));
            if self.by_level { level.then(rank) } else { rank.then(level) }.then_with(|| by_name(&a.name, &b.name))
        });
        out
    }
}
fn dot(d: Defence) -> Div { div().flex_none().size(px(8.)).rounded_full().bg(c([0xd05a4a, 0x5fb85a, 0x5a8fe0, 0xc9a14a][d as usize])) }
fn row(b: &CraftBase, n: usize, now: bool, pick: &Picked) -> Stateful<Div> {
    let (pick, name) = (pick.clone(), b.name.clone());
    let range = |lo: f64, hi: f64| format!("{}–{}", num(lo), num(hi));
    let faint = |t: String| div().text_color(DIM).child(t);
    let implicit = b.implicits.join(" · ");
    to_pick(div().placed(("base", n)), &b.name, 400).flex().w_full().h(row_height()).items_center().gap(px(8.)).px(px(8.)).body(MD).border_b_1().border_color(LINE_SOFT).cursor_pointer().hover(|s| s.bg(ROW_LIT)).when(now, |d| d.bg(CHIP_ON).text_color(GOLD))
        .on_click(move |_, w, cx| pick(&name, w, cx))
        .child(div().flex().flex_none().w(px(28.)).justify_center().child(pic(&b.name, 24., '\u{f1b2}'))).child(div().relative().flex_none().w(wide(190.)).truncate().children(word(|| b.name.clone())).child(b.name.clone()))
        .child(div().flex().flex_none().w(wide(46.)).justify_end().num(SM).text_color(DIM).child(if b.level > 0 { format!("lvl {}", b.level) } else { String::new() }))
        .child(div().flex().flex_none().items_center().gap(px(8.)).num(SM).whitespace_nowrap().map(|d| match &b.weapon {
            Some(x) => d.child(range(x.hit.0, x.hit.1)).children(x.ele.iter().map(|(kind, lo, hi)| div().text_color(match kind.as_str() { "fire" => c(0xe0703a), "cold" => c(0x5aa6e0), "lightning" => c(0xe8d04a), _ => c(0xc45ad0) }).child(format!("+{}", range(*lo, *hi)))))
                .child(faint(format!("{}/s", to_fixed(x.aps, 2)))).child(faint(format!("{}% crit", num(x.crit)))).child(div().semibold().child(format!("{} pDPS", num(x.dps)))).when(x.edps > 0., |d| d.child(faint(format!("+{} {}", num(x.edps), if let [(one, ..)] = &x.ele[..] { one } else { "ele" })))),
            None => d.children(b.defences.iter().map(|k| div().flex().items_center().gap(px(4.)).child(dot(*k)).child(b.props.iter().find_map(|p| p.strip_prefix(k.line())?.strip_prefix(':')).unwrap_or_default().trim().to_owned()))),
        }))
        .child(div().flex_1().min_w_0().truncate().body(SM).text_color(MAGIC).child(implicit))
}
impl Render for Pick {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let kinds: Vec<Defence> = Defence::ALL.into_iter().filter(|d| self.all.iter().any(|b| b.category == self.category && b.defences.contains(d))).collect();
        let shown = self.shown(cx);
        let (count, all, now, pick) = (shown.len(), self.all.clone(), self.now.clone(), self.pick.clone());
        let focused = self.field.read(cx).is_focused(w);
        let bar = div().flex().flex_none().items_center().gap(px(8.))
            .when(kinds.len() > 1, |d| d.child(div().flex().flex_none().gap(px(3.)).children(kinds.into_iter().map(|k| {
                let on = self.on.contains(&k);
                chip_button(SharedString::from(format!("def-{}", k.name())), on).child(dot(k)).child(k.name()).tooltip(tip(format!("Only {} bases; turn on two for that hybrid", k.name())))
                    .on_click(cx.listener(move |this, _, _, cx| { if on { this.on.retain(|x| *x != k) } else { this.on.push(k) } this.scroll.scroll_to_item(0, gpui::ScrollStrategy::Top); cx.notify() }))
            }))))
            .child(field_box(&self.field, focused).flex_1().min_w(px(96.)))
            .children([(false, "Best", "Highest physical DPS (base, before mods) or defences first"), (true, "Level", "Highest drop level first")].map(|(by, label, says)| chip_button(label, self.by_level == by).child(label).tooltip(tip(says)).on_click(cx.listener(move |this, _, _, cx| { this.by_level = by; cx.notify() }))));
        let handle = self.scroll.0.borrow().base_handle.clone();
        let height = (row_height() * count as f32).min(px(352.));
        let list = if count == 0 { small("No base matches. Turn a toggle off.").p(px(8.)).into_any_element() } else {
            div().relative().child(uniform_list("base-list", count, move |range, _, _| range.map(|n| { let b = &all[shown[n]]; row(b, n, now.as_ref() == Some(&b.name), &pick) }).collect()).track_scroll(&self.scroll).h(height)).child(scrollbar("bases-bar", &handle, w, cx)).into_any_element()
        };
        popup_box(self.width).track_focus(&self.focus).child(bar).child(div().border_1().border_color(LINE).rounded(px(2.)).overflow_hidden().child(list))
    }
}
fn popup_box(width: f32) -> Div { div().flex().flex_col().gap(px(4.)).w(px(width)).p(px(8.)).bg(ca(0x0a0806, 0.98)).border_1().border_color(FRAME).rounded(px(3.)).shadow(vec![shadow(0., 8., 24., 0., ca(0, 0.6), false)]).body(MD).text_color(FG) }

/// The types in their groups, with a base's art and how many bases each has.
fn types(groups: &[(&'static str, Vec<CraftType>)], now: &str, width: f32, pick: Picked) -> AnyElement {
    let across = ((width - 16.) / 180.).floor().max(1.);
    let each = (width - 18. - 12. * (across - 1.)) / across;
    popup_box(width).child(div().flex().flex_wrap().gap_x(px(12.)).gap_y(px(8.)).children(groups.iter().map(|(name, list)| div().flex().flex_col().w(px(each)).child(div().mb(px(2.)).pb(px(1.)).border_b_1().border_color(LINE).label(SM).text_color(GOLD).child(*name))
        .children(list.iter().map(|t| { let (pick, c) = (pick.clone(), t.category.clone());
            div().placed(SharedString::from(format!("type-{}", t.category))).flex().items_center().gap(px(4.)).px(px(4.)).py(px(1.)).border_1().rounded(px(2.)).cursor_pointer().reach().map(|d| if t.category == now { d.border_color(ACCENT).text_color(GOLD).bg(CHIP_ON) } else { d.border_color(NONE).hover(|s| s.bg(ROW_LIT)) })
                .child(pic(&t.icon, 18., '\u{f1b2}')).child(div().relative().flex_1().min_w_0().truncate().children(word(|| t.label.clone())).child(t.label.clone())).child(div().num(XS).text_color(FAINT).child(t.count.to_string())).on_click(move |_, w, cx| pick(&c, w, cx))
        }))))).into_any_element()
}

/// Type, then Base: picking a type opens its bases. They open under `strip`, as wide as it.
fn item_pick(this: &CraftWindow, bases: &Bases, now: Option<&str>, strip: &Spot, pick: Picked, cx: &mut Context<CraftWindow>) -> Div {
    let of = |name: &str| bases.all.iter().find(|b| b.name == name).map(|b| b.category.clone());
    let open = this.at.popups.read(cx).is_open(BASES);
    let category = this.pick.as_ref().filter(|_| open).map(|p| p.read(cx).category.clone()).or_else(|| of(now?)).unwrap_or_else(|| "Body Armour".into());
    let kind = bases.types.iter().flat_map(|g| &g.1).find(|t| t.category == category);
    let me = cx.weak_entity();
    let show_bases = {
        let (me, bases, now, strip, popups) = (me.clone(), bases.clone(), now.map(String::from), strip.clone(), this.at.popups.clone());
        Rc::new(move |category: &str, toggle: bool, w: &mut Window, cx: &mut App| {
            let width = f32::from(strip.get().size.width).max(320.);
            let done: Picked = { let (pick, popups) = (pick.clone(), popups.clone()); Rc::new(move |name, w, cx| { popups.update(cx, |p, cx| p.close(cx)); pick(name, w, cx) }) };
            let new = cx.new(|cx| Pick::new(bases.all.clone(), category.to_owned(), now.clone(), width, done, w, cx));
            let _ = me.update(cx, |this, cx| { this.pick = Some(new.clone()); cx.notify() });
            let draw = move |_: &mut Window, _: &mut App| new.clone().into_any_element();
            popups.update(cx, |p, cx| if toggle { p.toggle(BASES, strip.under(), cx, draw) } else { p.show(BASES, strip.under(), cx, draw) });
        })
    };
    let open_types = {
        let (groups, now, strip, popups, bases) = (bases.types.clone(), category.clone(), strip.clone(), this.at.popups.clone(), show_bases.clone());
        move |_: &gpui::ClickEvent, _: &mut Window, cx: &mut App| {
            cx.stop_propagation();
            let (groups, now, bases, width) = (groups.clone(), now.clone(), bases.clone(), f32::from(strip.get().size.width).max(320.));
            let pick: Picked = Rc::new(move |c, w, cx| bases(c, false, w, cx));
            popups.update(cx, |p, cx| p.toggle(TYPES, strip.under(), cx, move |_, _| types(&groups, &now, width, pick.clone())));
        }
    };
    let down = || icon('\u{f0d7}', XS).text_color(DIM);
    div().flex().flex_none().min_w_0().gap(px(4.))
        .child(button("craft-type").reach().max_w(px(192.)).tooltip(tip("Type of item")).children(kind.map(|t| pic(&t.icon, 18., '\u{f1b2}'))).child(div().min_w_0().truncate().child(kind.map_or("Type".into(), |t| t.label.clone()))).child(down()).on_click(open_types))
        .child(button("craft-base").reach().min_w(px(176.)).max_w(px(272.)).justify_start().tooltip(tip(now.map_or("Pick a base".into(), |n| format!("Base: {n}")))).children(now.map(|n| pic(n, 18., '\u{f1b2}'))).child(div().flex_1().min_w_0().truncate().when(now.is_none(), |d| d.text_color(DIM)).child(now.unwrap_or("Pick a base").to_owned())).child(down())
            .on_click(move |_, w, cx| { cx.stop_propagation(); show_bases(&category, true, w, cx) }))
}

/// What a click on a rarity changes besides it.
fn rarity_title(u: &U, r: Rarity) -> Option<String> {
    let (b, i) = (&u.b, &u.b.item);
    let name = r.word();
    let name = format!("{}{}", name[..1].to_uppercase(), &name[1..]);
    if r == i.rarity { None } else if !b.can_reset { Some(format!("Craft has no mod list for {}", i.base)) } else if r == Rarity::Rare && magic_only(i.kind.as_deref()) { Some("It can only be Normal or Magic".into()) }
    else if i.rarity == Rarity::Unique { Some(format!("Its base as a {name} item, with no mods")) } else { i.corrupted.then(|| format!("Make it {name}, uncorrupted")) }
}
/// The item's level: typed, turned with the wheel, dragged, or one where tiers open.
fn level(u: &U, w: &mut Window, cx: &mut App) -> Vec<AnyElement> {
    let now = u.own.level.unwrap_or(u.b.item.level);
    let set = |tell: super::Tell| on(move |v: f64, _: &mut Window, _: &mut App| tell(Do::Level((v.round() as i32).clamp(1, MAX_LEVEL))));
    let turn = |id: &'static str| { let me = u.me.clone(); move |e: &ScrollEvent, _: &mut Window, cx: &mut App| if let Some(up) = wheel::notch(id, e, cx) { let to = (now + turned(e, up)).clamp(1, MAX_LEVEL); let _ = me.update(cx, |this, cx| this.turn_level(to, cx)); } };
    // It spans the levels that matter for crafting, and widens to reach another.
    let (lo, hi) = (now.min(60), now.max(88));
    let typed = number_box("ilvl", woke_ui::steps::Steps::within(1., MAX_LEVEL as f64).keys_only().at(now as f64), 44., set(u.tell.clone()), w, cx);
    let (at, bar) = slider("ilvl-range", now as f64, Range { min: lo as f64, max: hi as f64, step: 1. }, false, set(u.tell.clone()), w, cx);
    let ticks = TICKS.iter().enumerate().map(|(k, n)| {
        let (n, from, pool) = (*n, if k > 0 { TICKS[k - 1] } else { 0 }, u.b.pool.clone());
        let title = move || {
            let mut open: Vec<_> = pool.mods.iter().filter(|m| m.level > from && m.level <= n && m.weight > 0.).collect();
            open.sort_by_key(|m| (m.tier, -m.level));
            let mut out = format!("Item level {n}");
            if !open.is_empty() { out += &format!(": {} tier{} open above {from}", open.len(), s(open.len())) }
            for m in open.iter().take(8) { out += &format!("\nT{} {}", m.tier, one_line(&m.text)) }
            if open.len() > 8 { out += &format!("\n…{} more", open.len() - 8) }
            out
        };
        div().absolute().top_0().left(relative((n - lo) as f32 / (hi - lo) as f32)).child(div().absolute().left_0().top(px(-4.)).w(px(1.)).h(px(4.)).bg(FRAME_HI))
            .child(div().placed(("ilvl-tick", n as usize)).ml(px(-9.)).w(px(18.)).flex().justify_center().num(XS).line_height(px(14.)).cursor_pointer().text_color(if at == n as f64 { GOLD_HI } else if n as f64 <= at { DIM } else { FAINT }).hover(|s| s.text_color(GOLD_HI)).child(n.to_string())
                .tooltip(move |w, cx| tip(title())(w, cx)).on_click({ let (still, set) = (u.own(|o| o.level = None), u.click(move || Do::Level(n))); move |e, w, cx| { still(cx); set(e, w, cx) } }))
    });
    vec![
        lab("ilvl").into_any_element(),
        div().placed("ilvl-box").child(typed).on_scroll(turn("ilvl")).tooltip(tip("[[Scroll]] or type to change\n[[Shift + Scroll]] 5 at a time")).into_any_element(),
        div().placed("ilvl-slider").relative().flex().flex_col().w(px(160.)).flex_grow(1000.).max_w(px(256.)).pb(px(14.)).on_scroll(turn("ilvl-range")).child(div().flex().child(bar)).child(div().absolute().left_0().right_0().bottom_0().h(px(14.)).children(ticks)).into_any_element(),
    ]
}
/// The item's own controls in one strip.
pub fn strip(this: &CraftWindow, u: &U, w: &mut Window, cx: &mut Context<CraftWindow>) -> AnyElement {
    let (b, i) = (&u.b, &u.b.item);
    let spot = Spot::default();
    let unique = i.rarity == Rarity::Unique;
    let pick = match (&u.s.bases, unique) {
        (_, true) => lab("Make it"),
        (Some(bases), _) => { let tell = u.tell.clone(); item_pick(this, bases, Some(&i.base), &spot, Rc::new(move |n, _, _| tell(Do::Base(n.to_owned()))), cx) }
        _ => div(),
    };
    let rarities = [Rarity::Normal, Rarity::Magic, Rarity::Rare].map(|r| {
        let (on, off) = (i.rarity == r, !b.can_reset || (r == Rarity::Rare && magic_only(i.kind.as_deref())));
        let ink = super::frame::inks(r).0;
        div().placed(SharedString::from(format!("rarity-{}", r.word()))).flex_none().pb(px(1.)).px(px(1.)).label(MD).border_b_2().map(|d| if on { d.text_color(ink).border_color(ink) } else { d.text_color(FAINT).border_color(NONE).when(!off, |d| d.cursor_pointer().reach().hover(|s| s.text_color(DIM))) }).when(off && !on, |d| d.opacity(0.6))
            .child(match r { Rarity::Normal => "Normal", Rarity::Magic => "Magic", _ => "Rare" }).when_some(rarity_title(u, r), |d, t| d.tooltip(tip(t))).when(!off, |d| d.on_click(u.click(move || Do::Rarity(r))))
    });
    let dot = || div().text_color(FAINT).child("·");
    // A catalyst's type; on jewellery its quality is all there is.
    let catalyst = (!unique && i.takes_catalysts()).then(|| {
        let (tell, off) = (u.tell.clone(), if i.jewellery() { "No catalyst" } else { "Armour's own" });
        let types = std::iter::once((None, off.into())).chain(catalysts::all(i.game).iter().map(|x| (Some(x.1), x.1.into()))).collect();
        choose("quality-type", &i.catalyst, types, &this.at.popups, on(move |t: Option<&'static str>, _: &mut Window, _: &mut App| tell(Do::Catalyst(t))))
            .tooltip(tip("Which modifiers its quality raises: a catalyst's type. Picking one sets it to the most it takes."))
    });
    let quality = (!unique && (b.has_quality || i.takes_catalysts())).then(|| {
        let (tell, wheel_tell, q) = (u.tell.clone(), u.tell.clone(), i.quality);
        let top = i.top_quality();
        let past = if i.infusable() { top + INFUSED } else { top };
        let most = past.max(q);
        let row = div().flex().flex_none().items_center().gap(px(6.)).child(dot()).child(lab("Quality")).children(catalyst);
        if i.jewellery() && i.catalyst.is_none() { return row }
        row.child(div().placed("quality-box").flex().items_center().gap(px(2.)).child(number_box("quality", woke_ui::steps::Steps::within(0., most as f64).keys_only().at(q as f64), 40., on(move |v: f64, _: &mut Window, _: &mut App| tell(Do::Quality((v.round() as i32).clamp(0, most)))), w, cx)).child(div().num(SM).text_color(DIM).child("%")).tooltip(tip("An exceptional base drops with up to 30%\n[[Scroll]] or type to change"))
                .on_scroll(move |e: &ScrollEvent, _, cx| if let Some(up) = wheel::notch("quality", e, cx) { let to = (q + if up { 1 } else { -1 }).clamp(0, most); if to != q { wheel_tell(Do::Quality(to)) } }))
            .children([0, top, past].into_iter().take(if past > top { 3 } else { 2 }).map(|n| chip_button(("quality-set", n as usize), q == n).child(n.to_string()).on_click(u.click(move || Do::Quality(n)))))
    });
    let sockets = (!unique && b.sockets).then(|| {
        let (now, full) = (i.sockets, i.sockets - free_sockets(i));
        div().flex().flex_none().items_center().gap(px(6.)).child(dot()).child(lab("Sockets")).children((0..=b.most_sockets()).chain(Some(now).filter(|n| *n > b.most_sockets())).map(|n| {
            let off = n < full;
            chip_button(("sockets-set", n as usize), now == n).child(n.to_string()).when(off, |d| d.opacity(0.5)).when(!off, |d| d.on_click(u.click(move || Do::Sockets(n - now))))
                .tooltip(tip(if n < full { "Take its runes out first" } else { "How many augment sockets it has. An exceptional base drops with one more than usual: 2, or 3 on body armour and two-handed weapons." }))
        })).child(button("runes").reach().child(pic(super::sockets::PICTURE, 18., '\u{f3a5}')).child("Runes").on_click(u.click(|| Do::View(crate::bench::View::Sockets))))
    });
    let white = b.can_reset && !(i.rarity == Rarity::Normal && !i.corrupted && i.mods.is_empty());
    strip_box().child(spot.mark()).child(pick).child(div().flex().flex_none().gap(px(8.)).px(px(4.)).children(rarities))
        .when(!unique, |d| d.child(dot()).children(level(u, w, cx))).children(quality).children(sockets).child(grow())
        .child(button("uncorrupt").reach().child(if i.sanctified { "Unsanctify" } else { "Uncorrupt" }).off(!i.finished()).tooltip(tip(if i.sanctified { "As it was before it was sanctified. A copied item: its numbers stay" } else { "As it was before it was corrupted. A copied item: its corruption's own lines come off" })).when(i.finished(), |d| d.on_click(u.click(|| Do::Uncorrupt))))
        .child(icon_button("white", '\u{f12d}', "Back to white: takes every mod off, and any corruption").off(!white).when(white, |d| d.on_click(u.click(|| Do::White)))).into_any_element()
}

/// No item yet: a line on why, then a base and a level to start from.
pub fn scratch(this: &mut CraftWindow, st: &State, bases: &Bases, w: &mut Window, cx: &mut Context<CraftWindow>) -> AnyElement {
    let base = this.start.base.as_ref().or(st.last.0.as_ref()).and_then(|n| bases.all.iter().find(|b| b.name == *n));
    let now = this.start.level.or(st.last.1).unwrap_or(82).clamp(1, MAX_LEVEL);
    let me = cx.weak_entity();
    let set = { let me = me.clone(); move |v: i32, cx: &mut App| { let _ = me.update(cx, |this, cx| { this.start.level = Some(v.clamp(1, MAX_LEVEL)); cx.notify() }); } };
    let (typed, turns, quick) = (set.clone(), set.clone(), set);
    let spot = Spot::default();
    let pick = item_pick(this, bases, base.map(|b| b.name.as_str()), &spot, Rc::new(move |n, _, cx| { let _ = me.update(cx, |this, cx| { this.start.base = Some(n.to_owned()); cx.notify() }); }), cx);
    let (tell, name) = (this.tell(), base.map(|b| b.name.clone()));
    let part = || div().flex().flex_col().pt(px(4.)).border_t_1().border_color(ca(0xffffff, 0.06)).body(SM).text_color(DIM);
    let card = match base {
        Some(b) => div().placed("scratch-card").flex().flex_none().flex_col().self_start().gap(px(4.)).min_w(px(256.)).max_w(px(384.)).p(px(8.)).border_1().border_color(FRAME).rounded(px(3.)).bg(ca(0, 0.4))
            .child(div().flex().items_center().gap(px(8.)).child(pic(&b.name, 44., '\u{f3ed}')).child(div().flex().flex_col().min_w_0().child(name_of("scratch-name", &b.name).label(LG).text_color(NORMAL)).child(small(format!("{} · item level {now}", b.class)))))
            .when(!b.props.is_empty(), |d| d.child(part().children(b.props.clone()))).when(!b.implicits.is_empty(), |d| d.child(part().text_color(MAGIC).children(b.implicits.clone()))).child(div().body(XS).text_color(FAINT).child("Normal · no mods yet")).into_any_element(),
        None => div().flex().flex_none().items_center().justify_center().min_h(px(96.)).border_1().border_dashed().border_color(LINE).rounded(px(3.)).body(MD).text_color(FAINT).child("Pick a type and a base").into_any_element(),
    };
    div().flex().flex_col().gap(px(8.)).p(px(8.))
        .child(div().flex().flex_wrap().items_center().gap(px(4.)).body(SM).text_color(DIM).children(st.why.clone().map(|t| div().text_color(DOWN).child(t))).map(|d| match &st.hotkey { Some(k) => d.child("Hover an item in game and press").child(keys(k)).child(", or start from a base:"), None => d.child("Start from a base:") }))
        .child(strip_box().child(spot.mark()).child(lab("Item")).child(pick).child(lab("Item level"))
            .child(div().placed("scratch-ilvl").child(number_box("scratch-level", woke_ui::steps::Steps::within(1., 100.).keys_only().at(now as f64), 48., on(move |v: f64, _: &mut Window, cx: &mut App| typed(v.round() as i32, cx)), w, cx)).on_scroll(move |e: &ScrollEvent, _, cx| if let Some(up) = wheel::notch("scratch", e, cx) { turns(now + turned(e, up), cx) }))
            .child(div().flex().flex_none().gap(px(2.)).children(QUICK.map(|n| { let set = quick.clone(); chip_button(("quick", n as usize), n == now).child(n.to_string()).on_click(move |_, _, cx| set(n, cx)) }))).child(grow())
            .child(primary("start").child("Start").off(name.is_none()).when_some(name, |d, name| d.on_click(move |_, _, _| tell(Do::Start(name.clone(), now))))))
        .child(card).into_any_element()
}
