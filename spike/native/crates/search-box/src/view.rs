//! The box itself: its edge and place, the bar with the words, the pins, the
//! kinds and the foot; and the keys.
use crate::acts::{Press, pin_of};
use crate::draw::*;
use crate::given::Price;
use crate::keys::{self, Heard, Tail};
use crate::{By, Event, SearchBox};
use gpui::{relative, Context, CursorStyle, Div, KeyDownEvent, KeyUpEvent, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Point, SharedString, Stateful, Window, canvas, div, prelude::*, px};
use serde_json::Value;
use woke_base::place::{DRAG_FROM, Screen, Sides, Start, clamp_drag, stretched};
use woke_search::groups::Chip;
use woke_search::items::Corrupted;
use woke_search::lines::HELP;
use woke_ui::art;
use woke_ui::look::tall;
use woke_ui::parts::bits::{icon_button, keys as caps_of};
use woke_ui::parts::item::Named;
use woke_ui::parts::look::*;
use woke_ui::parts::reach::{typing, walk};
use woke_ui::places::Placed as _;
use woke_ui::text_input::{Delete, Paste, Submit, WordLeft, WordRight};
use woke_ui::widgets::tip;
use woke_window::place::{Anchor, Hold, Kept, most, standing};

/// Nothing lies under the solid part of the edge, but at the top the bar with the words has room of its own.
const INSET: f32 = 11.;
/// Its own size, and the least it can be made.
const WIDTH: f64 = 1056.;
const SHARE: f64 = 0.72;
const LEAST: (f64, f64) = (576., 288.);
/// The list's part of it.
const LIST: f32 = 352.;
/// How many of the foot's hints can go: finding in the stash, moving, the kinds, pinning.
const LESS: usize = 4;
const NEXT_TIME: &str = "search-from-game";

pub struct Drag { by: Option<Sides>, from: Point<Pixels>, start: Start, moving: bool }

/// Its place in the settings: in the middle near the top till it was moved.
pub fn kept(entry: &Value) -> Kept {
    let kept = Kept::read(entry);
    if Anchor::read(&entry["anchor"]).is_some() { kept } else { Kept { anchor: Anchor { hold: Hold { x: 0.5, y: 0. }, x: 50., y: 16. }, ..kept } }
}

impl SearchBox {
    pub(crate) fn money(&self) -> Money { Money { rates: self.given.as_ref().map(|g| g.rates()).unwrap_or_default(), poe2: self.model.poe2 } }

    // ---- the keys ----

