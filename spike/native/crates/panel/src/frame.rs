//! The window's own parts, whatever it shows: stone, frame and title bar, its
//! drag and resize edges, the look and league menus, the league list's notes,
//! and the trade allowance bar.
use super::PanelEvent;
use gpui::{
    AnyElement, Bounds, Context, CursorStyle, Div, EventEmitter, MouseButton, MouseDownEvent, PathBuilder, Pixels, Point, Rgba, ScrollHandle, SharedString, Task, TextRun, Window,
    anchored, bounds, canvas, deferred, div, point, prelude::*, px, relative, size,
};
use std::cell::Cell;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use woke_net::Client;
use woke_net::trade::allowance::{Card, Kind, Level, period_label, short_wait};
use woke_net::trade::leagues::short_name;
use woke_ui::art::{self, Set};
use woke_ui::theme::*;
use woke_ui::widgets::{button, picture, shaded, tip};

/// 28.75rem, and the 11 the art's frame keeps clear inside each side.
pub const WIDTH: f32 = 482.;
pub(crate) const TITLE: f32 = 40.;
/// Between the window's edge and what's in it: the border, the frame, then the padding.
pub(crate) const SIDES: f32 = 2. * (1. + 11. + 16.);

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

pub struct Frame {
    pub width: f32,
    /// How high it may be; without one, as high as the room it is in. It is as high as its content.
    pub tall: Option<f32>,
    /// The player dragged it off its side of the screen.
    pub moved: bool,
    /// A drag began here, so the button coming up isn't a click.
    pub dragged: bool,
    pub banner: Option<Banner>,
    /// The key that pins, when one is set.
    pub pin_key: Option<String>,
    /// What the hammer says; none without the Craft tool.
    pub craft: Option<SharedString>,
    pub(crate) leagues: Arc<[String]>,
    pub(crate) client: Option<Client>,
    look: Set,
    poe2: bool,
    kept: PathBuf,
    open: Option<Open>,
    /// Where the window was last drawn.
    pub at: Rc<Cell<Bounds<Pixels>>>,
    allowance_at: Rc<Cell<Bounds<Pixels>>>,
    allowance_open: bool,
    tick: Option<Task<()>>,
}

/// The look picked for each game, read once.
static LOOKS: Mutex<[Option<Set>; 2]> = Mutex::new([None, None]);
fn look(poe2: bool, kept: &Path) -> Set {
    let mut looks = LOOKS.lock().unwrap_or_else(|e| e.into_inner());
    *looks[usize::from(poe2)].get_or_insert_with(|| match std::fs::read_to_string(kept.join("look")).as_deref().map(str::trim) {
        Ok("poe1") => Set::Poe1,
        Ok("poe2") => Set::Poe2,
        _ => if poe2 { Set::Poe2 } else { Set::Poe1 },
    })
}

impl Frame {
    /// `kept`: this game's own folder.
    pub fn new(poe2: bool, kept: &Path) -> Frame {
        Frame {
            width: WIDTH, tall: None, moved: false, dragged: false, banner: None, pin_key: None, craft: None, leagues: Arc::new([]), client: None, look: look(poe2, kept), poe2, kept: kept.into(), open: None,
            at: Rc::default(), allowance_at: Rc::default(), allowance_open: false, tick: None,
        }
    }
    pub fn look(&self) -> Set { self.look }
    /// The width left for what's in the window.
    pub fn inner(&self) -> f32 { self.width - SIDES }
    fn pick_look(&mut self, set: Set) {
        self.look = set;
        LOOKS.lock().unwrap_or_else(|e| e.into_inner())[usize::from(self.poe2)] = Some(set);
        let _ = std::fs::create_dir_all(&self.kept);
        let _ = std::fs::write(self.kept.join("look"), if set == Set::Poe1 { "poe1" } else { "poe2" });
    }
    /// Esc closes what's open here first.
    pub fn shut(&mut self) -> bool { self.open.take().is_some() }
    /// For drawing off screen.
    pub(crate) fn step(&mut self, step: &str) {
        match step {
            "look" => self.open = Some(Open::Look),
            "league" => self.open = Some(Open::League),
            "allowance" => self.allowance_open = true,
            "wide" => (self.width, self.tall, self.moved) = (640., Some(700.), true),
            "moved" => (self.tall, self.moved) = (Some(700.), true),
            "craft" => self.craft = Some("Craft this item: try currency on it (Alt + C on an item in game)".into()),
            "loading" => self.banner = Some(Banner::Loading),
            "failed" => self.banner = Some(Banner::Failed),
            "stale" => self.banner = Some(Banner::Stale),
            "offer" => self.banner = Some(Banner::Offer { offer: "Mirage".into(), selected: "Standard".into() }),
            _ => {}
        }
    }
}

