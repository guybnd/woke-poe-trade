//! A saved list in nested folders, drawn the same for every tool that has one
//! (Trade searches, Atlas strategies, the Regex library, PoB builds):
//! SavedTree.vue. What is done to it is worked out in crates/tree; the tool
//! says what its list is, what stands in an item's row, and applies the changes.
use crate::parts::moves::Folds as _;
use super::bits::Spot;
use super::in_sight::{Heights, in_sight_of};
use super::look::*;
use super::bits::icon_button;
use super::on;
use super::popup::{Entry, Popups, item, suggested, menu, open_menu, opener};
use crate::places::{Placed as _, spot, word};
use crate::text_input::{Field, FieldEvent, well};
use gpui::{AnyElement, App, ClickEvent, Context, Div, DragMoveEvent, Entity, FocusHandle, Focusable, KeyDownEvent, MouseButton, MouseDownEvent, Pixels, SharedString, Stateful, Subscription, Task, WeakEntity, Window, div, prelude::*, px, relative};
use std::collections::HashMap;
use std::rc::Rc;
use std::time::Duration;
use woke_tree::paths::{self, Arrow};
use woke_tree::{At, Change, Click, Key, Kind, List, Mark, Row, Tree};

/// The room at a row's ends, and how much further in a folder's contents are.
const PAD: f32 = 12.;
const STEP: f32 = 12.;
/// How long a folded folder has the mouse over it before it opens, with something held.
const HELD: Duration = Duration::from_millis(500);

/// A tool's window that has such a list. It keeps one `SavedTree` and draws `rows` where the list goes.
pub trait Host: Sized + 'static {
    /// Whether Backspace removes an item. Not where that throws a file away.
    const BACKSPACE: bool = true;
    fn saved(&mut self) -> &mut SavedTree;
    /// All of it, as it is now.
    fn list(&self, cx: &App) -> List<'static>;
    /// To apply and save, in the order they come. `Focus` never gets here.
    fn done(&mut self, all: Vec<Change>, w: &mut Window, cx: &mut Context<Self>);
    /// What stands in an item's row.
    fn line(&mut self, id: i64, w: &mut Window, cx: &mut Context<Self>) -> Line;
    /// A right-click on an item. `group`: it, or all that are picked with it.
    fn item_menu(&mut self, id: i64, group: Vec<i64>, cx: &mut Context<Self>) -> Vec<Entry>;
    /// A right-click on a folder: `folder_menu` has what every tool's has.
    fn folder_menu(&mut self, path: &str, cx: &mut Context<Self>) -> Vec<Entry>;
    /// A folder's own picture.
    fn folder_art(&mut self, _path: &str) -> Option<AnyElement> { None }
    /// Right under a folder's row.
    fn under_folder(&mut self, _path: &str, _: &mut Window, _: &mut Context<Self>) -> Option<AnyElement> { None }
    /// In place of an item's row, as high as it likes: the form it's changed in.
    fn editor(&mut self, _id: i64, _: &mut Window, _: &mut Context<Self>) -> Option<AnyElement> { None }
    /// How high its row will be, in plain pixels, before it was ever in sight. Only for a list with `Line::under`.
    fn guess(&mut self, _id: i64) -> f32 { ITEM }
    /// A key on an item that isn't one of the list's.
    fn item_key(&mut self, _id: i64, _: &KeyDownEvent, _: &mut Window, _: &mut Context<Self>) -> bool { false }
}
/// An item's row: what is in it, buttons that come up over its end under the mouse, and those always there.
#[derive(Default)]
pub struct Line { pub inside: Vec<AnyElement>, /** Under that, as high as it is. */ pub under: Vec<AnyElement>, pub on_hover: Vec<AnyElement>, pub always: Vec<AnyElement>, /** It's the one that's open. */ pub active: bool }

