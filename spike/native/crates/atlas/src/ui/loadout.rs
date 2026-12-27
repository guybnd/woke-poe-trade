//! What a strategy's maps take, what they earned, its regexes, and its tree read out
//! (AtlasLoadout.vue).
use woke_ui::parts::moves::Folds as _;
use super::bits::*;
use super::tree::{primary, whole_picture};
use crate::feature::{Atlas, Do, Shown};
use crate::loadout::{Thread, Total, cap, filtered, totals, warnings};
use crate::model::Model;
use crate::strategies::{Edit, MOST, SLOTS, Set, Strategy, THREAD_TYPES};
use crate::tree::{decode, diff};
use gpui::{AnyElement, App, Context, Div, Entity, EventEmitter, FontWeight, IntoElement, KeyDownEvent, MouseButton, MouseDownEvent, PathBuilder, Render, Rgba, ScrollEvent, ScrollHandle, SharedString, Task, Window, canvas, div, point, prelude::*, px, relative};
use std::collections::BTreeMap;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;
use woke_base::text::trim;
use woke_builds::passives::{Kind, Node};
use woke_builds::paint::Kept;
use woke_feature::Handle;
use woke_regex_library::save::Entry as Regex;
use woke_ui::look::tall;
use woke_ui::parts::bits::{icon_button, info};
use woke_ui::parts::choose::choose;
use woke_ui::parts::entry::{lines_box, whole_box};
use woke_ui::parts::item::{Named, art, names};
use woke_ui::parts::look::*;
use woke_ui::parts::on;
use woke_ui::parts::passive;
use woke_ui::parts::popup::{Entry, Popups, item, open_menu};
use woke_ui::parts::reach::ByKey as _;
use woke_ui::parts::search::search;
use woke_ui::parts::states::{Tone, banner, chip, chip_button, skeleton};
use woke_ui::places::{Placed as _, word};
use woke_ui::text_input::{Field, FieldEvent, well};
use woke_ui::widgets::{button, tip};

const COPIED: Duration = Duration::from_millis(1200);
const NO_PRICE: &str = "No poe.ninja price yet: it lists Threads once the league has some";

/// What the window does for it.
pub enum Did { /** Hides the tree, or shows it. */ Tree(bool), /** The mouse is on something these passives give. */ On(Vec<u64>), /** The tree goes to one. */ Look(u64) }
/// Read out of the tree's link.
struct Tree { url: String, of: Option<Arc<Model>>, error: Option<String>, taken: Vec<u64>, notables: usize, unknown: usize, totals: Vec<(String, Vec<Total>)> }

pub struct Loadout {
    feature: Handle<Atlas>,
    id: i64,
    popups: Entity<Popups>,
    art: Arc<Kept>,
    editing: bool,
    /// The slot whose type is picked.
    picking: Option<usize>,
    /// A regex is being added: its name, its text.
    adding: Option<(Entity<Field>, Entity<Field>)>,
    compare: Option<i64>,
    query: Entity<Field>,
    copied: Option<(String, Task<()>)>,
    tree: Option<Rc<Tree>>,
    icons: Cut<u64>,
    /// The row or chip under the mouse, and its passives.
    over: Option<(SharedString, Vec<u64>)>,
    scroll: ScrollHandle,
}
impl EventEmitter<Did> for Loadout {}

