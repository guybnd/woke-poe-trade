//! The History tab: what the game would reject, your changes, and earlier
//! saves (FilterEditor.vue's changes tab, HistoryList.vue).
use super::PageCx;
use crate::history_words::{self as words, Change, On, Row, TABS};
use crate::look::*;
use crate::nav::Tab;
use crate::parts::bits::{NONE, ghost, toggle};
use crate::parts::item::name_tip;
use crate::parts::on;
use crate::store;
use gpui::{AnyElement, AnyView, App, Context, Div, FontWeight, Window, div, prelude::*, px};
use serde_json::{Value, json};
use woke_loot::edits::What;
use woke_loot::history::Step;
use woke_loot::names::describe_edit;
use woke_loot::validate;
use woke_net::prices::units::ago_phrase;
use woke_panel::chart::{clock, moment};
use woke_ui::widgets::tip;

const NOTICES: [&str; 2] = ["safety", "prices"];

struct History {
    p: PageCx,
    /// Each step's own words, by when it was made; a step never changes.
    known: Vec<(f64, Value, Vec<Change>)>,
    rows: Vec<Row>,
    at: usize,
    problems: Vec<String>,
    seen: Option<(usize, usize, f64, usize)>,
    turn: usize,
    only: Option<On>,
    /// The open row, by its oldest step: places shift when old steps drop off.
    open: Option<f64>,
}
pub fn view(p: &PageCx, _: &mut Window, cx: &mut App) -> AnyView {
    let p = p.clone();
    cx.new(|cx| {
        cx.observe(&p.filter, |this: &mut History, _, cx| this.read(cx)).detach();
        cx.observe(&p.nav, |this, _, cx| this.read(cx)).detach();
        let mut out = History { p, known: vec![], rows: vec![], at: 0, problems: vec![], seen: None, turn: 0, only: None, open: None };
        out.read(cx);
        out
    }).into()
}

impl History {
    fn read(&mut self, cx: &mut Context<Self>) {
        cx.notify();
        if self.p.nav.read(cx).tab != Tab::History { return }
        let f = self.p.filter.read(cx);
        let t = &f.timeline;
        let seen = (t.steps.len(), t.at, t.steps.last().map_or(0., |s| s.ts), f.stamp().1);
        if self.seen == Some(seen) { return }
        self.seen = Some(seen);
        self.turn += 1;
        let (turn, game, steps, at, built, known) = (self.turn, f.game, t.steps.clone(), t.at, f.built.clone(), std::mem::take(&mut self.known));
        let work = cx.background_spawn(async move {
            let known: Vec<(f64, Value, Vec<Change>)> = steps.iter().map(|s: &Step| {
                let after = Value::Object(s.after.clone());
                match known.iter().find(|k| k.0 == s.ts && k.1 == after) { Some(k) => k.clone(), None => (s.ts, after, words::changes(&s.before, &s.after, game)) }
            }).collect();
            let all: Vec<Vec<Change>> = known.iter().map(|k| k.2.clone()).collect();
            let rows = words::rows(&steps, at, &all);
            let problems = built.map(|b| validate::problems(&b.doc).iter().take(6).map(|p| p.to_string()).collect()).unwrap_or_default();
            (known, rows, at, problems)
        });
        cx.spawn(async move |this, cx| {
            let done = work.await;
            let _ = this.update(cx, |this, cx| if this.turn == turn { (this.known, this.rows, this.at, this.problems) = done; cx.notify() });
        }).detach();
    }

