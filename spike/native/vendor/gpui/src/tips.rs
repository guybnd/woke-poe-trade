//! When a tooltip shows, when it doesn't, and where it stands: the rules of the web app's tooltips
//! (title-tip.ts, item-tip.ts, GameTooltip.vue and help-tip.ts there), for every window.
//!
//! Four kinds, told apart by what the tooltip's maker says with [`tooltip_is`] while it is built:
//! words (a button's hint), an item's own, the card of a help mark, and one that hangs under its thing.
use crate::{App, Bounds, Pixels, Point, Size, Window, point, px};
use gpui_scheduler::Instant;
use std::cell::Cell;
use std::time::Duration;

/// What a tooltip is; it decides its wait and its place.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum TipKind {
    /// A hint in words: after a moment, below the pointer where that was, and gone with a press.
    #[default]
    Words,
    /// Of a thing in the game: almost at once, beside the pointer and along with it. The room that
    /// its view has around itself is no part of it.
    Item {
        /// That room, on every side.
        around: Pixels,
    },
    /// A help mark's card: at once, on the mark's right.
    Help,
    /// A card of what it hangs under, as long as the pointer is on that: at once, from its left edge.
    Under,
}

/// What keeps an item's tooltip where it is.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum TipKeeps {
    /// Alt, held.
    #[default]
    Alt,
    /// Alt, held, once its thing was clicked with it.
    Click,
    /// Nothing: a press sends it away.
    Never,
}

/// Before an item's tooltip shows, and before anything is asked what it is.
pub const REST: Duration = Duration::from_millis(60);
/// Before words show.
pub const COLD: Duration = Duration::from_millis(450);
/// Words this soon after others show at once.
pub const WARM: Duration = Duration::from_millis(600);
/// After the last scroll, before an item's tooltip is back.
pub const SETTLE: Duration = Duration::from_millis(150);

/// Of an item's tooltip from the pointer.
const AWAY: Pixels = px(16.);
/// Of every tooltip from the window's edges, and of a card from its mark.
const EDGE: Pixels = px(8.);

/// What the maker of a tooltip said of it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Said {
    pub kind: TipKind,
    pub wait: Option<Duration>,
    pub while_quiet: bool,
    pub keeps: TipKeeps,
}
thread_local!(static SAID: Cell<Said> = const { Cell::new(Said { kind: TipKind::Words, wait: None, while_quiet: false, keeps: TipKeeps::Alt }) });

/// The tooltip being built is one of these.
pub fn tooltip_is(kind: TipKind) {
    SAID.set(Said { kind, ..SAID.get() });
}
/// The tooltip being built shows after this long, not after its kind's own wait.
pub fn tooltip_waits(wait: Duration) {
    SAID.set(Said { wait: Some(wait), ..SAID.get() });
}
/// The tooltip being built shows even while [`Window::quiet_tooltips`] holds the others back.
pub fn tooltip_while_quiet() {
    SAID.set(Said { while_quiet: true, ..SAID.get() });
}
/// The tooltip being built, an item's, is kept by this.
pub fn tooltip_keeps(keeps: TipKeeps) {
    SAID.set(Said { keeps, ..SAID.get() });
}
/// Builds one, and hears what was said meanwhile.
pub(crate) fn built<R>(build: impl FnOnce() -> R) -> (R, Said) {
    let before = SAID.take();
    let made = build();
    (made, SAID.replace(before))
}

/// What a window knows for its tooltips.
#[derive(Default)]
pub(crate) struct Tips {
    /// How often something was scrolled, and when last.
    scrolls: u32,
    scrolled: Option<Instant>,
    /// How often every tooltip was sent away.
    shut: u32,
    /// Words were last on screen.
    words: Option<Instant>,
    /// An item's tooltip is on screen.
    pub item_up: bool,
    /// Alt keeps that one, or would.
    pub stays: bool,
    /// The same of the one being laid out, and what it takes.
    pub placing: Option<(bool, TipKeeps)>,
    /// Where a button of the mouse went down that is down still.
    pub pressed: Option<Point<Pixels>>,
    /// Something is held on the mouse: only the items' that say so show.
    pub quiet: bool,
    /// Looks what is under the pointer once a scroll has settled.
    looks: Option<crate::Task<()>>,
}
/// How things stood when a tooltip was asked for: when they no longer do, it goes.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Then {
    pub scrolls: u32,
    pub shut: u32,
}

impl Tips {
    pub fn held(&self) -> bool {
        self.pressed.is_some()
    }
    /// More than a hand's shake during a click.
    pub fn dragged(&self, to: Point<Pixels>) -> bool {
        self.pressed.is_some_and(|from| (to - from).magnitude() > 4.)
    }
}

