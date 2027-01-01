//! Essences and alloys: the list beside their icon in the rail, and what a search finds of them under the item.
use super::{CraftWindow, U};
use super::bits::*;
use crate::Str;
use crate::feature::Do;
use crate::pool::{Essence, Gen};
use crate::rows::{essence_grid, essence_type, range_text};
use gpui::{AnyElement, Context, Div, Pixels, SharedString, Stateful, div, prelude::*, px};
use woke_ui::beside::Beside as _;
use woke_ui::parts::look::*;
use woke_ui::parts::reach::{ByKey as _, walk};
use woke_ui::places::Placed as _;
use woke_ui::widgets::tip;

/// Its icon in the rail, as the others have an id.
pub const ICON: &str = "essences";
/// A rank's place, and the gap to the next.
const CELL: f32 = 30.;
const GAP: f32 = 3.;

/// One essence in all its ranks, or one that has none.
struct Kind<'a> { title: &'static str, name: String, side: Gen, cells: Vec<Option<&'a Essence>>, /** The item takes one of them now. */ takes: bool }
impl<'a> Kind<'a> {
    fn all(&self) -> impl DoubleEndedIterator<Item = &'a Essence> + Clone + '_ { self.cells.iter().filter_map(|c| *c) }
    /// The one a click on the row picks: the best the item takes.
    fn best(&self, u: &U) -> Option<&'a Essence> { self.all().rev().find(|e| takes(u, e)).or_else(|| self.all().next_back()) }
    /// What it adds, from its lowest rank to its best; a rank with another mod has its own line.
    fn adds(&self) -> Vec<String> {
        let mut words: Vec<&Str> = vec![];
        for e in self.all() { if !words.contains(&&e.words) { words.push(&e.words) } }
        words.into_iter().map(|w| { let mods: Vec<_> = self.all().filter(|e| e.words == *w).map(|e| e.as_mod(self.side)).collect(); one_line(&range_text(mods.iter())) }).collect()
    }
}
fn takes(u: &U, e: &Essence) -> bool { u.b.essences.iter().any(|x| x.1 && x.0.essence == e.essence && x.0.side == e.side) }
fn held(u: &U, e: &Essence) -> bool { u.b.pick.as_ref().and_then(|p| p.essence.as_ref()).is_some_and(|h| h.emotion.is_none() && h.essence == e.essence && h.side == e.side) }
fn plural(g: Gen) -> &'static str { super::sources::plural(g) }

/// Those to show, the ones the item takes now first.
fn kinds<'a>(u: &U, list: &[&'a Essence], all: &'a [Essence]) -> (Vec<(&'static str, &'static str)>, Vec<Kind<'a>>) {
    let grid = essence_grid(list, all);
    let short = |t: &str| { let t = t.strip_prefix("Essence of ").unwrap_or(t); t.strip_prefix("the ").unwrap_or(t).to_owned() };
    let one = |title: &'static str, e: &'a Essence| Kind { title, name: short(essence_type(&e.essence)), side: e.side, cells: vec![Some(e)], takes: takes(u, e) };
    let mut out: Vec<Kind> = grid.rows.iter().map(|r| Kind { title: plural(r.side), name: short(r.kind), side: r.side, cells: r.cells.clone(), takes: r.cells.iter().flatten().any(|e| takes(u, e)) }).collect();
    out.extend(grid.single.iter().map(|e| one(grid.single_name, e)));
    out.extend(grid.alloys.iter().map(|e| one("Alloys", e)));
    out.sort_by_key(|k| !k.takes);
    (grid.heads, out)
}