/// What of the list isn't saved.
pub struct SavedTree {
    tree: Tree,
    popups: Entity<Popups>,
    /// In place of the row that is renamed or moved.
    field: Entity<Field>,
    under: Spot,
    /// The rows the keyboard can be on.
    rows: HashMap<At, FocusHandle>,
    /// The folded folder that opens soon.
    held: Option<(String, Task<()>)>,
    /// The list as it is drawn: made once for all its rows.
    drawn: Rc<List<'static>>,
    heights: Heights,
    /// No row was drawn.
    empty: bool,
    _heard: Subscription,
}
impl SavedTree {
    pub fn new<H: Host>(popups: &Entity<Popups>, w: &mut Window, cx: &mut Context<H>) -> SavedTree {
        let field = cx.new(|cx| Field::new("", w, cx));
        let heard = cx.subscribe_in(&field, w, |h: &mut H, field, e: &FieldEvent, w, cx| match e {
            FieldEvent::Changed => folders(h, cx),
            FieldEvent::Submit | FieldEvent::Blur => { let said = field.read(cx).text().to_string(); finish(h, said, w, cx) }
            FieldEvent::Focus | FieldEvent::Step(_) | FieldEvent::Rest => {}
        });
        SavedTree { tree: Tree::default(), popups: popups.clone(), field, under: Spot::default(), rows: HashMap::new(), held: None, drawn: Rc::new(List::new(vec![], Default::default())), heights: Heights::default(), empty: true, _heard: heard }
    }
    /// Escape: the field goes with nothing changed, or what is held is let go. False: there was neither.
    pub fn back_out(&mut self, cx: &mut App) -> bool {
        if self.tree.editing.is_none() { return false }
        self.tree.cancel_edit();
        self.shut(cx);
        true
    }
    fn shut(&self, cx: &mut App) { self.popups.update(cx, |p, cx| if p.is_open(FOLDERS) { p.close(cx) }) }
    /// The words of the filter changed.
    pub fn filtered(&mut self) { self.tree.filtered() }
    /// These are gone from the list.
    pub fn forget(&mut self, ids: &[i64]) { self.tree.forget(ids) }
    /// Whether `rows` just drew none.
    pub fn is_empty(&self) -> bool { self.empty }
    /// How far down that row is, to scroll to it.
    pub fn top_of(&self, list: &List, at: &At) -> Option<Pixels> {
        let mut y = px(0.);
        for r in self.tree.rows(list) { if r.at == *at { return Some(y) } y += match r.at { At::Item(id) => self.heights.of(id, || height(&r.at)), _ => height(&r.at) } }
        None
    }
    /// The same in the list `rows` drew just now. The tool's own may be newer already, with rows that aren't
    /// on the screen: the keyboard put on one of those is lost.
    pub fn top_of_drawn(&self, at: &At) -> Option<Pixels> { self.top_of(&self.drawn, at) }
    /// The keyboard goes on from that row. It has to have been drawn. Not while a name is typed.
    pub fn focus(&self, at: &At, w: &mut Window, cx: &mut App) { if self.tree.editing.is_none() && let Some(row) = self.rows.get(at) { w.focus(row, cx) } }
}

const FOLDERS: &str = "saved-folders";
const ITEM: f32 = 32.;
fn height(at: &At) -> Pixels { crate::look::tall(match at { At::Item(_) => ITEM, _ => 28. }) }
/// The name the script and the ids know a row by.
fn key_of(at: &At) -> SharedString { match at { At::Item(id) => format!("saved-{id}"), At::Folder(p) => format!("folder-{p}"), At::New(p) => format!("new-in-{p}") }.into() }

