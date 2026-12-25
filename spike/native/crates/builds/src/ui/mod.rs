//! The builds window, as it was in WidgetPobBuilds.vue: your builds in their
//! folders. The one that's looked at stands beside the list, and its passive
//! tree beside that, in the same window.
mod bits;
mod character;
mod detail;
mod dock;
mod gear;
mod gems;
mod levelling;
mod other;
mod tree;
mod whole;

use crate::feature::{Build, Builds, Do, KIND, Shown};
use futures::StreamExt;
use gpui::{AnyElement, App, Context, Entity, EventEmitter, FocusHandle, Focusable, IntoElement, KeyDownEvent, Render, RenderImage, ScrollHandle, Task, Window, div, prelude::*, px};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;
use woke_feature::Handle;
use woke_pob::item::Item;
use woke_searches::feature::Searches;
use woke_tree::{At as Place, Change, Kind, List};
use woke_ui::parts::bits::{Spot, bare_icon, icon_button};
use woke_ui::parts::item::{self, Named};
use woke_ui::parts::look::*;
use woke_ui::parts::on;
use woke_ui::parts::popup::{Entry, item, menu, opener};
use woke_ui::parts::saved_tree::{self, Host, Line, SavedTree};
use woke_ui::parts::search::search;
use woke_ui::parts::states::{Tone, banner, empty_with, no_match, sign, skeleton};
use woke_ui::places::{Placed as _, word};
use woke_ui::text_input::{Field, FieldEvent, Paste, well};
use woke_ui::widgets::{button, tip, tip_acts};
use woke_window::{At, Beside, Body, Head, Room, Say, Spec, Tall};

pub use dock::BuildIcon;

pub(super) const PAD: f32 = 12.;
const NOTE: Duration = Duration::from_millis(5200);
/// A size of its own, so the list keeps its width when the build is there too.
const DETAIL: f32 = 480.;
/// The tree beside it, before the player gives it another size.
const TREE: f32 = 960.;

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Tab { Levelling, Gear, Filter, Notes, Trades, Character }

pub struct BuildsWindow {
    at: At,
    feature: Handle<Builds>,
    /// Opens a build's saved searches.
    searches: Option<Handle<Searches>>,
    focus: FocusHandle,
    saved: SavedTree,
    filter: Entity<Field>,
    link: Entity<Field>,
    /// A build file's text was pasted: the box shows it on one line, its lines are kept here.
    pasted: Option<(String, String)>,
    importing: bool,
    /// The row clicked last: Shift picks from it.
    selected: Option<i64>,
    scroll: ScrollHandle,
    sort: Spot,
    more: Spot,
    seen: bool,
    /// It was made just now, so the build in use comes up.
    fresh: bool,
    told: u32,
    imported: u32,
    renamed: u32,
    // ---- the build beside the list ----
    tab: Tab,
    /// The list of gems is looked at without that being kept (What's new).
    gems: Option<bool>,
    detail: ScrollHandle,
    /// All the passives of this build's next tree are shown: the build, the tree.
    all_nodes: Option<(String, String)>,
    /// Your notes as typed, until they're saved.
    typed: Option<(String, String, Task<()>)>,
    /// A regex is being added: to this build, its name, its text.
    regex: Option<(String, Entity<Field>, Entity<Field>)>,
    /// What was last asked to be worked out.
    wants: (bool, bool, bool),
    known: HashMap<usize, (Arc<Item>, Arc<whole::Known>)>,
    /// Passives' own pictures; none while they're made.
    icons: HashMap<u64, Option<Arc<RenderImage>>>,
    /// The tree's pictures, for its passives' own ones and the tree view; let go a minute after both.
    art: Arc<crate::paint::Kept>,
    freeing: Option<Task<()>>,
    /// The tree of the build that's looked at, and that build.
    tree: Option<(String, Entity<tree::TreeView>)>,
    /// Show the weapon sets once a build is read.
    sets_next: bool,
}
impl EventEmitter<Say> for BuildsWindow {}
impl Focusable for BuildsWindow { fn focus_handle(&self, _: &App) -> FocusHandle { self.focus.clone() } }

