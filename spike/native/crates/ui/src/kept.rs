//! What stands around a tooltip of a thing in the game, and the ones a player keeps: with Alt
//! held a tooltip is dragged by its name and stays where it's dropped, over
//! everything, until its X or Escape. Dropped on another kept one it snaps beside
//! it, and the lines the other lacks are lit. Its pin leaves it over the game when
//! the overlay closes. The page's tooltip.ts and GameTooltip.vue.
//!
//! [`wrap`] is for whoever makes a tooltip, whatever view it is; a tooltip that is
//! only a hint in words stays `widgets::tip`. [`KeptTips`] holds the kept ones; whoever owns the window makes one, says so with
//! [`KeptTips::host`] and draws it over everything else while it is [`KeptTips::busy`].
use crate::places::Placed as _;
use crate::theme::*;
use crate::widgets::tip;
use gpui::{AnyElement, AnyView, App, AvailableSpace, Bounds, Context, CursorStyle, Div, Element, ElementId, Entity, EntityId, Global, GlobalElementId, InspectorElementId, LayoutId, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Point, Size, Style, Window, canvas, div, fill, point, prelude::*, px, zoomed};
use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::rc::Rc;

/// The room a tooltip has around it, for a word's card that hangs over its edge.
const GAP: f32 = 15.;
/// The part a tooltip is dragged by: its name bar.
const HANDLE: f32 = 44.;
/// A press that moves less is a click.
const DRAG: f32 = 4.;
const EDGE: f32 = 8.;
const MOST: usize = 6;
/// The areas of words' cards count from here, those of tooltips from 1.
const WORDS: usize = 0x100_0000;
const LIT: u32 = 0x6fa8ff;

type Lines = Rc<RefCell<Rc<HashSet<String>>>>;

thread_local! {
    /// Something was laid out that Alt shows more of, since this was last asked.
    static SAID: Cell<bool> = const { Cell::new(false) };
    /// A kept tooltip is being placed.
    static KEPT: Cell<bool> = const { Cell::new(false) };
    /// The kept ones and the words' cards, as last drawn, each over the one before; and how many of them the one being placed
    /// is over. Without one of them being placed that is where the tooltip at the pointer is.
    static PLACES: RefCell<Vec<Bounds<Pixels>>> = const { RefCell::new(vec![]) };
    static OVER: Cell<usize> = const { Cell::new(0) };
    /// The tooltip at the pointer.
    static LIVE: Cell<Option<EntityId>> = const { Cell::new(None) };
    /// Alt is held in the game, which has the keyboard.
    static IN_GAME: Cell<bool> = const { Cell::new(false) };
    /// The kept tooltip being drawn takes clicks.
    static NEAR: Cell<bool> = const { Cell::new(false) };
    /// A kept tooltip is being laid out.
    static LAID: Cell<bool> = const { Cell::new(false) };
}
/// Alt shows more in the tooltip being made: it says so at its foot.
pub fn says() { SAID.set(true) }
/// The tooltip being placed is a kept one.
pub fn is_kept() -> bool { KEPT.get() }
/// The mouse is on a kept one or a word's card that lies over what is being placed.
pub fn is_covered(w: &Window) -> bool { let at = w.mouse_position() * w.zoom(); PLACES.with_borrow(|c| c.iter().skip(OVER.get()).any(|c| c.contains(&at))) }
/// Alt is held, in our window or in the game under it.
pub fn alt(w: &Window) -> bool { w.modifiers().alt || IN_GAME.get() }

/// The tooltip being drawn stays where it is, so what is in it can be clicked: one kept, or with Alt held.
pub fn holds(w: &Window) -> bool { w.modifiers().alt || NEAR.get() }

/// The tooltip being laid out shows what is hidden in it till Alt is held: a kept one has all of it.
pub fn shows_all(w: &Window) -> bool { alt(w) || LAID.get() }

