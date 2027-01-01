//! The item as the game draws it, with its tiers, its rolls as bars to drag, and what the last press
//! did to it (CraftItemCard.vue).
use super::bits::*;
use super::frame::{header, inks, section};
use super::{CraftWindow, U, drag};
use crate::catalysts::raised;
use crate::defence::NAMES;
use crate::fates::{Fate, Fated, Lands};
use crate::feature::Edit;
use crate::edits::ModEdit;
use crate::item::{CraftItem, Gone, ItemMod, Mark, Rarity};
use crate::metamods::kept;
use crate::numbers::{Numbers, stat_lines};
use crate::pool::{CraftMod, Gen};
use crate::rolls::{Roll, rolls, set_roll};
use crate::runes::Rune;
use crate::sim::{aldur, copied_sockets, mark_label, socket};
use crate::text::{clean, no_range, pct, template};
use crate::weapon::Damage;
use gpui::{Animation, AnimationExt as _, AnyElement, App, Div, ElementId, MouseButton, MouseDownEvent, Rgba, ScrollEvent, SharedString, Stateful, Window, div, linear_color_stop, linear_gradient, prelude::*, px, relative};
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;
use woke_net::js::{num, to_fixed};
use woke_ui::parts::drag::{Held, follow, held, part};
use woke_ui::parts::item::{Is, is};
use woke_ui::parts::look::*;
use woke_ui::parts::bits::Spot;
use woke_ui::parts::on;
use woke_ui::parts::popup::{Popups, item as entry, menu_under};
use woke_ui::parts::states::chip_button;
use woke_ui::places::{Placed as _, word};
use woke_ui::text_input::wheel;
use woke_ui::widgets::tip;

/// Beside a mod: its tier on the left, its marks on the right, so its words stay in the middle.
const GUTTER: f32 = 51.;

/// The line as the card shows it: marks off, its tier's range kept.
fn with_range(l: &str) -> &str { ["desecrated", "fractured", "crafted", "rune", "implicit", "enchant", "augmented"].into_iter().find_map(|m| l.strip_suffix(')')?.strip_suffix(m)?.strip_suffix(" (")).unwrap_or(l) }

#[derive(Clone, Copy, PartialEq)]
enum Change { No, New, Rerolled, /** What the press took off: shown once, fading out. */ Gone }
struct Line<'a> { of: &'a ItemMod, /** Its place on the item; none for one that is gone. */ at: Option<usize>, change: Change }

/// The same mod before and after a step. One with no data (read off a copy) is the one with the same
/// words, or in the same place with the same words but for its numbers.
fn same(p: &ItemMod, pat: usize, m: &ItemMod, at: usize) -> bool {
    if p.side != m.side { return false }
    match (&p.data, &m.data) {
        // Another tier of it in its place is still the same line.
        (Some(a), Some(b)) => Arc::ptr_eq(a, b) || (pat == at && a.family == b.family && a.words == b.words),
        (None, None) => p.lines == m.lines || (pat == at && p.lines.iter().map(|l| template(l)).eq(m.lines.iter().map(|l| template(l)))),
        _ => false,
    }
}
fn lines_of<'a>(i: &'a CraftItem, before: Option<&'a CraftItem>) -> Vec<Line<'a>> {
    let mut out: Vec<Line> = i.mods.iter().enumerate().map(|(at, m)| Line { of: m, at: Some(at), change: match before {
        None => Change::No,
        Some(b) => match b.mods.iter().enumerate().find(|(pat, p)| same(p, *pat, m, at)) { None => Change::New, Some((_, p)) if p.lines != m.lines => Change::Rerolled, _ => Change::No },
    } }).collect();
    for (pat, p) in before.into_iter().flat_map(|b| b.mods.iter().enumerate()) {
        if i.mods.iter().enumerate().any(|(at, m)| same(p, pat, m, at)) { continue }
        // A reveal and the Reforging Bench swap one line for another: nothing was taken off.
        if p.mark.is_some() || (p.unrevealed && before.is_some_and(|b| b.mods.len() == i.mods.len())) { continue }
        out.push(Line { of: p, at: None, change: Change::Gone });
    }
    out.sort_by_key(|l| l.of.side == Gen::Suffix);
    out
}

/// Its tier as a badge: the better, the brighter.
fn tier_badge(t: i32) -> Div {
    let (ink, edge, ground) = match t { ..=1 => (c(0xffd76a), c(0xb8913a), ca(0xb89139, 0.18)), 2..=3 => (c(0xe8d4a0), c(0x7a6a48), NONE), 4..=5 => (c(0xb8ab90), c(0x5a4e3a), NONE), _ => (c(0x8a8070), c(0x3e372c), NONE) };
    div().flex().flex_none().justify_center().min_w(px(22.)).px(px(3.)).rounded(px(2.)).border_1().border_color(edge).bg(ground).num(XS).text_color(ink).child(format!("T{t}"))
}
fn part_chip(text: impl Into<SharedString>, ink: Rgba, edge: Rgba) -> Stateful<Div> { let text = text.into(); div().id(text.clone()).flex_none().px(px(5.)).rounded(px(2.)).border_1().border_color(dim(edge, 0.6)).bg(dim(edge, 0.16)).num(XS).semibold().text_color(ink).whitespace_nowrap().child(text) }