impl BuildsWindow {
    pub fn new(at: At, feature: Handle<Builds>, searches: Option<Handle<Searches>>, w: &mut Window, cx: &mut Context<Self>) -> BuildsWindow {
        let mut rings = feature.watch();
        cx.spawn(async move |this, cx| while rings.next().await.is_some() { if this.update(cx, |this, cx| { this.hear(cx); cx.notify() }).is_err() { break } }).detach();
        let filter = cx.new(|cx| Field::new("Filter by name, class, skill, folder…", w, cx));
        cx.subscribe(&filter, |this, _, e, cx| if matches!(e, FieldEvent::Changed) { this.saved.filtered(); cx.notify() }).detach();
        let link = cx.new(|cx| Field::new("Build link (pobb.in, poe.ninja, maxroll…) or PoB code", w, cx));
        cx.subscribe(&link, |this, _, e, cx| match e { FieldEvent::Submit => this.import(cx), _ => cx.notify() }).detach();
        let saved = SavedTree::new(&at.popups, w, cx);
        let (told, imported, renamed) = feature.state().map_or((0, 0, 0), |s| (s.note.as_ref().map_or(0, |n| n.n), s.imported.0, s.rename.map_or(0, |r| r.0)));
        BuildsWindow {
            at, feature, searches, focus: cx.focus_handle(), saved, filter, link, pasted: None, importing: false, selected: None, scroll: ScrollHandle::new(), sort: Spot::default(), more: Spot::default(),
            seen: false, fresh: true, told, imported, renamed, tab: Tab::Levelling, gems: None, detail: ScrollHandle::new(), all_nodes: None, typed: None, regex: None, wants: Default::default(), known: HashMap::new(), icons: HashMap::new(), art: Arc::default(), freeing: None, tree: None, sets_next: false,
        }
    }
    /// What there is to show, unless you have just gone to the other game.
    pub(super) fn state(&self) -> Option<Arc<Shown>> { self.feature.state().filter(|s| s.poe2 == self.at.poe2) }
    fn hear(&mut self, cx: &mut Context<Self>) {
        let Some(s) = self.state() else { return };
        // One that came in puts its box away.
        if s.imported.0 != self.imported {
            self.imported = s.imported.0;
            if matches!(s.imported.1, Some(Ok(_))) { self.importing = false; self.pasted = None; self.link.update(cx, |f, cx| f.set("", cx)) }
        }
        let Some(note) = s.note.clone().filter(|n| self.seen && n.n != self.told && !n.over_game) else { return };
        self.told = note.n;
        let (n, feature) = (note.n, self.feature.clone());
        cx.emit(Say::Note(note.text.into(), note.undo.then(|| on(move |(), _: &mut Window, _: &mut App| feature.act(Do::Undo(n))))));
        let feature = self.feature.clone();
        cx.spawn(async move |_, cx| { cx.background_executor().timer(NOTE).await; feature.act(Do::NoteOver(n)) }).detach();
    }
    fn import(&mut self, cx: &mut Context<Self>) {
        let text = self.link.read(cx).text().to_string();
        let text = match &self.pasted { Some((shown, whole)) if *shown == text => whole.clone(), _ => text };
        if !text.trim().is_empty() && self.state().is_some_and(|s| !s.importing) { self.feature.act(Do::Import(text)) }
    }
    /// The box keeps to one line, but a build's file is read by its lines.
    fn paste(&mut self, cx: &mut Context<Self>) {
        let Some(whole) = cx.read_from_clipboard().and_then(|c| c.text()).filter(|t| t.trim_start().starts_with('<')) else { return };
        let shown = whole.split_whitespace().collect::<Vec<_>>().join(" ");
        self.link.update(cx, |f, cx| f.set(shown.clone(), cx));
        self.pasted = Some((self.link.read(cx).text().to_string(), whole));
        cx.stop_propagation();
        cx.notify();
    }
    /// A click on a row shows its build; on the one that's shown, puts it away.
    fn toggle(&mut self, id: i64) {
        let Some(s) = self.state() else { return };
        let Some(b) = s.build(id) else { return };
        let rel = b.e.rel_path.clone();
        self.feature.act(Do::Pick(s.picked.as_ref().is_none_or(|p| p.0 != rel).then_some(rel)))
    }
    pub(super) fn says(&self, words: impl Into<gpui::SharedString>, sign: char, cx: &Context<Self>, f: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static) -> woke_ui::parts::popup::Item {
        let me = cx.weak_entity();
        item(words, on(move |(), w: &mut Window, cx: &mut App| { let _ = me.update(cx, |this, cx| f(this, w, cx)); })).sign(sign)
    }
    /// Tells the feature what is on screen, so nothing is worked out for a tab that's shut.
    fn want(&mut self) {
        let open = self.seen && self.state().is_some_and(|s| s.open().is_some());
        let now = (open && self.tab == Tab::Gear, open && self.tab == Tab::Character, open && self.tree.is_some());
        if now != self.wants { self.wants = now; self.feature.act(Do::Want { costs: now.0, character: now.1, tree: now.2 }) }
    }
}

