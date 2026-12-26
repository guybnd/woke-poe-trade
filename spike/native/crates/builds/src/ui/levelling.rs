//! The Leveling tab: what the next stage changes, the links to socket, and the
//! gems to tick off (NextSection.vue and half of BuildDetail.vue).
use woke_ui::parts::moves::Folds as _;
use super::BuildsWindow;
use super::bits::{caps_row, dim, dots, small};
use super::gems::{How, colours, marks, split};
use super::whole::ink;
use crate::feature::{Do, Shown};
use crate::open::{GemList, Open};
use crate::passives::{Kind, Node};
use gpui::{AnyElement, App, Context, RenderImage, SharedString, Window, div, prelude::*, px};
use serde_json::json;
use std::sync::Arc;
use woke_pob::gems::{Gems, ways_to};
use woke_pob::in_use::{Loadout, real};
use woke_pob::model::{all_links, slot_label};
use woke_ui::parts::choose::segmented_told;
use woke_ui::parts::item::{Named, names};
use woke_ui::parts::look::*;
use woke_ui::parts::passive::{self, Frame, Passive};
use woke_ui::parts::on;
use woke_ui::parts::reach::ByKey as _;
use woke_ui::parts::states::{chip_button, empty_with, sign};
use woke_ui::places::{Placed as _, word};
use woke_ui::widgets::tip;

/// How many of the next tree's passives a line starts with.
const FIRST: usize = 3;

