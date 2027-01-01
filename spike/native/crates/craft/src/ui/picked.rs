//! The left column but for the card: the currencies, the steps, what is in hand (CraftPicked.vue),
//! the Well of Souls, the Reforging Bench and the log.
use super::{CraftWindow, U, essences};
use super::bits::*;
use crate::actions::{Group, Op};
use crate::bench::{Grade, Orb};
use crate::engine::{Outcome, emotion_adds};
use crate::feature::{Do, Edit, Fold};
use crate::focus::Part;
use crate::Str;
use crate::item::Mark;
use crate::pool::Gen;
use crate::text::s;
use gpui::{Animation, AnimationExt as _, AnyElement, App, Context, Div, Pixels, ScrollHandle, ScrollEvent, SharedString, Window, anchored, deferred, div, prelude::*, px, relative};
use std::time::Duration;
use woke_ui::look::{tall, wide};
use woke_ui::parts::bits::{icon_button, info};
use woke_ui::parts::look::*;
use woke_ui::parts::reach::ByKey as _;
use woke_ui::places::{Placed as _, spot};
use woke_ui::text_input::wheel;
use woke_ui::widgets::{button, tip};

/// What one of the bench's or Harvest's does and takes.
fn told(g: &Grade) -> String { let cost = cost_words(g.cost.iter().copied()); format!("{}{}", g.text.as_deref().unwrap_or(&g.name), if cost.is_empty() { cost } else { format!("\nCosts {cost}") }) }
/// Harvest's, too many for a list: each kind under its own head.
fn kinds(u: &U, o: &Orb) -> Vec<AnyElement> {
    let mut heads: Vec<&'static str> = vec![];
    for (h, _) in o.grades.iter().filter_map(|g| g.head.as_ref()) { if !heads.contains(h) { heads.push(h) } }
    heads.into_iter().map(|h| div().flex().flex_none().flex_col().gap(px(3.)).px(px(4.)).pb(px(6.)).child(div().label(SM).text_color(GOLD).child(h)).child(div().flex().flex_wrap().gap(px(3.)).children(o.grades.iter().filter_map(|g| g.head.as_ref().filter(|x| x.0 == h).map(|x| {
        let (id, on) = (g.id.clone(), o.on && g.id == o.now.id);
        let (pick, shut) = (u.click(move || Do::PickUp(id.clone())), u.own(|o| o.menu = None));
        div().placed(SharedString::from(format!("menu-{}", g.id))).flex().flex_none().items_center().gap(px(4.)).h(px(26.)).pl(px(3.)).pr(px(7.)).border_1().rounded(px(2.)).cursor_pointer().body(SM).text_color(FG).whitespace_nowrap()
            .map(|d| if on { d.border_color(ACCENT).bg(CHIP_ON) } else { d.border_color(CHIP_LINE).bg(CHIP_GROUND).hover(|s| s.border_color(ACCENT)) })
            .child(div().flex().items_center().gap(px(4.)).when(!g.usable || g.empty, |d| d.opacity(0.4)).children(g.art().map(|a| pic(a, 18., '\u{f51e}'))).child(x.1.clone()))
            .tooltip(tip(told(g))).on_click(move |e, w, cx| { pick(e, w, cx); shut(cx) })
    })))).into_any_element()).collect()
}
/// All that is under one icon of the rail, beside it.
fn menu(u: &U, o: &Orb, tallest: Pixels) -> AnyElement {
    let kinds = kinds(u, o);
    let many = !kinds.is_empty();
    let rows = o.grades.iter().filter(|_| !many).map(|g| {
        let (id, on) = (g.id.clone(), o.on && g.id == o.now.id);
        let (pick, shut) = (u.click(move || Do::PickUp(id.clone())), u.own(|o| o.menu = None));
        let row = div().placed(SharedString::from(format!("menu-{}", g.id)));
        match &g.text { Some(_) => row.tooltip(tip(told(g))), None => to_pick(row, &g.name, 600) }.flex().flex_none().items_center().gap(px(8.)).min_h(px(32.)).px(px(6.)).border_1().rounded(px(2.)).cursor_pointer()
            .map(|d| if on { d.border_color(ACCENT).bg(CHIP_ON) } else { d.border_color(NONE).hover(|s| s.bg(CHIP_ON)) })
            .child(div().flex().flex_1().min_w_0().items_center().gap(px(8.)).when(!g.usable || g.empty, |d| d.opacity(0.4)).child(g.art().map_or_else(|| hammer(26.), |a| pic(a, 26., '\u{f51e}'))).child(div().flex_1().whitespace_nowrap().body(MD).text_color(FG).child(g.name.to_string())).children(g.level.map(|l| small(format!("lvl {l}+")))).when(!g.cost.is_empty(), |d| d.child(small(g.cost.iter().map(|c| c.0.to_string()).collect::<Vec<_>>().join(" + "))))
                // What a catalyst or a flux is for, where its name doesn't say.
                .when(g.icon.is_some() && !g.name.contains(&g.mark), |d| d.child(small(g.mark.clone()))))
            .on_click(move |e, w, cx| { pick(e, w, cx); shut(cx) })
    });
    let list = boxed().placed("rail-menu").gap(px(1.)).p(px(4.)).map(|d| if many { d.w(px(392.)).pt(px(6.)) } else { d.min_w(px(200.)) }).max_h(tallest.min(px(620.))).overflow_y_scroll().bg(SOLID).border_color(FRAME_HI).shadow(vec![shadow(0., 6., 18., 0., ca(0, 0.7), false)]).children(rows).children(kinds);
    beside(u, &o.id, list.into_any_element())
}
fn beside(u: &U, id: &Str, list: AnyElement) -> AnyElement {
    // The gap between the two is the menu's: the mouse can cross it.
    div().absolute().left(px(40.)).top(px(-1.)).child(deferred(anchored().snap_to_window_with_margin(px(8.)).child(div().id("rail-menu-over").occlude().pl(px(5.)).on_hover(u.menu(id, true)).child(list)))).into_any_element()
}

