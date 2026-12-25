//! The Atlas strategies window (AtlasWindow.vue): the list in its folders, and beside it the tree
//! of the one that's picked, and what its maps take, all in one window.
mod ask;
mod bits;
mod dock;
mod import;
mod loadout;
mod tree;

use crate::KIND;
use crate::feature::{Atlas, Do, Shown, first};
use crate::strategies::{Edit, Sort, Strategy};
use bits::{plural, price, thread_picture};
use futures::StreamExt;
use gpui::{AnyElement, App, ClipboardItem, Context, Entity, EventEmitter, FocusHandle, Focusable, IntoElement, Render, ScrollHandle, SharedString, Task, Window, div, point, prelude::*, px};
use import::ImportBox;
use loadout::{Did, Loadout};
use serde_json::Value;
use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tree::TreeView;
use woke_builds::paint::Kept;
use woke_feature::Handle;
use woke_tree::paths::{clean, is_under};
use woke_tree::{At as Place, Change, Kind, List};
use woke_ui::parts::bits::{Spot, bare_icon, icon_button};
use woke_ui::parts::look::*;
use woke_ui::parts::on;
use woke_ui::parts::popup::{Entry, item};
use woke_ui::parts::reach::ByKey as _;
use woke_ui::parts::saved_tree::{self, Host, Line, SavedTree};
use woke_ui::parts::scrollbar::scrollbar;
use woke_ui::parts::search::search;
use woke_ui::parts::states::{Tone, banner, empty_with, no_match};
use woke_ui::places::{Placed as _, word};
use woke_ui::text_input::{Field, FieldEvent};
use woke_ui::widgets::{button, picture, tip, tip_acts};
use woke_window::{Age, At, Beside, Body, Head, Room, Say, Spec, Tall};

pub use dock::AtlasIcon;

/// How long the frame shows a note.
const NOTE: Duration = Duration::from_millis(5200);
/// What the maps take, and the tree before the player gives it another size.
const LOADOUT: f32 = 368.;
const TREE: f32 = 704.;
/// Asked to show results, it waits so long for Net worth's runs.
const RUNS: Duration = Duration::from_secs(5);

pub struct AtlasWindow {
    at: At,
    feature: Handle<Atlas>,
    focus: FocusHandle,
    saved: SavedTree,
    filter: Entity<Field>,
    import: Option<Entity<ImportBox>>,
    tree: Option<Entity<TreeView>>,
    loadout: Option<(i64, Entity<Loadout>)>,
    /// The tree's pictures, for all of the window; let go a minute after the tree went.
    art: Arc<Kept>,
    freeing: Option<Task<()>>,
    /// The tree shows this passive as soon as it's there.
    look_at: Option<u64>,
    /// To be scrolled to: picked in the Ctrl + Space search.
    wanted: Option<i64>,
    /// "Show me" what runs earned: until when.
    results: Option<Instant>,
    asking: Option<ask::Kind>,
    /// The changed trees "without saving" was the answer to: not asked about again until they change.
    declined: HashMap<i64, String>,
    scroll: ScrollHandle,
    sort: Spot,
    seen: bool,
    /// The last note handed to the frame, the last import, and the last new one.
    told: u32,
    imported: u32,
    made: u32,
}
impl EventEmitter<Say> for AtlasWindow {}
impl Focusable for AtlasWindow { fn focus_handle(&self, _: &App) -> FocusHandle { self.focus.clone() } }

