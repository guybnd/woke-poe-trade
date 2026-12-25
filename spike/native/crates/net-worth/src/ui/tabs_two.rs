//! PoE 2: which of your public tabs count. It comes up before the first of
//! them does, then from the button in the head. The site names a tab only
//! with the items in it, so they were read by then; they count from here on.
use super::NetWorthWindow;
use super::bits::*;
use super::parts::{cue, foot, progress, read_age};
use crate::feature::{Do, State};
use crate::poe2::{Choice, StashTab, is_dump, prices_all};
use crate::words::many;
use gpui::{AnyElement, App, Context, Rgba, SharedString, Window, div, prelude::*, px};
use std::collections::HashMap;
use woke_net::prices::units::format_amount;
use woke_net::related::locale_cmp;
use woke_ui::parts::look::*;
use woke_ui::parts::on;
use woke_ui::parts::reach::ByKey as _;
use woke_ui::parts::states::{chip, chip_button};
use woke_ui::parts::tick::tick;
use woke_ui::places::{Placed as _, word};
use woke_ui::widgets::{button, tip};

/// The list is open, with the ticks you changed in it.
#[derive(Default)]
pub struct TabPick { open: bool, ticks: HashMap<String, bool> }
impl TabPick {
    pub fn toggle(&mut self) { *self = TabPick { open: !self.open, ..TabPick::default() } }
    pub fn shut(&mut self) -> bool { std::mem::take(self).open }
    pub fn shown(&self, s: &State) -> bool { s.needs_pick || self.open && s.sync.as_ref().is_some_and(|x| x.can_pick()) }
    fn on(&self, t: &StashTab) -> bool { self.ticks.get(&t.name).copied().unwrap_or(t.on) }
}
/// How many came since you picked.
pub fn new_tabs(s: &State) -> usize { s.sync.as_ref().map_or(0, |x| x.tabs.iter().filter(|t| t.new).count()) }

