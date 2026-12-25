//! The form a search is changed in, right where its row is; a new one's is over the list.
use super::RegexWindow;
use crate::change::Draft;
use crate::list::Regex;
use crate::starters::most;
use crate::text::{can_negate, in_game, slips, tags};
use gpui::{AnyElement, App, Context, Div, Entity, FocusHandle, Focusable as _, SharedString, Subscription, Window, div, prelude::*, px};
use woke_base::text::{trim, utf16};
use woke_ui::look::{tall, wide};
use woke_ui::parts::bits::ghost;
use woke_ui::parts::hotkey::{Rules, hotkey};
use woke_ui::parts::look::*;
use woke_ui::parts::on;
use woke_ui::parts::reach::ByKey as _;
use woke_ui::parts::tick::tick;
use woke_ui::places::{Placed as _, spot};
use woke_ui::text_input::{Field, FieldEvent, well};
use woke_ui::widgets::{button, tip};

/// The one button that does what a form is for.
pub(super) fn primary(id: &'static str, words: impl Into<SharedString>, can: bool) -> gpui::Stateful<Div> {
    button(id).h(tall(22.)).bg(BEVEL_PRIMARY).border_color(FRAME_LIT).text_color(GOLD_HI).child(words.into()).map(|d| if can { d.reach() } else { d.opacity(0.45).cursor_default() })
}
/// One of its boxes. `mono`: for the search itself.
pub(super) fn box_of(id: &'static str, field: &Entity<Field>, mono: bool, w: &Window, cx: &App) -> Div {
    well(field.read(cx).is_focused(w)).relative().flex().flex_1().min_w_0().items_center().h(tall(24.)).px(px(7.)).when(mono, |d| d.mono(SM)).children(spot(move || id)).child(div().flex_1().min_w_0().child(field.clone()))
}

