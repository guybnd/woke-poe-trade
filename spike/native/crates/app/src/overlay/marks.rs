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
use std::time::Duration;
use woke_core::{GameData, Namespace};
use woke_net::prices::book::PriceBook;
use woke_net::prices::units::PriceUnit;
use woke_over::{Over, OverEvent, Sources};
use woke_ui::theme::*;

/// What the marks are drawn with, as the overlay last had it.
#[derive(Default)]
pub(super) struct Known { book: Option<Arc<PriceBook>>, unit: PriceUnit, data: Option<Arc<GameData>> }

pub(super) struct Marks { over: Entity<Over>, known: Rc<RefCell<Known>>, /** There's something to draw. */ up: bool, /** The note with a way back: its words. */ undo: Option<SharedString>, _heard: Subscription }

pub(super) fn new(host: Arc<Host>, settings: woke_dock::Shared, window: &mut Window, cx: &mut Context<Overlay>) -> Marks {
    let known = Rc::<RefCell<Known>>::default();
    let (book, unit, data, tips) = (known.clone(), known.clone(), known.clone(), known.clone());
    let marks = host.marks.clone();
    let over = cx.new(|cx| Over::new(Sources {
        ask: Arc::new(move |op, args| host.ask(op, args)),
        settings, marks,
        book: Rc::new(move || book.borrow().book.clone()),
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
    let _heard = cx.subscribe_in(&over, window, |this: &mut Overlay, _, e: &OverEvent, w, cx| match e {
        OverEvent::Shows(on) => { this.marks.up = *on; this.on_screen(); cx.notify() }
        OverEvent::Settings => { this.save_settings(); this.tools.read(cx).told() }
        OverEvent::Say { text, undo } => { let text = SharedString::from(text.clone()); this.marks.undo = undo.then(|| text.clone()); this.note(text, w, cx) }
        OverEvent::Failed(why) => { this.say(format!("scan: {why}")); this.note(why.clone(), w, cx) }
    });
    Marks { over, known, up: false, undo: None, _heard }
}

impl Overlay {
    pub(super) fn marks_heard(&self, event: &Value, cx: &mut Context<Self>) { self.marks.over.update(cx, |o, cx| { o.heard(event, cx); }) }
    /// A scan's key that the marks answer. False: the page's.
    pub(super) fn marks_key(&self, target: &str, cx: &mut Context<Self>) -> bool { self.marks.over.update(cx, |o, cx| o.key(target, cx)) }
    pub(super) fn marks_front(&self, on: bool, open: bool, cx: &mut Context<Self>) { self.marks.over.update(cx, |o, cx| { o.open(open, cx); o.front(on, cx) }) }
    /// What a page found and leaves to be drawn here.
    pub(super) fn marks_told(&self, what: &Value, cx: &mut Context<Self>) { self.marks.over.update(cx, |o, cx| o.told(what, cx)) }
    /// New prices, another league, or another game's data.
    pub(super) fn marks_know(&self, cx: &mut Context<Self>) {
        *self.marks.known.borrow_mut() = Known {
            book: self.market.as_ref().map(|(m, _)| m.prices.book()),
            unit: self.books.as_ref().map(|b| b.kit.unit()).unwrap_or_default(),
            data: self.books.as_ref().map(|b| b.kit.data.clone()),
        };
        self.marks.over.update(cx, |o, cx| o.known(cx));
    }
    /// The way back on a note that has one.
    pub(super) fn marks_undo(&self, note: &SharedString, cx: &mut Context<Self>) -> Option<impl IntoElement> {
        (self.marks.undo.as_ref() == Some(note)).then(|| woke_ui::widgets::button("marks-undo").child("Undo").on_click(cx.listener(|this, _, _, cx| { this.press_undo(cx); })))
    }
    /// The Undo of the note that is up, by its button or Ctrl + Z. False: it has none.
    /// Only the note goes: a price check under it stays.
    pub(super) fn press_undo(&mut self, cx: &mut Context<Self>) -> bool {
        let words = match (&self.aside, &self.open) { (Some(t), _) => t.clone(), (None, Some(Open { shown: Shown::Note(t), .. })) => t.clone(), _ => return false };
        if self.marks.undo.take_if(|t| *t == words).is_some() { self.marks.over.update(cx, |o, cx| o.undo(cx)) }
        // In the game the mouse and the keys are the game's.
        else if !self.active { return false }
        else if let Some(back) = self.undo.take() { if let Some(f) = &self.filter { f.update(cx, |f, cx| f.undo_switch(back, cx)) } }
        else if let Some(n) = self.page_undo.take() { self.tools.read(cx).to_dock(&serde_json::json!({ "do": "note-undo", "arg": n.to_string() })) }
        else { return false }
        self.end_note(cx);
        true
    }
    /// A note of the page while it is off screen; a number 0 ends it, the page shows its own again.
    /// The row over the game has it while you play, else it stands where ours do.
    pub(super) fn page_note(&mut self, note: &Value, window: &mut Window, cx: &mut Context<Self>) {
        self.play.icons.update(cx, |p, cx| p.note(if self.active { &Value::Null } else { note }, cx));
        let text = note["text"].as_str().unwrap_or_default();
        if !text.is_empty() { self.say(format!("note: {text}")) }
        if !text.is_empty() && self.active {
            self.note_for(text.to_owned(), Duration::from_millis(note["ms"].as_u64().unwrap_or(5000)), window, cx);
            self.page_undo = note["n"].as_u64().filter(|_| note["undo"] == true);
            self.page_noted = Some(self.noted);
        } else if text.is_empty() && self.page_noted.take() == Some(self.noted) { self.end_note(cx) }
        self.playing(cx);
    }
    pub(super) fn page_undo_button(&self, cx: &mut Context<Self>) -> Option<impl IntoElement> {
        // In the game the mouse is the game's.
        self.page_undo.filter(|_| self.active)?;
        Some(woke_ui::widgets::button("page-undo").occlude().child("Undo").children(woke_ui::places::spot("button undo")).on_click(cx.listener(|this, _, _, cx| { this.press_undo(cx); })))
    }
    pub(super) fn marks_clear(&self, cx: &mut Context<Self>) {
        self.marks_know(cx);
        self.marks.over.update(cx, |o, cx| o.clear(cx));
    }
    /// The marks lie under every window.
    pub(super) fn marks_drawn(&self) -> Option<Entity<Over>> { (!self.hidden).then(|| self.marks.over.clone()) }
    /// What is on screen with the game in front.
    pub(super) fn drawn_in_play(&self) -> bool { self.hidden || self.marks.up || self.notices.keys || self.notices.left_open.on || self.rig_up() || self.play.seen || self.kept.seen }
    /// To the log, when it changes: everything that keeps the window over the game,
    /// by name. What the dock shows there is a line of its own ("dock over the game").
    pub(super) fn say_holding(&self) {
        let open = self.open.as_ref().map(|o| match o {
            Open { shown: Shown::Window(_), fade: None, .. } => "a check nobody sees",
            Open { shown: Shown::Window(_), .. } => "a price check",
            Open { shown: Shown::Card { .. }, .. } => "a price card",
            Open { shown: Shown::Rule { .. }, .. } => "a filter card",
            Open { shown: Shown::Note(_), .. } => "a note",
            Open { shown: Shown::Ready, .. } => "the ready note",
        });
        let rest = [(self.active, "the open overlay"), (self.aside.is_some(), "a note over a check"), (self.hidden, "hide all"), (self.marks.up, "marks"), (self.kept.seen, "a kept tooltip"), (self.notices.keys, "log keys"), (self.notices.left_open.on, "settings left open"), (self.rig_up(), "rig"), (self.play.seen, "dock")];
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
        if !self.hidden && self.loot_up.is_some() && self.active && self.loot_standing(screen).contains(&at) { return }
        if self.active { self.leave(cx) } else { self.close(cx); platform::send(Cmd::FocusGame) }
    }
    /// Back on the price check itself: it closes and the overlay stays. A pinned
    /// one stays, and the game gets the keyboard.
    pub(super) fn back_on_check(&mut self, cx: &mut Context<Self>) {
        cx.stop_propagation();
        if self.pinned { return platform::send(Cmd::FocusGame) }
        if !self.shut_side_menu(cx) { self.close(cx) }
    }
}
