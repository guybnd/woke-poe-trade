//! The window of Item info: the card of an item (ItemInfo.vue), or its pages
//! (ItemLookup.vue).
mod card;
mod pages;

use crate::feature::{Do, ItemInfo, KIND, Shown, View, first};
use crate::links::{Pressed, Tab, pressed};
use gpui::{App, Context, Entity, EventEmitter, FocusHandle, Focusable, IntoElement, KeyDownEvent, Render, Subscription, Window, div, prelude::*};
use pages::Pages;
use serde_json::Value;
use std::sync::Arc;
use std::time::Duration;
use woke_ui::text_input::{Field, FieldEvent};
use woke_feature::Handle;
use woke_ui::parts::bits::icon_button;
use woke_ui::parts::look::*;
use woke_window::{At, Body, Head, Say, Spec, Tall};

/// From the window's sides.
const PAD: f32 = 12.;
/// A press this soon after a tab opened is a held key or a double tap, and doesn't leave the overlay.
const TOO_SOON: Duration = Duration::from_millis(400);

pub struct ItemInfoWindow { at: At, feature: Handle<ItemInfo>, focus: FocusHandle, pages: Option<Pages>, /** The window is shut, after this visit. */ over: Option<u32>, typed: Entity<Field>, _typed: Subscription }
impl EventEmitter<Say> for ItemInfoWindow {}
impl Focusable for ItemInfoWindow { fn focus_handle(&self, _: &App) -> FocusHandle { self.focus.clone() } }
impl ItemInfoWindow {
    pub fn new(at: At, feature: Handle<ItemInfo>, w: &mut Window, cx: &mut Context<Self>) -> ItemInfoWindow {
        let mut rings = feature.watch();
        cx.spawn(async move |this, cx| {
            use futures::StreamExt;
            while rings.next().await.is_some() { if this.update(cx, |this: &mut Self, cx| { this.follow(cx); cx.notify() }).is_err() { break } }
        }).detach();
        let typed = cx.new(|cx| Field::new("Search bookmarks", w, cx));
        let _typed = cx.subscribe(&typed, |_, _, _: &FieldEvent, cx| cx.notify());
        let mut it = ItemInfoWindow { at, feature, focus: cx.focus_handle(), pages: None, over: None, typed, _typed };
        it.follow(cx);
        it
    }
    fn state(&self) -> Option<Arc<Shown>> { self.feature.state().filter(|s| s.poe2 == self.at.poe2) }
    /// Another press: its pages, from the start. The ones before are closed.
    fn follow(&mut self, cx: &mut Context<Self>) {
        let Some(s) = self.state() else { return };
        let now = match s.view.as_deref() { Some(View::Page(item, site)) => Some((Some(item), Tab::Site(*site))), Some(View::Bookmarks) => Some((None, Tab::Bookmarks)), _ => None };
        // A page once shut isn't opened again, whoever is first to say that the window is.
        let Some((item, tab)) = now.filter(|_| self.over != Some(s.visit)) else { self.pages = None; return };
        if self.pages.as_ref().is_none_or(|p| p.visit != s.visit) {
            self.pages = None;
            self.typed.update(cx, |f, cx| f.set("", cx));
            let mut pages = Pages::new(s.visit, item.cloned(), self.at.poe2, tab, self.typed.clone());
            pages.pick(tab, &s, cx);
            self.pages = Some(pages);
        } else if let Some(p) = &self.pages { p.keys(&s, cx) }
    }
    fn pick(&mut self, tab: Tab, cx: &mut Context<Self>) {
        let Some(s) = self.state() else { return };
        if let Some(p) = &mut self.pages { p.pick(tab, &s, cx) }
        cx.notify();
    }
    /// False: the key is none of ours.
    fn pressed(&mut self, key: &str, held: bool, cx: &mut Context<Self>) -> bool {
        let (Some(s), Some(p)) = (self.state(), &self.pages) else { return false };
        match pressed(key, p.tab, p.sites(), &s.keys) {
            // Held on, it's still the press that was.
            Some(_) if held => {}
            Some(Pressed::To(tab)) => { self.pick(tab, cx); if let Some(p) = &mut self.pages { p.jumped() } }
            Some(Pressed::Out) => if p.since() >= TOO_SOON { self.out(cx) },
            None => return false,
        }
        true
    }
    fn typed_key(&mut self, e: &KeyDownEvent, cx: &mut Context<Self>) -> bool {
        let (k, m) = (&e.keystroke, e.keystroke.modifiers);
        if m.platform { return false }
        let typed = || [(m.control, "Ctrl + "), (m.shift, "Shift + "), (m.alt, "Alt + ")].iter().filter(|k| k.0).map(|k| k.1).chain([k.key.as_str()]).collect::<String>();
        let key = woke_ui::parts::hotkey::name(k).unwrap_or_else(typed);
        self.pressed(&key, e.is_held, cx)
    }
    /// The page, in the player's own browser. The overlay's window is done with it.
    fn out(&mut self, cx: &mut Context<Self>) { if let Some(url) = self.pages.as_ref().and_then(|p| p.url(cx)) { self.outside(&url, cx) } }
    fn outside(&self, url: &str, cx: &mut Context<Self>) {
        if !woke_pages::desk::is_web(url) { return }
        woke_ui::open_link(url, cx);
        cx.emit(Say::Away);
    }
}
impl Body for ItemInfoWindow {
    const KIND: &'static str = KIND;
    const SETTINGS: bool = false;
    const ALONE: bool = true;
    fn spec(_: bool) -> Spec { Spec { title: "Item info", picture: None, width: 360., tall: Tall::Fits(0.8), least: (300., 120.) } }
    fn first(_: bool) -> Value { first() }
    fn page(&self) -> Option<(f32, f32)> { self.pages.is_some().then_some((0.6, 0.88)) }
    fn head(&mut self, _: &mut Window, cx: &mut Context<Self>) -> Head {
        let Some(s) = self.state() else { return Head::default() };
        if let Some(View::Card(a)) = s.view.as_deref() { return Head { title: Some(a.item.name.clone().into()), hotkey: s.hotkey.clone(), ..Head::default() } }
        let Some(p) = &self.pages else { return Head::default() };
        let mut buttons = vec![];
        if let Some(url) = p.url(cx) {
            let on = s.bookmarks.iter().any(|b| b.url == url);
            buttons.push(icon_button("star", '\u{f005}', if on { "Remove from bookmarks" } else { "Save to bookmarks" }).text_color(if on { ACCENT } else { FAINT }).on_click(cx.listener(|this, _, _, cx| {
                let Some((url, title)) = this.pages.as_ref().and_then(|p| Some((p.url(cx)?, p.title(cx)))) else { return };
                this.feature.act(Do::Star { url, title });
            })).into_any_element());
            let words = s.keys.of(p.tab).map_or("Open in your browser".to_string(), |k| format!("Open in your browser ({k})"));
            buttons.push(icon_button("out", '\u{f35d}', words).on_click(cx.listener(|this, _, _, cx| this.out(cx))).into_any_element());
        }
        Head { title: Some(p.item.as_ref().map_or("Bookmarks".into(), |i| i.name.clone().into())), buttons, ..Head::default() }
    }
    fn closed(&mut self, cx: &mut Context<Self>) {
        // A card is left as it is, for the Undo of a hidden window.
        let Some(p) = self.pages.take() else { return };
        self.over = Some(p.visit);
        self.feature.act(Do::Closed(p.visit));
        cx.notify();
    }
    fn key(&mut self, e: &KeyDownEvent, _: &mut Window, cx: &mut Context<Self>) -> bool { self.typed_key(e, cx) }
    fn search_box(&self) -> Option<Entity<Field>> { self.pages.as_ref().filter(|p| p.tab == Tab::Bookmarks).map(|p| p.typed.clone()) }
}
impl Render for ItemInfoWindow {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Also with the keyboard in the search box, which would keep them.
        let root = div().flex().flex_col().min_h_0().body(MD).capture_key_down(cx.listener(|this, e: &KeyDownEvent, _, cx| if this.typed_key(e, cx) { cx.stop_propagation() }));
        let Some(s) = self.state() else { return root };
        match s.view.as_deref() {
            Some(View::Card(a)) => root.flex_auto().child(self.card(a, cx)),
            Some(_) if self.pages.is_some() => self.drawn(root.flex_1(), &s, w, cx),
            _ => root,
        }
    }
}