/// Drawn over a tooltip, outside its box: a word's own card. `true`: over the kept ones.
pub type Layer = Rc<dyn Fn(bool) -> AnyElement>;

// ---- which lines two of them share ----

thread_local! {
    /// The lines of the kept tooltip being placed now.
    static READ: RefCell<Option<HashSet<String>>> = const { RefCell::new(None) };
    /// While one is painted: what its pair has.
    static THEIRS: RefCell<Option<Rc<HashSet<String>>>> = const { RefCell::new(None) };
}
fn plain(t: &str) -> String { t.split_whitespace().collect::<Vec<_>>().join(" ") }
/// A tooltip's line is being placed.
pub fn line_placed(text: &str) { READ.with_borrow_mut(|r| if let Some(r) = r { let t = plain(text); if !t.is_empty() { r.insert(t); } }) }
/// Lights the line about to be painted at `b`, if the pair lacks it.
pub fn light_line(text: &str, b: Bounds<Pixels>, w: &mut Window) {
    if !THEIRS.with_borrow(|t| t.as_ref().is_some_and(|t| { let own = plain(text); !own.is_empty() && !t.contains(&own) })) { return }
    let b = Bounds::new(b.origin - point(px(4.), px(0.)), b.size + gpui::size(px(8.), px(0.)));
    w.paint_quad(fill(b, ca(LIT, 0.18)));
    w.paint_quad(fill(Bounds::new(b.origin, gpui::size(px(2.), b.size.height)), ca(LIT, 0.8)));
}
/// The same for a line that is an element: behind its words.
pub fn lit(text: String, line: Div) -> Div {
    let own = text.clone();
    line.relative().child(canvas(move |b, w, _| { line_placed(&own); crate::places::line(&own, b, w) }, move |b, _, w, _| light_line(&text, b, w)).absolute().top_0().left_0().size_full())
}

// ---- one tooltip ----

/// An item's tooltip with what every one has: the room to the pointer, the words
/// that say more, the line about Alt, and the bar it is dragged by.
struct Tip {
    inner: AnyView,
    layer: Option<Layer>,
    /// Its row has a menu on right-click.
    menu: bool,
    /// Alt shows more in it.
    says: Rc<Cell<bool>>,
    /// Which kept one it is.
    kept: Option<usize>,
    lines: Lines,
}
/// `menu`: its row has the item menu, and the player may not know yet.
pub fn wrap(inner: impl Into<AnyView>, layer: Option<Layer>, menu: bool, cx: &mut App) -> AnyView {
    let inner = inner.into();
    gpui::tooltip_is(gpui::TipKind::Item { around: px(GAP) });
    cx.new(|_| Tip { inner, layer, menu, says: Rc::new(Cell::new(SAID.take())), kept: None, lines: Lines::default() }).into()
}

/// Tells whoever made `tip` with [`wrap`] once the player drags it off: it's theirs no more.
pub fn once_kept<V: 'static>(tip: &AnyView, cx: &mut Context<V>, f: impl Fn(&mut V, &mut Context<V>) + 'static) -> Option<gpui::Subscription> {
    let tip = tip.clone().downcast::<Tip>().ok()?;
    Some(cx.observe(&tip, move |v, t, cx| if t.read(cx).kept.is_some() { f(v, cx) }))
}

