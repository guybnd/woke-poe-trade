//! What the sockets can hold: a rune under the mouse shows on the item (CraftSockets.vue).
use super::U;
use super::bits::*;
use crate::feature::{Do, Edit, Fold};
use crate::focus::Part;
use crate::item::Rarity;
use crate::runes::{Rune, RuneGroup};
use crate::sim::free_sockets;
use gpui::{AnyElement, App, ScrollHandle, SharedString, Window, div, prelude::*, px};
use woke_ui::look::wide;
use woke_ui::parts::bits::{icon_button, measured};
use woke_ui::parts::look::*;
use woke_ui::parts::reach::ByKey as _;
use woke_ui::places::Placed as _;
use woke_ui::widgets::{button, tip};

const GROUPS: [(RuneGroup, &str, &str); 6] = [
    (RuneGroup::Special, "Changes what the item can have", ""), (RuneGroup::Legacy, "Legacy Runes", "several lines each"), (RuneGroup::Rune, "Runes", "the best tier of each"),
    (RuneGroup::Named, "Named Runes", ""), (RuneGroup::Core, "Soul Cores", ""), (RuneGroup::Other, "Idols and Others", ""),
];
/// What stands for sockets: a rune.
pub const PICTURE: &str = "Perfect Iron Rune";
/// A row for two runes needs this much.
const COLUMN: f32 = 416.;

