//! What the app hands every price check: the prices it saved, the saved
//! searches and the small files today's tools share.
use super::Overlay;
use crate::host::Host;
use crate::paths;
use gpui::Context;
use serde_json::Value;
use std::rc::Rc;
use std::sync::Arc;
use woke_panel::docs::Shelf;
use woke_panel::ninja::Span;
use woke_panel::{KeepMagicBase, Panel, SavedPrices, Searches};

const NET_WORTH: &str = "woke-net-worth";
const TRADE_SEARCHES: &str = "woke-trade-searches";

pub(super) fn ask(host: &Host, op: &str, args: &Value) -> Option<Value> { serde_json::from_str(&host.ask(op, args)?.ok()?).ok() }

pub(super) fn saved_prices(host: &Arc<Host>) -> SavedPrices {
    let host = host.clone();
    Arc::new(move |args| ask(&host, "market-series", &args))
}

pub(super) struct Links { saved: SavedPrices, shelf: Shelf, listed: bool, searches: Option<Searches>, magic: KeepMagicBase }
impl Links {
    /// Before the market is given.
    pub fn add(self, panel: Panel, cx: &mut Context<Panel>) -> Panel {
        let panel = panel.with_saved(self.saved).with_docs(self.shelf, self.listed).with_magic_base(self.magic);
        match self.searches { Some(s) => panel.with_searches(s, cx), None => panel }
    }
}

impl Overlay {
    /// The small files a check keeps.
    pub(super) fn shelf(&self) -> Shelf {
        let host = self.host.clone();
        Arc::new(move |op, args| {
            let Some(answer) = woke_pages::doc_answer(&paths::kept(), op, &args) else { return ask(&host, op, &args) };
            // A page keeps its files in memory: it reads this one again.
            if op == "doc-put" && answer.is_ok() { host.doc_changed(&args["collection"], &args["key"]) }
            answer.ok()
        })
    }
    pub(super) fn links(&self, cx: &mut Context<Self>) -> Links {
        let shelf = self.shelf();
        let s = self.settings.borrow();
        let (settings, this) = (self.settings.clone(), cx.weak_entity());
        let searches: Searches = Rc::new(move |edit, cx| {
            let changed = woke_price::saved_search::in_window(&mut settings.borrow_mut().value, edit);
            if !changed { return }
            // The check asking is in use until this is done.
            let this = this.clone();
            cx.defer(move |cx| { let _ = this.update(cx, |this, cx| this.settings_changed_here(cx)); });
        });
        let (settings, this) = (self.settings.clone(), cx.weak_entity());
        let magic: KeepMagicBase = Rc::new(move |choice, groups, cx| {
            if !woke_choices::keep_magic_base(&mut settings.borrow_mut().value, choice, groups) { return }
            let this = this.clone();
            cx.defer(move |cx| { let _ = this.update(cx, |this, cx| this.settings_changed_here(cx)); });
        });
        Links {
            magic, saved: saved_prices(&self.host), shelf,
            listed: s.widget_on(NET_WORTH) && s.widget(NET_WORTH).is_object(),
            searches: s.widget_on(TRADE_SEARCHES).then_some(searches),
        }
    }
    /// A native window changed the settings: kept, and the pages take it over so
    /// they don't put their older copy back.
    pub(super) fn settings_changed_here(&mut self, cx: &mut Context<Self>) {
        self.save_settings();
        self.apply_settings(cx);
        self.tools.read(cx).told();
        self.dock.update(cx, |_, cx| cx.notify());
    }
}

/// Which stretch of prices the instant card's graph shows.
pub(super) const SPAN: &str = "card-range.json";
/// Which stretch the price line under a tooltip shows, kept as the player picks it.
const TIP_SPAN: &str = "tip-range.json";
pub(super) fn keep_tip_days() {
    let first = super::place::load::<String>(TIP_SPAN).and_then(|w| Span::of(&w)).unwrap_or(Span::Week);
    woke_panel::ninja::tip_days(first, |s| super::place::save(TIP_SPAN, &s.word()));
}
/// As last left; the first time, as today's app was.
pub(super) fn first_span(brought: impl FnOnce() -> serde_json::Map<String, Value>) -> Span {
    if let Some(kept) = super::place::load::<String>(SPAN) { return Span::of(&kept).unwrap_or(Span::Day) }
    let span = brought().get("woke.instantRange").and_then(Value::as_str).and_then(Span::of).unwrap_or(Span::Day);
    super::place::save(SPAN, &span.word());
    span
}
