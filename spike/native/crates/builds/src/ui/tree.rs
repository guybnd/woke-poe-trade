//! A build's passive tree beside its details, in the game's own art, with what it
//! adds over another of its trees (BuildTree.vue, poe2/BuildTreePoe2.vue and
//! tree-canvas.ts). The tree itself is board.rs.
use super::PAD;
use super::bits::{caps, dim, small};
use super::board::{Board, Ring};
use super::levelling::node_tip;
use super::whole::whole_of;
use crate::character::YOURS;
use crate::feature::{Builds, Do, Shown};
use crate::map::{Map, Timeless, Tip};
use crate::open::Open;
use crate::paint::{Kept, SETS};
use crate::passives::{Node, SET_NAMES};
use crate::totals::Group;
use gpui::{AnyElement, App, Context, Div, Entity, IntoElement, Render, Rgba, ScrollHandle, SharedString, Stateful, Window, div, prelude::*, px};
use std::rc::Rc;
use std::sync::Arc;
use woke_feature::Handle;
use woke_ui::parts::bits::{icon_button, keys};
use woke_ui::parts::choose::choose;
use woke_ui::parts::reach::ByKey as _;
use woke_ui::parts::item;
use woke_ui::parts::look::*;
use woke_ui::parts::on;
use woke_ui::parts::passive;
use woke_ui::parts::popup::Popups;
use woke_ui::parts::search::search;
use woke_ui::parts::states::{chip_button, empty_with, sign};
use woke_ui::places::Placed as _;
use woke_ui::text_input::{Field, FieldEvent};
use woke_ui::widgets::{button, tip};

/// The tip that you can have it drawn over the game's own tree.
pub(super) const DRAWN_TIP: &str = "tree-overlay";

pub struct TreeView {
    feature: Handle<Builds>,
    poe2: bool,
    popups: Entity<Popups>,
    pick: Pick,
    held: Option<u8>,
    side: bool,
    query: Entity<Field>,
    /// Of the total under the mouse.
    row: Option<(usize, Vec<u64>)>,
    lit: (String, Vec<u64>),
    totals: ScrollHandle,
    /// What it was made of, and it.
    map: Option<((usize, usize, Option<usize>), Arc<Map>)>,
    timeless: Option<Timeless>,
    board: Entity<Board>,
    /// The next one that's shown is fitted.
    fresh: bool,
}

/// Which trees are shown, by place: two can have one title.
#[derive(Default)]
struct Pick {
    poe2: bool,
    /// Asked for by title, until it's found.
    go: Option<String>,
    /// Against your character's own tree.
    yours: bool,
    at: usize,
    from: Option<usize>,
    changes: bool,
}
impl Pick {
    /// The one that's shown and the one it's compared with: the one picked, else the one before.
    fn of(&mut self, titles: &[&str]) -> (usize, Option<usize>) {
        let own = titles.iter().rposition(|t| self.yours && *t == YOURS);
        if let Some(title) = self.go.take() {
            self.at = titles.iter().position(|t| *t == title).unwrap_or(0);
            self.from = own.filter(|i| *i != self.at);
            self.changes = self.from.is_some();
        }
        // Saving in Path of Building may have dropped some.
        let at = self.at.min(titles.len().saturating_sub(1));
        let before = at.checked_sub(1);
        if self.poe2 { return (at, if self.yours { own.filter(|i| *i != at) } else { before }) }
        (at, if titles.len() < 2 { None } else { self.from.filter(|i| *i != at && *i < titles.len()).or(before).or(Some(1)) })
    }
}