/// One number's place in its range: dragged, or turned with the wheel. Gives what it stands at now.
fn roll_bar(u: &U, at: usize, line: usize, k: usize, r: Roll, free: bool, w: &mut Window, cx: &mut App) -> (f64, AnyElement) {
    let id: ElementId = SharedString::from(format!("roll-{at}-{line}-{k}")).into();
    let state = held(id.clone(), w, cx);
    let sent = u.own.rolling.as_ref().filter(|x| x.rev == u.b.rev && (x.at, x.line, x.k) == (at, line, k)).map(|x| x.want);
    let dragged = state.read(cx).value(0);
    let now = dragged.or(sent).unwrap_or(r.now);
    let value = move |p: f64| ((((r.hi - r.lo) * p / r.step).round() * r.step + r.lo) * 1e6).round() / 1e6;
    let place = if r.hi == r.lo { 1. } else { ((now - r.lo) / (r.hi - r.lo)).clamp(0., 1.) as f32 };
    let end = |v: f64| div().flex_none().num(px(10.)).line_height(px(9.)).text_color(FAINT).child(num(v));
    let (spot, grab, back, turn, turned) = (Spot::default(), state.clone(), u.clone(), u.clone(), id.clone());
    let press = { let spot = spot.clone(); move |e: &MouseDownEvent, _: &mut Window, cx: &mut App| { cx.stop_propagation(); grab.update(cx, |s, cx| { *s = Held(Some((0, value(part(spot.get(), e.position.x))))); cx.notify() }) } };
    let bar = div().placed(id).relative().flex_1().max_w(px(104.)).min_w(px(32.)).h(px(9.)).cursor_ew_resize().tooltip(tip(format!("{} of {}–{}\n[[Drag]] or [[Scroll]] to set it", num(r.now), num(r.lo), num(r.hi))))
        .child(spot.mark())
        .child(div().absolute().left_0().right_0().top(px(2.)).h(px(5.)).rounded(px(2.)).bg(WELL_LINE))
        .child(div().absolute().left_0().w(relative(place)).top(px(2.)).h(px(5.)).rounded(px(2.)).bg(if place >= 1. { GOLD_HI } else { GOLD_FADE }))
        .child(div().absolute().left(relative(place)).ml(px(-3.)).top_0().w(px(6.)).h(px(9.)).rounded(px(1.)).bg(GOLD).border_1().border_color(c(0)))
        .when(free, |d| d.on_mouse_down(MouseButton::Left, press).on_click(|_, _, cx| cx.stop_propagation())
            .on_scroll(move |e: &ScrollEvent, _, cx| if let Some(up) = wheel::notch(&turned, e, cx) { let to = Roll { now, ..r }.stepped(up); if to != now { turn.roll(at, line, k, to, cx) } })
            .child(follow(state, Rc::new(move |_, p| value(p)), on(move |(_, v), _: &mut Window, cx: &mut App| if v != r.now { back.roll(at, line, k, v, cx) }))));
    // Dragged, it stays in sight with the mouse off the row.
    let set = div().flex().flex_1().min_w_0().justify_center().items_center().gap(px(4.)).child(end(r.lo)).child(bar).child(end(r.hi));
    (now, set.when(dragged.is_none() && sent.is_none(), |d| d.opacity(0.).group_hover("mod", |s| s.opacity(1.))).into_any_element())
}

/// What the press would do to a mod: a sign, its chance unless it's sure, and the row's tint.
fn fate_ink(f: &Fated) -> (char, Rgba, String) {
    match f.fate {
        Fate::Goes => ('\u{f00d}', DOWN, "Removed".into()), Fate::Stays => ('\u{f023}', DIM, "Locked".into()), Fate::Fractures => ('\u{f023}', MOD_FRACTURED, "Fractured".into()),
        Fate::Turns(to) => ('\u{f362}', match to { "Fire" => c(0xff7a52), "Cold" => c(0x6cc0ff), "Lightning" => c(0xffd84a), _ => c(0xd77bff) }, format!("Turns to {to}")),
        Fate::Raised => ('\u{f062}', MOD_CRAFTED, "Raised".into()), Fate::Lowered => ('\u{f063}', DOWN, "Lowered".into()), Fate::Takes(_) => ('\u{f6e3}', MARK, "Forgemark".into()),
    }
}
fn fate_chip(f: &Fated) -> Stateful<Div> {
    let (sign, ink, says) = fate_ink(f);
    div().placed(("fate", f.at)).flex().flex_none().items_center().gap(px(3.)).px(px(5.)).rounded(px(2.)).border_1().border_color(dim(ink, 0.6)).bg(SOLID).num(XS).semibold().text_color(ink).whitespace_nowrap().child(icon(sign, px(9.))).children(f.chance.map(pct)).tooltip(tip(says))
}

