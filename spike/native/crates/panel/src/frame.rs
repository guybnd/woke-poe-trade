//! The window's own parts, whatever it shows: stone, frame and title bar, its
//! drag and resize edges, the look and league menus, the league list's notes,
//! and the trade allowance bar's place.
use woke_ui::parts::moves;
use woke_ui::beside::Beside as _;
use woke_ui::places::Placed as _;
use super::PanelEvent;
use super::allowance::{Meter, Metered, bar as allowance_bar};
use gpui::{
    AnyElement, Bounds, Context, CursorStyle, Div, EventEmitter, MouseButton, MouseDownEvent, PathBuilder, Pixels, Point, Rgba, ScrollHandle, SharedString, TextRun, Window,
    anchored, bounds, canvas, deferred, div, point, prelude::*, px, relative, size,
};
use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;
use woke_net::Client;
use woke_net::trade::leagues::short_name;
use woke_ui::art::{self, Set};
use woke_ui::look;
use woke_ui::theme::*;
use woke_ui::widgets::{button, shaded, tip};

/// 28.75rem, and the 11 the art's frame keeps clear inside each side.
pub const WIDTH: f32 = 482.;
pub(crate) const TITLE: f32 = 40.;
/// Between the window's edge and what's in it: the border, the frame, then the padding.
pub(crate) const SIDES: f32 = 2. * (1. + 11. + 16.);
/// Around an item's tooltip there is no stone: one plain strip on top, and no frame down the sides.
const STRIP: f32 = 28.;
const STRIP_SIDES: f32 = 2. * (1. + 16.);

/// The smallest and biggest text size of "Price check window size".
const FONT: (f64, f64) = (10., 32.);
pub(crate) fn sized(font: f64, by: f64) -> f64 { (font + by).clamp(FONT.0, FONT.1) }

/// What a mouse button went down on, to drag.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Edge { Bar, Right, Bottom, Corner }

