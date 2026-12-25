//! What the sockets can hold: a rune under the mouse shows on the item (CraftSockets.vue).
use super::U;
use super::bits::*;
use crate::edits::MAX_SOCKETS;
use crate::feature::{Do, Edit, Fold};
use crate::focus::Part;
use crate::item::Rarity;
use crate::runes::{Rune, RuneGroup};
use crate::sim::{can_socket, free_sockets};
use gpui::{AnyElement, App, ScrollHandle, SharedString, Window, div, prelude::*, px, relative};
use woke_ui::look::wide;
use woke_ui::parts::bits::{icon_button, measured};
use woke_ui::parts::look::*;
use woke_ui::parts::reach::ByKey as _;
use woke_ui::parts::scrollbar::scrollbar;
use woke_ui::places::Placed as _;
use woke_ui::widgets::{button, tip};

const GROUPS: [(RuneGroup, &str, &str); 6] = [
    (RuneGroup::Special, "Changes what the item can have", "they change the lists, not only add a line"), (RuneGroup::Legacy, "Legacy runes", "several lines each"), (RuneGroup::Rune, "Runes", "the best tier of each"),
    (RuneGroup::Named, "Named runes", ""), (RuneGroup::Core, "Soul cores", ""), (RuneGroup::Other, "Idols and others", ""),
];
/// A row for two runes needs this much.
const COLUMN: f32 = 416.;

