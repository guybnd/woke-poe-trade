//! The travel door on instant buyouts, the "Sign in" one when signed out, and
//! where "Trade" opens. The rules are woke_net::travel's.
use woke_ui::places::Placed as _;
use super::{Panel, PanelEvent};
use gpui::{Animation, AnyElement, Context, Div, FontWeight, Rgba, SharedString, canvas, div, point, prelude::*, px};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;
use woke_net::trade::listing::{Grouped, Listing};
use woke_net::travel::{self, Face, Look};
use woke_ui::look;
use woke_ui::theme::*;
use woke_ui::widgets::{picture, tip};

const SIGN_IN: &str = "Travel needs a pathofexile.com sign-in: the trade site only sends the travel pass to signed-in searches\n[[Click]] to sign in";
/// A door slid out to read its word covers this much.
const WIDE: f32 = 64.;
const BAR: f32 = 28.;

/// What the app can do with a browser window. Off, as for a new player.
#[derive(Clone, Default)]
pub struct Web {
    /// "Trade" opens in the app.
    pub builtin: bool,
    /// The stash reader is on, so the app may sign in to pathofexile.com.
    pub signs_in: bool,
    /// Its sign-in window is open.
    pub signing_in: Arc<AtomicBool>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SignIn { No, Already, Done }

/// What stands at the start of a row.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) enum Way {
    Stash,
    /// The pass, and when it runs out.
    Door(SharedString, Option<f64>),
    SignIn,
    Gap,
    #[default]
    Nothing,
}

/// How the rows start, as one: a door anywhere makes room on every row.
#[derive(Clone, Copy, Default)]
pub(crate) struct Ways { needs_sign_in: bool, icons: bool, wide: bool, tight: bool, /** The most at one price, with a bar for each line's share of it. */ most: u32 }
impl Ways {
    pub fn read(all: &[Grouped], shown: &[Grouped], can_sign_in: bool) -> Ways {
        let needs = can_sign_in && travel::needs_sign_in(all.iter().map(|g| &g.listing));
        let rows = || shown.iter().map(|g| &g.listing);
        Ways {
            needs_sign_in: needs, icons: rows().any(|x| !x.has_fee || (!x.is_mine && (pass(x).is_some() || needs))),
            wide: needs || rows().any(|x| !x.is_mine && pass(x).is_some()), tight: false, most: 0,
        }
    }
    pub fn of(&self, x: &Listing) -> Way {
        match pass(x) {
            _ if !x.has_fee => Way::Stash,
            Some(t) if !x.is_mine => Way::Door(t.to_string().into(), travel::expiry(t)),
            _ if self.needs_sign_in && !x.is_mine => Way::SignIn,
            _ if self.icons => Way::Gap,
            _ => Way::Nothing,
        }
    }
    /// What today's table sets aside for it.
    pub fn sets_aside(&self, counts: bool) -> f64 {
        (if self.icons { 24. } else { 0. }) + if !self.wide { 0. } else if counts { 12. } else { 44. }
    }
    pub fn bar(&mut self, most: u32) { self.most = most }
    /// No room for a word beside the tags: a door slides out over them instead.
    pub fn tighten(&mut self) { self.tight = self.wide }
    pub fn covers_tags(&self, way: &Way, over: bool) -> bool {
        self.tight && over && matches!(way, Way::Door(..) | Way::SignIn)
    }
    /// The room it takes, with the ×N after it or not.
    pub fn width(&self, counts: bool) -> f32 {
        let plain: f32 = if self.icons { 25. } else { 0. } + if counts { 24. } else { -5. } + if self.most > 1 { BAR + 5. } else { 0. };
        plain.max(if self.wide && !self.tight { WIDE } else { 0. })
    }
}
fn pass(x: &Listing) -> Option<&str> {
    x.hideout_token.as_deref().filter(|t| !t.is_empty())
}

