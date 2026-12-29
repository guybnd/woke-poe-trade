//! Saving the search: the bookmark beside Trade, and its box to name it and pick
//! its folder (SaveSearchButton.vue). The app keeps the saved searches; the box
//! reads them when it opens and hands back what to save. Any window with a trade
//! search of its own can have one: `Saving::new`, `button`, and `layer` over it all.
use woke_ui::beside::Beside as _;
use woke_ui::places::Placed as _;
use super::Panel;
use gpui::{AnyElement, App, Bounds, Context, Div, Entity, EventEmitter, FocusHandle, Focusable, KeyDownEvent, MouseButton, Pixels, ScrollHandle, SharedString, Stateful, Subscription, Task, Window, anchored, canvas, deferred, div, point, prelude::*, px};
use serde_json::Value;
use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;
use woke_core::GameData;
use woke_price::saved_search::{NAME_MAX, SAVED_FROM_PRICE_CHECK, SavedList, ToSave, is_link, propose_name, save};
use woke_ui::text_input::{Field, FieldEvent, well};
use woke_ui::look;
use woke_ui::theme::*;
use woke_ui::widgets::{button, item_picture, tip};

/// The Trade searches window's settings (`woke-trade-searches`): calls back with
/// them, and saves them when that answers true.
pub type Searches = Rc<dyn Fn(&mut dyn FnMut(&mut Value) -> bool, &mut App)>;

/// What a press on a bookmark outside the panel's own parts does: where it stands, and the search's address.
pub(crate) type SaveAt = Rc<dyn Fn(Bounds<Pixels>, String, &mut Window, &mut App)>;

const WIDE: f32 = 352.;
/// How long the bookmark shows a tick.
const TICKED: Duration = Duration::from_millis(1500);

/// The bookmark and its box, for one window.
pub struct Saving { searches: Searches, open: Option<SaveBox>, saved: bool, _tick: Option<Task<()>> }
/// A search was saved, under this name.
pub struct Saved(pub String);
impl EventEmitter<Saved> for Saving {}

struct SaveBox {
    data: Arc<GameData>,
    /// The bookmark it hangs from.
    from: Bounds<Pixels>,
    /// Its own height, once drawn.
    high: Rc<Cell<Option<Pixels>>>,
    url: String,
    list: SavedList,
    proposed: String,
    name: Entity<Field>,
    /// The New box; `typing` while it's the one that counts.
    fresh: Entity<Field>,
    typing: bool,
    folder: String,
    replace: Option<i64>,
    picks: Option<usize>,
    /// The list was open as the mouse went down on its button.
    picks_was: bool,
    picks_focus: FocusHandle,
    scroll: ScrollHandle,
    _events: ([Subscription; 2], Subscription),
}
impl SaveBox {
    /// The Replace list: "New search", then every saved one.
    fn options(&self) -> Vec<(Option<i64>, String)> {
        std::iter::once((None, "New search".to_owned())).chain(self.list.replaceable().into_iter().map(|e| (Some(e.id), e.label()))).collect()
    }
    fn picked(&self) -> usize { self.options().iter().position(|o| o.0 == self.replace).unwrap_or(0) }
    fn fill(&mut self, cx: &mut App) {
        let (name, folder) = match self.replace.and_then(|id| self.list.by_id(id)) {
            Some(e) => (e.name.clone(), e.category.clone()),
            None => self.list.start(&self.url, &self.proposed),
        };
        self.name.update(cx, |f, cx| f.set(name, cx));
        // A folder that isn't listed (gone since) shows in the New box.
        self.typing = !self.list.folder_names().contains(&folder);
        let typed = if self.typing { folder.clone() } else { String::new() };
        self.fresh.update(cx, |f, cx| f.set(typed, cx));
        self.folder = folder;
    }
}

