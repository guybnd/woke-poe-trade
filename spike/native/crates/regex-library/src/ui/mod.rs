//! The Regex library's window (WidgetRegexLibrary.vue): the list in its folders,
//! a click puts a search into the game's box. The site that builds them stands
//! beside the list.
mod form;
mod site;

use crate::KIND;
use crate::feature::{Do, Regexes, Shown, first};
use crate::list::{Library, Sort, is_locked};
use crate::site::name as site_name;
use crate::starters::{most, patch};
use crate::text::can_negate;
use form::Form;
use futures::StreamExt;
use gpui::{AnyElement, App, ClickEvent, ClipboardItem, Context, Div, Entity, EventEmitter, FocusHandle, Focusable, IntoElement, Render, Rgba, ScrollHandle, SharedString, Task, Window, div, point, prelude::*, px, relative};
use serde_json::Value;
use std::sync::Arc;
use std::time::Duration;
use woke_base::text::trim;
use woke_feature::Handle;
use woke_tree::paths::is_under;
use woke_tree::{At as Place, Change, Kind, List};
use woke_ui::look::tall;
use woke_ui::parts::bits::{Spot, bare_icon, keys};
use woke_ui::parts::look::*;
use woke_ui::parts::on;
use woke_ui::parts::popup::{Entry, item};
use woke_ui::parts::reach::ByKey as _;
use woke_ui::parts::saved_tree::{self, Host, Line, SavedTree};
use woke_ui::parts::scrollbar::scrollbar;
use woke_ui::parts::search::search;
use woke_ui::parts::states::{chip, empty_with, no_match};
use woke_ui::places::{Placed as _, word};
use woke_ui::text_input::{Field, FieldEvent};
use woke_ui::widgets::{button, picture, tip, tip_acts};
use woke_window::{At, Body, Head, Say, Spec, Tall};

/// How long the frame shows a note, and Copy its tick.
const NOTE: Duration = Duration::from_millis(5200);
const COPIED: Duration = Duration::from_millis(1200);
/// So much of a search is on one line of its row, about.
const LINE_LETTERS: usize = 38;

pub struct RegexWindow {
    at: At,
    feature: Handle<Regexes>,
    focus: FocusHandle,
    saved: SavedTree,
    filter: Entity<Field>,
    /// The row clicked last: Shift picks from it, and a new one goes in its folder.
    selected: Option<i64>,
    /// Picked in the Ctrl + Space search: to be scrolled to.
    wanted: Option<i64>,
    form: Option<Form>,
    page: Option<site::Page>,
    copied: Option<(i64, Task<()>)>,
    scroll: ScrollHandle,
    sort: Spot,
    seen: bool,
    /// The last note handed to the frame, and the last search put there.
    told: u32,
    put: u32,
}
impl EventEmitter<Say> for RegexWindow {}
impl Focusable for RegexWindow { fn focus_handle(&self, _: &App) -> FocusHandle { self.focus.clone() } }