/// The line under a tooltip. Read after the tooltip is laid out, so it knows what's in it.
#[derive(IntoElement)]
struct KeyLine { says: Rc<Cell<bool>>, kept: Option<(bool, bool)>, menu: bool }
impl RenderOnce for KeyLine {
    fn render(self, w: &mut Window, _: &mut App) -> impl IntoElement {
        if SAID.take() { self.says.set(true) }
        let (stays, keeps) = w.tooltip_stays();
        let alt = w.modifiers().alt && stays;
        let line = |key: Option<&'static str>, text: &'static str| div().w_full().flex().flex_wrap().items_center().justify_center().text_center().gap(px(6.)).px(px(8.)).pt(px(3.)).pb(px(4.))
            .bg(TIP_BG).border_1().border_t_0().border_color(LINE).body(XS).text_color(DIM).children(key.map(crate::parts::bits::keys)).child(div().max_w_full().relative().children(crate::places::word(|| text)).child(text));
        let own = match self.kept {
            Some((true, _)) => Some(line(Some("Alt"), "Hold to move or close · clicks go to the game").text_color(GOLD_HI)),
            Some((_, true)) => Some(line(None, "Lines the other lacks are lit · drag apart to split")),
            Some(_) => Some(line(None, "Drag the name to move, or onto another kept one to compare")),
            None if alt => Some(line(Some("Alt"), "Let go to close · drag the name to keep it")),
            None => match keeps {
                gpui::TipKeeps::Alt => self.says.get().then(|| line(Some("Alt"), "Hold to Inspect")),
                gpui::TipKeeps::Click => Some(line(Some("Alt + Click"), "Keep Open")),
                gpui::TipKeeps::Never => None,
            },
        };
        div().w_full().flex().flex_col().debug_selector(|| "tip-key-line".into()).children(own)
            .children((self.menu && self.kept.is_none()).then(|| line(Some("Right-click"), "wiki, trade, copy, price check")))
    }
}

/// `top` as wide as it wants to be, and `foot` under it in that width: words that wrap
/// can only say how tall they are once the width is known.
/// `near`: it's a kept one that takes clicks.
struct Under { top: AnyElement, foot: AnyElement, near: bool, kept: bool }
impl Element for Under {
    type RequestLayoutState = Pixels;
    type PrepaintState = ();
    fn id(&self) -> Option<ElementId> { None }
    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> { None }
    fn request_layout(&mut self, _: Option<&GlobalElementId>, _: Option<&InspectorElementId>, w: &mut Window, cx: &mut App) -> (LayoutId, Pixels) {
        let was = (NEAR.replace(self.near), LAID.replace(self.kept));
        let top = self.top.layout_as_root(AvailableSpace::min_size(), w, cx);
        NEAR.set(was.0);
        LAID.set(was.1);
        let foot = self.foot.layout_as_root(gpui::size(AvailableSpace::Definite(top.width), AvailableSpace::MinContent), w, cx);
        let style = Style { size: gpui::size(top.width.into(), (top.height + foot.height).into()), flex_shrink: 0., ..Default::default() };
        (w.request_layout(style, None, cx), top.height)
    }
    fn prepaint(&mut self, _: Option<&GlobalElementId>, _: Option<&InspectorElementId>, b: Bounds<Pixels>, top: &mut Pixels, w: &mut Window, cx: &mut App) {
        self.top.prepaint_at(b.origin, w, cx);
        self.foot.prepaint_at(b.origin + point(px(0.), *top), w, cx);
    }
    fn paint(&mut self, _: Option<&GlobalElementId>, _: Option<&InspectorElementId>, _: Bounds<Pixels>, _: &mut Pixels, _: &mut (), w: &mut Window, cx: &mut App) {
        self.top.paint(w, cx);
        self.foot.paint(w, cx);
    }
}

fn round(id: &'static str, right: f32, sign: AnyElement, help: &'static str) -> gpui::Stateful<Div> {
    div().placed(id).debug_selector(move || id.into()).absolute().top(px(4.)).right(px(right)).size(px(20.)).rounded_full().flex().items_center().justify_center().occlude().cursor_pointer()
        .bg(ca(0x140e08, 0.92)).border_1().border_color(c(0x6b5636)).text_color(c(0xd8cfc0)).hover(|s| s.text_color(c(0xffffff)).bg(c(0x3a2c18))).tooltip(tip(help)).child(sign)
}