/// The bookmark. `press` gets where it stands.
pub fn bookmark(high: f32, saved: bool, press: impl Fn(Bounds<Pixels>, &mut Window, &mut App) + 'static) -> AnyElement {
    let at: Rc<Cell<Bounds<Pixels>>> = Default::default();
    let seen = at.clone();
    let mark = icon(if saved { '\u{f00c}' } else { '\u{f02e}' }, px(12.)).when(!saved, |d| d.font_family(if cfg!(windows) { "Font Awesome 6 Free" } else { "Font Awesome 6 Free Regular" }));
    div().placed("save-search").relative().flex().flex_none().items_center().justify_center().h(look::tall(high)).px(px(8.)).ml(px(4.)).border_1().border_color(LINE).rounded(px(2.)).cursor_pointer()
        .text_color(DIM).hover(|s| s.border_color(LINE_STRONG).bg(ACCENT_SOFT).text_color(FG))
        .tooltip(tip(if saved { "Saved to your trade searches" } else { "Save this search to your trade searches" }))
        .child(canvas(move |b, _, _| seen.set(b), |_, _, _, _| {}).absolute().size_full().top_0().left_0()).child(mark)
        .on_click(move |_, w, cx| press(at.get(), w, cx)).into_any_element()
}

impl Panel {
    /// Where searches are saved. Without it (Trade searches is switched off) there is no bookmark.
    pub fn with_searches(mut self, searches: Searches, cx: &mut Context<Self>) -> Panel {
        self.saving = Saving::new(searches, cx);
        if let Some(s) = &self.saving { cx.observe(s, |this: &mut Panel, _, cx| { this.saved_shown(cx); cx.notify() }).detach() }
        self.saved_shown(cx);
        self
    }
    fn open_save(&mut self, from: Bounds<Pixels>, url: String, proposed: String, w: &mut Window, cx: &mut Context<Self>) {
        let data = self.data.clone();
        if let Some(s) = &self.saving { s.update(cx, |s, cx| s.open(from, url, proposed, data, w, cx)) }
    }
    /// The bulk exchange's own bookmark: that search goes by the item's name.
    pub(crate) fn bulk_save(&self, cx: &mut Context<Self>) -> Option<(bool, SaveAt)> {
        let saved = self.saving.as_ref()?.read(cx).saved;
        let this = cx.weak_entity();
        Some((saved, Rc::new(move |at, url, w, cx| { let _ = this.update(cx, |this, cx| { let name = this.item.info.name.clone(); this.open_save(at, url, name, w, cx) }); })))
    }
    fn saved_shown(&self, cx: &mut Context<Self>) {
        let save = self.bulk_save(cx);
        if let Some(table) = self.bulk_table() { table.update(cx, |t, cx| { t.save = save; cx.notify() }) }
    }
    pub(crate) fn save_button(&self, high: f32, cx: &mut Context<Self>) -> Option<AnyElement> {
        let this = cx.weak_entity();
        Some(bookmark(high, self.saving.as_ref()?.read(cx).saved, move |at, w, cx| {
            let _ = this.update(cx, |this, cx| if let Some(url) = this.trade_link() {
                let name = propose_name(&this.item, this.stats(), this.preset().filters.map_tier);
                this.open_save(at, url, name, w, cx)
            });
        }))
    }
    pub(crate) fn shut_save(&mut self, cx: &mut Context<Self>) -> bool { self.saving.as_ref().is_some_and(|s| s.update(cx, |s, cx| s.shut(cx))) }
    pub(crate) fn save_layer(&mut self, w: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> { self.saving.clone()?.update(cx, |s, cx| s.layer_in(&self.frame.reach(), w, cx)) }
    #[cfg(test)]
    pub(crate) fn saving_is(&self, cx: &App) -> (bool, bool) { self.saving.as_ref().map_or((false, false), |s| { let s = s.read(cx); (s.saved, s.is_open()) }) }

    /// For off-screen drawing and tests: `save` presses the bookmark, `save=words` names
    /// it, `save-folder=name`, `save-new=name`, `save-replace=words`, `save-list`, `save-now`.
    pub(crate) fn save_step(&mut self, step: &str, text: &str, window: &mut Window, cx: &mut Context<Self>) {
        let Some(saving) = self.saving.clone() else { return };
        if step == "save" && !saving.read(cx).is_open() {
            let Some(url) = self.trade_link() else { return };
            let name = propose_name(&self.item, self.stats(), self.preset().filters.map_tier);
            let from = Bounds::new(point(self.frame.at.get().right() - px(58.), px(496.)), gpui::size(px(30.), px(24.)));
            return self.open_save(from, url, name, window, cx)
        }
        saving.update(cx, |s, cx| s.step(step, text, cx))
    }
}

impl Saving {
    /// None without a Trade searches window.
    pub fn new(searches: Searches, cx: &mut App) -> Option<Entity<Saving>> {
        let mut has = false;
        searches(&mut |w| { has = w.is_object(); false }, cx);
        has.then(|| cx.new(|_| Saving { searches, open: None, saved: false, _tick: None }))
    }
    pub fn is_open(&self) -> bool { self.open.is_some() }
    pub(crate) fn searches(&self) -> Searches { self.searches.clone() }
    /// For its bookmark: it shows a tick for a moment after a save.
    pub fn is_saved(&self) -> bool { self.saved }