    fn line(&self, id: (&'static str, usize), c: &Change) -> Div {
        let place = div().id(id).flex_none().text_color(DIM).child(c.place.clone());
        let place = if c.item { place.tooltip(name_tip(&self.p.filter, c.place.clone(), "normal", None)) } else { place };
        div().flex().min_w_0().items_baseline().child(place).child(div().flex_none().text_color(DIM).child(" · ")).child(div().min_w_0().truncate().child(c.what.clone()))
    }
    fn values(&self, trail: &[String]) -> Vec<Div> {
        trail.iter().enumerate().flat_map(|(i, v)| {
            let last = i + 1 == trail.len();
            let arrow = (i > 0).then(|| div().flex_none().text_color(FAINT).child(" → "));
            arrow.into_iter().chain([div().flex_none().when(last, |d| d.text_color(GOLD_HI).font_weight(FontWeight::MEDIUM)).child(if i == 0 { format!(" {v}") } else { v.clone() })])
        }).collect()
    }
    fn row(&self, i: usize, r: &Row, cx: &mut Context<Self>) -> AnyElement {
        let (undone, open, now) = (r.n >= self.at, self.open == Some(r.first_ts), store::now());
        let filter = self.p.filter.clone();
        let of = |c: &Change| if c.from.is_none() && c.to.is_none() { vec![] } else { [&c.from, &c.to].map(|v| v.clone().unwrap_or_else(|| "—".into())).to_vec() };
        let tab = r.tabs.first().and_then(|t| TABS.iter().find(|x| x.0 == *t));
        let tabs: Vec<&str> = r.tabs.iter().filter_map(|t| TABS.iter().find(|x| x.0 == *t)).map(|x| x.1).collect();
        let what = match r.changes.first() {
            Some(c) => self.line(("place", i), c).children(self.values(&of(c))).when(r.changes.len() > 1, |d| d.child(div().flex_none().text_color(FAINT).child(format!(", and {} more", r.changes.len() - 1)))),
            None => div().child("Changed settings"),
        };
        let first = r.first_ts;
        let time = if r.count > 1 { format!("{} to {}", moment(first), clock(r.ts)) } else { moment(r.ts) };
        let n = r.n;
        let here = n + 1 == self.at;
        let button = ghost(("back", i)).child(if here { "Undo" } else if undone { "Redo to here" } else { "Back to here" })
            .on_click(move |_, _, cx| { cx.stop_propagation(); filter.update(cx, |f, cx| if here { f.undo(cx) } else { f.go_to_step(n + 1, cx) }) });
        let button = if !here { button.tooltip(tip("Your settings go back to right after this change. You can redo.")) } else if r.count > 1 { button.tooltip(tip(format!("Undoes the last of these {}", r.count))) } else { button };
        let head = div().id(("row", i)).flex().items_center().gap(px(10.)).px(px(10.)).py(px(6.)).border_b_1().border_color(LINE).cursor_pointer().when(undone, |d| d.opacity(0.45)).when(open, |d| d.bg(ca(0xffffff, 0.03))).hover(|s| s.bg(ca(0xffffff, 0.03)))
            .child(div().id(("kind", i)).flex_none().w(px(16.)).text_color(DIM).child(icon(tab.map_or('\u{f1da}', |t| t.2), SM)).tooltip(tip(tabs.join(", "))))
            .child(what.flex_1().overflow_hidden())
            .when(r.count > 1, |d| d.child(div().id(("times", i)).flex_none().px(px(6.)).border_1().border_color(LINE).rounded(px(8.)).num(XS).text_color(DIM).child(format!("×{}", r.count)).tooltip(tip(format!("{} changes in a row to the same thing, shown as one", r.count)))))
            .child(div().id(("when", i)).flex_none().num(XS).text_color(FAINT).child(ago_phrase(Some(r.ts), now)).tooltip(tip(time))).child(button)
            .on_click(cx.listener(move |this, _, _, cx| { this.open = if this.open == Some(first) { None } else { Some(first) }; cx.notify() }));
        if !open { return head.into_any_element() }
        let more = div().flex().flex_col().gap(px(4.)).pl(px(36.)).pr(px(10.)).pt(px(4.)).pb(px(8.)).border_b_1().border_color(LINE).bg(ca(0, 0.18)).num(SM)
            .children(r.changes.iter().zip(&r.trails).enumerate().map(|(k, (c, t))| self.line(("detail", k), c).children(self.values(t.as_deref().unwrap_or(&of(c))))))
            .when(r.changes.is_empty(), |d| d.child("Changed settings"))
            .when(r.count > 1, |d| d.child(div().num(XS).text_color(FAINT).child(format!("{} changes from {} to {}. Back to here goes to after the last one.", r.count, clock(first), clock(r.ts)))));
        div().flex().flex_col().child(head).child(more).into_any_element()
    }
    fn list(&self, cx: &mut Context<Self>) -> AnyElement {
        let f = self.p.filter.read(cx);
        let (undo, redo) = (f.timeline.can_undo(), f.timeline.can_redo());
        let step = |id: &'static str, sign: char, name: &'static str, on_: bool, title: &'static str, back: bool| {
            let filter = self.p.filter.clone();
            let b = ghost(id).child(icon(sign, XS)).child(name).tooltip(tip(title));
            if on_ { b.on_click(move |_, _, cx| filter.update(cx, |f, cx| if back { f.undo(cx) } else { f.redo(cx) })) } else { b.opacity(0.4).cursor_default() }
        };
        let head = div().flex().items_center().gap(px(8.)).px(px(10.)).pt(px(12.)).pb(px(4.)).child(group("History")).child(div().num(XS).text_color(FAINT).child("newest first")).child(div().flex_1())
            .child(step("undo", '\u{f0e2}', "Undo", undo, "Undo (Ctrl + Z)", true)).child(step("redo", '\u{f01e}', "Redo", redo, "Redo (Ctrl + Y)", false));
        let counts: Vec<(On, &str, char, usize)> = TABS.iter().map(|t| (t.0, t.1, t.2, self.rows.iter().filter(|r| r.tabs.contains(&t.0)).count())).filter(|t| t.3 > 0).collect();
        let chip = |id: &'static str, lit: bool| div().id(id).flex().items_center().gap(px(5.)).h(px(20.)).px(px(8.)).rounded(px(10.)).border_1().num(XS).cursor_pointer().border_color(if lit { ACCENT } else { LINE }).bg(if lit { ACCENT_SOFT } else { NONE }).text_color(if lit { GOLD_HI } else { DIM }).hover(|s| s.border_color(ACCENT));
        let chips = (counts.len() > 1 || self.only.is_some()).then(|| div().flex().flex_wrap().gap(px(4.)).px(px(10.)).pt(px(2.)).pb(px(6.)).child(chip("All", self.only.is_none()).child("All").on_click(cx.listener(|this, _, _, cx| { this.only = None; cx.notify() })))
            .children(counts.into_iter().map(|(t, name, sign, n)| chip(name, self.only == Some(t)).child(icon(sign, XS)).child(name).child(div().text_color(FAINT).child(n.to_string()))
                .on_click(cx.listener(move |this, _, _, cx| { this.only = if this.only == Some(t) { None } else { Some(t) }; cx.notify() })))));
        let shown: Vec<AnyElement> = self.rows.iter().enumerate().filter(|(_, r)| self.only.is_none_or(|t| r.tabs.contains(&t))).map(|(i, r)| self.row(i, r, cx)).collect();
        let none = shown.is_empty().then(|| div().px(px(10.)).py(px(4.)).num(SM).text_color(FAINT).child(if self.rows.is_empty() { "No changes yet. Each change you make shows here, with what it moved." } else { "No changes on this tab yet." }));
        div().flex().flex_col().child(head).children(chips).children(shown).children(none).into_any_element()
    }
    /// What your own changes to single rules do now, and the saves you can go back to.
    fn standing(&self, cx: &mut Context<Self>) -> AnyElement {
        let f = self.p.filter.read(cx);
        let now = store::now();
        let line = || div().flex().items_center().gap(px(10.)).px(px(10.)).py(px(6.)).border_b_1().border_color(LINE);
        let edits: Vec<AnyElement> = f.cfg.edits.iter().enumerate().map(|(i, e)| {
            let status = f.built.as_ref().and_then(|b| b.statuses.iter().find(|s| s.id == e.id)).filter(|s| !s.ok).map(|s| s.message.clone().unwrap_or_default().to_string());
            let sign = match e.what { What::Move { .. } => '\u{f362}', What::Style { .. } => '\u{f53f}', What::Visibility { .. } | What::Group { .. } => '\u{f06e}', What::Stack { .. } | What::Number { .. } => '\u{f292}', What::Item { .. } => '\u{f005}' };
            let (filter, id, says) = (self.p.filter.clone(), e.id, describe_edit(e));
            line().child(icon(sign, SM).text_color(DIM)).child(div().flex_1().min_w_0().flex().child(div().truncate().child(says.clone())).children(status.map(|m| div().num(XS).text_color(WARN).child(format!(" · {m}")))))
                .child(ghost(("drop", i)).child(icon('\u{f0e2}', XS)).child("Drop").tooltip(tip("Drop this change (you can bring it back from the note)")).on_click(move |_, _, cx| filter.update(cx, |f, cx| f.edit_saying(format!("Dropped: {says}"), cx, |c| c.edits.retain(|e| e.id != id))))).into_any_element()
        }).collect();
        let saves: Vec<AnyElement> = f.saves.iter().enumerate().map(|(i, s)| {
            let (filter, ts) = (self.p.filter.clone(), s["ts"].as_f64().unwrap_or_default());
            line().child(icon('\u{f1da}', SM).text_color(DIM)).child(div().flex_1().min_w_0().truncate().child(s["label"].as_str().unwrap_or_default().to_string()))
                .child(div().id(("saved", i)).num(XS).text_color(FAINT).child(ago_phrase(Some(ts), now)).tooltip(tip(moment(ts))))
                .child(ghost(("restore", i)).child("Go back to this").tooltip(tip("Put your changes back the way they were at this save")).on_click(move |_, _, cx| filter.update(cx, |f, cx| f.restore_save(ts, cx)))).into_any_element()
        }).collect();
        let title = |t: &'static str| div().px(px(10.)).pt(px(12.)).pb(px(4.)).child(group(t));
        div().flex().flex_col()
            .map(|d| if edits.is_empty() { d.child(crate::parts::bits::empty("No changes yet. Sample an item with the filter key or edit a tier here.").flex_none()) } else { d.child(title("In effect now")).children(edits) })
            .child(title("Share")).child(line().child(icon('\u{f1e0}', SM).text_color(DIM)).child(div().flex_1().min_w_0().num(SM).text_color(DIM).child("To share this profile or bring one in, open the profile menu at the top: Share… or Import a shared filter….")))
            .when(!saves.is_empty(), |d| d.child(title("Earlier saves")).children(saves)).into_any_element()
    }
}
fn group(t: &'static str) -> Div { div().label(SM).text_color(ACCENT).child(t) }

impl Render for History {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let f = self.p.filter.read(cx);
        let off: Vec<String> = f.cfg.rest.get("noticesOff").and_then(Value::as_array).into_iter().flatten().filter_map(|v| v.as_str().map(Into::into)).collect();
        let told = !NOTICES.iter().all(|n| off.iter().any(|o| o == n));
        let filter = self.p.filter.clone();
        let tell = toggle("tell", told, "Tell me on the dock icon", on(move |v: bool, _: &mut Window, cx: &mut App| {
            let mut l: Vec<String> = off.iter().filter(|o| !NOTICES.contains(&o.as_str())).cloned().collect();
            if !v { l.extend(NOTICES.map(String::from)) }
            filter.update(cx, |f, cx| f.keep_apart("noticesOff", json!(l), cx));
        }));
        let nav = &self.p.nav;
        let problems = (!self.problems.is_empty()).then(|| div().flex().flex_col().gap(px(3.)).px(px(10.)).py(px(8.)).border_b_1().border_color(LINE).num(SM).children(self.problems.iter().enumerate().map(|(i, p)| {
            let nav = nav.clone();
            div().flex().items_center().gap(px(6.)).child(icon('\u{f071}', SM).text_color(DOWN)).child(div().min_w_0().child(p.clone()))
                .child(ghost(("open-rule", i)).child("Open rule").on_click(move |_, _, cx| nav.update(cx, |n, cx| n.go(Tab::Loot, Some(crate::nav::Loot::OwnRules), cx))))
        })));
        let (list, standing) = (self.list(cx), self.standing(cx));
        div().id("history").size_full().overflow_y_scroll().flex().flex_col().num(MD).children(problems)
            .child(div().flex().flex_none().items_center().gap(px(10.)).px(px(10.)).py(px(6.)).border_b_1().border_color(LINE).child(icon('\u{f0f3}', SM).text_color(DIM)).child(tell)).child(list).child(standing)
    }
}