fn note(r: &Rune) -> Option<String> {
    let e = &r.effect;
    if let Some(x) = e.extra.as_ref().filter(|x| x.suffix > 0) { return Some(format!("Room for {} more suffix: full suffixes open up", x.suffix)) }
    if let Some(x) = e.extra.as_ref().filter(|x| x.prefix > 0) { return Some(format!("Room for {} more prefix", x.prefix)) }
    if !e.transform.is_empty() {
        let mut from: Vec<&str> = e.transform.keys().map(|k| &**k).collect();
        from.sort();
        return Some(format!("Turns {} modifiers to {}: hover to see the item", from.join(", "), e.transform[from[0]]));
    }
    e.unlocks.as_ref().map(|n| format!("Unlocks {n} modifiers: hover to light them under Prefixes and Suffixes"))
}
/// `scroll`: its own, under the two boxes; a unique's is part of its one view.
pub fn sockets(u: &U, scroll: Option<&ScrollHandle>, w: &mut Window, cx: &mut App) -> Option<AnyElement> {
    let (b, i) = (&u.b, &*u.b.item);
    if !u.poe2 || !(i.sockets > 0 || (!b.runes.is_empty() && can_socket(&i.class))) { return None }
    let fold = if scroll.is_some() { Fold::Part(Part::Sockets) } else { Fold::UniqueSockets };
    let open = u.s.folds.open(&fold);
    let (free, max) = (free_sockets(i), b.steps[0].item.sockets.max(MAX_SOCKETS));
    let (less, more) = (!i.corrupted && free > 0, !i.corrupted && i.sockets < max);
    let head = head_bar(div().placed("sockets-head"), LG).when(!open, |d| d.border_color(NONE)).cursor_pointer().reach().hover(|s| s.text_color(GOLD_HI)).on_click(u.click(move || Do::Fold(fold.clone()))).child(caret(open)).child("Socketed").child(grow())
        .child(icon_button("socket-less", '\u{f068}', "Take a free socket off").off(!less).when(less, |d| d.on_click(u.click(|| Do::Sockets(-1)))))
        .child(div().placed("socket-count").px(px(8.)).border_1().border_color(LINE).bg(ca(0, 0.3)).num(SM).text_color(FG).child(format!("{}/{}", i.sockets - free, i.sockets)).tooltip(tip("Sockets in use, of all")))
        .child(icon_button("socket-more", '\u{f067}', format!("Add a socket (up to {max}; most gear has 1 or 2, a Vaal Orb can add one)")).off(!more).when(more, |d| d.on_click(u.click(|| Do::Sockets(1)))));
    let body = open.then(|| {
        let says = if i.corrupted { "Corrupted: no rune can be added now. Uncorrupt it above to try some.".into() }
            else if !i.rune_lines.is_empty() { "Its sockets already hold runes (the copy shows their lines, not which runes). Hover one to compare. Add a socket for another, or take these out.".into() }
            else { format!("{free} of {} sockets free. Hover a rune to see it on the item and the DPS change.", i.sockets) };
        let can_out = !i.corrupted;
        let holds = div().flex().flex_none().flex_wrap().items_center().gap_x(px(12.)).gap_y(px(4.)).min_h(px(24.)).body(MD).when(i.runes.is_empty() && i.rune_lines.is_empty(), |d| d.text_color(DIM).child("No rune in it"))
            .children(i.runes.iter().enumerate().map(|(n, r)| div().flex().items_center().gap(px(4.)).child(pic(r, 18., '\u{f3a5}')).child(name_of(("held-rune", n), r)).child(icon_button(("unsocket", n), '\u{f00d}', "Take it out").off(!can_out).when(can_out, |d| d.on_click(u.edit(move || Edit::Unsocket(n)))))))
            .when(!i.rune_lines.is_empty(), |d| d.child(button("runes-out").reach().child("Take out its runes").off(!can_out).tooltip(tip("The copy doesn't say which runes it holds, so they come out together")).when(can_out, |d| d.on_click(u.click(|| Do::EmptySockets)))));
        let (width, mark) = measured("rune-grid", 900., w, cx);
        let across = ((width / COLUMN) as usize).max(1);
        // On a unique, runes that only change crafting fold away at the end.
        let away = |r: &Rune| i.rarity == Rarity::Unique && r.craft_only();
        let puts = !i.corrupted && (free > 0 || i.sockets < max);
        let rune = |r: &Rune| {
            let (name, hover) = (r.name.clone(), r.name.clone());
            div().placed(SharedString::from(format!("rune-{}", r.name))).flex().flex_1().min_w_0().items_center().gap(px(8.)).px(px(8.)).py(px(4.)).body(MD).hover(|s| s.bg(ROW_LIT)).on_hover(u.over(|o| &mut o.rune, hover))
                .child(div().flex_none().child(pic(&r.name, 20., '\u{f3a5}'))).child(name_of("name", &r.name).flex_none().w(wide(144.)))
                .child(div().flex().flex_col().flex_1().min_w_0().children(r.lines.iter().map(|l| line(l))).children(note(r).map(|t| div().body(SM).text_color(ACCENT).child(t))))
                .child(button("put").reach().h(woke_ui::look::tall(22.)).child("Socket it").off(!puts).when(puts, |d| d.on_click(u.click(move || Do::Rune(name.clone())))))
        };
        let part = |fold: Fold, title: &'static str, sub: &'static str, list: Vec<&Rune>| (!list.is_empty()).then(|| {
            let open = u.s.folds.open(&fold);
            group(false).child(group_head(u, fold, SharedString::from(format!("runes-{title}")), RUNE, title, list.len()).child(grow()).child(small(sub).truncate()))
                .when(open, |d| d.children(list.chunks(across).enumerate().map(|(n, row)| div().flex().when(n > 0, |d| d.border_t_1().border_color(ROW_LINE)).children(row.iter().map(|r| rune(r))).children((row.len()..across).map(|_| div().flex_1()))))).into_any_element()
        });
        let groups = GROUPS.iter().filter_map(|(g, title, sub)| part(Fold::Runes(*g), title, sub, b.runes.iter().filter(|r| r.group == *g && !away(r)).collect()))
            .chain(part(Fold::Part(Part::CraftRunes), "Only matter when crafting", "no use on a unique", b.runes.iter().filter(|r| away(r)).collect())).collect::<Vec<_>>();
        div().relative().flex().flex_col().flex_none().gap(px(8.)).p(px(8.)).child(mark).child(small(says)).child(holds).children(groups)
    });
    Some(match (scroll, body) {
        (Some(scroll), Some(body)) => boxed().flex_none().max_h(relative(0.4)).child(head).child(div().relative().flex().flex_col().flex_auto().min_h_0().child(div().placed("sockets").flex().flex_col().flex_auto().min_h_0().overflow_y_scroll().track_scroll(scroll).child(body)).child(scrollbar("sockets-bar", scroll, w, cx))),
        (_, body) => boxed().flex_none().child(head).children(body),
    }.into_any_element())
}
