//! What goes on the item from under it: essences and alloys, Liquid Emotions, and an amulet's anoint.
use super::U;
use super::bits::*;
use crate::anoint::{Recipe, find_anoints};
use crate::feature::{Do, Fold};
use crate::focus::Part;
use crate::pool::{Essence, Gen};
use crate::rows::essence_grid;
use gpui::{AnyElement, App, Div, Entity, SharedString, Stateful, Window, div, prelude::*, px, relative};
use std::rc::Rc;
use woke_ui::look::wide;
use woke_ui::parts::look::*;
use woke_ui::parts::reach::ByKey as _;
use woke_ui::places::Placed as _;
use woke_ui::text_input::{Field, FieldEvent};
use woke_ui::widgets::{tip, whole};

const PICKED: gpui::Rgba = c(0x6fb060);
fn lit_box(d: Div, lit: bool) -> Div { d.flex_none().when(lit, |d| d.border_color(ESSENCE).shadow(vec![shadow(0., 0., 0., 1., dim(ESSENCE, 0.25), true)])) }
fn note(text: impl Into<SharedString>) -> Div { div().body(XS).text_color(DIM).child(text.into()) }
/// A row that's picked: green, with an edge.
fn picked(d: Stateful<Div>, on: bool) -> Stateful<Div> { d.border_l_3().map(|d| if on { d.bg(ca(0x508c46, 0.25)).border_color(PICKED) } else { d.border_color(NONE).hover(|s| s.bg(ROW_LIT)) }) }

/// A row for each kind, its ranks left to right. Those the item can't take now are pale.
pub fn essences(u: &U) -> Option<AnyElement> {
    let b = &u.b;
    if b.essences.is_empty() { return None }
    let held = b.pick.as_ref().and_then(|p| p.essence.as_ref());
    // A search shows what it finds.
    let open = u.s.folds.part(&Part::Essences) || !u.own.words.is_empty();
    let all: Vec<Essence> = b.essences.iter().map(|e| e.0.clone()).collect();
    let found: Vec<&Essence> = all.iter().filter(|e| u.matches(&format!("{} {}", e.essence, e.text))).collect();
    let grid = essence_grid(&found, &all);
    let mut kinds: Vec<&str> = grid.rows.iter().map(|r| r.kind).collect();
    kinds.dedup();
    let kinds: std::collections::HashSet<&str> = kinds.into_iter().collect();
    let none = grid.rows.is_empty() && grid.single.is_empty() && grid.alloys.is_empty();
    let head = fold_head(u, Fold::Part(Part::Essences), "essences-head", &b.essence_icon, '\u{f0c3}', "Essences", Some(kinds.len() + grid.single.len() + grid.alloys.len())).when(open, |d| d.child(head_note("click one to hold it", XS)));
    let cell = |e: &Essence| {
        let on = held.is_some_and(|h| h.emotion.is_none() && h.essence == e.essence);
        let takes = b.essences.iter().any(|x| x.1 && x.0.essence == e.essence && x.0.side == e.side);
        let (name, side) = (e.essence.clone(), e.side);
        to_pick(div().placed(SharedString::from(format!("ess-{}-{}", e.side.word(), e.essence))).flex().items_center().justify_center().h(px(32.)).border_1().rounded(px(2.)).bg(CHIP_GROUND).cursor_pointer().reach(), &e.essence, 300)
            .map(|d| if on { d.border_color(GOLD_HI).shadow(vec![shadow(0., 0., 6., 0., ca(0xffd278, 0.45), false)]) } else { d.border_color(CHIP_LINE).hover(|s| s.border_color(ACCENT)) }).when(!takes, |d| d.opacity(0.38))
            .child(pic(&e.essence, 26., '\u{f0c3}')).on_click(u.click(move || Do::Essence(name.clone(), side)))
    };
    let row = || div().flex().flex_none().items_center().gap(px(3.));
    let name = |t: &str| div().flex_1().min_w(px(72.)).truncate().body(SM).text_color(FG).child(t.to_owned());
    let place = || div().flex_1().flex_basis(px(36.)).min_w(px(26.)).max_w(px(36.));
    let short = |t: &str| { let t = t.strip_prefix("Essence of ").unwrap_or(t); t.strip_prefix("the ").unwrap_or(t).to_owned() };
    let many = |title: &str, list: &[&Essence]| row().items_start().child(name(title).max_w(px(110.)).pt(px(8.))).child(div().flex().flex_wrap().flex_1().gap(px(3.)).children(list.iter().map(|e| cell(e).w(px(36.)))));
    let body = open.then(|| div().flex().flex_col().gap(px(2.)).px(px(8.)).pt(px(4.)).pb(px(8.))
        .when(none, |d| d.child(note("No essence or alloy matches the search.")))
        .when(!grid.rows.is_empty(), |d| d.child(row().child(name("")).children(grid.heads.iter().enumerate().map(|(i, (numeral, says))| place().child(div().placed(("rank", i)).text_center().label(XS).text_color(GOLD).child(*numeral).tooltip(tip(*says)))))))
        .children(grid.rows.iter().enumerate().map(|(i, r)| div().flex().flex_col().gap(px(2.))
            .when(i == 0 || grid.rows[i - 1].side != r.side, |d| d.child(div().pt(px(3.)).body(XS).text_color(FAINT).border_b_1().border_color(ca(0xffffff, 0.06)).child(plural(r.side))))
            .child(row().child(name(&short(r.kind))).children(r.cells.iter().map(|e| place().child(match e { Some(e) => cell(e).into_any_element(), None => div().h(px(32.)).border_1().border_dashed().border_color(ca(0xffffff, 0.06)).rounded(px(2.)).into_any_element() }))))))
        .when(!grid.single.is_empty(), |d| d.child(many(grid.single_name, &grid.single)))
        .when(!grid.alloys.is_empty(), |d| d.child(many("Alloys", &grid.alloys))));
    Some(lit_box(boxed(), held.is_some_and(|h| h.emotion.is_none())).child(head).children(body).into_any_element())
}
pub fn plural(g: Gen) -> &'static str { if g == Gen::Prefix { "Prefixes" } else { "Suffixes" } }

