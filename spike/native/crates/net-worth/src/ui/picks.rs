//! Which of your tabs to read: a template, a set you saved, or your own ticks.
//! It comes up before a league's first read, then from the button in the head.
use super::NetWorthWindow;
use super::bits::*;
use super::parts::colour;
use crate::feature::{Do, PickDo, Picker};
use crate::tabs::{Kind, Pick, TEMPLATES, Tab, is_maps, kind_label, unreadable};
use gpui::{AnyElement, App, Context, Entity, Rgba, SharedString, Window, div, prelude::*, px};
use woke_ui::parts::choose::choose;
use woke_ui::parts::look::*;
use woke_ui::parts::reach::ByKey as _;
use woke_ui::parts::search::search;
use woke_ui::parts::states::{Tone, banner, chip, chip_button, empty_with, sign, skeleton};
use woke_ui::parts::tick::tick;
use woke_ui::parts::on;
use woke_ui::places::{Placed as _, word};
use woke_ui::text_input::{Field, FieldEvent, well};
use woke_ui::widgets::{button, tip};

pub struct Picks { pub find: Entity<Field>, name: Entity<Field>, kind: Kind }
impl Picks {
    pub fn new(w: &mut Window, cx: &mut Context<NetWorthWindow>) -> Picks {
        let (find, name) = (cx.new(|cx| Field::new("Find a tab", w, cx)), cx.new(|cx| Field::new("Name these ticks to save them (saves and picks them)", w, cx)));
        cx.subscribe(&find, |_, _, _: &FieldEvent, cx| cx.notify()).detach();
        cx.subscribe(&name, |v, _, e: &FieldEvent, cx| { if matches!(e, FieldEvent::Submit) { v.save_ticks(cx) } cx.notify() }).detach();
        Picks { find, name, kind: Kind::All }
    }
}
impl NetWorthWindow {
    fn save_ticks(&mut self, cx: &mut Context<Self>) {
        let name = self.picks.name.read(cx).text().trim().to_string();
        if name.is_empty() || !self.state().and_then(|s| s.picker.as_ref().map(|p| p.count() > 0 && !p.busy)).unwrap_or(false) { return }
        self.feature.act(Do::Tabs(PickDo::Save(name)));
        self.picks.name.update(cx, |f, cx| f.set("", cx));
    }
}