/// Which grade an icon is at, in its corner.
fn corner(mark: SharedString) -> Div { div().absolute().right(px(1.)).bottom(px(1.)).min_w(px(13.)).px(px(2.)).text_center().label(XS).line_height(px(12.)).text_color(GOLD_HI).bg(ca(0x0a0805, 0.88)).border_1().border_color(FRAME).rounded(px(2.)).child(mark) }

/// The currencies this item takes. The wheel over one goes through those under it.
pub fn rail(u: &U, tallest: Pixels, cx: &Context<CraftWindow>) -> AnyElement {
    let b = &u.b;
    let gap = || div().flex_none().h(px(1.)).mx(px(6.)).my(px(3.)).bg(FRAME);
    let orb = |id: SharedString, on: bool| div().placed(id).relative().flex().flex_none().items_center().justify_center().size(px(42.)).border_1().rounded(px(2.)).cursor_pointer().reach()
        .map(|d| if on { d.border_color(FRAME_LIT).bg(CHIP_ON).shadow(vec![shadow(0., 0., 0., 1., FRAME_LIT, false), shadow(0., 0., 12., 0., ca(0xe3b75f, 0.55), false)]) } else { d.border_color(CHIP_LINE).bg(CHIP_GROUND).hover(|s| s.border_color(ACCENT)) });
    let mut out: Vec<AnyElement> = vec![];
    for (i, o) in b.rail.iter().enumerate() {
        if i > 0 && o.now.group != b.rail[i - 1].now.group { out.push(gap().into_any_element()) }
        let (many, id, wheeled, tell) = (o.grades.len() > 1, o.now.id.clone(), o.id.clone(), u.tell.clone());
        let icon = orb(format!("orb-{}", o.id).into(), o.on);
        // One that has a menu says what it is there.
        out.push(if many { icon.on_hover(u.menu(&o.id, false)) } else { to_pick(icon, &o.now.name, 500) }
            .child(div().when(!o.usable, |d| d.opacity(0.35)).child(if &*o.id == "bench" { hammer(34.) } else { face(o.now, 34.) }))
            .when(many && !o.mark.is_empty(), |d| d.child(corner(o.mark.clone().into())))
            .when(i < 9, |d| d.child(div().absolute().left(px(2.)).top(px(1.)).num(XS).line_height(px(11.)).text_color(FAINT).child((i + 1).to_string())))
            .when(many, |d| d.child(div().absolute().right(px(2.)).top(px(2.)).text_color(GOLD_FADE).child(super::bits::more())))
            .when(many && u.own.menu.as_ref() == Some(&o.id), |d| d.child(menu(u, o, tallest)))
            .on_click(u.click(move || Do::PickUp(id.clone())))
            .when(many, |d| d.on_scroll(move |e: &ScrollEvent, _, cx| if let Some(up) = wheel::notch(("grade", &*wheeled), e, cx) { tell(Do::Grade(wheeled.clone(), up)) }))
            .into_any_element());
    }
    if !b.essences.is_empty() {
        if !out.is_empty() { out.push(gap().into_any_element()) }
        let on = b.pick.as_ref().and_then(|p| p.essence.as_ref()).is_some_and(|e| e.emotion.is_none());
        let id: Str = essences::ICON.into();
        let open = u.own.menu.as_ref() == Some(&id);
        let (tell, last, mark) = (u.tell.clone(), b.essence_now.as_ref().map(|e| (e.0.essence.clone(), e.0.side)), b.essence_now.as_ref().map_or("", |e| e.1));
        let list = u.list.clone();
        let (pick, show) = (last.clone().map(|(name, side)| u.click(move || Do::Essence(name.clone(), side))), { let id = id.clone(); u.own_click(move |o| o.menu = Some(id.clone())) });
        out.push(orb("orb-essences".into(), on).on_hover(u.menu(&id, false)).child(pic(&b.essence_icon, 34., '\u{f0c3}'))
            .when(!mark.is_empty(), |d| d.child(corner(mark.into())))
            .child(div().absolute().right(px(2.)).top(px(2.)).text_color(GOLD_FADE).child(super::bits::more()))
            .when(open, |d| d.child(beside(u, &id, essences::menu(u, tallest, cx))))
            // The last one picked, as the others do. Before there is one, the list. By keyboard there is no hover: the list again.
            .on_click(move |e, w, cx| match &pick { Some(pick) if !e.is_keyboard() => pick(e, w, cx), _ => { show(e, w, cx); if e.is_keyboard() { let list = list.clone(); w.defer(cx, move |w, cx| w.focus(&list, cx)) } } })
            .when(last.is_some(), |d| d.on_scroll(move |e: &ScrollEvent, _, cx| if let Some(up) = wheel::notch(("grade", essences::ICON), e, cx) { tell(Do::Rank(up)) }))
            .into_any_element());
    }
    div().placed("rail").flex().flex_none().flex_col().gap(px(4.)).min_h_0().max_h_full().pl(px(2.)).pr(px(2.)).py(px(2.)).overflow_y_scroll().children(out).into_any_element()
}

