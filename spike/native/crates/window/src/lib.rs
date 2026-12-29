//! The window every tool stands in. A tool writes a `Body`, what is under the
//! title bar; the frame has the title, the player's place and size, minimizing,
//! menus, notes with Undo, the keyboard, and which window lies in front.
//! SHARED.md, section 2.
mod desk;
mod frame;
pub mod place;
mod shelf;
pub mod site;

pub use desk::{Told, Windows};
pub use shelf::Shelf;
pub use frame::{Frame, NoteLeft, edges, grips, let_go_back, lifted, pressed};

use futures::StreamExt;
use gpui::{AnyElement, AnyView, App, Context, Entity, EventEmitter, FocusHandle, Focusable, KeyDownEvent, Render, Rgba, SharedString, Subscription, Window};
use serde_json::Value;
use woke_feature::{Feature, Handle, Note};
use woke_ui::parts::{On, on};
use woke_ui::parts::popup::Popups;
use woke_ui::text_input::Field;

/// How high a window is that the player hasn't sized.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Tall {
    /** As what is in it, up to this share of the game's height. */ Fits(f32),
    /** This share of the game's height. */ Share(f32),
    /** So much, in its own pixels. */ Px(f32),
}
#[derive(Clone, Copy, Debug)]
pub struct Spec {
    pub title: &'static str,
    /// In the crest over the title: "/images/…" of the app's own pictures.
    pub picture: Option<&'static str>,
    pub width: f32,
    pub tall: Tall,
    /// Dragged by an edge it gets no smaller.
    pub least: (f32, f32),
}
impl Default for Spec {
    /// As today's WPanel.
    fn default() -> Spec { Spec { title: "", picture: None, width: 420., tall: Tall::Fits(0.75), least: (200., 120.) } }
}

/// What the title bar shows of the tool now. Asked for on every draw.
#[derive(Default)]
pub struct Head {
    /// In place of the spec's.
    pub title: Option<SharedString>,
    /// In place of the spec's, for a tool whose tabs want another: how wide it is until the player sizes it,
    /// and what is in the crest ("/images/…" or an item's picture).
    pub width: Option<f32>,
    pub picture: Option<SharedString>,
    /// Lights with their words: live, connected, a problem.
    pub lights: Vec<(Rgba, SharedString)>,
    /// When its data was had, in ms. Said once it's older than `Age::fresh`.
    pub updated: Option<(i64, Age)>,
    /// It's getting new data: what is there stays, and the window keeps its height.
    pub busy: bool,
    /// The key that opens it, as in the settings.
    pub hotkey: Option<String>,
    /// Its own keys, under the "?".
    pub keys: Vec<(&'static str, &'static str)>,
    /// Its own buttons (`parts::bits::icon_button`).
    pub buttons: Vec<AnyElement>,
    /// So much more than the spec's width now, for a part that is unfolded. A width the player set stays.
    pub wider: f32,
}
/// What stands beside the tool in the same window, on its right: the window is so much wider for as
/// long, and as high as this wants. The player's size for it is kept apart from the tool's own.
pub struct Beside { /** Shares of the game's window. */ pub width: f32, pub tall: f32, pub view: AnyElement }
/// What stands there: the player's size for each is kept by itself.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Room { /** A page of another site. */ #[default] Site, /** More about the row that's picked. */ Detail, /** That, and something big next to it. */ Wide }
/// In minutes: up to when data is fresh, and from when it's old.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Age { pub fresh: i64, pub old: i64 }
impl Default for Age { fn default() -> Age { Age { fresh: 15, old: 120 } } }

/// What a body asks of its window: `cx.emit(Say::..)`.
#[derive(Clone)]
pub enum Say {
    Shut,
    /** To its title bar, or back. */ Small(bool),
    /** Shut, for what the player goes to instead: a page in the browser, another tool. The overlay stays as it is. */ Away,
    /** The overlay goes and the game has the keyboard. */ ToGame,
    /** Its page in Settings, as its gear opens it: for "+ key". */ Settings,
    /** A note at its foot, with what Undo and Ctrl + Z do. */ Note(SharedString, Option<On<()>>),
    /** A note with a way on in place of an Undo: what its button says, and does. Only in the window, and no key presses it. */ Door(SharedString, SharedString, On<()>),
}

/// What the frame hands a new body.
#[derive(Clone)]
pub struct At {
    /** The number of its entry in the settings: a player can have a tool twice. */ pub id: i64,
    pub poe2: bool,
    /// The game's items and mods. Ask for it on every draw: it's read a moment after the start, and can get newer.
    pub data: Shelf,
    /** Menus and lists open in here, over everything in the window. */ pub popups: Entity<Popups>,
}