/// What a door shows, however it came to it.
struct Shown { tone: Option<Rgba>, lit: bool, dim: bool, face: AnyElement, label: &'static str, mark: bool, title: SharedString, disabled: bool }

fn sign(code: &'static str) -> AnyElement {
    Panel::icon(code, 11.).into_any_element()
}
/// Font Awesome's circle-notch, turning; still when animations are off.
fn spinner() -> AnyElement {
    let notch = |d: Div, t: f32| {
        d.child(canvas(|_, _, _| (), move |b, _, w, _| {
            let mid = b.center();
            let at: Vec<_> = (0..=24).map(|i| {
                let a = (t + 0.08 + 0.84 * i as f32 / 24.) * std::f32::consts::TAU;
                mid + point(px(a.sin() * 4.6), px(-a.cos() * 4.6))
            }).collect();
            woke_ui::parts::draw::stroke(w, &at, 1.5, &[], ACCENT);
        }).size_full())
    };
    let place = div().size(px(11.));
    woke_ui::parts::moves::rounds("spin", Animation::new(Duration::from_secs(2)), place, notch)
}
fn read(d: travel::Door) -> Shown {
    let tone = match d.look { Look::Idle => None, Look::Dim => Some(DIM), Look::Busy => Some(ACCENT), Look::Ok => Some(UP), Look::Warn | Look::Wait => Some(WARN), Look::Bad => Some(DOWN) };
    let face = match d.face {
        Face::Door => sign("\u{f52b}"),
        Face::Spinner => spinner(),
        Face::Tick => sign("\u{f00c}"),
        Face::Hourglass => sign("\u{f252}"),
        Face::Count(n) => div().num(XS).font_weight(FontWeight::BOLD).line_height(px(11.)).child(n.to_string()).into_any_element(),
    };
    let dim = d.look == Look::Dim;
    Shown { tone, lit: tone.is_some() && !dim, dim, face, label: d.label, mark: d.mark, disabled: d.is_disabled(), title: d.title.into() }
}

/// 20 by 20; with the mouse on its row it slides out over what follows, to read its word.
fn door(i: usize, over: bool, s: Shown) -> gpui::Stateful<Div> {
    let tone = s.tone.unwrap_or(ACCENT);
    let d = div().placed(("door", i)).absolute().top_0().left_0().h(px(20.)).flex().items_center().justify_center().border_1().rounded(px(2.)).label(XS).line_height(px(11.)).whitespace_nowrap()
        .tooltip(tip(s.title)).when(!s.disabled, |d| d.cursor_pointer());
    if over {
        // Solid, so the count under it doesn't show through.
        let ground = |a: f32| { let k = ACCENT_SOFT.a * a; let m = |x: f32, y: f32| x * k + y * (1. - k); Rgba { r: m(ACCENT_SOFT.r, PANEL_SOLID.r), g: m(ACCENT_SOFT.g, PANEL_SOLID.g), b: m(ACCENT_SOFT.b, PANEL_SOLID.b), a: 1. } };
        return d.gap(px(4.)).pl(px(4.)).pr(px(6.)).border_color(LINE_STRONG).bg(ground(1.)).hover(|d| d.bg(ground(2.))).text_color(tone).child(s.face).child(s.label);
    }
    d.w(px(20.)).map(|d| if s.lit { d.text_color(tone).border_color(Rgba { a: 0.45, ..tone }).bg(Rgba { a: 0.14, ..tone }) } else { d.text_color(DIM).border_color(gpui::transparent_black()) })
        .when(s.dim, |d| d.opacity(0.45)).child(s.face)
        .when(s.mark, |d| d.child(div().absolute().top(px(-5.)).right(px(-4.)).px(px(2.)).rounded_full().bg(tone).text_color(PANEL_SOLID).num(XS).font_weight(FontWeight::BOLD).line_height(px(11.)).child("!")))
}

impl Panel {
    pub fn with_web(mut self, web: Web) -> Panel {
        self.web = web;
        self
    }
    pub(crate) fn can_sign_in(&self) -> bool {
        self.web.signs_in && !self.signed_in_anyway
    }