fn big(id: &'static str, off: bool, lit: bool) -> gpui::Stateful<gpui::Div> { button(id).when(lit, |d| d.bg(BEVEL_PRIMARY).border_color(FRAME_LIT).text_color(GOLD_HI)).when(off, |d| d.opacity(0.5).cursor_default()) }

pub fn draw(v: &mut NetWorthWindow, ui: &Ui, w: &mut Window, cx: &mut Context<NetWorthWindow>) -> Vec<AnyElement> {
    // It opens by itself: the list is on its way.
    let Some(p) = &ui.s.picker else { return vec![skeleton("tabs-wait", 5).into_any_element()] };
    let Some(all) = &p.tabs else {
        if p.loading { return vec![skeleton("tabs-wait", 5).into_any_element()] }
        return vec![empty_with(Some(sign('\u{f5fd}')), p.failed.clone(), vec![button("tabs-again").child("Try again").on_click(ui.tells(|| Do::Tabs(PickDo::Open))).into_any_element()]).into_any_element()];
    };
    let pick = |to: Pick| ui.tells(move || Do::Tabs(PickDo::Pick(to.clone())));
    let mut chips: Vec<AnyElement> = TEMPLATES.iter().map(|(id, name, says)| {
        let to = Pick::Template((*id).into());
        chip_button(SharedString::from(format!("template {id}")), p.picked == to).child(*name).tooltip(tip(*says)).on_click(pick(to)).into_any_element()
    }).collect();
    chips.extend(all.sets.iter().map(|s| {
        let (to, gone) = (Pick::Set(s.name.clone()), s.name.clone());
        chip_button(SharedString::from(format!("set {}", s.name)), p.picked == to).children(word(|| s.name.clone())).child(SharedString::from(s.name.clone()))
            .child(div().placed(SharedString::from(format!("drop {}", s.name))).pl(px(3.)).text_color(DIM).hover(|s| s.text_color(DOWN)).child(icon('\u{f00d}', px(10.))).tooltip(tip(format!("Delete {}", s.name))).on_click(ui.tells(move || Do::Tabs(PickDo::Drop(gone.clone())))))
            .on_click(pick(to)).into_any_element()
    }));
    if p.picked == Pick::Mine { chips.push(chip(true).child("Your ticks").into_any_element()) }

    let shown = all.shown(v.picks.find.read(cx).text(), v.picks.kind, &p.ticked);
    let kind = choose("tab-kind", &v.picks.kind, Kind::ALL.iter().map(|(k, l)| (*k, SharedString::from(*l))).collect(), &ui.popups, ui.does(|v, k, _, _| v.picks.kind = k)).w(px(130.));
    let list = div().id("tab-list").flex().flex_col().flex_1().min_h(px(120.)).max_h(px(400.)).overflow_y_scroll().border_1().border_color(LINE).rounded(px(2.))
        .children(shown.iter().map(|t| line(ui, p, t))).when(shown.is_empty(), |d| d.child(div().p(px(8.)).body(SM).text_color(DIM).child("No tabs match.")));
    let named = !v.picks.name.read(cx).text().trim().is_empty();
    let (count, skipped, running) = (p.count(), ui.s.reader.skipped.unwrap_or(0), ui.s.reader.running);
    let (no_save, no_read) = (!named || count == 0 || p.busy, count == 0 || p.busy || running);
    let save = big("save-set", no_save, false).child("Save set").when(!no_save, |d| d.on_click(ui.click(|v, _, cx| v.save_ticks(cx))));
    let read = big("read-tabs", no_read, true).child("Read these tabs").when(running, |d| d.tooltip(tip("Wait for the read under way to finish"))).when(!no_read, |d| d.on_click(ui.tells(|| Do::Tabs(PickDo::Read))));
    let cancel = (!ui.s.needs_pick).then(|| button("tabs-cancel").child("Cancel").on_click(ui.tells(|| Do::Tabs(PickDo::Shut))));
    vec![div().flex().flex_col().flex_auto().min_h_0().gap(px(8.)).px(px(PAD)).py(px(8.))
        .child(div().flex().items_baseline().justify_between().child(caps("Tabs to read")).child(div().body(SM).text_color(DIM).child(SharedString::from(all.league.clone()))))
        .child(div().flex().flex_wrap().gap(px(4.)).children(chips))
        .child(div().flex().items_center().gap(px(8.)).child(div().flex_1().child(search(&v.picks.find, 0., w, cx))).child(kind))
        .child(list)
        .child(div().flex().items_center().gap(px(8.)).child(well(v.picks.name.read(cx).is_focused(w)).flex_1().flex().items_center().h(woke_ui::look::tall(24.)).px(px(6.)).child(div().flex_1().min_w_0().child(v.picks.name.clone()))).child(save))
        .child(div().flex().items_center().justify_between().gap(px(8.)).child(div().body(SM).text_color(DIM).child(format!("{count} of {} tabs{}", all.tabs.len(), if skipped > 0 { format!(" · {skipped} remove-only left out") } else { String::new() })))
            .child(div().flex().gap(px(6.)).children(cancel).child(read)))
        .children(p.error.then(|| banner(Tone::Error, "Couldn't save that. Try again.", vec![]))).into_any_element()]
}
fn line(ui: &Ui, p: &Picker, t: &Tab) -> AnyElement {
    let (off, id) = (unreadable(&t.kind), t.id.clone());
    let lit = p.ticked.contains(&t.id) && !off;
    let name: SharedString = if t.name.is_empty() { format!("Tab {}", t.index + 1) } else { t.name.clone() }.into();
    let (kind, says) = (kind_label(&t.kind), if off { Some(format!("pathofexile.com doesn't send what's in {} tabs", kind_label(&t.kind).to_lowercase())) } else { is_maps(&t.kind).then(|| "Reads the special maps only: Nightmare, Valdo, guardian and conqueror maps. Tiers and unique maps are left out.".to_string()) });
    let row = SharedString::from(format!("tab {}", t.id));
    let f = ui.feature.clone();
    let set = on(move |to: bool, _: &mut Window, _: &mut App| f.act(Do::Tabs(PickDo::Tick(id.clone(), to))));
    let flip = set.clone();
    div().placed(row.clone()).flex().flex_none().items_center().gap(px(8.)).px(px(8.)).h(woke_ui::look::tall(24.)).body(SM).border_b_1().border_color(LINE_SOFT)
        .when_some(t.colour.as_deref().and_then(colour), |d, c| d.bg(Rgba { a: if off { 0.12 } else { 0.3 }, ..c }))
        .child(tick((row, 0usize), lit, (!off).then_some(set)))
        .child(div().flex_1().min_w_0().truncate().text_color(if off { DIM } else { FG }).children(word(|| name.clone())).child(name))
        .child(div().flex_none().body(SM).text_color(DIM).child(format!("{kind}{}", if off { " · can't be read" } else if is_maps(&t.kind) { " · special maps" } else { "" })))
        .when_some(says, |d, t| d.tooltip(tip(t))).when(!off, |d| d.cursor_pointer().reach().hover(|s| s.text_color(GOLD_HI)).on_click(move |_, w, cx| flip(!lit, w, cx))).into_any_element()
}