/// What the league list has to say over a check.
#[derive(Clone, PartialEq, Debug)]
pub enum Banner {
    Loading,
    /// No league to price in.
    Failed,
    /// Last launch's list is used.
    Stale,
    /// A league opened since the last launch.
    Offer { offer: String, selected: String },
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LeagueAct { Retry, Browser, Take, Stay }

#[derive(Clone, Copy, PartialEq, Eq)]
enum Open { Look, League }
/// The parts of the gear's menu.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Tab { Settings, Tips, Look }

pub struct Frame {
    pub width: f32,
    /// How high it may be; without one, as high as the room it is in. It is as high as its content.
    pub tall: Option<f32>,
    /// The player dragged it off its side of the screen.
    pub moved: bool,
    /// A drag began here, so the button coming up isn't a click.
    pub dragged: bool,
    pub banner: Option<Banner>,
    /// An update there is, and what becomes of it.
    pub update: Option<(SharedString, SharedString)>,
    /// The key that pins, when one is set.
    pub pin_key: Option<String>,
    /// What the hammer says; none without the Craft tool.
    pub craft: Option<SharedString>,
    pub(crate) leagues: Arc<[String]>,
    pub(crate) client: Option<Client>,
    poe2: bool,
    /// The item's tooltip has its own header, so the window's is only a strip.
    pub(crate) quiet: bool,
    open: Option<Open>,
    /// Of a window with settings of its own, the one last open.
    pub(crate) tab: Tab,
    /// The room the scroll bar takes at the right while there is more than fits, where it can't hang outside.
    pub(crate) bar: f32,
    /// There is room beside the window for its scroll bar ([`HANGS`]): nothing in it moves then when the bar comes.
    pub outside: bool,
    /// What hangs there now.
    pub(crate) hung: f32,
    /// Where the window was last drawn.
    pub at: Rc<Cell<Bounds<Pixels>>>,
    /// The open menu that may reach past the window, where it was last drawn.
    pub menu: Rc<Cell<Option<Bounds<Pixels>>>>,
    /// The menus of the drawing that is under way, all in one.
    menus: Rc<Cell<Option<Bounds<Pixels>>>>,
    pub(crate) meter: Meter,
    /// Settings' "Price check window size": the text size, 16 for 100%.
    pub font: f64,
}

impl Frame {
    pub fn new(poe2: bool) -> Frame {
        Frame {
            width: WIDTH, tall: None, moved: false, dragged: false, banner: None, update: None, pin_key: None, craft: None, leagues: Arc::new([]), client: None, poe2, quiet: false, open: None, tab: Tab::Settings, bar: 0., outside: false, hung: 0.,
            at: Rc::default(), menu: Rc::default(), menus: Rc::default(), meter: Meter::default(), font: 16.,
        }
    }
    /// Before its first drawing: where it will stand, its border included. That drawing is right then, and needs no second one.
    pub fn will_stand(&self, left: f32, top: f32, width: f32) {
        if self.at.get().size.width == px(0.) { self.at.set(bounds(point(px(left + BORDER), px(top + BORDER)), size(px(width - 2. * BORDER), px(0.)))) }
    }
    #[cfg(test)]
    pub(crate) fn stands_as_told(&self, told: Bounds<Pixels>) -> bool { !elsewhere(told, self.at.get()) }
    /// Round a menu that may reach past the window: the app feels the mouse on that part too.
    pub(crate) fn reaches(&self, menu: impl IntoElement) -> Div { reaches(&self.menus, menu) }
    /// For a part of the window that draws a menu of its own (`reaches`).
    pub(crate) fn reach(&self) -> Reach { self.menus.clone() }
    /// The window art picked for this game.
    pub fn look(&self) -> Set { look::art(self.poe2) }
    pub(crate) fn is_poe2(&self) -> bool { self.poe2 }
    /// The app's own calls, for the trade allowance.
    pub(crate) fn asks(&self) -> Option<super::allowance::Ask> { self.meter.asks() }
    pub fn ask_with(&mut self, ask: super::allowance::Ask) { self.meter.ask_with(ask) }
    /// The width left for what's in the window.
    pub fn inner(&self) -> f32 { self.width - self.bar - if self.quiet { STRIP_SIDES } else { SIDES } }
    /// What the title takes at the top.
    pub(crate) fn title(&self) -> f32 { if self.quiet { STRIP } else { TITLE } }
    #[cfg(test)]
    pub(crate) fn is_shut(&self) -> bool { self.open.is_none() }
    /// Esc closes what's open here first.
    pub fn shut(&mut self) -> bool { self.open.take().is_some() }
    /// For drawing off screen.
    pub(crate) fn step(&mut self, step: &str) {
        match step {
            "outside" => self.outside = true,
            "look" => (self.open, self.tab) = (Some(Open::Look), Tab::Look),
            "gear" => (self.open, self.tab) = (Some(Open::Look), Tab::Settings),
            "tips" => (self.open, self.tab) = (Some(Open::Look), Tab::Tips),
            "league" => self.open = Some(Open::League),
            "allowance" => self.meter.show(),
            "wide" => (self.width, self.tall, self.moved) = (640., Some(700.), true),
            "low" => (self.tall, self.moved) = (Some(560.), true),
            "moved" => (self.tall, self.moved) = (Some(700.), true),
            "craft" => self.craft = Some("Craft this item: try currency on it (Alt + C on an item in game)".into()),
            "update" => self.update = Some(("Update available: 1.330.48".into(), "Installs when you quit".into())),
            "loading" => self.banner = Some(Banner::Loading),
            "failed" => self.banner = Some(Banner::Failed),
            "stale" => self.banner = Some(Banner::Stale),
            "offer" => self.banner = Some(Banner::Offer { offer: "Mirage".into(), selected: "Standard".into() }),
            _ => {}
        }
    }
}

/// What the scroll bar takes beside the window, with the line round it.
pub const HANGS: f32 = 15.;
/// The window's own line round it. What is measured of it (`Frame::at`) is inside that.
const BORDER: f32 = 1.;
/// Not where it was thought to be, so what is placed by it is drawn again. Less than a pixel is only rounding.
fn elsewhere(was: Bounds<Pixels>, now: Bounds<Pixels>) -> bool {
    let off = |a: Pixels, b: Pixels| (a - b).abs() >= px(1.);
    off(was.left(), now.left()) || off(was.top(), now.top()) || off(was.size.width, now.size.width)
}

/// What both kinds of window have: a price check, and a check that isn't one.
pub(crate) trait Framed: Metered + EventEmitter<PanelEvent> {
    fn frame(&mut self) -> &mut Frame;
    fn pinned(&self) -> bool;
    /// The league's full name; empty without one.
    fn league(&self) -> String;
    /// Whether it looks like the item's tooltip; none for a window without that choice.
    fn tooltip_look(&self) -> Option<bool> { None }
    fn wear(&mut self, _tooltip: bool, _cx: &mut Context<Self>) where Self: Sized {}
    /// Whether that look moves.
    fn moves(&self) -> bool { true }
    fn set_moves(&mut self, _on: bool, _cx: &mut Context<Self>) where Self: Sized {}
    /// What else its look has.
    fn look_rows(&mut self, _cx: &mut Context<Self>) -> Vec<AnyElement> where Self: Sized { vec![] }
    /// Its own settings and tips; false for a window with the look menu alone.
    fn has_gear(&self) -> bool { false }
    fn gear(&mut self, _tab: Tab, _cx: &mut Context<Self>) -> Option<Div> where Self: Sized { None }
}

pub(crate) fn text_width(text: &str, size: Pixels, window: &Window) -> f32 {
    let run = TextRun { len: text.len(), font: gpui::font(LABEL), color: FG.into(), background_color: None, underline: None, strikethrough: None };
    f32::from(window.text_system().shape_line(SharedString::from(text.to_string()), size, &[run], None).width)
}
/// The title: the league's short name, and its full one if that says more.
fn title(league: &str) -> (String, Option<String>) {
    if league.is_empty() { return ("Awakened PoE Trade".into(), None) }
    let short = short_name(league);
    let hint = (short != league).then(|| league.to_string());
    (short, hint)
}
/// Where the rate has to end, from the window's left edge: at the title's plaque, or in the strip at the first of
/// the `right` buttons.
pub(crate) fn rate_end(f: &Frame, league: &str, right: usize, window: &Window) -> f32 {
    // The look menu and the cross come after them.
    if f.quiet { return f.width - 6. - (right as f32 + 2.) * 26. }
    let least = if f.look() == Set::Poe2 { 73. } else { 52. };
    f.width / 2. - (text_width(&title(league).0, LG, window) + 12.).max(least) / 2. - 30.
}

pub(crate) fn bar_button(id: &'static str, sign: char, on: bool) -> gpui::Stateful<Div> { bar_sign(id, sign, on, 1.) }
/// The same, `strong` while the mouse isn't on it.
fn bar_sign(id: &'static str, sign: char, on: bool, strong: f32) -> gpui::Stateful<Div> {
    div().placed(id).debug_selector(move || id.into()).size(px(24.)).flex().flex_none().items_center().justify_center().cursor_pointer().text_color(if on { c(0xf0dcb2) } else { c(0xb39a73) })
        .opacity(strong).hover(|s| s.opacity(1.).text_color(c(0xf0dcb2))).child(icon(sign, px(12.)))
}

/// The window round `content`. `left` follows the pin in the title bar, `right` stands before the look menu,
/// `foot` stays under what scrolls.
#[allow(clippy::too_many_arguments)]
pub(crate) fn shell<T: Framed>(this: &mut T, scroll: &ScrollHandle, left: Option<AnyElement>, right: Vec<AnyElement>, content: Div, foot: Option<AnyElement>, note: Option<(u64, AnyElement)>, window: &mut Window, cx: &mut Context<T>) -> Div {
    let note = note.map(|(n, line)| moves::note(n, div().absolute().bottom(px(16.)).left_0().right_0().flex().justify_center().child(line)));
    let note = moves::come_and_go("note", note.into_iter().collect(), window, cx);
    let (pinned, league) = (this.pinned(), this.league());
    let banners = banner(this.frame(), cx);
    let update = this.frame().update.as_ref().map(|(there, then)| note_box(WARN, '\u{f06a}', div().flex().flex_wrap().gap_x(px(4.)).child(there.clone()).child(div().text_color(DIM).child(then.clone())), vec![]).mx(px(16.)).mt(px(8.)));
    let allowance = allowance_bar(this, cx);
    let (tooltip, moves) = (this.tooltip_look(), this.moves());
    let gear = this.has_gear();
    let own = (this.frame().open == Some(Open::Look) && gear).then(|| { let tab = this.frame().tab; this.gear(tab, cx) }).flatten();
    let more = if this.frame().open == Some(Open::Look) { this.look_rows(cx) } else { vec![] };
    let menus = [look_menu(this.frame(), tooltip, moves, gear, own, more, cx), league_menu(this.frame(), &league, cx)];
    let tells = tells_menus(this.frame(), cx);
    let f = this.frame();
    f.hung = if f.outside && scroll.bar_room() > px(0.) { HANGS } else { 0. };
    let hung = f.hung > 0.;
    // From what scrolls to the window's outer edge.
    let side = BORDER + if f.quiet { 0. } else { 11. };
    let line = c(if f.quiet { 0x6b5129 } else { 0 });
    let strip = hung.then(|| div().placed("bar-outside").absolute().top(px(-1.)).bottom(px(-1.)).right(px(-side - HANGS)).w(px(HANGS)).occlude().bg(c(0x0f0c09)).border_1().border_l_0().border_color(line).child(felt(&f.reach())));
    let (set, moved, open, has_leagues, quiet) = (f.look(), f.moved, f.open, !f.leagues.is_empty(), f.quiet);
    let pin_help = if pinned { "Pinned: stays open while you play\n[[Click]] to unpin" } else { "Pin: keep this check open while you go and buy" };
    let pin_help = f.pin_key.as_ref().map_or(pin_help.to_string(), |k| format!("{pin_help} ({k})"));
    let (name, hint) = title(&league);
    let title_width = text_width(&name, LG, window);
    let at = f.at.clone();
    let close = if set == Set::Poe2 { 14. } else { 10. };
    let pin = bar_sign("pin", '\u{f08d}', false, if pinned { 1. } else { 0.6 }).tooltip(tip(pin_help)).on_click(cx.listener(|_, _, _, cx| cx.emit(PanelEvent::Pin)));
    let dock = moved.then(|| bar_button("dock", '\u{f0db}', false).tooltip(tip("Back to the side of the screen")).on_click(cx.listener(|_, _, _, cx| cx.emit(PanelEvent::Dock))));
    let look = bar_button("look", if gear { '\u{f013}' } else { '\u{f53f}' }, open == Some(Open::Look)).tooltip(tip(if gear { "Settings, tips and look" } else { "Look and size" })).on_click(cx.listener(|this, _, _, cx| {
        let f = this.frame();
        f.open = if f.open == Some(Open::Look) { None } else { Some(Open::Look) };
        cx.notify();
    }));
    let league = div().placed("league").debug_selector(|| "league".into()).px(px(6.)).h_full().flex().items_center().map(|d| if quiet { d.label(MD).text_color(c(0xd8c49a)).hover(|s| s.text_color(c(0xf3e2bd))) } else { d.label(LG).text_color(c(0xf3e2bd)) })
        .map(|d| if has_leagues { d.cursor_pointer() } else { d.cursor(woke_ui::cursors::MOVE) }).relative().children(woke_ui::places::word(|| format!("league {name}"))).child(shaded(name.into()))
        .when_some(hint, |d, h| d.tooltip(tip(h)))
        .on_click(cx.listener(|this, _, _, cx| {
            let f = this.frame();
            if std::mem::take(&mut f.dragged) || f.leagues.is_empty() { return }
            f.open = if f.open == Some(Open::League) { None } else { Some(Open::League) };
            cx.notify();
        }));
    let bar = div().placed("bar").absolute().top_0().left_0().right_0().h(px(if quiet { STRIP } else { TITLE })).flex().items_center().on_mouse_down(MouseButton::Left, grab(Edge::Bar, cx));
    div().relative().w_full().map(|d| match f.tall { Some(h) => d.max_h(px(h)), None => d.max_h_full() }).flex().flex_col()
        .map(|d| if quiet { d.pt(px(STRIP)).border_color(c(0x6b5129)) } else { d.pt(px(TITLE)).pb(px(11.)).px(px(11.)).border_color(c(0)) }).border_1().text_color(FG).occlude()
        .shadow(vec![shadow(0., 0., 0., 1., c(0), false), shadow(0., 10., 30., 0., ca(0, 0.6), false)])
        .child(canvas(move |b, w, cx| if elsewhere(at.replace(b), b) { w.defer(cx, |w, _| w.refresh()) }, |_, _, _, _| ()).absolute().top_0().left_0().size_full())
        .child(art::floor(set)).child(tells)
        .children(update).children(banners)
        .child(div().relative().min_h_0().flex_initial().flex().flex_col().children(strip)
            .child(div().placed("scroll").relative().min_h_0().flex_initial().overflow_y_scroll().track_scroll(scroll).on_scroll(|_, _, _| woke_ui::text_input::wheel::elsewhere())
                .when(hung, |d| d.mr(px(1. - side - HANGS))).child(gpui::selectable("words", content.when(hung, |d| d.pr(px(side)))))))
        .children(foot.map(|f| div().relative().flex_none().child(f)))
        .children(allowance)
        .when(!quiet, |d| d.child(canvas(|_, _, _| (), move |b, _, w, _| {
            if let Some(img) = set.get("frame") { art::frame(w, &img, b, 44., set.frame_width()) }
            let bar = bounds(b.origin, size(b.size.width, px(TITLE)));
            art::title_bar(w, set, bar);
            art::crest(w, set, bounds(point(bar.center().x - px(title_width / 2.), bar.origin.y + px(14.)), size(px(title_width), px(10.))));
        }).absolute().top_0().left_0().size_full()))
        .map(|d| if quiet {
            d.child(bar.px(px(4.)).gap(px(2.)).bg(c(0x0f0c09)).border_b_1().border_color(c(0x3a2c18))
                .child(pin.occlude()).children(dock.map(|b| b.occlude())).child(league).children(left.map(|r| div().ml(px(4.)).occlude().child(r)))
                .child(div().flex_1())
                .child(div().flex().items_center().gap(px(2.)).occlude().children(right).child(look)
                    .child(div().placed("close").debug_selector(|| "close".into()).size(px(24.)).flex().flex_none().items_center().justify_center().cursor_pointer().text_color(c(0xc9705c)).hover(|s| s.text_color(c(0xff9a82))).tooltip(tip("Close"))
                        .child(icon('\u{f00d}', px(14.))).on_click(cx.listener(|_, _, _, cx| cx.emit(PanelEvent::Close))))))
        } else {
            d.child(bar.justify_center().child(league))
                .child(div().absolute().top(px(6.)).left(px(58.)).flex().items_center().gap(px(4.)).occlude().child(pin).children(dock).children(left))
                .child(div().absolute().top(px(6.)).right(px(76.)).flex().items_center().gap(px(4.)).occlude().children(right).child(look))
                .child(div().placed("close").absolute().top(px(7.)).right(px(close)).size(px(22.)).cursor_pointer().occlude().tooltip(tip("Close"))
                    .child(woke_ui::parts::bits::close_coin(set))
                    .on_click(cx.listener(|_, _, _, cx| cx.emit(PanelEvent::Close))))
        })
        .children(note)
        .child(div().placed("edge-right").absolute().top(px(8.)).bottom(px(8.)).right_0().w(px(5.)).occlude().cursor(CursorStyle::ResizeLeftRight).on_mouse_down(MouseButton::Left, grab(Edge::Right, cx)))
        .child(div().placed("edge-bottom").absolute().left(px(8.)).right(px(8.)).bottom_0().h(px(5.)).occlude().cursor(CursorStyle::ResizeUpDown).on_mouse_down(MouseButton::Left, grab(Edge::Bottom, cx)))
        .child(div().placed("corner").absolute().right_0().bottom_0().size(px(12.)).occlude().cursor(CursorStyle::ResizeUpLeftDownRight).on_mouse_down(MouseButton::Left, grab(Edge::Corner, cx)))
        .children(menus.into_iter().flatten())
}

fn grab<T: Framed>(edge: Edge, cx: &mut Context<T>) -> impl Fn(&MouseDownEvent, &mut Window, &mut gpui::App) + use<T> {
    let me = cx.weak_entity();
    move |e, _, cx| {
        let _ = me.update(cx, |this, cx| {
            this.frame().dragged = false;
            cx.emit(PanelEvent::Grab { edge, at: e.position });
        });
    }
}

// ---- menus ----

/// Where the menus of one drawing reach.
pub(crate) type Reach = Rc<Cell<Option<Bounds<Pixels>>>>;
pub(crate) fn reaches(all: &Reach, menu: impl IntoElement) -> Div { div().relative().child(felt(all)).child(menu) }
/// The same as a child of a list that places itself.
pub(crate) fn felt(all: &Reach) -> impl IntoElement + use<> {
    let all = all.clone();
    canvas(move |b, _, _| all.set(Some(all.get().map_or(b, |a| a.union(&b)))), |_, _, _, _| ()).absolute().top_0().left_0().size_full()
}

fn popup(f: &Frame, id: &'static str, at: Point<Pixels>, corner: gpui::Anchor, body: Div, cx: &mut Context<impl Framed>) -> AnyElement {
    deferred(anchored().position(at).anchor(corner).snap_to_window_with_margin(px(8.)).child(f.reaches(
        woke_ui::widgets::on_sheet(body).placed(id).text_color(FG)
            .shuts_beside(cx, |this, _| this.frame().open.take().is_some()),
    ))).with_priority(10).into_any_element()
}
/// After every menu is laid out: where they reach now, or that none is open.
fn tells_menus<T: Framed>(f: &Frame, cx: &mut Context<T>) -> impl IntoElement + use<T> {
    let (all, drawn, me) = (f.menus.clone(), f.menu.clone(), cx.weak_entity());
    // Twice deferred: a list inside a menu is laid out a round after it.
    deferred(deferred(canvas(move |_, w, cx| {
        let now = all.take();
        if drawn.replace(now) != now { w.defer(cx, move |_, cx| { let _ = me.update(cx, |_, cx| cx.emit(PanelEvent::MenuMoved)); }) }
    }, |_, _, _, _| ()).absolute().size_0()).with_priority(20)).with_priority(20)
}

/// `gear`: under tabs, with `own` in place of the look.
fn look_menu<T: Framed>(f: &Frame, tooltip: Option<bool>, moves: bool, gear: bool, own: Option<Div>, more: Vec<AnyElement>, cx: &mut Context<T>) -> Option<AnyElement> {
    if f.open != Some(Open::Look) { return None }
    let b = f.at.get();
    let at = b.origin + point(b.size.width - px(34.), px(f.title() - 6.));
    let tabs = gear.then(|| div().flex().h(px(26.)).border_b_1().border_color(LINE_STRONG).label(px(13.)).children([("tab-settings", "Settings", Tab::Settings), ("tab-tips", "Tips", Tab::Tips), ("tab-look", "Look", Tab::Look)].map(|(id, word, to)| super::tooltip_bar::part(id, f.tab == to).border_l_0().px(px(14.)).child(word)
        .on_click(cx.listener(move |this, _, _, cx| { this.frame().tab = to; cx.notify() })))));
    if let Some(own) = own { return Some(popup(f, "look-menu", at, gpui::Anchor::TopRight, div().w(px(400.)).num(px(12.5)).line_height(relative(1.3)).children(tabs).child(own), cx)) }
    let one = |set: Set, name: &'static str, help: &'static str, from: u32, to: u32, cx: &mut Context<T>| {
        let on = f.look() == set;
        div().placed(name).flex_1().flex().items_center().gap(px(8.)).p(px(4.)).cursor_pointer().num(MD).whitespace_nowrap().when(on, |d| d.text_color(ACCENT)).hover(|s| s.text_color(ACCENT))
            .tooltip(tip(help))
            .child(div().relative().w(px(24.)).h(px(16.)).flex_none().overflow_hidden().rounded(px(3.)).border_1().border_color(if on { ACCENT } else { LINE_STRONG }).bg(c(from))
                .child(canvas(|_, _, _| (), move |b, _, w, _| {
                    let (far, wide, high) = (b.origin + point(b.size.width, b.size.height), b.size.width, b.size.height);
                    let mut p = PathBuilder::fill();
                    p.move_to(far);
                    p.line_to(point(far.x, far.y - high));
                    p.line_to(point(far.x - wide * 0.25, far.y - high));
                    p.line_to(point(far.x - wide * 0.7, far.y));
                    p.close();
                    if let Ok(p) = p.build() { w.paint_path(p, gpui::Hsla::from(c(to))) }
                }).size_full()))
            .child(name)
            .on_click(cx.listener(move |this, _, _, cx| { look::set_art(this.frame().poe2, set, cx); cx.emit(PanelEvent::Art(set)); cx.notify() }))
    };
    let looks = div().flex().gap(px(8.))
        .child(one(Set::Poe1, "PoE 1", "The default UI theme of Path of Exile 1", 0x1a130a, 0xc8a25a, cx))
        .child(one(Set::Poe2, "PoE 2", "The default UI theme of Path of Exile 2", 0x15110d, 0xb8b0a0, cx));
    let step = |id: &'static str, sign: char, help: &'static str, by: f64, cx: &mut Context<T>| {
        let to = sized(f.font, by);
        let can = to != f.font;
        div().placed(id).size(px(26.)).flex_none().flex().items_center().justify_center().border_1().border_color(LINE_STRONG).rounded(px(3.)).tooltip(tip(help))
            .map(|d| if can { d.cursor_pointer().hover(|s| s.border_color(ACCENT).text_color(ACCENT)) } else { d.opacity(0.4) }).child(icon(sign, XS))
            .when(can, |d| d.on_click(cx.listener(move |this, _, _, cx| { this.frame().font = to; cx.emit(PanelEvent::Size(to)); cx.notify() })))
    };
    let sizes = div().flex().items_center().gap(px(6.))
        .child(step("size-smaller", '\u{f068}', "Smaller", -1., cx))
        .child(div().min_w(px(42.)).text_center().text_size(MD).child(format!("{}%", (f.font / 16. * 100.).round())))
        .child(step("size-bigger", '\u{2b}', "Bigger", 1., cx));
    let style = tooltip.map(|now| {
        let one = |to: bool, id: &'static str, name: &'static str, cx: &mut Context<T>| {
            let on = now == to;
            div().placed(id).debug_selector(move || id.into()).flex_1().flex().items_center().gap(px(8.)).p(px(4.)).cursor_pointer().num(MD).whitespace_nowrap().when(on, |d| d.text_color(ACCENT)).hover(|s| s.text_color(ACCENT))
                .child(tick_box(on, px(12.))).child(name)
                .on_click(cx.listener(move |this, _, _, cx| { this.wear(to, cx); cx.notify() }))
        };
        div().flex().gap(px(8.)).child(one(false, "style-list", "Classic", cx)).child(one(true, "style-tooltip", "Item tooltip", cx))
    });
    // Switched off for all of Woke, or in Windows, nothing moves here either.
    let nowhere = cx.reduce_motion();
    let animated = (tooltip == Some(true)).then(|| div().placed("style-moves").debug_selector(|| "style-moves".into()).flex().items_center().gap(px(8.)).p(px(4.)).cursor_pointer().num(MD).whitespace_nowrap()
        .when(nowhere, |d| d.opacity(0.5).tooltip(tip("Animations are off for all of Woke, in Settings \u{203a} Look, or in Windows"))).when(moves, |d| d.text_color(ACCENT)).hover(|s| s.text_color(ACCENT))
        .child(tick_box(moves, px(12.))).child("Animations")
        .on_click(cx.listener(move |this, _, _, cx| { this.set_moves(!moves, cx); cx.notify() })));
    let body = div().w(px(300.)).px(px(10.)).pt(px(8.)).pb(px(10.)).flex().flex_col().gap(px(6.)).num(SM).line_height(relative(1.3))
        .when_some(style, |d, s| d.child(div().id("style-name").text_color(DIM).child("Style").tooltip(tip("How the price check shows the item"))).child(s))
        .children(animated)
        .children(more)
        .child(div().id("look-name").text_color(DIM).child("Look").tooltip(tip("Changes every panel"))).child(looks)
        .child(div().id("size-name").text_color(DIM).child("Size").tooltip(tip("Sizes this window, map check and Settings. UI size in the toolbar menu or Settings sizes all panels."))).child(sizes);
    let body = if gear { div().w(px(400.)).children(tabs).child(body.w_full()) } else { body };
    Some(popup(f, "look-menu", at, gpui::Anchor::TopRight, body, cx))
}

/// Today's app opens Settings on this click. Here the leagues are listed right away.
fn league_menu<T: Framed>(f: &Frame, league: &str, cx: &mut Context<T>) -> Option<AnyElement> {
    if f.open != Some(Open::League) || f.leagues.is_empty() { return None }
    let b = f.at.get();
    let rows: Vec<_> = f.leagues.iter().enumerate().map(|(i, id)| {
        let (on, pick) = (id == league, id.clone());
        div().placed(("league", i)).flex().items_center().gap(px(8.)).px(px(8.)).py(px(4.)).cursor_pointer().when(on, |d| d.text_color(ACCENT)).hover(|s| s.bg(ACCENT_SOFT))
            .child(div().w(px(12.)).flex_none().when(on, |d| d.child(icon('\u{f00c}', px(10.))))).child(div().relative().children(woke_ui::places::word(|| format!("in the list {id}"))).child(id.clone()))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.frame().open = None;
                if !on { cx.emit(PanelEvent::League(pick.clone())) }
                cx.notify();
            }))
    }).collect();
    let body = div().min_w(px(200.)).p(px(4.)).flex().flex_col().num(MD).child(div().px(px(8.)).pt(px(3.)).pb(px(3.)).label(MD).text_color(GOLD).child("League")).children(rows);
    let (at, corner) = if f.quiet { (px(if f.moved { 56. } else { 30. }), gpui::Anchor::TopLeft) } else { (b.size.width / 2., gpui::Anchor::TopCenter) };
    Some(popup(f, "league-menu", b.origin + point(at, px(f.title())), corner, body, cx))
}