    /// The start of row `i`, with its count.
    pub(crate) fn way(&self, i: usize, way: &Way, note: bool, ways: Ways, over: bool, count: Option<u32>, cx: &mut Context<Self>) -> Div {
        let client = self.market.as_ref().map(|m| &m.client);
        let first = match way {
            Way::Stash => Some(div().placed(("from", i)).absolute().left_0().top_0().size(px(20.)).flex().items_center().justify_center()
                .tooltip(tip(if note { "Stash listing" } else { "Stash listing without a price note" })).child(picture("stash.png", 16.)).into_any_element()),
            Way::Door(token, ends) => client.map(|c| {
                let s = read(travel::door(c.trips().get(token).as_ref(), *ends, c.now()));
                let (token, off) = (token.clone(), s.disabled);
                door(i, over, s).on_click(cx.listener(move |this, _, _, cx| { cx.stop_propagation(); if !off { this.travel(&token, cx) } })).into_any_element()
            }),
            Way::SignIn => {
                let waiting = self.web.signing_in.load(Ordering::Relaxed);
                let s = Shown { tone: None, lit: false, dim: !waiting, face: sign("\u{f52a}"), label: "Sign In", mark: false, title: SIGN_IN.into(), disabled: waiting };
                Some(door(i, over, s).when(waiting && !over, |d| d.text_color(ACCENT).border_color(LINE_STRONG).bg(ACCENT_SOFT))
                    .on_click(cx.listener(move |_, _, _, cx| { cx.stop_propagation(); if !waiting { cx.emit(PanelEvent::SignIn) } })).into_any_element())
            }
            Way::Gap | Way::Nothing => None,
        };
        // The door comes last: slid out, it's drawn over the count.
        div().debug_selector(|| format!("way-{i}")).relative().flex_none().h(px(20.)).w(px(ways.width(count.is_some()).max(0.)))
            .children(count.map(|n| div().absolute().top_0().h_full().left(px(if ways.icons { 25. } else { 0. })).flex().items_center().num(SM).text_color(DIM).gap(px(5.))
                .when(ways.most > 1, |d| d.child(div().placed(("count-bar", i)).w(px(BAR)).h(px(3.)).rounded(px(1.5)).overflow_hidden()
                    .when(n > 1, |d| d.bg(LINE).child(div().h_full().w(gpui::relative(n as f32 / ways.most as f32)).bg(Rgba { a: 0.75, ..ACCENT })))))
                .children((n > 1).then(|| format!("×{n}")))))
            .children(first)
    }

    /// A click on a door: one request at most, and the answer shows on the door.
    pub(crate) fn travel(&mut self, token: &str, cx: &mut Context<Self>) {
        let Some(market) = self.market.clone() else { return };
        let trip = market.client.travel(token);
        self.wind_clock(cx);
        let Some(job) = trip else { return };
        let done = cx.background_spawn(async move { job.wait() });
        let (client, token) = (market.client.clone(), token.to_string());
        // Another item in the same window, or the check shut and brought back: that one stays.
        let (item, opened) = (self.item.clone(), self.opened);
        cx.spawn(async move |this, cx| {
            let _ = done.await;
            let _ = this.update(cx, |this, cx| {
                this.wind_clock(cx);
                if this.kit.player().travel_shuts && !this.pinned && std::sync::Arc::ptr_eq(&item, &this.item) && this.opened == opened && matches!(client.trips().get(&token), Some(travel::Trip::Travelling(_))) { cx.emit(PanelEvent::Close) }
            });
        }).detach();
    }