    fn typing_here(&self, w: &Window, cx: &gpui::App) -> bool { self.field.read(cx).is_focused(w) }
    /// Once for each time it goes down: held, a key repeats.
    fn once(&mut self, key: &str, p: Press, cx: &mut Context<Self>) {
        if self.held.replace(key.into()).as_deref() != Some(key) { self.press(p, cx) }
    }
    fn key(&mut self, e: &KeyDownEvent, w: &mut Window, cx: &mut Context<Self>) {
        let k = &e.keystroke;
        let hotkey = self.given.as_ref().and_then(|g| g.entry()["hotkey"].as_str().map(String::from)).unwrap_or_default();
        if matches!(k.key.as_str(), "control" | "alt" | "shift" | "platform") { return }
        match self.tail.down(k, e.is_held, &hotkey, self.field.read(cx).text().is_empty()) {
            Heard::Shut => { cx.stop_propagation(); return self.shut(true, cx) }
            Heard::Taken => return cx.stop_propagation(),
            Heard::Other => {}
        }
        let m = k.modifiers;
        let (plain, ctrl) = (!m.modified(), m.control && !m.alt && !m.shift);
        // Tab goes round what is in the box, from anywhere in it.
        if k.key == "tab" && !m.control && !m.alt { cx.stop_propagation(); return walk(&self.root, m.shift, w, cx) }
        if !self.typing_here(w, cx) { return }
        if self.cog {
            // The cog's list is over the results, which take no keys meanwhile.
            if matches!(k.key.as_str(), "up" | "down") || k.key == "enter" && m.modified() { cx.stop_propagation() }
            return
        }
        let craft = self.craft_key().filter(|c| keys::is(k, c)).is_some();
        let press = match k.key.as_str() {
            "up" if plain => Press::Step(false),
            "down" if plain => Press::Step(true),
            _ if craft => Press::Craft,
            "enter" if m.alt => Press::Trade,
            "enter" if m.control => Press::Check,
            "f" if ctrl => Press::Stash,
            "p" if ctrl => Press::Pin,
            "c" if m.control && m.shift && !m.alt => Press::Copy,
            _ => return,
        };
        cx.stop_propagation();
        if let Press::Step(_) = press { self.press(press, cx) } else { self.once(&k.key, press, cx) }
    }
    fn key_up(&mut self, e: &KeyUpEvent, _: &mut Window, cx: &mut Context<Self>) {
        self.held = None;
        let hotkey = self.given.as_ref().and_then(|g| g.entry()["hotkey"].as_str().map(String::from)).unwrap_or_default();
        if self.tail.up(&e.keystroke, &hotkey) { self.shut(true, cx) }
    }
    fn enter(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        // A card's number box hands its number over itself; the keyboard comes back here.
        if !self.typing_here(w, cx) { return cx.defer_in(w, |b, w, cx| b.focus(w, cx)) }
        cx.stop_propagation();
        if self.cog { self.held = Some("enter".into()); return self.set_cog(false, cx) }
        self.once("enter", Press::Enter, cx)
    }
    fn chip_key(&mut self, on: bool, w: &mut Window, cx: &mut Context<Self>) {
        if !self.typing_here(w, cx) || self.cog || self.model.chips.len() < 2 { return }
        cx.stop_propagation();
        self.press(Press::Chip(on), cx)
    }
    fn delete(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let line = !self.searches() && self.model.entry().is_some_and(|e| e.line.is_some());
        if !self.typing_here(w, cx) || self.cog || !line { return }
        cx.stop_propagation();
        self.once("delete", Press::Remove, cx)
    }
    /// An item's text opens its price check.
    fn paste(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if !self.typing_here(w, cx) { return }
        let Some((g, text)) = self.given.as_ref().zip(cx.read_from_clipboard().and_then(|c| c.text())) else { return };
        let Some(item) = woke_pob::pasted::item_text(g.data(), &text) else { return };
        cx.stop_propagation();
        cx.emit(Event::CheckText(item));
        self.shut(false, cx)
    }

    // ---- its place ----