impl AtlasWindow {
    pub fn new(at: At, feature: Handle<Atlas>, w: &mut Window, cx: &mut Context<Self>) -> AtlasWindow {
        let mut rings = feature.watch();
        cx.spawn(async move |this, cx| while rings.next().await.is_some() { if this.update(cx, |this, cx| { this.hear(cx); cx.notify() }).is_err() { break } }).detach();
        let filter = cx.new(|cx| Field::new("Filter by name, Thread, folder…", w, cx));
        cx.subscribe(&filter, |this, _, e, cx| if matches!(e, FieldEvent::Changed) { this.went_on(); this.saved.filtered(); cx.notify() }).detach();
        let saved = SavedTree::new(&at.popups, w, cx);
        let (imported, made) = feature.state().map_or((0, 0), |s| (s.import.done, s.new.map_or(0, |n| n.0)));
        AtlasWindow { at, feature, focus: cx.focus_handle(), saved, filter, import: None, tree: None, loadout: None, art: Arc::default(), freeing: None, look_at: None, wanted: None, results: None, asking: None, declined: HashMap::new(), scroll: ScrollHandle::new(), sort: Spot::default(), seen: false, told: 0, imported, made }
    }
    fn state(&self) -> Option<Arc<Shown>> { self.feature.state().filter(|s| !s.poe2 && !self.at.poe2) }
    fn hear(&mut self, cx: &mut Context<Self>) {
        let Some(s) = self.state() else { return };
        // One that came in puts its box away.
        if s.import.done != self.imported { self.imported = s.import.done; self.import = None; self.typed("", cx) }
        self.ask_over(cx);
        let Some(note) = s.note.clone().filter(|n| self.seen && n.n != self.told) else { return };
        self.told = note.n;
        let (n, feature) = (note.n, self.feature.clone());
        cx.emit(Say::Note(note.text.into(), note.undo.then(|| on(move |(), _: &mut Window, _: &mut App| feature.act(Do::Undo(n))))));
        let feature = self.feature.clone();
        cx.spawn(async move |_, cx| { cx.background_executor().timer(NOTE).await; feature.act(Do::NoteOver(n)) }).detach();
    }
    fn typed(&mut self, words: &str, cx: &mut Context<Self>) {
        self.filter.update(cx, |f, cx| f.set(words.to_string(), cx));
        self.saved.filtered();
        cx.notify()
    }
    /// The one that has runs, the picked one first.
    fn show_results(&mut self, s: &Shown, w: &mut Window, cx: &mut Context<Self>) {
        let Some(until) = self.results else { return };
        // Too late: the player went on.
        if Instant::now() > until { self.results = None; return }
        let runs = |x: &Strategy| s.earned.get(&x.name).map_or(0, |e| e.runs);
        let now = s.library.picked().filter(|x| runs(x) > 0).or_else(|| s.library.all.iter().filter(|x| runs(x) > 0).max_by_key(|x| runs(x)));
        let first = || s.library.all.first().filter(|_| s.library.picked().is_none() && self.wanted.is_none());
        if let Some(x) = now.or_else(first) { self.show(x, w, cx) }
        if now.is_some() { self.results = None }
    }
    /// The player does something else: a row that was still to come doesn't take the keyboard from them.
    fn went_on(&mut self) { (self.results, self.wanted) = (None, None) }
    /// Any press or key in here, before what it's for. The title bar's buttons say it themselves.
    fn heeds(d: gpui::Div, cx: &mut Context<Self>) -> gpui::Div {
        d.capture_any_mouse_down(cx.listener(|this, _, _, _| this.went_on())).capture_key_down(cx.listener(|this, _, _, _| this.went_on()))
    }
    /// Picks it and goes to its row, which a filter or a shut folder may hide.
    fn show(&mut self, x: &Strategy, w: &mut Window, cx: &mut Context<Self>) {
        self.typed("", cx);
        saved_tree::act(self, w, cx, |t, l| t.open(l, &x.folder));
        self.feature.act(Do::Edit(Edit::Select(Some(x.id))));
        self.wanted = Some(x.id);
    }
    /// New things go in the picked one's folder.
    fn new_in(&self) -> String { self.state().and_then(|s| s.library.picked().map(|x| clean(&x.folder))).unwrap_or_default() }
    /// Opening a tree again soon is quicker with them, but they're too big to keep for good.
    fn free_art(&mut self, cx: &mut Context<Self>) {
        self.freeing = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(Duration::from_secs(60)).await;
            let _ = this.update(cx, |this, cx| if this.tree.is_none() { let art = this.art.clone(); cx.background_executor().spawn(async move { art.free() }).detach() });
        }));
    }
    fn import_box(&mut self, open: bool, w: &mut Window, cx: &mut Context<Self>) {
        self.went_on();
        self.import = if open {
            let view = cx.new(|cx| ImportBox::new(self.feature.clone(), self.new_in(), self.at.popups.clone(), w, cx));
            // Pictures and some planners' links are read by the tree.
            self.feature.act(Do::Need { again: false });
            Some(view)
        } else { w.focus(&self.focus, cx); None };
        cx.notify()
    }
    /// `base`: the folder they are all in.
    fn copy(&mut self, ids: &[i64], base: &str, says: &str, cx: &mut Context<Self>) {
        let Some(s) = self.state() else { return };
        let all: Vec<&Strategy> = ids.iter().filter_map(|id| s.library.get(*id)).collect();
        if all.is_empty() { return }
        cx.write_to_clipboard(ClipboardItem::new_string(s.code(&all, base)));
        self.feature.act(Do::Say(says.into()))
    }
    fn says(&self, words: impl Into<SharedString>, sign: char, cx: &Context<Self>, f: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static) -> woke_ui::parts::popup::Item {
        let me = cx.weak_entity();
        item(words, on(move |(), w: &mut Window, cx: &mut App| { let _ = me.update(cx, |this, cx| f(this, w, cx)); })).sign(sign)
    }
    /// Scrolls to the wanted row and puts the keyboard on it, once its folder is open. After `rows`: they are known then.
    fn show_wanted(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let Some(at) = self.wanted.map(Place::Item) else { return };
        let Some(y) = self.saved.top_of_drawn(&at) else { return };
        self.wanted = None;
        self.scroll.set_offset(point(px(0.), -y));
        self.saved.focus(&at, w, cx);
    }
    fn heard(&mut self, e: &Did, cx: &mut Context<Self>) {
        match e {
            Did::Tree(true) => self.feature.act(Do::Edit(Edit::HideTree(false))),
            Did::Tree(false) => self.hide_tree(cx),
            Did::On(ids) => if let Some(t) = &self.tree { t.update(cx, |t, cx| t.point_at(ids.clone(), cx)) },
            Did::Look(id) => {
                self.feature.act(Do::Edit(Edit::HideTree(false)));
                self.look_at = Some(*id);
                cx.notify()
            }
        }
    }
    /// Its Threads, each with its mechanic's picture, its tags and what a map costs.
    fn under(&self, x: &Strategy, s: &Shown) -> AnyElement {
        let threads = crate::loadout::thread_counts(&x.threads);
        let none = threads.is_empty().then(|| if s.library.tree_of(x).is_empty() { "Empty" } else { "No Threads" });
        let tags = x.tags.join(" · ");
        div().flex().w_full().items_center().gap(px(7.)).min_w_0().num(XS).text_color(DIM)
            .children(threads.into_iter().enumerate().map(|(i, t)| div().id(("thread", i)).flex().flex_none().items_center().gap(px(3.)).child(thread_picture(&t.kind, 16.)).child(t.count.to_string()).tooltip(tip(format!("{} {} Thread{}", t.count, t.kind, if t.count == 1 { "" } else { "s" })))))
            .children(none).children((!tags.is_empty()).then(|| div().min_w_0().truncate().child(tags)))
            .children(bits::map_cost(x, s).map(|c| div().id("per-map").ml_auto().flex().flex_none().items_center().child(price(c, &s.rates)).child(div().text_color(FAINT).child("\u{a0}/ map")).tooltip(tip("What a map costs: its Threads and currency")))).into_any_element()
    }
}