fn mod_row(u: &U, n: usize, l: &Line, glows: bool, w: &mut Window, cx: &mut App) -> AnyElement {
    let (m, b) = (l.of, &u.b);
    let gone = l.at.is_none();
    let marked = m.mark.as_ref().filter(|k| k.kind != Mark::Upgrade);
    let (p, s) = (m.side == Gen::Prefix, if m.side == Gen::Prefix { "P" } else { "S" });
    let side = if m.unrevealed { format!("{s} ?") } else if m.desecrated { format!("{s} Des") } else { s.into() };
    let ink = if m.mark.is_some() { MARK } else if m.unrevealed || m.desecrated { MOD_DESECRATED } else if m.fractured { MOD_FRACTURED } else if gone { FAINT } else if p { PREFIX } else { SUFFIX };
    let words = if marked.is_some() { MARK } else if m.unrevealed { MOD_DESECRATED } else if m.fractured { MOD_FRACTURED } else if m.desecrated { MOD_DESECRATED } else if m.crafted { MOD_CRAFTED } else if m.cultivated { MOD_CULTIVATED } else { MAGIC };
    let tier = m.tier.filter(|t| *t > 0 && !m.unique && !m.unrevealed && !m.desecrated);
    let by = b.item.raise(m);
    // With something in hand a press on the row is for that.
    let rolls_free = !b.held() && !b.item.locked() && u.picked().is_none();
    let texts: Vec<AnyElement> = if let Some(k) = marked { vec![div().italic().child(mark_label(k)).into_any_element()] }
        else if m.unrevealed { vec![div().italic().child(if gone { "Unrevealed".into() } else { format!("Unrevealed Desecrated {}{}", if p { "Prefix" } else { "Suffix" }, m.veil.as_ref().and_then(|v| v.lord).map_or(String::new(), |l| format!(" ({l})"))) }).into_any_element()] }
        else if gone { m.lines.iter().map(|t| div().line_through().child(clean(t)).into_any_element()).collect() }
        else { m.lines.iter().enumerate().map(|(j, t)| {
            let shown = with_range(t).to_owned();
            let all = rolls(with_range(t));
            let at = l.at.expect("on the item");
            // Once for a mod of two lines.
            let given = |words: AnyElement| if m.cultivated && j == 0 { after_orb("Vaal Cultivation Orb", ("cultivated", n), words).into_any_element() } else { words };
            if all.is_empty() { let shown = raised(&shown, by); let said = no_range(&shown); return div().relative().children(word(|| said)).child(given(line(&shown).into_any_element())).into_any_element() }
            let (mut text, mut bars) = (shown, vec![]);
            for (k, r) in all.into_iter().enumerate() {
                let (now, bar) = roll_bar(u, at, j, k, r, rolls_free, w, cx);
                if now != r.now { text = set_roll(&text, k, now) }
                bars.push(bar);
            }
            let said = no_range(&raised(&text, by));
            div().relative().pb(px(9.)).child(given(line(&said).into_any_element())).children(word(|| said))
                .when(rolls_free, |d| d.child(div().absolute().left_0().right_0().bottom_0().h(px(9.)).flex().justify_center().gap(px(12.)).children(bars))).into_any_element()
        }).collect() };
    // A click with a mod in hand puts that there, not the currency.
    let free = l.at.filter(|_| u.own.drag.is_none() && !u.own.replaces());
    let level = free.and_then(|at| u.shows.levels.iter().find(|x| x.0 == at)).map(|x| x.1);
    let fate = free.and_then(|at| u.shows.fates.iter().find(|f| f.at == at));
    // The one it's sure to be stands out.
    let alone = fate.is_some_and(|f| f.chance.is_none() && u.shows.fates.iter().filter(|x| x.fate == f.fate).count() == 1 && b.item.mods.len() > 1);
    let middle = div().flex().flex_col().flex_1().min_w_0().text_center().children(texts);
    let gives = m.lines.iter().map(|t| no_range(with_range(t))).collect::<Vec<_>>().join("\n");
    let row = says(div().placed(("mod", n)), if gone || marked.is_some() || m.unrevealed { "" } else { &gives }, u.poe2, None).group("mod").relative().flex().w_full().items_center().gap(px(4.)).rounded(px(2.)).label(MD).text_color(words)
        .when(m.fractured || marked.is_some(), |d| d.border_l_3().border_color(if marked.is_some() { MARK } else { MOD_FRACTURED }).bg(dim(if marked.is_some() { MARK } else { MOD_FRACTURED }, 0.11)))
        .when_some(fate.filter(|f| f.fate != Fate::Stays), |d, f| d.child(div().absolute().top_0().bottom_0().left(px(-5.)).right(px(-5.)).rounded(px(2.)).bg(dim(fate_ink(f).1, 0.13 + if alone { 0.13 } else { 0. })).map(|d| if u.tried { d.border_1().border_dashed().border_color(dim(fate_ink(f).1, 0.75)) } else if alone { d.shadow(vec![shadow(0., 0., 0., 1., dim(fate_ink(f).1, 0.55), true)]) } else { d })))
        .when(glows, |d| d.bg(ca(0xffd278, 0.1)).shadow(vec![shadow(0., 0., 0., 1., ca(0xffe2a0, 0.55), true)]));
    let mut raised_by = (by > 0 && !gone && !m.unique).then(|| part_chip(format!("+{by}%"), MOD_CRAFTED, MOD_CRAFTED).tooltip(tip(b.item.raised_by(m))));
    // Over what stands there: nothing moves when it comes.
    let over = (fate.is_some() || level.is_some()).then(|| div().absolute().right_0().top_0().bottom_0().flex().items_center().gap(px(3.))
        .children(level.map(|l| { let ink = fate.map_or(DIM, |f| fate_ink(f).1); div().placed(("level", free.unwrap_or_default())).flex_none().min_w(px(22.)).px(px(3.)).text_center().rounded(px(2.)).border_1().border_color(dim(ink, 0.5)).bg(SOLID).num(XS).text_color(ink).child(l.to_string()).tooltip(tip("Modifier Level")) }))
        .children(if fate.is_none() { raised_by.take() } else { None }).children(fate.map(fate_chip)));
    // A level and a chance take more than the gutter: a long line wraps before them.
    let wide = if level.is_some() && fate.is_some_and(|f| f.chance.is_some()) { 24. } else { 0. };
    let row = if m.unique { row.child(middle).children(over) } else {
        let fractured = m.fractured.then(|| part_chip("Fractured", c(0xd8c48c), c(0xd8c48c)));
        let forged = m.mark.as_ref().is_some_and(|k| k.kind == Mark::Upgrade).then(|| part_chip("Forgemarked", c(0xf08a78), MARK));
        row.child(div().flex().flex_none().items_center().gap(px(4.)).min_w(px(GUTTER)).num(XS).child(div().text_color(ink).child(side)).children(tier.map(tier_badge)))
            .child(middle).child(div().relative().flex_none().min_w(px(GUTTER + wide)).child(div().flex().justify_end().gap(px(3.)).when(over.is_some(), |d| d.invisible()).children(fractured).children(forged).children(raised_by)).children(over))
    };
    if let Some(at) = l.at {
        let (me, menu, holds, puts, tell) = (u.me.clone(), u.clone(), b.held(), u.puts(at), u.tell.clone());
        let full = puts.is_some();
        let row = row.cursor(woke_ui::cursors::ROW).hover(|s| s.bg(ca(0xffffff, 0.06)))
            .on_click(move |_, _, cx| { cx.stop_propagation(); if let Some(puts) = &puts { if let Some((rev, new)) = puts { tell(crate::feature::Do::On(*rev, Edit::Replace(at, new.data.clone(), new.comes))) } return } let _ = me.update(cx, |this: &mut CraftWindow, cx| if holds { this.slam(Some(at), cx) } else { this.show_mod(at, cx) }); })
            .on_mouse_down(MouseButton::Right, move |e, _, cx| if !full { cx.stop_propagation(); mod_menu(&menu, at, e, cx) })
            .map(|d| if m.unique { d } else { drag::target(u, d, at) });
        let flash = match l.change { Change::New => Some((ca(0x8fe08a, 0.35), 1100)), Change::Rerolled => Some((ca(0xffd84a, 0.3), 900)), _ => None };
        // A roll being set is a step each time: it doesn't flash at every one.
        match flash.filter(|_| b.steps[b.at].roll.is_none()) {
            Some((ink, ms)) => row.child(div().absolute().inset_0().rounded(px(2.)).with_animation(SharedString::from(format!("change-{}-{at}", b.rev)), Animation::new(Duration::from_millis(ms)), move |d, t| d.bg(dim(ink, 1. - t)))).into_any_element(),
            None => row.into_any_element(),
        }
    } else {
        row.with_animation(SharedString::from(format!("gone-{}-{n}", b.rev)), Animation::new(Duration::from_millis(1200)), |d, t| if t >= 1. { d.hidden() } else { d.opacity(0.8 * (1. - t)) }).into_any_element()
    }
}