/// Liquid Emotions: one row for each, with the mod it adds to this jewel, by its side.
pub fn emotions(u: &U) -> Option<AnyElement> {
    let b = &u.b;
    if b.emotions.is_empty() { return None }
    let fold = Fold::Part(Part::Emotions);
    let open = u.s.folds.open(&fold);
    let held = b.pick.as_ref().and_then(|p| p.essence.as_ref()).filter(|e| e.emotion.is_some());
    // "Ancient Concentrated Liquid Fear" reads "Fear"; its grade is the tag.
    let short = |n: &str| { let n = n.strip_prefix("Ancient ").unwrap_or(n); n.split_once("Liquid ").map_or(n, |x| x.1).to_owned() };
    let grade = |g: usize| crate::emotions::GRADES.get(g).copied().unwrap_or_default();
    let rows = || b.emotions.iter().flat_map(|g| &g.1);
    let letters = rows().map(|r| (short(&r.0.name).chars().count() as f32).max(grade(r.0.grade).len() as f32 * 0.85)).fold(4., f32::max) + 1.;
    let mut names: Vec<&str> = rows().map(|r| &*r.0.name).collect();
    names.sort();
    names.dedup();
    let head = fold_head(u, fold, "emotions-head", "Liquid Paranoia", '\u{f043}', "Delirium", Some(names.len())).when(open, |d| d.child(head_note("removes 1 mod at random, adds its own", XS)));
    let body = open.then(|| div().flex().flex_col().pb(px(4.)).children(b.emotions.iter().map(|(side, rows)| {
        let ink = match side { Some(Gen::Prefix) => PREFIX, Some(Gen::Suffix) => SUFFIX, None => DIM };
        let side = *side;
        div().flex().flex_col()
            .child(div().flex().items_center().gap(px(6.)).px(px(8.)).pt(px(4.)).pb(px(2.)).label(SM).text_color(ink).children(side.map(|g| tag(ink).px(px(4.)).child(if g == Gen::Prefix { "P" } else { "S" }))).child(side.map_or("Nothing on this jewel", plural)))
            .children(rows.iter().map(|(r, takes)| {
                let (on, adds, name) = (held.is_some_and(|h| h.essence == r.name && side.is_none_or(|g| h.side == g)), !r.adds.is_empty(), r.name.clone());
                let last = r.adds.len().saturating_sub(1);
                picked(div().placed(SharedString::from(format!("emo-{}-{}", side.map_or("none", Gen::word), r.name))), on).flex().items_center().gap(px(8.)).pl(px(5.)).pr(px(8.)).py(px(2.)).border_b_1().body(SM).when(!takes, |d| d.opacity(0.45))
                    .when(adds, |d| d.cursor_pointer().reach().on_click(u.click(move || Do::Emotion(name.clone(), side))))
                    .child(div().flex_none().child(pic(&r.name, 20., '\u{f043}')))
                    .child(div().flex().flex_none().flex_col().w(wide(letters * 6.4)).line_height(relative(1.2)).child(to_pick(div().placed("name").truncate().text_color(GOLD_HI), &r.name, 300).child(short(&r.name))).child(div().body(XS).text_color(FAINT).child(grade(r.grade))))
                    .child(div().flex().flex_col().flex_1().min_w_0().when(!adds, |d| d.text_color(DIM).child("nothing")).children(r.adds.iter().enumerate().map(|(k, a)| div().flex().flex_wrap().gap(px(4.)).child(mod_line(k, &a.text, true)).when(k < last, |d| d.child(div().body(XS).text_color(FAINT).child("or"))))))
            }))
    })));
    Some(lit_box(boxed(), held.is_some()).child(head).children(body).into_any_element())
}