/// Does something to the list: `f` works it out, the tool applies it.
pub fn act<H: Host>(h: &mut H, w: &mut Window, cx: &mut Context<H>, f: impl FnOnce(&mut Tree, &List) -> Vec<Change>) { try_act(h, w, cx, |t, l| Some(f(t, l))); }
/// False: it was nothing to do with the list.
fn try_act<H: Host>(h: &mut H, w: &mut Window, cx: &mut Context<H>, f: impl FnOnce(&mut Tree, &List) -> Option<Vec<Change>>) -> bool {
    let list = h.list(cx);
    let s = h.saved();
    let was = s.tree.editing.clone();
    let Some(all) = f(&mut s.tree, &list) else { return false };
    if let Some(e) = s.tree.editing.clone().filter(|e| Some(e) != was.as_ref()) {
        let field = s.field.clone();
        field.update(cx, |f, cx| { f.set_placeholder(if e.kind == Kind::Move { "Empty: the top" } else { "" }); f.set(e.start, cx) });
        w.focus(&field.focus_handle(cx), cx);
        field.update(cx, Field::select_all_text);
    }
    let (focus, all): (Vec<_>, Vec<_>) = all.into_iter().partition(|c| matches!(c, Change::Focus(_)));
    for c in &focus { if let Change::Focus(at) = c && let Some(row) = h.saved().rows.get(at).cloned() { w.focus(&row, cx) } }
    if !all.is_empty() { h.done(all, w, cx) }
    cx.notify();
    true
}
fn finish<H: Host>(h: &mut H, said: String, w: &mut Window, cx: &mut Context<H>) {
    let Some(e) = h.saved().tree.editing.clone() else { return };
    h.saved().shut(cx);
    let mine = h.saved().field.focus_handle(cx).is_focused(w);
    act(h, w, cx, |t, l| t.finish_edit(l, &said));
    // Enter: the keyboard goes on from the row.
    if mine && let Some(row) = h.saved().rows.get(&e.at).cloned() { w.focus(&row, cx) }
}
/// The folders that have what is typed, under the field that asks for one.
fn folders<H: Host>(h: &mut H, cx: &mut Context<H>) {
    let all = h.list(cx).all_folders();
    let s = h.saved();
    if s.tree.editing.as_ref().is_none_or(|e| e.kind != Kind::Move) { return }
    let typed = s.field.read(cx).text().trim().to_lowercase();
    let found: Vec<String> = all.into_iter().filter(|f| f.to_lowercase().contains(&typed)).take(40).collect();
    if found.is_empty() { return s.shut(cx) }
    let (me, inner, at) = (cx.weak_entity(), s.popups.clone(), s.under.under());
    s.popups.update(cx, |p, cx| p.show(FOLDERS, at, cx, move |_, _| suggested(&inner, found.iter().map(|f| {
        let (me, to) = (me.clone(), f.clone());
        item(f.clone(), on(move |(), w: &mut Window, cx: &mut App| { let _ = me.update(cx, |h, cx| finish(h, to.clone(), w, cx)); })).into()
    }).collect())));
}

/// The keys of every such list, for the window's "?".
pub const KEYS: [(&str, &str); 6] = [("F2", "Rename"), ("Del", "Remove (Undo for a moment after)"), ("Ctrl + C", "Copy"), ("Ctrl + Click", "Pick another row"), ("Shift + Click", "Pick the rows between"), ("Alt + Up", "Move it up (Alt + ↓: down)")];

/// The button in the title bar that sorts the list. `all`: your own order first.
pub fn sorter<S: Copy + PartialEq + 'static>(at: &Spot, popups: &Entity<Popups>, all: &'static [(S, &'static str)], now: S, set: impl Fn(S) + 'static) -> Stateful<Div> {
    let set = Rc::new(set);
    let name = all.iter().find(|s| s.0 == now).map_or("", |s| s.1);
    // Lit when the list isn't in your own order.
    icon_button("sort", '\u{f160}', format!("Sort: {name}")).when(now != all[0].0, |d| d.text_color(ACCENT)).relative().child(at.mark())
        .on_click(opener(at, popups, "sorts".into(), move |popups| menu(popups, all.iter().map(|(s, words)| {
            let (set, s) = (set.clone(), *s);
            item(*words, on(move |(), _: &mut Window, _: &mut App| if s != now { set(s) })).checked(s == now).into()
        }).collect())))
}

/// What a folder's menu has in every tool. `extra`: after Move. `remove`: its last line. `locked`: one the app keeps.
pub fn folder_menu<H: Host>(path: &str, extra: Vec<Entry>, remove: Option<Entry>, locked: bool, cx: &mut Context<H>) -> Vec<Entry> {
    let me = cx.weak_entity();
    let line = |words: &'static str, sign: char, f: fn(&mut Tree, &List, &str) -> Vec<Change>| {
        let (me, path) = (me.clone(), path.to_string());
        item(words, on(move |(), w: &mut Window, cx: &mut App| { let _ = me.update(cx, |h, cx| act(h, w, cx, |t, l| f(t, l, &path))); })).sign(sign)
    };
    let mut out: Vec<Entry> = vec![
        line("New folder inside", '\u{f65e}', |t, l, p| t.new_folder(l, p)).into(),
        line("Rename", '\u{f246}', |t, l, p| t.edit(l, At::Folder(p.into()), Kind::Rename)).keys("F2").off(locked).into(),
        line("Move", '\u{f07c}', |t, l, p| t.edit(l, At::Folder(p.into()), Kind::Move)).off(locked).into(),
    ];
    out.extend(extra);
    out.extend([
        Entry::Line,
        line("Sort this folder A to Z", '\u{f15d}', |t, l, p| t.sort(l, p)).into(),
        line("Fold all folders", '\u{f422}', |t, l, _| t.close_all(l)).into(),
        line("Open all folders", '\u{f424}', |t, l, _| t.open_all(l)).into(),
    ]);
    if let Some(r) = remove { out.extend([Entry::Line, r]) }
    out
}