impl RegexWindow {
    pub fn new(at: At, feature: Handle<Regexes>, w: &mut Window, cx: &mut Context<Self>) -> RegexWindow {
        let mut rings = feature.watch();
        cx.spawn(async move |this, cx| while rings.next().await.is_some() { if this.update(cx, |this, cx| { this.hear(cx); cx.notify() }).is_err() { break } }).detach();
        let filter = cx.new(|cx| Field::new("Filter by name, tag, category…", w, cx));
        cx.subscribe(&filter, |this, _, e, cx| if matches!(e, FieldEvent::Changed) { this.saved.filtered(); cx.notify() }).detach();
        let saved = SavedTree::new(&at.popups, w, cx);
        let put = feature.state().and_then(|s| s.put).map_or(0, |p| p.0);
        RegexWindow { at, feature, focus: cx.focus_handle(), saved, filter, selected: None, wanted: None, form: None, page: None, copied: None, scroll: ScrollHandle::new(), sort: Spot::default(), seen: false, told: 0, put }
    }
    /// What there is to show, unless you have just gone to the other game.
    fn state(&self) -> Option<Arc<Shown>> { self.feature.state().filter(|s| s.poe2 == self.at.poe2) }
    fn hear(&mut self, cx: &mut Context<Self>) {
        let Some(s) = self.state().filter(|_| self.seen) else { return };
        // One just saved must be there, whatever the filter says.
        if let Some((n, id)) = s.put && n != self.put {
            self.put = n;
            if s.library.get(id).is_some_and(|r| !r.found(self.filter.read(cx).text())) { self.typed("", cx) }
        }
        let Some(note) = s.note.clone().filter(|n| n.n != self.told) else { return };
        self.told = note.n;
        let (n, feature) = (note.n, self.feature.clone());
        cx.emit(Say::Note(note.text.into(), note.undo.then(|| on(move |(), _: &mut Window, _: &mut App| feature.act(Do::Undo(n))))));
        let feature = self.feature.clone();
        cx.spawn(async move |_, cx| { cx.background_executor().timer(NOTE).await; feature.act(Do::NoteOver(n)) }).detach();
    }
    fn typed(&mut self, words: &str, cx: &mut Context<Self>) {
        self.filter.update(cx, |f, cx| f.set(words.to_string(), cx));
        self.saved.filtered();
        cx.notify();
    }
    /// The searches as the game takes them go to the clipboard, a line each.
    fn copy(&mut self, ids: &[i64], cx: &mut Context<Self>) {
        let Some(s) = self.state() else { return };
        cx.write_to_clipboard(ClipboardItem::new_string(s.library.lines(ids)));
        let [id] = ids else { return };
        self.copied = Some((*id, cx.spawn(async move |this, cx| { cx.background_executor().timer(COPIED).await; let _ = this.update(cx, |this, cx| { this.copied = None; cx.notify() }); })));
        cx.notify();
    }
    fn add(&mut self, folder: Option<String>, w: &mut Window, cx: &mut Context<Self>) {
        let Some(s) = self.state() else { return };
        let folder = folder.unwrap_or_else(|| s.library.new_goes_in(self.filter.read(cx).text(), self.selected));
        // One that is being written stays.
        if self.form.as_ref().is_none_or(|f| f.of.is_some()) { self.form = Some(Form::new(None, folder, w, cx)) }
        self.scroll.set_offset(point(px(0.), px(0.)));
        cx.notify();
    }
    fn edit(&mut self, id: i64, w: &mut Window, cx: &mut Context<Self>) {
        let Some(s) = self.state() else { return };
        let Some(r) = s.library.get(id) else { return };
        self.form = Some(Form::new(Some(r), String::new(), w, cx));
        cx.notify();
    }
    fn remove(&mut self, ids: Vec<i64>, w: &mut Window, cx: &mut Context<Self>) { self.done(vec![Change::Remove(ids)], w, cx) }
    /// A menu's line that does something here.
    fn says(&self, words: impl Into<SharedString>, sign: char, cx: &Context<Self>, f: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static) -> woke_ui::parts::popup::Item {
        let me = cx.weak_entity();
        item(words, on(move |(), w: &mut Window, cx: &mut App| { let _ = me.update(cx, |this, cx| f(this, w, cx)); })).sign(sign)
    }
    /// The form of one that is no row now: a new one, or one that went meanwhile. It's saved as a new one, so nothing typed is lost.
    fn loose<'a>(&'a self, l: &Library) -> Option<&'a Form> { self.form.as_ref().filter(|f| f.of.as_ref().is_none_or(|of| l.get(of.0).is_none())) }
    /// Scrolls to the wanted row and puts the keyboard on it, once its folder is open. After `rows`: they are known then.
    fn show_wanted(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let Some(at) = self.wanted.map(Place::Item) else { return };
        let Some(y) = self.saved.top_of(&self.list(cx), &at) else { return };
        self.wanted = None;
        self.scroll.set_offset(point(px(0.), -y));
        self.saved.focus(&at, w, cx);
    }
    fn nothing(&self, s: &Shown, cx: &mut Context<Self>) -> Option<Div> {
        let typed = self.filter.read(cx).text().to_string();
        if !s.library.all.is_empty() && !trim(&typed).is_empty() {
            let me = cx.weak_entity();
            return Some(no_match(&typed, None, on(move |(), _: &mut Window, cx: &mut App| { let _ = me.update(cx, |this, cx| this.typed("", cx)); })))
        }
        if !s.library.is_empty() || self.form.is_some() { return None }
        let site = site_name(s.poe2);
        Some(empty_with(Some(picture("/images/stash.png", 32.)), format!("No saved searches yet. Add one, or build one on {site} and save it from there."), vec![
            button("empty-new").reach().gap(px(5.)).child(icon('+', XS)).child("New").on_click(cx.listener(|this, _, w, cx| this.add(None, w, cx))).into_any_element(),
            button("empty-site").reach().child(format!("Open {site}")).tooltip(tip(format!("Opens {site} beside the list"))).on_click(cx.listener(|this, _, _, cx| this.open_site(cx))).into_any_element(),
        ]).placed("no-regexes-at-all").map(|d| div().child(d)))
    }
}

