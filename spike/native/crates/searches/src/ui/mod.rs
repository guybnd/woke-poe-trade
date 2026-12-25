//! The Trade searches window, as it was in WidgetTradeSearches.vue: the views on
//! the left, the list in its folders on the right. The trade site of an
//! open search stands beside it in the same window (`Shown::site`).
mod dock;
mod line;
mod site;

pub use dock::LiveIcon;
pub use site::led;
use crate::art;
use crate::feature::{Do, KIND, Searches, Shown, Where};
use crate::saved::{Sort, View};
use futures::StreamExt;
use gpui::{AnyElement, App, ClipboardItem, Context, Div, Entity, EventEmitter, FocusHandle, Focusable, IntoElement, KeyDownEvent, Render, ScrollHandle, SharedString, Window, div, point, prelude::*, px};
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::Duration;
use woke_base::time::now_ms;
use woke_feature::Handle;
use woke_tree::{At as Place, Change, Kind, List};
use woke_ui::parts::bits::{Spot, icon_button};
use woke_ui::parts::look::*;
use woke_ui::parts::on;
use woke_ui::parts::popup::{Entry, item, menu, opener};
use woke_ui::parts::reach::ByKey;
use woke_ui::parts::saved_tree::{self, Host, Line, SavedTree};
use woke_ui::parts::search::search;
use woke_ui::places::{Placed as _, word};
use woke_ui::text_input::{Field, FieldEvent};
use woke_ui::widgets::{button, item_picture, tip};
use woke_window::{At, Body, Head, Say, Spec, Tall};

const PAD: f32 = 12.;
/// How long the frame shows a note.
const NOTE: Duration = Duration::from_millis(5200);
const VIEWS: [(View, char, &str); 4] = [(View::All, '\u{f03a}', "All"), (View::Pinned, '\u{f08d}', "Pinned"), (View::Recent, '\u{f1da}', "Recently opened"), (View::Live, '\u{f0e7}', "Live searches")];

pub struct SearchesWindow {
    at: At,
    feature: Handle<Searches>,
    focus: FocusHandle,
    saved: SavedTree,
    filter: Entity<Field>,
    /// The row clicked last: Shift picks from it.
    selected: Option<i64>,
    /// The folder whose picture is being picked.
    picking: Option<String>,
    scroll: ScrollHandle,
    sort: Spot,
    seen: bool,
    /// The last note handed to the frame.
    told: u32,
    site: site::Beside,
    /// Each search's picture: finding it goes through names. Of this game's data, by name and link.
    pictures: HashMap<i64, (String, String, Option<String>)>,
}
impl EventEmitter<Say> for SearchesWindow {}
impl Focusable for SearchesWindow { fn focus_handle(&self, _: &App) -> FocusHandle { self.focus.clone() } }