    pub fn open(&mut self, from: Bounds<Pixels>, url: String, proposed: String, data: Arc<GameData>, window: &mut Window, cx: &mut Context<Self>) {
        if self.open.take().is_some() { return cx.notify() }
        if !is_link(&url) { return }
        let (mut list, poe2, searches) = (None, data.is_poe2(), self.searches.clone());
        searches(&mut |w| { list = SavedList::read(w, poe2); false }, cx);
        let Some(list) = list else { return };
        let name = cx.new(|cx| Field::new("", window, cx));
        let fresh = cx.new(|cx| Field::new(list.blank_folder(&url, None), window, cx));
        let events = [&name, &fresh].map(|f| cx.subscribe(f, |this: &mut Saving, field, e: &FieldEvent, cx| match e {
            FieldEvent::Submit => this.save_search(cx),
            FieldEvent::Changed => {
                let long = field.read(cx).text().chars().count() > NAME_MAX;
                if long && this.open.as_ref().is_some_and(|b| b.name == field) {
                    field.update(cx, |f, cx| { let cut: String = f.text().chars().take(NAME_MAX).collect(); f.set(cut, cx) });
                }
                cx.notify();
            }
            FieldEvent::Focus | FieldEvent::Blur | FieldEvent::Step(_) | FieldEvent::Rest => cx.notify(),
        }));
        // The game took the focus: never left standing over it.
        let gone = cx.observe_window_activation(window, |this, w, cx| if !w.is_window_active() && this.open.take().is_some() { cx.notify() });
        let mut b = SaveBox { data, from, high: Default::default(), url, list, proposed, name: name.clone(), fresh, typing: false, folder: String::new(), replace: None, picks: None, picks_was: false, picks_focus: cx.focus_handle(), scroll: ScrollHandle::new(), _events: (events, gone) };
        b.fill(cx);
        self.open = Some(b);
        window.focus(&name.focus_handle(cx), cx);
        name.update(cx, |f, cx| f.select_all_text(cx));
        cx.notify();
    }

    /// Esc: the Replace list first, then the box.
    pub fn shut(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(b) = &mut self.open else { return false };
        if b.picks.take().is_none() { self.open = None }
        cx.notify();
        true
    }

    fn save_search(&mut self, cx: &mut Context<Self>) {
        let Some(b) = &self.open else { return };
        let folder = if b.typing { b.fresh.read(cx).text().to_owned() } else { b.folder.clone() };
        let ask = ToSave { name: b.name.read(cx).text().to_owned(), folder, url: b.url.clone(), replace: b.replace };
        if ask.name.trim().is_empty() { return }
        let (searches, poe2) = (self.searches.clone(), b.data.is_poe2());
        let mut done = false;
        searches(&mut |w| { done = save(w, poe2, &ask); done }, cx);
        self.open = None;
        if done {
            self.saved = true;
            cx.emit(Saved(ask.name.trim().to_owned()));
            self._tick = Some(cx.spawn(async move |this, cx| {
                cx.background_executor().timer(TICKED).await;
                let _ = this.update(cx, |this, cx| { this.saved = false; cx.notify() });
            }));
        }
        cx.notify();
    }

    fn pick_replace(&mut self, id: Option<i64>, cx: &mut Context<Self>) {
        let Some(b) = &mut self.open else { return };
        (b.replace, b.picks) = (id, None);
        b.fill(cx);
        cx.notify();
    }