pub fn draw(v: &mut NetWorthWindow, ui: &Ui, _: &mut Window, _: &mut Context<NetWorthWindow>) -> Vec<AnyElement> {
    let Some(sync) = ui.s.sync.clone() else { return vec![] };
    let must = sync.needs_pick();
    let worth: HashMap<&str, f64> = ui.s.two.iter().flat_map(|r| &r.tabs).chain(ui.s.left.iter().flat_map(|l| l.iter())).map(|t| (t.name.as_str(), t.chaos)).collect();
    let of = |t: &StashTab| worth.get(t.name.as_str()).copied().unwrap_or(0.);
    let mut tabs: Vec<&StashTab> = sync.tabs.iter().collect();
    tabs.sort_by(|a, b| b.new.cmp(&a.new).then(is_dump(&a.name).cmp(&is_dump(&b.name))).then(of(b).total_cmp(&of(a))).then_with(|| locale_cmp(&a.name, &b.name)));
    let pick = &v.two.tabs;
    let ticked: Vec<&&StashTab> = tabs.iter().filter(|t| pick.on(t)).collect();
    let (count, sum) = (ticked.len(), ticked.iter().map(|t| of(t)).sum::<f64>());

    let names: Vec<String> = tabs.iter().map(|t| t.name.clone()).collect();
    let set = |id: &'static str, text: &'static str, says: &'static str, to: fn(&str) -> bool| {
        let lit = tabs.iter().all(|t| pick.on(t) == to(&t.name));
        let names = names.clone();
        chip_button(id, lit).child(text).tooltip(tip(says)).on_click(ui.click(move |v, _, _| v.two.tabs.ticks = names.iter().map(|n| (n.clone(), to(n))).collect())).into_any_element()
    };
    let mut chips = vec![set("tabs-all", "All", "Tick every tab", |_| true)];
    if tabs.iter().any(|t| is_dump(&t.name)) { chips.push(set("tabs-plain", "Without dump tabs", "Every tab but those called dump and those whose name puts one price on all in them", |n| !is_dump(n))) }
    chips.push(set("tabs-none", "None", "Untick every tab", |_| false));

    let list = div().id("tab-list").flex().flex_col().flex_1().min_h(px(120.)).max_h(px(400.)).overflow_y_scroll().border_1().border_color(LINE).rounded(px(2.)).children(tabs.iter().map(|t| line(ui, t, pick.on(t), worth.get(t.name.as_str()).copied())));
    let take = {
        let to = Choice { out: tabs.iter().filter(|t| !pick.on(t)).map(|t| t.name.clone()).collect(), known: names.clone() };
        let f = ui.feature.clone();
        ui.click(move |v, _, _| { f.act(Do::CountTabs(to.clone(), None)); v.two.tabs.shut(); })
    };
    let off = count == 0;
    let main = button("count-tabs").bg(BEVEL_PRIMARY).border_color(FRAME_LIT).text_color(GOLD_HI).child("Count these tabs").when(off, |d| d.opacity(0.5).cursor_default()).when(!off, |d| d.on_click(take));
    let cancel = (!must).then(|| button("tabs-cancel").child("Cancel").on_click(ui.click(|v, _, _| { v.two.tabs.shut(); })));
    let st = &sync.status;
    let mut all = vec![];
    if st.running { all.push(progress(st.words(), st.progress.map(|p| (p.done, p.total)), st.resumes(ui.now), true).into_any_element()) }
    all.push(div().flex().flex_col().flex_auto().min_h_0().gap(px(8.)).px(px(PAD)).py(px(8.))
        .child(div().flex().flex_col().gap(px(3.)).child(caps("Tabs to count")).child(div().body(SM).text_color(DIM).child(if must { "Nothing is counted before you pick. Dump tabs start unticked: those called dump, and those whose name sets a price." } else { "Tabs left out don't count in your total, in Listed or as stale." })))
        .child(div().flex().flex_wrap().gap(px(4.)).children(chips)).child(list)
        .child(div().flex().items_center().justify_between().gap(px(8.)).child(div().placed("tabs-sum").flex().items_center().body(SM).text_color(DIM).child(format!("{count} of {}", many(tabs.len(), "tab", "tabs"))).when(!worth.is_empty(), |d| d.child("\u{a0}·\u{a0}").child(ui.sum(sum, 13.))))
            .child(div().flex().gap(px(6.)).children(cancel).child(main))).into_any_element());
    all.push(foot(vec![cue("cue-tabs", '\u{f0ac}', many(tabs.len(), "public tab", "public tabs"), "Only public tabs are read: the trade site never shows private ones. To see a tab here, make it public in its tab settings.", None).into_any_element()], read_age(ui, "Public tabs", st.read_at, st.running)).into_any_element());
    all
}
fn line(ui: &Ui, t: &StashTab, lit: bool, worth: Option<f64>) -> AnyElement {
    let (row, name) = (SharedString::from(format!("tab {}", t.name)), SharedString::from(t.name.clone()));
    let set = { let of = t.name.clone(); ui.does(move |v, to: bool, _, _| { v.two.tabs.ticks.insert(of.clone(), to); }) };
    let flip = set.clone();
    let dump = prices_all(&t.name);
    let items = many(t.items, "item", "items");
    let says = if dump { format!("Its name puts one price on all in it, so what is in it is most likely a dump.\n{items}") } else { format!("{items}, {} with a price", format_amount(t.priced as f64)) };
    div().placed(row.clone()).flex().flex_none().items_center().gap(px(8.)).px(px(8.)).h(woke_ui::look::tall(26.)).body(SM).border_b_1().border_color(LINE_SOFT)
        .child(tick((row, 0usize), lit, Some(on(move |to: bool, w: &mut Window, cx: &mut App| set(to, w, cx)))))
        .child(div().flex().flex_1().min_w_0().items_center().gap(px(6.)).child(div().min_w_0().truncate().text_color(if lit { FG } else { DIM }).children(word(|| name.clone())).child(name))
            .children(t.new.then(|| chip(true).flex_none().child("New"))).children(dump.then(|| div().flex_none().body(SM).text_color(Rgba { a: 0.8, ..WARN }).child("priced by its name"))))
        .child(div().flex_none().body(SM).text_color(DIM).child(items))
        .child(div().flex_none().w(px(70.)).flex().justify_end().text_color(if lit { GOLD } else { DIM }).map(|d| match worth { Some(c) => d.child(ui.sum(c, 13.)), None => d.child("—") }))
        .tooltip(tip(says)).cursor_pointer().reach().hover(|s| s.bg(ACCENT_SOFT)).on_click(move |_, w, cx| flip(!lit, w, cx)).into_any_element()
}
/// Beside the tab you picked to look at.
pub fn leave_out(ui: &Ui, tab: &str) -> Option<AnyElement> {
    if !ui.s.sync.as_ref().is_some_and(|x| x.can_pick()) { return None }
    let name = tab.to_string();
    Some(button("leave-tab").flex_none().gap(px(5.)).child(icon('\u{f05e}', XS)).child("Leave this tab out").tooltip(tip(format!("“{name}” stops counting: in your total, in Listed and as stale")))
        .on_click(ui.tells(move || Do::CountTab { name: name.clone(), on: false })).into_any_element())
}