/// What is under the title bar. It's made when the window first opens and let
/// go a minute after it was closed, so nothing may depend on it: what works
/// with no window is the feature's (crates/feature).
///
/// Draw a column that fills its room: `div().flex().flex_col().flex_1().min_h_0()`,
/// with what scrolls inside it. The frame gives the ground, the edge and the text's colour.
pub trait Body: Render + Focusable + EventEmitter<Say> + Sized + 'static {
    /// Its wmType.
    const KIND: &'static str;
    /// Its title bar has the gear, to its page in Settings. Not for one that had none (`readonly` in its Widget).
    const SETTINGS: bool = true;
    /// While it's open no other tool's window is drawn or covers anything, today's page's neither, and
    /// opening another shuts it: a card that is looked at and gone. They come back when it goes.
    const ALONE: bool = false;
    /// It can be minimized to its title bar. One that is alone can't, unless it says so: the map card.
    const FOLDS: bool = !Self::ALONE;
    /// Its title bar has a pin. Pinned it stays on the screen while you play, and clicks go through it to
    /// the game; not pinned it shuts when the overlay goes. The player's choice is `pinned` in its entry.
    const PIN: bool = false;
    /// The app's own window, not a tool's: it has the game's Options header with only its own buttons and
    /// the close coin in it, and wears the player's own colours (`data-w-settings`).
    const OPTIONS: bool = false;
    fn spec(poe2: bool) -> Spec;
    /// What its entry in the settings starts with, its keys, `anchor` and `wmTitle` too
    /// (its `widget.ts`): an object. An entry that lacks some of it is given that. A tool has one
    /// entry for both games: what differs by game stands under a key of its own (`poe2`).
    fn first(_poe2: bool) -> Value { Value::Null }
    fn head(&mut self, _: &mut Window, _: &mut Context<Self>) -> Head { Head::default() }
    /// Asked for on every draw: the trade site of an open search, a page of the wiki.
    fn beside(&mut self, _: &mut Window, _: &mut Context<Self>) -> Option<Beside> { None }
    /// A row of buttons under the window's frame, on no ground of its own, as wide as the window. Its height
    /// counts as the window's. Asked for on every draw, not while it's minimized.
    fn row_under(&mut self, _: &mut Window, _: &mut Context<Self>) -> Option<AnyElement> { None }
    /// How big it is drawn, for a window that "Panel size" doesn't size.
    fn zoom(&self) -> Option<f32> { None }
    /// What `beside` has now.
    fn room(&self) -> Room { Room::Site }
    /// It shows a page of another site alone now, no list or card: the window is so wide and high
    /// for as long, in shares of the game's window. The player's size for it is kept apart.
    fn page(&self) -> Option<(f32, f32)> { None }
    /// Shut, not only out of sight: what it needs only while open can go (a site). It's kept a minute, and `up` says when it's open again.
    fn closed(&mut self, _: &mut Context<Self>) {}
    /// The player shuts it: its X, its menu, its key. True: it has something to ask first, and says
    /// `Say::Shut` itself once that's answered. Never asked when the overlay goes.
    fn asks(&mut self, _: &mut Context<Self>) -> bool { false }
    /// Opened at a place: `{ "tab", "spot", .. }`, with the names of tab-bar/goto-targets.ts.
    fn go(&mut self, _to: &Value, _: &mut Window, _: &mut Context<Self>) {}
    /// It came into sight, or went: the overlay, its X, and its title bar alone count.
    fn shown(&mut self, _on: bool, _: &mut Context<Self>) {}
    /// The same, but minimized it is still there: for what goes on then.
    fn up(&mut self, _on: bool, _: &mut Context<Self>) {}
    /// Escape: something of its own first (an open field, a detail). Menus are the frame's. False: nothing was open.
    fn back_out(&mut self, _: &mut Window, _: &mut Context<Self>) -> bool { false }
    /// A key nobody in the window took. True: it did something.
    fn key(&mut self, _: &KeyDownEvent, _: &mut Window, _: &mut Context<Self>) -> bool { false }
    /// The box that "/" goes to.
    fn search_box(&self) -> Option<Entity<Field>> { None }
}

/// Draws the body anew whenever its feature has something new to show.
pub fn follow<F: Feature, B: 'static>(handle: &Handle<F>, cx: &mut Context<B>) {
    let mut rings = handle.watch();
    cx.spawn(async move |this, cx| while rings.next().await.is_some() { if this.update(cx, |_, cx| cx.notify()).is_err() { break } }).detach();
}