/// The list beside the icon: a row for each, its ranks left to right and what it adds.
pub fn menu(u: &U, tallest: Pixels, cx: &Context<CraftWindow>) -> AnyElement {
    let all: Vec<Essence> = u.b.essences.iter().map(|e| e.0.clone()).collect();
    let (heads, kinds) = kinds(u, &all.iter().collect::<Vec<_>>(), &all);
    let ranks = px(heads.len().max(1) as f32 * (CELL + GAP) - GAP);
    let name = |t: String| div().flex_none().w(px(112.)).truncate().child(t);
    let under = |k: &Kind| if k.takes { k.title } else { "Not on this item as it is now" };
    let rows = kinds.iter().enumerate().map(|(i, k)| {
        let pick = k.best(u).map(|e| (e.essence.clone(), e.side));
        let row = div().placed(SharedString::from(format!("kind-{}-{}", k.side.word(), k.name))).flex().flex_none().items_center().gap(px(8.)).px(px(6.)).py(px(1.)).rounded(px(2.)).cursor_pointer().hover(|s| s.bg(CHIP_ON))
            .children([name(k.name.clone()).body(MD).text_color(FG).when(!k.takes, |d| d.opacity(0.45))])
            .child(div().flex().flex_none().w(ranks).gap(px(GAP)).children(k.cells.iter().map(|c| match c { Some(e) => cell(u, e).into_any_element(), None => div().flex_none().size(px(CELL)).into_any_element() })))
            .child(div().flex().flex_col().flex_1().min_w_0().body(SM).when(!k.takes, |d| d.opacity(0.45)).children(k.adds().into_iter().map(|t| div().child(line(&t)))))
            .when_some(pick, |d, (name, side)| d.on_click(picks(u, name, side)));
        div().flex().flex_none().flex_col().when(i == 0 || under(&kinds[i - 1]) != under(k), |d| d.child(div().px(px(6.)).pt(px(if i == 0 { 0. } else { 6. })).pb(px(2.)).label(SM).text_color(GOLD_FADE).child(under(k)))).child(row)
    });
    let head = div().flex().flex_none().items_center().gap(px(8.)).px(px(6.)).pb(px(2.)).label(SM).text_color(GOLD).child(name("Essences".into()))
        .child(div().flex().flex_none().w(ranks).gap(px(GAP)).children(heads.iter().enumerate().map(|(i, (numeral, says))| div().placed(("rank", i)).flex_none().w(px(CELL)).text_center().child(*numeral).tooltip(tip(*says)))))
        .child(div().flex_1().child("Adds"));
    // By keyboard it's open until something is picked, Escape, or a press beside it; Tab stays in it.
    let walks = u.list.clone();
    boxed().placed("rail-menu").track_focus(&u.list)
        .on_key_down(move |e, w, cx| if e.keystroke.key == "tab" { cx.stop_propagation(); walk(&walks, e.keystroke.modifiers.shift, w, cx) })
        .shuts_beside(cx, |this, _| this.menu_on.is_none() && std::rc::Rc::make_mut(&mut this.own).menu.take().is_some())
        .w(ranks + px(112. + 300. + 16. + 20.)).p(px(4.)).pt(px(6.)).max_h(tallest).bg(SOLID).border_color(FRAME_HI).shadow(vec![shadow(0., 6., 18., 0., ca(0, 0.7), false)])
        .child(head).child(div().placed("essence-list").flex().flex_col().flex_1().min_h_0().overflow_y_scroll().children(rows)).into_any_element()
}
/// Takes one in hand, and the list goes.
fn picks(u: &U, name: Str, side: Gen) -> impl Fn(&gpui::ClickEvent, &mut gpui::Window, &mut gpui::App) + 'static + use<> {
    let (pick, shut, focus) = (u.click(move || Do::Essence(name.clone(), side)), u.own(|o| o.menu = None), u.focus.clone());
    // The keys are the window's again: Space uses it.
    move |e, w, cx| { pick(e, w, cx); w.focus(&focus, cx); shut(cx) }
}
fn cell(u: &U, e: &Essence) -> Stateful<Div> {
    to_pick(div().placed(SharedString::from(format!("ess-{}-{}", e.side.word(), e.essence))), &e.essence, 600).flex().flex_none().items_center().justify_center().size(px(CELL)).border_1().rounded(px(2.)).cursor_pointer().reach()
        .map(|d| if held(u, e) { d.border_color(ACCENT).bg(CHIP_ON) } else { d.border_color(CHIP_LINE).bg(CHIP_GROUND).hover(|s| s.border_color(ACCENT)) })
        .child(div().when(!takes(u, e), |d| d.opacity(0.38)).child(pic(&e.essence, 26., '\u{f0c3}'))).on_click(picks(u, e.essence.clone(), e.side))
}

/// What a search finds of them, under the item: the best the item takes of each.
pub fn found(u: &U) -> Option<AnyElement> {
    if u.own.words.is_empty() { return None }
    let all: Vec<Essence> = u.b.essences.iter().map(|e| e.0.clone()).collect();
    let hits: Vec<&Essence> = all.iter().filter(|e| u.matches(&format!("{} {}", e.essence, e.text))).collect();
    let (_, kinds) = kinds(u, &hits, &all);
    if kinds.is_empty() { return None }
    let rows = kinds.iter().filter_map(|k| Some((k, k.best(u)?))).map(|(k, e)| {
        to_pick(div().placed(SharedString::from(format!("found-{}-{}", e.side.word(), e.essence))), &e.essence, 600).flex().items_center().gap(px(8.)).px(px(8.)).py(px(2.)).cursor_pointer().reach()
            .map(|d| if held(u, e) { d.bg(CHIP_ON) } else { d.hover(|s| s.bg(ROW_LIT)) }).when(!k.takes, |d| d.opacity(0.45))
            .child(pic(&e.essence, 24., '\u{f0c3}'))
            .child(div().flex().flex_col().flex_1().min_w_0().child(div().truncate().body(SM).text_color(GOLD_HI).child(e.essence.to_string())).child(div().truncate().body(XS).child(line(&one_line(&e.text)))))
            .on_click(u.click({ let (name, side) = (e.essence.clone(), e.side); move || Do::Essence(name.clone(), side) }))
    });
    let head = head_bar(div().placed("essences-head"), MD).child("Essences").child(grow()).child(count_of(kinds.len()));
    Some(boxed().flex_none().child(head).child(div().flex().flex_col().py(px(4.)).children(rows)).into_any_element())
}