/// What both kinds of window have: a price check, and a check that isn't one.
pub(crate) trait Framed: Render + EventEmitter<PanelEvent> + Sized {
    fn frame(&mut self) -> &mut Frame;
    fn pinned(&self) -> bool;
    /// The league's full name; empty without one.
    fn league(&self) -> String;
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
/// Where the title's plaque starts, from the window's left edge.
pub(crate) fn plaque_left(f: &Frame, league: &str, window: &Window) -> f32 {
    let least = if f.look == Set::Poe2 { 73. } else { 52. };
    f.width / 2. - (text_width(&title(league).0, LG, window) + 12.).max(least) / 2. - 30.
}

pub(crate) fn bar_button(id: &'static str, sign: char, on: bool) -> gpui::Stateful<Div> {
    div().id(id).size(px(24.)).flex().flex_none().items_center().justify_center().cursor_pointer().text_color(if on { c(0xf0dcb2) } else { c(0xb39a73) })
        .hover(|s| s.text_color(c(0xf0dcb2))).child(icon(sign, px(12.)))
}

/// The window round `content`. `left` follows the pin in the title bar, `right` stands before the look menu,
/// `foot` stays under what scrolls.
#[allow(clippy::too_many_arguments)]
pub(crate) fn shell<T: Framed>(this: &mut T, scroll: &ScrollHandle, left: Option<AnyElement>, right: Vec<AnyElement>, content: Div, foot: Option<AnyElement>, note: Option<SharedString>, window: &mut Window, cx: &mut Context<T>) -> Div {
    let (pinned, league) = (this.pinned(), this.league());
    let banners = banner(this.frame(), cx);
    let allowance = allowance_bar(this.frame(), cx);
    let menus = [look_menu(this.frame(), cx), league_menu(this.frame(), &league, cx)];
    let f = this.frame();
    let (set, moved, open, has_leagues) = (f.look, f.moved, f.open, !f.leagues.is_empty());
    let pin_help = if pinned { "Pinned: stays open while you play. Click to unpin" } else { "Pin: keep this check open while you go and buy" };
    let pin_help = f.pin_key.as_ref().map_or(pin_help.to_string(), |k| format!("{pin_help} ({k})"));
    let (name, hint) = title(&league);
    let title_width = text_width(&name, LG, window);
    let at = f.at.clone();
    let close = if set == Set::Poe2 { 14. } else { 10. };
    div().relative().w_full().map(|d| match f.tall { Some(h) => d.max_h(px(h)), None => d.max_h_full() }).flex().flex_col().pt(px(TITLE)).pb(px(11.)).px(px(11.))
        .bg(PANEL_SOLID).border_1().border_color(c(0)).text_color(FG).occlude()
        .shadow(vec![shadow(0., 0., 0., 1., c(0), false), shadow(0., 10., 30., 0., ca(0, 0.6), false)])
        .child(canvas(move |b, w, cx| if { let was = at.replace(b); std::env::var_os("WOKE_TWICE").is_some() && was != b || was.origin != b.origin || was.size.width != b.size.width } { w.defer(cx, |w, _| w.refresh()) }, move |b, _, w, _| {
            if let Some(stone) = set.get("stone") {
                let s = stone.size(0);
                art::tile(w, &stone, b, (s.width.0 as f32, s.height.0 as f32), (-37., -23.));
            }
        }).absolute().top_0().left_0().size_full())
        .children(banners)
        .child(div().id("scroll").relative().min_h_0().flex_initial().overflow_y_scroll().track_scroll(scroll).child(content))
        .children(foot.map(|f| div().relative().flex_none().child(f)))
        .children(allowance)
        .child(canvas(|_, _, _| (), move |b, _, w, _| {
            if let Some(img) = set.get("frame") { art::frame(w, &img, b, 44., set.frame_width()) }
            let bar = bounds(b.origin, size(b.size.width, px(TITLE)));
            art::title_bar(w, set, bar);
            art::crest(w, set, bounds(point(bar.center().x - px(title_width / 2.), bar.origin.y + px(14.)), size(px(title_width), px(10.))));
        }).absolute().top_0().left_0().size_full())
        .child(div().id("bar").absolute().top_0().left_0().right_0().h(px(TITLE)).flex().items_center().justify_center()
            .on_mouse_down(MouseButton::Left, grab(Edge::Bar, cx))
            .child(div().id("league").px(px(6.)).h_full().flex().items_center().label(LG).text_color(c(0xf3e2bd)).when(has_leagues, |d| d.cursor_pointer()).child(shaded(name.into()))
                .when_some(hint, |d, h| d.tooltip(tip(h)))
                .on_click(cx.listener(|this, _, _, cx| {
                    let f = this.frame();
                    if std::mem::take(&mut f.dragged) || f.leagues.is_empty() { return }
                    f.open = if f.open == Some(Open::League) { None } else { Some(Open::League) };
                    cx.notify();
                }))))
        .child(div().absolute().top(px(6.)).left(px(58.)).flex().items_center().gap(px(4.)).occlude()
            .child(bar_button("pin", '\u{f08d}', pinned)
                .tooltip(tip(pin_help))
                .on_click(cx.listener(|_, _, _, cx| cx.emit(PanelEvent::Pin))))
            .when(moved, |d| d.child(bar_button("dock", '\u{f0db}', false).tooltip(tip("Back to the side of the screen")).on_click(cx.listener(|_, _, _, cx| cx.emit(PanelEvent::Dock)))))
            .children(left))
        .child(div().absolute().top(px(6.)).right(px(76.)).flex().items_center().gap(px(4.)).occlude().children(right)
            .child(bar_button("look", '\u{f53f}', open == Some(Open::Look)).tooltip(tip("Look and filter layout")).on_click(cx.listener(|this, _, _, cx| {
                let f = this.frame();
                f.open = if f.open == Some(Open::Look) { None } else { Some(Open::Look) };
                cx.notify();
            }))))
        .child(div().id("close").absolute().top(px(7.)).right(px(close)).size(px(22.)).cursor_pointer().occlude().tooltip(tip("Close"))
            .child(picture(if set == Set::Poe2 { "poe2-ui/close.png" } else { "poe-ui/close.png" }, 22.))
            .on_click(cx.listener(|_, _, _, cx| cx.emit(PanelEvent::Close))))
        .children(note.map(|n| div().absolute().bottom(px(16.)).left_0().right_0().flex().justify_center().child(woke_ui::widgets::tip_frame().child(n))))
        .child(div().id("edge-right").absolute().top(px(8.)).bottom(px(8.)).right_0().w(px(5.)).occlude().cursor(CursorStyle::ResizeLeftRight).on_mouse_down(MouseButton::Left, grab(Edge::Right, cx)))
        .child(div().id("edge-bottom").absolute().left(px(8.)).right(px(8.)).bottom_0().h(px(5.)).occlude().cursor(CursorStyle::ResizeUpDown).on_mouse_down(MouseButton::Left, grab(Edge::Bottom, cx)))
        .child(div().id("corner").absolute().right_0().bottom_0().size(px(12.)).occlude().cursor(CursorStyle::ResizeUpLeftDownRight).on_mouse_down(MouseButton::Left, grab(Edge::Corner, cx)))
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

fn popup(id: &'static str, at: Point<Pixels>, corner: gpui::Anchor, body: Div, cx: &mut Context<impl Framed>) -> AnyElement {
    deferred(anchored().position(at).anchor(corner).snap_to_window_with_margin(px(8.)).child(
        body.id(id).occlude().bg(PANEL_SOLID).border_1().border_color(LINE_STRONG).rounded(px(4.)).shadow(vec![shadow(0., 8., 24., 0., ca(0, 0.6), false)]).text_color(FG)
            .on_mouse_down_out(cx.listener(|this, _, _, cx| { this.frame().open = None; cx.notify() })),
    )).with_priority(10).into_any_element()
}

fn look_menu<T: Framed>(f: &Frame, cx: &mut Context<T>) -> Option<AnyElement> {
    if f.open != Some(Open::Look) { return None }
    let b = f.at.get();
    let one = |set: Set, name: &'static str, help: &'static str, from: u32, to: u32, cx: &mut Context<T>| {
        let on = f.look == set;
        div().id(name).flex_1().flex().items_center().gap(px(8.)).p(px(4.)).cursor_pointer().num(MD).whitespace_nowrap().when(on, |d| d.text_color(ACCENT)).hover(|s| s.text_color(ACCENT))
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
            .on_click(cx.listener(move |this, _, _, cx| { this.frame().pick_look(set); cx.notify() }))
    };
    let looks = div().flex().gap(px(8.))
        .child(one(Set::Poe1, "PoE 1", "The default UI theme of Path of Exile 1", 0x1a130a, 0xc8a25a, cx))
        .child(one(Set::Poe2, "PoE 2", "The default UI theme of Path of Exile 2", 0x15110d, 0xb8b0a0, cx));
    let body = div().w(px(300.)).px(px(10.)).pt(px(8.)).pb(px(10.)).flex().flex_col().gap(px(6.)).num(SM).line_height(relative(1.3))
        .child(div().text_color(DIM).child("Look")).child(looks)
        .child(div().text_size(XS).text_color(FAINT).child("The look changes every panel, not just the price check."));
    Some(popup("look-menu", b.origin + point(b.size.width - px(34.), px(34.)), gpui::Anchor::TopRight, body, cx))
}

/// Today's app opens Settings on this click. Here the leagues are listed right away.
fn league_menu<T: Framed>(f: &Frame, league: &str, cx: &mut Context<T>) -> Option<AnyElement> {
    if f.open != Some(Open::League) || f.leagues.is_empty() { return None }
    let b = f.at.get();
    let rows: Vec<_> = f.leagues.iter().enumerate().map(|(i, id)| {
        let (on, pick) = (id == league, id.clone());
        div().id(("league", i)).flex().items_center().gap(px(8.)).px(px(8.)).py(px(4.)).cursor_pointer().when(on, |d| d.text_color(ACCENT)).hover(|s| s.bg(ACCENT_SOFT))
            .child(div().w(px(12.)).flex_none().when(on, |d| d.child(icon('\u{f00c}', px(10.))))).child(id.clone())
            .on_click(cx.listener(move |this, _, _, cx| {
                this.frame().open = None;
                if !on { cx.emit(PanelEvent::League(pick.clone())) }
                cx.notify();
            }))
    }).collect();
    let body = div().min_w(px(200.)).p(px(4.)).flex().flex_col().num(MD).child(div().px(px(8.)).pt(px(3.)).pb(px(3.)).label(MD).text_color(GOLD).child("League")).children(rows);
    Some(popup("league-menu", b.origin + point(b.size.width / 2., px(TITLE)), gpui::Anchor::TopCenter, body, cx))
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
            .child("Make sure the realm is not under maintenance. Also try clicking on the Browser button, you may need to complete a CAPTCHA there."), retry(cx)),
        Banner::Stale => note_box(WARN, SIGN, "Couldn't read the league list. Using last launch's.", retry(cx)),
        Banner::Offer { offer, selected } => note_box(WARN, SIGN, format!("{offer} is open."), vec![
            act("offer-take", format!("Price in {offer}"), LeagueAct::Take, cx), act("offer-stay", format!("Stay in {selected}"), LeagueAct::Stay, cx),
        ]),
    };
    Some(made.mx(px(16.)).mt(px(8.)))
}