impl Render for Tip {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let host = cx.try_global::<Host>().map(|h| h.0.clone());
        if self.kept.is_none() { LIVE.set(Some(cx.entity_id())) }
        let kept = self.kept.and_then(|id| { let h = host.as_ref()?.read(cx); Some((h.at(id)?, h.open || h.alt)) }).map(|(k, near)| (k.over, k.pair, near));
        let pair = kept.and_then(|k| k.1).and_then(|p| Some(host.as_ref()?.read(cx).at(p)?.lines.clone()));
        let paired = pair.is_some();
        let (own, before, is_kept) = (self.lines.clone(), pair, kept.is_some());
        // Only the second canvas knows all that is in between.
        let start = canvas(move |_, _, _| if is_kept { READ.set(Some(HashSet::new())); KEPT.set(true) }, move |_, _, _, _| {
            THEIRS.set(before.map(|b| b.borrow().clone()))
        }).absolute().size_0();
        let end = canvas(move |_, _, _| { if let Some(read) = READ.take() { *own.borrow_mut() = Rc::new(read) } KEPT.set(false) }, move |b: Bounds<Pixels>, _, w, _| {
            THEIRS.set(None);
            if paired { w.paint_quad(gpui::outline(b, ca(LIT, 0.85), gpui::BorderStyle::Solid)) }
        }).absolute().top_0().left_0().size_full();
        let me = cx.entity();
        let handle = host.filter(|_| w.modifiers().alt && w.tooltip_stays().0 || is_kept).map(|host| {
            let here = Rc::new(Cell::new(Point::default()));
            let seen = here.clone();
            div().placed("tip-handle").debug_selector(|| "tip-handle".into()).absolute().top_0().left_0().w_full().h(px(HANDLE)).cursor(CursorStyle::OpenHand)
                .child(canvas(move |b, _, _| seen.set(b.origin), |_, _, _, _| ()).absolute().size_full())
                .on_mouse_down(MouseButton::Left, move |e: &MouseDownEvent, w, cx| {
                    let z = w.zoom();
                    let me = me.clone();
                    host.update(cx, |h, cx| h.press(me, e.position * z, here.get() * z, z, cx));
                    cx.stop_propagation();
                    w.prevent_default();
                })
        });
        let id = self.kept;
        let buttons = kept.zip(id).filter(|(k, _)| k.2).map(|((over, ..), id)| {
            let act = |f: fn(&mut KeptTips, usize, &mut Context<KeptTips>)| move |_: &gpui::ClickEvent, _: &mut Window, cx: &mut App| if let Some(h) = cx.try_global::<Host>().map(|h| h.0.clone()) { h.update(cx, |h, cx| f(h, id, cx)) };
            [round("tip-close", 4., div().body(MD).child("×").into_any_element(), "Close").on_click(act(KeptTips::close)),
             round("tip-over", 28., icon('\u{f08d}', px(9.)).into_any_element(), if over { "Stays over the game\n[[Click]] to let it close with the overlay" } else { "Keep it over the game while you play\n[[Alt]] Hold to move or close it there" })
                .when(over, |d| d.text_color(c(0x0b0b0b)).bg(GOLD_HI).border_color(GOLD_HI)).on_click(act(KeptTips::over))]
        });
        let away = kept.is_some_and(|k| !k.2);
        div().relative().children(crate::places::spot(move || id.map_or("item-tip".to_string(), |id| format!("kept-tip-{id}")))).debug_selector(|| "item-tip".into()).when(!is_kept, |d| d.p(px(GAP))).flex().flex_col().items_start()
            .child(Under {
                near: kept.is_some_and(|k| k.2), kept: is_kept,
                top: div().relative().child(start).child(self.inner.clone()).child(end).children(handle).children(buttons.into_iter().flatten()).into_any_element(),
                foot: KeyLine { says: self.says.clone(), kept: kept.map(|_| (away, paired)), menu: self.menu }.into_any_element(),
            })
            .children(self.layer.as_ref().filter(|_| !is_kept).map(|l| l(false)))
    }
}

// ---- the kept ones ----