/// What is dragged, under the mouse.
struct Dragged(SharedString);
impl Render for Dragged {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement { div().px(px(8.)).py(px(3.)).max_w(px(260.)).truncate().bg(crate::theme::POPUP).border_1().border_color(FRAME).rounded(px(2.)).body(MD).text_color(FG).child(self.0.clone()) }
}

/// The list. Put it in what scrolls.
pub fn rows<H: Host>(h: &mut H, w: &mut Window, cx: &mut Context<H>) -> Stateful<Div> {
    let list = Rc::new(h.list(cx));
    h.saved().drawn = list.clone();
    // Let go somewhere else, or Escape.
    if h.saved().tree.drag.is_some() && !cx.has_active_drag() { h.saved().tree.drag_end(); h.saved().held = None }
    let all = h.saved().tree.rows(&list);
    h.saved().empty = all.is_empty();
    for r in &all { h.saved().rows.entry(r.at.clone()).or_insert_with(|| cx.focus_handle().tab_index(0).tab_stop(true)); }
    // Those of rows that are gone go with them.
    if h.saved().rows.len() > all.len() * 2 + 50 { h.saved().rows.retain(|at, _| all.iter().any(|r| r.at == *at)) }
    h.saved().heights.keep(|id| list.items.iter().any(|i| i.id == id));
    let (editing, dragging, to_top) = { let t = &h.saved().tree; (t.editing.as_ref().map(|e| e.at.clone()), t.drag.is_some(), t.to_top()) };
    let mut out: Vec<AnyElement> = vec![];
    for r in all {
        if editing.as_ref() == Some(&r.at) { out.push(field_row(h, &r, w, cx)); continue }
        match &r.at {
            At::Item(id) => {
                let (me, id, depth) = (cx.weak_entity(), *id, r.depth);
                if let Some(form) = h.editor(id, w, cx) { out.push(form); continue }
                let (heights, guess) = (h.saved().heights.clone(), crate::look::tall(h.guess(id)));
                let focus = h.saved().rows[&r.at].clone();
                out.push(in_sight_of(id, focus, &heights, || guess, move |w, cx| me.update(cx, |h, cx| item_row(h, id, depth, w, cx)).unwrap_or_else(|_| div().into_any_element())).into_any_element());
            }
            At::Folder(p) => {
                out.push(folder_row(h, &r, p, cx));
                out.extend(h.under_folder(p, w, cx));
            }
            At::New(_) => {}
        }
    }
    div().placed("saved-rows").flex().flex_none().flex_col().w_full().children(out)
        .when(dragging, |d| d.child(div().relative().flex_none().h(px(24.)).when(to_top, |d| d.child(line().top_0()))))
        // Below the rows, but still in the list: the top level.
        .on_drag_move(cx.listener(|h: &mut H, e: &DragMoveEvent<At>, _, cx| {
            let p = e.event.position;
            if !e.bounds.contains(&p) { h.saved().tree.leave(); h.saved().held = None } else if p.y >= e.bounds.bottom() - px(24.) { h.saved().tree.over(None); h.saved().held = None }
            cx.notify();
        }))
        .on_drop(cx.listener(|h: &mut H, _: &At, w, cx| { cx.stop_propagation(); h.saved().held = None; act(h, w, cx, |t, l| t.drop(l)) }))
}
fn line() -> Div { div().absolute().left(px(4.)).right(px(4.)).h(px(2.)).rounded(px(1.)).bg(ACCENT) }