    /// The Replace list by keys: arrows, Home, End, Enter, or the first letter.
    fn replace_key(&mut self, e: &KeyDownEvent, cx: &mut Context<Self>) {
        let Some(b) = &mut self.open else { return };
        let options = b.options();
        let (n, open, picked) = (options.len(), b.picks, b.picked());
        let key = e.keystroke.key.as_str();
        let to = match (key, open) {
            ("down" | "up", None) => picked,
            ("down", Some(i)) => (i + 1) % n,
            ("up", Some(i)) => (i + n - 1) % n,
            ("home", Some(_)) => 0,
            ("end", Some(_)) => n - 1,
            ("enter" | "space", Some(i)) => { self.pick_replace(options[i].0, cx); return cx.stop_propagation() }
            ("enter" | "space", None) => picked,
            _ => {
                let m = e.keystroke.modifiers;
                let mut letters = key.chars();
                let (Some(k), None) = (letters.next(), letters.next()) else { return };
                if m.control || m.alt || m.platform { return }
                let starts = |o: &(Option<i64>, String)| o.1.to_lowercase().starts_with(k);
                let from = open.unwrap_or(picked);
                let Some(i) = options.iter().enumerate().position(|(i, o)| i > from && starts(o)).or_else(|| options.iter().position(starts)) else { return };
                if open.is_none() { self.pick_replace(options[i].0, cx); return cx.stop_propagation() }
                i
            }
        };
        b.picks = Some(to);
        b.scroll.scroll_to_item(to);
        cx.stop_propagation();
        cx.notify();
    }

    /// Tab goes on to the next field, Shift+Tab back.
    fn save_tab(&mut self, back: bool, window: &mut Window, cx: &mut Context<Self>) {
        let Some(b) = &mut self.open else { return };
        b.picks = None;
        let mut stops = vec![b.name.focus_handle(cx)];
        if b.typing { stops.push(b.fresh.focus_handle(cx)) }
        if !b.list.replaceable().is_empty() { stops.push(b.picks_focus.clone()) }
        let at = stops.iter().position(|f| f.is_focused(window));
        let to = match at { None => 0, Some(i) if back => (i + stops.len() - 1) % stops.len(), Some(i) => (i + 1) % stops.len() };
        window.focus(&stops[to], cx);
        cx.notify();
    }