struct Kept {
    id: usize,
    view: Entity<Tip>,
    /// Its top left in the window's own pixels.
    at: Point<Pixels>,
    size: Rc<Cell<Size<Pixels>>>,
    zoom: f32,
    over: bool,
    pair: Option<usize>,
    lines: Lines,
}
enum Held { /** Still the one at the pointer. */ Live { view: Entity<Tip>, zoom: f32 }, Kept(usize) }
struct Drag { what: Held, from: Point<Pixels>, grab: Point<Pixels>, moved: bool }

struct Host(Entity<KeptTips>);
impl Global for Host {}

pub struct KeptTips {
    list: Vec<Kept>,
    /// Keywords' own cards kept with Alt + click, each opened from the one before.
    words: Vec<WordCard>,
    /// The kept one the first of them was opened from. They are over every other tooltip, but for the kept ones pressed since.
    words_of: Option<usize>,
    /// Or the one at the pointer, until it's kept as well.
    words_live: Option<EntityId>,
    pressed: Vec<usize>,
    next: usize,
    drag: Option<Drag>,
    /// The overlay has the mouse.
    open: bool,
    /// Alt is held in the game.
    alt: bool,
}
impl KeptTips {
    pub fn host(cx: &mut App) -> Entity<KeptTips> {
        let it = cx.new(|_| KeptTips { list: vec![], words: vec![], words_of: None, words_live: None, pressed: vec![], next: 1, drag: None, open: true, alt: false });
        cx.set_global(Host(it.clone()));
        it
    }
    /// Something of it is to be drawn, or a drag to be followed.
    pub fn busy(&self) -> bool { self.drag.is_some() || if self.open { !self.list.is_empty() || !self.words.is_empty() } else { self.in_play() } }
    /// One stays over the game.
    pub fn in_play(&self) -> bool { self.list.iter().any(|k| k.over) }
    /// The overlay opened or closed: only the pinned ones stay while you play.
    pub fn opened(&mut self, on: bool, cx: &mut Context<Self>) {
        if self.open == on { return }
        (self.open, self.alt, self.drag) = (on, false, None);
        IN_GAME.set(false);
        if !on { self.shut_words(0) }
        self.settle();
        cx.notify();
    }
    /// Alt went down or up in the game.
    pub fn alt(&mut self, on: bool, cx: &mut Context<Self>) {
        let on = on && !self.open;
        IN_GAME.set(on);
        if std::mem::replace(&mut self.alt, on) != on { if !on { self.drag = None } cx.notify() }
    }
    /// The other game came up.
    pub fn clear(&mut self, cx: &mut Context<Self>) {
        self.list.clear();
        self.shut_words(0);
        self.drag = None;
        self.settle();
        cx.notify();
    }
    /// Where the ones over the game stand, words' cards kept from them too, in the window's own pixels, and whether they take clicks now.
    pub fn areas(&self) -> (Vec<(usize, Bounds<Pixels>)>, bool) {
        if self.open { return (vec![], false) }
        let words = self.words.iter().enumerate().filter(|_| self.in_play()).map(|(i, c)| (WORDS + i, Bounds::new(c.at, c.size.get())));
        (self.list.iter().filter(|k| k.over).map(|k| (k.id, Bounds::new(k.at, k.size.get()))).chain(words).collect(), self.alt)
    }
    /// Closes the one under the mouse. False: none is there.
    pub fn escape(&mut self, at: Point<Pixels>, cx: &mut Context<Self>) -> bool {
        let top = self.front(at).map(|k| k.id);
        if !top.is_some_and(|id| self.pressed.contains(&id)) && let Some(i) = self.words.iter().rposition(|c| c.has(at)) { self.close_words(i, cx); return true }
        let Some(id) = top else { return false };
        self.close(id, cx);
        true
    }
    /// For tests: each kept one with the one it's compared with.
    pub fn pairs(&self) -> Vec<(usize, Option<usize>)> { let mut l: Vec<_> = self.list.iter().map(|k| (k.id, k.pair)).collect(); l.sort(); l }
    /// For tests: how many of its lines are lit.
    pub fn lacks(&self, id: usize) -> usize {
        let Some((own, theirs)) = self.at(id).and_then(|k| Some((k.lines.borrow().clone(), self.at(k.pair?)?.lines.borrow().clone()))) else { return 0 };
        own.difference(&theirs).count()
    }
    fn at(&self, id: usize) -> Option<&Kept> { self.list.iter().find(|k| k.id == id) }
    fn close(&mut self, id: usize, cx: &mut Context<Self>) {
        self.list.retain(|k| k.id != id);
        self.alone(id);
        self.left();
        self.settle();
        cx.notify();
    }
    /// The last one left the game: the cards of its words go too, with nothing to show them by.
    fn left(&mut self) { if !self.open && !self.in_play() { self.shut_words(0) } }
    fn over(&mut self, id: usize, cx: &mut Context<Self>) {
        for k in &mut self.list { if k.id == id { k.over = !k.over } }
        self.left();
        self.settle();
        cx.notify();
    }
    /// Nothing is compared with it any more.
    fn alone(&mut self, id: usize) { for k in &mut self.list { if k.id == id || k.pair == Some(id) { k.pair = None } } }
    /// To the front, with the words' cards that were opened from it.
    fn raise(&mut self, id: usize) {
        self.pressed.retain(|p| *p != id);
        if self.words_of == Some(id) { self.pressed.clear() } else if !self.words.is_empty() { self.pressed.push(id) }
        if let Some(i) = self.list.iter().position(|k| k.id == id) { let k = self.list.remove(i); self.list.push(k) }
    }