impl Host for AtlasWindow {
    fn guess(&mut self, _: i64) -> f32 { 44. }
    fn saved(&mut self) -> &mut SavedTree { &mut self.saved }
    fn list(&self, cx: &App) -> List<'static> {
        self.state().map_or_else(|| List::new(vec![], Default::default()), |s| s.library.tree(self.filter.read(cx).text(), |n| s.earned.get(n).and_then(|e| e.per_hour)))
    }
    fn done(&mut self, all: Vec<Change>, _: &mut Window, cx: &mut Context<Self>) {
        let mut rest = vec![];
        for c in all {
            match c {
                Change::Open(id) => rest.push(Change::Select(Some(id))),
                Change::Copy(ids) => self.copy(&ids, "", "Strategy code copied", cx),
                c => { if let Change::Remove(ids) = &c { self.saved.forget(ids) } rest.push(c) }
            }
        }
        if !rest.is_empty() { self.feature.act(Do::Tree(rest)) }
        cx.notify()
    }
    fn line(&mut self, id: i64, _: &mut Window, cx: &mut Context<Self>) -> Line {
        let Some(s) = self.state() else { return Line::default() };
        let Some(x) = s.library.get(id) else { return Line::default() };
        let (name, lit) = (SharedString::from(x.shown().to_string()), s.library.selected == Some(id));
        let mut inside = vec![];
        if s.library.is_dirty(x) { inside.push(div().placed("dirty").flex_none().size(px(7.)).rounded_full().bg(ACCENT).tooltip(tip("Unsaved tree changes: open the tree to save or discard")).into_any_element()) }
        inside.push(div().placed("name").relative().min_w_0().truncate().children(word(|| name.clone())).child(name.clone()).tooltip(tip(name)).into_any_element());
        if let Some((e, c)) = s.earned.get(&x.name).and_then(|e| Some((e, e.per_hour?))) {
            inside.push(div().placed("earned").ml_auto().flex().flex_none().items_center().text_color(if c >= 0. { UP } else { DOWN }).child(price(c, &s.rates)).child(div().num(XS).text_color(FAINT).child("/h")).tooltip(tip(format!("Net worth: {} of this name", plural(e.runs as usize, "run")))).into_any_element())
        }
        let small = |id: &'static str, c: char, says: &'static str, key: &'static str| bare_icon(id, c).tooltip(tip_acts(says, vec![], Some(key.into())));
        Line {
            inside,
            under: vec![self.under(x, &s)],
            on_hover: vec![
                small("rename", '\u{f304}', "Rename", "F2").on_click(cx.listener(move |this, _, w, cx| { cx.stop_propagation(); saved_tree::act(this, w, cx, |t, l| t.edit(l, Place::Item(id), Kind::Rename)) })).into_any_element(),
                small("copy", '\u{f14d}', "Copy strategy code", "Ctrl + C").on_click(cx.listener(move |this, _, _, cx| { cx.stop_propagation(); this.copy(&[id], "", "Strategy code copied", cx) })).into_any_element(),
                small("remove", '\u{f1f8}', "Remove", "Del").on_click(cx.listener(move |this, _, w, cx| { cx.stop_propagation(); this.done(vec![Change::Remove(vec![id])], w, cx) })).into_any_element(),
            ],
            always: vec![icon_button("open", '\u{f054}', if lit { "Open" } else { "Open its tree" }).when(lit, |d| d.text_color(ACCENT)).on_click(cx.listener(move |this, _, w, cx| { cx.stop_propagation(); this.done(vec![Change::Select(Some(id))], w, cx) })).into_any_element()],
            active: lit, ..Line::default()
        }
    }
    fn item_menu(&mut self, id: i64, group: Vec<i64>, cx: &mut Context<Self>) -> Vec<Entry> {
        if group.len() > 1 {
            let (n, copies, gone) = (group.len(), group.clone(), group);
            return vec![
                self.says(format!("Move {n} to folder"), '\u{f07c}', cx, move |this, w, cx| saved_tree::act(this, w, cx, |t, l| t.edit_group(l, id))).into(),
                self.says("Copy strategy code", '\u{f14d}', cx, move |this, _, cx| this.copy(&copies, "", "Strategy code copied", cx)).keys("Ctrl + C").into(),
                Entry::Line,
                self.says(format!("Remove {n} strategies"), '\u{f1f8}', cx, move |this, w, cx| this.done(vec![Change::Remove(gone.clone())], w, cx)).keys("Del").ink(DOWN).into(),
            ]
        }
        vec![
            self.says("Rename", '\u{f304}', cx, move |this, w, cx| saved_tree::act(this, w, cx, |t, l| t.edit(l, Place::Item(id), Kind::Rename))).keys("F2").into(),
            self.says("Move to folder", '\u{f07c}', cx, move |this, w, cx| saved_tree::act(this, w, cx, |t, l| t.edit(l, Place::Item(id), Kind::Move))).into(),
            self.says("Duplicate", '\u{f24d}', cx, move |this, _, _| this.feature.act(Do::Duplicate(id))).into(),
            self.says("Copy strategy code", '\u{f14d}', cx, move |this, _, cx| this.copy(&[id], "", "Strategy code copied", cx)).keys("Ctrl + C").into(),
            Entry::Line,
            self.says("Remove", '\u{f1f8}', cx, move |this, w, cx| this.done(vec![Change::Remove(vec![id])], w, cx)).keys("Del").ink(DOWN).into(),
        ]
    }
    fn folder_menu(&mut self, path: &str, cx: &mut Context<Self>) -> Vec<Entry> {
        let inside: Vec<i64> = self.state().map_or(vec![], |s| s.library.all.iter().filter(|x| is_under(&clean(&x.folder), path)).map(|x| x.id).collect());
        let (here, base, gone, none) = (path.to_string(), path.to_string(), path.to_string(), inside.is_empty());
        let new = self.says("New strategy here", '+', cx, move |this, _, _| this.feature.act(Do::New(here.clone())));
        let code = self.says("Copy folder code", '\u{f14d}', cx, move |this, _, cx| this.copy(&inside, &base, "Folder code copied", cx)).off(none);
        let remove = self.says("Remove folder", '\u{f1f8}', cx, move |this, _, _| this.feature.act(Do::RemoveFolder(gone.clone()))).ink(DOWN);
        saved_tree::folder_menu(path, vec![new.into(), code.into()], Some(remove.into()), false, cx)
    }
}

