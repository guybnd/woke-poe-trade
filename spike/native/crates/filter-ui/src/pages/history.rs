//! The History tab: what the game would reject, Undo and Redo, changes that do
//! nothing now, older ones, and earlier saves (FilterEditor.vue's changes tab,
//! OlderChanges.vue).
use woke_ui::places::Placed as _;
use super::PageCx;
use crate::altf::Rule;
use crate::look::*;
use crate::nav::Tab;
use crate::parts::bits::{Spot, ghost, toggle};
use crate::parts::on;
use crate::parts::popup::{item, menu, opener};
use crate::store;
use gpui::{AnyElement, AnyView, App, Context, Div, Task, Window, div, prelude::*, px};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::sync::Arc;
use woke_loot::edits::{Edit, Home, What, homes, rehome};
use woke_loot::history::is_whole;
use woke_loot::names::describe_edit;
use woke_loot::validate;
use woke_net::prices::units::ago_phrase;
use woke_panel::chart::moment;
use woke_ui::widgets::tip;

const NOTICES: [&str; 2] = ["safety", "prices"];
const OLD_SAVE: &str = "An older save: it only holds rule changes. Loot steps, looks, Gear and your own rules stay as they are now.";

/// What a build says about your changes, read once for each build.
#[derive(Default)]
struct Read { problems: Vec<(String, Option<Rule>)>, homes: HashMap<u64, Vec<Home>> }
struct History { p: PageCx, read: Read, of: usize, job: Option<Task<()>>, spots: HashMap<u64, Spot> }
pub fn view(p: &PageCx, _: &mut Window, cx: &mut App) -> AnyView {
    let p = p.clone();
    cx.new(|cx| {
        cx.observe(&p.filter, |this: &mut History, _, cx| this.read(cx)).detach();
        cx.observe(&p.nav, |this, _, cx| this.read(cx)).detach();
        let mut out = History { p, read: Read::default(), of: 0, job: None, spots: HashMap::new() };
        out.read(cx);
        out
    }).into()
}
/// An id is a time or a count: whole either way.
fn key(id: f64) -> u64 { id.to_bits() }