// ---- the trade allowance ----

fn tone(level: Level) -> Rgba { match level { Level::Ok => DIM, Level::Warn => WARN, Level::Bad => DOWN } }
fn track(share: f64, high: f32, fill: Rgba) -> Div {
    div().h(px(high)).flex_1().min_w(px(48.)).bg(LINE).rounded(px(2.)).overflow_hidden().child(div().h_full().w(relative(share.clamp(0., 1.) as f32)).bg(fill))
}

/// Under the check, once half of the trade site's allowance is used.
fn allowance_bar<T: Framed>(f: &mut Frame, cx: &mut Context<T>) -> Option<AnyElement> {
    let client = f.client.clone()?;
    // Counts run out by themselves: looked at again every 5 seconds while drawn.
    if f.tick.is_none() {
        f.tick = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(Duration::from_secs(5)).await;
            let _ = this.update(cx, |this: &mut T, cx| { this.frame().tick = None; cx.notify() });
        }));
    }
    let (kind, share, level, words) = client.allowance().bar()?;
    let at = f.allowance_at.clone();
    let card = f.allowance_open.then(|| client.allowance_card(kind)).flatten().map(|card| {
        let b = f.allowance_at.get();
        deferred(anchored().position(b.origin + point(px(10.), px(-6.))).anchor(gpui::Anchor::BottomLeft).snap_to_window_with_margin(px(8.)).child(allowance_card(&card, &client, f.poe2))).with_priority(9)
    });
    Some(div().id("allowance").relative().flex_none().flex().items_center().gap(px(8.)).px(px(10.)).pt(px(2.)).pb(px(3.)).border_t_1().border_color(LINE).num(XS)
        .child(canvas(move |b, _, _| at.set(b), |_, _, _, _| ()).absolute().top_0().left_0().size_full())
        .on_hover(cx.listener(|this, on: &bool, _, cx| { this.frame().allowance_open = *on; cx.notify() }))
        .child(div().text_color(DIM).whitespace_nowrap().child("TRADE ALLOWANCE")).child(track(share, 4., tone(level)))
        .child(div().whitespace_nowrap().text_color(tone(level)).child(words)).children(card).into_any_element())
}