fn heading(text: &'static str) -> Div { div().flex().flex_none().items_center().gap(px(4.)).pt(px(8.)).pb(px(2.)).label(MD).spaced(0.08).text_color(FAINT).child(div().flex_none().whitespace_nowrap().child(text)) }
fn faint(text: impl Into<SharedString>) -> Div { div().body(SM).text_color(FAINT).child(text.into()) }

impl Loadout {
    pub fn new(feature: Handle<Atlas>, id: i64, popups: Entity<Popups>, art: Arc<Kept>, w: &mut Window, cx: &mut Context<Self>) -> Loadout {
        woke_window::follow(&feature, cx);
        let query = cx.new(|cx| Field::new("Find a stat", w, cx));
        cx.subscribe(&query, |this: &mut Self, _, e, cx| if matches!(e, FieldEvent::Changed) { this.off(cx); cx.notify() }).detach();
        cx.on_release(|this, cx| this.icons.let_go(cx)).detach();
        Loadout { feature, id, popups, art, editing: false, picking: None, adding: None, compare: None, query, copied: None, tree: None, icons: Cut::default(), over: None, scroll: ScrollHandle::new() }
    }
    /// Escape: something open in it first.
    pub fn back_out(&mut self, cx: &mut Context<Self>) -> bool {
        let out = self.picking.take().is_some() || self.adding.take().is_some() || std::mem::take(&mut self.editing);
        if out { cx.notify() }
        out
    }
    fn set(&self, what: Set) { self.feature.act(Do::Edit(Edit::Of(self.id, what))) }
    fn copy(&mut self, text: String, what: &str, cx: &mut Context<Self>) {
        if !woke_ui::copy(text, cx) { return self.feature.act(Do::Say(woke_ui::NOT_COPIED.into())) }
        self.copied = Some((what.into(), cx.spawn(async move |this, cx| { cx.background_executor().timer(COPIED).await; let _ = this.update(cx, |this, cx| { this.copied = None; cx.notify() }); })));
        cx.notify()
    }
    fn is_copied(&self, what: &str) -> bool { self.copied.as_ref().is_some_and(|c| c.0 == what) }
    fn on(&mut self, on: bool, id: &SharedString, ids: &[u64], cx: &mut Context<Self>) {
        if on { self.over = Some((id.clone(), ids.to_vec())); cx.emit(Did::On(ids.to_vec())) } else if self.over.as_ref().is_some_and(|o| o.0 == *id) { self.off(cx) }
    }
    /// A row can go while the mouse is on it: its rings go too.
    fn off(&mut self, cx: &mut Context<Self>) { if self.over.take().is_some() { cx.emit(Did::On(vec![])) } }
    fn read(&mut self, url: &str, m: Option<&Arc<Model>>, cx: &mut Context<Self>) -> Rc<Tree> {
        if let Some(t) = &self.tree && t.url == url && t.of.as_ref().map(Arc::as_ptr) == m.map(Arc::as_ptr) { return t.clone() }
        self.off(cx);
        let (read, error) = if url.is_empty() { (None, None) } else { match decode(url) { Ok(t) => (Some(t), None), Err(e) => (None, Some(e)) } };
        let (taken, picks) = read.map_or_else(Default::default, |t| (t.nodes, t.picks.into_iter().collect::<BTreeMap<_, _>>()));
        let taken: Vec<u64> = taken.into_iter().filter(|id| m.is_none_or(|m| m.start != *id)).collect();
        let node = |id: &u64| m.and_then(|m| m.node(*id));
        let t = Rc::new(Tree {
            url: url.into(), of: m.cloned(), error, notables: taken.iter().filter(|id| node(id).is_some_and(|n| matches!(n.kind, Kind::Notable | Kind::Key))).count(), unknown: if m.is_some() { taken.iter().filter(|id| node(id).is_none()).count() } else { 0 },
            totals: m.map_or(vec![], |m| totals(m, &taken, &picks)), taken,
        });
        self.tree = Some(t.clone());
        t
    }
    fn add_regex(&mut self, cx: &mut Context<Self>) {
        let Some((name, text)) = self.adding.as_ref().map(|(n, t)| (n.read(cx).text().to_string(), t.read(cx).text().to_string())).filter(|a| !trim(&a.1).is_empty()) else { return };
        self.adding = None;
        self.feature.act(Do::AddRegex(self.id, name, text));
        cx.notify()
    }
    fn add_box(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if self.adding.take().is_some() { return cx.notify() }
        let (name, text) = (cx.new(|cx| Field::new("Name, e.g. Map mods", w, cx)), cx.new(|cx| Field::new("\"!ref|mana|ele\"", w, cx)));
        cx.subscribe(&text, |this: &mut Self, _, e, cx| match e { FieldEvent::Submit => this.add_regex(cx), FieldEvent::Changed => cx.notify(), _ => {} }).detach();
        w.focus(&gpui::Focusable::focus_handle(name.read(cx), cx), cx);
        self.adding = Some((name, text));
        cx.notify()
    }

    // ---- drawing ----

    fn head(&self, s: &Shown, of: &Strategy, tree_open: bool, cx: &mut Context<Self>) -> Div {
        let (editing, copied) = (self.editing, self.is_copied("code"));
        let code = s.code(&[&Strategy { tree: s.library.tree_of(of).into(), ..of.clone() }], "");
        let name = SharedString::from(of.shown().to_string());
        div().flex().flex_none().items_center().gap(px(2.)).h(px(32.)).pl(px(12.)).pr(px(8.)).border_b_1().border_color(LINE)
            .child(div().placed("title").relative().flex_1().min_w_0().truncate().label(LG).text_color(GOLD).children(word(|| name.clone())).child(name.clone()).tooltip(tip(name)))
            .child(icon_button("edit", '\u{f304}', "Edit the name, currency, map device and notes").when(editing, |d| d.text_color(ACCENT)).on_click(cx.listener(|this, _, _, cx| { this.editing = !this.editing; cx.notify() })))
            .child(icon_button("tree-toggle", '\u{f542}', if tree_open { "Hide the tree" } else { "Show the tree" }).when(tree_open, |d| d.text_color(ACCENT)).on_click(cx.listener(move |_, _, _, cx| cx.emit(Did::Tree(!tree_open)))))
            .child(icon_button("copy-code", if copied { '\u{f00c}' } else { '\u{f14d}' }, if copied { "Copied" } else { "Copy a strategy code to share or back up" }).on_click(cx.listener(move |this, _, _, cx| this.copy(code.clone(), "code", cx))))
    }
    fn threads(&self, s: &Shown, of: &Strategy, t: &Tree, cx: &mut Context<Self>) -> Div {
        let (cap, one) = cap(t.of.as_deref(), &t.taken);
        let slots = if one { 1 } else { SLOTS };
        let right = div().ml_auto().spaced(0.).text_color(DIM);
        let mut out = div().flex().flex_col().flex_none().gap(px(3.)).child(heading("Threads per map").child(if one { right.id("one-type").child(format!("One type, up to {cap}")).tooltip(tip("Unwavering Vision: one type, up to 10")) } else { right.num(MD).id("slots").child(format!("{} of {slots}", of.threads.len())).tooltip(tip("Thread types in the map device")) }));
        let slot = || div().flex().flex_none().items_center().gap(px(7.)).min_h(px(34.)).px(px(6.)).py(px(3.)).border_1().border_color(LINE).rounded(px(2.)).bg(PANEL_2);
        for (i, x) in of.threads.iter().enumerate() {
            let with = |f: &dyn Fn(&mut Thread)| { let mut all = of.threads.clone(); f(&mut all[i]); Do::Edit(Edit::Of(of.id, Set::Threads(all))) };
            let (cost, named) = thread_tip(x, s);
            let name = SharedString::from(format!("{} Thread", x.kind));
            let step = |id: &'static str, sign: char, says: &'static str, to: u32| { let off = to < 1 || to > cap; let does = with(&|t| t.count = to.clamp(1, cap)); let f = self.feature.clone();
                div().placed(id).flex().items_center().justify_center().size(px(20.)).text_color(DIM).child(icon(sign, XS)).when(off, |d| d.opacity(0.35)).when(!off, |d| d.cursor_pointer().reach().hover(|s| s.text_color(FG)).on_click(move |_, _, _| f.act(does.clone()))).tooltip(tip(says)) };
            let (more, fewer) = (with(&|t| t.count = (t.count + 1).clamp(1, cap)), with(&|t| t.count = t.count.saturating_sub(1).clamp(1, cap)));
            let (feature, wheel) = (self.feature.clone(), ("atlas-thread", of.id, i));
            let (picking, group) = (self.picking == Some(i), SharedString::from(format!("slot-{i}")));
            out = out.child(slot().placed(("slot", i)).group(group.clone())
                .child(div().placed("type").flex_none().rounded(px(2.)).border_1().border_color(if picking { ACCENT } else { gpui::rgba(0).into() }).cursor_pointer().reach_row().hover(|s| s.border_color(ACCENT)).child(edged(&x.kind, 26.)).tooltip(tip("Pick another type")).on_click(cx.listener(move |this, _, _, cx| { this.picking = (this.picking != Some(i)).then_some(i); cx.notify() })))
                .child(names(div().placed("thread").relative().flex_1().min_w_0().truncate().children(word(|| name.clone())).child(name), named, &self.popups, Vec::new))
                .child(div().id("count").flex().flex_none().items_center().border_1().border_color(LINE_STRONG).rounded(px(2.)).on_scroll(move |e: &ScrollEvent, _, cx| if let Some(up) = woke_ui::text_input::wheel::notch(wheel, e, cx) { feature.act(if up { more.clone() } else { fewer.clone() }) })
                    .child(step("fewer", '\u{f068}', "One fewer", x.count.saturating_sub(1)))
                    .child(div().min_w(px(22.)).border_l_1().border_r_1().border_color(LINE).text_center().num(MD).font_weight(FontWeight::SEMIBOLD).text_color(if x.count > cap { DOWN } else { FG }).child(x.count.to_string()))
                    .child(step("more", '+', "One more", x.count + 1)))
                .child(div().id("cost").flex().flex_none().justify_end().min_w(px(56.)).map(|d| match cost { Some(c) => d.child(price(c, &s.rates, MD)), None => d.num(MD).text_color(FAINT).child("—").tooltip(tip(NO_PRICE)) }))
                .child(div().placed("drop").flex_none().flex().items_center().justify_center().size(px(20.)).rounded(px(2.)).text_color(DIM).cursor_pointer().reach_in(group).hover(|s| s.text_color(FG)).child(icon('\u{f00d}', XS)).tooltip(tip("Take this slot out")).on_click(cx.listener(move |this, _, _, cx| { this.picking = None; this.feature.act(Do::DropThread(this.id, i)); cx.notify() }))));
            if picking { out = out.child(self.types(of, i, cx)) }
        }
        if of.threads.len() < slots {
            let first = THREAD_TYPES.iter().find(|k| of.threads.iter().all(|t| t.kind != **k));
            let next = Set::Threads(of.threads.iter().cloned().chain(first.map(|k| Thread { kind: k.to_string(), count: cap.min(MOST) })).collect());
            out = out.child(slot().placed("add-thread").justify_center().border_dashed().body(SM).text_color(FAINT).cursor_pointer().reach_row().hover(|s| s.text_color(FG)).child(icon('+', XS)).child("Add a Thread").on_click(cx.listener(move |this, _, _, _| this.set(next.clone()))))
        } else if one {
            out = out.child(slot().id("locked").justify_center().border_dashed().body(SM).text_color(FAINT).child("Locked by Unwavering Vision").tooltip(tip("Unwavering Vision allows one type")))
        }
        out.children(warnings(t.of.as_deref(), &t.taken, &of.threads).into_iter().map(|t| div().flex().items_center().gap(px(4.)).body(SM).text_color(DOWN).child(icon('\u{f071}', XS)).child(t)))
    }
    /// Every type; those other slots have are faded.
    fn types(&self, of: &Strategy, i: usize, cx: &mut Context<Self>) -> Div {
        let now = &of.threads[i].kind;
        let row = |r: usize| div().flex().gap(px(4.)).children(THREAD_TYPES[r * 5..r * 5 + 5].iter().enumerate().map(|(j, k)| {
            let (lit, used) = (k == now, k != now && of.threads.iter().any(|t| t.kind == *k));
            let mut next = of.threads.clone();
            next[i].kind = k.to_string();
            div().placed(("pick-type", r * 5 + j)).flex().flex_col().flex_1().min_w_0().items_center().gap(px(2.)).py(px(3.)).rounded(px(2.)).body(XS).text_color(if lit { ACCENT } else { DIM }).when(lit, |d| d.bg(PANEL_2)).when(used, |d| d.opacity(0.4))
                .when(!used, |d| d.cursor_pointer().reach_row().hover(|s| s.bg(LINE_SOFT).text_color(FG)).on_click(cx.listener(move |this, _, _, cx| { this.picking = None; this.set(Set::Threads(next.clone())); cx.notify() })))
                .child(edged(k, 26.)).child(div().max_w_full().truncate().child(*k)).tooltip(tip(if used { format!("{k}: already in another slot") } else { format!("{k} Thread") }))
        }));
        div().flex().flex_col().flex_none().gap(px(4.)).p(px(6.)).border_1().border_color(LINE_STRONG).rounded(px(2.)).bg(PANEL_SOLID).child(row(0)).child(row(1))
    }
    fn currency(&self, s: &Shown, of: &Strategy, w: &mut Window, cx: &mut Context<Self>) -> Div {
        let total = map_cost(of, s).map(|c| div().id("map-cost").ml_auto().child(price(c, &s.rates, SM).text_color(ACCENT)).tooltip(tip("What a map costs: its Threads and currency")));
        let out = div().flex().flex_col().flex_none().gap(px(3.)).child(heading("Currency per map").children(total));
        if self.editing { return out.child(self.lines("costs", &of.costs, "One per line: 1x Orb of Alchemy, 1x Vaal Orb…", Set::Costs, w, cx)) }
        let lines = cost_lines(&of.costs, s);
        if lines.is_empty() { return out.child(div().placed("no-costs").text_color(FAINT).cursor_pointer().reach().hover(|s| s.text_color(FG)).child("None yet. Add what each map takes.").on_click(cx.listener(|this, _, _, cx| { this.editing = true; cx.notify() }))) }
        out.children(lines.into_iter().enumerate().map(|(i, l)| {
            let row = div().placed(("cost-line", i)).flex().items_center().gap(px(8.)).min_w_0().child(art(&l.named, 18., '\u{f51e}')).child(div().flex_none().num(MD).text_color(DIM).child(format!("{}×", l.count)))
                .child(div().relative().flex_1().min_w_0().truncate().children(word(|| l.name.clone())).child(l.name.clone())).child(match l.chaos { Some(c) => price(c, &s.rates, MD).text_color(DIM), None => div().num(MD).text_color(FAINT).child("—") });
            names(row, if l.known { l.named } else { l.named.note("No poe.ninja match") }, &self.popups, Vec::new)
        }))
    }
    fn lines(&self, id: &str, now: &str, like: &'static str, set: fn(String) -> Set, w: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let (feature, of) = (self.feature.clone(), self.id);
        lines_box(format!("atlas-{id}-{of}"), now, like, on(move |t: String, _: &mut Window, _: &mut App| feature.act(Do::Edit(Edit::Of(of, set(t))))), w, cx).into_any_element()
    }
    fn results(&self, s: &Shown, of: &Strategy) -> Div {
        let small = |id: &'static str, says: String| chip(false).placed(id).gap(px(1.)).tooltip(tip(says));
        let slash = |t: String| div().text_color(FAINT).child(t);
        // Too wide for the heading's line, all of it goes under that.
        let mut right = div().ml_auto().flex().flex_none().max_w_full().flex_wrap().justify_end().items_center().gap(px(4.));
        right = match s.earned.get(&of.name).filter(|e| e.per_hour.is_some() || e.per_map.is_some()) {
            Some(e) => right.children(e.per_hour.map(|c| small("per-hour", "Per hour".into()).child(price(c, &s.rates, MD).text_color(if c >= 0. { UP } else { DOWN })).child(slash("/h".into()))))
                .children(e.per_map.map(|c| small("per-run", format!("Per {}", unit(e.maps, e.fights))).child(price(c, &s.rates, MD)).child(slash(format!("/{}", unit(e.maps, e.fights))))))
                .child(small("run-count", format!("From {} Net worth {} named \"{}\"", e.runs, if e.runs == 1 { "run" } else { "runs" }, of.shown())).child(div().num(MD).child(counted(e.maps, e.fights))))
                .children(s.worth_on.then(|| div().placed("runs").flex_none().rounded(px(2.)).cursor_pointer().reach().hover(|s| s.bg(PANEL_2)).child(art(&Named::new("Mirror of Kalandra"), 16., '\u{f24e}')).tooltip(tip("Open Net worth's runs (By strategy groups them by name)")).on_click(act(&self.feature, Do::ShowRuns)))),
            None => right.child(small("no-runs", "No runs yet".into()).child(slash("– /h".into()))).child(info("results-info", &format!("Net worth runs named **{}** show here: per hour, per map and how many maps. Name a run as the strategy when you start it.", of.shown()))),
        };
        heading("Your results").placed("results").map(|d| div().flex().flex_none().child(d.w_full().flex_wrap().child(right)))
    }
    fn regexes(&self, s: &Shown, of: &Strategy, w: &mut Window, cx: &mut Context<Self>) -> Div {
        let folder = of.regexes.split('/').collect::<Vec<_>>().join(" › ");
        let right = div().ml_auto().flex().min_w_0().items_center().gap(px(4.));
        let right = if s.regexes_on {
            right.child(chip_button("regex-folder", false).max_w(px(176.)).child(icon('\u{f07c}', XS)).child(div().min_w_0().truncate().child(folder.clone())).tooltip(tip(format!("Open {folder} in the Regex library"))).on_click(act(&self.feature, Do::ShowRegexes(of.id))))
                .child(icon_button("add-regex", '+', "Add a regex").on_click(cx.listener(|this, _, w, cx| this.add_box(w, cx))))
        } else { right.child(button("library-on").reach().h(tall(22.)).child("Turn on Regex library").tooltip(tip("Keeps this strategy's regexes in the Regex library, under its own folder")).on_click(act(&self.feature, Do::RegexLibrary))) };
        let all = s.regexes_of(of.id);
        let mut out = div().flex().flex_col().flex_none().gap(px(3.)).child(heading("Regex").child(right)).children(all.iter().enumerate().map(|(i, r)| self.regex(i, r, cx)));
        if let Some((name, text)) = &self.adding {
            let line = |f: &Entity<Field>, w: &Window, cx: &App| well(f.read(cx).is_focused(w)).flex().flex_1().min_w_0().items_center().h(tall(24.)).px(px(8.)).child(div().flex_1().min_w_0().child(f.clone()));
            let off = trim(text.read(cx).text()).is_empty();
            out = out.child(div().placed("new-regex").flex().flex_col().gap(px(4.)).child(div().flex().child(line(name, w, cx))).child(div().flex().gap(px(4.)).child(line(text, w, cx).num(SM)).child(primary("regex-go").h(tall(24.)).when(off, |d| d.opacity(0.5).cursor_default()).child("Add").on_click(cx.listener(|this, _, _, cx| this.add_regex(cx))))))
        } else if s.regexes_on && all.is_empty() { out = out.child(faint("None yet.")) }
        out
    }
    fn regex(&self, i: usize, r: &Regex, cx: &mut Context<Self>) -> AnyElement {
        let name = SharedString::from(if r.name.is_empty() { "Regex".to_string() } else { r.name.clone() });
        let (text, of, copied) = (r.text.clone(), r.clone(), self.is_copied(&r.text));
        let row = div().placed(("regex", i)).flex().items_center().gap(px(4.)).min_w_0()
            .child(div().id("regex-name").flex_none().w(relative(0.34)).truncate().child(name.clone()).tooltip(tip(name)))
            .child(div().id("regex-text").flex_1().min_w_0().truncate().num(SM).text_color(DIM).child(text.clone()).tooltip(tip(text.clone())))
            .child(div().placed("regex-copy").flex_none().size(px(20.)).flex().items_center().justify_center().rounded(px(2.)).text_color(if copied { UP } else { DIM }).cursor_pointer().reach().hover(|s| s.bg(PANEL_2)).child(if copied { icon('\u{f00c}', XS) } else { outline_icon('\u{f0c5}', XS) }).tooltip(tip(if copied { "Copied" } else { "Copy" })).on_click(cx.listener({ let t = text.clone(); move |this, _, _, cx| this.copy(t.clone(), &t, cx) })))
            .child(icon_button("regex-search", '\u{f002}', "Type it into the in-game search box").on_click(act(&self.feature, Do::Search(text))));
        // One from before the library is the strategy's own: there is nothing to remove there.
        if r.window == 0 { return row.into_any_element() }
        row.on_mouse_down(MouseButton::Right, cx.listener(move |this, e: &MouseDownEvent, _, cx| {
            cx.stop_propagation();
            let (me, f, g, of, text) = (cx.weak_entity(), this.feature.clone(), this.feature.clone(), of.clone(), of.text.clone());
            let find = text.clone();
            open_menu("atlas-regex", vec![
                item("Copy", on(move |(), _: &mut Window, cx: &mut App| { let _ = me.update(cx, |this, cx| this.copy(text.clone(), &text, cx)); })).sign('\u{f0c5}').into(),
                item("Search with it", on(move |(), _: &mut Window, _: &mut App| f.act(Do::Search(find.clone())))).sign('\u{f002}').into(), Entry::Line,
                item("Remove", on(move |(), _: &mut Window, _: &mut App| g.act(Do::RemoveRegex(of.clone())))).sign('\u{f1f8}').ink(DOWN).into(),
            ], e.position, &this.popups, cx)
        })).into_any_element()
    }
    fn totals(&mut self, s: &Shown, of: &Strategy, t: &Tree, w: &mut Window, cx: &mut Context<Self>) -> Div {
        let folded = s.library.totals_folded;
        let fold = act(&self.feature, Do::Edit(Edit::FoldTotals(!folded)));
        let count = (t.of.is_some() && t.error.is_none() && !t.url.is_empty()).then(|| div().ml_auto().num(MD).text_color(DIM).child(format!("{} points · {} notables", t.taken.len(), t.notables)));
        let mut out = div().flex().flex_col().flex_none().gap(px(3.)).child(div().placed("totals-fold").folds(!folded).flex().items_center().gap(px(6.)).pt(px(8.)).pb(px(2.)).label(MD).spaced(0.08).text_color(FAINT).cursor_pointer().reach_row().hover(|s| s.text_color(FG)).child(icon(if folded { '\u{f054}' } else { '\u{f078}' }, px(9.))).child("Tree totals").children(count).tooltip(tip("What the taken passives add up to")).on_click(fold));
        if t.url.is_empty() {
            out = out.child(div().flex().flex_wrap().text_color(FAINT).child("Nothing taken yet.\u{a0}").child(div().placed("open-tree").text_color(ACCENT).cursor_pointer().reach().hover(|s| s.text_color(GOLD_HI)).child("Open the tree").on_click(cx.listener(|_, _, _, cx| cx.emit(Did::Tree(true))))).child("\u{a0}and click passives,").child("or paste a link:"))
        }
        if self.editing || t.url.is_empty() {
            let (feature, id) = (self.feature.clone(), self.id);
            return out.child(whole_box(format!("atlas-link-{id}"), &of.tree, "Atlas tree link (pathofexile.com, poeplanner, poeatlasplanner)", 344., on(move |u: String, _: &mut Window, _: &mut App| feature.act(Do::Edit(Edit::Of(id, Set::Tree(u))))), w, cx).w_full())
        }
        if t.error.is_some() || folded { return out }
        if t.of.is_none() { return if s.no_tree.is_some() { out } else { out.child(skeleton("atlas-totals", 3)) } }
        if t.totals.len() > 1 { out = out.child(search(&self.query, 0., w, cx)) }
        let typed = trim(self.query.read(cx).text()).to_string();
        let shown = filtered(&t.totals, if t.totals.len() > 1 { &typed } else { "" });
        if shown.is_empty() { out = out.child(faint(if typed.is_empty() { "Nothing taken yet." } else { "No taken passive says that." })) }
        out.children(shown.into_iter().map(|(kind, rows)| div().flex().flex_col().py(px(3.)).border_b_1().border_color(LINE_SOFT).child(div().body(SM).text_color(ACCENT).child(short(&kind).to_string())).children(rows.into_iter().map(|r| {
            let (id, ids) = (SharedString::from(format!("total-{kind}-{}", r.text)), r.ids);
            div().placed(id.clone()).px(px(4.)).py(px(1.)).rounded(px(2.)).body(MD).line_height(relative(1.35)).text_color(DIM).hover(|s| s.bg(LINE_SOFT).text_color(FG)).child(r.text).on_hover(cx.listener(move |this, on: &bool, _, cx| this.on(*on, &id, &ids, cx)))
        })))).children((t.unknown > 0).then(|| faint(format!("{} not in the tree data (an old link, or old data)", t.unknown))))
    }
    /// What another strategy takes that this one doesn't, and the other way round.
    fn compared(&mut self, s: &Shown, of: &Strategy, t: &Tree, cx: &mut Context<Self>) -> Option<Div> {
        let m = t.of.clone().filter(|_| t.error.is_none() && !t.url.is_empty())?;
        let others: Vec<&Strategy> = s.library.all.iter().filter(|o| o.id != of.id && !o.tree.is_empty()).collect();
        if others.is_empty() { return None }
        let all = std::iter::once((None, "Choose a strategy…".into())).chain(others.iter().map(|o| (Some(o.id), o.shown().to_string().into()))).collect();
        let now = self.compare.filter(|id| others.iter().any(|o| o.id == *id));
        let me = cx.weak_entity();
        let out = div().flex().flex_col().flex_none().gap(px(3.)).child(heading("Compare with")).child(choose("atlas-compare", &now, all, &self.popups, on(move |v: Option<i64>, _: &mut Window, cx: &mut App| { let _ = me.update(cx, |this, cx| { this.compare = v; this.off(cx); cx.notify() }); })).w_full());
        let Some(other) = now.and_then(|id| s.library.get(id)) else { return Some(out) };
        let theirs = match decode(&other.tree) { Ok(t) => t.nodes, Err(e) => return Some(out.child(div().text_color(DOWN).child(e))) };
        let (add, gone) = diff(&t.taken, &theirs);
        let named = |ids: Vec<u64>| { let mut l: Vec<Arc<Node>> = ids.iter().filter_map(|id| m.node(*id)).filter(|n| matches!(n.kind, Kind::Notable | Kind::Key)).cloned().collect(); l.sort_by(|a, b| woke_base::text::locale_cmp(&a.name, &b.name)); l };
        let (add, gone) = (named(add), named(gone));
        let art = self.art.clone();
        self.icons.ask(&m, add.iter().chain(&gone).map(|n| n.id), cx, |t| &mut t.icons, move |m, ids| art.with(&m.p, woke_ui::art::fetched, |a| woke_builds::paint::icons(&m.p, a, &ids.iter().filter_map(|id| m.node(*id).cloned()).collect::<Vec<_>>())));
        if add.is_empty() && gone.is_empty() { return Some(out.child(div().text_color(FAINT).child("Same notables."))) }
        let row = |id: &'static str, sign: char, ink: Rgba, all: &[Arc<Node>], says: String, cx: &mut Context<Self>| (!all.is_empty()).then(|| {
            div().flex().flex_wrap().items_center().gap(px(3.)).pt(px(2.)).child(div().placed(id).flex_none().num(MD).text_color(ink).child(format!("{sign}{}", all.len())).tooltip(tip(says))).children(all.iter().map(|n| self.passive(&m, n, ink, cx)).collect::<Vec<_>>())
        });
        let (n, k) = (add.len(), gone.len());
        let add = row("compare-add", '+', UP, &add, format!("Also take: {n} the other strategy has"), cx);
        let gone = row("compare-gone", '−', DOWN, &gone, format!("Refund: {k} the other strategy doesn't take"), cx);
        Some(out.children(add).children(gone))
    }
    /// A passive in its frame: round for a notable, a diamond for a keystone.
    fn passive(&self, m: &Model, n: &Arc<Node>, ink: Rgba, cx: &Context<Self>) -> AnyElement {
        let (id, key) = (n.id, n.kind == Kind::Key);
        let note = m.mechanic.get(&id).map(|k| format!("{k} · ")).unwrap_or_default() + "Click: show on the tree";
        let over = SharedString::from(format!("passive-{id}"));
        let name = SharedString::from(n.name.clone());
        let edge = gpui::rgb(if key { 0xd8b26a } else { 0x9a7c48 });
        let frame = div().relative().flex().flex_none().items_center().justify_center().size(px(16.)).when(!key, |d| d.rounded_full().border_1().border_color(edge).overflow_hidden()).children(self.icons.get(&id).map(|i| whole_picture(i, if key { 11. } else { 14. })))
            .children(key.then(|| canvas(|_, _, _| (), move |b, _, w, _| {
                let (c, r) = (b.center(), b.size.width / 2.);
                let mut p = PathBuilder::stroke(px(1.));
                p.move_to(point(c.x, c.y - r));
                for (x, y) in [(r, px(0.)), (px(0.), r), (-r, px(0.)), (px(0.), -r)] { p.line_to(point(c.x + x, c.y + y)) }
                if let Ok(p) = p.build() { w.paint_path(p, edge) }
            }).absolute().size_full()));
        div().placed(over.clone()).flex().flex_none().max_w_full().items_center().gap(px(4.)).pl(px(2.)).pr(px(6.)).py(px(1.)).border_1().border_color(Rgba { a: 0.6, ..ink }).rounded(px(10.)).bg(CHIP_GROUND).body(SM).cursor_pointer().reach_row().hover(|s| s.bg(PANEL_2))
            .child(frame).child(div().relative().min_w_0().truncate().when(key, |d| d.text_color(ACCENT)).children(word(|| name.clone())).child(name))
            .tooltip(passive::tip(false, node_tip(n, None, note))).on_hover(cx.listener(move |this, on: &bool, _, cx| this.on(*on, &over, &[id], cx))).on_click(cx.listener(move |_, _, _, cx| cx.emit(Did::Look(id)))).into_any_element()
    }
}