/// A right-click on a mod: what a hand can do to it.
fn mod_menu(u: &U, at: usize, e: &MouseDownEvent, cx: &mut App) {
    let (i, m) = (&u.b.item, &u.b.item.mods[at]);
    // A unique's own are what it is.
    if m.unique { return }
    (u.tell)(crate::feature::Do::Drop);
    // One the lists don't know (an essence's, a new one) has no tiers; its numbers roll in the range its copy gives.
    let data = m.data.clone();
    let mut tiers: Vec<Arc<CraftMod>> = data.as_ref().map_or(vec![], |d| { let words = template(&d.text); let (of, more, any) = if m.crafted && !u.poe2 { (&u.b.pool.bench, None, true) } else { (&u.b.pool.mods, Some(&u.b.pool.unlocked), false) }; of.iter().chain(more.into_iter().flatten()).filter(|x| x.side == m.side && x.pool == d.pool && x.family == d.family && (any || x.level <= i.level) && template(&x.text) == words).cloned().collect() });
    if tiers.is_empty() && let Some(d) = &data { tiers = i.types.ladder(d); tiers.retain(|x| x.level <= i.level) }
    tiers.sort_by_key(|x| x.tier);
    // A mark, or one not revealed yet, has nothing to change.
    let empty = m.unrevealed || m.mark.as_ref().is_some_and(|k| k.kind != Mark::Upgrade);
    // "Desecrated Modifiers cannot be Fractured" (keywords.json).
    let (locks, turns) = (!empty && (m.fractured || !m.desecrated), !empty && (data.is_some() || m.lines.iter().any(|l| !rolls(with_range(l)).is_empty())));
    let swaps = !m.fractured && !i.finished() && !i.mirrored && i.rarity != Rarity::Unique;
    let (u, fractured) = (u.clone(), m.fractured);
    let title = if m.unrevealed { format!("Unrevealed Desecrated {}", if m.side == Gen::Prefix { "Prefix" } else { "Suffix" }) } else if let (true, Some(k)) = (empty, &m.mark) { mark_label(k) } else { m.lines.iter().map(|l| clean(l)).collect::<Vec<_>>().join(" / ") };
    let popups = u.popups.clone();
    let inner = popups.clone();
    popups.update(cx, |p, cx| p.show("craft-mod-menu", e.position, cx, move |_, _| {
        let rev = u.b.rev;
        let act = |how: ModEdit| { let tell = u.tell.clone(); on(move |(), _: &mut Window, _: &mut App| tell(crate::feature::Do::On(rev, Edit::Mod(at, how.clone())))) };
        let chips = div().flex().flex_wrap().items_center().gap(px(3.)).children(tiers.iter().map(|t| {
            let (go, close): (_, gpui::Entity<Popups>) = (act(ModEdit::Tier(t.clone())), inner.clone());
            chip_button(SharedString::from(format!("tier-{}", t.tier)), data.as_ref().is_some_and(|d| Arc::ptr_eq(t, d) || (t.tier == d.tier && t.text == d.text))).child(format!("T{}", t.tier)).tooltip(tip(one_line(&t.text))).on_click(move |_, w, cx| { close.update(cx, |p, cx| p.close(cx)); go((), w, cx) })
        }));
        let top = div().flex().flex_col().gap(px(5.)).px(px(6.)).pt(px(4.)).pb(px(6.)).border_b_1().border_color(LINE).child(line(&title))
            .when(tiers.len() > 1, |d| d.child(div().flex().items_start().gap(px(6.)).child(small("Tier:")).child(chips.flex_1())));
        let mut all = vec![];
        if swaps { let me = u.me.clone(); all.push(entry("Replace with…", on(move |(), _: &mut Window, cx: &mut App| { let _ = me.update(cx, |this, cx| this.replace_with(at, cx)); })).sign('\u{f362}').into()) }
        all.push(entry("Remove it", act(ModEdit::Remove)).sign('\u{f00d}').into());
        if locks { all.push(entry(if fractured { "Remove fracture" } else { "Fracture" }, act(ModEdit::Fracture)).sign(if fractured { '\u{f09c}' } else { '\u{f023}' }).into()) }
        if turns {
            all.push(entry("Reroll its numbers", act(ModEdit::Reroll)).sign('\u{f522}').into());
            all.push(entry("Best roll of its tier", act(ModEdit::Best)).sign('\u{f005}').into());
        }
        menu_under(Some(top.into_any_element()), &inner, all)
    }));
}

