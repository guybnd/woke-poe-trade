//! The boxes to type in that a page's card has: the page says which one is
//! asked for, typing is done here and told to it key by key.
use super::super::picture::Part;
use super::*;
use serde_json::json;

pub(super) struct Typing { pub id: Id, pub u: u32, pub field: Entity<Field>, /** The game had the keyboard before. */ asked: bool, _events: Subscription }

impl Play {
    /// Before each drawing: a box the page opened or gave up.
    pub(super) fn box_asked(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let want = self.core.asked_box().and_then(|(id, pin, p)| if let Part::Field { u, v, ph, num, .. } = p { Some((id, pin, *u, v.clone(), ph.clone(), *num)) } else { None });
        let Some((id, pin, u, text, hint, num)) = want else { self.dropped = None; return self.box_done(cx) };
        if self.dropped == Some((id, u)) { return }
        self.dropped = None;
        if self.typing.as_ref().is_some_and(|t| t.id == id && t.u == u) { return }
        self.box_done(cx);
        let field = cx.new(|cx| {
            let mut f = if num { Field::number(hint, window, cx) } else { Field::new(hint, window, cx) };
            f.set(text, cx);
            f
        });
        window.focus(&field.focus_handle(cx), cx);
        field.update(cx, |f, cx| f.select_all_text(cx));
        let _events = cx.subscribe(&field, move |this: &mut Play, f, e: &FieldEvent, cx| {
            let text = match e {
                FieldEvent::Changed => ("type", f.read(cx).text().replace(',', if num { "." } else { "," })),
                FieldEvent::Submit => ("press", "Enter".into()),
                FieldEvent::Blur => ("blur", String::new()),
                FieldEvent::Focus => return,
            };
            this.tell_box(text.0, &text.1, cx);
        });
        let asked = !self.core.active;
        self.typing = Some(Typing { id, u, field, asked, _events });
        if asked { cx.emit(PlayEvent::Keyboard(Some(self.core.area_of(id, pin).number()))) }
    }
    fn tell_box(&self, what: &str, text: &str, cx: &mut Context<Self>) {
        if let Some(t) = &self.typing { cx.emit(PlayEvent::Page(json!({ "id": t.id, "do": what, "arg": t.u.to_string(), "key": text }))) }
    }
    /// The page took the box away, or its card shut.
    fn box_done(&mut self, cx: &mut Context<Self>) {
        if self.typing.take().is_some_and(|t| t.asked) && !self.core.active { cx.emit(PlayEvent::Keyboard(None)) }
    }
    /// Windows took the keyboard back, or never gave it: as clicking away from the box today.
    pub fn keyboard_lost(&mut self, cx: &mut Context<Self>) {
        if self.typing.is_none() { return }
        self.tell_box("blur", "", cx);
        self.dropped = self.typing.take().map(|t| (t.id, t.u));
        cx.notify();
    }
    /// Escape in a box is the box's. True when there was one.
    pub fn escape(&mut self, cx: &mut Context<Self>) -> bool {
        if self.typing.is_none() { return false }
        self.tell_box("press", "Escape", cx);
        self.tell_box("blur", "", cx);
        true
    }
}