impl Render for Loadout {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let out = div().placed("loadout").flex().flex_col().size_full().min_w_0().min_h_0().body(MD);
        let Some(s) = self.feature.state().filter(|s| !s.poe2) else { return out };
        let Some(of) = s.library.get(self.id).cloned() else { return out };
        let url = s.library.tree_of(&of).to_string();
        let t = self.read(&url, s.tree.as_ref(), cx);
        let mut out = out.child(self.head(&s, &of, !s.library.tree_hidden, cx));
        if let Some(e) = &t.error { out = out.child(banner(Tone::Error, format!("This atlas tree link can't be read: {e}"), vec![]).placed("bad-link")) }
        else if let Some(e) = s.no_tree.as_ref().filter(|_| s.tree.is_none()) { out = out.child(banner(Tone::Error, format!("Atlas tree data didn't load: {e}"), vec![button("data-again").reach().child("Try again").on_click(act(&self.feature, Do::Need { again: true })).into_any_element()]).placed("no-data")) }
        let mut page = div().placed("loadout-rows").flex().flex_col().flex_auto().min_h_0().gap(px(1.)).px(px(12.)).pb(px(10.)).overflow_y_scroll().track_scroll(&self.scroll);
        if self.editing {
            let (feature, id) = (self.feature.clone(), self.id);
            page = page.child(heading("Name")).child(whole_box(format!("atlas-name-{id}"), &of.name, "Strategy name", 344., on(move |n: String, _: &mut Window, _: &mut App| feature.act(Do::Edit(Edit::Of(id, Set::Name(n))))), w, cx).w_full().flex_none())
        }
        page = page.child(self.threads(&s, &of, &t, cx)).child(self.currency(&s, &of, w, cx)).child(self.results(&s, &of)).child(self.regexes(&s, &of, w, cx));
        for (title, id, now, like, set, ink) in [("Map device and crafting", "device", &of.device, "Scour, alch, reroll on the regex…", Set::Device as fn(String) -> Set, FG), ("Notes", "notes", &of.notes, "Notes", Set::Notes, DIM)] {
            if self.editing { page = page.child(heading(title)).child(div().flex_none().child(self.lines(id, now, like, set, w, cx))) } else if !trim(now).is_empty() { page = page.child(heading(title)).child(div().placed(id).flex_none().text_color(ink).child(now.clone())) }
        }
        page = page.child(self.totals(&s, &of, &t, w, cx));
        page = page.children(self.compared(&s, &of, &t, cx));
        out.child(page.on_key_down(cx.listener(|this, e: &KeyDownEvent, _, cx| if e.keystroke.key == "escape" && this.back_out(cx) { cx.stop_propagation() })))
    }
}