/// Undo, redo, and every step so far. The flag is your item; steps ahead of you are pale until you press anew.
pub fn steps(u: &U, scroll: &ScrollHandle) -> AnyElement {
    let b = &u.b;
    let (back, on) = (b.at > 0, b.at + 1 < b.steps.len());
    let arrow = |id: &'static str, sign, title: &'static str, can: bool, by: i32| icon_button(id, sign, title).off(!can).when(can, |d| d.on_click(u.click(move || Do::Step(by))));
    let all = b.steps.iter().enumerate().map(|(i, s)| {
        let now = i == b.at;
        let chip = div().placed(("step", i)).flex().flex_none().items_center().justify_center().gap(px(4.)).min_w(px(26.)).h(tall(26.)).px(px(4.)).border_1().rounded(px(2.)).body(SM).text_color(DIM).whitespace_nowrap().cursor_pointer().reach()
            .map(|d| if now { d.border_color(FRAME_LIT).bg(CHIP_ON).text_color(FG) } else { d.border_color(CHIP_LINE).bg(CHIP_GROUND).hover(|s| s.border_color(FRAME_HI)) })
            .on_click(u.click(move || Do::Go(i)));
        let chip = chip.relative().when(now, |d| d.children(spot(|| "step-now")));
        let chip = match &s.used {
            Some(n) => named(chip, n).child(pic(n, 18., '\u{f111}')),
            None if i == 0 => chip.child(icon('\u{f024}', XS)).tooltip(tip(format!("{}\n[[Click]] to go back to your item\n[[Ctrl + Z]] One step back", s.note))),
            None => chip.child(icon('\u{f304}', XS)).child(s.label.clone()).tooltip(tip(format!("{}\n[[Click]] to go back to this step", s.note))),
        };
        div().flex().flex_none().items_center().when(i > b.at, |d| d.opacity(0.5)).when(i > 0, |d| d.child(div().flex_none().w(px(8.)).h(px(1.)).bg(FRAME))).child(chip)
    });
    div().flex().flex_none().items_center().gap(px(8.))
        .child(div().flex().flex_none().gap(px(2.)).child(arrow("undo", '\u{f0e2}', "Undo\n[[Ctrl + Z]] or the mouse's Back button", back, -1)).child(arrow("redo", '\u{f01e}', "Redo\n[[Ctrl + Y]] or the mouse's Forward button", on, 1)))
        .child(div().placed("steps").flex().flex_1().min_w_0().py(px(1.)).overflow_x_scroll().track_scroll(scroll).children(all)).into_any_element()
}