impl SearchesWindow {
    pub fn new(at: At, feature: Handle<Searches>, w: &mut Window, cx: &mut Context<Self>) -> SearchesWindow {
        let mut rings = feature.watch();
        cx.spawn(async move |this, cx| while rings.next().await.is_some() { if this.update(cx, |this, cx| { this.hear(cx); cx.notify() }).is_err() { break } }).detach();
        let filter = cx.new(|cx| Field::new("Filter every folder by name, tag…", w, cx));
        cx.subscribe(&filter, |this, _, e, cx| if matches!(e, FieldEvent::Changed) { this.saved.filtered(); cx.notify() }).detach();
        let saved = SavedTree::new(&at.popups, w, cx);
        SearchesWindow { at, feature, focus: cx.focus_handle(), saved, filter, selected: None, picking: None, scroll: ScrollHandle::new(), sort: Spot::default(), seen: false, told: 0, site: Default::default(), pictures: HashMap::new() }
    }
    /// What there is to show, unless you have just gone to the other game.
    fn state(&self) -> Option<Arc<Shown>> { self.feature.state().filter(|s| s.poe2 == self.at.poe2) }
    /// A new note goes to the window's foot.
    fn hear(&mut self, cx: &mut Context<Self>) {
        self.flash(cx);
        let Some(note) = self.state().filter(|_| self.seen).and_then(|s| s.note.clone()).filter(|n| n.n != self.told) else { return };
        self.told = note.n;
        let (n, feature) = (note.n, self.feature.clone());
        cx.emit(Say::Note(note.text.into(), note.undo.then(|| on(move |(), _: &mut Window, _: &mut App| feature.act(Do::Undo(n))))));
        let feature = self.feature.clone();
        cx.spawn(async move |_, cx| { cx.background_executor().timer(NOTE).await; feature.act(Do::NoteOver(n)) }).detach();
    }
    fn typed(&self, cx: &App) -> String { self.filter.read(cx).text().trim().to_string() }
    fn view(&mut self, v: View, cx: &mut Context<Self>) {
        self.filter.update(cx, |f, cx| f.set("", cx));
        self.saved.filtered();
        self.scroll.set_offset(point(px(0.), px(0.)));
        self.feature.act(Do::View(v));
        cx.notify();
    }
    /// The links go to the clipboard, a line each.
    fn copy(&self, ids: &[i64], cx: &mut Context<Self>) {
        let Some(s) = self.state() else { return };
        cx.write_to_clipboard(ClipboardItem::new_string(s.links(ids)));
        self.feature.act(Do::Copied(ids.len()));
    }
    fn remove(&mut self, ids: Vec<i64>, w: &mut Window, cx: &mut Context<Self>) { self.done(vec![Change::Remove(ids)], w, cx) }
    /// A menu's line that does something here.
    fn says(&self, words: impl Into<SharedString>, sign: char, cx: &Context<Self>, f: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static) -> woke_ui::parts::popup::Item {
        let me = cx.weak_entity();
        item(words, on(move |(), w: &mut Window, cx: &mut App| { let _ = me.update(cx, |this, cx| f(this, w, cx)); })).sign(sign)
    }

    fn rail(&self, s: &Shown, filtering: bool, cx: &mut Context<Self>) -> Div {
        let now = now_ms();
        let row = |id: &'static str, lit: bool| div().placed(id).relative().flex().flex_none().items_center().gap(px(8.)).w_full().h(woke_ui::look::row_height()).px(px(8.)).rounded(px(2.)).label(MD).cursor_pointer().reach()
            .hover(|s| s.bg(ACCENT_SOFT)).when(lit, |d| d.bg(ACCENT_SOFT).child(div().absolute().top_0().bottom_0().left_0().w(px(2.)).bg(ACCENT)));
        let sign = |c: char| div().flex_none().w(px(18.)).flex().justify_center().text_color(DIM).child(icon(c, XS));
        div().flex().flex_none().flex_col().gap(px(1.)).w(woke_ui::look::wide(184.)).p(px(4.)).border_r_1().border_color(LINE)
            .children(VIEWS.map(|(v, c, words)| {
                let n = s.saved.count(v, now);
                row(v.key(), s.saved.view == v && !filtering).child(sign(c)).child(div().relative().min_w_0().truncate().children(word(|| words)).child(words))
                    .child(div().ml_auto().flex_none().num(XS).text_color(FAINT).children((n > 0).then(|| n.to_string()))).on_click(cx.listener(move |this, _, _, cx| this.view(v, cx)))
            }))
            .child(row("new-folder", false).text_color(DIM).child(sign('+')).child("New folder").on_click(cx.listener(|this, _, w, cx| {
                saved_tree::act(this, w, cx, |t, l| t.new_folder(l, ""))
            })))
    }
    /// What is said where the list would be.
    fn nothing(&self, s: &Shown, typed: &str, cx: &mut Context<Self>) -> Div {
        let small = |id: &'static str| button(id).reach().h(woke_ui::look::tall(22.)).gap(px(5.)).bg(BEVEL_PRIMARY).border_color(FRAME_LIT).text_color(GOLD_HI);
        let room = div().flex().flex_col().flex_none().items_center().gap(px(8.)).px(px(PAD)).py(px(24.)).body(MD).text_color(DIM).text_center();
        if !typed.is_empty() {
            return room.child(format!("Nothing matches \"{typed}\"")).child(small("clear-filter").child(icon('\u{f00d}', XS)).child("Clear").on_click(cx.listener(|this, _, _, cx| { this.filter.update(cx, |f, cx| f.set("", cx)); this.saved.filtered(); cx.notify() })))
        }
        if !s.saved.searches.is_empty() {
            return room.child(outline_icon('\u{f07c}', px(20.)).text_color(FAINT)).child("Nothing here yet")
                .children((s.saved.view != View::All).then(|| small("show-all").child(icon('\u{f03a}', XS)).child("Show all").on_click(cx.listener(|this, _, _, cx| this.view(View::All, cx)))))
        }
        let feature = self.feature.clone();
        room.child(item_picture("/images/exa.png", 24.))
            .child(div().placed("no-searches").child("No saved searches").tooltip(tip("Save one with the bookmark next to Trade in price check, or paste a trade link in Settings.")))
            .child(div().id("how").flex().items_center().gap(px(5.)).text_size(XS).text_color(FAINT).child(outline_icon('\u{f02e}', XS)).child("in price check").child(icon('\u{f30b}', XS)).child("a folder here").tooltip(tip("The bookmark next to Trade in price check saves its search into a folder here")))
            .child(small("paste-link").child(icon('\u{f0ea}', XS)).child("Paste a trade link").tooltip(tip("Paste a pathofexile.com/trade search link in Settings › Trade searches")).on_click(move |_, _, _| feature.act(Do::Settings)))
    }
    fn picture(&mut self, id: i64) -> Option<art::Picture> {
        let (s, data) = (self.state()?, self.at.data.now()?);
        let one = s.saved.get(id)?;
        let kept = self.pictures.entry(id).or_default();
        if (&kept.0, &kept.1) != (&one.name, &one.url) || kept.0.is_empty() && kept.1.is_empty() { *kept = (one.name.clone(), one.url.clone(), art::of(&one.name, &one.url, &data)) }
        kept.2.clone().map(|src| art::Picture { src, faint: false }).or_else(|| art::of_its_folder(one, &s.saved, &data))
    }
}