    fn size(&self, s: Screen, z: f64) -> (f64, f64) {
        let (wide, high) = most(self.kept.anchor, s);
        ((self.kept.size.0.unwrap_or(WIDTH) * z).min(wide), self.kept.size.1.map_or(SHARE * s.h, |h| h * z).min(high))
    }
    /// `at`: in the screen's pixels.
    fn grab(&mut self, by: Option<Sides>, at: Point<Pixels>, cx: &mut Context<Self>) {
        let (b, n) = (self.drawn.get(), |v: Pixels| f64::from(f32::from(v)));
        self.drag = Some(Drag { by, from: at, start: Start { left: n(b.origin.x), top: n(b.origin.y), width: n(b.size.width), height: n(b.size.height) }, moving: false });
        cx.notify();
    }
    fn drag_to(&mut self, at: Point<Pixels>, s: Screen, z: f64, cx: &mut Context<Self>) {
        let Some(d) = &mut self.drag else { return };
        let (dx, dy) = (f64::from(f32::from(at.x - d.from.x)), f64::from(f32::from(at.y - d.from.y)));
        if !d.moving && dx.hypot(dy) < if d.by.is_some() { 1. } else { DRAG_FROM } { return }
        d.moving = true;
        let to = match d.by {
            None => { let (dx, dy) = clamp_drag(d.start, dx, dy, s); Start { left: d.start.left + dx, top: d.start.top + dy, ..d.start } }
            Some(by) => stretched(d.start, by, (dx, dy), (LEAST.0 * z, LEAST.1 * z), s),
        };
        if let Some(by) = d.by {
            if by.x != 0 { self.kept.size.0 = Some((to.width / z).round()) }
            if by.y != 0 { self.kept.size.1 = Some((to.height / z).round()) }
        }
        self.kept.anchor = Anchor::of(self.kept.anchor.hold, to, s);
        cx.notify();
    }
    fn drop_it(&mut self, cx: &mut Context<Self>) {
        if self.drag.take().is_some_and(|d| d.moving) { let kept = self.kept; cx.emit(Event::Keep(std::rc::Rc::new(move |e| kept.write(e)))) }
        cx.notify();
    }
    /// Hears the mouse everywhere while it's dragged.
    fn ears(&self, s: Screen, z: f64, cx: &mut Context<Self>) -> Option<impl IntoElement + use<>> {
        self.drag.as_ref()?;
        let me = cx.entity();
        Some(canvas(|_, _, _| (), move |_, _, w, _| {
            let it = me.clone();
            w.on_mouse_event(move |e: &MouseMoveEvent, phase, _, cx| if phase.capture() {
                let held = e.pressed_button == Some(MouseButton::Left);
                it.update(cx, |b, cx| if held { b.drag_to(e.position, s, z, cx) } else { b.drop_it(cx) });
            });
            w.on_mouse_event(move |_: &MouseUpEvent, phase, _, cx| if phase.capture() { me.update(cx, |b, cx| b.drop_it(cx)) });
        }).absolute().size_0())
    }

    // ---- drawing ----