impl TreeView {
    pub fn new(feature: Handle<Builds>, poe2: bool, popups: Entity<Popups>, art: Arc<Kept>, w: &mut Window, cx: &mut Context<Self>) -> TreeView {
        let query = cx.new(|cx| Field::new("Find a stat or passive", w, cx));
        cx.subscribe(&query, |this: &mut Self, _, e, cx| if matches!(e, FieldEvent::Changed) { this.row = None; cx.notify() }).detach();
        let me = cx.weak_entity();
        let zoom = if poe2 { (0.005, 0.5) } else { (0.03, 0.7) };
        let board = cx.new(|cx| Board::new(zoom, false, art, Rc::new(move |d, n, cx| match me.upgrade() { Some(t) => t.read(cx).dress(d, n), None => d.into_any_element() }), cx));
        TreeView {
            feature, poe2, popups, pick: Pick { poe2, ..Pick::default() }, held: None, side: false, query, row: None, lit: Default::default(), totals: ScrollHandle::new(), map: None, timeless: None, board, fresh: true,
        }
    }
    /// Goes to a tree. `yours`: against your character's own.
    pub fn show(&mut self, title: &str, yours: bool, cx: &mut Context<Self>) {
        (self.pick.go, self.pick.yours, self.fresh) = (Some(title.into()), yours, true);
        cx.notify()
    }
    /// The trees there are, the one that's shown and the one it's compared with.
    fn trees(&mut self, s: &Shown, o: &Open) -> (Vec<Arc<woke_pob::parse::Tree>>, usize, Option<usize>) {
        let mut all: Vec<_> = o.trees().into_iter().map(|t| Arc::new(t.clone())).collect();
        if self.pick.yours && let Some(t) = &s.character.tree { all.push(t.clone()) }
        let (at, from) = self.pick.of(&all.iter().map(|t| t.title.as_str()).collect::<Vec<_>>());
        (all, at, from)
    }
    fn dress(&self, d: Stateful<Div>, n: &Arc<Node>) -> AnyElement {
        let Some((_, m)) = &self.map else { return d.into_any_element() };
        match m.tip(n, self.timeless.as_ref()) {
            Tip::Item(i) => item::whole(d, whole_of(&i, self.poe2, None), &self.popups, Vec::new).into_any_element(),
            Tip::Passive { node, note } => d.tooltip(passive::tip(self.poe2, node_tip(&node, note))).into_any_element(),
        }
    }
    /// What's searched for, or behind the total under the mouse.
    fn rings(&self) -> Vec<Ring> {
        let (ink, grow) = if self.poe2 { (gpui::rgb(0x7fd4ff), 2.) } else { (INFO, 3.) };
        self.row.as_ref().map_or(&self.lit.1, |r| &r.1).iter().map(|id| Ring { id: *id, ink, grow, width: 2.5, dashed: false }).collect()
    }
    /// What its passives come to, by kind, and a search through them.
    fn side(&mut self, m: &Arc<Map>, w: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let typed = self.query.read(cx).text().trim().to_lowercase();
        let t = self.timeless.as_ref();
        let all: Vec<_> = m.totals(self.held, t).into_iter().filter(|x| x.fits(&typed)).collect();
        let (found, none) = ((typed.chars().count() >= 2).then_some(self.lit.1.len()), all.is_empty());
        let mut list = div().placed("tree-totals").flex().flex_col().flex_1().min_h_0().mt(px(4.)).overflow_y_scroll().track_scroll(&self.totals);
        for (g, name) in Group::ALL {
            let rows: Vec<_> = all.iter().enumerate().filter(|(_, x)| x.group == g).collect();
            if rows.is_empty() { continue }
            list = list.child(caps(name)).children(rows.into_iter().map(|(i, x)| {
                let ids = x.ids.clone();
                div().placed(("total", i)).flex().flex_none().gap(px(8.)).py(px(2.)).hover(|s| s.bg(LINE_SOFT)).child(div().flex().flex_none().justify_end().w(woke_ui::look::wide(51.)).num(MD).semibold().child(x.amount.clone())).child(div().flex_1().min_w_0().text_color(DIM).child(x.text.clone()))
                    .on_hover(cx.listener(move |this, over: &bool, _, cx| {
                        if *over { this.row = Some((i, ids.clone())) } else if this.row.as_ref().is_some_and(|r| r.0 == i) { this.row = None }
                        cx.notify()
                    }))
            }));
        }
        list = list.children(none.then(|| div().pt(px(8.)).text_color(DIM).child("Nothing in this tree says that."))).children(Some(m.foot(self.held, t)).filter(|f| !f.is_empty()).map(|f| small(f).pt(px(8.))));
        div().placed("tree-side").flex().flex_col().flex_none().w(px(304.)).min_h_0().px(px(PAD)).py(px(8.)).border_l_1().border_color(LINE)
            .child(search(&self.query, 0., w, cx)).children(found.map(|n| dim(format!("{n} {} lit on the tree", if n == 1 { "node" } else { "nodes" })).pt(px(4.)))).child(list).into_any_element()
    }
    fn tools(&mut self, all: &[Arc<woke_pob::parse::Tree>], from: Option<usize>, at: usize, m: &Map, cx: &mut Context<Self>) -> AnyElement {
        let d = &m.diff;
        let count = |c: Rgba, t: String| div().text_color(c).child(t);
        let mut said = div().placed("tree-points").flex().flex_none().num(SM).text_color(DIM).whitespace_nowrap();
        said = if m.comparing { said.child(count(UP, format!("+{}", m.points()))).children((d.removed > 0).then(|| div().flex().child(" · ").child(count(DOWN, format!("-{} respec", d.removed))))) }
            else { said.child(format!("{} {}", m.points(), if m.points() == 1 { "point" } else { "points" })) };
        let sets = m.weapon_points();
        said = said.children((!sets.is_empty()).then(|| div().id("set-points").child(format!(" · {sets}")).tooltip(tip("Weapon set points: each set's passives only count while you hold that set")))).children((d.added_asc > 0).then(|| format!(" · {} ascendancy", d.added_asc)));
        let me = cx.entity();
        // PoE 2's says what it adds to the one before by itself.
        let changes = from.filter(|_| !self.poe2).map(|f| {
            let (on_tick, on_pick) = (me.clone(), me.clone());
            let picks: Vec<(usize, SharedString)> = all.iter().enumerate().filter(|(i, _)| *i != at).map(|(i, t)| (i, t.title.clone().into())).collect();
            div().placed("tree-changes").flex().flex_none().items_center().gap(px(6.)).body(SM).text_color(DIM)
                .child(div().placed("changes").flex().items_center().gap(px(6.)).cursor_pointer().reach_row().hover(|s| s.text_color(FG)).child(tick_box(self.pick.changes, SM)).child("Changes from")
                    .on_click(move |_, _, cx| on_tick.update(cx, |t, cx| { t.pick.changes = !t.pick.changes; cx.notify() })))
                .child(div().id("from").max_w(px(160.)).child(choose("tree-from", &f, picks, &self.popups, on(move |v: usize, _: &mut Window, cx: &mut App| on_pick.update(cx, |t, cx| { (t.pick.from, t.pick.changes) = (Some(v), true); cx.notify() })))).tooltip(tip("Tree to compare against")))
        });
        let side = self.side;
        div().flex().flex_none().items_center().gap(px(12.)).ml_auto().child(said).children(changes)
            .child(button("totals").placed("totals").gap(px(5.)).when(side, |d| d.text_color(c(0xfff3d6))).child(icon('\u{f03a}', XS)).child("Totals").on_click(cx.listener(|this, _, _, cx| { this.side = !this.side; this.row = None; cx.notify() }))).into_any_element()
    }
}