impl Body for AtlasWindow {
    const KIND: &'static str = KIND;
    fn spec(_: bool) -> Spec { Spec { title: "Atlas strategies", picture: Some("/images/art/atlas-maps-wheel.png"), width: 352., tall: Tall::Fits(0.7), least: (300., 220.) } }
    fn first(_: bool) -> Value { first() }
    fn head(&mut self, _: &mut Window, cx: &mut Context<Self>) -> Head {
        let Some(s) = self.state() else { return Head::default() };
        let (feature, sorts) = (self.feature.clone(), self.feature.clone());
        Head {
            updated: s.prices_at.map(|t| (t as i64, Age { fresh: 60, old: 360 })),
            keys: saved_tree::KEYS.into_iter().chain([("/", "Filter")]).collect(),
            buttons: vec![
                icon_button("new", '+', "New strategy").on_click(cx.listener(move |this, _, _, _| feature.act(Do::New(this.new_in())))).into_any_element(),
                icon_button("new-folder", '\u{f65e}', "New folder").on_click(cx.listener(|this, _, w, cx| { this.went_on(); let to = this.new_in(); saved_tree::act(this, w, cx, |t, l| t.new_folder(l, &to)); cx.notify() })).into_any_element(),
                icon_button("import", '\u{f56f}', "Import a tree link, guide text or strategy code").when(self.import.is_some(), |d| d.text_color(ACCENT)).on_click(cx.listener(|this, _, w, cx| this.import_box(this.import.is_none(), w, cx))).into_any_element(),
                saved_tree::sorter(&self.sort, &self.at.popups, &Sort::ALL, s.library.sort, move |to| sorts.act(Do::Edit(Edit::Sort(to)))).into_any_element(),
            ], ..Head::default()
        }
    }
    fn beside(&mut self, w: &mut Window, cx: &mut Context<Self>) -> Option<Beside> {
        let s = self.state();
        let Some((s, id)) = s.and_then(|s| { let id = s.library.picked()?.id; Some((s, id)) }) else {
            if self.tree.take().is_some() | self.loadout.take().is_some() { self.free_art(cx) }
            return None
        };
        if self.loadout.as_ref().is_none_or(|l| l.0 != id) {
            let view = cx.new(|cx| Loadout::new(self.feature.clone(), id, self.at.popups.clone(), self.art.clone(), w, cx));
            cx.subscribe(&view, |this, _, e: &Did, cx| this.heard(e, cx)).detach();
            self.loadout = Some((id, view));
            if s.library.tree_hidden { self.free_art(cx) }
        }
        if s.library.tree_hidden { if self.tree.take().is_some() { self.free_art(cx) } } else if self.tree.as_ref().is_none_or(|t| t.read(cx).id != id) {
            let view = cx.new(|cx| TreeView::new(self.feature.clone(), id, self.at.popups.clone(), self.art.clone(), w, cx));
            cx.subscribe(&view, |this, _, _: &tree::Closed, cx| this.hide_tree(cx)).detach();
            self.tree = Some(view);
        }
        if let Some(t) = &self.tree && let Some(id) = self.look_at.take() { t.update(cx, |t, cx| t.look_at(id, cx)) }
        let size = w.viewport_size();
        let width = |points: f32| points * woke_ui::look::now().panel_zoom(size.height.into()) / f32::from(size.width);
        let loadout = self.loadout.as_ref()?.1.clone();
        let Some(tree) = self.tree.clone() else { return Some(Beside { width: width(LOADOUT), tall: 0.8, view: Self::heeds(div(), cx).flex().size_full().min_h_0().child(loadout).into_any_element() }) };
        let view = Self::heeds(div(), cx).flex().size_full().min_h_0().child(div().flex().flex_1().min_w_0().h_full().child(tree)).child(div().flex().flex_none().w(px(LOADOUT)).h_full().min_h_0().border_l_1().border_color(LINE_STRONG).child(loadout));
        Some(Beside { width: width(TREE + LOADOUT), tall: 0.85, view: view.into_any_element() })
    }
    fn room(&self) -> Room { if self.tree.is_some() { Room::Wide } else { Room::Detail } }
    fn go(&mut self, to: &Value, w: &mut Window, cx: &mut Context<Self>) {
        // Picked in the Ctrl + Space search.
        if let Some(id) = to["saved"].as_str().and_then(|i| i.parse::<i64>().ok()) && let Some(s) = self.state() && let Some(x) = s.library.get(id) { self.show(x, w, cx) }
        match to["spot"].as_str() {
            Some("import") => if self.import.is_none() { self.import_box(true, w, cx) },
            Some("results") => { self.results = Some(Instant::now() + RUNS) }
            _ => {}
        }
        cx.notify()
    }
    fn asks(&mut self, cx: &mut Context<Self>) -> bool { self.ask_window(cx) }
    fn shown(&mut self, on: bool, cx: &mut Context<Self>) {
        self.seen = on;
        if on { self.feature.act(Do::Need { again: false }) } else { self.stop_asking(cx) }
        self.hear(cx);
        cx.notify()
    }
    fn back_out(&mut self, w: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.saved.back_out(cx) { cx.notify(); return true }
        if self.tree.as_ref().is_some_and(|t| t.clone().update(cx, |t, cx| t.back_out(cx))) || self.loadout.as_ref().is_some_and(|l| l.1.clone().update(cx, |l, cx| l.back_out(cx))) { w.focus(&self.focus, cx); return true }
        if self.import.is_some() { self.import_box(false, w, cx); return true }
        false
    }
    fn search_box(&self) -> Option<Entity<Field>> { self.import.is_none().then(|| self.filter.clone()) }
}