/// A Greater or Perfect orb on a low item: how much is left for it to roll.
fn grade_warn(o: &Outcome, level: i32) -> Option<String> {
    let a = &o.action;
    let min = a.min_level.filter(|l| *l > 0)?;
    // Only for one that rolls a mod now: a bone or a vial adds from a list of its own.
    let rolls = match a.op { Op::Add | Op::Swap | Op::Reroll => true, Op::Forgemark => a.mark == Some(Mark::Forge), _ => false };
    if !o.ok() || a.vial.is_some() || !rolls { return None }
    let n = o.can_add().count();
    (n <= 6).then(|| if n > 0 { format!("Only {n} modifier{} on an item level {level} item reach this orb's level {min}.", s(n)) } else { format!("Nothing on an item level {level} item reaches this orb's level {min}: pick a lower grade.") })
}
/// What an essence, alloy or emotion always adds: each mod with its side. A Liquid Emotion with
/// two: those it can add now, or both when neither fits.
fn forced(u: &U, o: &Outcome) -> Vec<(String, String)> {
    let Some(f) = &o.forced else { return vec![] };
    let both = f.alts();
    if both.is_empty() { return vec![(f.sides.iter().map(|g| g.word()).collect::<Vec<_>>().join(" or "), one_line(&f.text))] }
    let fit = emotion_adds(&u.b.item, f);
    let list = if fit.is_empty() { std::iter::once(f).chain(both).collect() } else { fit };
    list.into_iter().map(|a| (a.side.word().to_owned(), one_line(&a.text))).collect()
}

