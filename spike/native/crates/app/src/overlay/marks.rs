//! What the app draws over the game itself: the marks of a scan (`woke_over`),
//! and the note that everything is hidden.
use super::{Open, Overlay, Shown};
use crate::host::Host;
use crate::platform::{self, Cmd};
use gpui::prelude::FluentBuilder as _;
use gpui::*;
use serde_json::Value;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use woke_core::{GameData, Namespace};
use woke_net::prices::book::PriceBook;
use woke_base::time::now_ms;
use woke_net::prices::unid::{Kept, Shop, UnidPrices, is_old};
use woke_net::prices::units::PriceUnit;
use woke_net::prices::worth::Worth;
use woke_over::{Over, OverEvent, Sources};
use woke_ui::theme::*;

/// What the marks are drawn with, as the overlay last had it.
#[derive(Default)]
pub(super) struct Known { book: Option<Arc<PriceBook>>, /** What falls unidentified: who knows its price, and since when the league runs. */ unid: Option<(Arc<UnidPrices>, Option<f64>)>, unit: PriceUnit, data: Option<Arc<GameData>> }

pub(super) struct Marks { pub(super) over: Entity<Over>, known: Rc<RefCell<Known>>, /** There's something to draw. */ up: bool, _heard: Subscription }

pub(super) fn new(host: Arc<Host>, settings: woke_dock::Shared, window: &mut Window, cx: &mut Context<Overlay>) -> Marks {
    let known = Rc::<RefCell<Known>>::default();
    let (book, unit, data, tips, unid) = (known.clone(), known.clone(), known.clone(), known.clone(), known.clone());
    let marks = host.marks.clone();
    let over = cx.new(|cx| Over::new(Sources {
        ask: Arc::new(move |op, args| host.ask(op, args)),
        settings, marks,
        book: Rc::new(move || book.borrow().book.clone()),
        unid: Rc::new(move |name| {
            let known = unid.borrow();
            let ((prices, start), book, data) = (known.unid.as_ref()?, known.book.as_ref()?, known.data.as_ref()?);
            prices.refill(&Shop { data: data.clone(), league: book.league.clone(), worth: Worth::from_book(book, known.unit, &book.league) }, &[name]);
            match prices.kept(&book.league, *start, name) { Kept::Sells { chaos, at, .. } => Some((chaos, is_old(at, now_ms() as f64))), _ => None }
        }),
        unit: Rc::new(move || unit.borrow().unit),
        icon: Rc::new(move |name| {
            let known = data.borrow();
            let d = known.data.as_ref()?;
            let found = [Namespace::Item, Namespace::Unique, Namespace::DivinationCard, Namespace::Gem].into_iter().find_map(|ns| d.items_by_ref(ns, name)?.first().map(|b| b.icon.to_string()))?;
            (found.starts_with('/') || found.starts_with("http")).then(|| found.into())
        }),
        tip: Rc::new(move |name| Some(Rc::new(woke_panel::by_name::name_tip(tips.borrow().data.as_ref()?, name)) as woke_over::ItemTip)),
        file: Arc::new(|name| std::fs::read_to_string(crate::paths::data().join("data").join(name)).ok()),
    }, cx));
    let _heard = cx.subscribe_in(&over, window, |this: &mut Overlay, _, e: &OverEvent, window, cx| match e {
        OverEvent::Shows(on) => { this.marks.up = *on; this.on_screen(); cx.notify() }
        OverEvent::Settings => { this.save_settings(); this.tools.read(cx).told() }
        OverEvent::Tell { topic, data } => this.host.features.told(topic, data),
        OverEvent::Area => {
            if this.marks.over.read(cx).area().is_some() && !this.active { platform::open_overlay_now() }
            this.see_tools(window.viewport_size(), cx);
            cx.notify()
        }
        OverEvent::Say { text, undo } => this.scan_note(text.clone(), *undo, cx),
        OverEvent::Failed(why) => { this.say(format!("scan: {why}")); this.note(why.clone(), cx) }
    });
    Marks { over, known, up: false, _heard }
}

