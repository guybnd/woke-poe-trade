//! The steps after saving a filter file the game hasn't listed yet
//! (NewFilePopup.vue). The game only finds new files as it starts or on
//! Reload, next to Item Filter in Options, Game tab: the same in both games.
use woke_ui::places::Placed as _;
use crate::look::*;
use crate::parts::bits::ghost;
use crate::parts::{On, on};
use crate::model::Filter;
use gpui::{AnyElement, App, Entity, SharedString, Window, div, prelude::*, px};
use woke_ui::widgets::{button, tip};

/// `act` gets true for "I've done it". `on_dock`: the dock keeps the steps after "Later".
pub fn new_file(name: SharedString, poe2: bool, on_dock: bool, act: On<bool>) -> AnyElement {
    let game = if poe2 { "Path of Exile 2" } else { "Path of Exile" };
    let step = |n: usize, parts: &[(&'static str, bool)], last: Option<SharedString>| {
        let word = |t: SharedString, lit: bool| div().when(lit, |d| d.text_color(ACCENT)).child(t);
        div().flex().gap(px(8.)).child(div().flex().flex_none().items_center().justify_center().size(px(20.)).border_1().border_color(LINE).num(SM).text_color(ACCENT).child(n.to_string()))
            .child(div().flex().flex_wrap().flex_1().gap_x(px(4.)).children(parts.iter().map(|(t, lit)| word((*t).into(), *lit)).collect::<Vec<_>>()).children(last.map(|t| word(t, true))).when(n == 3, |d| d.child("in that list.")))
    };
    let (later, done) = (act.clone(), act);
    let press = |act: On<bool>, v: bool| move |_: &gpui::ClickEvent, w: &mut Window, cx: &mut App| act(v, w, cx);
    let cell = |lit: bool, sign: char| div().flex().flex_none().items_center().justify_center().size(px(26.)).border_1().border_color(if lit { ACCENT } else { LINE }).text_color(if lit { ACCENT } else { DIM }).when(lit, |d| d.shadow(vec![shadow(0., 0., 0., 2., ca(0xc8a565, 0.25), false)])).child(icon(sign, SM));
    div().placed("new-file").occlude().w(px(400.)).flex().flex_col().bg(PANEL_SOLID).border_1().border_color(ACCENT).rounded(px(4.)).num(MD).text_color(FG).shadow(vec![shadow(0., 8., 30., 0., ca(0, 0.8), false)])
        .child(div().px(px(12.)).py(px(8.)).label(LG).text_color(ACCENT).child("Finish this in game"))
        .child(div().flex().flex_col().gap(px(12.)).p(px(12.))
            .child(format!("Your filter is saved, but {game} can't see a new filter until you reload its list. You do this once for each new filter."))
            .child(div().flex().flex_col().gap(px(8.))
                .child(step(1, &[("In game, open", false), ("Options", true), ("and go to the", false), ("Game", true), ("tab.", false)], None))
                .child(step(2, &[("Next to", false), ("Item Filter,", true), ("press", false), ("Reload", true)], None))
                .child(step(3, &[("Pick", false)], Some(name.clone()))))
            // The row to look for in the game's options, with Reload lit.
            .child(div().flex().items_center().gap(px(8.)).p(px(8.)).bg(PANEL_2).border_1().border_color(LINE).child("Item Filter")
                .child(div().flex().flex_1().min_w_0().items_center().justify_between().px(px(8.)).py(px(2.)).border_1().border_color(LINE).text_color(DIM).child(div().truncate().child(name)).child(icon('\u{f0d7}', SM)))
                .child(cell(true, '\u{f01e}')).child(cell(false, '\u{f07c}'))))
        .child(div().flex().justify_end().gap(px(8.)).px(px(12.)).pb(px(12.))
            .child(ghost("later").child("Later").tooltip(tip(if on_dock { "Your filter stays saved. The loot filter icon keeps these steps." } else { "Your filter stays saved. These steps come back at your next save." })).on_click(press(later, false)))
            .child(button("done").border_color(ACCENT).text_color(GOLD_HI).child("I've done it").on_click(press(done, true)))).into_any_element()
}
/// As the game's list shows it.
pub fn listed_as(file: &str) -> SharedString { file.strip_suffix(".filter").unwrap_or(file).to_string().into() }
/// The steps, while they're asked for. Whoever draws the filter's windows draws them over all of it.
pub fn steps(filter: &Entity<Filter>, cx: &App) -> Option<AnyElement> {
    let f = filter.read(cx);
    let (name, me) = (listed_as(f.new_file_steps()?), filter.clone());
    Some(new_file(name, f.poe2(), f.reload().is_some(), on(move |done, _, cx: &mut App| me.update(cx, |f, cx| f.close_new_file(done, cx)))))
}