    /// `at` and `corner`, the tooltip's top left, in the window's own pixels.
    fn press(&mut self, view: Entity<Tip>, at: Point<Pixels>, corner: Point<Pixels>, zoom: f32, cx: &mut Context<Self>) {
        let what = match self.list.iter().find(|k| k.view == view) { Some(k) => Held::Kept(k.id), None => Held::Live { view, zoom } };
        if let Held::Kept(id) = what { self.raise(id) }
        self.drag = Some(Drag { what, from: at, grab: at - corner, moved: false });
        cx.notify();
    }
    fn dragged(&mut self, to: Point<Pixels>, window: &mut Window, cx: &mut Context<Self>) {
        let Some(mut d) = self.drag.take() else { return };
        let far = to - d.from;
        d.moved |= f32::from(far.x).hypot(f32::from(far.y)) > DRAG;
        if d.moved {
            if let Held::Live { view, zoom } = &d.what {
                let id = self.next;
                self.next += 1;
                // It comes to the front, with the words' cards if they were opened from it.
                if !self.words.is_empty() {
                    if self.words_live == Some(view.entity_id()) { self.words_of = Some(id) }
                    self.raise(id);
                }
                let lines = view.update(cx, |t, cx| { t.kept = Some(id); cx.notify(); t.lines.clone() });
                self.list.push(Kept { id, view: view.clone(), at: to - d.grab, size: Rc::default(), zoom: *zoom, over: false, pair: None, lines });
                while self.list.len() > MOST { let gone = self.list.remove(0).id; self.alone(gone) }
                d.what = Held::Kept(id);
                window.hide_tooltip();
            }
            let all = window.viewport_size();
            if let Held::Kept(id) = d.what && let Some(k) = self.list.iter_mut().find(|k| k.id == id) {
                let to = to - d.grab;
                let wide = k.size.get().width.min(px(80.));
                k.at = point(to.x.min(all.width - wide).max(px(EDGE)), to.y.min(all.height - px(30.)).max(px(EDGE)));
            }
        }
        self.drag = Some(d);
        cx.notify();
    }
    fn dropped(&mut self, at: Point<Pixels>, window: &mut Window, cx: &mut Context<Self>) {
        let Some(d) = self.drag.take() else { return };
        cx.notify();
        let Held::Kept(id) = d.what else { return };
        // A click on the name isn't a move: a pair stays one.
        if !d.moved { return }
        self.alone(id);
        let Some(size) = self.at(id).map(|k| k.size.get()) else { return };
        let Some((other, there, wide)) = self.list.iter().rev().find(|k| k.id != id && (self.open || k.over) && k.has(at)).map(|k| (k.id, k.at, k.size.get().width)) else { return };
        // Beside it on the right, else on the left, else both move so both show; tops lined up.
        let (right, end) = (there.x + wide, window.viewport_size().width - px(EDGE));
        let (x, theirs) = if right + size.width <= end { (right, there.x) }
            else if there.x - size.width >= px(EDGE) { (there.x - size.width, there.x) }
            else { let x = (end - size.width).max(px(EDGE)); (x, (x - wide).max(px(EDGE))) };
        self.alone(other);
        for k in &mut self.list {
            if k.id == id { (k.at, k.pair) = (point(x, there.y), Some(other)) }
            if k.id == other { (k.at.x, k.pair) = (theirs, Some(id)) }
        }
    }
    fn close_words(&mut self, from: usize, cx: &mut Context<Self>) { self.shut_words(from); cx.notify() }
    fn shut_words(&mut self, from: usize) {
        self.words.truncate(from);
        if self.words.is_empty() { (self.words_of, self.words_live) = (None, None); self.pressed.clear() }
        self.settle();
    }
    /// Nothing is drawn any more, so nothing is covered.
    fn settle(&self) { if !self.busy() { PLACES.take(); OVER.set(0) } }
    /// The front one at a place, of those that show.
    fn front(&self, at: Point<Pixels>) -> Option<&Kept> {
        self.list.iter().rev().find(|k| (self.open || k.over) && k.has(at))
    }
}
impl Kept { fn has(&self, p: Point<Pixels>) -> bool { Bounds::new(self.at, self.size.get()).contains(&p) } }