/// Anoint or Instil: a notable by its name or what it does, with its three oils and what they cost.
pub fn anoint(u: &U, field: &Entity<Field>, w: &mut Window, cx: &mut App) -> Option<AnyElement> {
    let (b, a) = (&u.b, u.b.anoint.as_ref()?);
    let typed = field.read(cx).text().trim().to_owned();
    let recipes = a.recipes.as_ref().map_or(&[][..], |r| &r[..]);
    let on = b.item.anoints.first();
    let now = on.and_then(|n| recipes.iter().find(|r| *r.name == **n));
    let icon = now.and_then(|r| r.oils.get(2)).map_or(if u.poe2 { "Liquid Paranoia" } else { "Golden Oil" }, |o| o);
    let open = u.s.folds.open(&Fold::Anoint);
    let shown: Vec<&Recipe> = if typed.is_empty() { now.into_iter().collect() } else { find_anoints(recipes, &typed, 8) };
    let head = fold_head(u, Fold::Anoint, "anoint-head", icon, '\u{f043}', if u.poe2 { "Instil" } else { "Anoint" }, None).when(open, |d| d.child(head_note(if u.poe2 { "3 emotions → 1 notable" } else { "3 oils → 1 notable" }, XS)));
    let body = match (open, a.refusal, &a.recipes) {
        (false, ..) => None,
        (_, Some(why), _) => Some(note(why).px(px(8.)).py(px(3.))),
        (_, _, None) => Some(note("Couldn't read the notables.").px(px(8.)).py(px(3.))),
        _ => {
            let none = !typed.is_empty() && shown.is_empty();
            Some(div().flex().flex_col().pb(px(4.)).child(field_box(field, field.read(cx).is_focused(w)).mx(px(8.)).my(px(4.))).when(none, |d| d.child(note("No notable matches.").px(px(8.))))
                .children(shown.into_iter().enumerate().map(|(n, r)| {
                    let (lit, field, tell, put) = (on.is_some_and(|x| **x == *r.name), field.clone(), u.tell.clone(), Rc::new(r.clone()));
                    let stats = r.stats.join(" · ");
                    picked(div().placed(SharedString::from(format!("anoint-{}", r.name))), lit).flex().items_center().gap(px(8.)).pl(px(5.)).pr(px(8.)).py(px(2.)).border_b_1().body(SM).cursor_pointer().reach()
                        .on_click(move |_, _, cx| { cx.stop_propagation(); if !lit { tell(Do::Anoint((*put).clone())) } field.update(cx, |f, cx| { f.set("", cx); cx.emit(FieldEvent::Changed) }) })
                        .child(div().flex().flex_col().flex_1().min_w_0().child(div().truncate().text_color(GOLD_HI).child(r.name.to_string())).child(whole(("stats", n), stats).body(XS).text_color(DIM)))
                        .child(div().flex().flex_none().gap(px(2.)).children(r.oils.iter().enumerate().map(|(k, o)| to_pick(div().placed(("oil", k)), o, 300).child(pic(o, 20., '\u{f043}')))))
                        .child(div().flex().flex_none().justify_end().min_w(px(51.)).child(u.money(("anoint-cost", n), u.sum(&r.oils), "")))
                })))
        }
    };
    Some(boxed().flex_none().child(head).children(body).into_any_element())
}