    /// The box, over everything in the window.
    /// On a tool's own window, which feels the mouse everywhere it draws.
    pub fn layer(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> { self.layer_in(&Default::default(), window, cx) }
    pub(crate) fn layer_in(&mut self, within: &super::frame::Reach, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let b = self.open.as_ref()?;
        let named = !b.name.read(cx).text().trim().is_empty();
        let label = |s: &'static str| div().flex_none().w(look::wide(56.)).label(MD).text_color(DIM).child(s);
        let line = || div().flex().items_center().gap(px(8.));
        let field = |f: &Entity<Field>, cx: &App| well(f.read(cx).is_focused(window)).flex_1().min_w_0().h(look::tall(26.)).px(px(4.)).flex().items_center().child(f.clone());
        let chip = |id: SharedString, on: bool| -> Stateful<Div> {
            div().placed(id).flex().items_center().gap(px(4.)).max_w_full().h(look::tall(20.)).px(px(7.)).label(MD).border_1().rounded(px(2.)).cursor_pointer()
                .map(|d| if on { d.border_color(FRAME_HI).text_color(GOLD_HI).bg(CHIP_ON) } else { d.border_color(CHIP_LINE).text_color(DIM).bg(CHIP_GROUND) })
                .hover(|s| s.text_color(GOLD_HI).border_color(FRAME_HI))
        };
        let mut chips = b.list.folder_names().into_iter().enumerate().map(|(i, f)| {
            let art = b.list.folder_art(&f, &b.data);
            let to = f.clone();
            chip(format!("folder-{i}").into(), !b.typing && b.folder == f)
                .child(match &art { Some(a) => item_picture(a, 16.), None => icon(if f == SAVED_FROM_PRICE_CHECK { '\u{f02e}' } else { '\u{f07b}' }, px(12.)).into_any_element() })
                .child(div().min_w_0().truncate().child(f))
                .on_click(cx.listener(move |this, _, _, cx| if let Some(b) = &mut this.open { (b.folder, b.typing) = (to.clone(), false); cx.notify() })).into_any_element()
        }).collect::<Vec<_>>();
        chips.push(chip("folder-new".into(), b.typing).child(icon('\u{2b}', px(11.))).child("New").on_click(cx.listener(|this, _, w, cx| if let Some(b) = &mut this.open {
            if !b.typing { b.fresh.update(cx, |f, cx| f.set("", cx)) }
            b.typing = true;
            let to = b.fresh.focus_handle(cx);
            w.focus(&to, cx);
            cx.notify();
        })).into_any_element());
        let replaced = b.replace.and_then(|id| b.list.by_id(id));
        let any = !b.list.replaceable().is_empty();
        let row = |id, on: bool, picked: bool| div().placed(("replace", id)).flex().flex_none().items_center().gap(px(6.)).h(look::tall(24.)).px(px(8.)).label(MD).cursor_pointer()
            .when(on, |d| d.bg(ACCENT_SOFT)).when(picked, |d| d.text_color(GOLD));
        let list = b.picks.map(|lit| div().id("replace-list").debug_selector(|| "replace-list".into()).shuts_beside(cx, |this, _| this.open.as_mut().is_some_and(|b| b.picks.take().is_some())).w_full().max_h(px(192.)).overflow_y_scroll().track_scroll(&b.scroll).occlude().py(px(2.)).flex().flex_col()
            .bg(woke_ui::theme::POPUP).border_1().border_color(LINE_STRONG).rounded(px(2.)).shadow(vec![shadow(0., 10., 30., 0., ca(0, 0.6), false)])
            .children(b.options().into_iter().enumerate().map(|(i, (id, words))| row(i, i == lit, id == b.replace)
                .when(id.is_none(), |d| d.child(icon('\u{2b}', px(11.)).text_color(FAINT))).child(div().min_w_0().truncate().child(words))
                .on_hover(cx.listener(move |this, on: &bool, _, cx| if let (true, Some(b)) = (*on, &mut this.open) { b.picks = Some(i); cx.notify() }))
                .on_mouse_down(MouseButton::Left, |_, w, _| w.prevent_default())
                .on_click(cx.listener(move |this, _, _, cx| this.pick_replace(id, cx))))));
        let replace = any.then(|| line().child(label("Replace")).child(div().relative().flex_1().min_w_0()
            .child(well(b.picks_focus.is_focused(window)).placed("replace").track_focus(&b.picks_focus).h(look::tall(26.)).px(px(8.)).flex().items_center().gap(px(6.)).cursor_pointer()
                .child(icon('\u{f362}', px(12.)).text_color(FAINT)).child(div().flex_1().min_w_0().truncate().child(replaced.map_or("New search".into(), |e| e.label())))
                .child(icon('\u{f078}', px(11.)).text_color(FAINT))
                .on_key_down(cx.listener(|this, e: &KeyDownEvent, _, cx| this.replace_key(e, cx)))
                // Before the list hears of the press and shuts.
                .capture_any_mouse_down(cx.listener(|this, _, _, _| if let Some(b) = &mut this.open { b.picks_was = b.picks.is_some() }))
                .on_click(cx.listener(|this, _, w, cx| if let Some(b) = &mut this.open {
                    b.picks = if std::mem::take(&mut b.picks_was) || b.picks.is_some() { None } else { Some(b.picked()) };
                    if let Some(i) = b.picks { b.scroll.scroll_to_item(i) }
                    w.focus(&b.picks_focus.clone(), cx);
                    cx.notify();
                })))
            .children(list.map(|l| deferred(div().absolute().top(look::tall(28.)).left_0().right_0().child(super::frame::reaches(within, l))).with_priority(12)))));
        let will = b.list.will(&b.url, b.replace).map(|(mark, words, help)| line().child(label("")).child(div().placed("save-state").flex().items_center().gap(px(4.)).h(look::tall(20.)).px(px(7.)).label(MD).text_color(DIM)
            .bg(CHIP_GROUND).border_1().border_color(CHIP_LINE).rounded(px(2.)).tooltip(tip(help)).child(icon(mark, px(12.))).child(words)));
        let key = |k: &'static str| div().num(XS).px(px(5.)).h(look::tall(16.)).flex().items_center().rounded(px(2.)).border_1().border_color(CHIP_LINE).bg(CHIP_GROUND).text_color(DIM).child(k);
        let foot = line().mt(px(4.)).child(div().flex_1())
            .child(div().placed("save-cancel").flex().items_center().gap(px(6.)).h(look::tall(24.)).px(px(8.)).label(MD).text_color(DIM).cursor_pointer().hover(|s| s.text_color(FG)).child("Cancel").child(key("Esc"))
                .on_click(cx.listener(|this, _, _, cx| { this.open = None; cx.notify() })))
            .child(button("save-ok").child("Save").child(key("Enter"))
                .map(|d| if named { d.on_click(cx.listener(|this, _, _, cx| this.save_search(cx))) } else { d.opacity(0.5) }));
        // Under the bookmark, right edges lined up; over it when there is no room below.
        let (high, view) = (b.high.clone(), window.viewport_size());
        let tall = high.get();
        let below = b.from.bottom() + px(4.);
        let top = tall.filter(|t| below + *t > view.height - px(4.)).map_or(below, |t| (b.from.top() - t - px(4.)).max(px(4.)));
        let left = (b.from.right() - px(WIDE)).min(view.width - px(WIDE + 4.)).max(px(4.));
        let panel = div().placed("save-box").occlude().relative().w(px(WIDE)).pt(px(8.)).px(px(12.)).pb(px(12.)).flex().flex_col().gap(px(8.)).body(MD).text_color(FG)
            .when(tall.is_none(), |d| d.opacity(0.))
            .bg(woke_ui::theme::POPUP).border_1().border_color(LINE_STRONG).rounded(px(4.)).shadow(vec![shadow(0., 10., 30., 0., ca(0, 0.6), false)])
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_key_down(cx.listener(|this, e: &KeyDownEvent, w, cx| if e.keystroke.key == "tab" { this.save_tab(e.keystroke.modifiers.shift, w, cx); cx.stop_propagation() }))
            // Asked for after this drawing: a refresh during it does nothing.
            .child(canvas(move |b, w, cx| if high.replace(Some(b.size.height)) != Some(b.size.height) { w.defer(cx, |w, _| w.refresh()) }, |_, _, _, _| {}).absolute().size_full().top_0().left_0())
            .child(div().label(MD).text_color(GOLD).child(if b.list.saved_as(&b.url).is_some() { "Saved search" } else { "Save search" }))
            .child(line().child(label("Name")).child(field(&b.name, cx)))
            .child(line().items_start().child(label("Folder").line_height(px(22.))).child(div().id("save-folders").flex_1().min_w_0().max_h(px(104.)).overflow_y_scroll().flex().flex_wrap().gap(px(4.)).children(chips)))
            .when(b.typing, |d| d.child(line().child(label("New")).child(field(&b.fresh, cx))))
            .children(replace).children(will).child(foot);
        Some(div().child(deferred(anchored().position(point(px(0.), px(0.))).child(div().placed("save-back").occlude().w(view.width).h(view.height)
                .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| { this.open = None; cx.notify() })))).with_priority(10))
            .child(deferred(anchored().position(point(left, top)).child(super::frame::reaches(within, woke_ui::parts::moves::menu("box comes", panel)))).with_priority(11)).into_any_element())
    }

    fn step(&mut self, step: &str, text: &str, cx: &mut Context<Self>) {
        match step {
            "save-now" => self.save_search(cx),
            "save-replace" => if let Some(o) = self.open.as_ref().and_then(|b| b.options().into_iter().find(|o| o.1.contains(text))) { self.pick_replace(o.0, cx) },
            _ => if let Some(b) = &mut self.open { match step {
                "save" => b.name.update(cx, |f, cx| f.set(text.to_owned(), cx)),
                "save-folder" => (b.folder, b.typing) = (text.into(), false),
                "save-new" => { b.typing = true; b.fresh.update(cx, |f, cx| f.set(text.to_owned(), cx)) }
                _ => b.picks = Some(b.picked()),
            } },
        }
        cx.notify();
    }
}