impl Render for TreeView {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let out = div().placed("tree").flex().flex_col().size_full().min_w_0().min_h_0().body(MD);
        let head = |web: Option<String>, cx: &mut Context<Self>| div().flex().flex_none().items_center().gap(px(2.)).h(px(32.)).pl(px(PAD)).pr(px(8.)).border_b_1().border_color(LINE).child(div().min_w_0().truncate().label(LG).text_color(GOLD).child("Passive tree")).child(div().flex_1())
            .child(icon_button("tree-fit", '\u{f78c}', "Fit the build (or double-click the tree)").on_click(cx.listener(|this, _, _, cx| this.board.update(cx, |b, cx| b.fit(cx)))))
            .children(web.map(|u| icon_button("tree-web", '\u{f35d}', "Open on the website").on_click(move |_, _, cx| woke_ui::open_link(&u, cx))))
            .child(icon_button("tree-close", '\u{f00d}', "Close").on_click(cx.listener(|_, _, _, cx| cx.emit(Closed))));
        let Some(s) = self.feature.state().filter(|s| s.poe2 == self.poe2) else { return out };
        let Some(o) = s.open().cloned() else { return out };
        let Some(p) = s.passives.clone() else {
            let say = match &s.no_passives { Some(e) => empty_with(Some(sign('\u{f071}')), format!("The passive tree didn't load: {e}"), vec![]), None => empty_with(Some(sign('\u{f110}')), "Loading…", vec![]) };
            return out.child(head(None, cx)).child(say)
        };
        let (all, at, from) = self.trees(&s, &o);
        let Some(shown) = all.get(at) else { return out.child(head(None, cx)).child(empty_with(Some(sign('\u{f542}')), "This build has no passive tree.", vec![])) };
        let against = from.filter(|_| self.poe2 || self.pick.changes);
        let mine = s.character.tree.as_ref().map_or(0, |t| Arc::as_ptr(t) as usize);
        let key = (Arc::as_ptr(&o) as usize ^ mine.rotate_left(7), at, against);
        if self.map.as_ref().is_none_or(|m| m.0 != key) {
            let m = Arc::new(Map::new(&p, shown, against.map(|i| &*all[i]), &o.d.summary.class_name));
            // Another tree is fitted; switching its changes on isn't another.
            if self.map.as_ref().is_some_and(|x| x.0.1 != at || x.1.title != m.title) { self.fresh = true }
            if !m.sets.contains(&self.held.unwrap_or(0)) { self.held = m.sets.first().copied() }
            if !m.ask.is_null() { self.feature.act(Do::Timeless(m.ask.clone())) }
            (self.row, self.timeless, self.lit) = (None, None, Default::default());
            let (fresh, held) = (std::mem::take(&mut self.fresh), self.held);
            self.board.update(cx, |b, cx| { b.let_go(cx); if fresh { b.refit() } b.show(m.clone(), m.area(), held, cx) });
            self.map = Some((key, m));
        }
        let m = self.map.as_ref().expect("just made").1.clone();
        if let Some(t) = s.timeless.as_ref().filter(|t| t.0 == m.ask) && self.timeless.is_none() {
            // The search reads the passives as the jewel has them: it's made anew below.
            (self.timeless, self.lit) = (Some(m.timeless(&t.1)), Default::default());
        }
        let typed = if self.side { self.query.read(cx).text().trim().to_string() } else { String::new() };
        if typed != self.lit.0 { self.lit = (typed.clone(), if typed.chars().count() < 2 { vec![] } else { m.find(&typed, self.timeless.as_ref()) }) }
        let chips = all.iter().enumerate().map(|(i, t)| {
            chip_button(("tree-pick", i), i == at).max_w_full().child(t.title.clone()).on_click(cx.listener(move |this, _, _, cx| { this.pick.at = i; cx.notify() }))
        }).collect::<Vec<_>>();
        let sets = (!m.sets.is_empty()).then(|| div().placed("weapon-sets").flex().flex_wrap().items_center().gap(px(4.)).children(m.sets.iter().map(|&n| {
            chip_button(("weapon-set", usize::from(n)), self.held == Some(n)).child(div().size(px(7.)).rounded_full().bg(gpui::rgb(SETS[usize::from(n) - 1]))).child(format!("Weapon set {}", SET_NAMES[usize::from(n) - 1])).on_click(cx.listener(move |this, _, _, cx| { this.held = Some(n); if let Some((_, m)) = this.map.clone() { this.board.update(cx, |b, cx| b.show(m.clone(), m.area(), Some(n), cx)) } cx.notify() }))
        })).tooltip(tip("Weapon set passives only work while you hold that set: the other set's fade, and Totals counts this one")));
        let tools = self.tools(&all, from, at, &m, cx);
        let key = if self.poe2 { None } else { match s.tool.get("treeHotkey") { None => Some("Alt + T".to_string()), Some(k) => k.as_str().map(Into::into) } };
        let news = key.filter(|_| !woke_ui::tips::gone(DRAWN_TIP)).map(|k| div().placed("tree-tip").flex().flex_none().items_center().gap(px(8.)).px(px(PAD)).py(px(4.)).body(SM).text_color(ACCENT).child(icon('\u{f542}', XS))
            .child(div().flex().flex_wrap().flex_1().items_center().gap(px(4.)).child("New: in game, open your passive tree and press").child(keys(&k)).child("to draw the active build's missing points right on it."))
            .child(icon_button("tree-tip-close", '\u{f00d}', "Got it").on_click(cx.listener(|_, _, _, cx| { woke_ui::tips::retire(DRAWN_TIP); cx.notify() }))));
        let side = self.side.then(|| self.side(&m, w, cx));
        let rings = self.rings();
        self.board.update(cx, |b, cx| b.ring(rings, cx));
        out.child(head(m.url.clone(), cx)).children(news).child(div().flex().flex_none().flex_wrap().items_center().gap_x(px(12.)).gap_y(px(4.)).px(px(PAD)).py(px(6.)).child(div().flex().flex_wrap().gap(px(4.)).min_w_0().children(chips)).children(sets).child(tools))
            .children(m.old_note().map(|t| div().placed("tree-old").flex_none().px(px(PAD)).pb(px(4.)).body(SM).text_color(WARN).child(t)))
            .child(div().flex().flex_1().min_h_0().border_t_1().border_color(LINE).child(div().flex_1().min_w_0().h_full().child(self.board.clone())).children(side))
    }
}
/// Its X.
pub struct Closed;
impl gpui::EventEmitter<Closed> for TreeView {}