/// What the row, the rune or the outcome under the mouse would put on the item.
fn previews(u: &U) -> Vec<(&'static str, String, Rgba)> {
    let (b, own) = (&u.b, &u.own);
    let mut out = vec![];
    if let Some(id) = own.outcome {
        let o = b.corrupting.outcomes.iter().chain(b.blocks.iter().flat_map(|b| &b.outcomes)).find(|o| o.id == id);
        match (id, o) {
            ("socket", _) => out.push(("+ Sock", "an augment socket, past the limit".into(), RUNE)),
            ("quality", _) => out.push(("+ Q", "quality raised, up to 23%".into(), c(0xb9b2ff))),
            (id, Some(o)) if id.contains("enchant") => out.push(("+ Ench", if o.list.is_empty() { o.label.clone() } else { format!("one of {} corruption enchantments", o.list.len()) }, c(0xd2aaff))),
            _ => {}
        }
    }
    if let Some((g, text)) = &own.row { out.push((if *g == Gen::Prefix { "+ P" } else { "+ S" }, one_line(text), c(0xb9b2ff))) }
    if let Some(r) = hovered(u) {
        out.extend(r.lines.iter().map(|l| ("+ Rune", l.clone(), RUNE)));
        for (_, m) in aldur(&b.item, &b.pool, r) { let by = b.item.raise(&m); out.extend(m.lines.iter().map(|l| ("Turns", clean(&raised(l, by)), c(0xffcf8a)))) }
    }
    out
}
fn hovered(u: &U) -> Option<&Rune> { let n = u.own.rune.as_ref()?; u.b.runes.iter().find(|r| r.name == *n) }