/// Dragged, dropped on, reached by the keyboard and right-clicked, the same for both kinds of row.
fn row<H: Host>(h: &mut H, at: &At, depth: usize, words: SharedString, cx: &mut Context<H>) -> Stateful<Div> {
    let mark = h.saved().tree.mark(at);
    let focus = h.saved().rows.entry(at.clone()).or_insert_with(|| cx.focus_handle().tab_index(0).tab_stop(true)).clone();
    let (over, held, keyed, right) = (at.clone(), at.clone(), at.clone(), at.clone());
    let me = cx.weak_entity();
    div().placed(key_of(at)).group(key_of(at)).relative().flex().flex_none().items_center().min_h(height(at)).w_full().pl(px(PAD + depth as f32 * STEP)).cursor_pointer()
        .track_focus(&focus).arrow_row().focus_visible(|s| s.shadow(vec![shadow(0., 0., 0., 1., ACCENT, true)]))
        // A faint line down the side of a folder's contents.
        .when(depth > 0, |d| d.child(div().absolute().top_0().bottom_0().left(px(PAD + (depth - 1) as f32 * STEP + 4.)).w(px(1.)).bg(LINE)))
        .when(mark == Some(Mark::Into), |d| d.bg(ACCENT_SOFT).text_color(FG).child(div().absolute().inset_0().border_1().border_dashed().border_color(ACCENT)))
        .when(mark == Some(Mark::Before), |d| d.child(line().top(px(-1.))))
        .when(mark == Some(Mark::After), |d| d.child(line().bottom(px(-1.))))
        .on_drag(at.clone(), move |_, _, _, cx| {
            let _ = me.update(cx, |h, cx| { let list = h.list(cx); h.saved().tree.drag(&list, &held); cx.notify() });
            cx.new(|_| Dragged(words.clone()))
        })
        .on_drag_move(cx.listener(move |h: &mut H, e: &DragMoveEvent<At>, w, cx| {
            if !e.bounds.contains(&e.event.position) { return }
            let y = (e.event.position.y - e.bounds.top()) / e.bounds.size.height.max(px(1.));
            h.saved().tree.over(Some((&over, y)));
            let list = h.list(cx);
            let waits = h.saved().tree.waits_on(&list).map(str::to_string);
            if waits.as_deref() == h.saved().held.as_ref().map(|x| x.0.as_str()) { return }
            h.saved().held = waits.map(|p| {
                let path = p.clone();
                (p, cx.spawn_in(w, async move |me: WeakEntity<H>, cx| {
                    cx.background_executor().timer(HELD).await;
                    let _ = me.update_in(cx, |h, w, cx| act(h, w, cx, |t, l| t.open(l, &path)));
                }))
            });
        }))
        .on_mouse_down(MouseButton::Right, cx.listener(move |h: &mut H, e: &MouseDownEvent, _, cx| {
            cx.stop_propagation();
            let entries = match &right {
                At::Item(id) => { let list = h.list(cx); let group = h.saved().tree.group(&list, *id); h.item_menu(*id, group, cx) }
                At::Folder(p) => h.folder_menu(p, cx),
                At::New(_) => return,
            };
            let popups = h.saved().popups.clone();
            open_menu("saved-menu", entries, e.position, &popups, cx);
        }))
        .on_key_down(cx.listener(move |h: &mut H, e: &KeyDownEvent, w, cx| {
            // A button in the row has its own.
            if !h.saved().rows.get(&keyed).is_some_and(|f| f.is_focused(w)) { return }
            let took = match (key(e).filter(|k| H::BACKSPACE || *k != Key::Backspace), &keyed) { (Some(k), at) => try_act(h, w, cx, |t, l| t.key(l, at, k)), (None, At::Item(id)) => h.item_key(*id, e, w, cx), _ => false };
            if took { cx.stop_propagation() }
        }))
}
fn key(e: &KeyDownEvent) -> Option<Key> {
    let m = e.keystroke.modifiers;
    let plain = !m.control && !m.alt && !m.shift && !m.platform;
    Some(match e.keystroke.key.as_str() {
        "up" if m.alt => Key::Arrow(Arrow::Up),
        "down" if m.alt => Key::Arrow(Arrow::Down),
        "left" if m.alt => Key::Arrow(Arrow::Left),
        "f2" if plain => Key::Rename,
        "delete" if plain => Key::Delete,
        "backspace" if plain => Key::Backspace,
        "c" if m.control && !m.alt && !m.shift => Key::Copy,
        _ => return None,
    })
}