/// A small chip in one colour, for what is wrong or old.
fn mark(id: &'static str, sign: Div, words: String, ink: Rgba, says: String) -> AnyElement {
    chip(false).placed(id).gap(px(3.)).text_color(ink).border_color(Rgba { a: 0.55, ..ink }).child(sign).child(words).tooltip(tip(says)).into_any_element()
}

impl Host for RegexWindow {
    fn saved(&mut self) -> &mut SavedTree { &mut self.saved }
    fn list(&self, cx: &App) -> List<'static> {
        self.state().map_or_else(|| List::new(vec![], Default::default()), |s| s.library.tree(self.filter.read(cx).text(), self.selected, self.form.as_ref().and_then(|f| f.of.as_ref()).map(|f| f.0)))
    }
    fn done(&mut self, all: Vec<Change>, _: &mut Window, cx: &mut Context<Self>) {
        let mut rest = vec![];
        for c in all {
            match c {
                Change::Select(id) => self.selected = id,
                Change::Copy(ids) => self.copy(&ids, cx),
                Change::Remove(ids) => {
                    if self.form.as_ref().and_then(|f| f.of.as_ref()).is_some_and(|f| ids.contains(&f.0)) { self.form = None }
                    self.saved.forget(&ids);
                    rest.push(Change::Remove(ids));
                }
                c => rest.push(c),
            }
        }
        if !rest.is_empty() { self.feature.act(Do::Tree(rest)) }
        cx.notify();
    }
    fn editor(&mut self, id: i64, w: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let form = self.form.as_ref().filter(|f| f.of.as_ref().is_some_and(|f| f.0 == id))?;
        Some(form.draw(w, cx))
    }
    fn guess(&mut self, id: i64) -> f32 {
        let Some(s) = self.state() else { return 32. };
        s.library.get(id).map_or(32., |r| if r.name.is_empty() { 32. } else if r.typed.chars().count() > LINE_LETTERS { 66. } else { 50. })
    }
    fn line(&mut self, id: i64, _: &mut Window, cx: &mut Context<Self>) -> Line {
        let Some(s) = self.state() else { return Line::default() };
        let Some(r) = s.library.get(id) else { return Line::default() };
        let (marks, says) = (r.marks(), r.says());
        let name: SharedString = r.shown().to_string().into();
        let mut inside = vec![div().placed("name").relative().flex_initial().min_w_0().truncate().children(word(|| name.clone())).child(name).tooltip(tip_acts(says.clone(), vec![], None)).into_any_element()];
        if r.negate && can_negate(&r.text) { inside.push(chip(false).placed("without").child("not").tooltip(tip("Highlights items WITHOUT this")).into_any_element()) }
        // A name needs some room too; the hover has every tag.
        let tags = if marks.old.is_some() || marks.too_long { 1 } else { 2 };
        inside.extend(r.tags.iter().take(tags).map(|t| chip(false).child(t.clone()).into_any_element()));
        if let Some(old) = &marks.old { inside.push(mark("old-patch", outline_icon('\u{f017}', XS), old.clone(), WARN, format!("Saved in {old}: mods may be worded differently in {}", patch()))) }
        if marks.too_long { inside.push(mark("too-long", icon('\u{f0c4}', XS), marks.length.to_string(), DOWN, format!("Too long: {} of {} characters. The game cuts the search off at {}", marks.length, most(), most()))) }
        if let Some(k) = r.hotkey.as_ref().filter(|_| s.keys) { inside.push(div().flex().flex_none().ml_auto().child(keys(k)).into_any_element()) }
        let no_key = s.keys && r.hotkey.is_none();
        let mut under = vec![];
        if !r.name.is_empty() { under.push(div().id("typed").w_full().min_w_0().mono(XS).text_color(DIM).text_ellipsis().line_clamp(2).child(r.typed.clone()).tooltip(tip(says)).into_any_element()) }
        if let Some(full) = marks.meter {
            under.push(div().placed("meter").w_full().h(px(2.)).mt(px(3.)).mb(px(1.)).rounded(px(1.)).bg(LINE).overflow_hidden().child(div().h_full().w(relative(full)).bg(if marks.too_long { DOWN } else { WARN })).tooltip(tip(format!("{} of {} characters", marks.length, most()))).into_any_element())
        }
        let copied = self.copied.as_ref().is_some_and(|c| c.0 == id);
        let copy = div().placed("copy").flex().flex_none().items_center().justify_center().size(px(22.)).rounded(px(2.)).text_color(if copied { UP } else { DIM }).cursor_pointer().reach().hover(|s| s.bg(PANEL_2).text_color(if copied { UP } else { FG }))
            .child(if copied { icon('\u{f00c}', XS) } else { outline_icon('\u{f0c5}', XS) }).tooltip(tip("Copy to clipboard"));
        Line {
            inside, under,
            on_hover: no_key.then(|| div().placed("add-key").flex_none().mr(px(2.)).px(px(5.)).border_1().border_dashed().border_color(LINE_STRONG).rounded(px(2.)).num(XS).text_color(DIM).cursor_pointer().reach().hover(|s| s.text_color(FG)).child("+ key")
                .tooltip(tip("Give it a hotkey: press it in game and the string goes into the stash search")).on_click(cx.listener(move |this, _: &ClickEvent, w, cx| { cx.stop_propagation(); this.edit(id, w, cx) })).into_any_element()).into_iter().chain([
                bare_icon("edit", '\u{f304}').tooltip(tip("Edit")).on_click(cx.listener(move |this, _: &ClickEvent, w, cx| { cx.stop_propagation(); this.edit(id, w, cx) })).into_any_element(),
                bare_icon("remove", '\u{f1f8}').tooltip(tip_acts("Remove (Undo for a moment after)", vec![], Some("Del".into()))).on_click(cx.listener(move |this, _: &ClickEvent, w, cx| { cx.stop_propagation(); this.remove(vec![id], w, cx) })).into_any_element(),
            ]).collect(),
            always: vec![copy.on_click(cx.listener(move |this, _: &ClickEvent, _, cx| { cx.stop_propagation(); this.copy(&[id], cx) })).into_any_element()],
            active: self.selected == Some(id),
        }
    }
    fn item_menu(&mut self, id: i64, group: Vec<i64>, cx: &mut Context<Self>) -> Vec<Entry> {
        if group.len() > 1 {
            let (n, copies, gone) = (group.len(), group.clone(), group);
            return vec![
                self.says(format!("Move {n} to folder"), '\u{f07c}', cx, move |this, w, cx| saved_tree::act(this, w, cx, |t, l| t.edit_group(l, id))).into(),
                self.says("Copy strings", '\u{f0c5}', cx, move |this, _, cx| this.copy(&copies, cx)).keys("Ctrl + C").into(),
                Entry::Line,
                self.says(format!("Remove {n} strings"), '\u{f1f8}', cx, move |this, w, cx| this.remove(gone.clone(), w, cx)).keys("Del").ink(DOWN).into(),
            ]
        }
        let tag = self.state().and_then(|s| s.library.get(id)?.tags.first().cloned());
        let mut out: Vec<Entry> = vec![
            self.says("Search stash", '\u{f002}', cx, move |this, _, _| this.feature.act(Do::Search(id))).keys("Enter").into(),
            self.says("Copy string", '\u{f0c5}', cx, move |this, _, cx| this.copy(&[id], cx)).keys("Ctrl + C").into(),
            self.says("Edit", '\u{f304}', cx, move |this, w, cx| this.edit(id, w, cx)).into(),
            self.says("Rename", '\u{f246}', cx, move |this, w, cx| saved_tree::act(this, w, cx, |t, l| t.edit(l, Place::Item(id), Kind::Rename))).keys("F2").into(),
            self.says("Move to folder", '\u{f07c}', cx, move |this, w, cx| saved_tree::act(this, w, cx, |t, l| t.edit(l, Place::Item(id), Kind::Move))).into(),
        ];
        out.extend(tag.map(|t| self.says(format!("Filter by \"{t}\""), '\u{f0b0}', cx, move |this, _, cx| this.typed(&t, cx)).into()));
        out.extend([Entry::Line, self.says("Remove", '\u{f1f8}', cx, move |this, w, cx| this.remove(vec![id], w, cx)).keys("Del").ink(DOWN).into()]);
        out
    }
    fn folder_menu(&mut self, path: &str, cx: &mut Context<Self>) -> Vec<Entry> {
        let (here, gone) = (path.to_string(), path.to_string());
        let new = self.says("New string here", '+', cx, move |this, w, cx| this.add(Some(here.clone()), w, cx));
        let remove = self.says("Remove folder", '\u{f1f8}', cx, move |this, _, cx| {
            let inside = this.state().and_then(|s| Some(is_under(&woke_tree::paths::clean(&s.library.get(this.form.as_ref()?.of.as_ref()?.0)?.folder), &gone))) == Some(true);
            if inside { this.form = None }
            this.feature.act(Do::RemoveFolder(gone.clone()));
            cx.notify();
        }).ink(DOWN).off(is_locked(path));
        saved_tree::folder_menu(path, vec![new.into()], Some(remove.into()), is_locked(path), cx)
    }
}