/// "Righteous Fire · Juggernaut · lvl 92".
fn describe(b: &Build) -> String {
    let e = &b.e.summary;
    let class = if e.ascend_class_name.is_empty() { &e.class_name } else { &e.ascend_class_name };
    [e.main_skill.clone(), class.clone(), e.level.map_or(String::new(), |l| format!("lvl {l}"))].into_iter().filter(|t| !t.is_empty()).collect::<Vec<_>>().join(" · ")
}

impl Host for BuildsWindow {
    const ROW: f32 = 44.;
    const BACKSPACE: bool = false;
    fn saved(&mut self) -> &mut SavedTree { &mut self.saved }
    fn list(&self, cx: &App) -> List<'static> { self.state().map_or_else(|| List::new(vec![], Default::default()), |s| s.tree(self.filter.read(cx).text(), self.selected)) }
    fn done(&mut self, all: Vec<Change>, _: &mut Window, cx: &mut Context<Self>) {
        let mut rest = vec![];
        for c in all {
            match c {
                Change::Select(id) => self.selected = id,
                Change::Open(id) => self.toggle(id),
                Change::Copy(_) => {}
                c => { if let Change::Remove(ids) = &c { self.saved.forget(ids) } rest.push(c) }
            }
        }
        if !rest.is_empty() { self.feature.act(Do::Tree(rest)) }
        cx.notify()
    }
    fn line(&mut self, id: i64, _: &mut Window, cx: &mut Context<Self>) -> Line {
        let Some(s) = self.state() else { return Line::default() };
        let Some(b) = s.build(id) else { return Line::default() };
        let (rel, name) = (b.e.rel_path.clone(), gpui::SharedString::from(b.e.name.clone()));
        let (used, pinned, stats) = (s.active() == Some(&rel), s.pinned(&rel), woke_pob::model::stat_line(&b.e.summary.stats));
        let mut inside = vec![];
        if used { inside.push(div().placed("used").flex_none().text_color(UP).child(icon('\u{f058}', XS)).tooltip(tip("In use")).into_any_element()) }
        inside.push(div().placed("name").relative().min_w_0().truncate().children(word(|| name.clone())).child(name).tooltip(tip(rel.clone())).into_any_element());
        if !stats.is_empty() { inside.push(div().id("stats").ml_auto().flex_none().num(XS).text_color(DIM).whitespace_nowrap().child(stats).tooltip(tip("Saved in PoB")).into_any_element()) }
        let small = |id: &'static str, c: char, says: &'static str, key: &'static str, lit: bool| bare_icon(id, c).tooltip(tip_acts(says, vec![], Some(key.into()))).when(lit, |d| d.text_color(ACCENT));
        let to = rel.clone();
        Line {
            inside,
            on_hover: vec![
                small("pin", '\u{f08d}', if pinned { "Unpin" } else { "Pin to top" }, "P", pinned).on_click(cx.listener(move |this, _, _, cx| { cx.stop_propagation(); this.feature.act(Do::Pin(to.clone())) })).into_any_element(),
                small("rename", '\u{f304}', "Rename", "F2", false).on_click(cx.listener(move |this, _, w, cx| { cx.stop_propagation(); saved_tree::act(this, w, cx, |t, l| t.edit(l, Place::Item(id), Kind::Rename)) })).into_any_element(),
                small("remove", '\u{f1f8}', "Remove", "Del", false).on_click(cx.listener(move |this, _, w, cx| { cx.stop_propagation(); this.done(vec![Change::Remove(vec![id])], w, cx) })).into_any_element(),
            ],
            always: vec![icon_button("use", '\u{f058}', if used { "In use" } else { "Use build" }).when(used, |d| d.text_color(ACCENT))
                .on_click(cx.listener(move |this, _, _, cx| { cx.stop_propagation(); if !used { this.feature.act(Do::Use(rel.clone())) } })).into_any_element()],
            active: s.picked_build().is_some_and(|p| p.id == id),
        }
    }
    /// Its main skill, with that gem's picture, its class and its level.
    fn under(&mut self, id: i64, _: &mut Window, _: &mut Context<Self>) -> Option<AnyElement> {
        let s = self.state()?;
        let b = s.build(id)?;
        let skill = &b.e.summary.main_skill;
        let art = (!skill.is_empty()).then(|| item::art(&Named::new(gems::full_name(skill, s.poe2)).kind(Some("SkillGem")), 14., ' '));
        Some(div().flex().items_center().gap(px(4.)).min_w_0().num(XS).text_color(DIM).children(art).child({ let about = describe(b); div().relative().min_w_0().truncate().children(word(|| about.clone())).child(about) }).into_any_element())
    }
    fn item_menu(&mut self, id: i64, group: Vec<i64>, cx: &mut Context<Self>) -> Vec<Entry> {
        let Some(s) = self.state() else { return vec![] };
        if group.len() > 1 {
            let (gone, n) = (group.clone(), group.len());
            return vec![
                self.says(format!("Move {n} to folder"), '\u{f07c}', cx, move |this, w, cx| saved_tree::act(this, w, cx, |t, l| t.edit_group(l, id))).into(),
                Entry::Line,
                self.says(format!("Remove {n} builds"), '\u{f1f8}', cx, move |this, w, cx| this.done(vec![Change::Remove(gone.clone())], w, cx)).keys("Del").ink(DOWN).into(),
            ]
        }
        let Some(b) = s.build(id) else { return vec![] };
        let rel = b.e.rel_path.clone();
        let (used, pinned, open) = (s.active() == Some(&rel), s.pinned(&rel), s.picked_build().is_some_and(|p| p.id == id));
        let act = |what: Do| move |this: &mut Self, _: &mut Window, _: &mut Context<Self>| this.feature.act(what.clone());
        vec![
            self.says(if open { "Hide details" } else { "Show details" }, '\u{f05a}', cx, move |this, _, _| this.toggle(id)).keys("Enter").into(),
            self.says(if used { "In use" } else { "Use build" }, '\u{f058}', cx, act(Do::Use(rel.clone()))).off(used).into(),
            self.says(if pinned { "Unpin" } else { "Pin to top" }, '\u{f08d}', cx, act(Do::Pin(rel.clone()))).keys("P").into(),
            self.says("Rename", '\u{f304}', cx, move |this, w, cx| saved_tree::act(this, w, cx, |t, l| t.edit(l, Place::Item(id), Kind::Rename))).keys("F2").into(),
            self.says("Duplicate", '\u{f24d}', cx, act(Do::Copy(rel))).into(),
            self.says("Move to folder", '\u{f07c}', cx, move |this, w, cx| saved_tree::act(this, w, cx, |t, l| t.edit(l, Place::Item(id), Kind::Move))).into(),
            Entry::Line,
            self.says("Remove", '\u{f1f8}', cx, move |this, w, cx| this.done(vec![Change::Remove(vec![id])], w, cx)).keys("Del").ink(DOWN).into(),
        ]
    }
    /// A folder here is one on the disk: it goes once it's empty, by itself.
    fn folder_menu(&mut self, path: &str, cx: &mut Context<Self>) -> Vec<Entry> { saved_tree::folder_menu(path, vec![], None, false, cx) }
    fn item_key(&mut self, id: i64, e: &KeyDownEvent, _: &mut Window, _: &mut Context<Self>) -> bool {
        let m = e.keystroke.modifiers;
        let pin = e.keystroke.key.eq_ignore_ascii_case("p") && !m.control && !m.alt && !m.platform;
        if pin && let Some(b) = self.state().as_ref().and_then(|s| s.build(id)) { self.feature.act(Do::Pin(b.e.rel_path.clone())) }
        pin
    }
}

