//! Every mod the item can have, a box for each side: the item's own in green, a lock where one can't
//! roll now, those only an essence gives in purple; then what bones, runes and vials add.
use super::sources::plural;
use super::{U, drag, scrolls, ways};
use super::bits::*;
use crate::bench::{List, Row, Unlocked, View};
use crate::corrupting::lists_results;
use crate::edits::{Comes, fits, text as said};
use crate::feature::{Do, Edit, Fold};
use crate::focus::Part;
use crate::pool::{CraftMod, Gen};
use crate::rail::short_name;
use crate::rows::{Lock, State, essences_for, tier_label};
use crate::sim::ForgeData;
use crate::text::{pct, s, template};
use std::rc::Rc;
use std::sync::Arc;
use gpui::{Animation, AnimationExt as _, AnyElement, App, Div, Entity, Rgba, ScrollHandle, SharedString, Stateful, Window, canvas, div, point, prelude::*, px, relative};
use woke_ui::look::wide;
use woke_ui::parts::bits::{icon_button, measured};
use woke_ui::parts::look::*;
use woke_ui::parts::reach::ByKey as _;
use woke_ui::parts::states::chip_button;
use woke_ui::places::Placed as _;
use woke_ui::text_input::{Field, FieldEvent};
use woke_ui::widgets::tip;

const FILTERS: [(Option<State>, &str); 5] = [(None, "All"), (Some(State::On), "On item"), (Some(State::Can), "Can roll"), (Some(State::Blocked), "Locked"), (Some(State::Special), "Essence only")];

/// Modifiers, Rolls or what corrupting it does, the search with its filters, and where the mods come from.
pub fn tabs_row(u: &U, search: &Entity<Field>, w: &mut Window, cx: &mut App) -> Option<AnyElement> {
    let b = &u.b;
    let source = (!u.s.source.is_empty()).then(|| div().flex_none().self_center().child(help_i(&u.s.source)));
    let row = div().flex().flex_none().flex_wrap().items_end().gap(px(8.));
    if b.stacked() { return source.map(|s| row.child(grow()).child(s).into_any_element()) }
    let tell = u.tell.clone();
    let f = search.read(cx);
    let (focused, any, clear) = (f.is_focused(w), !f.text().is_empty(), search.clone());
    let finds = woke_ui::text_input::well(focused).placed("mod-search").flex().flex_1().flex_wrap().items_center().gap(px(3.)).min_w(px(288.)).min_h(woke_ui::look::tall(26.)).py(px(2.)).pl(px(8.)).pr(px(4.))
        .children(u.own.tag.clone().map(|t| chip_button("tag", true).label(SM).px(px(6.)).flex().items_center().gap(px(5.)).child(t).child(icon('\u{f00d}', px(9.))).tooltip(tip("Show every tag again")).on_click(u.own_click(|o| o.tag = None))))
        .child(icon('\u{f002}', XS).text_color(FAINT)).child(div().flex_1().min_w(px(110.)).px(px(4.)).child(search.clone()))
        .when(any, |d| d.child(icon_button("clear", '\u{f00d}', "Clear").on_click(move |_, _, cx| clear.update(cx, |f, cx| { f.set("", cx); cx.emit(FieldEvent::Changed) }))))
        .children(FILTERS.map(|(state, label)| {
            let (set, tell) = (u.own_click(move |o| { o.put_down(); o.filter = state }), u.tell.clone());
            // The filters are the mods': used on Rolls, they go there.
            chip_button(SharedString::from(format!("filter-{label}")), u.own.filter == state).label(SM).px(px(5.)).flex().items_center().gap(px(4.)).children(match state {
                None => None, Some(State::On) => Some(icon('\u{f00c}', px(10.)).text_color(UP).into_any_element()), Some(State::Can) => Some(icon('\u{f522}', px(11.)).into_any_element()), Some(State::Blocked) => Some(icon('\u{f023}', px(10.)).text_color(LOCK).into_any_element()), _ => Some(pic(&u.b.essence_icon, 15., '\u{f0c3}')) }).child(label).on_click(move |e, w, cx| { tell(Do::View(View::Mods)); set(e, w, cx) })
        }));
    Some(row.items_center().child(heads(u, tell)).child(finds).children(source).into_any_element())
}
/// The tabs, each a box with the game's own art: the open one in gold, as a head that is on in the price check.
fn heads(u: &U, tell: super::Tell) -> AnyElement {
    let b = &u.b;
    let mut all: Vec<(View, &'static str, Option<String>, &'static str, char)> = vec![(View::Mods, "Modifiers", None, "Exalted Orb", '\u{f0ca}')];
    if !b.rolls.is_empty() { all.push((View::Rolls, "Rolls", Some(b.rolls.len().to_string()), "Divine Orb", '\u{f522}')) }
    if super::sockets::has(u) { all.push((View::Sockets, "Sockets", Some(format!("{}/{}", b.item.sockets - crate::sim::free_sockets(&b.item), b.item.sockets)), super::sockets::PICTURE, '\u{f3a5}')) }
    if b.item.corrupted || b.view == View::Corrupting || b.action().is_some_and(|a| lists_results(a.op)) { all.push((View::Corrupting, "Outcomes", None, "Vaal Orb", '\u{f0e7}')) }
    div().flex().flex_none().items_center().gap(px(4.)).children(all.into_iter().map(|(v, name, n, art, sign)| {
        let (lit, tell) = (b.view == v, tell.clone());
        div().placed(SharedString::from(format!("tab-{name}"))).relative().flex().flex_none().items_center().gap(px(7.)).h(px(32.)).px(px(12.)).rounded(px(2.)).border_1().label(LG).spaced(0.03).whitespace_nowrap().cursor_pointer().reach()
            .map(|d| if lit { d.border_color(c(0xffcf6a)).bg(ca(0xd4a64a, 0.14)).text_color(c(0xffe2a0)).shadow(vec![shadow(0., 0., 7., 0., ca(0xffc85a, 0.28), false)]) } else { d.border_color(FRAME).bg(BOX_GROUND).text_color(DIM).hover(|s| s.text_color(GOLD_HI).border_color(FRAME_HI)) })
            .child(div().when(!lit, |d| d.opacity(0.9)).child(pic(art, 22., sign)))
            .child(name).children(n.map(|n| div().num(SM).text_color(if lit { FG } else { FAINT }).child(n)))
            .on_click(move |_, _, _| tell(Do::View(v)))
    })).into_any_element()
}
/// The side's letter, as the item card has it.
fn letter(g: Gen) -> Div { if g == Gen::Prefix { badge(PREFIX, "P") } else { badge(SUFFIX, "S") } }
fn badge(ink: gpui::Rgba, is: &'static str) -> Div {
    div().flex().flex_none().items_center().justify_center().size(px(20.)).rounded(px(2.)).border_1().border_color(dim(ink, 0.6)).bg(dim(ink, 0.14)).num(SM).bold().text_color(ink).child(is)
}
fn help_i(source: &str) -> AnyElement { woke_ui::parts::bits::info("mod-source", &format!("Data: {source}")).into_any_element() }

