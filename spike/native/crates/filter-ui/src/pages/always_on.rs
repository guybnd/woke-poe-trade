//! Always on: what shows or hides whatever the prices (AlwaysOnPage.vue).
use woke_ui::parts::moves::Folds as _;
use woke_ui::places::Placed as _;
use super::{PageCx, priced};
use crate::always::{self, Is, Line, Lists, Reason};
use crate::look::*;
use crate::nav::{Focus, Loot, Tab};
use crate::parts::bits::{NAME, NONE, STEP_CSS, empty, icon_button, info};
use crate::parts::item::{frame_of, name_tip};
use crate::parts::on;
use crate::parts::reach::ByKey;
use crate::parts::popup::{Entry, item, menu};
use crate::parts::search::search;
use crate::parts::state_chip::{Choice, MODES, state_chip};
use crate::edit;
use gpui::{AnyElement, AnyView, App, Context, Entity, MouseButton, MouseDownEvent, SharedString, Subscription, Window, div, prelude::*, px};
use std::sync::Arc;
use woke_loot::Str;
use woke_loot::cats::{Kind, Mode};
use woke_loot::currency::{Currency, STEP_NAMES};
use woke_ui::text_input::{Field, FieldEvent};
use woke_ui::widgets::{chip, item_picture, tip};

const STEPS: [Choice<u8>; 6] = {
    const fn s(value: u8, sign: char) -> Choice<u8> { Choice { value, label: STEP_NAMES[value as usize], says: "", ink: STEP_CSS[value as usize], sign } }
    [Choice { ink: DIM, ..s(0, '\u{f070}') }, s(1, '\u{f111}'), s(2, '\u{f111}'), s(3, '\u{f111}'), s(4, '\u{f111}'), s(5, '\u{f111}')]
};
fn reason(r: Reason) -> (char, &'static str) {
    match r { Reason::Default => ('\u{f08d}', "Default"), Reason::Mine => ('\u{f007}', "You set it"), Reason::Floor => ('\u{f3bf}', "Floor"), Reason::Steps => ('\u{f1de}', "Custom steps") }
}

pub fn view(p: &PageCx, window: &mut Window, cx: &mut App) -> AnyView { let p = p.clone(); cx.new(|cx| Always::new(p, window, cx)).into() }