impl Host for SearchesWindow {
    fn saved(&mut self) -> &mut SavedTree { &mut self.saved }
    fn list(&self, cx: &App) -> List<'static> { self.state().map_or_else(|| List::new(vec![], Default::default()), |s| s.saved.tree(self.filter.read(cx).text(), self.selected, now_ms())) }
    fn done(&mut self, all: Vec<Change>, _: &mut Window, cx: &mut Context<Self>) {
        let mut rest = vec![];
        for c in all {
            match c {
                Change::Select(id) => self.selected = id,
                Change::Copy(ids) => self.copy(&ids, cx),
                c => {
                    if let Change::Remove(ids) = &c { self.saved.forget(ids) }
                    if let Change::Moved { .. } = &c { self.picking = None }
                    rest.push(c)
                }
            }
        }
        if !rest.is_empty() { self.feature.act(Do::Tree(rest)) }
    }
    fn line(&mut self, id: i64, _: &mut Window, cx: &mut Context<Self>) -> Line { line::line(self, id, cx) }
    fn item_menu(&mut self, id: i64, group: Vec<i64>, cx: &mut Context<Self>) -> Vec<Entry> {
        if group.len() > 1 {
            let (copied, gone, n) = (group.clone(), group.clone(), group.len());
            return vec![
                self.says(format!("Move {n} to folder"), '\u{f07c}', cx, move |this, w, cx| saved_tree::act(this, w, cx, |t, l| t.edit_group(l, id))).into(),
                self.says("Copy links", '\u{f0c5}', cx, move |this, _, cx| this.copy(&copied, cx)).keys("Ctrl + C").into(),
                Entry::Line,
                self.says(format!("Remove {n} searches"), '\u{f1f8}', cx, move |this, w, cx| this.remove(gone.clone(), w, cx)).keys("Del").ink(DOWN).into(),
            ]
        }
        let Some(one) = self.state().and_then(|s| s.saved.get(id).cloned()) else { return vec![] };
        let browser = self.says("Open in browser", '\u{f35d}', cx, move |this, _, _| this.feature.act(Do::Open(id, Where::Browser)));
        vec![
            self.says("Open here", '\u{f2d0}', cx, move |this, _, _| this.feature.act(Do::Open(id, Where::Here))).keys(one.hotkey.unwrap_or("Enter".into())).into(),
            match one.browser_key { Some(k) => browser.keys(k), None => browser }.into(),
            self.says("Copy link", '\u{f0c5}', cx, move |this, _, cx| this.copy(&[id], cx)).keys("Ctrl + C").into(),
            self.says(if one.pinned { "Unpin" } else { "Pin to the top" }, '\u{f08d}', cx, move |this, _, _| this.feature.act(Do::Pin(id))).keys("P").into(),
            self.says("Rename", '\u{f304}', cx, move |this, w, cx| saved_tree::act(this, w, cx, |t, l| t.edit(l, Place::Item(id), Kind::Rename))).keys("F2").into(),
            self.says("Move to folder", '\u{f07c}', cx, move |this, w, cx| saved_tree::act(this, w, cx, |t, l| t.edit(l, Place::Item(id), Kind::Move))).into(),
            Entry::Line,
            self.says("Remove", '\u{f1f8}', cx, move |this, w, cx| this.remove(vec![id], w, cx)).keys("Del").ink(DOWN).into(),
        ]
    }
    fn folder_menu(&mut self, path: &str, cx: &mut Context<Self>) -> Vec<Entry> {
        let (p, gone) = (path.to_string(), path.to_string());
        let art = self.says("Change icon", '\u{f03e}', cx, move |this, _, cx| { this.picking = if this.picking.as_ref() == Some(&p) { None } else { Some(p.clone()) }; cx.notify() });
        // Its searches move up to the top, with Undo, not away.
        let remove = self.says("Remove folder, keep searches", '\u{f1f8}', cx, move |this, _, _| this.feature.act(Do::RemoveFolder(gone.clone()))).ink(DOWN);
        saved_tree::folder_menu(path, vec![art.into()], Some(remove.into()), false, cx)
    }
    fn folder_art(&mut self, path: &str) -> Option<AnyElement> {
        let (s, data) = (self.state()?, self.at.data.now()?);
        Some(item_picture(&art::of_folder(s.saved.icon(path)?, &data)?, 16.))
    }
    /// The pictures it can have.
    fn under_folder(&mut self, path: &str, _: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        if self.picking.as_deref() != Some(path) { return None }
        let (s, data) = (self.state()?, self.at.data.now()?);
        let now = s.saved.icon(path);
        let one = |id: SharedString, title: &str, lit: bool| div().placed(id).flex().flex_none().items_center().justify_center().w(px(64.)).h(px(28.)).rounded(px(2.)).text_color(DIM).cursor_pointer().reach().hover(|s| s.bg(ACCENT_SOFT)).when(lit, |d| d.bg(ACCENT_SOFT)).tooltip(tip(title.to_string()));
        let set = |key: Option<&'static str>| { let p = path.to_string(); cx.listener(move |this: &mut Self, _: &gpui::ClickEvent, _, cx| { this.picking = None; this.feature.act(Do::Icon(p.clone(), key.map(Into::into))); cx.notify() }) };
        let all = art::FOLDER_ICONS.iter().filter_map(|k| Some((*k, art::of_folder(k, &data)?))).map(|(k, src)| one(SharedString::from(format!("icon-{k}")), k.split_once(':').map_or(k, |x| x.1), now == Some(k)).child(item_picture(&src, 22.)).on_click(set(Some(k))).into_any_element()).collect::<Vec<_>>();
        Some(div().flex().flex_none().flex_wrap().gap(px(2.)).px(px(4.)).pt(px(2.)).pb(px(8.)).children(all).child(one("icon-plain".into(), "Plain folder", now.is_none()).child(icon('\u{f07b}', MD)).on_click(set(None))).into_any_element())
    }
    fn item_key(&mut self, id: i64, e: &KeyDownEvent, _: &mut Window, _: &mut Context<Self>) -> bool {
        let m = e.keystroke.modifiers;
        let pin = e.keystroke.key.eq_ignore_ascii_case("p") && !m.control && !m.alt && !m.platform;
        if pin { self.feature.act(Do::Pin(id)) }
        pin
    }
}