    fn pins(&self, cx: &mut Context<Self>) -> Option<Stateful<Div>> {
        let g = self.given.as_ref()?;
        // They follow the latest prices, and go while the league has none for them.
        let list = &g.shelf.prices().list;
        let lines = self.lines();
        if lines.pins.is_empty() { return None }
        let mut all: Vec<_> = lines.pins.iter().filter_map(|p| list.items.iter().find(|i| *i.name == *p.name && *i.kind == *p.kind && *i.variant == *p.variant)).cloned().collect();
        all.sort_by(|a, b| b.chaos.total_cmp(&a.chaos));
        if all.is_empty() { return None }
        let (money, many) = (self.money(), all.len() > 1);
        Some(div().placed("pins").flex().flex_none().gap(px(4.)).px(PAD).py(px(8.)).border_b_1().border_color(LINE).children(all.into_iter().enumerate().map(|(i, p)| {
            let top = i == 0 && many;
            let of = Named::new(p.name.clone()).kind(Some(p.kind.clone())).variant((!p.variant.is_empty()).then(|| p.variant.clone())).note("Remove from the comparison");
            let name = div().flex().gap(px(4.)).min_w_0().w_full().body(MD).child(div().min_w_0().truncate().text_color(ink(&p.kind)).child(SharedString::from(p.name.to_string())))
                .when(!p.variant.is_empty(), |d| d.child(div().min_w_0().truncate().text_color(DIM).child(SharedString::from(p.variant.to_string()))));
            woke_ui::parts::item::names(div().placed(("pin", i)), of, &self.popups, Vec::new).flex().flex_col().flex_1().min_w_0().gap(px(1.)).items_start().px(px(8.)).py(px(4.)).rounded(px(2.)).border_1().bg(PANEL_2).cursor_pointer()
                .border_color(if top { ACCENT } else { LINE }).when(top, |d| d.bg(ACCENT_SOFT)).when(!top, |d| d.hover(|s| s.border_color(LINE_STRONG)))
                .child(name).child(money.price(Some(p.chaos), true))
                .on_click(cx.listener(move |b, _, _, cx| { let pin = pin_of(&p); b.edit(move |l| l.pin(pin.clone()), cx) }))
        })).child(div().flex().items_center().child(icon_button("pins-clear", '\u{f00d}', "Clear the comparison").on_click(cx.listener(|b, _, _, cx| b.unpin_all(cx))))))
    }
    fn find_bar(&self, z: f64, cx: &mut Context<Self>) -> Div {
        let help = self.field.read(cx).text().trim() == HELP;
        let lit = |d: Stateful<Div>, on: bool| d.when(on, |d| d.text_color(ACCENT).bg(ACCENT_SOFT));
        let (next, says, word) = match self.corrupted {
            Corrupted::Any => (Corrupted::Only, "Corrupted gems are shown\n[[Click]] to show only them", None),
            Corrupted::Only => (Corrupted::Hide, "Only corrupted gems\n[[Click]] to hide them", Some("Only")),
            Corrupted::Hide => (Corrupted::Any, "Corrupted gems are hidden\n[[Click]] to show everything", Some("Hidden")),
        };
        let only = self.corrupted == Corrupted::Only;
        let vaal = (!self.model.poe2).then(|| div().placed("corrupted").flex().flex_none().items_center().gap(px(4.)).h(tall(24.)).px(px(6.)).rounded(px(2.)).border_1().border_color(if only { MOD_CORRUPTED } else { CHIP_LINE }).bg(CHIP_GROUND).cursor_pointer()
            .label(MD).text_color(if only { MOD_CORRUPTED } else { DIM }).hover(|s| s.border_color(FRAME_HI)).when(self.corrupted == Corrupted::Hide, |d| d.opacity(0.7))
            .child(woke_ui::parts::item::art(&Named::new("Vaal Orb"), SMALL, '\u{f043}')).children(word).tooltip(tip(says))
            .on_click(cx.listener(move |b, _, _, cx| { (b.corrupted, b.refocus) = (next, true); b.read(true, cx); b.find(cx); cx.notify() })));
        div().relative().flex().flex_none().items_center().gap(px(8.)).h(tall(46.)).px(PAD).border_b_1().border_color(LINE).text_color(DIM)
            // Held by what isn't a button or the words, it moves.
            .child(div().placed("find").absolute().top_0().left_0().size_full().on_mouse_down(MouseButton::Left, cx.listener(move |b, e: &MouseDownEvent, _, cx| { b.refocus = true; b.grab(None, e.position * z as f32, cx) })))
            .child(icon('\u{f002}', MD))
            .child(div().placed("words").relative().flex_1().min_w_0().num(LG).text_color(FG).on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation()).child(self.field.clone()))
            .child(lit(icon_button("help", '?', "What can I search for?"), help).on_click(cx.listener(move |b, _, _, cx| b.type_in(if help { "" } else { HELP }, None, cx))))
            .child(lit(icon_button("groups", '\u{f013}', "What search shows"), self.cog).on_click(cx.listener(|b, _, _, cx| { let to = !b.cog; b.set_cog(to, cx) })))
            .children(vaal)
    }
    fn chips(&self, cx: &mut Context<Self>) -> Option<Div> {
        if self.model.chips.is_empty() || self.cog { return None }
        let now = self.model.kind();
        Some(div().flex().flex_none().flex_wrap().items_center().gap(px(4.)).px(PAD).py(px(4.)).border_b_1().border_color(LINE_SOFT).children(self.model.chips.iter().map(|(c, n)| {
            let (c, on) = (*c, *c == now);
            let says = if c == Chip::All { "Everything, each group folded as the cog says".to_string() } else { format!("Only {}, every group in full", c.label().to_lowercase()) };
            div().placed(SharedString::from(format!("chip {}", c.label()))).flex().flex_none().items_center().gap(px(4.)).px(px(8.)).h(tall(21.)).border_1().rounded(px(2.)).label(SM).cursor_pointer()
                .map(|d| if on { d.border_color(ACCENT).bg(ACCENT_SOFT).text_color(FG) } else { d.border_color(LINE).text_color(DIM).hover(|s| s.border_color(LINE_STRONG).text_color(FG)) })
                .child(c.label()).child(div().num(XS).text_color(FAINT).child(n.to_string())).tooltip(tip(says))
                .on_click(cx.listener(move |b, _, _, cx| { b.model.set_chip(c); b.refocus = true; b.list.set_offset(Default::default()); b.picked(cx) }))
        })))
    }
    /// On one row: where it doesn't fit, the keys said elsewhere or plain by themselves go first.
    fn foot(&self, room: f32, w: &mut Window, cx: &mut Context<Self>) -> Option<Stateful<Div>> {
        let mut without = 0;
        while without < LESS && natural(self.foot_without(without, cx)?, w, cx) > room { without += 1 }
        self.foot_without(without, cx)
    }
    fn foot_without(&self, without: usize, cx: &mut Context<Self>) -> Option<Stateful<Div>> {
        // The stash button says its key on hover; up and down go without saying.
        let (stash, moves, kinds, pins) = (without < 1, without < 2, without < 3, without < LESS);
        let g = self.given.as_ref()?;
        let line = |k: &str, says: &str| div().flex().flex_none().items_center().gap(px(4.)).child(caps_of(k)).child(says.to_string());
        let item = self.picked_item();
        let enter = match &item { Some(i) if i.checks => "price check", Some(_) => "trade site", None => "open" };
        let hotkey = g.entry()["hotkey"].as_str().filter(|k| !k.is_empty()).map(String::from);
        let next = hotkey.filter(|_| self.by == By::Letters && !woke_ui::tips::gone(NEXT_TIME)).map(|k| div().placed("next-time").flex().flex_none().items_center().gap(px(4.)).text_color(ACCENT).child("Next time:").child(caps_of(&k)).child("from the game")
            .child(div().placed("next-time-off").px(px(4.)).text_color(DIM).cursor_pointer().hover(|s| s.text_color(FG)).child("×").tooltip(tip("Don't show this again")).on_click(cx.listener(|b, _, _, cx| { woke_ui::tips::retire(NEXT_TIME); b.refocus = true; cx.notify() }))));
        let (state, words, says) = g.prices_say();
        let dot = match state { Price::Loading => Some(ACCENT), Price::Stale | Price::Guesses => Some(WARN), Price::None => None, _ => Some(FAINT) };
        let old = matches!(state, Price::Stale | Price::Guesses);
        Some(div().placed("foot").flex().flex_none().flex_wrap().items_center().gap_x(px(12.)).gap_y(px(2.)).px(PAD).py(px(7.)).border_t_1().border_color(LINE).body(SM).text_color(DIM)
            .when(moves, |d| d.child(div().flex().flex_none().items_center().gap(px(4.)).child(caps_of("Up")).child(caps_of("Down")).child("move"))).child(line("Enter", enter))
            .children(item.as_ref().filter(|i| i.checks || self.card_item().is_some()).map(|_| line("Alt + Enter", "trade site"))).children((item.is_some() && stash).then(|| line("Ctrl + F", "find in stash")))
            .children((pins && (!g.poe2() || self.to_pin().is_some())).then(|| line("Ctrl + P", "pin to compare")))
            .children((!self.searches() && self.model.entry().is_some_and(|e| e.line.is_some())).then(|| line("Delete", "remove")))
            .children((self.model.chips.len() > 1 && !self.cog && kinds).then(|| line("Ctrl + Left + Right", "kind"))).child(line("Esc", "back to game")).children(next)
            .child(div().placed("prices").ml_auto().flex().flex_none().items_center().gap(px(6.)).when(old, |d| d.text_color(WARN)).children(dot.map(|c| div().flex_none().size(px(7.)).rounded_full().bg(c))).child(words).tooltip(tip(says))))
    }
}