struct Always {
    p: PageCx,
    stamp: Option<(u64, usize)>,
    lists: Arc<Lists>,
    hidden: bool,
    only: bool,
    find: Entity<Field>,
    /// The section unfolded here: one at a time.
    open: Option<(Str, AnyView)>,
    _heard: Subscription,
}
impl Always {
    fn new(p: PageCx, window: &mut Window, cx: &mut Context<Self>) -> Always {
        cx.observe(&p.filter, |this, _, cx| this.heard(cx)).detach();
        cx.observe(&p.nav, |this, _, cx| this.heard(cx)).detach();
        let find = cx.new(|cx| Field::new("Search this list", window, cx));
        let heard = cx.subscribe(&find, |_, _, e: &FieldEvent, cx| if matches!(e, FieldEvent::Changed) { cx.notify() });
        let mut out = Always { p, stamp: None, lists: Arc::default(), hidden: false, only: false, find, open: None, _heard: heard };
        out.read(cx);
        out
    }
    fn heard(&mut self, cx: &mut Context<Self>) { if self.p.nav.read(cx).on(crate::nav::Loot::AlwaysOn) { self.read(cx) } }
    fn read(&mut self, cx: &mut Context<Self>) {
        cx.notify();
        let f = self.p.filter.read(cx);
        if self.stamp == Some(f.stamp()) { return }
        self.stamp = Some(f.stamp());
        self.lists = Arc::new(always::lists(f.currency(), f.built.as_ref().map_or(&[][..], |b| &b.rows), f.poe2()));
    }
    fn edit(&self, cx: &mut Context<Self>, f: impl FnOnce(&mut Currency)) { self.p.filter.update(cx, |x, cx| x.edit_currency(cx, f)) }
    fn go(&self, l: &Line, cx: &mut Context<Self>) {
        let to = if l.item { Some(Focus::Item(l.name.clone())) } else { l.cat.map(Focus::Section) };
        self.p.nav.update(cx, |n, cx| match to { Some(at) => n.open(l.kind, at, cx), None => n.go(Tab::Loot, Some(Loot::Priced(l.kind)), cx) });
    }
    /// The chip's choices, then its page and Reset.
    fn menu(&self, l: &Line, e: &MouseDownEvent, cx: &mut Context<Self>) {
        let (me, l, pop) = (cx.entity(), l.clone(), self.p.popups.clone());
        let now = l.cat.map(|x| self.p.filter.read(cx).currency().mode(x));
        self.p.popups.update(cx, |p, cx| p.show("always-menu", e.position, cx, move |_, _| {
            let act = |f: Box<dyn Fn(&mut Always, &mut Context<Always>)>| { let me = me.clone(); on(move |(), _: &mut Window, cx: &mut App| me.update(cx, |this, cx| f(this, cx))) };
            let mut out: Vec<Entry> = vec![];
            match (&l.is, l.cat) {
                (Is::Section, Some(cat)) => out.extend(MODES.iter().map(|m| { let v = m.value; item(m.label, act(Box::new(move |t, cx| t.edit(cx, |c| edit::set_mode(c, cat, v))))).sign(m.sign).checked(now == Some(v)).into() })),
                (Is::Step, _) => out.extend((0..=5u8).map(|s| { let key = l.key.clone(); item(STEP_NAMES[s as usize], act(Box::new(move |t, cx| t.edit(cx, |c| always::set_step(c, &key, s))))).checked(l.step.unwrap_or(0) == s).into() })),
                _ => {}
            }
            if !out.is_empty() && (l.open || l.mine()) { out.push(Entry::Line) }
            if l.open { let l = l.clone(); out.push(item("Open its page", act(Box::new(move |t, cx| t.go(&l, cx)))).sign('\u{f35d}').into()) }
            if l.mine() { let l = l.clone(); out.push(item("Reset", act(Box::new(move |t, cx| t.edit(cx, |c| always::reset(c, &l))))).sign('\u{f0e2}').into()) }
            menu(&pop, out)
        }));
    }
    fn unfold(&mut self, l: &Line, window: &mut Window, cx: &mut Context<Self>) {
        let Some(cat) = l.cat else { return };
        self.open = if self.open.as_ref().is_some_and(|o| o.0 == l.key) { None } else { Some((l.key.clone(), priced::section(&self.p, cat, window, cx))) };
        cx.notify();
    }
    fn picture(&self, art: &str, cx: &App) -> AnyElement {
        let file = if art == "Gold" { Some("/images/gold.png".into()) } else { self.p.filter.read(cx).icon(art) };
        div().flex_none().size(px(18.)).flex().items_center().justify_center().map(|d| match file { Some(i) => d.child(item_picture(&i, 18.)), None => d.child(icon('\u{f0c8}', XS).text_color(FAINT)) }).into_any_element()
    }
    fn tab(&self, hidden: bool, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let (n, mine, lit) = (self.lists.count(hidden), self.lists.mine(hidden), self.hidden == hidden);
        let says = format!("{}: {n}{}", if hidden { "Hidden by hand" } else { "Always shown" }, if mine > 0 { format!(", {mine} you set") } else { String::new() });
        div().placed(if hidden { "hidden" } else { "shown" }).flex().items_center().gap(px(5.)).px(px(9.)).py(px(2.)).border_1().rounded(px(2.)).bg(PANEL_2).num(XS).cursor_pointer()
            .border_color(if lit { ACCENT } else { LINE }).text_color(if lit { FG } else { DIM })
            .child(icon(if hidden { '\u{f070}' } else { '\u{f06e}' }, XS)).child(n.to_string()).when(mine > 0, |d| d.child(div().text_color(ACCENT).child(format!("· {mine} yours"))))
            .tooltip(tip(says)).on_click(cx.listener(move |this, _, _, cx| { this.hidden = hidden; cx.notify() }))
    }
    fn row(&self, l: &Line, last: bool, cx: &mut Context<Self>) -> AnyElement {
        let f = self.p.filter.read(cx);
        let c = f.currency();
        let id: SharedString = l.id().into();
        let open = self.open.as_ref().is_some_and(|o| o.0 == l.key && l.is == Is::Section);
        let (sign, word) = reason(l.reason);
        let folds = l.is == Is::Section && l.count.is_some();
        let frame = if l.item { f.built.as_ref().and_then(|b| b.rows.iter().find(|r| r.name == l.name)).map_or("currency", frame_of) } else { "" };
        let pops = &self.p.popups;
        let state = match (&l.is, l.cat) {
            (Is::Section, Some(cat)) => { let f = self.p.filter.clone(); state_chip(format!("mode-{id}"), l.name.to_string(), Some(c.mode(cat)), &MODES, c.mode(cat) != cat.mode(), pops, on(move |m: Mode, _, cx: &mut App| f.update(cx, |f, cx| f.edit_currency(cx, |c| edit::set_mode(c, cat, m))))) }
            (Is::Step, _) => { let (f, key) = (self.p.filter.clone(), l.key.clone()); state_chip(format!("step-{id}"), l.name.to_string(), Some(l.step.unwrap_or(0)), &STEPS, false, pops, on(move |s: u8, _, cx: &mut App| f.update(cx, |f, cx| f.edit_currency(cx, |c| always::set_step(c, &key, s))))) }
            _ => match l.step { Some(s) => step_chip(s).tooltip(tip(l.why.clone())).into_any_element(), None => div().into_any_element() },
        };
        let least = l.step.filter(|_| l.is == Is::Section).map(|s| step_chip(s).tooltip(tip(format!("Shows at least {}", STEP_NAMES[s as usize]))));
        let (a, b, d_, e_) = (l.clone(), l.clone(), l.clone(), l.clone());
        let line = div().placed(id.clone()).group(id.clone()).flex().items_center().gap(px(7.)).px(px(9.)).py(px(2.)).min_h(px(24.)).when(!last || open, |d| d.border_b_1().border_color(LINE))
            .child(div().w(px(14.)).flex_none().when(folds, |d| d.child(div().placed("fold").folds(open).reach().text_color(DIM).cursor_pointer().hover(|s| s.text_color(FG)).child(icon(if open { '\u{f078}' } else { '\u{f054}' }, XS)).tooltip(tip(if open { "Fold" } else { "Unfold its rows here" }))
                .on_click(cx.listener(move |this, _, w, cx| this.unfold(&a, w, cx))))))
            .child(div().placed("why").w(px(12.)).flex_none().flex().justify_center().text_color(if l.mine() { ACCENT } else { FAINT }).child(icon(sign, XS)).tooltip(tip(format!("{word}: {}", l.why))))
            .child(self.picture(&l.art, cx))
            .child(div().placed("name").min_w_0().truncate().num(SM).text_color(NAME).child(l.name.to_string())
                .map(|d| if l.item { d.tooltip(name_tip(&self.p.filter, l.name.to_string(), frame, None)) } else { d.tooltip(tip(if l.open { format!("{}. Click to open", l.why) } else { l.why.clone() })) })
                .when(l.open, |d| d.cursor_pointer().hover(|s| s.underline()).on_click(cx.listener(move |this, _, _, cx| this.go(&b, cx)))))
            .child(div().flex_1()).children(l.count.map(|n| div().placed("count").num(XS).text_color(FAINT).child(n.to_string()).tooltip(tip(l.why.clone())))).children(least).child(state)
            .when(l.mine(), |d| d.child(icon_button("reset", '\u{f0e2}', format!("Reset: back to what Strictness and prices say for {}", l.name)).opacity(0.45).group_hover(id, |s| s.opacity(1.)).on_click(cx.listener(move |this, _, _, cx| this.edit(cx, |c| always::reset(c, &d_))))))
            .on_mouse_down(MouseButton::Right, cx.listener(move |this, e: &MouseDownEvent, _, cx| this.menu(&e_, e, cx)));
        let body = self.open.as_ref().filter(|_| open).map(|o| div().border_b_1().border_color(LINE).bg(PANEL_2).child(o.1.clone()));
        div().flex().flex_col().child(line).children(body).into_any_element()
    }
}
fn step_chip(s: u8) -> gpui::Stateful<gpui::Div> { div().placed("step").num(XS).px(px(6.)).rounded(px(2.)).bg(STEP_CSS[s as usize]).text_color(if s >= 3 { c_(0x140f08) } else { c_(0xefe4cc) }).child(STEP_NAMES[s as usize]) }
fn c_(hex: u32) -> gpui::Rgba { c(hex) }
impl Render for Always {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let lists = self.lists.clone();
        let q = self.find.read(cx).text().to_string();
        let pages = always::by_page(if self.hidden { &lists.hidden } else { &lists.shown }, self.only, &q);
        // The row for steps ignores the search: its button means all of them.
        let steps = if self.hidden { &[][..] } else { &lists.steps[..] };
        let wide = self.open.as_ref().is_some_and(|o| pages.iter().any(|p| p.2.iter().any(|l| l.is == Is::Section && l.key == o.0)));
        let none = (pages.is_empty() && steps.is_empty()).then(|| empty(if !q.trim().is_empty() || self.only { "Nothing here matches." } else if self.hidden { "Nothing is hidden by hand." } else { "Nothing always shows." }));
        let groups: Vec<AnyElement> = pages.iter().map(|(kind, art, rows)| {
            let n = rows.len();
            div().flex().flex_none().flex_col().border_1().border_color(LINE).rounded(px(2.)).bg(PANEL)
                .child(div().flex().items_center().gap(px(6.)).px(px(9.)).py(px(3.)).border_b_1().border_color(LINE).num(XS).text_color(ACCENT).when(*kind != Kind::Special, |d| d.child(self.picture(art, cx)))
                    .child(always::page_label(*kind).to_uppercase()).child(div().flex_1()).child(div().text_color(FAINT).child(n.to_string())))
                .children(rows.iter().enumerate().map(|(i, l)| self.row(l, i + 1 == n, cx)).collect::<Vec<_>>()).into_any_element()
        }).collect();
        let only = self.only;
        let custom = (!steps.is_empty()).then(|| {
            let n = steps.len();
            div().placed("steps").group("steps").flex().flex_none().items_center().gap(px(7.)).px(px(9.)).py(px(2.)).min_h(px(24.)).border_1().border_color(LINE).rounded(px(2.)).bg(PANEL)
                .tooltip(tip(steps.iter().map(|r| format!("{}: {}", r.name, r.why)).collect::<Vec<_>>().join("\n")))
                .child(div().w(px(12.)).flex().justify_center().text_color(ACCENT).child(icon('\u{f1de}', XS))).child(div().num(SM).text_color(NAME).child(format!("Custom steps on {n}"))).child(div().flex_1())
                .child(icon_button("reset-steps", '\u{f0e2}', format!("Reset all {n} back to All loot's steps: {}", steps.iter().map(|r| r.name.to_string()).collect::<Vec<_>>().join(", "))).opacity(0.45).group_hover("steps", |s| s.opacity(1.))
                    .on_click(cx.listener(|this, _, _, cx| { let all = this.lists.clone(); this.edit(cx, |c| for l in &all.steps { always::reset(c, l) }) })))
        });
        div().placed("always").size_full().overflow_y_scroll().child(div().flex().flex_col().gap(px(6.)).px(px(10.)).py(px(8.)).when(!wide, |d| d.max_w(px(640.)))
            .child(div().flex().flex_none().items_center().gap(px(8.)).child(div().label(LG).child("Always on")).child(info("info", "Strictness and prices don't decide these: they show (or hide) whatever an item's price says.")).child(div().flex_1())
                .child(div().flex().gap(px(4.)).child(self.tab(false, cx)).child(self.tab(true, cx))))
            .child(div().flex().flex_none().items_center().gap(px(6.)).child(chip("yours", only).border_color(if only { ACCENT } else { NONE }).child(icon('\u{f007}', XS)).child("Yours").tooltip(tip("Only what you set yourself")).on_click(cx.listener(|this, _, _, cx| { this.only = !this.only; cx.notify() })))
                .child(div().flex_1().min_w_0().child(search(&self.find, 0., window, cx))))
            .children(none).children(groups).children(custom))
    }
}