#[cfg(test)]
mod tests {
    use super::*;
    fn picks(poe2: bool, title: &str, yours: bool) -> Pick { Pick { poe2, go: Some(title.into()), yours, ..Pick::default() } }

    #[test]
    fn two_of_one_title_are_two() {
        let all = ["Maps", "Act 5", "Maps"];
        for poe2 in [false, true] {
            let mut p = picks(poe2, "Maps", false);
            assert_eq!(p.of(&all), (0, if poe2 { None } else { Some(1) }));
            p.at = 2;
            assert_eq!(p.of(&all), (2, Some(1)));
            // The last one is left after a save without it.
            assert_eq!(p.of(&all[..2]), (1, Some(0)));
        }
        let mut p = picks(false, "Act 5", false);
        p.of(&all);
        p.from = Some(2);
        assert_eq!(p.of(&all), (1, Some(2)));
        p.at = 2;
        assert_eq!(p.of(&all), (2, Some(1)));
        assert_eq!(picks(false, "Maps", false).of(&["Maps"]), (0, None));
    }
    #[test]
    fn your_own_is_compared_with_nothing_in_poe2() {
        let all = ["Act 5", "Maps", YOURS];
        let mut p = picks(true, "Maps", true);
        assert_eq!(p.of(&all), (1, Some(2)));
        p.at = 2;
        assert_eq!(p.of(&all), (2, None));
        let mut p = picks(false, "Maps", true);
        assert_eq!((p.of(&all), p.changes), ((1, Some(2)), true));
    }
}