impl Body for SearchesWindow {
    const KIND: &'static str = KIND;
    fn spec(_: bool) -> Spec { Spec { title: "Trade searches", picture: Some("/images/exa.png"), width: 608., tall: Tall::Fits(0.7), least: (420., 220.) } }
    fn first(_: bool) -> Value { json!({ "wmTitle": "Trade searches", "anchor": { "pos": "tl", "x": 10, "y": 12 }, "enableHotkeys": true, "entries": [] }) }
    fn head(&mut self, _: &mut Window, cx: &mut Context<Self>) -> Head {
        let sort = self.state().map(|s| s.saved.sort).unwrap_or_default();
        let name = Sort::ALL.iter().find(|s| s.0 == sort).map_or("", |s| s.1);
        let feature = self.feature.clone();
        // Lit when the list isn't in your own order.
        let sorts = icon_button("sort", '\u{f160}', format!("Sort: {name}")).when(sort != Sort::Manual, |d| d.text_color(ACCENT)).relative().child(self.sort.mark())
            .on_click(opener(&self.sort, &self.at.popups, "sorts".into(), move |popups| menu(popups, Sort::ALL.iter().map(|(s, words)| {
                let (feature, s) = (feature.clone(), *s);
                item(*words, on(move |(), _: &mut Window, _: &mut App| if s != sort { feature.act(Do::Sort(s)) })).checked(s == sort).into()
            }).collect())));
        let _ = cx;
        Head {
            keys: vec![("F2", "Rename"), ("Del", "Remove (Undo for a moment after)"), ("Ctrl + C", "Copy"), ("Ctrl + Click", "Pick another row"), ("Shift + Click", "Pick the rows between"), ("Alt + Up", "Move it up (Alt + ↓: down)"), ("P", "Pin to the top (again: unpin)"), ("/", "Filter")],
            buttons: vec![sorts.into_any_element()], ..Head::default()
        }
    }
    fn beside(&mut self, _: &mut Window, cx: &mut Context<Self>) -> Option<woke_window::Beside> { self.site(cx) }
    fn go(&mut self, to: &Value, w: &mut Window, cx: &mut Context<Self>) {
        // Picked in the Ctrl + Space search.
        if let Some(id) = to["saved"].as_str().and_then(|i| i.parse().ok()) { self.feature.act(Do::Open(id, Where::Here)) }
        if to["tab"] == "list" || to["spot"] == "levelling" { self.view(View::All, cx) }
        if to["spot"] == "levelling" {
            saved_tree::act(self, w, cx, |t, l| t.open(l, "Levelling"));
            let mut list = self.list(cx);
            list.only = None;
            if let Some(y) = self.saved.top_of(&list, &Place::Folder("Levelling".into())) { self.scroll.set_offset(point(px(0.), -y)) }
        }
    }
    fn shown(&mut self, on: bool, cx: &mut Context<Self>) {
        self.seen = on;
        if on { self.feature.act(Do::ListShown) }
        self.hear(cx);
        cx.notify();
    }
    fn back_out(&mut self, _: &mut Window, cx: &mut Context<Self>) -> bool {
        let field = self.saved.back_out(cx);
        let out = field || self.picking.take().is_some();
        if out { cx.notify() }
        out
    }
    fn search_box(&self) -> Option<Entity<Field>> { Some(self.filter.clone()) }
}