/// The same, with something to do first.
pub fn follow_with<F: Feature, B: 'static>(handle: &Handle<F>, cx: &mut Context<B>, hear: fn(&mut B, &mut Context<B>)) {
    let mut rings = handle.watch();
    cx.spawn(async move |this, cx| while rings.next().await.is_some() { if this.update(cx, |b, cx| { hear(b, cx); cx.notify() }).is_err() { break } }).detach();
}
/// How long the frame shows a feature's note.
const NOTE: std::time::Duration = std::time::Duration::from_millis(5200);
/// A new note goes to the window's foot; its Undo and its end go back to the feature. `told`: the last one that did.
pub fn pass_on<F: Feature, B: EventEmitter<Say>>(note: Option<Note>, told: &mut u32, feature: &Handle<F>, undo: fn(u32) -> F::Do, over: fn(u32) -> F::Do, cx: &mut Context<B>) {
    let Some(note) = note.filter(|n| n.n != *told) else { return };
    *told = note.n;
    let (n, f) = (note.n, feature.clone());
    cx.emit(Say::Note(note.text.into(), note.undo.then(|| on(move |(), _: &mut Window, _: &mut App| f.act(undo(n))))));
    let f = feature.clone();
    cx.spawn(async move |_, cx| { cx.background_executor().timer(NOTE).await; f.act(over(n)) }).detach();
}

/// A body, whichever it is.
trait Held {
    fn has_settings(&self) -> bool;
    fn shrinks(&self) -> bool;
    fn pins(&self) -> bool;
    fn options(&self) -> bool;
    fn view(&self) -> AnyView;
    fn focus(&self, cx: &App) -> FocusHandle;
    fn head(&self, w: &mut Window, cx: &mut App) -> Head;
    fn beside(&self, w: &mut Window, cx: &mut App) -> Option<(Beside, Room)>;
    fn row_under(&self, w: &mut Window, cx: &mut App) -> Option<AnyElement>;
    fn page(&self, cx: &App) -> Option<(f32, f32)>;
    fn zoom(&self, cx: &App) -> Option<f32>;
    fn go(&self, to: &Value, w: &mut Window, cx: &mut App);
    fn shown(&self, on: bool, cx: &mut App);
    fn asks(&self, cx: &mut App) -> bool;
    fn closed(&self, cx: &mut App);
    fn up(&self, on: bool, cx: &mut App);
    fn back_out(&self, w: &mut Window, cx: &mut App) -> bool;
    fn key(&self, e: &KeyDownEvent, w: &mut Window, cx: &mut App) -> bool;
    fn search_box(&self, cx: &App) -> Option<Entity<Field>>;
    fn heard(&self, cx: &mut Context<Frame>) -> [Subscription; 2];
}
impl<B: Body> Held for Entity<B> {
    fn has_settings(&self) -> bool { B::SETTINGS }
    fn shrinks(&self) -> bool { B::FOLDS }
    fn pins(&self) -> bool { B::PIN }
    fn options(&self) -> bool { B::OPTIONS }
    fn view(&self) -> AnyView { self.clone().into() }
    fn focus(&self, cx: &App) -> FocusHandle { self.focus_handle(cx) }
    fn head(&self, w: &mut Window, cx: &mut App) -> Head { self.update(cx, |b, cx| b.head(w, cx)) }
    fn beside(&self, w: &mut Window, cx: &mut App) -> Option<(Beside, Room)> { self.update(cx, |b, cx| Some((b.beside(w, cx)?, b.room()))) }
    fn row_under(&self, w: &mut Window, cx: &mut App) -> Option<AnyElement> { self.update(cx, |b, cx| b.row_under(w, cx)) }
    fn page(&self, cx: &App) -> Option<(f32, f32)> { self.read(cx).page() }
    fn zoom(&self, cx: &App) -> Option<f32> { self.read(cx).zoom() }
    fn go(&self, to: &Value, w: &mut Window, cx: &mut App) { self.update(cx, |b, cx| { b.go(to, w, cx); cx.notify() }) }
    fn closed(&self, cx: &mut App) { self.update(cx, |b, cx| b.closed(cx)) }
    fn asks(&self, cx: &mut App) -> bool { self.update(cx, |b, cx| b.asks(cx)) }
    fn shown(&self, on: bool, cx: &mut App) { self.update(cx, |b, cx| b.shown(on, cx)) }
    fn up(&self, on: bool, cx: &mut App) { self.update(cx, |b, cx| b.up(on, cx)) }
    fn back_out(&self, w: &mut Window, cx: &mut App) -> bool { self.update(cx, |b, cx| b.back_out(w, cx)) }
    fn key(&self, e: &KeyDownEvent, w: &mut Window, cx: &mut App) -> bool { self.update(cx, |b, cx| b.key(e, w, cx)) }
    fn search_box(&self, cx: &App) -> Option<Entity<Field>> { self.read(cx).search_box() }
    fn heard(&self, cx: &mut Context<Frame>) -> [Subscription; 2] {
        // The head is drawn by the frame, from the body.
        [cx.observe(self, |_, _, cx| cx.notify()), cx.subscribe(self, |f, _, say: &Say, cx| f.said(say, cx))]
    }
}