impl History {
    fn read(&mut self, cx: &mut Context<Self>) {
        cx.notify();
        if self.p.nav.read(cx).tab != Tab::History { return }
        let f = self.p.filter.read(cx);
        let Some(b) = f.built.clone() else { return };
        let at = Arc::as_ptr(&b) as usize;
        if self.of == at { return }
        self.of = at;
        let edits = f.cfg.edits.clone();
        let work = cx.background_spawn(async move {
            let lost = |e: &&Edit| b.statuses.iter().any(|s| s.id == e.id && !s.ok && !s.unnamed);
            Read {
                problems: validate::problems(b.game, &b.doc).iter().take(6).map(|p| (p.to_string(), Some(Rule::named(b.game, p.block)).filter(Rule::goes))).collect(),
                homes: edits.iter().filter(lost).map(|e| { let mut l = homes(b.game, &b.doc, e); l.truncate(40); (key(e.id), l) }).collect(),
            }
        });
        self.job = Some(cx.spawn(async move |this, cx| { let done = work.await; let _ = this.update(cx, |this, cx| { this.read = done; cx.notify() }); }));
    }
    fn undo_row(&self, cx: &Context<Self>) -> Div {
        let f = self.p.filter.read(cx);
        let step = |id: &'static str, sign: char, name: &'static str, lit: bool, title: String, back: bool| {
            let filter = self.p.filter.clone();
            let b = ghost(id).child(icon(sign, XS)).child(name).tooltip(tip(title));
            if lit { b.on_click(move |_, _, cx| filter.update(cx, |f, cx| if back { f.undo(cx) } else { f.redo(cx) })) } else { b.opacity(0.4).cursor_default() }
        };
        let last = f.undo_label().map_or("Nothing to undo".to_string(), |l| format!("Last change: {l}"));
        line().child(step("undo", '\u{f0e2}', "Undo", f.undo_label().is_some(), "Undo (Ctrl + Z)".into(), true))
            .child(step("redo", '\u{f01e}', "Redo", f.redo_label().is_some(), f.redo_label().map_or("Redo (Ctrl + Y)".into(), |l| format!("Redo: {l} (Ctrl + Y)")), false))
            .child(div().flex_1().min_w_0().truncate().num(SM).text_color(DIM).child(last))
    }
    fn drop_button(&self, i: usize, e: &Edit, cx: &App) -> impl IntoElement + use<> {
        let (filter, id, says) = (self.p.filter.clone(), e.id, describe_edit(self.p.filter.read(cx).game, e));
        ghost(("drop", i)).child(icon('\u{f0e2}', XS)).child("Drop").tooltip(tip("Drop this change (you can bring it back from the note)"))
            .on_click(move |_, _, cx| filter.update(cx, |f, cx| f.edit_saying(format!("Dropped: {says}"), cx, |c| c.edits.retain(|e| e.id != id))))
    }
    /// A menu of the places it could go now.
    fn new_home(&self, i: usize, e: &Edit) -> Option<impl IntoElement + use<>> {
        let list = self.read.homes.get(&key(e.id)).filter(|l| !l.is_empty())?.clone();
        let (spot, filter, e) = (self.spots.get(&key(e.id)).cloned().unwrap_or_default(), self.p.filter.clone(), e.clone());
        let open = opener(&spot, &self.p.popups, format!("home-{i}"), move |popups| {
            menu(popups, list.iter().map(|h| {
                let (filter, next) = (filter.clone(), rehome(&e, h));
                item(h.label.clone(), on(move |(), _: &mut Window, cx: &mut App| {
                    let next = next.clone();
                    filter.update(cx, |f, cx| f.edit(cx, |c| if let Some(x) = c.edits.iter_mut().find(|x| x.id == next.id) { *x = next }));
                })).into()
            }).collect())
        });
        Some(ghost(("home", i)).relative().child(spot.mark()).child("Give it a new home…").child(icon('\u{f0d7}', XS)).on_click(open))
    }
    fn changes(&self, cx: &Context<Self>) -> Vec<AnyElement> {
        let f = self.p.filter.read(cx);
        let failed = |e: &Edit| f.built.as_ref().and_then(|b| b.statuses.iter().find(|s| s.id == e.id && !s.ok));
        let mut lost = vec![];
        let mut older = vec![];
        for (i, e) in f.cfg.edits.iter().enumerate() {
            let says = div().truncate().child(describe_edit(f.game, e));
            match failed(e) {
                Some(s) => lost.push(line().child(icon('\u{f071}', SM).text_color(DIM))
                    .child(div().flex_1().min_w_0().child(says).children(s.message.as_ref().map(|m| div().num(XS).text_color(WARN).child(m.to_string()))))
                    .children(self.new_home(i, e).filter(|_| !s.unnamed)).child(self.drop_button(i, e, cx)).into_any_element()),
                // An item's own rule is the Alt + F card's.
                None if matches!(e.what, What::Item { .. }) => {}
                None => older.push(line().child(icon('\u{f304}', SM).text_color(DIM)).child(div().flex_1().min_w_0().child(says)).child(self.drop_button(i, e, cx)).into_any_element()),
            }
        }
        let mut out = vec![];
        for (name, list) in [("Does nothing now", lost), ("Your older changes", older)] {
            if !list.is_empty() { out.push(title(name).into_any_element()); out.extend(list) }
        }
        out
    }
    fn saves(&self, cx: &Context<Self>) -> Vec<AnyElement> {
        let (f, now) = (self.p.filter.read(cx), store::now());
        let list = f.saves.iter().enumerate().map(|(i, s)| {
            let (filter, ts, whole) = (self.p.filter.clone(), s["ts"].as_f64().unwrap_or_default(), is_whole(s));
            line().child(icon('\u{f1da}', SM).text_color(DIM)).child(div().flex_1().min_w_0().truncate().child(s["label"].as_str().unwrap_or_default().to_string()))
                .when(!whole, |d| d.child(div().placed(("old", i)).num(XS).text_color(FAINT).child("only rule changes").tooltip(tip(OLD_SAVE))))
                .child(div().placed(("saved", i)).num(XS).text_color(FAINT).child(ago_phrase(Some(ts), now)).tooltip(tip(moment(ts))))
                .child(ghost(("restore", i)).child("Go back to this").tooltip(tip(if whole { "Everything you set goes back to how it was at this save. Strictness stays." } else { OLD_SAVE }))
                    .on_click(move |_, _, cx| filter.update(cx, |f, cx| f.restore_save(ts, cx)))).into_any_element()
        });
        list.collect()
    }
}
fn line() -> Div { div().flex().flex_none().items_center().gap(px(10.)).px(px(10.)).py(px(6.)).border_b_1().border_color(LINE) }
fn title(t: &'static str) -> Div { div().px(px(10.)).pt(px(12.)).pb(px(4.)).child(div().label(SM).text_color(ACCENT).child(t)) }

impl Render for History {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        for id in self.read.homes.keys() { self.spots.entry(*id).or_default(); }
        let f = self.p.filter.read(cx);
        let off: Vec<String> = f.cfg.rest.get("noticesOff").and_then(Value::as_array).into_iter().flatten().filter_map(|v| v.as_str().map(Into::into)).collect();
        let told = !NOTICES.iter().all(|n| off.iter().any(|o| o == n));
        let filter = self.p.filter.clone();
        let tell = toggle("tell", told, "Tell me on the dock icon", on(move |v: bool, _: &mut Window, cx: &mut App| {
            let mut l: Vec<String> = off.iter().filter(|o| !NOTICES.contains(&o.as_str())).cloned().collect();
            if !v { l.extend(NOTICES.map(String::from)) }
            filter.update(cx, |f, cx| f.keep_apart("noticesOff", json!(l), cx));
        }));
        let problems = (!self.read.problems.is_empty()).then(|| div().flex().flex_none().flex_col().gap(px(3.)).px(px(10.)).py(px(8.)).border_b_1().border_color(LINE).num(SM).children(self.read.problems.iter().enumerate().map(|(i, (p, rule))| {
            let page = self.p.clone();
            div().flex().items_center().gap(px(6.)).child(icon('\u{f071}', SM).text_color(DOWN)).child(div().min_w_0().child(p.clone()))
                .children(rule.clone().map(|rule| ghost(("open-rule", i)).child("Open rule").on_click(move |_, _, cx| if let Some(says) = crate::card::land(&page.filter, &page.nav, &rule, None, cx) {
                    page.filter.update(cx, |_, cx| cx.emit(crate::FilterEvent::Toast(says.into())))
                })))
        })));
        let saves = self.saves(cx);
        div().placed("history").size_full().overflow_y_scroll().flex().flex_col().num(MD).children(problems)
            .child(line().child(icon('\u{f0f3}', SM).text_color(DIM)).child(tell)).child(self.undo_row(cx)).children(self.changes(cx))
            .child(title("Share")).child(line().child(icon('\u{f1e0}', SM).text_color(DIM)).child(div().flex_1().min_w_0().num(SM).text_color(DIM).child("To share this profile or bring one in, open the profile menu at the top: Share… or Import a shared filter…")))
            .when(!saves.is_empty(), |d| d.child(title("Earlier saves")).children(saves))
    }
}