impl Render for SearchesWindow {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let root = div().flex().flex_col().flex_auto().min_h_0().body(MD);
        let Some(s) = self.state() else { return root };
        let typed = self.typed(cx);
        if self.pictures.len() > s.saved.searches.len() { let all: HashSet<i64> = s.saved.searches.iter().map(|x| x.id).collect(); self.pictures.retain(|id, _| all.contains(id)) }
        let list = saved_tree::rows(self, w, cx);
        let empty = self.saved.is_empty();
        let head = || div().flex().flex_none().gap(px(8.)).pt(px(4.)).pb(px(2.)).pl(px(PAD)).pr(px(40.)).label(SM).text_color(DIM).child(div().mr_auto().child("Name"))
            .children(["Opened", "Times"].map(|x| div().flex_none().w(woke_ui::look::wide(line::COLUMN)).text_right().child(x)));
        let side = div().flex().flex_col().flex_1().min_w_0().min_h_0()
            .when(!typed.is_empty(), |d| d.child(div().flex_none().px(px(PAD)).pt(px(4.)).text_size(XS).text_color(FAINT).child("Searching every folder")))
            .when(!empty, |d| d.child(head()))
            .child(div().placed("list").flex().flex_col().flex_auto().min_h_0().overflow_y_scroll().track_scroll(&self.scroll).child(list).when(empty, |d| d.child(self.nothing(&s, &typed, cx))));
        root.child(div().placed("filter").flex_none().px(px(8.)).pt(px(8.)).pb(px(6.)).child(search(&self.filter, 0., w, cx)))
            .child(div().flex().flex_auto().min_h_0().child(self.rail(&s, !typed.is_empty(), cx)).child(side))
    }
}