/// A passive's own tooltip.
pub(super) fn node_tip(n: &Node, note: String) -> Passive {
    let frame = match n.kind { Kind::Key => Frame::Keystone, Kind::Notable => Frame::Notable, Kind::Jewel => Frame::Jewel, Kind::Asc | Kind::AscStart => Frame::Ascendancy, _ => Frame::Small };
    Passive { name: n.name.clone().into(), stats: n.stats.clone(), frame, note }
}
fn label(text: &'static str) -> gpui::Div { div().flex_none().w(woke_ui::look::wide(38.)).body(SM).text_color(DIM).child(text) }
fn line() -> gpui::Div { div().flex().flex_none().flex_wrap().items_center().gap_x(px(8.)).gap_y(px(3.)).min_w_0() }

impl BuildsWindow {
    pub(super) fn levelling(&mut self, s: &Shown, o: &Open, l: &Loadout, cx: &mut Context<Self>) -> AnyElement {
        let level = match s.me.level {
            Some(l) => format!("Level {l}{}", s.me.act.filter(|a| *a <= 10).map_or(String::new(), |a| format!(" · Act {a}"))),
            None => "Level unknown: Campaign reads it from Client.txt.".into(),
        };
        let (listed, lists) = (self.gems.unwrap_or(s.tool["levelingView"] == "gems"), !o.gems.is_empty());
        let (one, two) = if s.poe2 { (("Skills", "Each skill with its supports"), ("Uncut gems", "Every gem by the uncut gem that cuts it: click one once you have it")) }
            else { (("Links", "Each link with its gems"), ("Campaign order", "Every gem where the campaign hands it out: click one once you have it")) };
        let me = cx.weak_entity();
        let views = lists.then(|| div().flex().flex_none().pt(px(6.)).child(segmented_told("gem-view", listed, &[(false, one.0, one.1), (true, two.0, two.1)], on(move |v: bool, _: &mut Window, cx: &mut App| {
            let _ = me.update(cx, |this, cx| { this.gems = None; this.feature.act(Do::Set("levelingView", json!(if v { "gems" } else { "skills" }))); cx.notify() });
        }))));
        div().flex().flex_col().flex_none().child(div().placed("your-level").pt(px(4.)).text_color(DIM).child(level)).children(self.next(s, o, cx)).children(views)
            .child(if listed && lists { self.to_get(s, o, cx) } else { self.links(s, o, l, cx) }).into_any_element()
    }
    /// What the build's next stage changes: a line each for the tree, gems and gear.
    fn next(&mut self, s: &Shown, o: &Open, cx: &mut Context<Self>) -> Option<AnyElement> {
        // Folded again for another tree.
        self.all_nodes.take_if(|(rel, title)| *rel != o.rel || o.next.tree.as_ref().is_none_or(|t| t.0 != *title));
        let stage = o.next.title()?.to_string();
        let folded = s.tool["nextFolded"] == true;
        let n = &o.next;
        let count = |t: &[String]| t.len();
        let sum = [
            n.tree.as_ref().and_then(|t| t.1.as_ref()).map(|d| format!("+{} tree", d.added)),
            n.gems.as_ref().map(|(_, a, d)| [(count(a) > 0).then(|| format!("+{}", a.len())), (count(d) > 0).then(|| format!("−{}", d.len())), Some("gems".into())].into_iter().flatten().collect::<Vec<_>>().join(" ")),
            n.gear.as_ref().map(|g| format!("{} {}", g.1.len(), if g.1.len() == 1 { "item" } else { "items" })),
        ].into_iter().flatten().collect::<Vec<_>>().join(" · ");
        let head = div().placed("next").folds(!folded).flex().flex_none().items_center().gap(px(6.)).w_full().min_w_0().py(px(2.)).label(MD).spaced(0.08).text_color(FAINT).cursor_pointer().reach_row().hover(|s| s.text_color(FG))
            .child(icon(if folded { '\u{f054}' } else { '\u{f078}' }, px(9.))).child(div().flex().flex_none().child("Next · ").child(div().text_color(ACCENT).child(stage.clone())))
            .children(folded.then(|| div().ml_auto().min_w_0().truncate().body(SM).text_color(DIM).child(sum))).on_click(cx.listener(move |this, _, _, _| this.feature.act(Do::Set("nextFolded", json!(!folded)))));
        let mut out = div().placed("next-stage").flex().flex_none().flex_col().gap(px(4.)).pt(px(6.)).child(head);
        if folded { return Some(out.into_any_element()) }
        let other = |t: &str| (t != stage).then(|| div().ml_auto().flex_none().body(SM).text_color(FAINT).child(t.to_string()));
        if let Some((title, d)) = &n.tree {
            let to = title.clone();
            let mut row = line().child(label("Tree").placed("next-tree").cursor_pointer().reach_row().hover(|s| s.text_color(FG)).tooltip(tip(format!("Show {title} on the tree"))).on_click(cx.listener(move |this, _, w, cx| this.open_tree(&to, false, w, cx))));
            if let Some(d) = d {
                row = row.child(div().flex().flex_none().num(MD).child(div().text_color(UP).child(format!("+{}", d.added)))
                    .children((d.added_asc > 0).then(|| div().text_color(DIM).child(format!(" · {} asc", d.added_asc)))).children((d.removed > 0).then(|| div().text_color(DOWN).child(format!(" · −{}", d.removed)))));
                // Keystones and ascendancy first: they change how the build plays.
                let mut names: Vec<Arc<Node>> = d.added_names.clone();
                names.sort_by_key(|n| match n.kind { Kind::Key => 0, Kind::Asc => 1, _ => 2 });
                let shown = if self.all_nodes.is_some() { names.len() } else { FIRST.min(names.len()) };
                for (i, n) in names[..shown].iter().enumerate() {
                    let (to, name) = (title.clone(), SharedString::from(n.name.clone()));
                    row = row.child(div().placed(("node", i)).flex().items_center().gap(px(5.)).min_w_0().cursor(woke_ui::cursors::ROW).child(self.passive(n, 20.))
                        .child(div().min_w_0().truncate().when(matches!(n.kind, Kind::Key | Kind::Asc), |d| d.text_color(ACCENT)).children(word(|| name.clone())).child(name))
                        .tooltip(passive::tip(s.poe2, node_tip(n, format!("New at {title}")))).on_click(cx.listener(move |this, _, w, cx| this.open_tree(&to, false, w, cx))));
                }
                self.ask_icons(s, &names, cx);
                let more = names.len() - shown;
                row = row.children((more > 0).then(|| {
                    let of = (o.rel.clone(), title.clone());
                    div().placed("more-nodes").flex_none().body(SM).text_color(DIM).cursor_pointer().reach_row().hover(|s| s.text_color(FG)).child(format!("+{more}")).on_click(cx.listener(move |this, _, _, cx| { this.all_nodes = Some(of.clone()); cx.notify() }))
                }));
            }
            out = out.child(row.children(other(title)));
        }
        if let Some((title, add, drop)) = &n.gems {
            let mut row = line().child(label("Gems"));
            if !add.is_empty() { row = row.child(div().text_color(UP).child("+")).children(add.iter().enumerate().map(|(i, g)| self.gem(s, o, ("gem-new", i), g, How { small: true, ..How::default() }))) }
            if !drop.is_empty() { row = row.child(div().text_color(DOWN).child("−")).children(drop.iter().enumerate().map(|(i, g)| self.gem(s, o, ("gem-gone", i), g, How { small: true, off: true, ..How::default() }))) }
            out = out.child(row.children(other(title)));
        }
        if let Some((title, all)) = &n.gear {
            let mut row = line().child(label("Gear"));
            for (i, (slot, item)) in all.iter().enumerate() {
                row = row.child(match item {
                    None => div().text_color(DIM).child(format!("no {}", slot_label(slot).to_lowercase())).into_any_element(),
                    Some(it) => {
                        let (art, text) = (self.picture(it, 20.), SharedString::from(it.label().to_string()));
                        let d = div().placed(("next-item", i)).flex().items_center().gap(px(5.)).min_w_0().max_w_full().child(art).child(div().min_w_0().truncate().text_color(ink(Some(it), DIM)).children(word(|| text.clone())).child(text));
                        self.is_item(d, it).into_any_element()
                    }
                });
            }
            out = out.child(row.children(other(title)));
        }
        Some(out.into_any_element())
    }
    fn links(&mut self, s: &Shown, o: &Open, l: &Loadout, cx: &mut Context<Self>) -> AnyElement {
        let set = l.skills.as_ref().map(|x| x.item);
        let title = set.filter(|_| real(&o.d.skill_sets).len() > 1).map_or(String::new(), |x| format!(" · {}", x.title));
        let lit = marks(s);
        let mine = (!s.poe2 && s.character.signed_in && s.character.read.is_some()).then(|| chip_button("gem-marks", lit).ml_auto().child(icon('\u{f007}', px(9.))).child("Mine")
            .tooltip(tip(if lit { "Hide the marks for your character's gems" } else { "Show your level beside gems where yours is lower or missing" })).on_click(cx.listener(move |this, _, _, _| this.feature.act(Do::Set("characterGemMarks", json!(!lit))))));
        let mut out = div().placed("links").flex().flex_col().flex_none().child(caps_row().child(format!("{}{title}", if s.poe2 { "Skills" } else { "Links" })).children(mine));
        let all = set.map_or(vec![], |x| all_links(&x.groups));
        if all.is_empty() { return out.child(empty_with(Some(sign('\u{f3a5}')), "No gem groups in this skill set.", vec![])).into_any_element() }
        for (n, g) in all.into_iter().enumerate() {
            let held = (!g.slot.is_empty()).then(|| l.gear.as_ref()?.item.slots.iter().find(|x| x.slot == g.slot).map(|x| x.item.clone())).flatten();
            let words: SharedString = if g.label.is_empty() { slot_label(&g.slot).to_string() } else { g.label.clone() }.into();
            let place = (!words.is_empty()).then(|| match &held {
                // A dotted line has no part here: a faint one.
                Some(i) => { let d = div().placed("on-item").ml_auto().flex_none().body(SM).text_color(DIM).border_b_1().border_dashed().border_color(FAINT).hover(|s| s.text_color(FG)).child(words); self.is_item(d, i).into_any_element() }
                None => small(words).ml_auto().flex_none().into_any_element(),
            });
            let (skills, supports) = split(g);
            let gem = |this: &Self, kind: &'static str, i: usize, x: &woke_pob::parse::Gem| this.gem(s, o, (kind, i), &x.name, How { level: x.level, quality: x.quality, ..How::default() });
            // PoE 2 has no linked sockets: supports sit in the skill gem.
            let top = (!s.poe2 || place.is_some()).then(|| div().flex().items_center().gap(px(8.)).min_w_0().pb(px(3.)).children((!s.poe2).then(|| dots("dots", &colours(g, s)))).children(place));
            out = out.child(div().id(("link", n)).flex().flex_col().flex_none().pt(px(3.)).pb(px(5.)).border_b_1().border_color(LINE_SOFT).children(top)
                .child(div().flex().flex_wrap().items_center().gap_x(px(10.)).gap_y(px(2.)).min_w_0().text_size(LG).children(skills.into_iter().enumerate().map(|(i, x)| gem(self, "skill", i, x))))
                .when(!supports.is_empty(), |d| d.child(div().flex().flex_wrap().gap_x(px(10.)).gap_y(px(2.)).min_w_0().pt(px(2.)).pl(px(14.)).text_size(LG).children(supports.into_iter().enumerate().map(|(i, x)| gem(self, "support", i, x))))));
        }
        out.into_any_element()
    }
    /// A gem you tick off once you have it.
    #[allow(clippy::too_many_arguments)]
    fn to_tick(&self, s: &Shown, o: &Open, id: (usize, usize), name: &str, level: (String, Option<String>), note: Option<String>, later: bool, end: (Option<&'static str>, Option<AnyElement>), cx: &mut Context<Self>) -> AnyElement {
        let (can, got) = (s.got.is_some(), s.got.as_ref().is_some_and(|g| g.contains(name)));
        let click = format!("Click to mark as {}", if got { "not got yet" } else { "got" });
        let note = if can { Some(note.map_or(click.clone(), |n| format!("{n}\n{click}"))) } else { note };
        let what = name.to_string();
        div().placed(SharedString::from(format!("gem-{}-{}", id.0, id.1))).flex().flex_none().items_center().gap(px(6.)).min_w_0().w_full().py(px(2.)).when(later || got, |d| d.opacity(0.62))
            .child(div().id("level").flex_none().w(woke_ui::look::wide(24.)).text_right().num(SM).text_color(FAINT).child(level.0).when_some(level.1, |d, t| d.tooltip(tip(t))))
            .children(can.then(|| div().placed("tick").flex().flex_none().items_center().justify_center().size(px(12.)).rounded(px(2.)).border_1().map(|d| if got { d.bg(UP).border_color(UP).text_color(gpui::rgb(0x1a1208)).child(icon('\u{f00c}', px(8.))) } else { d.border_color(LINE_STRONG) })))
            .child(self.gem(s, o, "name", name, How { struck: got, note, ..How::default() }).flex_none().max_w(gpui::relative(0.62)))
            .children(end.0.filter(|_| !got).map(|t| div().flex_none().body(SM).text_color(ACCENT).child(t))).children(end.1)
            .when(can, |d| d.cursor_pointer().reach().hover(|s| s.bg(LINE_SOFT)).on_click(cx.listener(move |this, _, _, _| this.feature.act(Do::Got(what.clone()))))).into_any_element()
    }
    fn to_get(&mut self, s: &Shown, o: &Open, cx: &mut Context<Self>) -> AnyElement {
        let names_of = o.gems.names();
        let have = s.got.as_ref().map(|g| div().placed("gems-got").ml_auto().num(MD).text_color(DIM).child(format!("{} / {}", names_of.iter().filter(|n| g.contains(**n)).count(), names_of.len())).tooltip(tip("Gems you have, of this list")));
        let mut out = div().placed("gem-list").flex().flex_col().flex_none().child(caps_row().child(if s.poe2 { "Gems by uncut gem" } else { "Gems by campaign order" }).children(have));
        let rule = |words: AnyElement| div().flex().flex_none().items_center().gap(px(6.)).pt(px(6.)).label(MD).text_color(FAINT).child(words).child(div().flex_1().h(px(1.)).bg(LINE_SOFT));
        match &o.gems {
            GemList::Quests(all) => {
                let mut act = None;
                for (n, q) in all.iter().enumerate() {
                    let now = q.at.as_ref().map(|a| a.0);
                    if act != Some(now) { act = Some(now); out = out.child(rule(now.map_or("Trade or drop".into(), |a| format!("Act {a}")).into_any_element())) }
                    if let Some((_, name)) = &q.at { out = out.child(div().flex_none().pt(px(2.)).body(XS).text_color(ACCENT).child(name.clone())) }
                    for (i, g) in q.gems.iter().enumerate() {
                        let source = Gems::load().find(&g.name).map_or("Not sold in the campaign: buy or drop".into(), |_| ways_to(&g.name, &o.class).join("\n"));
                        let who = match (&q.at, &g.npc) { (None, _) => None, (_, Some(npc)) => Some(format!("Buy · {npc}")), _ => Some(g.giver.as_ref().map_or("Reward".into(), |npc| format!("Reward · {npc}"))) };
                        let end = who.map(|t| div().id("from").ml_auto().min_w_0().truncate().body(SM).text_color(DIM).child(t).tooltip(tip(source.clone())).into_any_element());
                        let mine = s.me.level.unwrap_or(0);
                        let (soon, later) = (s.me.level.is_some() && g.level > mine && g.level <= mine + 6, s.me.level.is_some() && g.level > mine + 6);
                        out = out.child(self.to_tick(s, o, (n, i), &g.name, (g.level.to_string(), None), Some(source), later, (soon.then_some("soon"), end), cx));
                    }
                }
            }
            GemList::Cuts(all) => for (n, c) in all.iter().enumerate() {
                let uncut = c.gems.iter().any(|g| g.1.is_some());
                let title = if uncut { let t = SharedString::from(c.title); names(div().placed(("uncut", n)).children(word(|| t.clone())).child(t), Named::new(c.title), &self.at.popups, Vec::new).into_any_element() } else { c.title.into_any_element() };
                out = out.child(rule(title));
                for (i, (name, level, note)) in c.gems.iter().enumerate() {
                    let says = level.map(|l| format!("An {} of level {l} or higher cuts it", c.title));
                    out = out.child(self.to_tick(s, o, (n, i), name, (level.map_or(String::new(), |l| l.to_string()), says), None, false, (None, note.map(|t| dim(t).ml_auto().min_w_0().truncate().into_any_element())), cx));
                }
            },
        }
        out.into_any_element()
    }
    /// A passive's own picture, in the frame of its kind.
    fn passive(&self, n: &Node, size: f32) -> AnyElement {
        let edge = match n.kind { Kind::Notable | Kind::Jewel => 0xb49a5e, Kind::Key => 0xd8b867, Kind::Asc | Kind::AscStart => 0xc9a45a, _ => 0x4a3d29 };
        div().flex_none().size(px(size)).rounded_full().overflow_hidden().bg(PANEL_2).border_1().border_color(gpui::rgb(edge))
            .children(self.icons.get(&n.id).cloned().flatten().map(|i| gpui::img(i).size_full())).into_any_element()
    }
    /// Their pictures are cut from the tree's own, on another thread.
    fn ask_icons(&mut self, s: &Shown, nodes: &[Arc<Node>], cx: &mut Context<Self>) {
        let new: Vec<_> = nodes.iter().filter(|n| !self.icons.contains_key(&n.id)).cloned().collect();
        let Some(p) = s.passives.clone().filter(|_| !new.is_empty()) else { return };
        self.icons.extend(new.iter().map(|n| (n.id, None)));
        let art = self.art.clone();
        let made = cx.background_executor().spawn(async move { art.with(&p, woke_ui::art::fetched, |art| crate::paint::icons(&p, art, &new)) });
        cx.spawn(async move |this, cx| {
            let made = made.await;
            let _ = this.update(cx, |this, cx| { this.icons.extend(made.into_iter().map(|(id, i)| (id, Some(Arc::new(RenderImage::new(vec![image::Frame::new(i)])))))); cx.notify() });
        }).detach();
        self.free_art(cx)
    }
}