/// The base's own lines and its corruption's. With neither it takes no room.
pub fn implicits(u: &U) -> Option<AnyElement> {
    let (i, own) = (&u.b.item, u.b.implicits.iter().collect::<Vec<_>>());
    let enchants: Vec<&String> = i.enchant.iter().chain(&i.enchant2).collect();
    if own.is_empty() && enchants.is_empty() { return None }
    let part = |is, name: &str, all: Vec<&String>| (!all.is_empty()).then(|| div().flex().items_center().gap(px(8.)).min_w_0().child(badge(MAGIC, is))
        .child(div().flex_none().label(LG).text_color(GOLD).child(format!("{name}{}", s(all.len()))))
        .child(div().flex().flex_wrap().min_w_0().gap_x(px(16.)).pl(px(6.)).text_color(MAGIC).children(all.into_iter().map(|l| line(l)))));
    Some(boxed().placed("implicits").flex_row().flex_none().flex_wrap().items_center().gap_x(px(28.)).gap_y(px(4.)).px(px(12.)).py(px(5.)).body(MD)
        .bg(gpui::linear_gradient(90., gpui::linear_color_stop(dim(MAGIC, 0.16), 0.), gpui::linear_color_stop(dim(MAGIC, 0.02), 1.))).border_color(dim(MAGIC, 0.4)).when(Part::Implicits.is_in(&u.b.lit), lit_up)
        .children(part("I", "Implicit", own)).children(part("E", "Enchantment", enchants)).into_any_element())
}
fn lit_up<T: Styled>(d: T) -> T { d.border_color(dim(ACCENT, 0.8)).shadow(vec![shadow(0., 0., 12., 0., dim(ACCENT, 0.25), false)]) }
/// Those the currency in hand can't touch: pale, clearer under the mouse.
fn pale<T: Styled + InteractiveElement>(d: T, faded: bool) -> T { if faded { d.opacity(0.32).hover(|s| s.opacity(0.75)) } else { d } }