/// What is in hand. Always there and always as tall, so nothing under it moves when you pick another.
pub fn picked(u: &U, _: &mut Window, _: &mut App) -> AnyElement {
    let b = &u.b;
    let words_room = tall(47.);
    // PoE 1's only one with more is a catalyst's types.
    let picking = u.poe2 || b.rail.iter().any(|o| o.grades.len() > 1);
    let room = tall(34.) + words_room + px(22.) + if picking { px(32.) } else { px(0.) };
    let frame = div().placed("picked").flex().flex_none().flex_col().gap(px(4.)).h(room).p(px(8.)).border_1().border_color(FRAME).rounded(px(3.)).bg(vertical(ca(0xe2bb5e, 0.07), ca(0, 0.25))).body(SM);
    let (Some(p), Some(o)) = (&b.pick, &b.outcome) else {
        return frame.items_center().justify_center().text_color(DIM).child(div().body(MD).child("Nothing held")).child("Pick a currency on the left to see what it does").into_any_element();
    };
    let a = &p.action;
    // The bench's and Harvest's are no items: they say what they take instead.
    let made = a.group == Group::Craft;
    let top = div().flex().flex_none().items_center().gap(px(8.)).h(tall(34.)).min_w_0().child(div().flex_none().child(face(a, 34.)))
        .child({ let name = name_alone("picked-name", &a.name); if made { name.tooltip(tip(a.text.to_string())) } else { to_pick(name, &a.name, 60) } }.body(MD).semibold().text_color(FG))
        .when(!o.notes.is_empty(), |d| d.child(help("notes", o.notes.join("\n")))).child(grow())
        .when(a.op != Op::Bench, |d| d.child(if made { u.money("picked-price", u.cost(a.cost.iter().copied()), "") } else { u.money("picked-price", u.worth(&a.name), &a.name) }))
        .when(!matches!(a.op, Op::Forgemark | Op::Bench), |d| d.child(primary("use").child("Use").off(!b.can_use).when(b.can_use, |d| d.on_click(u.click(|| Do::Use)))));
    let grades = b.rail.iter().find(|o| o.on).map_or(&[][..], |o| &o.grades);
    let picks = picking.then(|| div().placed("picks").flex().flex_none().items_center().gap(px(4.)).h(px(28.)).min_w_0().overflow_x_scroll()
        .when(made && !a.cost.is_empty(), |d| d.child(small("Costs")).child(cost_row("picked-cost", &a.cost, 20.)))
        .when(grades.len() > 1 && !made, |d| d.child(div().flex().flex_none().gap(px(2.)).mr(px(4.)).children(grades.iter().map(|g| {
            let (on, id) = (g.id == a.id, g.id.clone());
            if let Some(name) = &g.icon {
                return to_pick(div().placed(SharedString::from(format!("grade-{}", g.mark))).flex().flex_none().items_center().justify_center().size(px(22.)).border_1().rounded(px(2.)).cursor_pointer().reach(), name, 60)
                    .map(|d| if on { d.border_color(ACCENT).bg(CHIP_ON) } else { d.border_color(CHIP_LINE).opacity(0.6).hover(|s| s.opacity(1.)) })
                    .child(pic(name, 18., '\u{f51e}')).when(!on, |d| d.on_click(u.click(move || Do::PickUp(id.clone())))).into_any_element();
            }
            div().placed(SharedString::from(format!("grade-{}", g.mark))).flex().flex_none().items_center().justify_center().min_w(px(24.)).h(px(24.)).px(px(4.)).label(SM).border_1().rounded(px(2.)).cursor_pointer().reach()
                .map(|d| if on { d.border_color(ACCENT).text_color(FG).bg(CHIP_ON) } else { d.border_color(CHIP_LINE).text_color(DIM) }).when(g.empty, |d| d.opacity(0.35).line_through())
                .child(g.mark.clone()).tooltip(tip(if g.empty { format!("{}: nothing on this item level fits it", g.title) } else { g.title.clone() }))
                .when(!on, |d| d.on_click(u.click(move || Do::PickUp(id.clone())))).into_any_element()
        }))))
        .children(a.min_level.filter(|l| *l > 0).map(|l| tag(ACCENT).child(format!("lvl {l}+"))))
        .children(b.omens.iter().map(|(o, on)| { let (name, on) = (o.name, *on);
            to_pick(div().placed(SharedString::from(format!("omen-{name}"))).flex().flex_none().items_center().justify_center().size(px(28.)).border_1().rounded(px(2.)).cursor_pointer().reach(), name, 60)
                .map(|d| if on { d.border_color(FRAME_LIT).bg(CHIP_ON).shadow(vec![shadow(0., 0., 8., 0., ca(0xe3b75f, 0.45), false)]) } else { d.border_color(CHIP_LINE).opacity(0.6).hover(|s| s.opacity(1.)) })
                .child(pic(name, 24., '\u{f06e}')).on_click(u.click(move || Do::Omen(name)))
        })));
    // What the item itself shows isn't said again.
    let shown = b.omens.iter().any(|x| x.1 && crate::fates::shown(x.0, o));
    let active: Vec<&str> = b.omens.iter().filter(|x| x.1 && !crate::fates::shown(x.0, o)).map(|o| o.0.text).collect();
    let forced = forced(u, o);
    let why = o.why.as_deref().unwrap_or_default();
    let low = why.to_lowercase();
    // The press can't go on because no slot is free: the dots say it.
    let full = !o.ok() && (low.contains("no free") || low.contains("full")) && Gen::BOTH.iter().any(|g| b.slots[*g].full());
    let warn = grade_warn(o, b.item.level);
    let vial = a.vial.map(|v| format!("Click a modifier to make it one of {} Bloodforged suffixes", b.blood.iter().filter(|x| x.vials.iter().any(|w| w == v)).count()));
    let all: Vec<String> = [if o.ok() { warn.clone().or(vial.clone()).unwrap_or_default() } else { why.to_owned() }].into_iter().chain(forced.iter().map(|f| format!("{}: {}", f.0, f.1))).chain(active.iter().map(|t| (*t).to_owned())).filter(|t| !t.is_empty()).collect();
    let main = if full {
        Some(div().flex().items_center().gap(px(8.)).children(Gen::BOTH.map(|g| div().flex().items_center().gap(px(4.)).child(div().num(XS).text_color(DIM).child(if g == Gen::Prefix { "P" } else { "S" })).child(pips(b.slots[g])))).child(div().text_color(DOWN).child("full")))
    } else if !o.ok() { Some(div().text_color(DOWN).child(why.to_owned())) }
    else if let Some(w) = warn { Some(div().text_color(DOWN).child(w)) }
    else if let Some(v) = vial { Some(div().text_color(DIM).child(v)) }
    else if a.op == Op::Forgemark { None }
    else if !shown && active.is_empty() && forced.is_empty() { Some(div().text_color(DIM).child(a.text.to_string())) } else { None };
    // The arrows and the locks on the item say these.
    let locks = b.fates.iter().any(|f| f.fate == crate::fates::Fate::Stays);
    let says: Vec<&str> = o.says.iter().map(String::as_str).filter(|t| !(a.op == Op::Catalyst && !b.fates.is_empty()) && !(locks && (t.starts_with("keeps prefixes") || *t == "keeps suffixes"))).collect();
    let two = forced.len() > 1;
    let text = div().placed("picked-text").flex().flex_col().h(words_room).min_h_0().overflow_hidden().line_height(relative(1.35)).when(!all.is_empty(), |d| d.tooltip(tip(all.join("\n"))))
        .child(div().flex().items_start().gap(px(4.)).when(o.ok() && !says.is_empty(), |d| d.child(tag(GOLD).child(says.join(", ")))).children(main.map(|m| m.flex_1().min_w_0())))
        .children(forced.into_iter().enumerate().map(|(i, (side, text))| div().flex().items_start().gap(px(4.)).child(div().flex_none().text_color(DIM).child(format!("{}{side}:", if i > 0 { "or " } else if two { "Adds one: " } else { "Guaranteed " }))).child(div().flex_1().min_w_0().child(line(&text)))))
        .children(active.into_iter().map(|t| div().text_color(ACCENT).child(t)));
    frame.child(top).children(picks).child(text).into_any_element()
}