impl Body for BuildsWindow {
    const KIND: &'static str = KIND;
    fn spec(_: bool) -> Spec { Spec { title: "PoB builds", picture: Some("/images/wisdom.png"), width: 320., tall: Tall::Fits(0.7), least: (280., 220.) } }
    fn first(poe2: bool) -> Value {
        let mut v = json!({ "wmTitle": "PoB builds", "wmFlags": ["invisible-on-blur"], "anchor": { "pos": "tl", "x": 10, "y": 12 }, "buildsDir": "", "pobExe": "", "pinned": [], "activeBuild": null, "followChars": {}, "followOff": [], "loadouts": {} });
        // Whose fields those are: without it they are PoE 1's.
        if poe2 { v["fieldsGame"] = "poe2".into() }
        v
    }
    fn head(&mut self, _: &mut Window, cx: &mut Context<Self>) -> Head {
        let (own, loading, some) = self.state().map_or((false, false, false), |s| (s.own_order(), s.loading, !s.builds.is_empty()));
        let feature = self.feature.clone();
        let sorts = icon_button("sort", '\u{f160}', format!("Sort: {}", if own { "My order" } else { "Latest save first" })).when(own, |d| d.text_color(ACCENT)).relative().child(self.sort.mark())
            .on_click(opener(&self.sort, &self.at.popups, "sorts".into(), move |popups| menu(popups, [("Latest save first", false), ("My order", true)].into_iter().map(|(words, v)| {
                let feature = feature.clone();
                item(words, on(move |(), _: &mut Window, _: &mut App| if v != own { feature.act(Do::OwnOrder(v)) })).checked(v == own).into()
            }).collect())));
        let feature = self.feature.clone();
        Head {
            busy: loading && some,
            keys: vec![("F2", "Rename"), ("Del", "Remove (Undo for a moment after)"), ("Ctrl + Click", "Pick another row"), ("Shift + Click", "Pick the rows between"), ("Alt + Up", "Move it up (Alt + ↓: down)"), ("P", "Pin to top (again: unpin)"), ("/", "Filter")],
            buttons: vec![
                icon_button("import", '\u{f56f}', "Import a build link (pobb.in, poe.ninja, maxroll…) or PoB code").when(self.importing, |d| d.text_color(ACCENT)).on_click(cx.listener(|this, _, w, cx| this.import_box(!this.importing, w, cx))).into_any_element(),
                sorts.into_any_element(),
                icon_button("reload", '\u{f2f1}', "Reload builds folder").when(loading, |d| d.opacity(0.45)).on_click(move |_, _, _| feature.act(Do::Refresh { anew: false })).into_any_element(),
            ], ..Head::default()
        }
    }
    fn beside(&mut self, w: &mut Window, cx: &mut Context<Self>) -> Option<Beside> {
        self.want();
        let s = self.state()?;
        let b = s.picked_build()?.clone();
        let look = s.picked.as_ref()?.1.clone();
        let size = w.viewport_size();
        let zoom = woke_ui::look::now().panel_zoom(size.height.into());
        // It was another build's.
        if self.tree.as_ref().is_some_and(|t| t.0 != b.e.rel_path) { self.tree = None; self.free_art(cx) }
        if self.sets_next && let Some(o) = s.open() { self.sets_next = false; self.show_sets(o.clone(), w, cx) }
        let view = self.detail(&s, &b, &look, w, cx);
        let width = |points: f32| points * zoom / f32::from(size.width);
        let Some((_, tree)) = &self.tree else { return Some(Beside { width: width(DETAIL), tall: 0.7, view }) };
        let view = div().flex().size_full().min_h_0().child(div().flex().flex_col().flex_none().w(px(DETAIL)).h_full().min_h_0().child(view)).child(div().flex().flex_1().min_w_0().h_full().border_l_1().border_color(LINE_STRONG).child(tree.clone()));
        Some(Beside { width: width(DETAIL + TREE), tall: 0.85, view: view.into_any_element() })
    }
    fn room(&self) -> Room { if self.tree.is_some() { Room::Wide } else { Room::Detail } }
    fn go(&mut self, to: &Value, w: &mut Window, cx: &mut Context<Self>) {
        // Picked in the Ctrl + Space search: its folder unfolded, its build beside.
        if let Some(rel) = to["saved"].as_str() {
            self.filter.update(cx, |f, cx| f.set("", cx));
            let folder = rel.rsplit_once('/').map_or("", |r| r.0).to_string();
            if !folder.is_empty() { saved_tree::act(self, w, cx, |t, l| t.open(l, &folder)) }
            self.feature.act(Do::Pick(Some(rel.into())));
        }
        match to["spot"].as_str() {
            Some("import") => self.import_box(true, w, cx),
            Some("weapon-sets") => self.sets_next = true,
            Some("uncut-gems" | "gem-view") => { self.tab = Tab::Levelling; self.gems = Some(true) }
            _ => {}
        }
        cx.notify()
    }
    fn shown(&mut self, on: bool, cx: &mut Context<Self>) {
        self.seen = on;
        if on { self.feature.act(Do::Refresh { anew: std::mem::take(&mut self.fresh) }) } else { self.keep_notes() }
        self.want();
        self.hear(cx);
        cx.notify();
    }
    fn back_out(&mut self, w: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.saved.back_out(cx) || self.regex.take().is_some() { cx.notify(); return true }
        if self.importing { self.import_box(false, w, cx); return true }
        if self.tree.take().is_some() { self.free_art(cx); cx.notify(); return true }
        false
    }
    fn search_box(&self) -> Option<Entity<Field>> { (!self.importing).then(|| self.filter.clone()) }
}
impl BuildsWindow {
    /// A build's tree, beside it. `yours`: with your character's own, and what is new over that.
    pub(super) fn open_tree(&mut self, title: &str, yours: bool, w: &mut Window, cx: &mut Context<Self>) {
        let Some(rel) = self.state().and_then(|s| Some(s.picked.as_ref()?.0.clone())) else { return };
        if self.tree.as_ref().is_none_or(|t| t.0 != rel) {
            let view = cx.new(|cx| tree::TreeView::new(self.feature.clone(), self.at.poe2, self.at.popups.clone(), self.art.clone(), w, cx));
            cx.subscribe(&view, |this, _, _: &tree::Closed, cx| { this.tree = None; this.free_art(cx); cx.notify() }).detach();
            self.tree = Some((rel, view));
        }
        if let Some((_, t)) = &self.tree { t.update(cx, |t, cx| t.show(title, yours, cx)) }
        cx.notify()
    }
    /// Opening a tree again soon is quicker with them, but they're too big to keep for good.
    fn free_art(&mut self, cx: &mut Context<Self>) {
        self.freeing = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(Duration::from_secs(60)).await;
            let _ = this.update(cx, |this, cx| if this.tree.is_none() { let art = this.art.clone(); cx.background_executor().spawn(async move { art.free() }).detach() });
        }));
    }
    /// The first of its trees with weapon sets, else its last.
    fn show_sets(&mut self, o: Arc<crate::open::Open>, w: &mut Window, cx: &mut Context<Self>) {
        let trees = o.trees();
        let Some(t) = trees.iter().find(|t| t.weapon_sets.values().any(|s| *s > 0)).or(trees.last()) else { return };
        let title = t.title.clone();
        self.open_tree(&title, false, w, cx)
    }
    /// The box for a link stands where the filter does.
    fn import_box(&mut self, open: bool, w: &mut Window, cx: &mut Context<Self>) {
        self.importing = open;
        if open { w.focus(&self.link.focus_handle(cx), cx) }
        cx.notify()
    }
    fn top(&self, s: &Shown, w: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        if !self.importing { return search(&self.filter, 0., w, cx) }
        let (off, focused) = (s.importing || self.link.read(cx).text().trim().is_empty(), self.link.read(cx).is_focused(w));
        div().placed("import-box").flex().items_center().gap(px(4.)).capture_action(cx.listener(|this, _: &Paste, _, cx| this.paste(cx)))
            .child(well(focused).flex().flex_1().min_w_0().items_center().gap(px(6.)).h(woke_ui::look::tall(26.)).px(px(8.)).child(icon('\u{f0c1}', XS).text_color(FAINT)).child(div().flex_1().min_w_0().child(self.link.clone())))
            .child(button("import-go").h(woke_ui::look::tall(26.)).bg(BEVEL_PRIMARY).border_color(FRAME_LIT).text_color(GOLD_HI).when(off, |d| d.opacity(0.5)).child(if s.importing { "…" } else { "Import" }).on_click(cx.listener(|this, _, _, cx| this.import(cx))))
            .into_any_element()
    }
}