/// A word's own card, kept with Alt + click. Places are in the window's own pixels.
pub struct WordCard { /** Which word. */ pub key: usize, pub draw: Rc<dyn Fn() -> AnyElement>, pub layer: Layer, /** The word's middle. */ pub word: Point<Pixels>, pub at: Point<Pixels>, pub size: Rc<Cell<Size<Pixels>>>, pub zoom: f32 }
impl WordCard { fn has(&self, p: Point<Pixels>) -> bool { Bounds::new(self.at, self.size.get()).contains(&p) } }
pub fn word_kept(key: usize, cx: &App) -> bool { cx.try_global::<Host>().is_some_and(|h| h.0.read(cx).words.iter().any(|w| w.key == key)) }
/// Alt + click on a word's card: it stays. False: nobody keeps them here.
pub fn keep_word(card: WordCard, from_kept: bool, cx: &mut App) -> bool {
    let Some(h) = cx.try_global::<Host>().map(|h| h.0.clone()) else { return false };
    h.update(cx, |h, cx| {
        // One from another tooltip starts anew; one from a kept card's words stands over it.
        let tip = if from_kept { h.front(card.word).map(|k| k.id) } else { None };
        let on_card = h.words.iter().any(|w| w.has(card.word)) && !tip.is_some_and(|id| h.pressed.contains(&id));
        if !from_kept || !on_card {
            h.shut_words(0);
            (h.words_of, h.words_live) = (tip, if from_kept { None } else { LIVE.get() });
        }
        h.pressed.clear();
        h.words.push(card);
        cx.notify();
    });
    true
}