impl Body for RegexWindow {
    const KIND: &'static str = KIND;
    fn spec(_: bool) -> Spec { Spec { title: "Regex library", picture: Some("/images/stash.png"), width: 352., tall: Tall::Fits(0.7), least: (280., 200.) } }
    fn first(_: bool) -> Value { first() }
    fn head(&mut self, _: &mut Window, _: &mut Context<Self>) -> Head {
        let sort = self.state().map(|s| s.library.sort).unwrap_or_default();
        let feature = self.feature.clone();
        Head {
            keys: saved_tree::KEYS.into_iter().chain([("/", "Filter")]).collect(),
            buttons: vec![saved_tree::sorter(&self.sort, &self.at.popups, &Sort::ALL, sort, move |s| feature.act(Do::Sort(s))).into_any_element()], ..Head::default()
        }
    }
    fn beside(&mut self, w: &mut Window, cx: &mut Context<Self>) -> Option<woke_window::Beside> { self.site(w, cx) }
    fn go(&mut self, to: &Value, w: &mut Window, cx: &mut Context<Self>) {
        // An Atlas strategy's own.
        if let Some(folder) = to["folder"].as_str() {
            self.typed("", cx);
            saved_tree::act(self, w, cx, |t, l| t.open(l, folder));
            return cx.notify()
        }
        // Picked in the Ctrl + Space search.
        let Some((s, id)) = self.state().zip(to["saved"].as_str().and_then(|i| i.parse::<i64>().ok())) else { return };
        let Some(r) = s.library.get(id) else { return };
        self.typed("", cx);
        let folder = r.folder.clone();
        saved_tree::act(self, w, cx, |t, l| t.open(l, &folder));
        (self.selected, self.wanted) = (Some(id), Some(id));
        cx.notify();
    }
    fn shown(&mut self, on: bool, cx: &mut Context<Self>) {
        self.seen = on;
        self.hear(cx);
        cx.notify();
    }
    fn back_out(&mut self, w: &mut Window, cx: &mut Context<Self>) -> bool {
        let out = self.saved.back_out(cx) || self.drop_built() || { let open = self.form.is_some(); self.shut_form(w, cx); open };
        if out { cx.notify() }
        out
    }
    fn search_box(&self) -> Option<Entity<Field>> { Some(self.filter.clone()) }
}