fn item_row<H: Host>(h: &mut H, id: i64, depth: usize, w: &mut Window, cx: &mut Context<H>) -> AnyElement {
    let (at, list) = (At::Item(id), h.saved().drawn.clone());
    let picked = h.saved().tree.is_picked(id);
    let words = match h.saved().tree.group(&list, id).len() { 1 => list.items.iter().find(|i| i.id == id).map(|i| i.name.clone()).unwrap_or_default(), n => format!("{n} picked") };
    let l = h.line(id, w, cx);
    let name = key_of(&at);
    let on_hover = (!l.on_hover.is_empty()).then(|| div().absolute().top_0().bottom_0().right(relative(1.)).flex().items_center().gap(px(2.)).px(px(2.)).bg(PANEL_SOLID).rounded(px(2.)).border_1().border_color(LINE)
        .shadow(vec![shadow(-10., 0., 8., 2., PANEL_SOLID, false)]).invisible().group_hover(name, |s| s.visible()).children(l.on_hover));
    let lit = l.active || picked;
    let deep = !l.under.is_empty();
    row(h, &at, depth, words.into(), cx).gap(px(2.)).pr(px(6.)).border_b_1().border_color(LINE_SOFT).hover(|s| s.bg(ACCENT_SOFT))
        .when(lit, |d| d.bg(ACCENT_SOFT).child(div().absolute().top_0().bottom_0().left_0().w(px(2.)).bg(ACCENT)))
        .map(|d| {
            let line = div().flex().min_w_0().items_center().gap(px(8.)).children(l.inside);
            if l.under.is_empty() { d.h(height(&at)).child(line.flex_1()) } else { d.child(div().flex().flex_col().flex_1().min_w_0().gap(px(1.)).py(px(6.)).child(line).children(l.under)) }
        })
        .child(div().relative().flex().flex_none().items_center().gap(px(2.)).when(deep, |d| d.self_stretch()).children(on_hover).children(l.always))
        .on_click(cx.listener(move |h: &mut H, e: &ClickEvent, w, cx| {
            let m = e.modifiers();
            let click = Click { ctrl: m.control, shift: m.shift, again: e.click_count() > 1 };
            act(h, w, cx, |t, l| t.click(l, id, click))
        })).into_any_element()
}
fn folder_row<H: Host>(h: &mut H, r: &Row, path: &str, cx: &mut Context<H>) -> AnyElement {
    let name: SharedString = paths::leaf(path).to_string().into();
    let (art, p) = (h.folder_art(path), path.to_string());
    row(h, &r.at, r.depth, name.clone(), cx).folds(r.open).gap(px(6.)).pt(px(2.)).pr(px(PAD)).label(MD).text_color(DIM).hover(|s| s.text_color(FG))
        .child(div().flex_none().w(px(10.)).child(icon(if r.open { '\u{f078}' } else { '\u{f054}' }, XS))).children(art)
        .child(div().relative().min_w_0().truncate().children(word(|| name.clone())).child(name)).child(div().ml_auto().flex_none().num(MD).child(r.total.to_string()))
        .on_click(cx.listener(move |h: &mut H, _: &ClickEvent, w, cx| act(h, w, cx, |t, l| t.toggle(l, &p)))).into_any_element()
}
fn field_row<H: Host>(h: &mut H, r: &Row, w: &mut Window, cx: &mut Context<H>) -> AnyElement {
    let s = h.saved();
    let moves = s.tree.editing.as_ref().is_some_and(|e| e.kind == Kind::Move);
    let lit = s.field.read(cx).is_focused(w);
    div().flex().flex_none().items_center().gap(px(6.)).h(height(&r.at)).pl(px(PAD + r.depth as f32 * STEP)).pr(px(PAD)).child(div().flex_none().text_size(XS).text_color(FAINT).child(if moves { "Folder" } else { "Name" }))
        .child(well(lit).relative().flex().flex_1().min_w_0().items_center().h(crate::look::tall(22.)).px(px(6.)).children(spot(|| "saved-field")).child(s.under.mark()).child(div().flex_1().min_w_0().child(s.field.clone())))
        .into_any_element()
}
