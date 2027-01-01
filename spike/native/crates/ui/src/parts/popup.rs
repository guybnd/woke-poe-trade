//! One popup at a time over the window: menus and popovers. What it draws is
//! asked for on every frame, so it shows things as they are now.
use crate::{beside::Beside as _, places::Placed as _};
use super::On;
use super::bits::{NONE, Spot, keys};
use super::menu_signs;
use super::reach::{typing, walk};
use gpui::{AnyElement, App, Bounds, Context, Entity, EventEmitter, FocusHandle, KeyDownEvent, Pixels, Point, Rgba, ScrollHandle, SharedString, Window, anchored, canvas, deferred, div, prelude::*, px};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::{Duration, Instant};
use super::look::*;
use crate::widgets::tip;

type Draw = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>;
/// A menu's lines as last drawn, and the one that is lit: by the arrows, by typing its first letters, or by the mouse.
#[derive(Default)]
struct Lines { drawn: RefCell<Vec<Line>>, lit: Cell<Option<usize>>, /** What that one said when it was drawn last. */ was: RefCell<Option<SharedString>>, /** It's a dropdown's: opens on the one chosen, and Space takes one too. */ choice: Cell<bool>, /** The keyboard was handed to it. */ begun: Cell<bool>, scroll: ScrollHandle, /** What stands over the lines. */ over: Cell<usize>, typed: RefCell<Option<(String, Instant)>>, most: Cell<Pixels> }
struct Line { label: SharedString, chosen: bool, act: Option<On<()>> }
thread_local! {
    /** The popup that is being drawn. */ static DRAWN: RefCell<Option<Rc<Lines>>> = const { RefCell::new(None) };
}
/// What was opened, in any window: asked whether it still is.
#[derive(Default)]
struct Opened(Vec<gpui::WeakEntity<Popups>>);
impl gpui::Global for Opened {}
/// A menu or a list of suggestions can be seen somewhere: Up and Down are for that. One with nothing in it doesn't count.
pub fn any_open(cx: &App) -> bool { cx.try_global::<Opened>().is_some_and(|o| o.0.iter().any(|p| p.upgrade().is_some_and(|p| { let p = p.read(cx); p.any() && p.seen.get() }))) }
/// Letters typed this close after each other are one word.
const TOGETHER: Duration = Duration::from_millis(1000);
/// As far as Page Up and Page Down go.
const PAGE: usize = 10;
impl Lines {
    fn can(&self, i: usize) -> bool { self.drawn.borrow().get(i).is_some_and(|l| l.act.is_some()) }
    fn light(&self, i: usize) { self.lit.set(Some(i)); self.scroll.scroll_to_item(self.over.get() + i) }
    /// The next that can be taken, round and round. None lit yet: down begins at the top, up at the bottom.
    fn step(&self, down: bool) {
        let n = self.drawn.borrow().len();
        let from = self.lit.get().filter(|i| *i < n).unwrap_or(if down { n.wrapping_sub(1) } else { 0 });
        if let Some(i) = (1..=n).map(|k| if down { (from + k) % n } else { (from + n - k) % n }).find(|i| self.can(*i)) { self.light(i) }
    }
    /// The nearest that can be taken `by` lines on, no further than the ends.
    fn jump(&self, by: isize) {
        let can: Vec<usize> = (0..self.drawn.borrow().len()).filter(|i| self.can(*i)).collect();
        let Some(last) = can.len().checked_sub(1) else { return };
        let at = self.lit.get().and_then(|l| can.iter().position(|i| *i == l)).unwrap_or(0);
        self.light(can[at.saturating_add_signed(by).min(last)]);
    }
    /// A letter more. The same one again and again goes through all that begin with it.
    fn letter(&self, c: &str) {
        let mut typed = self.typed.borrow_mut();
        let word = typed.take().filter(|t| t.1.elapsed() < TOGETHER).map_or(String::new(), |t| t.0) + &c.to_lowercase();
        let first = word.chars().next();
        let same = word.chars().all(|c| Some(c) == first);
        let look = if same { first.map_or(String::new(), String::from) } else { word.clone() };
        *typed = Some((word, Instant::now()));
        let drawn = self.drawn.borrow();
        let n = drawn.len();
        // A new letter leaves the lit one, a word that goes on may stay on it.
        let from = self.lit.get().map_or(0, |l| l + usize::from(same));
        let found = (0..n).map(|k| (from + k) % n).find(|i| drawn[*i].act.is_some() && drawn[*i].label.trim_start().to_lowercase().starts_with(&look));
        if let Some(i) = found { self.light(i) }
    }
    fn typing(&self) -> bool { self.typed.borrow().as_ref().is_some_and(|t| t.1.elapsed() < TOGETHER) }
}
#[derive(Clone)]
struct Open { id: SharedString, /** The button it came from, when many open one of this name. */ by: Option<SharedString>, at: Point<Pixels>, draw: Draw, lines: Rc<Lines> }
impl Open { fn new(id: SharedString, at: Point<Pixels>, draw: impl Fn(&mut Window, &mut App) -> AnyElement + 'static) -> Open { Open { id, by: None, at, draw: Rc::new(draw), lines: Rc::default() } } }
/// The keyboard while a menu is open, and who had it before.
struct Keyboard { of: FocusHandle, before: Option<FocusHandle> }
pub struct Popups { open: Option<Open>, keyboard: Option<Keyboard>, shut: Option<(SharedString, Instant)>, /** Where it was drawn, in the window's own pixels. */ at: Bounds<Pixels>, /** The last drawing had something in it: a list that finds nothing is open and draws nothing. */ seen: Rc<Cell<bool>> }

/// What a menu's line did, for the note at the foot of the window the menu is in, with what Undo does.
pub struct Did(pub SharedString, pub Option<On<()>>);
impl EventEmitter<Did> for Popups {}

impl Popups {
    /// `of`: what its menus show; an open one is drawn anew when that changes.
    pub fn new<T: 'static>(of: &Entity<T>, cx: &mut Context<Self>) -> Popups {
        cx.observe(of, |_, _, cx| cx.notify()).detach();
        Popups::alone()
    }
    pub fn alone() -> Popups {
        Popups { open: None, keyboard: None, shut: None, at: Bounds::default(), seen: Rc::default() }
    }
    /// Opens it, or closes it when it's the one open.
    pub fn toggle(&mut self, id: impl Into<SharedString>, at: Point<Pixels>, cx: &mut Context<Self>, draw: impl Fn(&mut Window, &mut App) -> AnyElement + 'static) {
        let id = id.into();
        // The press that got here already closed it.
        let same = self.shut.take().is_some_and(|(was, at)| was == id && at.elapsed() < Duration::from_millis(400)) || self.is_open(&id);
        self.open = (!same).then(|| Open::new(id, at, draw));
        self.opened(cx);
        cx.notify();
    }
    /// A click on `button`, which opens a menu that others open too: whether it was that one's, and is shut now. Else `came_from` once it's open.
    pub fn shut_by(&mut self, button: &str, cx: &mut Context<Self>) -> bool {
        // The press that got here already closed it.
        if self.shut.take().is_some_and(|(was, at)| was == button && at.elapsed() < Duration::from_millis(400)) { return true }
        let open = self.open.as_ref().is_some_and(|o| o.by.as_deref() == Some(button));
        if open { self.close(cx); self.shut = None }
        open
    }
    pub fn came_from(&mut self, button: SharedString) { if let Some(o) = &mut self.open { o.by = Some(button) } }
    /// Opens it, in place of what is open.
    pub fn show(&mut self, id: impl Into<SharedString>, at: Point<Pixels>, cx: &mut Context<Self>, draw: impl Fn(&mut Window, &mut App) -> AnyElement + 'static) {
        self.open = Some(Open::new(id.into(), at, draw));
        self.opened(cx);
        cx.notify();
    }
    fn opened(&self, cx: &mut Context<Self>) {
        let me = cx.weak_entity();
        let all = &mut cx.default_global::<Opened>().0;
        all.retain(|p| p.upgrade().is_some() && *p != me);
        if self.any() { all.push(me) }
    }
    /// The open one stands here instead: it was opened in a part drawn at another size.
    pub fn put(&mut self, at: Point<Pixels>) { if let Some(o) = &mut self.open { o.at = at } }
    pub fn is_open(&self, id: &str) -> bool { self.open.as_ref().is_some_and(|o| o.id == id) }
    pub fn any(&self) -> bool { self.open.is_some() }
    /// Where the open one is, for what must stay out from over it.
    pub fn place(&self) -> Option<Bounds<Pixels>> { self.open.as_ref().map(|_| self.at).filter(|b| b.size.width > px(0.)) }
    /// Where it was drawn. Told again only when that changed.
    fn measure(&self, cx: &Context<Self>) -> impl IntoElement + use<> {
        let (me, seen) = (cx.entity().downgrade(), self.seen.clone());
        canvas(move |b, w, cx| {
            seen.set(b.size.width > px(0.) && b.size.height > px(0.));
            let real = b.map(|v| v * w.zoom());
            let me = me.clone();
            w.defer(cx, move |_, cx| { let _ = me.update(cx, |p, cx| if p.at != real { p.at = real; cx.notify() }); });
        }, |_, _, _, _| ()).absolute().top_0().left_0().size_full()
    }
    /// What was just opened is a dropdown's list: it begins at the line that is ticked.
    pub fn choice(&mut self) { if let Some(o) = &self.open { o.lines.choice.set(true) } }
    /// An open menu has the keyboard, and gives it back when it goes, unless what was picked took it.
    fn hand_over(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let is_menu = self.open.as_ref().is_some_and(|o| !o.lines.drawn.borrow().is_empty());
        if is_menu {
            let Some(o) = &self.open else { return };
            if o.lines.begun.replace(true) { return }
            let keyboard = self.keyboard.get_or_insert_with(|| Keyboard { of: cx.focus_handle(), before: None });
            let of = keyboard.of.clone();
            if !of.contains_focused(window, cx) { keyboard.before = window.focused(cx) }
            return window.defer(cx, move |w, cx| w.focus(&of, cx))
        }
        let Some(k) = &mut self.keyboard else { return };
        let had = k.of.contains_focused(window, cx);
        let Some(before) = k.before.take().filter(|_| had) else { return };
        window.defer(cx, move |w, cx| w.focus(&before, cx));
    }
    fn key(&mut self, e: &KeyDownEvent, w: &mut Window, cx: &mut Context<Self>) {
        let (Some(o), Some(k)) = (&self.open, &self.keyboard) else { return };
        let (lines, m, key) = (o.lines.clone(), e.keystroke.modifiers, e.keystroke.key.as_str());
        if lines.drawn.borrow().is_empty() || typing(w) || m.control || m.alt || m.platform { return }
        let of = k.of.clone();
        // The buttons over the lines: Left and Right walk them, and Up and Down where nothing else is there.
        let alone = !(0..lines.drawn.borrow().len()).any(|i| lines.can(i));
        let along = match key { "right" => Some(false), "left" => Some(true), "down" if alone => Some(false), "up" if alone => Some(true), "tab" => Some(m.shift), _ => None };
        match key {
            _ if along.is_some() => if lines.over.get() > 0 { lines.lit.set(None); walk(&of, along == Some(true), w, cx) },
            "up" | "down" => { lines.step(key == "down"); w.focus(&of, cx) }
            "home" => lines.jump(isize::MIN),
            "end" => lines.jump(isize::MAX),
            "pageup" => lines.jump(-(PAGE as isize)),
            "pagedown" => lines.jump(PAGE as isize),
            "escape" => { self.close(cx); self.shut = None }
            "space" if lines.typing() => lines.letter(" "),
            "enter" | "space" => {
                let picked = lines.lit.get().filter(|_| key == "enter" || lines.choice.get()).and_then(|i| lines.drawn.borrow().get(i)?.act.clone());
                // One of the buttons has the keyboard, and it's its key.
                let Some(act) = picked else { return };
                self.close(cx);
                // No press shut it: the next one opens it again.
                self.shut = None;
                w.defer(cx, move |w, cx| act((), w, cx));
            }
            _ => match e.keystroke.key_char.as_deref().filter(|c| c.chars().all(char::is_alphanumeric)) { Some(c) if !c.is_empty() => lines.letter(c), _ => return },
        }
        cx.stop_propagation();
        cx.notify();
    }
    pub fn close(&mut self, cx: &mut Context<Self>) {
        self.shut = self.open.take().map(|o| (o.by.unwrap_or(o.id), Instant::now()));
        cx.notify();
    }
}
impl Render for Popups {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let shown = self.open.clone().map(|Open { id, at, draw, lines, .. }| {
            let was = lines.lit.get().and_then(|i| lines.drawn.borrow().get(i).map(|l| l.label.clone()));
            *lines.was.borrow_mut() = was;
            lines.drawn.borrow_mut().clear();
            lines.most.set(window.viewport_size().height - px(16.));
            DRAWN.set(Some(lines.clone()));
            let inside = draw(window, cx);
            DRAWN.set(None);
            self.hand_over(window, cx);
            let of = self.keyboard.as_ref().filter(|_| !lines.drawn.borrow().is_empty()).map(|k| k.of.clone());
            // Only a menu moves: a popover is there at once, as today.
            let is_menu = !lines.drawn.borrow().is_empty();
            let named = SharedString::from(format!("{id} comes"));
            deferred(anchored().position(at).snap_to_window_with_margin(px(8.)).child(super::moves::came(named, if is_menu { super::moves::opens } else { gpui::Moving::new },
                div().placed(id).occlude().when_some(of, |d, of| d.track_focus(&of).on_key_down(cx.listener(Popups::key))).shuts_beside(cx, |this, cx| { let open = this.any() && this.seen.get(); this.close(cx); open }).child(inside).child(self.measure(cx))))).with_priority(10)
        });
        if self.open.is_none() { self.hand_over(window, cx) }
        div().absolute().top_0().left_0().children(shown)
    }
}