impl Render for RegexWindow {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let root = div().flex().flex_col().flex_auto().min_h_0().body(MD);
        let Some(s) = self.state() else { return root };
        let rows = saved_tree::rows(self, w, cx);
        self.show_wanted(w, cx);
        let nothing = self.saved.is_empty().then(|| self.nothing(&s, cx)).flatten();
        let loose = self.loose(&s.library).map(|f| f.draw(w, cx));
        let site = site_name(s.poe2);
        let new = button("new").reach().flex_none().h(tall(24.)).gap(px(5.)).child(icon('+', XS)).child("New").tooltip(tip("Add a search string")).on_click(cx.listener(|this, _, w, cx| this.add(None, w, cx)));
        root.child(div().placed("filter").flex().flex_none().items_center().gap(px(6.)).px(px(12.)).pt(px(8.)).pb(px(6.)).child(div().flex_1().min_w_0().child(search(&self.filter, 0., w, cx))).child(new))
            .child(div().relative().flex().flex_col().flex_auto().min_h_0()
                .child(div().placed("list").flex().flex_col().flex_auto().min_h_0().overflow_y_scroll().track_scroll(&self.scroll).children(loose).child(rows).children(nothing))
                .child(scrollbar("list-bar", &self.scroll, w, cx)))
            .child(div().flex().flex_none().justify_end().px(px(12.)).py(px(6.)).border_t_1().border_color(LINE)
                .child(button("generate").reach().h(tall(22.)).gap(px(5.)).child(icon('\u{f35d}', XS)).child(format!("Generate on {site}")).tooltip(tip(format!("Opens {site} beside the list; save what you build straight into it"))).on_click(cx.listener(|this, _, _, cx| this.open_site(cx)))))
    }
}