/// A line of its numbers: what it is, what its base has, and what it has.
fn number(label: &str, base: Option<String>, now: String, ink: Rgba) -> Div {
    let label: SharedString = format!("{label}: ").into();
    div().flex().flex_none().items_center().child(div().text_color(FAINT).whitespace_nowrap().child(label).pr(px(4.))).children(base.map(|b| div().flex().child(div().num(MD).semibold().text_color(FG).child(b)).child(div().px(px(4.)).text_color(FAINT).child("→")))).child(div().num(MD).semibold().text_color(ink).child(now))
}
/// How much more or less it is, after a number.
fn differs(d: Div, by: f64, text: String) -> Div { d.when(by != 0., |r| r.child(div().placed("differs").pl(px(5.)).num(SM).semibold().text_color(if by > 0. { UP } else { DOWN }).child(format!("{}{text}", if by > 0. { "+" } else { "" })))) }
/// `tried`: its numbers with a mod replaced, shown in place of its own; `could`: all it could come to.
fn weapon_lines(u: &U, tried: Option<&Numbers>, could: &[Numbers]) -> Vec<Div> {
    let Numbers { weapon: Some(own), .. } = &u.b.numbers else { return vec![] };
    let s = tried.and_then(|n| n.weapon.as_ref()).unwrap_or(own);
    let bare = u.b.numbers_bare.weapon.as_ref();
    let was = |now: &str, then: Option<String>| then.filter(|t| t != now);
    let hit = |h: (f64, f64)| format!("{}-{}", num(h.0), num(h.1));
    let mid = |h: Option<(f64, f64)>| h.map_or(0., |h| (h.0 + h.1) / 2.);
    let ink = |changed: bool| if changed { MOD_CRAFTED } else { FG };
    let mut out: Vec<Div> = Damage::ALL.into_iter().filter_map(|d| {
        let at = d as usize;
        if own.damage[at].is_none() && !could.iter().any(|n| n.weapon.as_ref().is_some_and(|w| w.damage[at].is_some())) { return None }
        let now = s.damage[at].map_or("0".into(), hit);
        let ink = match d { Damage::Physical => ink(s.changed[0]), Damage::Fire => c(0xff7a52), Damage::Cold => c(0x6cc0ff), Damage::Lightning => c(0xffd84a), Damage::Chaos => c(0xd77bff) };
        let by = mid(s.damage[at]) - mid(own.damage[at]);
        Some(differs(number(&format!("{} Damage", d.name()), was(&now, bare.filter(|_| d == Damage::Physical).and_then(|b| b.damage[0]).map(hit)), now, ink), by, num(by)))
    }).collect();
    let crit = |v: f64| format!("{}%", to_fixed(v, 2));
    out.push(differs(number(if u.poe2 { "Critical Hit Chance" } else { "Critical Strike Chance" }, was(&crit(s.crit), bare.map(|b| crit(b.crit))), crit(s.crit), ink(s.changed[1])), s.crit - own.crit, crit(s.crit - own.crit)));
    let aps = |v: f64| to_fixed(v, 2);
    out.push(differs(number("Attacks per Second", was(&aps(s.aps), bare.map(|b| aps(b.aps))), aps(s.aps), ink(s.changed[2])), s.aps - own.aps, aps(s.aps - own.aps)));
    out
}
fn defence_lines(u: &U, tried: Option<&Numbers>, could: &[Numbers]) -> Vec<Div> {
    let Some(own) = &u.b.numbers.defence else { return vec![] };
    let tried = tried.and_then(|n| n.defence.as_ref());
    let d = tried.unwrap_or(own);
    let was = if tried.is_some() { Some(own) } else { u.b.before.as_ref().and(u.b.numbers_before.defence.as_ref()) };
    (0..3).filter(|k| own[*k] != 0. || could.iter().any(|n| n.defence.is_some_and(|d| d[*k] != 0.))).map(|k| {
        let base = u.b.numbers_bare.defence.map(|b| b[k]).filter(|b| *b != d[k]).map(num);
        let by = was.map_or(0., |b| d[k] - b[k]);
        differs(number(NAMES[k], base, num(d[k]), MOD_CRAFTED), by, num(by))
    }).collect()
}
/// Its sockets: a full one is clicked to change its rune, a plus to put one in. There is always one more, whatever the game allows.
/// With a currency in hand a click there uses it, as anywhere on the item.
fn sockets(u: &U) -> Option<Div> {
    let i = &u.b.item;
    if !super::sockets::has(u) { return None }
    let copied = copied_sockets(i);
    let to = |slot: Option<usize>| { let (set, tell) = (u.own_click(move |o| o.slot = slot.filter(|_| o.slot != slot)), u.tell.clone()); let me = u.me.clone(); move |e: &gpui::ClickEvent, w: &mut Window, cx: &mut App| {
        tell(crate::feature::Do::View(crate::bench::View::Sockets));
        let _ = me.update(cx, |this, _| for h in [&this.main, &this.runes] { h.set_offset(gpui::point(px(0.), px(0.))) });
        set(e, w, cx)
    } };
    let ring = |id: (&'static str, usize)| div().placed(id).flex().flex_none().items_center().justify_center().size(px(26.)).rounded_full().border_1().when(!u.b.held, |d| d.cursor_pointer()).bg(c(0x14120d));
    let empty = |id| ring(id).border_dashed().border_color(GOLD).text_color(GOLD).hover(|s| s.text_color(GOLD_HI).bg(CHIP_ON)).child(icon('\u{f067}', px(10.))).tooltip(tip("Put a rune in")).when(!u.b.held, |d| d.on_click(to(None)));
    let free = crate::sim::free_sockets(i);
    Some(div().flex().flex_wrap().justify_center().items_center().gap(px(8.)).child(div().text_color(FAINT).child("Sockets:"))
        .children((0..copied).map(|n| ring(("copied", n as usize)).border_color(RUNE).bg(linear_gradient(135., linear_color_stop(c(0xbfe6ff), 0.), linear_color_stop(c(0x1f5a8a), 1.))).tooltip(tip("A rune (the copy doesn't say which)")).when(!u.b.held, |d| d.on_click(to(None)))))
        .children(i.runes.iter().enumerate().map(|(n, r)| { let on = u.own.slot == Some(n); named(ring(("socket", n)), r).border_color(if on { c(0xffcf6a) } else { RUNE }).when(on, |d| d.shadow(vec![shadow(0., 0., 7., 0., ca(0xffc85a, 0.5), false)])).child(pic(r, 20., '\u{f3a5}')).when(!u.b.held, |d| d.on_click(to(Some(n)))) }))
        .children((0..free).map(|n| empty(("free", n as usize))))
        .when(free == 0, |d| d.child(empty(("next", 0)))))
}
pub fn card(u: &U, w: &mut Window, cx: &mut App) -> AnyElement {
    let (b, i) = (&u.b, &*u.b.item);
    let before = b.before.as_deref();
    let (ink, edge) = inks(i.rarity);
    let double = i.base != i.name;
    let art = if i.rarity == Rarity::Unique && is(Is::Unique, &i.name) { &i.name } else { &i.base };
    let head = div().relative().flex().flex_none().items_center().justify_center().gap(px(8.)).min_h(px(if double { 54. } else { 34. })).px(px(if double { 46. } else { 34. })).py(px(2.)).label(XL).text_color(ink)
        .child(header(i.rarity, double, u.poe2)).child(div().relative().flex_none().child(pic(art, 34., '\u{f1b2}')))
        .child(div().relative().flex().flex_col().min_w_0().line_height(relative(1.2)).child(div().placed("item-name").children(word(|| i.name.clone())).child(i.name.clone())).when(double, |d| d.child(name_of("item-base", &i.base).whitespace_normal())));

    // Only what changed lights up, never the whole card.
    let fresh = |now: bool| now && before.is_some();
    let new_line = |id: &'static str, on: bool| on.then(|| div().absolute().inset_0().with_animation((id, b.rev), Animation::new(Duration::from_millis(1100)), |d, t| d.bg(ca(0x8fe08a, 0.35 * (1. - t)))));
    let lit = |d: Div, id: &'static str, on: bool| d.relative().children(new_line(id, on));
    let (tried, could) = (u.tried(), u.could());
    let mut first = true;
    let mut block = || section(std::mem::take(&mut first), i.rarity, u.poe2);
    let numbers = block().child(div().text_color(FAINT).child(i.class.to_string())).when(i.quality != 0, |d| d.child(lit(number(&i.catalyst.map_or("Quality".into(), |w| format!("Quality ({w} Modifiers)")), None, format!("+{}%", i.quality), MOD_CRAFTED), "new-quality", before.is_some_and(|p| p.quality != i.quality || p.catalyst != i.catalyst))))
        .children(weapon_lines(u, tried.as_ref(), &could)).children(defence_lines(u, tried.as_ref(), &could)).children(sockets(u).map(|d| lit(d, "new-sockets", before.is_some_and(|p| p.sockets != i.sockets))));
    let level = block().child(lit(number("Item Level", None, i.level.to_string(), FG), "new-level", before.is_some_and(|p| p.level != i.level)));
    let own = (!b.implicits.is_empty() || i.enchant.is_some() || !i.anoints.is_empty()).then(|| block()
        .children(i.anoints.iter().map(|a| div().relative().text_center().text_color(MOD_ENCHANT).children(new_line("new-anoint", fresh(before.is_some_and(|p| !p.anoints.contains(a))))).child(div().flex().gap(px(4.)).child("Allocates").child(div().text_color(GOLD_HI).children(word(|| a.clone())).child(a.clone())))))
        .children(b.implicits.iter().enumerate().map(|(n, l)| says(div().id(("implicit", n)), l, u.poe2, None).text_center().text_color(MAGIC).map(|d| if n + i.vaal_implicits >= b.implicits.len() { d.child(after_orb("Vaal Orb", ("vaal-implicit", n), line(l))) } else { d.child(line(l)) })))
        .children([(&i.enchant, before.and_then(|p| p.enchant.as_ref()), "new-enchant"), (&i.enchant2, before.and_then(|p| p.enchant2.as_ref()), "new-enchant-2")].into_iter().filter_map(|(now, was, id)| { let now = now.as_ref()?; Some(div().relative().text_center().text_color(MOD_ENCHANT).children(new_line(id, fresh(was.is_none()))).child(after_orb("Vaal Orb", SharedString::from(format!("vaal-{id}")), line(now)))) })));
    let runes: Vec<(&String, bool)> = i.rune_lines.iter().map(|l| (l, false)).chain(i.runes.iter().enumerate().flat_map(|(n, r)| { let new = before.is_some_and(|p| i.runes.len() >= p.runes.len() && p.runes.get(n) != Some(r)); b.runes.iter().filter(move |x| x.name == *r).flat_map(move |x| x.lines.iter().map(move |l| (l, new))) })).collect();
    let runes = (!runes.is_empty()).then(|| block().children(runes.into_iter().enumerate().map(|(n, (l, new))| div().relative().flex().w_full().items_center().gap(px(4.)).text_color(MOD_ENCHANT)
        .children(new.then(|| div().absolute().inset_0().with_animation(SharedString::from(format!("new-rune-{}-{n}", b.rev)), Animation::new(Duration::from_millis(1100)), |d, t| d.bg(ca(0x8fe08a, 0.35 * (1. - t))))))
        .child(div().flex_none().w(px(GUTTER)).num(XS).child("Rune")).child(div().flex_1().min_w_0().text_center().child(line(l))).child(div().flex_none().w(px(GUTTER))))));

    let keeps = (u.own.outcome == Some("brick")).then(|| kept(i));
    let glows = |at: usize| match u.own.outcome {
        Some("brick") => keeps.as_ref().is_some_and(|k| !k[at]),
        Some("reroll" | "multiply") => !i.mods[at].unique || u.own.outcome == Some("multiply"),
        _ => false,
    };
    let more = previews(u);
    let rows: Vec<AnyElement> = lines_of(i, before).iter().enumerate().map(|(n, l)| mod_row(u, n, l, l.at.is_some_and(&glows), w, cx)).collect();
    let none = rows.is_empty() && more.is_empty();
    let mods = block().children(rows)
        .children(more.into_iter().enumerate().map(|(n, (tag, text, ink))| div().placed(("preview", n)).flex().w_full().items_center().gap(px(4.)).px(px(4.)).rounded(px(2.)).border_1().border_dashed().border_color(ink).text_color(ink)
            .child(div().flex_none().w(px(GUTTER)).num(XS).child(tag)).child(div().flex_1().min_w_0().text_center().child(no_range(&text))).child(div().flex_none().w(px(GUTTER)))))
        .when(none && u.adds().is_none(), |d| d.child(small("No modifiers"))).children(drag::place(u));
    let state = (i.fractured || i.finished()).then(|| block().when(i.fractured, |d| d.child(div().text_color(c(0xd8c48c)).child("Fractured Item"))).when(i.corrupted, |d| d.child(lit(div().text_color(MOD_CORRUPTED).child(if i.twice() { "Twice Corrupted" } else { "Corrupted" }), "new-corrupted", before.is_some_and(|p| !p.corrupted || p.twice() != i.twice())))).when(i.sanctified, |d| d.child(lit(div().text_color(GOLD_HI).child("Sanctified"), "new-sanctified", before.is_some_and(|p| !p.sanctified)))));
    let open = (!i.finished() && i.rarity != Rarity::Unique).then(|| {
        let of = |n: i32, w: &str| format!("{n} {w}{}", if n == 1 { "" } else { "es" });
        // The chance to add there stands outside the dots, with room kept for it.
        let side = |g: Gen, l: &'static str| {
            let Lands { on, chance } = u.shows.adding[g];
            let odds = div().placed(SharedString::from(format!("lands-{}", g.word()))).flex().w(px(36.)).num(XS).semibold().text_color(UP).when(on, |d| d.child(chance.map_or("+".into(), |p| format!("+{}", pct(p)))));
            let dots = div().flex().items_center().gap(px(4.)).child(div().body(XS).text_color(if on { UP } else { DIM }).child(l)).child(pips(b.slots[g]).when(on, |d| d.rounded_full().px(px(3.)).py(px(2.)).mx(px(-4.)).border_1().border_color(if u.tried { dim(UP, 0.75) } else { dim(UP, 0.) }).when(u.tried, |d| d.border_dashed()).bg(dim(UP, 0.22))));
            if g == Gen::Prefix { div().flex().items_center().gap(px(5.)).child(odds.justify_end()).child(dots) } else { div().flex().items_center().gap(px(5.)).child(dots).child(odds) }
        };
        block().child(div().placed("open").flex().gap(px(16.)).child(side(Gen::Prefix, "P")).child(side(Gen::Suffix, "S")).tooltip(tip(format!("Open: {} · {}", of(b.free.prefix, "prefix"), of(b.free.suffix, "suffix")))))
    });
    let one = |v: f64| to_fixed(v, 1);
    let foot = b.numbers.weapon.as_ref().map(|own| {
        let new = tried.as_ref().and_then(|n| n.weapon.as_ref());
        let s = new.unwrap_or(own);
        let says = |label: &'static str, v: f64| div().flex().items_center().gap(px(4.)).child(label).child(div().num(SM).semibold().text_color(FG).child(one(v)));
        let after = hovered(u).and_then(|r| b.numbers.weapon.as_ref().and({ let i = &match u.own.slot.filter(|n| *n < i.runes.len()) { Some(n) => crate::edits::change_rune_step(i, &b.pool, n, r).item, None => socket(i, &b.pool, r).into() }; b.base.numbers.with(i, &stat_lines(i, &b.runes)) }.weapon)).map(|n| div().num(SM).semibold().text_color(if n.dps >= s.dps { UP } else { DOWN }).child(format!("→ {}", one(n.dps))));
        let by = before.and(b.numbers_before.weapon.as_ref()).filter(|_| new.is_none()).map(|p| s.dps - p.dps).filter(|d| d.abs() >= 0.05);
        div().relative().flex().flex_none().flex_wrap().justify_center().gap_x(px(12.)).px(px(8.)).py(px(4.)).border_t_1().border_color(dim(edge, 0.3)).body(SM).text_color(DIM)
            .child(says("Physical", s.pdps)).child(says("Elemental", s.edps + s.cdps)).child(says("DPS", s.dps).children(after).map(|d| if new.is_some() { differs(d, s.dps - own.dps, one(s.dps - own.dps)) } else { d }))
            .children(by.map(|by| div().absolute().right(px(6.)).top(px(-6.)).num(SM).bold().text_color(if by > 0. { UP } else { DOWN }).child(format!("{}{} DPS", if by > 0. { "+" } else { "" }, one(by)))
                .with_animation(("dps", b.rev), Animation::new(Duration::from_millis(1400)), |d, t| if t >= 1. { d.hidden() } else { d.opacity(if t < 0.2 { t * 5. } else { (1. - t) * 1.25 }).mt(px(6. - 24. * t)) })))
    });
    let gone = i.gone.as_ref().map(|g| div().placed("destroyed").absolute().left(relative(0.1)).right(relative(0.1)).top(relative(0.4)).p(px(8.)).text_center().label(px(21.)).text_color(c(0xff5a4a)).border_2().border_color(c(0xff5a4a)).bg(ca(0x140000, 0.85)).child(match g { Gone::Destroyed => "Destroyed", Gone::Replaced => "Replaced by another item" }));
    let (me, armed) = (u.me.clone(), b.held());
    div().placed("card").relative().flex().flex_col().flex_none().overflow_hidden().bg(TIP_BG).border_1().border_color(dim(edge, 0.55)).label(MD).line_height(relative(1.3)).shadow(vec![shadow(0., 4., 14., 0., ca(0, 0.6), false)])
        .when(armed, |d| d.border_color(ACCENT).shadow(vec![shadow(0., 0., 0., 1., ACCENT, false), shadow(0., 0., 18., 0., ca(0xe2bb5e, 0.45), false)]))
        .on_click(move |_, _, cx| if armed { let _ = me.update(cx, |this, cx| this.slam(None, cx)); })
        .map(|d| drag::whole(u, d))
        .child(head).child(numbers).child(level).children(own).children(runes).child(mods).children(state).children(open).children(foot).children(gone).into_any_element()
}