impl Render for KeptTips {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let me = cx.entity();
        let drag = self.drag.is_some().then(|| canvas(|_, _, _| (), move |_, _, w, _| {
            let it = me.clone();
            w.on_mouse_event(move |e: &MouseMoveEvent, phase, w, cx| if phase.capture() {
                let held = e.pressed_button == Some(MouseButton::Left);
                it.update(cx, |k, cx| if held { k.dragged(e.position, w, cx) } else { k.dropped(e.position, w, cx) });
                cx.stop_propagation();
            });
            let it = me.clone();
            w.on_mouse_event(move |e: &MouseUpEvent, phase, w, cx| if phase.capture() && e.button == MouseButton::Left { it.update(cx, |k, cx| k.dropped(e.position, w, cx)) });
        }).absolute().size_0());
        let (open, alt) = (self.open, self.alt);
        let mark = |on: bool, over: usize| canvas(move |_, _, _| { KEPT.set(on); OVER.set(over) }, |_, _, _, _| ()).absolute().size_0();
        let measured = |size: &Rc<Cell<Size<Pixels>>>| {
            let (size, me) = (size.clone(), cx.entity().downgrade());
            canvas(move |b: Bounds<Pixels>, w, cx| if size.replace(b.size) != b.size { let me = me.clone(); w.defer(cx, move |_, cx| { let _ = me.update(cx, |_, cx| cx.notify()); }) }, |_, _, _, _| ()).absolute().top_0().left_0().size_full()
        };
        let zoom = self.words.last().map(|w| w.zoom).or(self.list.last().map(|k| k.zoom)).unwrap_or(1.);
        let over = self.words.last().map(|w| w.layer.clone()).or(self.list.iter().rev().find_map(|k| k.view.read(cx).layer.clone()));
        let (front, behind): (Vec<_>, Vec<_>) = self.list.iter().filter(|k| open || k.over).partition(|k| self.pressed.contains(&k.id));
        let place = |k: &&Kept| Bounds::new(k.at, k.size.get());
        let live = behind.len();
        PLACES.set(behind.iter().map(place).chain(self.words.iter().map(|w| Bounds::new(w.at, w.size.get()))).chain(front.iter().map(place)).collect());
        OVER.set(live);
        let lies = |over: usize| canvas(move |_, _, _| OVER.set(over), |_, _, _, _| ()).absolute().size_0();
        let tips = |all: Vec<&Kept>, first: usize| all.into_iter().enumerate().map(|(i, k)| {
            let id = k.id;
            div().id(("kept", id)).debug_selector(move || format!("kept-{id}")).absolute().left(k.at.x).top(k.at.y).when(open || alt, |d| d.occlude())
                .when(!open && !alt, |d| d.opacity(0.9)).when(self.drag.is_some(), |d| d.cursor(CursorStyle::ClosedHand))
                .on_any_mouse_down(cx.listener(move |this, _, _, cx| { this.raise(id); cx.notify(); cx.stop_propagation() }))
                .child(lies(first + i + 1)).child(zoomed(k.zoom, k.view.clone())).child(lies(live)).child(measured(&k.size)).children(crate::places::spot(|| format!("kept-{id}")))
        }).collect::<Vec<_>>();
        let (behind, front) = (tips(behind, 0), tips(front, live + self.words.len()));
        let words = self.words.iter().enumerate().map(|(i, word)| {
            let x = round("word-close", 4., div().body(MD).child("×").into_any_element(), "Close").on_click(cx.listener(move |this, _, _, cx| this.close_words(i, cx)));
            div().placed(("kept-word", i)).debug_selector(move || format!("kept-word-{i}")).absolute().left(word.at.x).top(word.at.y).occlude().on_any_mouse_down(cx.listener(|this, _, _, cx| { this.pressed.clear(); cx.notify(); cx.stop_propagation() }))
                .child(zoomed(word.zoom, div().relative().child(mark(true, live + i + 1)).child((word.draw)()).child(mark(false, live)).child(x))).child(measured(&word.size))
        });
        // Over the tooltip at the pointer: they may be opened from it.
        let top = div().absolute().top_0().left_0().size_full().children(words).children(front).children(over.map(|l| zoomed(zoom, div().absolute().size_0().child(l(true)))));
        div().absolute().top_0().left_0().size_full().children(behind).child(gpui::deferred(top).with_priority(gpui::OVER_ITEM_TOOLTIPS)).children(drag)
    }
}