impl Overlay {
    pub(super) fn marks_heard(&self, event: &Value, cx: &mut Context<Self>) { self.marks.over.update(cx, |o, cx| { o.heard(event, cx); }) }
    /// A scan's key that the marks answer. False: the page's.
    pub(super) fn marks_key(&self, target: &str, cx: &mut Context<Self>) -> bool { self.carried_key(target, cx) || self.marks.over.update(cx, |o, cx| o.key(target, cx)) }
    pub(super) fn marks_front(&self, on: bool, open: bool, cx: &mut Context<Self>) { self.marks.over.update(cx, |o, cx| { o.open(open, cx); o.front(on, cx) }) }
    /// What a page found and leaves to be drawn here.
    pub(super) fn marks_told(&self, what: &Value, cx: &mut Context<Self>) { self.marks.over.update(cx, |o, cx| o.told(what, cx)) }
    /// New prices, another league, or another game's data.
    pub(super) fn marks_know(&self, cx: &mut Context<Self>) {
        *self.marks.known.borrow_mut() = Known {
            book: self.market.as_ref().map(|(m, _)| m.prices.book()),
            unid: self.market.as_ref().map(|(_, s)| (s.unid.clone(), s.league_start)),
            unit: self.books.as_ref().map(|b| b.kit.unit()).unwrap_or_default(),
            data: self.books.as_ref().map(|b| b.kit.data.clone()),
        };
        self.marks.over.update(cx, |o, cx| o.known(cx));
    }
    pub(super) fn marks_clear(&self, cx: &mut Context<Self>) {
        self.marks_know(cx);
        self.marks.over.update(cx, |o, cx| o.clear(cx));
    }
    /// The marks lie under every window.
    pub(super) fn marks_drawn(&self) -> Option<Entity<Over>> { (!self.hidden).then(|| self.marks.over.clone()) }
    /// The box that sets where a scan looks: over every window, for as long as the overlay is open.
    pub(super) fn area_drawn(&self, cx: &App) -> Option<Entity<woke_over::AreaBox>> { self.marks.over.read(cx).area().filter(|_| self.active && !self.hidden).cloned() }
    /// What is on screen with the game in front.
    pub(super) fn drawn_in_play(&self) -> bool { self.fades.is_some() || self.hidden || self.marks.up || self.notices.keys || self.notices.left_open.on || self.rig_up() || self.play.seen || self.runes_seen() || self.kept.seen || self.stays && self.found }
    fn runes_seen(&self) -> bool { self.carried.as_ref().is_some_and(|c| c.seen) }
    /// To the log, when it changes: everything that keeps the window over the game,
    /// by name. What the dock shows there is a line of its own ("dock over the game").
    pub(super) fn say_holding(&self) {
        let open = self.open.as_ref().map(|o| match o {
            Open { shown: Shown::Window(_), fade: None, .. } => "a check nobody sees",
            Open { shown: Shown::Window(_), .. } => "a price check",
            Open { shown: Shown::Card { .. }, .. } => "a price card",
            Open { shown: Shown::Rule { .. }, .. } => "a filter card",
            Open { shown: Shown::Ready, .. } => "the ready note",
        });
        let rest = [(self.active, "the open overlay"), (self.hidden, "hide all"), (self.marks.up, "marks"), (self.runes_seen(), "carried runes"), (self.kept.seen, "a kept tooltip"), (self.stays && self.found, "a pinned window"), (self.notices.keys, "log keys"), (self.notices.left_open.on, "settings left open"), (self.rig_up(), "rig"), (self.play.seen, "dock")];
        let all: Vec<&str> = open.into_iter().chain(rest.into_iter().filter(|r| r.0).map(|r| r.1)).collect();
        let now = if all.is_empty() { "nothing".into() } else { all.join(", ") };
        if *self.holding.borrow() == now { return }
        self.say(format!("window kept up by: {now}"));
        self.holding.replace(now);
    }

    /// The key that hides every panel, and brings them back. A price check isn't one.
    pub(super) fn hide_all(&mut self, on: bool, cx: &mut Context<Self>) {
        self.hidden = on;
        self.say(format!("panels {}", if on { "hidden" } else { "shown again" }));
        // A build or an atlas strategy drawn on the game's tree stops with them.
        self.host.features.told(woke_feature::topics::HIDDEN, &on.into());
        self.to_page(&serde_json::json!({ "id": "rail", "do": "panels-hidden", "arg": if on { "1" } else { "" } }), cx);
        self.on_screen();
        self.playing(cx);
        cx.notify();
    }
    /// At the game's top: how to bring them back. Seen while you play too.
    pub(super) fn hidden_note(&self, cx: &mut Context<Self>) -> Option<impl IntoElement> {
        if !self.hidden { return None }
        let key = self.settings.borrow().value["woke"]["hideAllHotkey"].as_str().filter(|k| !k.is_empty()).map(str::to_owned);
        Some(div().absolute().top(px(6.)).left_0().right_0().flex().justify_center().child(
            div().id("panels-hidden").occlude().flex().items_center().gap(px(6.)).px(px(8.)).py(px(2.)).body(XS).text_color(DIM).bg(ca(0x0a0806, 0.96)).border_1().border_color(LINE).rounded_full().opacity(0.85)
                .child("Toolkit panels hidden")
                .when_some(key, |d, k| d.child(", press").child(woke_dock::caps(&k, 0.9)).child("to show"))
                .child(icon('\u{f06e}', XS).id("show-panels").cursor_pointer().p(px(3.)).hover(|d| d.text_color(FG)).on_click(cx.listener(|this, _, _, cx| this.hide_all(false, cx))))
        ))
    }

    /// The mouse's Back button, where nothing else took it: to the game, as Escape does.
    /// The loot filter's own window keeps it for its folders.
    pub(super) fn mouse_back(&mut self, at: Point<Pixels>, screen: Size<Pixels>, cx: &mut Context<Self>) {
        if self.active && self.loot_seen(cx) && self.loot_standing(screen).contains(&at) { return }
        if self.active { self.leave(cx) } else { self.close(cx); platform::send(Cmd::FocusGame) }
    }
    /// Back on the price check itself: it closes and the overlay stays. A pinned
    /// one stays, and the game gets the keyboard.
    pub(super) fn back_on_check(&mut self, cx: &mut Context<Self>) {
        cx.stop_propagation();
        if self.pinned { return platform::send(Cmd::FocusGame) }
        if self.shut_side_menu(cx) { return }
        self.close(cx);
        if !self.active { platform::send(Cmd::FocusGame) }
    }
}
