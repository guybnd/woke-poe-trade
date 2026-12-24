//! What the dock needs of the overlay: prices and pictures for its find box,
//! and what it asks of the page.
use super::Overlay;
use gpui::*;
use serde_json::{Value, json};
use std::rc::Rc;
use std::time::Duration;
use woke_core::Namespace;
use woke_dock::{ItemLook, Items};
use woke_net::prices::search::Group;
use woke_panel::by_name::name_tip;
use woke_ui::theme::*;

/// How long "Next time" stays under the window's title.
const NEXT_TIME: Duration = Duration::from_secs(3);

impl Overlay {
    /// The item data or the prices came in.
    pub(super) fn price_dock(&self, cx: &mut Context<Self>) {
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
        self.dock.update(cx, |d, cx| d.prices(book, items, cx));
    }
    pub(super) fn search_for(&mut self, text: &str, cx: &mut Context<Self>) {
        self.tools.update(cx, |t, cx| t.ask_page(&json!({ "id": "rail", "do": "search", "arg": text }), true, cx));
    }
    pub(super) fn to_page(&mut self, what: &Value, cx: &mut Context<Self>) { self.tools.update(cx, |t, cx| t.ask_page(what, false, cx)) }
    /// "Next time: Alt + G from the game": the page says it for its own windows.
    pub(super) fn next_time(&mut self, id: i64, kind: &str, cx: &mut Context<Self>) {
        if kind != "woke-loot-filter" { return self.to_page(&json!({ "id": "rail", "do": "key-peek", "arg": id.to_string() }), cx) }
        let Some(next) = self.settings.borrow_mut().next_time(id) else { return };
        self.save_settings();
        let Some(w) = &mut self.loot_up else { return };
        w.next_time = Some((next.0, cx.spawn(async move |this, cx| {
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