impl Render for BuildsWindow {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let root = div().flex().flex_col().flex_auto().min_h_0().body(MD);
        let Some(s) = self.state() else { return root };
        // A copy was made: its name is typed next.
        if let Some((n, id)) = s.rename && n != self.renamed && s.build(id).is_some() {
            self.renamed = n;
            saved_tree::act(self, w, cx, |t, l| t.edit(l, Place::Item(id), Kind::Rename));
        }
        let typed = self.filter.read(cx).text().trim().to_string();
        let list = saved_tree::rows(self, w, cx);
        let empty = self.saved.is_empty();
        let feature = self.feature.clone();
        let mut root = root.child(div().flex_none().px(px(8.)).pt(px(8.)).pb(px(6.)).child(self.top(&s, w, cx)));
        if let Some(e) = &s.error {
            // A missing folder is a setting to fix: the system's own words don't help.
            let text = if e.contains("ENOENT") { "No builds folder found. Set it in Settings.".into() } else { format!("Couldn't read the builds folder: {e}") };
            root = root.child(banner(Tone::Error, text, vec![button("retry").child("Retry").on_click(move |_, _, _| feature.act(Do::Refresh { anew: false })).into_any_element()]));
        }
        root = match &s.imported.1 {
            Some(Ok(rel)) => root.child(div().placed("import-ok").flex_none().px(px(PAD)).pb(px(4.)).text_size(XS).text_color(UP).child(format!("Saved to {rel}"))),
            Some(Err(e)) => root.child(div().placed("import-bad").flex_none().px(px(PAD)).pb(px(4.)).text_size(XS).text_color(DOWN).child(e.clone())),
            None => root,
        };
        let rest = if s.loading && s.builds.is_empty() { Some(skeleton("builds-loading", 6)) }
        else if !empty || s.error.is_some() { None }
        else if !s.builds.is_empty() { Some(no_match(&typed, None, { let f = self.filter.clone(); on(move |(), _, cx: &mut App| f.update(cx, |f, cx| f.set("", cx))) })) }
        else {
            let text = format!("No builds in {}. Save one in Path of Building, or import a build link with the button above.", if s.dir.is_empty() { "the builds folder" } else { &s.dir });
            Some(empty_with(Some(sign('\u{f07c}')), text, vec![button("import-first").child("Import a build").on_click(cx.listener(|this, _, w, cx| this.import_box(true, w, cx))).into_any_element()]))
        };
        root.child(div().placed("list").flex().flex_col().flex_auto().min_h_0().overflow_y_scroll().track_scroll(&self.scroll).child(list).children(rest))
    }
}