impl Render for AtlasWindow {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let root = Self::heeds(div(), cx).flex().flex_col().flex_auto().min_h_0().body(MD);
        let Some(s) = self.state() else { return root };
        // One was made: its name is typed next.
        if let Some((n, id)) = s.new && n != self.made && s.library.get(id).is_some() {
            self.made = n;
            self.went_on();
            self.typed("", cx);
            saved_tree::act(self, w, cx, |t, l| t.edit(l, Place::Item(id), Kind::Rename));
            self.wanted = Some(id);
        }
        self.show_results(&s, w, cx);
        let rows = saved_tree::rows(self, w, cx);
        self.show_wanted(w, cx);
        let typed = self.filter.read(cx).text().to_string();
        let nothing = if !self.saved.is_empty() { None } else if s.library.is_empty() {
            let feature = self.feature.clone();
            Some(empty_with(Some(picture("maps/normal.png", 32.)), "No strategies yet. Start one and click passives on the tree, or import a guide's tree link or text.", vec![
                tree::primary("empty-new").gap(px(5.)).child(icon('+', XS)).child("New strategy").on_click(move |_, _, _| feature.act(Do::New(String::new()))).into_any_element(),
                button("empty-import").reach().gap(px(5.)).child(icon('\u{f56f}', XS)).child("Import").on_click(cx.listener(|this, _, w, cx| this.import_box(true, w, cx))).into_any_element(),
            ]))
        } else {
            let me = cx.weak_entity();
            (!typed.trim().is_empty()).then(|| no_match(&typed, None, on(move |(), _: &mut Window, cx: &mut App| { let _ = me.update(cx, |this, cx| this.typed("", cx)); })))
        };
        let top = match &self.import { Some(b) => b.clone().into_any_element(), None => search(&self.filter, 0., w, cx) };
        root.children(s.library.has_scarabs().then(|| banner(Tone::Warn, "Scarabs and the old atlas tree leave in 3.30. Redo a 3.29 strategy's tree and pick its Threads.", vec![]).placed("scarabs")))
            .child(div().placed("filter").flex_none().px(px(12.)).pt(px(8.)).pb(px(6.)).child(top))
            .child(div().relative().flex().flex_col().flex_auto().min_h_0().child(div().placed("list").flex().flex_col().flex_auto().min_h_0().overflow_y_scroll().track_scroll(&self.scroll).child(rows).children(nothing)).child(scrollbar("list-bar", &self.scroll, w, cx)))
    }
}