fn ring(share: f64, tone: Rgba) -> impl IntoElement {
    canvas(|_, _, _| (), move |b, _, w, _| {
        let (mid, r) = (b.center(), b.size.width * 0.375);
        for (share, colour) in [(1., LINE), (share.clamp(0., 1.), tone)] {
            let steps = (share * 48.).ceil() as usize;
            if steps == 0 { continue }
            let mut p = PathBuilder::stroke(b.size.width * 0.15);
            for i in 0..=steps {
                let turn = (i as f64 / steps as f64 * share * std::f64::consts::TAU - std::f64::consts::FRAC_PI_2) as f32;
                let to = point(mid.x + r * turn.cos(), mid.y + r * turn.sin());
                if i == 0 { p.move_to(to) } else { p.line_to(to) }
            }
            if let Ok(p) = p.build() { w.paint_path(p, gpui::Hsla::from(colour)) }
        }
    }).size(px(18.)).flex_none()
}

fn type_colour(about: &str) -> Rgba {
    match about {
        a if a.starts_with('=') => UNIQUE,
        a if a.starts_with("Rare ") => RARE,
        a if a.starts_with("Magic ") => MAGIC,
        "Skill gems" => GEM,
        "Divination cards" => DIVINATION,
        "Currency" => CURRENCY,
        _ => FG,
    }
}

