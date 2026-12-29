//! What a card is drawn with: its sizes and signs, its buttons and boxes, and where its words came to lie.
use super::*;

/// What a picture of the page's is part of.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Lies { InCard, InTip, InMenu }
/// The words on the page's cards and where they are, for a test on a real screen.
#[derive(Clone, Default)]
pub struct Words(pub(super) Rc<RefCell<Vec<(SharedString, Bounds<DevicePixels>)>>>);
impl Words {
    /// Hears where a card came to lie: its words at their own places in it.
    pub fn of(&self, texts: Vec<(SharedString, Bounds<Pixels>)>) -> impl IntoElement + use<> {
        let kept = self.0.clone();
        canvas(move |b, w, _| {
            let (z, seen) = (w.scale_factor(), w.content_mask().bounds);
            let real = |v: Pixels| DevicePixels((f32::from(v) * z).round() as i32);
            kept.borrow_mut().extend(texts.iter().filter_map(|(t, r)| {
                let r = Bounds::new(b.origin + r.origin, r.size);
                seen.contains(&r.center()).then(|| (t.clone(), bounds(point(real(r.left()), real(r.top())), size(real(r.size.width), real(r.size.height)))))
            }));
        }, |_, _, _, _| ()).absolute().inset_0()
    }
}

/// What a card is drawn with: a pinned one can be smaller.
pub struct Ink { pub words: Option<Words>, pub z: f32, pub id: Id, pub lies: Lies, pub(super) scroll: Option<ScrollHandle>, pub poe2: bool, pub(super) set: Set, pub(super) play: WeakEntity<Play>, pub(super) popups: Entity<Popups>, pub(super) typing: Option<(u32, Entity<Field>)>, /** The one a tool's own card has open, by its name. */ pub(super) box_of: Option<(SharedString, Entity<Field>)> }
impl Ink {
    /// The box typed in now, when it's this one.
    pub fn typing(&self, u: u32) -> Option<Entity<Field>> { self.typing.as_ref().filter(|t| t.0 == u).map(|t| t.1.clone()) }
    pub fn px(&self, v: f32) -> Pixels { px(v * self.z) }
    pub fn row(&self, gap: f32) -> Div { div().flex().items_center().gap(self.px(gap)) }
    pub fn col(&self, gap: f32) -> Div { div().flex().flex_col().gap(self.px(gap)) }
    pub fn sign(&self, name: &str, size: f32) -> Div { icon(glyph(name), self.px(size)) }
    pub fn chip(&self) -> Div {
        self.row(4.).flex_none().label(self.px(13.)).line_height(self.px(16.)).px(self.px(7.)).py(self.px(1.)).border_1().border_color(CHIP_LINE).rounded(px(2.)).bg(CHIP_GROUND).text_color(DIM).whitespace_nowrap()
    }
    pub fn keys(&self, keys: &str) -> Div { caps(keys, self.z).flex_none() }
    /// The game's own button, never narrower than its two ends.
    pub fn button(&self, id: impl Into<ElementId>, act: &str, arg: &str) -> Stateful<Div> {
        let (end, ink) = if self.set == Set::Poe2 { (20., c(0xe3cf9e)) } else { (16., c(0xf1c48c)) };
        self.does(self.row(6.).relative().flex_none().h(woke_ui::look::row_height() * self.z).min_w(self.px(end * 2.)).px(self.px(end + 4.)).label(self.px(13.)).spaced(0.04).text_color(ink).child(plate(self.set, end * self.z, false)), id, act, arg)
            .hover(|s| s.text_color(c(0xfff3d6)))
    }
    /// The wheel over it goes to the tool, down as "1", up as "-1".
    pub fn wheel(&self, d: Div, id: impl Into<ElementId>, act: &str) -> Stateful<Div> {
        let (play, tool, act) = (self.play.clone(), self.id, act.to_string());
        d.id(id).on_scroll(move |e, _, cx| {
            cx.stop_propagation();
            let _ = play.update(cx, |p, cx| p.wheel(tool, &act, e, cx));
        })
    }
    /// Where the menus of its items open: for `parts::item::names`.
    pub fn popups(&self) -> &Entity<Popups> { &self.popups }
    /// The "?" that keeps a longer explanation.
    pub fn help(&self, id: &'static str, text: &str) -> Stateful<Div> { help(id, text, self.set, self.z) }
    /// A small triangle, pointing up.
    pub fn point(&self, wide: f32) -> impl IntoElement + use<> {
        canvas(|_, _, _| (), |b, _, w, _| {
            let mut p = PathBuilder::fill();
            p.move_to(b.bottom_left());
            p.line_to(point(b.center().x, b.top()));
            p.line_to(b.bottom_right());
            p.close();
            if let Ok(p) = p.build() { w.paint_path(p, ACCENT) }
        }).w(self.px(wide)).h(self.px(wide / 2.))
    }
    /// The page hears when the mouse comes and goes, and shows its tooltip or a row's buttons.
    /// Without a number only the card needs to know: the part has the mouse to itself, so the card would think it left.
    pub fn over(&self, d: Stateful<Div>, n: Option<u32>) -> Stateful<Div> {
        if self.lies != Lies::InCard {
            let (Some(n), Lies::InTip) = (n, self.lies) else { return d };
            let (play, id) = (self.play.clone(), self.id);
            return d.on_hover(move |on, _, cx| { let on = *on; let _ = play.update(cx, |p, cx| p.over_word(id, n, on, cx)); });
        }
        let (play, moved, turned, id) = (self.play.clone(), self.play.clone(), self.play.clone(), self.id);
        let d = d.on_hover(move |on, w, cx| { let (on, at) = (*on, w.mouse_position()); let _ = play.update(cx, |p, cx| { p.on_card(id, at, cx); if let Some(n) = n { p.over_part(id, n, on, at, cx) } }); });
        if n.is_none() { return d }
        d.on_mouse_move(move |e, _, cx| { let _ = moved.update(cx, |p, cx| p.moved_over(e.position, cx)); })
            .on_scroll(move |e, _, cx| {
                let y = f32::from(e.delta.pixel_delta(px(16.)).y);
                if turned.update(cx, |p, cx| p.turned_level(y, cx)).unwrap_or(false) { cx.stop_propagation() }
            })
    }
    /// The wheel goes to the icon, as over itself. A card taller than its frame scrolls instead.
    pub fn steps(&self, d: Div) -> Div {
        let (play, id, scroll) = (self.play.clone(), self.id, self.scroll.clone());
        d.on_scroll(move |e, _, cx| {
            if scroll.as_ref().is_some_and(|s| s.max_offset().y > px(1.)) { return }
            cx.stop_propagation();
            let _ = play.update(cx, |p, cx| p.wheel(id, "wheel", e, cx));
        })
    }
    /// Presses anywhere in a card: the right button opens the menu of what is there, and a menu
    /// that any of them opens comes up here. Its parts keep the mouse from what is under them.
    pub fn presses(&self) -> impl IntoElement + use<> {
        let (play, id, z) = (self.play.clone(), self.id, self.z);
        canvas(|b, w, _| w.insert_hitbox(b, HitboxBehavior::Normal), move |b, over, w, _| {
            w.on_mouse_event(move |e: &MouseDownEvent, phase, w, cx| {
                if !phase.capture() || !over.should_handle_scroll(w) { return }
                let (at, s, right) = (e.position, w.scale_factor(), e.button == MouseButton::Right);
                if right { cx.stop_propagation() }
                let on = |v: Pixels, by: f32| (f32::from(v) * by).round();
                let to = serde_json::json!([on(at.x, s), on(at.y, s), on(at.x - b.left(), 1. / z), on(at.y - b.top(), 1. / z)]);
                let _ = play.update(cx, |p, cx| {
                    p.press_at = at;
                    if right { p.with(cx, |c| { c.shut_item_menu(); c.world.say(PlayEvent::Page(serde_json::json!({ "id": id, "do": "right", "at": to }))) }) }
                });
            });
        }).absolute().inset_0()
    }
    /// The page hears where on a part of its own the mouse is, as far as that part is the one under it.
    pub fn follows(&self, n: u32) -> impl IntoElement + use<> {
        let (play, id, own) = (self.play.clone(), self.id, matches!(self.lies, Lies::InCard));
        canvas(|_, _, _| (), move |b, _, w, _| {
            if !own { return }
            w.on_mouse_event(move |e: &MouseMoveEvent, phase, _, cx| {
                if phase != DispatchPhase::Bubble || !b.contains(&e.position) { return }
                let to = [(e.position.x - b.left()) / b.size.width, (e.position.y - b.top()) / b.size.height];
                let _ = play.update(cx, |p, cx| p.moved_on(id, n, to, cx));
            });
        }).absolute().inset_0()
    }
    /// A click on it goes to the tool, under this name.
    pub fn does(&self, d: Div, id: impl Into<ElementId>, act: &str, arg: &str) -> Stateful<Div> {
        let tell = self.tells(act, arg);
        d.placed(id).cursor_pointer().on_click(move |_, _, cx| tell(cx))
    }
    /// A box to type a number in, open under this name: put it where the number was.
    pub fn box_of(&self, name: &str) -> Option<Entity<Field>> { self.box_of.as_ref().filter(|b| *b.0 == *name).map(|b| b.1.clone()) }
    /// Opens it with `now` in it, also while the game has the keyboard. Enter, or a press
    /// elsewhere, comes to the tool as `act(name, what was typed)`, Escape as nothing.
    pub fn types(&self, name: &str, now: &str) -> impl Fn(&mut Window, &mut App) + use<> { self.opens(name, now, false) }
    /// The same for words. Every letter comes to the tool as `act(name, the text)`, then
    /// Enter as `act("name:enter", "")` or Escape as `act("name:escape", "")`; a press elsewhere only shuts it.
    pub fn types_words(&self, name: &str, now: &str) -> impl Fn(&mut Window, &mut App) + use<> { self.opens(name, now, true) }
    fn opens(&self, name: &str, now: &str, words: bool) -> impl Fn(&mut Window, &mut App) + use<> {
        let (play, tool, name, now) = (self.play.clone(), self.id, SharedString::from(name.to_string()), now.to_string());
        move |w, cx| { let _ = play.update(cx, |p, cx| p.open_box(tool, name.clone(), &now, words, w, cx)); }
    }
    /// The same on a summary, where a click elsewhere takes that away and a drag moves it.
    pub fn does_there(&self, d: Div, id: impl Into<ElementId>, act: &str, arg: &str) -> Stateful<Div> {
        let tell = self.tells(act, arg);
        d.placed(id).cursor_pointer().on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation()).on_click(move |_, _, cx| { cx.stop_propagation(); tell(cx) })
    }
    /// The same for a part that has its own click.
    pub fn tells(&self, act: &str, arg: &str) -> impl Fn(&mut App) + use<> {
        let (play, tool, act, arg) = (self.play.clone(), self.id, act.to_string(), arg.to_string());
        move |cx| { let _ = play.update(cx, |p, cx| p.with(cx, |c| c.act(tool, &act, &arg))); }
    }
}
