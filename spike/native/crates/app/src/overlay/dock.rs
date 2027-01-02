//! What the dock needs of the overlay: prices and pictures for its find box,
//! and what it asks of the page.
use super::Overlay;
use crate::typed::Up;
use gpui::*;
use serde_json::{Value, json};
use std::rc::Rc;
use std::time::{Duration, Instant};
use woke_core::Namespace;
use woke_dock::{DockEvent, ItemLook, Items, ReadsItem};
use woke_net::prices::search::Group;
use woke_panel::Typed;
use woke_panel::by_name::name_tip;
use woke_search_box::By;
use woke_settings::opens::{Opens, SEARCH, opens};
use woke_ui::theme::*;

/// How long "Next time" stays under the window's title.
const NEXT_TIME: Duration = Duration::from_secs(3);

impl Overlay {
    /// The item data or the prices came in.
    pub(super) fn price_dock(&self, cx: &mut Context<Self>) {
        self.know_items();
        let items = self.books.as_ref().map(|b| {
            let data = b.kit.data.clone();
            Rc::new(move |g: &Group| {
                let ns = match g.ns { "UNIQUE" => Namespace::Unique, "GEM" => Namespace::Gem, "DIVINATION_CARD" => Namespace::DivinationCard, "CAPTURED_BEAST" => Namespace::CapturedBeast, _ => Namespace::Item };
                // The data has no Foulborn uniques: they look like the original.
                let plain = g.name.strip_prefix("Foulborn ").unwrap_or(&g.name);
                let icon = data.items_by_ref(ns, plain)?.first()?.icon.clone();
                Some(ItemLook { icon, tip: Rc::new(name_tip(&data, g.name.clone())) })
            }) as Items
        });
        let book = self.market.as_ref().map(|(m, _)| m.prices.book());
        let reads = self.books.as_ref().map(|b| {
            let data = b.kit.data.clone();
            Rc::new(move |text: &str| woke_pob::pasted::item_text(&data, text)) as ReadsItem
        });
        self.dock.update(cx, |d, cx| { d.reads(reads); d.prices(book, items, cx) });
    }
    /// What is up that a letter or a paste here would replace.
    fn page_up(&self) -> Up {
        if self.search.up { return Up::Search }
        let s = self.settings.borrow();
        let mut open = s.widgets().iter().filter(|w| w["wmWants"] == "show" && (w["wmType"] == "settings" || w["wmZorder"] == "exclusive"));
        if open.next().is_some() { Up::Other } else { Up::Free }
    }
    pub(super) fn see_typed(&mut self) { let up = self.page_up(); self.typed.see(up) }
    /// A key that nothing under the keyboard used: a letter or digit opens search
    /// with it, Ctrl + V price checks the clipboard's item. In a box, or another
    /// tool's window, they are that one's.
    pub(super) fn typed_beside(&mut self, e: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let (k, m) = (&e.keystroke, e.keystroke.modifiers);
        if e.is_held || !self.active || self.hidden || m.alt || m.platform { return false }
        let boxes = window.context_stack();
        let number = self.check_alone() && !m.control && boxes.iter().any(|c| c.contains("Number"));
        if !number && boxes.iter().any(|c| c.contains("Field")) { return false }
        if m.control {
            // A price check would shut Settings, which a stray paste there doesn't mean.
            if k.key != "v" || m.shift || self.settings_up() { return false }
            let Some(item) = self.dock.read(cx).item_copied(cx) else { return false };
            self.dock.update(cx, |d, cx| d.close_popup(cx));
            self.docked(&DockEvent::Paste(item), window, cx);
            return true
        }
        // The check's key once more, with its Ctrl held all along.
        if crate::platform::ctrl_lifted() { return false }
        // A price check with the keyboard looks for a mod to add by it. A pinned one leaves letters to search.
        if self.check_alone() && let Some(p) = self.check_seen(cx) {
            let did = p.update(cx, |p, cx| p.key_typed(k.key_char.as_deref().unwrap_or_default(), number, window, cx));
            match did {
                // In use now, as after a click: the mouse off it would send the rest of the word to the game.
                Typed::Added => crate::platform::send(crate::platform::Cmd::StopTrack),
                // Held on, it reaches the game by Windows' own repeat.
                Typed::Leaves => self.shut(cx),
                Typed::Nothing => {}
            }
            return did != Typed::Nothing
        }
        // The price card, and an item that can't be read, have nothing to type in. Space shows the card's live offers.
        if self.check_alone() && self.by_itself(cx).is_none() && self.books.as_ref().is_some_and(|b| !b.kit.player().type_adds)
            && k.key != "space" && k.key_char.as_deref().is_some_and(|c| !c.is_empty() && !c.chars().any(char::is_control)) {
            self.shut(cx);
            return true
        }
        if number { return false }
        // A stray flask key would lose a check, a menu or the filter's card.
        if !self.dock_up() || self.dock.read(cx).has_popup() { return false }
        {
            let s = self.settings.borrow();
            if !s.widget_on(SEARCH) || !s.widgets().iter().any(|w| w["wmType"] == SEARCH) { return false }
        }
        let Some(text) = self.typed.key(k.key_char.as_deref().unwrap_or_default(), self.page_up(), Instant::now()).map(str::to_owned) else { return false };
        self.open_search(&text, By::Letters, window, cx);
        true
    }
    /// Ctrl + Z for the newest note with an Undo, and the keys of the icon row's own menu and pins.
    pub(super) fn play_key(&mut self, e: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) -> bool {
        // A box being typed in keeps its keys.
        if window.context_stack().iter().any(|c| c.contains("Field")) { return false }
        let m = e.keystroke.modifiers;
        // With Shift it is a redo.
        if e.keystroke.key == "z" && m.control && !m.shift && !m.alt {
            return self.press_undo(window, cx)
        }
        self.active && !self.hidden && self.play.icons.update(cx, |p, cx| p.key(e, cx))
    }
    fn settings_up(&self) -> bool { self.settings.borrow().widgets().iter().any(|w| w["wmType"] == "settings" && w["wmWants"] == "show") }
    pub(super) fn search_for(&mut self, text: &str, cx: &mut Context<Self>) {
        self.search_later(text.into(), By::Click, cx);
    }
    pub(super) fn to_page(&mut self, what: &Value, cx: &mut Context<Self>) { self.tools.update(cx, |t, cx| t.ask_page(what, false, cx)) }
    /// "Next time: Alt + G from the game": the page says it for its own windows.
    pub(super) fn next_time(&mut self, id: i64, kind: &str, cx: &mut Context<Self>) {
        if kind != "woke-loot-filter" && opens(kind) != Opens::Native { 
            // The page may still be on its way up, for this very tool.
            let waits = !self.tools.read(cx).hears();
            return self.tools.update(cx, |t, cx| t.ask_page(&json!({ "id": "rail", "do": "key-peek", "arg": id.to_string() }), waits, cx))
        }
        let Some(next) = self.settings.borrow_mut().next_time(id) else { return };
        self.save_settings();
        if kind != "woke-loot-filter" { return self.windows.update(cx, |w, cx| w.next_time(id, next.keys.into(), next.what, cx)) }
        let Some(w) = &mut self.loot_up else { return };
        w.next_time = Some((next.keys, cx.spawn(async move |this, cx| {
            cx.background_executor().timer(NEXT_TIME).await;
            let _ = this.update(cx, |this, cx| { if let Some(w) = &mut this.loot_up { w.next_time = None } cx.notify() });
        })));
        cx.notify();
    }
}

pub(super) fn next_time_line(keys: &str) -> Div {
    div().absolute().right(px(6.)).flex().items_center().gap(px(5.)).px(px(8.)).py(px(3.)).bg(c(0x1d1a16)).border_1().border_color(LINE_STRONG).rounded(px(2.)).shadow(vec![shadow(0., 2., 8., 0., ca(0, 0.45), false)])
        .body(XS).text_color(FG).whitespace_nowrap().child("Next time:").child(woke_dock::caps(keys, 1.)).child("from the game")
}