// ---- the league list ----

fn mix(tone: Rgba, a: f32) -> Rgba { Rgba { a, ..tone } }

/// A line over the check, in a tone, with its buttons.
pub(crate) fn note_box(tone: Rgba, sign: char, words: impl IntoElement, buttons: Vec<AnyElement>) -> Div {
    div().flex_none().flex().items_start().gap(px(8.)).px(px(10.)).py(px(6.)).num(SM).bg(mix(tone, 0.1)).border_1().border_color(mix(tone, 0.3)).rounded(px(4.))
        .child(icon(sign, px(11.5)).mt(px(3.)).text_color(tone)).child(div().flex_1().min_w_0().line_height(relative(1.45)).child(words))
        .when(!buttons.is_empty(), |d| d.child(div().flex_none().flex().gap(px(6.)).children(buttons)))
}

fn banner<T: Framed>(f: &Frame, cx: &mut Context<T>) -> Option<Div> {
    const SIGN: char = '\u{f06a}';
    let act = |id: &'static str, words: String, act: LeagueAct, cx: &mut Context<T>| button(id).child(words).on_click(cx.listener(move |_, _, _, cx| cx.emit(PanelEvent::Leagues(act)))).into_any_element();
    let retry = |cx: &mut Context<T>| vec![act("leagues-retry", "Retry".into(), LeagueAct::Retry, cx), act("leagues-browser", "Browser".into(), LeagueAct::Browser, cx)];
    let made = match f.banner.as_ref()? {
        Banner::Loading => note_box(INFO, '\u{f05a}', "Loading leagues\u{2026}", vec![]),
        Banner::Failed => note_box(DOWN, SIGN, div().flex().flex_col().child(div().semibold().child("Failed to load leagues"))
            .child("The realm may be under maintenance, or the site wants a CAPTCHA. Press Browser to check."), retry(cx)),
        Banner::Stale => note_box(WARN, SIGN, "Couldn't read the league list. Using last launch's.", retry(cx)),
        Banner::Offer { offer, selected } => note_box(WARN, SIGN, format!("{offer} is open."), vec![
            act("offer-take", format!("Price in {offer}"), LeagueAct::Take, cx), act("offer-stay", format!("Stay in {selected}"), LeagueAct::Stay, cx),
        ]),
    };
    Some(made.mx(px(16.)).mt(px(8.)))
}