/// The Well of Souls: an unrevealed desecrated mod is on the item.
pub fn well(u: &U) -> Option<AnyElement> {
    let (b, w) = (&u.b, u.b.well.as_ref()?);
    let act = match &w.shown {
        None => primary("well-draw").child("Reveal: show three").off(!w.any).when(w.any, |d| d.on_click(u.click(|| Do::DrawWell))),
        Some(s) if s.draws == 1 => named(button("well-again").reach(), "Omen of Abyssal Echoes").child("Reroll the three (Abyssal Echoes)").on_click(u.click(|| Do::DrawWell)),
        Some(s) => button("well-more").reach().child("Reroll again").child(div().text_color(DIM).child(format!("({})", s.draws - 1))).tooltip(tip("Just for fun: the game allows one reroll")).on_click(u.click(|| Do::DrawWell)),
    };
    let ink = MOD_DESECRATED;
    Some(div().placed("well").flex().flex_none().flex_col().gap(px(8.)).p(px(8.)).border_1().border_color(ink).rounded(px(3.)).bg(vertical(dim(ink, 0.1), ca(0, 0.25)))
        .child(div().flex().flex_wrap().items_center().gap(px(8.)).child(div().label(MD).text_color(ink).child("Well of Souls")).when(w.shown.is_some(), |d| d.child(small("Keep one"))).when(w.left > 1, |d| d.child(small(format!("{} to reveal", w.left)))).child(help("well-help", w.text.clone())).child(grow()).child(act))
        .children(w.shown.as_ref().map(|s| div().flex().flex_col().border_1().border_color(LINE).rounded(px(2.)).overflow_hidden().bg(ca(0, 0.35)).children(s.three.iter().enumerate().map(|(n, m)| {
            let whose = b.whose(m);
            div().placed(("well-opt", n)).group("opt").flex().items_center().gap(px(8.)).p(px(8.)).when(n > 0, |d| d.border_t_1().border_color(ca(0xffffff, 0.08))).body(MD).cursor_pointer().reach().hover(move |s| s.bg(dim(ink, 0.12))).on_click(u.edit(move || Edit::Keep(n)))
                .child(div().flex().flex_none().w(wide(84.)).child(tag(if whose == "Normal" { DIM } else { lord_ink(Some(whose)) }).child(whose)))
                .child(lines(&m.text).flex_1().text_center())
                .child(div().flex_none().px(px(8.)).py(px(1.)).border_1().border_color(ink).num(XS).semibold().text_color(ink).group_hover("opt", move |s| s.bg(ink).text_color(c(0x141a0c))).child("Keep"))
                .with_animation(SharedString::from(format!("rise-{}-{n}", s.draws)), Animation::new(Duration::from_millis(400)), |d, t| d.opacity(t))
        })))).into_any_element())
}