/// A chance at the end of a row, in the same place on each.
fn odds(text: impl Into<SharedString>) -> Div { div().flex().flex_none().items_center().justify_end().gap(px(4.)).min_w(wide(42.)).num(SM).text_color(DIM).whitespace_nowrap().child(text.into()) }
fn pill(p: Option<f64>) -> Div { match p.filter(|p| *p > 0.) { Some(p) => div().flex().flex_none().justify_end().min_w(wide(42.)).child(tag(UP).child(pct(p))), None => odds("") } }
/// "on item", and "remove" in its place under the mouse where it can go.
fn on_item(u: &U, r: &Row, id: SharedString, note: Div) -> Stateful<Div> {
    let at = r.of.on.unwrap_or_default();
    let d = div().placed(id).relative().flex().flex_none().justify_end().num(XS);
    if !r.removable { return d.child(note) }
    d.min_w(px(56.)).cursor(woke_ui::cursors::ROW).child(note.group_hover("row", |s| s.opacity(0.)))
        .child(div().absolute().inset_0().flex().items_center().justify_end().gap(px(3.)).text_color(DOWN).whitespace_nowrap().opacity(0.).group_hover("row", |s| s.opacity(1.)).child(icon('\u{f00d}', XS)).child("remove"))
        .tooltip(tip("Click to remove it from the item")).on_click(u.edit(move || Edit::TakeOff(at)))
}
/// How its mod goes on: the bench's as a crafted one.
fn comes(r: &Row) -> Comes { Comes { crafted: matches!(r.part, Part::Bench(_)), ..Comes::default() } }
/// What the bench takes for one.
fn cost(id: &str, m: &CraftMod) -> Stateful<Div> {
    let all: Vec<(i32, &str)> = m.cost.iter().map(|c| (c.0, &*c.1)).collect();
    div().id("cost").flex().flex_none().items_center().justify_end().child(cost_row(id, &all, 18.))
}
/// The best of its tiers the item level lets on.
fn best(r: &Row) -> Option<Arc<CraftMod>> { r.of.data.clone().or_else(|| r.of.tiers.iter().find(|t| !t.too_high).map(|t| t.data.clone())) }
/// A row's click: the essence that gives it, its tiers, or on the item with it.
fn click_of(u: &U, r: &Row) -> Option<drag::Act> {
    let key = r.of.key.clone();
    if r.of.state == State::Special { return Some(Rc::new(u.click(move || Do::EssenceOf(key.clone())))) }
    if r.of.tiers.len() > 1 { return Some(Rc::new(u.own_click(move |o| if !o.open.remove(&key) { o.open.insert(key.clone()); }))) }
    let (m, comes) = (best(r).filter(|_| r.addable)?, comes(r));
    Some(Rc::new(u.edit(move || Edit::Add(m.clone(), comes))))
}
/// With its click, and dragged onto the item.
fn acts(u: &U, d: Stateful<Div>, id: impl Into<SharedString>, act: Option<drag::Act>, m: Option<Arc<CraftMod>>, comes: Comes) -> Stateful<Div> {
    match (m, act) { (Some(m), act) => drag::source(u, d, id, &m, comes, act), (None, Some(act)) => d.cursor(woke_ui::cursors::ROW).on_click(move |e, w, cx| act(e, w, cx)), _ => d }
}
/// Whether its mod can be taken from the list by hand at all.
fn by_hand(u: &U, r: &Row) -> bool { r.of.state != State::Special && (r.of.state != State::Blocked || matches!(r.of.lock, Some(Lock::Full | Lock::Group | Lock::Grade)) || (comes(r).crafted && !u.b.item.finished())) }
fn row_click(u: &U, d: Stateful<Div>, r: &Row) -> Stateful<Div> { acts(u, d, r.of.key.clone(), click_of(u, r), best(r).filter(|_| by_hand(u, r)), comes(r)) }
/// A click that puts it in place of the one "Replace with…" is about; its numbers show while the mouse is on it.
fn swaps(u: &U, d: Stateful<Div>, at: usize, m: &Arc<CraftMod>, comes: Comes) -> Stateful<Div> {
    let new = m.clone();
    d.cursor(woke_ui::cursors::ROW).hover(|s| s.bg(dim(UP, 0.12))).on_hover(u.over(|o| &mut o.new, drag::New { data: m.clone(), comes })).on_click(u.edit(move || Edit::Replace(at, new.clone(), comes)))
}
/// The tiers a right-click asks the ways to: those the item can have.
fn asked(u: &U, r: &Row) -> Rc<dyn Fn() -> Vec<Arc<CraftMod>>> {
    if r.of.state == State::Special { let (key, side, b) = (r.of.key.clone(), r.of.side, u.b.clone()); return Rc::new(move || essences_for(&key, &b.pool).into_iter().filter(|e| e.emotion.is_none()).map(|e| Arc::new(e.as_mod(side))).collect()) }
    let all: Vec<_> = r.of.tiers.iter().filter(|t| !t.too_high).map(|t| t.data.clone()).collect();
    Rc::new(move || all.clone())
}
fn tiers(u: &U, r: &Row, by_rune: bool) -> AnyElement {
    let most = r.of.tiers.iter().filter_map(|t| t.chance).fold(0., f64::max);
    let room = matches!(r.of.state, State::Can) || (r.of.state == State::Blocked && r.of.lock == Some(Lock::Full));
    let (comes, crafted) = (comes(r), comes(r).crafted);
    let room = if crafted { r.addable } else { room && u.b.room(r.of.side, false) };
    div().flex().flex_col().ml(px(26.)).mr(px(8.)).mb(px(8.)).px(px(8.)).py(px(4.)).bg(ca(0, 0.35)).border_1().border_color(LINE).rounded(px(2.)).children(r.of.tiers.iter().enumerate().map(|(n, t)| {
        let adds = room && !t.too_high && !t.on_item;
        let m = t.data.clone();
        let end = if t.on_item { tag(if by_rune { GOLD } else { UP }).child(on_item(u, r, "tier-on".into(), div().child("on item"))).into_any_element() }
            else if crafted { cost("tier-cost", &t.data).into_any_element() }
            else if t.too_high { tag(DIM).child("too high").into_any_element() } else if t.below_grade { tag(DIM).child("below").into_any_element() }
            else { odds(t.chance.map(pct).unwrap_or_default()).into_any_element() };
        let bar = t.chance.filter(|p| !by_rune && *p > 0.).map(|p| div().h(px(6.)).w_full().bg(WELL).rounded(px(3.)).overflow_hidden().child(div().h_full().w(relative(part_of(p, most, 0.))).bg(ACCENT)));
        div().placed(SharedString::from(format!("tier-{}-{}", r.of.key, t.data.tier))).group("row").flex().items_center().gap(px(8.)).py(px(2.)).when(n > 0, |d| d.border_t_1().border_color(ROW_LIT)).body(SM)
            .when(t.on_item, |d| d.bg(CHIP_ON)).when(t.too_high || t.below_grade, |d| d.opacity(0.6))
            .when(!crafted && !by_rune && !t.too_high, |d| { let m = t.data.clone(); ways::asks(u, d, Rc::new(move || vec![m.clone()])) })
            .when_some(u.own.place.filter(|at| !t.too_high && !t.on_item && fits(&u.b.item, &t.data, comes).on.contains(at)), |d, at| swaps(u, d, at, &t.data, comes))
            .when(!t.too_high && !t.on_item && u.own.place.is_none(), |d| {
                let act = adds.then(|| { let m = m.clone(); Rc::new(u.edit(move || Edit::Add(m.clone(), comes))) as drag::Act });
                acts(u, d.hover(|s| s.bg(dim(UP, 0.12))), format!("tier-{}-{}", r.of.key, t.data.tier), act, Some(m), comes).when(!adds && !fits(&u.b.item, &t.data, comes).on.is_empty(), |d| d.tooltip(tip("Click it, then the modifier it should replace. Or drag it there.")))
            })
            .child(div().flex_none().w(wide(26.)).num(SM).child(format!("T{}", t.data.tier))).child(div().flex_none().w(wide(40.)).num(SM).text_color(DIM).child(format!("lvl {}", t.data.level)))
            .child(div().flex_1().min_w_0().child(line(&one_line(&t.data.text)))).when(!crafted, |d| d.child(div().flex_none().w(px(48.)).children(bar))).child(div().flex().flex_none().justify_end().map(|d| if crafted { d.min_w(wide(70.)) } else { d.w(wide(70.)) }).child(end))
    })).into_any_element()
}
/// The row a click on the item led to: it lights up, and once comes into sight.
fn flash(u: &U, key: &str, scroll: &ScrollHandle) -> Option<AnyElement> {
    let (_, turn) = u.own.flash.as_ref().filter(|f| f.0 == key)?;
    let (turn, reached, scroll) = (*turn, u.own.reached.clone(), scroll.clone());
    let reach = canvas(move |b, w, _| if reached.replace(turn) != turn {
        let (view, at) = (scroll.bounds(), scroll.offset());
        if view.size.height > px(0.) && (b.top() < view.top() || b.bottom() > view.bottom()) {
            let to = (at.y - (b.center().y - view.center().y)).min(px(0.)).max(-scroll.max_offset().y);
            scroll.set_offset(point(at.x, to));
            w.request_animation_frame();
        }
    }, |_, _, _, _| ()).absolute().inset_0();
    Some(div().absolute().inset_0().rounded(px(2.)).child(reach).with_animation(("flash", turn), Animation::new(super::FLASH), |d, t| d.bg(ca(0xffd278, 0.4 * (1. - t)))).into_any_element())
}