#[derive(Clone)]
pub enum Entry { Item(Item), Line, Head(SharedString), /** "Prices in", see `price::set_units`. */ Units }
#[derive(Clone)]
pub struct Item { label: SharedString, sign: Option<char>, art: Option<Rc<dyn Fn() -> AnyElement>>, ink: Option<Rgba>, title: Option<SharedString>, keys: Option<SharedString>, checked: bool, off: bool, act: Option<On<()>> }
/// A menu's line. `sign` is a Font Awesome icon; without one or a picture it gets the sign of its words, or its tick.
pub fn item(label: impl Into<SharedString>, act: On<()>) -> Item { Item { label: label.into(), sign: None, art: None, ink: None, title: None, keys: None, checked: false, off: false, act: Some(act) } }
impl Item {
    pub fn sign(mut self, sign: char) -> Item { self.sign = Some(sign); self }
    /// A picture in the sign's place, 18 wide.
    pub fn art(mut self, draw: impl Fn() -> AnyElement + 'static) -> Item { self.art = Some(Rc::new(draw)); self }
    pub fn ink(mut self, ink: Rgba) -> Item { self.ink = Some(ink); self }
    pub fn title(mut self, t: impl Into<SharedString>) -> Item { self.title = Some(t.into()); self }
    /// The key that does the same.
    pub fn keys(mut self, k: impl Into<SharedString>) -> Item { self.keys = Some(k.into()); self }
    pub fn checked(mut self, on: bool) -> Item { self.checked = on; self }
    pub fn off(mut self, off: bool) -> Item { self.off = off; self }
}
impl From<Item> for Entry { fn from(i: Item) -> Entry { Entry::Item(i) } }

/// A menu that only suggests: the keyboard stays in the box it's under.
pub fn suggested(popups: &Entity<Popups>, entries: Vec<Entry>) -> AnyElement { DRAWN.take(); menu(popups, entries) }
/// A menu, in the look of the app's right-click menus. A pick closes it.
pub fn menu(popups: &Entity<Popups>, entries: Vec<Entry>) -> AnyElement { menu_under(None, popups, entries) }
/// The same with something over its lines: an item's own buttons.
pub fn menu_under(top: Option<AnyElement>, popups: &Entity<Popups>, entries: Vec<Entry>) -> AnyElement {
    let (least, most) = if top.is_some() { (320., 420.) } else { (200., 320.) };
    let any = top.is_some() || entries.len() > 1;
    let keyed = DRAWN.take();
    if let Some(k) = &keyed {
        let chosen = |i: &Item| i.act.clone().filter(|_| !i.off);
        *k.drawn.borrow_mut() = entries.iter().map(|e| match e { Entry::Item(i) => Line { label: i.label.clone(), chosen: i.checked, act: chosen(i) }, _ => Line { label: "".into(), chosen: false, act: None } }).collect();
        // Lines came or went while it's open: the lit one stays the one that says the same.
        if let Some(was) = k.was.take() { let d = k.drawn.borrow(); if k.lit.get().and_then(|i| d.get(i)).is_none_or(|l| l.label != was) { k.lit.set(d.iter().position(|l| l.label == was)) } }
        k.over.set(usize::from(top.is_some()));
        if !k.begun.get() && k.choice.get() && let Some(i) = { let d = k.drawn.borrow(); d.iter().position(|l| l.chosen) } { k.light(i) }
    }
    let lit = keyed.as_ref().and_then(|k| k.lit.get());
    let mut after = false;
    let lines = entries.into_iter().enumerate().map(|(i, e)| {
        let below = std::mem::replace(&mut after, matches!(e, Entry::Item(_)));
        let e = match e {
            Entry::Units => return div().when(any, |d| d.border_t_1().border_color(LINE)).children(super::price::units_line(popups)).into_any_element(),
            Entry::Line => return div().h(px(1.)).flex_none().my(px(4.)).mx(px(2.)).bg(LINE).into_any_element(),
            Entry::Head(t) => return div().flex().flex_none().items_center().gap(px(7.)).px(px(8.)).pt(px(7.)).pb(px(3.)).label(MD).text_color(GOLD).when(i > 0, |d| d.mt(px(3.)).border_t_1().border_color(LINE))
                .children(menu_signs::of_head(&t).map(|s| icon(s, px(10.)).text_color(FRAME_HI))).child(t).into_any_element(),
            Entry::Item(i) => i,
        };
        let (own, on) = (e.art.is_some() || e.sign.is_some(), lit == Some(i) && !e.off);
        let sign = e.sign.or(e.checked.then_some('\u{f00c}')).or_else(|| menu_signs::of_line(&e.label));
        let (popups_, act) = (popups.clone(), e.act.filter(|_| !e.off));
        let lights = keyed.clone().filter(|_| !e.off).map(|k| (k, popups.clone()));
        let bad = e.ink == Some(DOWN);
        div().placed(i).flex().flex_none().items_center().gap(px(9.)).h(crate::look::row_height() + px(2.)).pl(px(6.)).pr(px(8.)).rounded(px(2.)).border_1().border_color(NONE)
            // A hairline from the line over it, never beside the lit one's frame.
            .when(below && !on, |d| d.shadow(vec![shadow(0., 1., 0., 0., Rgba { a: LINE.a * 0.75, ..LINE }, true)]))
            .when(e.off, |d| d.opacity(0.45)).when(!e.off, |d| d.cursor_pointer())
            .when(on, |d| d.bg(ACCENT_SOFT).border_color(Rgba { a: 0.6, ..GOLD }))
            .map(|d| match lights { Some((k, of)) => d.on_hover(move |over, _, cx| if *over && k.lit.replace(Some(i)) != Some(i) { of.update(cx, |_, cx| cx.notify()) }), None if !e.off => d.hover(|s| s.bg(ACCENT_SOFT).border_color(Rgba { a: 0.6, ..GOLD })), None => d })
            .child(div().relative().flex_none().size(crate::look::tall(22.)).flex().items_center().justify_center().rounded(px(2.)).border_1()
                .bg(if e.checked { ACCENT_SOFT } else { c(0x120e09) }).border_color(if e.checked || on { FRAME_HI } else { ca(0x6b5636, 0.55) }).text_color(if bad { DOWN } else if e.checked || on { GOLD_HI } else { GOLD })
                .map(|d| match (&e.art, sign) { (Some(art), _) => d.child(art()), (_, Some(s)) => d.child(icon(s, px(11.))), _ => d.child(icon('\u{f111}', px(4.)).opacity(0.6)) })
                .when(e.checked && own, |d| d.child(div().absolute().right(px(-4.)).bottom(px(-4.)).p(px(1.)).rounded(px(2.)).bg(PANEL_SOLID).child(icon('\u{f00c}', px(8.)).text_color(GOLD_HI)))))
            .child(div().relative().min_w_0().truncate().when_some(e.ink, |d, ink| d.text_color(ink)).children(crate::places::word(|| e.label.clone())).child(e.label))
            .children(e.keys.map(|k| div().flex_none().ml_auto().pl(px(12.)).child(keys(&k))))
            .when_some(e.title, |d, t| d.tooltip(tip(t)))
            .when_some(act, |d, act| d.on_click(move |_, w, cx| { popups_.update(cx, |p, cx| p.close(cx)); act((), w, cx) }))
            .into_any_element()
    }).collect::<Vec<_>>();
    let (most_high, scroll) = keyed.map_or((px(480.), None), |k| (k.most.get(), Some(k.scroll.clone())));
    // The sheet round it has 6 on each side.
    let list = div().placed("menu").min_w(px(least)).max_w(px(most)).max_h(most_high - px(12.)).overflow_y_scroll().when_some(scroll, |d, s| d.track_scroll(&s));
    crate::widgets::on_sheet(list.p(px(4.)).flex().flex_col().body(MD).text_color(FG).children(top).children(lines)).into_any_element()
}

/// Opens a popup under `spot` on a click.
pub fn opener(spot: &Spot, popups: &Entity<Popups>, id: String, draw: impl Fn(&Entity<Popups>) -> AnyElement + 'static) -> impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static { opens(false, spot, popups, id, draw) }
pub(super) fn opens(choice: bool, spot: &Spot, popups: &Entity<Popups>, id: String, draw: impl Fn(&Entity<Popups>) -> AnyElement + 'static) -> impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static {
    let (spot, popups, draw) = (spot.clone(), popups.clone(), Rc::new(draw));
    move |_, _, cx| {
        cx.stop_propagation();
        let (draw, inner) = (draw.clone(), popups.clone());
        popups.update(cx, |p, cx| { p.toggle(id.clone(), spot.under(), cx, move |_, _| draw(&inner)); if choice { p.choice() } });
    }
}
/// A menu at the mouse, as a right-click opens it.
pub fn open_menu(id: impl Into<SharedString>, entries: Vec<Entry>, at: Point<Pixels>, popups: &Entity<Popups>, cx: &mut App) { menu_at(false, id.into(), entries, at, popups, cx) }
/// The same from a button: a second click shuts it. `id`: that one button's.
pub fn click_menu(id: impl Into<SharedString>, entries: Vec<Entry>, at: Point<Pixels>, popups: &Entity<Popups>, cx: &mut App) { menu_at(true, id.into(), entries, at, popups, cx) }
fn menu_at(again: bool, id: SharedString, entries: Vec<Entry>, at: Point<Pixels>, popups: &Entity<Popups>, cx: &mut App) {
    let entries: Vec<Entry> = entries.into_iter().chain(super::price::offered(at)).collect();
    if entries.is_empty() { return }
    let (inner, entries) = (popups.clone(), Rc::new(entries));
    let draw = move |_: &mut Window, _: &mut App| menu(&inner, entries.to_vec());
    popups.update(cx, |p, cx| if again { p.toggle(id, at, cx, draw) } else { p.show(id, at, cx, draw) });
}