    /// Draws again when a door next changes by itself: no timer runs otherwise.
    pub(crate) fn wind_clock(&mut self, cx: &mut Context<Self>) {
        cx.notify();
        self.door_clock = None;
        let Some(client) = self.market.as_ref().map(|m| m.client.clone()) else { return };
        let doors: Vec<_> = self.ways().filter_map(|w| if let Way::Door(t, ends) = w { Some((client.trips().get(t), *ends)) } else { None }).collect();
        let now = client.now();
        let Some(at) = travel::next_change(doors.iter().map(|(t, e)| (t.as_ref(), *e)), now) else { return };
        let wait = Duration::from_secs_f64((at - now).max(16.) / 1000.);
        self.door_clock = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(wait).await;
            let _ = this.update(cx, |this, cx| this.wind_clock(cx));
        }));
    }

    /// How the sign-in ended. Signed in, the listings are asked for again, for their passes.
    pub fn signed_in(&mut self, how: SignIn, cx: &mut Context<Self>) {
        cx.notify();
        if how == SignIn::No { return }
        // Signed in, and still no pass on any row: the site's choice, so no door asks again.
        self.signed_in_anyway |= how == SignIn::Already;
        if let Some(bulk) = self.is_bulk_listing() { self.search(bulk, true, cx) }
        else if let Some(t) = self.bulk_table().filter(|t| t.read(cx).wants_sign_in()) { t.update(cx, |t, cx| t.search(cx)) }
    }

    /// The trade site in the app, if the player wants that, else in their browser.
    pub(crate) fn open_link(&self, url: &str, cx: &mut Context<Self>) {
        if self.web.builtin { cx.emit(PanelEvent::Browse(url.into())) } else { woke_ui::open_link(url, cx) }
    }
}

/// One "Trade" button for the browser; with the built-in one, "Trade" and beside it the browser's.
pub(crate) fn trade_links(high: f32, builtin: bool, inside: impl Fn(&mut gpui::App) + 'static, outside: impl Fn(&mut gpui::App) + 'static) -> AnyElement {
    let base = |id: &'static str| woke_ui::widgets::bevel(id).gap(px(5.)).h(look::tall(high)).px(px(6.)).label(SM);
    let out = || Panel::icon("\u{f35d}", 10.).text_color(DIM);
    if !builtin {
        return base("trade").tooltip(tip("Open this search on the trade site")).child("Trade").child(out()).on_click(move |_, _, cx| outside(cx)).into_any_element();
    }
    div().flex().flex_none().gap(px(1.))
        .child(base("trade").tooltip(tip("Open this search on the trade site")).child("Trade").on_click(move |_, _, cx| inside(cx)))
        .child(base("trade-out").tooltip(tip("Open this search on the trade site")).child(out()).on_click(move |_, _, cx| outside(cx)))
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(has_fee: bool, token: Option<&str>, is_mine: bool) -> Grouped {
        Grouped { listing: Listing { has_fee, is_mine, hideout_token: token.map(String::from), ..Default::default() }, listed_times: 1, member_ids: vec![] }
    }

    #[test]
    fn how_rows_start() {
        let all = [row(true, None, false), row(false, None, false), row(true, None, true)];
        let w = Ways::read(&all, &all, true);
        assert_eq!(all.iter().map(|g| w.of(&g.listing)).collect::<Vec<_>>(), [Way::SignIn, Way::Stash, Way::Gap]);
        assert_eq!((w.width(false), w.width(true)), (64., 64.));
        let mut tight = w;
        tight.tighten();
        assert_eq!((tight.width(false), tight.covers_tags(&Way::SignIn, true), tight.covers_tags(&Way::Stash, true)), (20., true, false));
        // Never asked to sign in: an empty gap keeps the counts in line.
        let w = Ways::read(&all, &all, false);
        assert_eq!(w.of(&all[0].listing), Way::Gap);
        assert_eq!((w.width(false), w.width(true)), (20., 49.));
        let fees = [row(true, None, false)];
        assert_eq!(Ways::read(&fees, &fees, false).of(&fees[0].listing), Way::Nothing);
    }
    #[test]
    fn one_pass_means_signed_in() {
        let all = [row(true, Some("x"), false), row(true, None, false), row(true, Some("x"), true)];
        let w = Ways::read(&all, &all, true);
        assert_eq!(all.iter().map(|g| w.of(&g.listing)).collect::<Vec<_>>(), [Way::Door("x".into(), None), Way::Gap, Way::Gap]);
    }
}