impl Render for SearchBox {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if !self.up { return div().into_any_element() }
        let view = w.viewport_size();
        self.screen = view;
        let s = Screen { w: f32::from(view.width).into(), h: f32::from(view.height).into() };
        let zoom = woke_ui::look::now().panel_zoom(s.h as f32);
        let z = f64::from(zoom);
        let (wide, high) = self.size(s, z);
        let at = standing(self.kept.anchor, (wide, high), s);
        if std::mem::take(&mut self.refocus) { cx.defer_in(w, |b, w, cx| if b.up { b.focus(w, cx) }) }
        let (own_w, own_h) = (px((wide / z) as f32), px((high / z) as f32));
        // What the side has for its words: its columns go by it.
        let room = f32::from(own_w) - 2. * INSET - woke_ui::look::wide(LIST).as_f32() - 32.;
        let set = woke_ui::look::art(self.model.poe2);
        let list = if self.cog { self.draw_cog(cx) } else { self.draw_list(cx) };
        let inside = div().flex().flex_col().flex_1().min_h_0().mx(px(INSET)).mb(px(INSET)).mt(px(1.)).overflow_hidden()
            .children(self.pins(cx)).child(self.find_bar(z, cx)).children(self.chips(cx))
            .child(div().flex().flex_1().min_h_0()
                .child(div().relative().flex().flex_col().flex_none().w(woke_ui::look::wide(LIST)).min_h_0().border_r_1().border_color(LINE).child(list))
                .child(div().relative().flex().flex_col().flex_1().min_w_0().min_h_0().child(gpui::selectable("words", self.draw_side(room, w, cx)))))
            .children(self.foot(f32::from(own_w) - 2. * INSET, w, cx));
        let body = div().placed("search-box").track_focus(&self.root).relative().flex().flex_col().w(own_w).h(own_h).text_color(FG).body(MD).line_height(relative(1.45)).border_1().border_color(c(0))
            .capture_key_down(cx.listener(Self::key)).capture_key_up(cx.listener(Self::key_up))
            .capture_action(cx.listener(|b, _: &Submit, w, cx| b.enter(w, cx)))
            .capture_action(cx.listener(|b, _: &WordLeft, w, cx| b.chip_key(false, w, cx))).capture_action(cx.listener(|b, _: &WordRight, w, cx| b.chip_key(true, w, cx)))
            .capture_action(cx.listener(|b, _: &Delete, w, cx| b.delete(w, cx))).capture_action(cx.listener(|b, _: &Paste, w, cx| b.paste(w, cx)))
            // A click is no longer the opening key; a button clicked doesn't keep the keyboard.
            .capture_any_mouse_down(cx.listener(|b, _, _, _| b.tail = Tail::Gone))
            .capture_any_mouse_up(cx.listener(|_, _, w, cx| cx.defer_in(w, |b, w, cx| if b.up && !typing(w) && !b.popups.read(cx).any() { b.focus(w, cx) })))
            .child(art::floor(set))
            .child(inside)
            .child(canvas(|_, _, _| (), move |b, _, w, _| if let Some(img) = set.get("frame") { art::frame(w, &img, b, 44., set.frame_width()) }).absolute().size_full())
            .child(self.popups.clone());
        let cell = self.drawn.clone();
        let measure = canvas(move |b, _, _| cell.set(b), |_, _, _, _| ()).absolute().top_0().left_0().size_full();
        use CursorStyle::{ResizeLeftRight as ACROSS, ResizeUpDown as DOWN, ResizeUpLeftDownRight as FALLS, ResizeUpRightDownLeft as RISES};
        let edges = woke_window::edges(cx.listener(|b, (by, e): &(Sides, MouseDownEvent), _, cx| { b.refocus = true; b.grab(Some(*by), e.position, cx) }), [ACROSS, DOWN, FALLS, RISES]);
        div().absolute().left(px(at.left as f32)).top(px(at.top as f32)).occlude().child(woke_ui::look::window(zoom, woke_ui::look::barred(body))).child(measure).children(edges).children(self.ears(s, z, cx)).into_any_element()
    }
}
