//! The filter's tutorial (filter-tour.ts, FilterHelp.vue, TourCard.vue): six
//! cards the first time the window opens, and the page behind "?".
use crate::look::*;
use crate::nav::{Loot, Tab};
use crate::pages::PageCx;
use crate::parts::bits::{control, ghost, icon_button};
use crate::parts::label::label;
use gpui::{AnyElement, App, Bounds, Context, Global, Pixels, Size, Window, canvas, div, point, prelude::*, px, size};
use std::collections::HashMap;
use std::rc::Rc;
use std::time::{Duration, Instant};
use woke_loot::cats::{Cat, Kind};
use woke_loot::currency::STEP_NAMES;
use woke_loot::look;
use woke_ui::widgets::{button, tip};

// ---- where things are ----

/// Where marked parts of the window were last drawn, and in which frame.
#[derive(Default)]
struct Marks { frame: usize, at: HashMap<&'static str, (Bounds<Pixels>, usize)> }
impl Global for Marks {}
/// Put in an element, so a card or a flash can point at it. The first of a
/// name in the window counts.
pub fn mark(name: &'static str) -> impl IntoElement {
    canvas(move |b, _, cx: &mut App| {
        let m = cx.default_global::<Marks>();
        let now = m.frame;
        if m.at.get(name).is_none_or(|x| x.1 != now) { m.at.insert(name, (b, now)); }
    }, |_, _, _, _| ()).absolute().top_0().left_0().size_full()
}
/// The window starts to draw.
pub fn frame(cx: &mut App) { cx.default_global::<Marks>().frame += 1 }
/// Where it is, when the window's last frame had it.
fn spot(name: &str, cx: &App) -> Option<Bounds<Pixels>> {
    let m = cx.try_global::<Marks>()?;
    m.at.get(name).filter(|x| x.1 + 1 >= m.frame && x.0.size.width > px(0.) && x.0.size.height > px(0.)).map(|x| x.0)
}

// ---- the cards ----

struct Step { title: &'static str, at: &'static [&'static str], text: &'static str }
static STEPS: [Step; 6] = [
    Step { title: "All loot", at: &["all"], text: "One set of step prices for everything. Open it and drag a handle to see more or less. Click a step's dot to turn it off." },
    Step { title: "Custom steps", at: &["page-steps"], text: "Pages and sections (Customize) can have custom steps. Move one and it wins over All loot. Its undo arrow follows All loot again." },
    Step { title: "Steps", at: &["all-steps", "all-open"], text: "Small, Normal, Decent, Big, Tink. Each is bigger and louder. Decent and up get a beam." },
    Step { title: "Section choice", at: &["mode"], text: "By price estimate follows the step prices. Always show or Always hide sets the whole section, whatever the price." },
    Step { title: "Gear", at: &["tab-gear"], text: "Base ranks put the best bases first, in groups. Weights say which mods make a rare worth a look." },
    Step { title: "Preview", at: &["tab-preview"], text: "Sample drops with your filter. They change as you do." },
];
/// The first step from `from` whose target is on screen.
fn next_step(from: usize, seen: impl Fn(usize) -> bool) -> Option<usize> { (from..STEPS.len()).find(|i| seen(*i)) }
/// "2 of 5": of the cards shown and those still to come.
fn place(at: usize, passed: &[usize], seen: impl Fn(usize) -> bool) -> (usize, usize) {
    let before = passed.iter().filter(|i| **i < at).count();
    (before + 1, before + 1 + (at + 1..STEPS.len()).filter(|i| seen(*i)).count())
}
/// Where the card goes: under its target, or over it when it doesn't fit.
/// All in the window's own pixels. Its corner, the arrow, and whether it's over.
fn put(at: Bounds<f32>, card: Size<f32>, win: Size<f32>) -> (f32, f32, f32, bool) {
    const GAP: f32 = 8.;
    let aim = at.origin.x + at.size.width.min(120.) / 2.;
    let x = (aim - 24.).min(win.width - card.width - GAP).max(GAP);
    let (below, over) = (at.origin.y + at.size.height + GAP, at.origin.y - GAP - card.height);
    let above = over >= GAP && below + card.height > win.height - GAP;
    (x, if above { over } else { below.min(win.height - card.height - GAP) }, (aim - x).min(card.width - 20.).max(12.), above)
}

// ---- how the filter works ----

#[derive(Clone, Copy, PartialEq)]
enum Picture { Steps, Mode, Keys, None }
#[derive(Clone, Copy, PartialEq)]
enum Show { At(Tab, &'static str), Sample }
struct Tile { name: &'static str, text: &'static str, picture: Picture, show: Show, open: bool }
const fn t(name: &'static str, text: &'static str, picture: Picture, show: Show) -> Tile { Tile { name, text, picture, show, open: false } }
static TILES: [Tile; 7] = [
    t("All loot", "One set of step prices for everything. Drag a handle; click a step's dot to turn it off.", Picture::Steps, Show::At(Tab::Loot, "all")),
    t("Custom steps", "Each page, and each section, can have custom steps. It wins over All loot; undo follows it again.", Picture::Steps, Show::At(Tab::Loot, "page-steps")),
    Tile { open: true, ..t("Steps", "Small to Tink: bigger, louder, a beam from Decent up.", Picture::Steps, Show::At(Tab::Loot, "all-steps")) },
    t("Section choice", "By price estimate, Always show or Always hide, for a whole section.", Picture::Mode, Show::At(Tab::Loot, "mode")),
    t("Alt+F", "On an item in game: why it shows, and its step on keys 0 to 5. Ctrl+Z undoes.", Picture::Keys, Show::Sample),
    t("Gear", "Base ranks in groups, and the mod weights that make a rare worth a look.", Picture::None, Show::At(Tab::Gear, "page")),
    t("Preview", "Sample drops with your filter, live.", Picture::None, Show::At(Tab::Preview, "page")),
];
/// Alt+F's Show me: a Chaos Orb, as the game copies it.
pub const SAMPLE: &str = "Item Class: Stackable Currency\nRarity: Currency\nChaos Orb\n--------\nStack Size: 12/20\n--------\nReforges a rare item with new random modifiers\n--------\nRight click this item then left click a rare item to apply it.\nShift click to unstack.";
/// Opens the Alt+F card on an item's text.
pub type Sample = Rc<dyn Fn(&str, &mut Window, &mut App)>;

/// What was seen, kept with the folds: a hint seen once is "folded".
const TOUR: &str = "hint-loot-filter-tour";
const HELP: &str = "hint-loot-filter-help";
const FLASH: Duration = Duration::from_millis(2100);
/// The first opening reads the whole filter.
const WAIT: Duration = Duration::from_secs(15);

struct Run { at: Option<usize>, passed: Vec<usize>, replay: bool, more: bool }
pub struct Tour { p: PageCx, run: Option<Run>, help: bool, /** What to flash, asked for when, and since when it's seen. */ flash: Option<(&'static str, Instant, Option<Instant>)>, pub sample: Option<Sample>, looking: bool }
impl Tour {
    pub fn new(p: PageCx) -> Tour { Tour { p, run: Some(Run { at: None, passed: vec![], replay: false, more: true }), help: false, flash: None, sample: None, looking: false } }
    fn new_to(&self, hint: &str, cx: &App) -> bool { let f = self.p.filter.read(cx); f.ready() && f.is_open(hint) }
    fn retire(&self, hint: &str, cx: &mut App) { if self.new_to(hint, cx) { self.p.filter.update(cx, |f, cx| f.fold(hint, cx)) } }
    /// The "?" is lit until it was opened once.
    pub fn lit(&self, cx: &App) -> bool { !self.help && self.new_to(HELP, cx) }
    pub fn help_open(&self) -> bool { self.help }
    pub fn toggle_help(&mut self, cx: &mut Context<Self>) {
        self.help = !self.help;
        if self.help { self.retire(HELP, cx) }
        cx.notify();
    }
    pub fn replay(&mut self, cx: &mut Context<Self>) {
        self.help = false;
        self.run = Some(Run { at: None, passed: vec![], replay: true, more: true });
        self.p.nav.update(cx, |n, cx| n.pick(Loot::Priced(Kind::Currency), cx));
        cx.notify();
    }
    /// Ends the cards for good, or until Replay tour.
    pub fn end(&mut self, cx: &mut Context<Self>) {
        self.run = None;
        self.retire(TOUR, cx);
        cx.notify();
    }
    /// The window closed: a run that reached its last card is over.
    pub fn closed(&mut self, cx: &mut Context<Self>) { if self.run.as_ref().is_some_and(|r| !r.more && r.at.is_some()) { self.end(cx) } }
    fn show(&mut self, tile: &'static Tile, window: &mut Window, cx: &mut Context<Self>) {
        self.help = false;
        match tile.show {
            Show::Sample => if let Some(s) = self.sample.clone() { window.defer(cx, move |w, cx| s(SAMPLE, w, cx)) },
            Show::At(tab, at) => {
                self.p.nav.update(cx, |n, cx| if tab == Tab::Loot && !matches!(n.loot, Loot::Priced(_)) { n.pick(Loot::Priced(Kind::Currency), cx) } else { n.pick_tab(tab, cx) });
                if tile.open { self.p.filter.update(cx, |f, cx| if !f.is_open("all-loot") { f.fold("all-loot", cx) }) }
                self.flash = Some((at, Instant::now(), None));
            }
        }
        cx.notify();
    }
    /// What's new brought you here: its spot, with no card of ours over it.
    pub fn point_at(&mut self, mark: &'static str, cx: &mut Context<Self>) {
        (self.help, self.run, self.flash) = (false, None, Some((mark, Instant::now(), None)));
        cx.notify();
    }
    /// Draws again while something here follows the window.
    fn look(&mut self, after: u64, cx: &mut Context<Self>) {
        if std::mem::replace(&mut self.looking, true) { return }
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(Duration::from_millis(after)).await;
            let _ = this.update(cx, |this, cx| { this.looking = false; cx.notify() });
        }).detach();
    }
    fn card(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let wanted = self.run.as_ref()?.replay || self.new_to(TOUR, cx);
        if !wanted || self.help || !self.p.filter.read(cx).ready() { return None }
        self.look(300, cx);
        let win = spot("window", cx)?;
        let found: Vec<Option<Bounds<Pixels>>> = STEPS.iter().map(|s| s.at.iter().find_map(|n| spot(n, cx))).collect();
        let seen = |i: usize| found[i].is_some();
        let run = self.run.as_mut()?;
        // It starts where the first card has something to point at.
        if run.at.is_none() && seen(0) { run.at = Some(0) }
        let at = run.at?;
        if !run.passed.contains(&at) { run.passed.push(at) }
        let later = next_step(at + 1, seen);
        run.more = later.is_some();
        let target = found[at]?;
        let own = |b: Bounds<Pixels>| Bounds { origin: point(f32::from(b.origin.x - win.origin.x), f32::from(b.origin.y - win.origin.y)), size: size(f32::from(b.size.width), f32::from(b.size.height)) };
        let (t, w) = (own(target), size(f32::from(win.size.width), f32::from(win.size.height)));
        // Not measured yet: laid out unseen, placed on the next look.
        let known = spot("tour-card", cx).map(|b| f32::from(b.size.height));
        let (x, y, arrow, above) = put(t, size(260., known.unwrap_or(120.)), w);
        let (n, of) = place(at, &run.passed, seen);
        let (l, top, r, b) = (t.origin.x - 3., t.origin.y - 3., t.origin.x + t.size.width + 3., t.origin.y + t.size.height + 3.);
        let shade = |l: f32, t: f32, w: f32, h: f32| div().absolute().left(px(l)).top(px(t)).w(px(w.max(0.))).h(px(h.max(0.))).bg(ca(0, 0.45));
        let ring = div().absolute().left(px(l)).top(px(top)).w(px(r - l)).h(px(b - top)).border_2().border_color(ACCENT);
        let step = &STEPS[at];
        let card = div().id("tour").absolute().left(px(x)).top(px(y)).w(px(260.)).occlude().px(px(8.)).py(px(6.)).bg(PANEL_SOLID).border_1().border_color(ACCENT).num(XS).text_color(FG)
            .shadow(vec![shadow(0., 4., 14., 0., ca(0, 0.55), false)]).when(known.is_none(), |d| d.opacity(0.))
            .child(mark("tour-card"))
            // The arrow: a sliver of the frame's colour towards the target.
            .child(div().absolute().left(px(arrow - 4.)).w(px(8.)).h(px(4.)).bg(ACCENT).map(|d| if above { d.bottom(px(-5.)) } else { d.top(px(-5.)) }))
            .child(div().flex().items_center().justify_between().gap(px(6.)).label(XS).text_color(ACCENT).child(format!("{n} of {of} · {}", step.title)).child(icon_button("tour-end", '\u{f00d}', "End the tour").on_click(cx.listener(|this, _, _, cx| this.end(cx)))))
            .child(div().mt(px(3.)).mb(px(4.)).body(XS).child(step.text))
            .child(div().flex().justify_end().gap(px(4.)).child(ghost("tour-done").child("Got it").on_click(cx.listener(|this, _, _, cx| this.end(cx))))
                .children(later.map(|i| button("tour-next").child("Next").on_click(cx.listener(move |this, _, _, cx| { if let Some(r) = &mut this.run { r.at = Some(i) } cx.notify() })))));
        Some(div().absolute().top_0().left_0().size_full()
            .child(shade(0., 0., w.width, top)).child(shade(0., b, w.width, w.height - b)).child(shade(0., top, l, b - top)).child(shade(r, top, w.width - r, b - top)).child(ring).child(card).into_any_element())
    }
    /// Show me's gold frame, three slow blinks.
    fn flashing(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (name, asked, seen) = self.flash?;
        self.look(40, cx);
        let (win, b) = (spot("window", cx), spot(name, cx));
        // Its page may still load; given up when it never comes.
        let (Some(win), Some(b)) = (win, b) else {
            if asked.elapsed() > WAIT || seen.is_some_and(|t| t.elapsed() > FLASH) { self.flash = None }
            return None;
        };
        let since = seen.unwrap_or_else(Instant::now);
        self.flash = Some((name, asked, Some(since)));
        let gone = since.elapsed();
        if gone > FLASH { self.flash = None; return None }
        let fade = 1. - (gone.as_secs_f32() / 0.7).fract();
        Some(div().absolute().left(b.origin.x - win.origin.x - px(4.)).top(b.origin.y - win.origin.y - px(4.)).w(b.size.width + px(8.)).h(b.size.height + px(8.)).border_2().border_color(ca(0xc8a565, fade)).into_any_element())
    }
    fn page(&self, cx: &mut Context<Self>) -> AnyElement {
        let f = self.p.filter.read(cx);
        let (c, cat) = (f.currency(), if f.poe2() { Cat::Orbs2 } else { Cat::Orbs });
        let tiles = TILES.iter().enumerate().map(|(i, t)| {
            let picture = match t.picture {
                Picture::Steps => Some(div().children((1..=5u8).map(|s| label(STEP_NAMES[s as usize], &look::full(s, cat, c, None, None, false), 0.5, false).flex_none()))),
                Picture::Mode => Some(div().child(control(("mode", i)).child(div().size(px(7.)).rounded_full().bg(GOLD)).child("By price estimate").child(icon('\u{f0d7}', XS)))),
                Picture::Keys => Some(div().child(keys("Alt + F")).child(div().text_color(FAINT).child("then")).child(keys("Ctrl + Z"))),
                Picture::None => None,
            };
            // The Alt+F card isn't always there to open.
            let can = t.show != Show::Sample || self.sample.is_some();
            div().flex().flex_col().w(px(250.)).gap(px(6.)).px(px(10.)).py(px(8.)).border_1().border_color(LINE).rounded(px(2.)).bg(PANEL_2)
                .child(div().num(SM).bold().text_color(ACCENT).child(t.name)).children(picture.map(|d| d.flex().flex_wrap().items_center().gap(px(3.)).min_h(px(22.)).num(XS)))
                .child(div().flex_1().body(XS).child(t.text))
                .when(can, |d| d.child(div().flex().child(button(("show", i)).border_color(ACCENT).text_color(GOLD_HI).child("Show me").on_click(cx.listener(move |this, _, w, cx| this.show(&TILES[i], w, cx))))))
        }).collect::<Vec<_>>();
        div().id("filter-help").absolute().top(px(40.)).left(px(11.)).right(px(11.)).bottom(px(11.)).occlude().overflow_y_scroll().px(px(12.)).pt(px(10.)).pb(px(12.)).bg(PANEL_SOLID).border_t_1().border_color(ACCENT).text_color(FG)
            .child(div().flex().items_center().gap(px(6.)).mb(px(10.)).child(div().label(LG).text_color(ACCENT).child("How the filter works")).child(div().flex_1())
                .child(button("replay").child(icon('\u{f01e}', XS)).child(div().pl(px(5.)).child("Replay tour")).on_click(cx.listener(|this, _, _, cx| this.replay(cx))))
                .child(ghost("help-close").child("Close").on_click(cx.listener(|this, _, _, cx| this.toggle_help(cx))))
                .child(icon_button("help-x", '\u{f00d}', "Close").on_click(cx.listener(|this, _, _, cx| this.toggle_help(cx)))))
            .child(div().flex().flex_wrap().gap(px(8.)).children(tiles)).into_any_element()
    }
    /// The "?" of the title bar.
    pub fn button(&self, cx: &mut Context<Self>) -> AnyElement {
        let lit = self.lit(cx);
        div().id("how").relative().child(mark("help")).flex_none().size(px(20.)).flex().items_center().justify_center().rounded(px(2.)).border_1().num(SM).cursor_pointer().child("?").tooltip(tip("How the filter works"))
            .border_color(if lit || self.help { ACCENT } else { LINE_STRONG }).text_color(if lit || self.help { ACCENT } else { DIM }).hover(|s| s.text_color(FG))
            .when(lit, |d| d.shadow(vec![shadow(0., 0., 0., 2., ACCENT_SOFT, false)])).on_click(cx.listener(|this, _, _, cx| this.toggle_help(cx))).into_any_element()
    }
}
/// Key caps: "Alt + F".
fn keys(all: &'static str) -> impl IntoElement {
    div().flex().items_center().gap(px(2.)).children(all.split(" + ").map(|k| div().px(px(4.)).border_1().border_b_2().border_color(LINE_STRONG).rounded(px(2.)).bg(WELL).num(XS).child(k)))
}
impl Render for Tour {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let help = self.help.then(|| self.page(cx));
        let card = self.card(cx);
        let flash = self.flashing(cx);
        div().absolute().top_0().left_0().size_full().children(help).children(card).children(flash)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cards_skip_what_is_not_there() {
        let seen = |i: usize| i != 2 && i != 3;
        assert_eq!((next_step(0, seen), next_step(2, seen), next_step(6, seen)), (Some(0), Some(4), None));
        assert_eq!(place(0, &[0], seen), (1, 4));
        assert_eq!(place(4, &[0, 1, 4], seen), (3, 4));
    }
    #[test]
    fn a_card_stays_in_the_window() {
        let at = |x, y, w, h| Bounds { origin: point(x, y), size: size(w, h) };
        let (card, win) = (size(260., 100.), size(1000., 800.));
        assert_eq!(put(at(100., 50., 400., 30.), card, win), (136., 88., 24., false));
        // Low down it goes over its target, and never past the right edge.
        assert_eq!(put(at(950., 750., 40., 30.), card, win), (732., 642., 238., true));
    }
}