fn note(r: &Rune) -> Option<String> {
    let e = &r.effect;
    if let Some(x) = e.extra.as_ref().filter(|x| x.suffix > 0) { return Some(format!("Room for {} more suffix: full suffixes open up", x.suffix)) }
    if let Some(x) = e.extra.as_ref().filter(|x| x.prefix > 0) { return Some(format!("Room for {} more prefix", x.prefix)) }
    if !e.transform.is_empty() {
        let mut from: Vec<&str> = e.transform.keys().map(|k| &**k).collect();
        from.sort();
        return Some(format!("Turns the {} modifiers it has now to {}; later ones stay", match &from[..] { [all @ .., last] if !all.is_empty() => format!("{} and {last}", all.join(", ")), _ => from.concat() }, e.transform[from[0]]));
    }
    e.unlocks.as_ref().map(|n| format!("Unlocks {n} modifiers"))
}
/// Whether the item can hold any.
pub fn has(u: &U) -> bool { u.b.sockets }
/// What a search finds a rune by: its name, its lines and what it opens.
pub fn found(u: &U, r: &Rune) -> bool { u.matches(&format!("{} {} {}", r.name, r.lines.join(" "), note(r).unwrap_or_default())) }
pub fn finds(u: &U) -> usize { if !has(u) || u.own.words.is_empty() { 0 } else { u.b.runes.iter().filter(|r| found(u, r)).count() } }
fn count(u: &U) -> [AnyElement; 3] {
    let i = &*u.b.item;
    let free = free_sockets(i);
    [icon_button("socket-less", '\u{f068}', "Take a free socket off").off(free == 0).when(free > 0, |d| d.on_click(u.click(|| Do::Sockets(-1)))).into_any_element(),
        div().placed("socket-count").px(px(8.)).border_1().border_color(LINE).bg(ca(0, 0.3)).num(SM).text_color(FG).child(format!("{}/{}", i.sockets - free, i.sockets)).tooltip(tip(format!("{free} of {} sockets free. Hover a rune to see it on the item and the DPS change.", i.sockets))).into_any_element(),
        icon_button("socket-more", '\u{f067}', "Add a socket. You can add more than the game allows: most gear has 1 or 2, and a Vaal Orb can add one").on_click(u.click(|| Do::Sockets(1))).into_any_element()]
}
/// What is in it, then every rune by its kind. The rune of a socket that was clicked is the one the next takes the place of.
fn body(u: &U, w: &mut Window, cx: &mut App) -> gpui::Div {
    let (b, i) = (&u.b, &*u.b.item);
    let free = free_sockets(i);
    let slot = u.own.slot.filter(|n| *n < i.runes.len());
    let seeks = !u.own.words.is_empty();
    let says = (!i.rune_lines.is_empty()).then_some("Has runes the copy doesn't name. Add one more, or take them all out.");
    let tile = |id: (&'static str, usize)| div().placed(id).flex().items_center().gap(px(6.)).h(px(30.)).px(px(8.)).border_1().rounded(px(2.)).cursor_pointer().reach();
    let plus = |id, words: &'static str| tile(id).border_dashed().border_color(if slot.is_none() { GOLD } else { FRAME_HI }).text_color(if slot.is_none() { GOLD } else { DIM }).hover(|s| s.text_color(GOLD_HI)).child(icon('\u{f067}', XS)).child(words).on_click(u.own_click(|o| o.slot = None));
    let holds = div().flex().flex_none().flex_wrap().items_center().gap_x(px(12.)).gap_y(px(4.)).min_h(px(24.)).body(MD)
        .children(i.runes.iter().enumerate().map(|(n, r)| { let on = slot == Some(n);
            tile(("held", n)).map(|d| if on { d.border_color(c(0xffcf6a)).bg(ca(0xd4a64a, 0.14)).shadow(vec![shadow(0., 0., 7., 0., ca(0xffc85a, 0.28), false)]) } else { d.border_color(dim(RUNE, 0.5)).bg(dim(RUNE, 0.1)).hover(|s| s.border_color(RUNE)) })
                .child(pic(r, 22., '\u{f3a5}')).child(name_of(("held-rune", n), r)).child(icon_button(("unsocket", n), '\u{f00d}', "Take it out").on_click(u.edit(move || Edit::Unsocket(n))))
                .on_click(u.own_click(move |o| o.slot = if on { None } else { Some(n) })) }))
        .children((0..free).map(|n| plus(("tile-free", n as usize), "Empty Socket")))
        .when(free == 0, |d| d.child(plus(("tile-next", 0), if i.sockets > 0 { "Add Another" } else { "Add a Rune" })))
        .children(slot.map(|n| small(format!("Pick the rune that takes the place of {}", i.runes[n])).text_color(ACCENT)))
        .when(!i.rune_lines.is_empty(), |d| d.child(button("runes-out").reach().child("Take Out Its Runes").tooltip(tip("The copy doesn't say which runes it holds, so they come out together")).on_click(u.click(|| Do::EmptySockets))));
    let (width, mark) = measured("rune-grid", 900., w, cx);
    let across = ((width / COLUMN) as usize).max(1);
    let away = |r: &Rune| i.rarity == Rarity::Unique && r.craft_only();
    let rune = |r: &Rune| {
        let (name, hover) = (r.name.clone(), r.name.clone());
        div().placed(SharedString::from(format!("rune-{}", r.name))).flex().flex_1().min_w_0().items_center().gap(px(8.)).px(px(8.)).py(px(4.)).body(MD).hover(|s| s.bg(ROW_LIT)).on_hover(u.over(|o| &mut o.rune, hover))
            .child(div().flex_none().child(pic(&r.name, 20., '\u{f3a5}')))
            .child(name_of("name", &r.name).flex_none().w(wide(144.)))
            .child(div().flex().flex_col().flex_1().min_w_0().children(r.lines.iter().map(|l| line(l))).children(note(r).map(|t| div().body(SM).text_color(ACCENT).child(t))))
            .child(button("put").reach().child(if slot.is_some() { "Change to It" } else { "Socket It" }).map(|d| match slot { Some(n) => d.on_click(u.edit(move || Edit::ChangeRune(n, name.clone()))), None => d.on_click(u.click(move || Do::Rune(name.clone()))) }))
    };
    let part = |fold: Fold, title: &'static str, sub: &'static str, list: Vec<&Rune>| (!list.is_empty()).then(|| {
        let open = seeks || u.s.folds.open(&fold);
        let face = div().flex().items_center().gap(px(7.)).child(pic(&list[0].name, 20., '\u{f3a5}')).child(title);
        group(false).child(group_head(u, fold, SharedString::from(format!("runes-{title}")), RUNE, face, list.len()).child(grow()).child(small(sub).truncate()))
            .when(open, |d| d.children(list.chunks(across).enumerate().map(|(n, row)| div().flex().when(n > 0, |d| d.border_t_1().border_color(ROW_LINE)).children(row.iter().map(|r| rune(r))).children((row.len()..across).map(|_| div().flex_1()))))).into_any_element()
    });
    let groups = GROUPS.iter().filter_map(|(g, title, sub)| part(Fold::Runes(*g), title, sub, b.runes.iter().filter(|r| r.group == *g && !away(r) && found(u, r)).collect()))
        .chain(part(Fold::Part(Part::CraftRunes), "Only Matter When Crafting", "no use on a unique", b.runes.iter().filter(|r| away(r) && found(u, r)).collect())).collect::<Vec<_>>();
    div().relative().flex().flex_col().flex_none().gap(px(8.)).p(px(8.)).child(mark).children(says.map(small)).child(holds).children(groups)
}
/// The sockets in a box of their own: the tab's, or what a search found.
pub fn boxes(u: &U, scroll: &ScrollHandle, w: &mut Window, cx: &mut App) -> AnyElement {
    let seeks = !u.own.words.is_empty();
    let head = head_bar(div().placed("sockets-head"), LG).child(pic(PICTURE, 22., '\u{f3a5}')).child("Sockets").when(seeks, |d| d.child(count_of(finds(u)))).child(grow()).children(count(u));
    let inside = body(u, w, cx);
    boxed().flex_1().min_w_0().min_h_0().child(head).child(div().relative().flex().flex_col().flex_auto().min_h_0().child(div().placed("sockets").flex().flex_col().flex_auto().min_h_0().overflow_y_scroll().track_scroll(scroll).child(inside))).into_any_element()
}
/// A unique's, a part of its one view.
pub fn on_unique(u: &U, w: &mut Window, cx: &mut App) -> Option<AnyElement> {
    if !has(u) { return None }
    let open = u.s.folds.open(&Fold::UniqueSockets);
    let head = head_bar(div().placed("sockets-head"), LG).when(!open, |d| d.border_color(NONE)).cursor(woke_ui::cursors::ROW).reach().hover(|s| s.text_color(GOLD_HI)).on_click(u.click(|| Do::Fold(Fold::UniqueSockets)))
        .child(caret(open)).child(pic(PICTURE, 22., '\u{f3a5}')).child("Sockets").child(grow()).children(count(u));
    let inside = open.then(|| body(u, w, cx));
    Some(boxed().flex_none().child(head).children(inside).into_any_element())
}