const BENCH: &str = "Every mark becomes a fractured modifier at once.\n- **Forgemark**: a new one on its side, by weight (Greater: level 35+, Perfect: 50+).\n- **Upgrading**: its modifier one tier better.\n- **Bloodmark**: one of its vial's Bloodforged suffixes, each as likely.\n\nAfter that the item takes no more marks.";
/// The Reforging Bench: the item's Forgemarks, all revealed at once.
pub fn bench(u: &U) -> Option<AnyElement> {
    let m = &u.b.marks;
    if m.is_empty() { return None }
    Some(div().placed("bench").flex().flex_none().items_center().gap(px(8.)).p(px(8.)).border_1().border_color(MARK).rounded(px(3.)).bg(vertical(dim(MARK, 0.1), ca(0, 0.25)))
        .child(div().flex_none().label(MD).text_color(MARK).child("Reforging Bench")).child(small(format!("{} mark{}: {}", m.len(), s(m.len()), m.join(", "))).flex_1().min_w_0()).child(info("bench-help", BENCH))
        .child(primary("reforge").child("Reforge").on_click(u.click(|| Do::Reforge))).into_any_element())
}

/// Every press so far; its head is the last one. A click goes back to it.
pub fn log(u: &U) -> AnyElement {
    let b = &u.b;
    let (fold, now) = (Fold::Part(Part::Steps), &b.steps[b.at]);
    let open = u.s.folds.open(&fold);
    let sign = |s: &crate::sim::Step, i: usize| match &s.used { Some(n) => pic(n, 18., '\u{f111}'), None => icon(if i == 0 { '\u{f024}' } else { '\u{f304}' }, XS).into_any_element() };
    let used: Vec<&crate::sim::Step> = b.steps[1..=b.at].iter().filter(|s| s.used.is_some() || !s.uses.is_empty()).collect();
    let known: Vec<f64> = used.iter().filter_map(|s| u.spent(s)).collect();
    let n = b.steps.len() - 1;
    let head = div().placed("log-head").flex().flex_none().items_center().gap(px(8.)).min_h(tall(28.)).px(px(8.)).label(MD).text_color(GOLD).cursor(woke_ui::cursors::ROW).reach().hover(|s| s.bg(ROW_LIT)).on_click(u.click(move || Do::Fold(fold.clone())))
        .child(caret(open))
        .map(|d| if b.at == 0 { d.child("Craft log").child(grow()) } else { d.child(sign(now, b.at)).child(div().flex_1().min_w_0().truncate().text_color(FG).child(line(&now.note))).when(!now.odds.is_empty(), |d| d.child(help("last-odds", now.odds.clone()))) })
        .child(div().flex().flex_none().items_center().gap(px(4.)).label(SM).text_color(DIM).child(format!("{n} step{}", s(n))).when(!used.is_empty(), |d| d.child("·").child(u.money("spent", (!known.is_empty()).then(|| known.iter().sum()), ""))));
    boxed().placed("log").flex_none().child(head).when(open, |d| d.children(b.steps.iter().enumerate().map(|(i, s)| {
        div().placed(("log", i)).flex().flex_none().items_center().gap(px(8.)).px(px(8.)).py(px(2.)).border_t_1().border_color(ROW_LINE).body(SM).cursor_pointer().reach().hover(|s| s.bg(ROW_LIT)).when(i == b.at, |d| d.bg(ca(0xe2bb5e, 0.1))).when(i > b.at, |d| d.opacity(0.5)).on_click(u.click(move || Do::Go(i)))
            .child(sign(s, i)).child(div().flex_1().min_w_0().child(line(if i == 0 { "Your item" } else { &s.note })))
            .children(s.used.as_ref().map(|n| u.money(("log-cost", i), u.spent(s), if s.uses.is_empty() && s.cost.is_empty() { n } else { "" }).when(!s.cost.is_empty(), |d| d.tooltip(tip(cost_words(s.cost.iter().map(|c| (c.0, &*c.1))))))))
    }))).into_any_element()
}