/// Which window is fullest, and what used it.
fn allowance_card(card: &Card, client: &Client, poe2: bool) -> Div {
    let (tone, period) = (tone(card.level), period_label(card.window.period));
    let share = if card.blocked_for > 0. { 1. } else { card.window.share() };
    let number = |n: usize| div().w(px(23.)).flex_none().flex().justify_end().child(n.to_string());
    let sub = |s: String| div().mt(px(4.)).text_size(XS).text_color(DIM).child(s.to_uppercase());
    let chip = |tone: Rgba, sign: char, words: String| div().mt(px(2.)).flex().child(div().flex().items_center().gap(px(4.)).px(px(7.)).h(px(20.)).text_size(XS).text_color(tone)
        .border_1().border_color(mix(tone, 0.45)).bg(mix(tone, 0.1)).rounded(px(2.)).child(icon(sign, px(10.))).child(words));
    let most = card.types.iter().map(|t| t.1).max().unwrap_or(1).max(1);
    let num = woke_net::client::number_text;
    div().min_w(px(219.)).max_w(px(320.)).w(px(300.)).px(px(10.)).py(px(8.)).flex().flex_col().gap(px(4.)).num(SM).text_color(FG)
        .bg(TIP_BG).border_1().border_color(FRAME).rounded(px(2.)).shadow(vec![shadow(0., 10., 30., 0., ca(0, 0.6), false)])
        .child(div().flex().items_center().gap(px(6.)).pb(px(4.)).mb(px(2.)).border_b_1().border_color(LINE).child(ring(share, tone))
            .child(div().label(SM).child(card.kind.label())).child(div().bold().text_color(if card.level == Level::Ok { FG } else { tone }).child(format!("{}/{}", num(card.window.hits), num(card.window.max))))
            .child(div().text_color(DIM).child(format!("in {period}"))).child(div().flex_1())
            .when(card.blocked_for <= 0. && card.clears_in > 0., |d| d.child(div().flex().items_center().gap(px(3.)).text_size(XS).text_color(DIM).child(icon('\u{f017}', px(10.))).child(short_wait(card.clears_in))))
            .child(div().text_size(XS).text_color(DIM).child(if poe2 { "PoE 2" } else { "PoE 1" })))
        .child(div().flex().items_center().gap(px(6.)).child(div().w(px(12.)).flex_none().text_color(DIM).child(icon('\u{f688}', px(11.)))).child(div().w(px(80.)).flex_none().child("Price check"))
            .child(track(if card.total > 0 { 1. } else { 0. }, 5., ACCENT)).child(number(card.total)))
        .when(!card.types.is_empty(), |d| d.child(sub(format!("{} by item type", card.kind.label()))).children(card.types.iter().map(|(about, n)| {
            div().flex().items_center().gap(px(6.)).child(div().w(px(104.)).flex_none().truncate().text_color(type_colour(about)).child(about.trim_start_matches('=').to_string()))
                .child(track(*n as f64 / most as f64, 5., ACCENT)).child(number(*n)).child(div().w(px(56.)).flex_none().text_size(XS).text_color(DIM).flex().justify_end().child("price check"))
        })))
        .when(card.blocked_for > 0., |d| d.child(chip(DOWN, '\u{f023}', format!("locked {}", short_wait(card.blocked_for)))))
        .children(card.advice.as_ref().map(|(short, _)| chip(WARN, '\u{f071}', short.clone())))
        .child(sub("Trade site rules".into()))
        .children(client.rules().into_iter().map(|(label, rules)| div().flex().gap(px(6.)).text_size(XS).child(div().w(px(69.)).flex_none().text_color(DIM).child(label))
            .child(rules.iter().map(|(used, max, sec)| format!("{used}/{} in {}s", num(*max), num(*sec))).collect::<Vec<_>>().join(" \u{b7} "))))
}

/// Under the price check's "Retry after" error: which limit ran out.
pub(crate) fn lock_why(client: &Client) -> Option<String> {
    let kind = client.allowance().worst()?;
    let card = client.allowance_card(kind)?;
    let num = woke_net::client::number_text;
    let head = format!("{} {} in {} (limit {})", num(card.window.hits), kind.unit(card.window.hits as usize), period_label(card.window.period), num(card.window.max));
    Some(match (card.total, kind) {
        (0, _) => format!("{head}."),
        (n, Kind::Search) => format!("{head}: {n} price {}.", if n == 1 { "check" } else { "checks" }),
        (n, Kind::Fetch) => format!("{head}: {n} by price check."),
    })
}