impl Window {
    /// Something was scrolled: what is under the pointer is another thing now.
    pub(crate) fn tips_scrolled(&mut self, cx: &App) {
        self.tips.scrolls = self.tips.scrolls.wrapping_add(1);
        self.tips.scrolled = Some(cx.background_executor().now());
        // No move of the mouse need follow, and none would say that another thing is under it.
        self.tips.looks = Some(self.spawn(cx, async move |cx| {
            cx.background_executor().timer(SETTLE).await;
            let _ = cx.update(|window, cx| {
                if window.pointer_away() || window.tips.held() || window.last_input_was_keyboard() { return }
                let (position, modifiers) = (window.mouse_position(), window.modifiers());
                window.dispatch_event(crate::PlatformInput::MouseMove(crate::MouseMoveEvent { position, pressed_button: None, modifiers }), cx);
            });
        }));
    }
    /// Every tooltip goes, also one on its way, and none is back until the pointer has left its thing.
    pub(crate) fn shut_tips(&mut self) {
        self.tips.shut = self.tips.shut.wrapping_add(1);
    }
    /// Something is held on the mouse: until the next frame, only the items' tooltips made with
    /// [`tooltip_while_quiet`] show. Whoever holds it says so in each frame.
    pub fn quiet_tooltips(&mut self) {
        self.tips.quiet = true;
    }
    /// Alt, held, keeps an item's tooltip that is on screen.
    pub fn tooltip_kept(&self) -> bool {
        self.modifiers().alt && self.tips.item_up && self.tips.stays
    }
    /// Whether Alt keeps the item's tooltip that is being drawn, and what it takes. One that is drawn without gpui's
    /// own, as a page's, is kept by Alt.
    pub fn tooltip_stays(&self) -> (bool, TipKeeps) {
        self.tips.placing.unwrap_or((true, TipKeeps::Alt))
    }
    pub(crate) fn tips_then(&self) -> Then {
        Then { scrolls: self.tips.scrolls, shut: self.tips.shut }
    }
    /// How long a scroll still has to settle.
    pub(crate) fn tips_settle(&self, cx: &App) -> Option<Duration> {
        let since = cx.background_executor().now().saturating_duration_since(self.tips.scrolled?);
        SETTLE.checked_sub(since).filter(|d| !d.is_zero())
    }
    pub(crate) fn words_seen(&mut self, cx: &App) {
        self.tips.words = Some(cx.background_executor().now());
    }
    /// How long words wait, from when the pointer came to rest.
    pub(crate) fn words_wait(&self, cx: &App) -> Duration {
        let now = cx.background_executor().now();
        if self.tips.words.is_some_and(|t| now.saturating_duration_since(t) < WARM) { Duration::ZERO } else { COLD }
    }
}

/// Right of `at` and below it by `gap`; on the other side only where that has the room and this
/// hasn't. One too big for both slides along the edge rather than jump over the pointer.
fn beside(at: Pixels, size: Pixels, all: Pixels) -> Pixels {
    let (after, before) = (at + AWAY, at - AWAY - size);
    let to = if after + size <= all - EDGE || before < EDGE { after } else { before };
    to.min(all - size - EDGE).max(EDGE)
}

/// Where a tooltip's top left goes. `at` is the pointer, `of` the thing it is of.
pub(crate) fn place(kind: TipKind, at: Point<Pixels>, of: Bounds<Pixels>, size: Size<Pixels>, all: Size<Pixels>) -> Point<Pixels> {
    let within = |x: Pixels, size: Pixels, all: Pixels| x.min(all - size - EDGE).max(EDGE);
    match kind {
        TipKind::Item { .. } => point(beside(at.x, size.width, all.width), beside(at.y, size.height, all.height)),
        TipKind::Words => {
            let below = at.y + px(20.);
            let y = if below + size.height <= all.height - EDGE { below } else { (at.y - EDGE - size.height).max(EDGE) };
            point(within(at.x - px(8.), size.width, all.width), y)
        }
        TipKind::Help => {
            let right = of.right() + EDGE;
            let x = if right + size.width <= all.width - EDGE { right } else { (of.left() - EDGE - size.width).max(EDGE) };
            point(x, within(of.top() - px(4.), size.height, all.height))
        }
        TipKind::Under => {
            let below = of.bottom() + px(6.);
            let y = if below + size.height <= all.height - EDGE { below } else { (of.top() - px(6.) - size.height).max(EDGE) };
            point(within(of.left(), size.width, all.width), y)
        }
    }
}

/// One that stood at `at` and may have grown: there still, moved only as far as all of it needs to show.
pub(crate) fn hold(at: Point<Pixels>, size: Size<Pixels>, all: Size<Pixels>) -> Point<Pixels> {
    point(at.x.min(all.width - size.width - EDGE).max(EDGE), at.y.min(all.height - size.height - EDGE).max(EDGE))
}

/// How much smaller one is drawn so that all of it shows, never under its size at 100 %.
/// `size` as it is at `zoom`.
pub(crate) fn fit(size: Size<Pixels>, zoom: f32, all: Size<Pixels>) -> f32 {
    let room = ((all.height - EDGE * 2.) / size.height.max(px(1.))).min((all.width - EDGE * 2.) / size.width.max(px(1.)));
    room.min(1.).max((1. / zoom).min(1.))
}
