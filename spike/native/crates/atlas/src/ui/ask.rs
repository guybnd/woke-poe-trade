//! Trees changed and not saved: asked about before the window or the tree goes. The overlay
//! going away never asks: what was changed is kept as it is.
use super::AtlasWindow;
use super::tree::primary;
use crate::feature::Do;
use crate::strategies::{Edit, Library, Strategy};
use gpui::{AnyElement, App, Context, FocusHandle, FontWeight, KeyDownEvent, MouseButton, SharedString, Window, div, point, prelude::*, px};
use woke_ui::parts::bits::ghost;
use woke_ui::parts::look::*;
use woke_ui::parts::reach::{ByKey as _, walk};
use woke_ui::places::Placed as _;
use woke_ui::widgets::{button, tip};
use woke_window::Say;

pub(super) const ID: &str = "atlas-unsaved";
/// What goes once it's answered.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind { Window, /** Of that strategy. */ Tree(i64) }

impl AtlasWindow {
    /// Changed, and not answered "without saving" as it is now.
    fn unanswered(&self, l: &Library, s: &Strategy) -> bool { l.is_dirty(s) && self.declined.get(&s.id).is_none_or(|d| d != l.tree_of(s)) }
    fn asked_about(&self, kind: Kind) -> Vec<(i64, SharedString, String)> {
        let Some(s) = self.state() else { return vec![] };
        let l = &s.library;
        l.dirty().filter(|x| match kind { Kind::Window => self.unanswered(l, x), Kind::Tree(id) => x.id == id }).map(|x| (x.id, x.shown().to_string().into(), l.tree_of(x).to_string())).collect()
    }
    /// The tree goes, after the question if there is one.
    pub(super) fn hide_tree(&mut self, cx: &mut Context<Self>) {
        let Some(s) = self.state() else { return };
        match s.library.picked().filter(|x| self.unanswered(&s.library, x)) { Some(x) => self.ask(Kind::Tree(x.id), cx), None => self.feature.act(Do::Edit(Edit::HideTree(true))) }
    }
    pub(super) fn ask_window(&mut self, cx: &mut Context<Self>) -> bool {
        let any = !self.asked_about(Kind::Window).is_empty();
        if any { self.ask(Kind::Window, cx) }
        any
    }
    fn ask(&mut self, kind: Kind, cx: &mut Context<Self>) {
        self.asking = Some(kind);
        let (me, focus) = (cx.weak_entity(), cx.focus_handle());
        let first = std::cell::Cell::new(true);
        self.at.popups.update(cx, |p, cx| p.show(ID, point(px(0.), px(0.)), cx, move |w, cx| {
            // The keyboard goes with it, once it's there.
            if first.replace(false) { w.focus(&focus, cx) }
            me.upgrade().map_or_else(|| div().into_any_element(), |t| t.update(cx, |t, cx| t.question(kind, &focus, w, cx)))
        }));
    }
    /// Answered somewhere else meanwhile, or nothing is left to ask about.
    pub(super) fn ask_over(&mut self, cx: &mut Context<Self>) {
        if self.asking.is_some_and(|k| self.asked_about(k).is_empty()) { self.stop_asking(cx) }
    }
    pub(super) fn stop_asking(&mut self, cx: &mut Context<Self>) {
        self.asking = None;
        self.at.popups.update(cx, |p, cx| if p.is_open(ID) { p.close(cx) });
    }
    fn answer(&mut self, save: bool, w: &mut Window, cx: &mut Context<Self>) {
        let Some(kind) = self.asking else { return };
        for (id, _, tree) in self.asked_about(kind) { if save { self.feature.act(Do::Edit(Edit::Save(id))) } else { self.declined.insert(id, tree); } }
        self.stop_asking(cx);
        w.focus(&self.focus, cx);
        match kind { Kind::Window => cx.emit(Say::Shut), Kind::Tree(_) => self.feature.act(Do::Edit(Edit::HideTree(true))) }
    }
    fn question(&mut self, kind: Kind, focus: &FocusHandle, w: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let all = self.asked_about(kind);
        let (many, goes) = (all.len() > 1, if kind == Kind::Window { "close" } else { "hide" });
        let body = match &all[..] {
            [(_, name, _)] => div().flex().flex_wrap().child(div().font_weight(FontWeight::SEMIBOLD).text_color(FG).child(name.clone())).child("\u{a0}has tree changes you haven't saved."),
            _ => div().flex().flex_col().gap(px(4.)).child("These strategies have tree changes you haven't saved:").children(all.iter().take(12).map(|a| div().pl(px(12.)).truncate().text_color(FG).child(format!("• {}", a.1)))).children((all.len() > 12).then(|| div().pl(px(12.)).child(format!("and {} more", all.len() - 12)))),
        };
        let me = cx.weak_entity();
        let act = |f: fn(&mut AtlasWindow, &mut Window, &mut Context<AtlasWindow>)| { let me = me.clone(); move |_: &gpui::ClickEvent, w: &mut Window, cx: &mut App| { cx.stop_propagation(); let _ = me.update(cx, |t, cx| f(t, w, cx)); } };
        let keep = |t: &mut AtlasWindow, w: &mut Window, cx: &mut Context<AtlasWindow>| { t.stop_asking(cx); w.focus(&t.focus, cx) };
        let (root, keys) = (focus.clone(), me.clone());
        let card = div().placed("unsaved-question").track_focus(focus).occlude().w(px(400.)).max_w_full().flex().flex_col().bg(woke_ui::theme::POPUP).border_1().border_color(FRAME_LIT).rounded(px(4.)).shadow(vec![shadow(0., 10., 30., 0., ca(0, 0.6), false)]).body(MD).text_color(DIM)
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_key_down(move |e: &KeyDownEvent, w, cx| {
                let k = &e.keystroke;
                match k.key.as_str() {
                    "tab" => walk(&root, k.modifiers.shift, w, cx),
                    // On a button it's the button's.
                    "enter" if root.is_focused(w) => { let _ = keys.update(cx, |t, cx| t.answer(true, w, cx)); }
                    "escape" => { let _ = keys.update(cx, |t, cx| keep(t, w, cx)); }
                    _ => {}
                }
                cx.stop_propagation()
            })
            .child(div().px(px(14.)).py(px(9.)).border_b_1().border_color(LINE).label(LG).text_color(GOLD).child(if many { "Unsaved trees" } else { "Unsaved tree" }))
            .child(div().px(px(14.)).py(px(12.)).child(body))
            .child(div().flex().flex_wrap().justify_end().gap(px(8.)).px(px(14.)).pb(px(12.)).child(ghost("ask-keep").child("Keep editing").on_click(act(keep)))
                .child(button("ask-drop").reach().h(woke_ui::look::tall(22.)).child(if kind == Kind::Window { "Close without saving" } else { "Hide without saving" }).tooltip(tip("Your changes stay as unsaved edits for next time")).on_click(act(|t, w, cx| t.answer(false, w, cx))))
                .child(primary("ask-save").gap(px(5.)).child(icon('\u{f0c7}', XS)).child(format!("Save {}and {goes}", if many { "all " } else { "" })).on_click(act(|t, w, cx| t.answer(true, w, cx)))));
        // Dimmed all over, so it's on the screen wherever the window is.
        let (screen, z) = (w.viewport_size(), w.zoom());
        div().placed("unsaved-dim").w(screen.width / z - px(16.)).h(screen.height / z - px(16.)).flex().items_center().justify_center().bg(ca(0, 0.45)).rounded(px(4.)).on_mouse_down(MouseButton::Left, move |_, w, cx| { let _ = me.update(cx, |t, cx| keep(t, w, cx)); }).child(card).into_any_element()
    }
}