pub(super) struct Form {
    /// The one it changes, with the text it had; None: a new one.
    pub of: Option<(i64, String)>,
    name: Entity<Field>, text: Entity<Field>, folder: Entity<Field>, tags: Entity<Field>, notes: Entity<Field>,
    hotkey: Option<String>,
    negate: bool,
    more: bool,
    _heard: Vec<Subscription>,
}
impl Form {
    /// `of`: the saved one. `folder`: where a new one goes.
    pub fn new(of: Option<&Regex>, folder: String, w: &mut Window, cx: &mut Context<RegexWindow>) -> Form {
        let mut heard = vec![];
        let mut field = |hint: &'static str, now: String| {
            let f = cx.new(|cx| { let mut f = Field::new(hint, w, cx); f.set(now, cx); f });
            heard.push(cx.subscribe(&f, |this: &mut RegexWindow, _, e: &FieldEvent, cx| match e { FieldEvent::Submit => this.save_form(cx), FieldEvent::Changed => cx.notify(), _ => {} }));
            f
        };
        let is = |f: fn(&Regex) -> String| of.map(f).unwrap_or_default();
        let form = Form {
            name: field("Name", is(|r| r.name.clone())), text: field("Search string or regex", is(|r| r.text.clone())), folder: field("Category (e.g. Maps)", of.map_or(folder, |r| r.folder.clone())),
            tags: field("Tags, comma separated", is(|r| r.tags.join(", "))), notes: field("Notes", is(|r| r.notes.clone())),
            hotkey: of.and_then(|r| r.hotkey.clone()), negate: of.is_some_and(|r| r.negate), more: of.is_some_and(|r| !r.notes.is_empty()),
            of: of.map(|r| (r.id, r.text.clone())), _heard: heard,
        };
        w.focus(&form.name.focus_handle(cx), cx);
        form
    }
    /// None: there is no search in it.
    pub fn draft(&self, cx: &App) -> Option<Draft> {
        let is = |f: &Entity<Field>| f.read(cx).text().to_string();
        let text = is(&self.text);
        (!trim(&text).is_empty()).then(|| Draft { name: is(&self.name), text, folder: is(&self.folder), tags: tags(&is(&self.tags)), notes: is(&self.notes), hotkey: self.hotkey.clone(), negate: self.negate })
    }
    /// Its text boxes, where Enter saves.
    pub fn has(&self, focus: &FocusHandle, cx: &App) -> bool { [&self.name, &self.text, &self.folder, &self.tags, &self.notes].iter().any(|f| f.focus_handle(cx) == *focus) }

    pub fn draw(&self, w: &mut Window, cx: &mut Context<RegexWindow>) -> AnyElement {
        let text = self.text.read(cx).text().to_string();
        let long = utf16(&in_game(&text, self.negate));
        let too_long = long > most();
        let count = div().placed("length").flex_none().num(SM).text_color(if too_long { DOWN } else { FAINT }).child(format!("{long}/{}", most())).when(too_long, |d| d.tooltip(tip(format!("Too long: the game cuts the search off at {} characters", most()))));
        let me = cx.weak_entity();
        let not = can_negate(&text).then(|| {
            let (me, now) = (me.clone(), self.negate);
            let set = on(move |to: bool, _: &mut Window, cx: &mut App| { let _ = me.update(cx, |this, cx| this.with_form(cx, |f| f.negate = to)); });
            let click = set.clone();
            div().id("not").flex().flex_none().items_center().gap(px(5.)).text_color(DIM).cursor_pointer().child(tick("exclude", now, Some(set))).child("Exclude")
                .tooltip(tip("Wraps the term as \"!…\" so the search highlights items WITHOUT it")).on_click(move |_, w, cx| click(!now, w, cx))
        });
        let key = {
            let me = me.clone();
            hotkey("entry-hotkey", self.hotkey.as_deref(), Rules::default(), on(move |to, _: &mut Window, cx: &mut App| { let _ = me.update(cx, |this, cx| this.with_form(cx, |f| f.hotkey = to)); }), w, cx)
        };
        let row = || div().flex().flex_none().items_center().gap(px(5.));
        div().placed("form").occlude().flex().flex_none().flex_col().gap(px(5.)).px(px(12.)).pt(px(8.)).pb(px(10.)).bg(PANEL_2).border_t_1().border_b_1().border_color(LINE).body(SM)
            .child(row().child(box_of("form-name", &self.name, false, w, cx)))
            .child(row().child(box_of("form-text", &self.text, true, w, cx)))
            .child(row().child(box_of("form-folder", &self.folder, false, w, cx)).child(box_of("form-tags", &self.tags, false, w, cx)))
            .when(self.more, |d| d.child(row().child(box_of("form-notes", &self.notes, false, w, cx))))
            .children(slips(&text).into_iter().map(|s| div().placed("slip").flex().flex_none().gap(px(5.)).text_color(WARN).child(icon('\u{f071}', XS).pt(px(2.))).child(div().flex_1().min_w_0().child(s))))
            .child(row().flex_wrap().gap(px(12.)).gap_y(px(4.)).min_h(tall(24.)).child(count).children(not).child(row().text_color(DIM).child("Hotkey").child(key))
                .when(!self.more, |d| d.child(div().placed("more").ml_auto().flex_none().text_color(ACCENT).cursor_pointer().reach().hover(|s| s.underline()).child("+ Notes").on_click(cx.listener(|this, _, w, cx| {
                    this.with_form(cx, |f| f.more = true);
                    if let Some(f) = &this.form { w.focus(&f.notes.focus_handle(cx), cx) }
                })))))
            .child(row().justify_end().gap(px(6.)).child(ghost("form-cancel").child("Cancel").on_click(cx.listener(|this, _, w, cx| this.shut_form(w, cx))))
                .child(primary("form-save", "Save", !trim(&text).is_empty()).min_w(wide(56.)).on_click(cx.listener(|this, _, _, cx| this.save_form(cx)))))
            .into_any_element()
    }
}
impl RegexWindow {
    fn with_form(&mut self, cx: &mut Context<Self>, f: impl FnOnce(&mut Form)) { if let Some(form) = &mut self.form { f(form); cx.notify() } }
    pub(super) fn save_form(&mut self, cx: &mut Context<Self>) {
        let Some(draft) = self.form.as_ref().and_then(|f| f.draft(cx)) else { return };
        let of = self.form.take().and_then(|f| f.of);
        self.feature.act(crate::feature::Do::Put(of, draft));
        cx.notify();
    }
    pub(super) fn shut_form(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let Some(form) = self.form.take() else { return };
        if w.focused(cx).is_none_or(|f| form.has(&f, cx)) { w.focus(&self.focus, cx) }
        cx.notify();
    }
}