fn mod_row(u: &U, list: &List, most: f64, n: usize, r: &Row, scroll: &ScrollHandle) -> AnyElement {
    let (o, cols) = (&r.of, list.columns);
    let clash = u.own.clashes.as_ref().is_some_and(|c| c.contains(&o.key));
    let (open, many) = (u.own.open.contains(&o.key), o.tiers.len() > 1);
    let locked = r.lock.is_some();
    let share = |p: Option<f64>| odds(match p.filter(|p| *p > 0.) { Some(p) => pct(p), None if o.unknown && cols.odds => "–".into(), None => String::new() });
    let bar = |d: Div, p: Option<f64>| match p.filter(|p| *p > 0.) { Some(p) => { let text = pct(p); div().flex().flex_none().items_center().justify_end().gap(px(4.)).min_w(wide(42.)).num(SM).text_color(DIM).child(div().h(px(4.)).w(px(22. * part_of(p, most, 0.04))).rounded(px(1.)).bg(GOLD_FADE)).child(text) } None => d };
    let end = match (&r.lock, o.state) {
        (_, State::On) => on_item(u, r, "on".into(), div().text_color(UP).child("on item")).into_any_element(),
        (Some((why, Lock::Full)), _) => bar(share(o.open), o.open).placed("full").opacity(0.45).tooltip(tip(format!("{why}{}{}", if u.b.item.finished() { "" } else if many { "\nClick one of its tiers, then the modifier it should replace" } else { "\nClick it, then the modifier it should replace" }, o.open.filter(|p| *p > 0.).map_or(String::new(), |p| format!("\nOnce one is removed: {} of the pool", pct(p)))))).into_any_element(),
        (Some((why, mark)), _) => div().placed("lock").flex().flex_none().justify_end().min_w(wide(42.)).px(px(4.)).num(XS).text_color(LOCK).tooltip(tip(why.clone())).map(|d| match mark {
            Lock::Group => d.child(icon('\u{f0c1}', XS)), Lock::Level => d.child(format!("ilvl {}", o.need_level.unwrap_or_default())), Lock::Grade if !u.b.grade.is_empty() => d.child(u.b.grade.clone()), _ => d.child(icon('\u{f023}', XS)),
        }).into_any_element(),
        _ => bar(share(o.chance), o.chance).placed("odds").when(o.unknown, |d| d.tooltip(tip("Odds unknown: no weights for this kind of item"))).into_any_element(),
    };
    let tier = cols.tier.then(|| div().flex().flex_none().w(wide(67.)).min_w_0().child(match (&r.essence, o.state) {
        (Some(e), State::Special) => named(div().placed("essence"), e).flex().items_center().justify_center().size(px(20.)).border_1().border_color(dim(ESSENCE, 0.55)).bg(dim(ESSENCE, 0.12)).rounded(px(3.)).child(pic(e, 16., '\u{f0c3}')).into_any_element(),
        (_, State::On) => tag(UP).child(tier_label(o).to_owned()).into_any_element(),
        _ => div().min_w_0().truncate().body(XS).semibold().text_color(FAINT).child(tier_label(o).to_owned()).into_any_element(),
    }));
    let excludes = (!r.clashes.is_empty()).then(|| { let k = r.clashes.len();
        div().placed("clashes").flex().flex_none().items_center().gap(px(3.)).px(px(4.)).border_1().border_color(LINE).rounded(px(2.)).num(XS).text_color(DIM).hover(|s| s.text_color(c(0xff9a8a)).border_color(c(0xa04a40))).child(icon('\u{f0c1}', px(9.))).child(k.to_string())
            .tooltip(tip(format!("Excludes {k} other mod{} (one mod group): hover to see them", s(k)))).on_click(|_, _, cx| cx.stop_propagation()).on_hover(u.over(|o| &mut o.clashes, r.clashes.clone())) });
    let row = div().placed("row").group("row").flex().items_center().gap(px(8.)).px(px(4.)).py(px(3.)).body(MD).line_height(relative(1.3))
        .when(o.state == State::On, |d| d.border_l_3().border_color(UP).bg(gpui::linear_gradient(90., gpui::linear_color_stop(dim(UP, 0.16), 0.), gpui::linear_color_stop(dim(UP, 0.04), 1.))))
        .hover({ let picks = o.state == State::Special || r.addable; move |s| s.bg(if picks { dim(ESSENCE, 0.12) } else { ROW_LIT }) })
        .when(cols.caret, |d| d.child(if many { caret(open) } else { div().flex_none().w(px(13.)) })).children(tier)
        .child(div().flex().flex_1().min_w_0().items_center().gap(px(6.)).text_color(if clash { c(0xffb4a8) } else if locked { DIM } else { FG }).children(from_rune(u, r)).child(mod_lines(&o.text)).children(excludes)).child(end)
        .map(|d| says(d, &o.text, u.poe2, if o.state == State::Special { Some(format!("Click to pick the {} that adds it", if o.badge == "Alloy" { "alloy" } else { "essence" }).into()) } else { (r.addable && !many).then(|| "Click to add it to the item".into()) }))
        .when(o.state == State::Can, |d| d.on_hover(u.over(|o| &mut o.row, (o.side, o.text.clone()))));
    pale(div().id(SharedString::from(o.key.clone())), r.faded).relative().flex().flex_col().when(n > 0, |d| d.border_t_1().border_color(ROW_LINE)).when(clash, |d| d.bg(ca(0xc0504a, 0.16)).shadow(vec![shadow(0., 0., 0., 1., c(0xc0504a), true)]))
        .child(ways::asks(u, row_click(u, row, r), asked(u, r))).when(open && many, |d| d.child(tiers(u, r, false))).children(flash(u, &o.key, scroll)).into_any_element()
}
/// The rune in it that lets it roll this one.
fn from_rune(u: &U, r: &Row) -> Option<Stateful<Div>> {
    let pool = r.of.tiers.first()?.data.pool.clone()?;
    let rune = u.b.runes.iter().find(|x| x.effect.unlocks.as_ref() == Some(&pool))?;
    Some(div().placed("rune").flex_none().child(pic(&rune.name, 16., '\u{f3a5}')).tooltip(tip(format!("Can roll because {} is socketed", rune.name))))
}
/// What can go in place of a mod of the item, each at its best tier: a click swaps it.
fn instead(u: &U, g: Gen, at: usize, scroll: &ScrollHandle) -> AnyElement {
    let (b, m) = (&u.b, &u.b.item.mods[at]);
    let close = icon_button("place-close", '\u{f00d}', "Show everything again (Esc)").on_click(u.own_click(|o| o.put_down()));
    let head = head_bar(div().placed("in-place"), LG).bg(HEAD_GROUND).child(div().flex_none().child("In place of")).child(div().flex_1().min_w_0().truncate().body(MD).text_color(FG).child(line(&one_line(&said(m)))));
    if m.side != g { return scrolls(if g == Gen::Prefix { "prefixes" } else { "suffixes" }, head_bar(div().placed("not-here"), LG).bg(HEAD_GROUND).text_color(dim(GOLD, 0.6)).child(plural(g)).into_any_element(), scroll, [small(format!("Only a {} can go in its place.", m.side.word())).into_any_element()]).into_any_element() }
    let head = head.child(small(format!("{} that fit", plural(g).to_lowercase())).flex_none()).child(close);
    let fit = |data: &Arc<CraftMod>, comes: Comes| u.matches(&data.text) && fits(&b.item, data, comes).on.contains(&at);
    let row = |n: usize, key: &str, m: &Arc<CraftMod>, comes: Comes, r: Option<&Row>, end: AnyElement| {
        let open_key = format!("instead:{key}");
        let (open, many) = (u.own.open.contains(&open_key), r.is_some_and(|r| r.of.tiers.len() > 1));
        let turn = u.own_click(move |o| if !o.open.remove(&open_key) { o.open.insert(open_key.clone()); });
        div().id(SharedString::from(format!("instead-{key}"))).flex().flex_col().when(n > 0, |d| d.border_t_1().border_color(ROW_LINE))
            .child(swaps(u, says(div().placed("instead"), &m.text, u.poe2, None).flex().items_center().gap(px(8.)).px(px(4.)).py(px(3.)).body(MD).line_height(relative(1.3)), at, m, comes)
                .child(if many { caret(open).placed("instead-tiers").tooltip(tip("Its tiers")).on_click(turn) } else { div().id("none").flex_none().w(px(13.)) })
                .child(div().flex_none().w(wide(28.)).num(SM).text_color(DIM).children((m.tier > 0 && !comes.desecrated && !comes.fractured).then(|| format!("T{}", m.tier))))
                .child(mod_lines(&m.text).flex_1()).child(end))
            .when(open && many, |d| d.children(r.map(|r| tiers(u, r, false)))).into_any_element()
    };
    // Of a row's tiers, the best that fits.
    let top = |r: &Row| { let comes = comes(r); (by_hand(u, r)).then(|| r.of.data.iter().chain(r.of.tiers.iter().filter(|t| !t.too_high && !t.on_item).map(|t| &t.data)).find(|m| fit(m, comes)).cloned()).flatten().map(|m| (m, comes)) };
    let level = |m: &CraftMod| div().flex_none().num(SM).text_color(DIM).child(format!("lvl {}", m.level)).into_any_element();
    let mut inside: Vec<AnyElement> = vec![];
    let mut part = |title: Option<(&'static str, Rgba)>, rows: Vec<AnyElement>| if !rows.is_empty() { inside.push(group(false).children(title.map(|(t, ink)| div().flex().px(px(8.)).py(px(3.)).body(MD).semibold().text_color(ink).bg(dim(ink, 0.12)).border_b_1().border_color(dim(ink, 0.35)).child(t))).children(rows).into_any_element()) };
    part(None, b.lists[g].rows.iter().filter_map(|r| Some((r, top(r)?))).enumerate().map(|(n, (r, (m, c)))| row(n, &r.of.key, &m, c, Some(r), level(&m))).collect());
    part(Some(("Crafting bench", MOD_CRAFTED)), b.crafts[g].iter().filter_map(|r| Some((r, top(r)?))).enumerate().map(|(n, (r, (m, c)))| row(n, &r.of.key, &m, c, Some(r), cost("cost", &m).into_any_element())).collect());
    let bone = Comes { desecrated: true, ..Comes::default() };
    part(Some(("Desecrated", MOD_DESECRATED)), b.bones[g].iter().filter_map(|r| Some((r, r.of.data.as_ref().filter(|m| fit(m, bone))?))).enumerate().map(|(n, (r, m))| row(n, &r.of.key, m, bone, None, tag(if r.of.badge == "Normal" { DIM } else { lord_ink(Some(&r.of.badge)) }).child(r.of.badge.clone()).into_any_element())).collect());
    for x in &b.unlocked[g] { part(Some(("From a rune", RUNE)), x.rows.iter().filter_map(|r| Some((r, top(r)?))).enumerate().map(|(n, (r, (m, c)))| row(n, &r.of.key, &m, c, Some(r), tag(RUNE).child(x.name.to_string()).into_any_element())).collect()) }
    let forged = Comes { fractured: true, ..Comes::default() };
    if g == Gen::Suffix { part(Some(("Bloodforged", BLOOD)), b.blood.iter().map(|x| ForgeData::made(65, &x.text)).filter(|m| fit(m, forged)).enumerate().map(|(n, m)| row(n, &format!("blood-{}", m.text), &m, forged, None, div().into_any_element())).collect()) }
    if inside.is_empty() { inside.push(small("Nothing that fits here.").into_any_element()) }
    scrolls(if g == Gen::Prefix { "prefixes" } else { "suffixes" }, head.into_any_element(), scroll, inside).into_any_element()
}

/// The desecrated mods a bone can add.
fn bones(u: &U, g: Gen, rows: &[&Row]) -> AnyElement {
    let part = Part::Bones(g);
    let open = opens(u, &part);
    let head = source_head(u, &part, MOD_DESECRATED, "Desecrated", rows.len(), Face::Item(u.b.bone(), '\u{f5d7}')).child(grow()).child(small("chance to be shown")).child(help("help", "The Well shows three: one Desecrated, the others 8% of the time (players' counts), always with a lord's omen. Otherworldly: Altered Collarbone only."));
    pale(group(part.is_in(&u.b.lit)).id(SharedString::from(format!("bones-{}", g.word()))), u.b.faded(&part)).child(head).when(open, |d| d.children(rows.iter().enumerate().map(|(n, r)| {
        let comes = Comes { desecrated: true, ..Comes::default() };
        let act = r.of.data.clone().filter(|_| r.addable).map(|m| Rc::new(u.edit(move || Edit::Add(m.clone(), comes))) as drag::Act);
        let adds = act.is_some();
        div().placed(("bone", n)).flex().items_center().gap(px(8.)).px(px(4.)).py(px(3.)).body(MD).line_height(relative(1.3)).when(n > 0, |d| d.border_t_1().border_color(ROW_LINE)).when(r.of.state == State::Blocked, |d| d.opacity(0.6))
            .hover(|s| s.bg(ROW_LIT)).map(|d| says(d, &r.of.text, u.poe2, adds.then(|| "Click to add it to the item".into()))).map(|d| acts(u, d, r.of.key.clone(), act, r.of.data.clone(), comes))
            .child(div().flex().flex_none().w(wide(84.)).child(tag(if r.of.badge == "Normal" { DIM } else { lord_ink(Some(&r.of.badge)) }).child(r.of.badge.clone())))
            .child(told_lines(&format!("bone-{}", r.of.key), &r.of.text, u.poe2).flex_1().when(!r.of.why.is_empty(), |d| d.child(small(r.of.why.clone())))).child(pill(r.of.chance))
    }))).into_any_element()
}
/// What the Genesis Tree grows its items from.
const GENESIS: &str = "Ornate Wombgift";
/// The mods a rune unlocks, or the Genesis Tree.
fn unlocked(u: &U, x: &Unlocked, rows: &[&Row], scroll: &ScrollHandle) -> AnyElement {
    let hovered = u.own.rune.as_ref().and_then(|n| u.b.runes.iter().find(|r| r.name == *n)).is_some_and(|r| r.effect.unlocks.as_deref() == Some(&*x.name));
    let carets = x.rows.iter().any(|r| r.of.tiers.len() > 1);
    let head = source_head(u, &x.part, RUNE, x.name.to_string(), rows.len(), Face::Item(x.rune.as_deref().unwrap_or(GENESIS), '\u{f3a5}')).child(grow()).child(small(x.note.clone()).truncate()).child(help("help", x.help.clone()));
    pale(group(hovered || x.part.is_in(&u.b.lit)).id(SharedString::from(format!("pool-{:?}", x.part))), u.b.faded(&x.part)).child(head).when(opens(u, &x.part), |d| d.children(rows.iter().enumerate().map(|(n, r)| {
        let (o, many) = (&r.of, r.of.tiers.len() > 1);
        let open = u.own.open.contains(&o.key);
        let row = div().placed("row").group("row").flex().items_center().gap(px(8.)).px(px(4.)).py(px(3.)).body(MD).line_height(relative(1.3)).when(o.state == State::Blocked, |d| d.opacity(0.6)).hover(|s| s.bg(ROW_LIT))
            .when(carets, |d| d.child(if many { caret(open) } else { div().flex_none().w(px(13.)) })).child(div().flex().flex_none().w(wide(70.)).child(tag(RUNE).child(o.badge.clone())))
            .child(told_lines(&format!("rune-{}", o.key), &o.text, u.poe2).flex_1().when(!o.why.is_empty(), |d| d.child(small(o.why.clone()))).children(x.rune.as_ref().map(|n| div().flex().mt(px(2.)).child(named(tag(RUNE).placed("rune"), n).child(pic(n, 16., '\u{f3a5}')).child(format!("Needs {n}"))))))
            .child(pill(o.chance)).map(|d| says(d, &o.text, u.poe2, (r.addable && !many).then(|| "Click to add it to the item".into()))).when(o.state == State::Can, |d| d.on_hover(u.over(|o| &mut o.row, (o.side, o.text.clone()))));
        div().id(SharedString::from(o.key.clone())).relative().flex().flex_col().when(n > 0, |d| d.border_t_1().border_color(ROW_LINE)).child(row_click(u, row, r)).when(open && many, |d| d.child(tiers(u, r, true))).children(flash(u, &o.key, scroll))
    }))).into_any_element()
}
/// What the crafting bench puts on, each with what it takes.
fn crafts(u: &U, g: Gen, rows: &[&Row], scroll: &ScrollHandle) -> AnyElement {
    let part = Part::Bench(g);
    let head = source_head(u, &part, MOD_CRAFTED, "Crafting bench", rows.len(), Face::Hammer).child(grow()).child(help("help", "Click one to craft it. An item takes one crafted modifier, or three with “Can have up to 3 Crafted Modifiers” on first."));
    let open = opens(u, &part) || (u.b.held && u.b.action().is_some_and(|a| a.op == crate::actions::Op::Bench));
    pale(group(part.is_in(&u.b.lit)).id(SharedString::from(format!("bench-{}", g.word()))), u.b.faded(&part)).child(head).when(open, |d| d.children(rows.iter().enumerate().map(|(n, r)| {
        let (o, many) = (&r.of, r.of.tiers.len() > 1);
        let open = u.own.open.contains(&o.key);
        let end = if o.state == State::On { on_item(u, r, "on".into(), div().text_color(UP).child("on item")) } else { best(r).map_or_else(|| div().id("cost"), |m| cost("cost", &m)) };
        let row = div().placed("row").group("row").flex().items_center().gap(px(8.)).px(px(4.)).py(px(3.)).body(MD).line_height(relative(1.3)).when(o.state == State::Blocked, |d| d.opacity(0.5)).hover(|s| s.bg(ROW_LIT))
            .child(if many { caret(open) } else { div().flex_none().w(px(13.)) }).child(mod_lines(&o.text).flex_1()).child(end)
            .when(o.state == State::Blocked, |d| d.tooltip(tip(o.why.clone()))).when(r.addable && !many, |d| d.tooltip(tip("Click to craft it")));
        div().id(SharedString::from(o.key.clone())).relative().flex().flex_col().when(n > 0, |d| d.border_t_1().border_color(ROW_LINE)).child(row_click(u, row, r)).when(open && many, |d| d.child(tiers(u, r, false))).children(flash(u, &o.key, scroll))
    }))).into_any_element()
}
/// The forge data has a vial by its boss ("Rithva"), the game's items by its whole name.
fn vial_name(of: &str) -> String { format!("Bloodvial of {of}") }
/// The Bloodforged suffixes a Bloodmark becomes.
fn blood(u: &U) -> AnyElement {
    let b = &u.b;
    let from = |x: &crate::sim::Blood| b.vial.is_some_and(|v| x.vials.iter().any(|w| w == v));
    let many = b.blood.iter().filter(|x| from(x)).count().max(1);
    let room = b.room(Gen::Suffix, true);
    let head = source_head(u, &Part::Blood, BLOOD, "Bloodforged", b.blood.len(), Face::Item(&vial_name(b.vial.unwrap_or("Eldra")), '\u{f043}')).child(grow()).child(small(b.vial.map_or("from a Bloodmark at the Reforging Bench".into(), |v| format!("from {v}, each as likely"))).truncate());
    pale(group(Part::Blood.is_in(&b.lit)).id("blood"), b.faded(&Part::Blood)).child(head).when(opens(u, &Part::Blood), |d| d.children(b.blood.iter().filter(|x| u.matches(&x.text)).enumerate().map(|(n, x)| {
        let text = x.text.clone();
        div().placed(("blood", n)).flex().items_center().gap(px(8.)).px(px(4.)).py(px(3.)).body(MD).line_height(relative(1.3)).when(n > 0, |d| d.border_t_1().border_color(ROW_LINE)).when(b.vial.is_some() && !from(x), |d| d.opacity(0.6)).hover(|s| s.bg(ROW_LIT))
            .map(|d| says(d, &x.text, u.poe2, room.then(|| "Click to add it to the item (fractured, as the bench makes it)".into())))
            .map(|d| acts(u, d, format!("blood-{}", x.text), room.then(|| Rc::new(u.edit(move || Edit::Blood(text.clone()))) as drag::Act), Some(ForgeData::made(65, &x.text)), Comes { fractured: true, ..Comes::default() }))
            .child(div().flex().flex_wrap().flex_none().gap(px(2.)).w(wide(70.)).children(x.vials.iter().enumerate().map(|(k, v)| { let v = vial_name(v); named(div().placed(("vial", k)), &v).child(pic(&v, 18., '\u{f043}')) })))
            .child(told_lines(&format!("blood-{n}"), &x.text, u.poe2).flex_1()).child(pill(from(x).then(|| 1. / many as f64)))
    }))).into_any_element()
}
fn estimated() -> impl IntoElement { tag(DIM).placed("estimated").child("estimated").tooltip(tip("No weights are published or measured for this kind of item: these are worked out from similar kinds.")) }

fn side(u: &U, g: Gen, scroll: &ScrollHandle) -> AnyElement {
    if let Some(at) = u.own.place.filter(|at| *at < u.b.item.mods.len()) { return instead(u, g, at, scroll) }
    let (b, list, slots) = (&u.b, &u.b.lists[g], u.b.slots[g]);
    let fold = Fold::Part(Part::Side(g));
    let open = u.s.folds.open(&fold);
    let rows: Vec<&Row> = list.rows.iter().filter(|r| u.own.filter.is_none_or(|f| r.of.state == f) && u.shows(&r.of)).collect();
    let per = b.outcome.as_ref().filter(|o| o.has_chances()).and(b.action()).map(short_name);
    let ink = |full: bool, k: Rgba| if full { dim(k, 0.6) } else { k };
    let note = (!rows.is_empty()).then(|| div().flex().flex_none().items_center().gap(px(4.)).body(XS).text_color(DIM).map(|d| match &per {
        Some(name) => d.child(format!("chance per {name}")).when(b.estimated, |d| d.child(estimated())),
        None if b.odds_unknown => d.child(tag(DIM).placed("odds-unknown").child("odds unknown").tooltip(tip("No spawn weights are known for this kind of item, so Craft can't say how likely each mod is. Every mod that fits can still roll."))),
        None => d.when(b.estimated, |d| d.child(estimated())).child("share of the pool").child(help("share-help", "Each mod's spawn weight against every mod this item can roll. Open a row for its tiers; click a tier to add it while the item has room.")),
    }));
    let head = head_bar(div().placed(SharedString::from(format!("side-{}", g.word()))), LG).bg(HEAD_GROUND).cursor(woke_ui::cursors::ROW).hover(|s| s.text_color(GOLD_HI)).reach().on_click(u.click(move || Do::Fold(fold.clone())))
        .child(caret(open)).child(letter(g)).child(div().text_color(ink(slots.full(), GOLD)).child(plural(g))).child(grow()).children(note)
        .children(list.chance.map(|p| div().flex_none().num(SM).text_color(FG).child(pct(p))))
        .child(div().placed("slots").flex().flex_none().items_center().gap(px(5.)).when(slots.full(), |d| d.child(icon('\u{f023}', px(9.)).text_color(FULL))).child(pips(slots)).tooltip(tip(format!("{} {}/{}", plural(g), slots.used, slots.limit))));
    let mut inside: Vec<AnyElement> = vec![];
    if !open { stays(u, g) }
    if open {
        let most = rows.iter().filter_map(|r| r.of.chance.or(r.of.open)).fold(0., f64::max);
        // An essence's own modifier comes first while it's in hand, as a bone's do.
        let (given, rows): (Vec<&Row>, Vec<&Row>) = rows.into_iter().partition(|r| b.held && gives(b, r));
        inside.extend((!given.is_empty()).then(|| group(true).placed("given").children(given.iter().enumerate().map(|(n, r)| mod_row(u, list, most, n, r, scroll))).into_any_element()));
        // A bone's own mods come first while it's in hand.
        let bones_first = u.own.filter.is_none() && b.held && b.action().is_some_and(|a| a.op == crate::actions::Op::Desecrate) && b.in_focus(&Part::Bones(g)) && b.bones[g].iter().any(|r| u.shows(&r.of));
        let first_touched = rows.iter().position(|r| b.held && touches(b, r)).filter(|_| given.is_empty() && !bones_first);
        if first_touched.is_none() { stays(u, g) }
        let main = (!rows.is_empty()).then(|| group(Part::List(g).is_in(&b.lit)).children(rows.iter().enumerate().map(|(n, r)| { let row = mod_row(u, list, most, n, r, scroll); if first_touched == Some(n) { div().relative().child(row).child(reveal(u, g, scroll)).into_any_element() } else { row } })).into_any_element());
        let mut more: Vec<AnyElement> = vec![];
        if u.own.filter.is_none() {
            let found: Vec<&Row> = b.bones[g].iter().filter(|r| u.shows(&r.of)).collect();
            if !found.is_empty() && b.in_focus(&Part::Bones(g)) { more.push(bones(u, g, &found)) }
            let found: Vec<&Row> = b.crafts[g].iter().filter(|r| u.shows(&r.of)).collect();
            if !found.is_empty() && b.in_focus(&Part::Bench(g)) { more.push(crafts(u, g, &found, scroll)) }
            for x in b.unlocked[g].iter().filter(|x| b.in_focus(&x.part)) {
                let found: Vec<&Row> = x.rows.iter().filter(|r| u.shows(&r.of)).collect();
                if !found.is_empty() { more.push(unlocked(u, x, &found, scroll)) }
            }
            if g == Gen::Suffix && b.blood.iter().any(|x| u.matches(&x.text)) && b.in_focus(&Part::Blood) { more.push(blood(u)) }
        }
        if main.is_none() && more.is_empty() && given.is_empty() {
            let name = b.action().map(short_name).filter(|_| b.narrow && u.own.filter.is_none() && u.own.words.is_empty() && u.own.tag.is_none());
            inside.push(small(name.map_or("Nothing here with this filter.".into(), |n| format!("{n} adds no {} here.", plural(g).to_lowercase()))).into_any_element());
        }
        if bones_first { inside.push(more.remove(0)) }
        inside.extend(main);
        inside.extend(more);
    }
    scrolls(if g == Gen::Prefix { "prefixes" } else { "suffixes" }, head.into_any_element(), scroll, inside).into_any_element()
}
/// Unfolded, or searched: what a search finds is never under a fold.
fn opens(u: &U, p: &Part) -> bool { u.s.folds.part(p) || !u.own.words.is_empty() }
/// How many of a side's modifiers the search leaves in, from every source.
pub fn finds(u: &U, g: Gen) -> usize {
    let b = &u.b;
    let of = |rows: &[Row]| rows.iter().filter(|r| u.shows(&r.of)).count();
    of(&b.lists[g].rows) + of(&b.bones[g]) + of(&b.crafts[g]) + b.unlocked[g].iter().map(|x| of(&x.rows)).sum::<usize>() + if g == Gen::Suffix { b.blood.iter().filter(|x| u.matches(&x.text)).count() } else { 0 }
}
/// Two boxes that never move: beside each other where there's room.
pub fn pair(id: &'static str, w: &mut Window, cx: &mut App, two: [AnyElement; 2]) -> AnyElement {
    let (width, mark) = measured(id, 900., w, cx);
    div().relative().flex().when(width < 576., |d| d.flex_col()).flex_1().min_h_0().gap(px(8.)).child(mark).children(two).into_any_element()
}
/// The mods' two boxes. While a search finds nothing in one, only its head stays.
pub fn sides(u: &U, scroll: &[ScrollHandle; 2], w: &mut Window, cx: &mut App) -> AnyElement {
    let none = |g| !u.own.words.is_empty() && u.own.place.is_none() && finds(u, g) == 0;
    let bare = |g: Gen| boxed().child(head_bar(div().placed(SharedString::from(format!("side-{}", g.word()))), LG).bg(HEAD_GROUND).border_color(NONE).text_color(dim(GOLD, 0.6)).child(letter(g)).child(plural(g)).child(count_of(0)).child(grow()).child(pips(u.b.slots[g])));
    let empty = Gen::BOTH.map(none);
    for g in Gen::BOTH { if none(g) { stays(u, g) } }
    if empty == [false, false] { return pair("craft-sides", w, cx, [side(u, Gen::Prefix, &scroll[0]), side(u, Gen::Suffix, &scroll[1])]) }
    let (width, mark) = measured("craft-sides", 900., w, cx);
    let slim = width < 576.;
    let all = Gen::BOTH.map(|g| if none(g) { bare(g).map(|d| if slim { d.flex_none() } else { d.flex_1().self_start() }).into_any_element() } else { side(u, g, &scroll[(g == Gen::Suffix) as usize]) });
    div().relative().flex().when(slim, |d| d.flex_col()).map(|d| if empty == [true, true] { d.flex_none() } else { d.flex_1().min_h_0() }).gap(px(8.)).child(mark).children(all).into_any_element()
}
/// Whether it's the one the essence in hand is sure to give.
fn gives(b: &crate::bench::Bench, r: &Row) -> bool {
    b.outcome.as_ref().and_then(|o| o.forced.as_ref()).is_some_and(|e| e.sides.contains(&r.of.side) && (r.of.key.split_once("|essence|").is_some_and(|k| *k.1 == *e.words) || r.of.tiers.iter().any(|t| template(&t.data.text) == *e.words)))
}
/// Whether what is in hand works on this mod: brings it, takes it off or changes it.
fn touches(b: &crate::bench::Bench, r: &Row) -> bool {
    let Some(o) = b.outcome.as_ref().filter(|o| o.ok()) else { return false };
    o.removes.iter().any(|x| Some(x.0) == r.of.on) || (o.has_chances() && r.of.chance.is_some_and(|p| p > 0.)) || b.lit.contains(&r.part)
}
/// Nothing to bring into sight on this side for what was picked up, now or later.
fn stays(u: &U, g: Gen) {
    let mut done = u.own.touched.get();
    done[(g == Gen::Suffix) as usize] = u.own.touch;
    u.own.touched.set(done);
}
/// On the first of those: once after a currency is picked up it comes to the top, where it was out of sight.
fn reveal(u: &U, g: Gen, scroll: &ScrollHandle) -> AnyElement {
    let (turn, seen, scroll) = (u.own.touch, u.own.touched.clone(), scroll.clone());
    canvas(move |b, w, _| {
        let mut done = seen.get();
        if std::mem::replace(&mut done[(g == Gen::Suffix) as usize], turn) == turn { return }
        seen.set(done);
        let (view, at) = (scroll.bounds(), scroll.offset());
        if view.size.height > px(0.) && b.bottom() > view.bottom() {
            scroll.set_offset(point(at.x, (at.y - (b.top() - view.top() - px(8.))).min(px(0.)).max(-scroll.max_offset().y)));
            w.request_animation_frame();
        }
    }, |_, _, _, _| ()).absolute().inset_0().into_any_element()
}
