//! Their icons over the game, each with its card.
use super::essence::{entry, light_of};
use super::solver::{CLEARED, count, head, slot};
use super::wickerman::tier;
use super::{Bit, PAD, light, sentence, trouble, unsure};
use crate::essence::{self, Essences, Now};
use crate::solver::{self, Light, Solver};
use crate::wickerman::{self, Wickerman};
use gpui::{AnyElement, Div, IntoElement, SharedString, div, linear_color_stop, linear_gradient, prelude::*, px};
use std::sync::Arc;
use woke_dock::play::look::{Choice, Led, Look};
use woke_dock::play::row::{Row, set_tip};
use woke_dock::play::{Id, Ink, Tool, World};
use woke_feature::Handle;
use woke_ui::look::tall;
use woke_ui::parts::bits::keys;
use woke_ui::parts::item::{Named, tipped};
use woke_ui::parts::look::*;
use woke_ui::parts::states::chip;
use woke_ui::places::Placed as _;
use woke_ui::widgets::tip;

const PUT_BACK: &str = "put-back";
const WAITS: &str = "Paused while another scan runs. It resumes when that stops.";
/// What the text of a card is drawn in: a pinned card can be smaller.
fn card(ink: &Ink, d: Div) -> AnyElement { gpui::zoomed(ink.z, d.flex().flex_col().body(SM)).into_any_element() }

// ---- Essence scan ----

const ESSENCE: Id = "essence-scan";
pub struct EssenceIcon(Handle<Essences>);
impl EssenceIcon { pub fn new(of: Handle<Essences>) -> EssenceIcon { EssenceIcon(of) } }
impl Tool for EssenceIcon {
    fn id(&self) -> Id { ESSENCE }
    fn look(&self, w: &World) -> Look {
        const TITLE: &str = "Essence scan";
        let Some(s) = self.0.state().filter(|_| !w.poe2()) else { return Look::of(w.facts, ESSENCE, TITLE, false) };
        let runs = s.now != Now::Off;
        Look {
            badge: (s.unseen > 0).then(|| s.unseen.to_string()), wake: s.unseen, wm_id: Some(w.window(essence::KIND)), card_width: 288., game_click: !runs,
            led: if s.message.is_some() { Some(Led::Error) } else { match s.now { Now::Off => None, Now::Paused => Some(Led::Warn), Now::Scanning => Some(Led::On) } },
            menu: vec![
                Choice::new("Read the screen once", "fas fa-eye", "once"),
                if runs { Choice::new("Stop scanning", "fas fa-stop", "toggle") } else { Choice::new("Start scanning", "fas fa-play", "toggle") },
                Choice { disabled: s.entries.is_empty(), ..Choice::new("Clear the list", "fas fa-broom", "clear") },
            ],
            ..Look::of(w.facts, ESSENCE, TITLE, runs || s.message.is_some() || (s.icon_when_off && s.in_map))
        }
    }
    fn card(&self, _: &World, ink: &Ink) -> AnyElement {
        let Some(s) = self.0.state() else { return div().into_any_element() };
        let off = s.now == Now::Off;
        let says = div().placed("state").flex().flex_wrap().items_center().gap(px(6.)).px(PAD).py(px(6.)).whitespace_nowrap().child(light(light_of(s.now), s.now == Now::Scanning))
            .child(div().id("now").semibold().child(match s.now { Now::Off => "Off", Now::Scanning => "Scanning", Now::Paused => "Paused" }).when(s.now == Now::Paused, |d| d.tooltip(tip(WAITS))))
            .children((off && s.auto_in_maps).then(|| chip(false).placed("auto").child("Auto in maps").tooltip(tip("Starts by itself when you enter a map"))))
            .child(div().flex_1())
            .child(div().flex().flex_none().items_center().gap(px(4.)).text_color(DIM).children(s.hotkey.as_ref().map(|k| keys(k))).children(off.then_some(if s.hotkey.is_some() { "or left-click icon" } else { "left-click icon" })));
        card(ink, div().child(match &s.message { Some(m) => trouble(m, false).pb(px(4.)), None => div().child(says) })
            .children(s.entries.iter().rev().take(5).map(|e| entry(e, &s.rates)))
            .children((!off && s.entries.is_empty()).then(|| div().px(PAD).py(px(8.)).body(XS).text_color(DIM).child("Hover a monolith"))))
    }
    fn act(&mut self, act: &str, _: &str, w: &mut World) {
        match act {
            "toggle" | "game-click" => self.0.act(essence::Do::Toggle),
            "once" => self.0.act(essence::Do::Once),
            "clear" => { self.0.act(essence::Do::Clear); w.note(ESSENCE, "Scan list cleared", Some((PUT_BACK, ""))) }
            PUT_BACK => self.0.act(essence::Do::PutBack),
            _ => {}
        }
    }
    fn opened(&mut self, on: bool, _: &mut World) { if on { self.0.act(essence::Do::Seen) } }
}

// ---- Expedition Solver ----

const SOLVER: Id = "runeshape-scan";
/// How to use it, in its card, among the row's closed hints.
const HELP: &str = "scan-steps";
pub struct SolverIcon(Handle<Solver>);
impl SolverIcon { pub fn new(of: Handle<Solver>) -> SolverIcon { SolverIcon(of) } }
impl Tool for SolverIcon {
    fn id(&self) -> Id { SOLVER }
    fn look(&self, w: &World) -> Look {
        const TITLE: &str = "Expedition Solver";
        let Some(s) = self.0.state().filter(|_| w.poe2()) else { return Look::of(w.facts, SOLVER, TITLE, false) };
        let watches = s.watch != Light::Off;
        Look {
            wake: s.woken, wm_id: Some(w.window(solver::KIND)), card_width: 320., game_click: true,
            led: if s.message.is_some() { Some(Led::Error) } else if s.paused() { Some(Led::Warn) } else if watches { Some(Led::On) } else { None },
            menu: vec![
                if s.watch == Light::On { Choice::new("Stop scanning", "fas fa-stop", "watch") } else { Choice::new("Start scanning", "fas fa-play", "watch") },
                Choice { disabled: s.carried.is_empty(), ..Choice::new("Clear rune list", "fas fa-redo", "clear") },
                Choice::new("Set scan area", "fas fa-vector-square", "area"),
            ],
            ..Look::of(w.facts, SOLVER, TITLE, s.icon_on || watches || s.message.is_some() || !s.carried.is_empty())
        }
    }
    fn card(&self, w: &World, ink: &Ink) -> AnyElement {
        let Some(s) = self.0.state() else { return div().into_any_element() };
        let help = !Row::of(&w.settings.borrow()).tip_closed(HELP);
        let watching = s.watch == Light::On;
        let small = |t: String| div().body(XS).text_color(DIM).child(t);
        let hint = if watching { "Re-reads the screen whenever a panel below is open. Stops by itself after 30 min out of game.".into() }
            else if s.paused() { "Another scan has the screen. Always on takes it over.".into() }
            else if let Some(k) = &s.read_key { format!("Reads only when you press {k}. Always on re-reads by itself; a left-click on the dock icon switches too.") }
            else { "Always on re-reads the screen by itself; a left-click on the dock icon switches too.".into() };
        let way = |id: &'static str, word: &'static str, lit: bool, live: bool| {
            let d = div().flex().items_center().gap(px(5.)).px(px(10.)).h(tall(22.)).label(SM).when(live, |d| d.child(light(UP, true).size(px(7.)))).child(word);
            if lit { d.placed(id).bg(ACCENT_SOFT).text_color(if live { UP } else { GOLD_HI }).border_b_2().border_color(if live { UP } else { FRAME_HI }) } else { ink.does(d.text_color(DIM), id, "watch", "").hover(|s| s.text_color(GOLD_HI)) }
        };
        let step = |n: &'static str, inside: Div| div().flex().items_start().gap(px(6.))
            .child(div().flex().flex_none().size(tall(18.)).items_center().justify_center().rounded_full().border_1().border_color(FRAME_HI).num(XS).text_color(GOLD).child(n)).child(inside.flex_1().min_w_0());
        let take = match &s.carry_key {
            Some(k) => vec![Bit::Text("Taking a rune? Hover it, press "), Bit::Keys(k), Bit::Text("(or right-click it while marked). Adds it to the list below; again removes it.")],
            None => vec![Bit::Text("Taking a rune? Hover it, press right-click on it while it's marked. Adds it to the list below; again removes it.")],
        };
        let read = if watching { sentence(vec![Bit::Text("What the marks mean:")]) }
            else if let Some(k) = &s.read_key { sentence(vec![Bit::Text("Press "), Bit::Keys(k), Bit::Text("to read the panel once and mark each gilded rune. Marks clear at your next click in game.")]) }
            else { sentence(vec![Bit::Text("Click Always on: it reads the panel and marks each gilded rune.")]) };
        let mut open = vec![Bit::Text("Open the "), Bit::Lit("Expedition Combinations "), Bit::Text("panel in game.")];
        if watching { open.push(Bit::Text(" Marks appear on their own, no key needed.")) }
        card(ink, div().child(match (&s.message, s.paused()) { (Some(m), _) => trouble(m, false), (None, true) => small(WAITS.into()).px(PAD).pt(px(8.)), _ => div() })
            .child(div().flex().flex_col().items_start().gap(px(4.)).px(PAD).pt(px(8.)).pb(px(2.))
                .child(div().flex().w_full().items_center().gap(px(8.)).child(div().placed("mode").flex_none().flex().border_1().border_color(FRAME).rounded(px(2.)).bg(WELL).overflow_hidden().child(way("passive", "Passive", !watching, false)).child(div().w(px(1.)).bg(FRAME)).child(way("always", "Always on", watching, watching)))
                    // With the instructions away its key is said here.
                    .children(if help { None } else if watching { s.watch_key.as_ref() } else { s.read_key.as_ref() }.map(|k| keys(k).placed("mode-key").tooltip(tip(if watching { "Always on: on or off" } else { "Reads the screen once" }))))
                    .child(div().flex_1())
                    .child(if help { ink.does(div().flex().items_center().gap(px(4.)).body(XS).text_color(FAINT), "help-close", "help", "").child("Hide help").child(icon('\u{f00d}', XS)).tooltip(tip("Put these instructions away for good. A small ? brings them back")) }
                        else { ink.does(div().flex().size(tall(18.)).items_center().justify_center().rounded_full().border_1().border_color(LINE_STRONG).num(XS).text_color(DIM), "help-open", "help", "").child("?").tooltip(tip("How it works, and what the marks mean")) }.flex_none().hover(|s| s.text_color(GOLD_HI))))
                .children(help.then(|| small(hint))))
            .children(help.then(|| div().flex().flex_col().gap(px(6.)).px(PAD).pt(px(6.)).child(step("1", sentence(open))).child(step("2", div().child(read).child(legend(s.prices)))).child(step("3", sentence(take)))))
            .children(s.read_key.as_ref().filter(|_| help && !watching && s.rumours).map(|k| sentence(vec![Bit::Keys(k), Bit::Text("also rates "), Bit::Lit("Island Rumours "), Bit::Text("(S+ to D) and a charted island's tooltip.")]).px(PAD).pt(px(6.)).body(XS).text_color(DIM)))
            .child(head("Taking to the next Remnant").child(div().flex_1()).children((!s.carried.is_empty()).then(|| count(s.carried.len()))))
            .map(|d| if s.carried.is_empty() { d.child(div().px(PAD).pt(px(2.)).pb(px(8.)).body(XS).text_color(FAINT).child("Empty.")) } else {
                d.child(div().flex().flex_wrap().gap(px(4.)).px(PAD).pt(px(2.)).pb(px(8.)).children(s.carried.iter().map(|r| slot(r, ""))))
                    .child(div().flex().items_center().gap(px(6.)).px(PAD).pb(px(8.))
                        .child(ink.does(div().flex().items_center().gap(px(5.)).px(px(7.)).h(tall(22.)).label(SM).text_color(GOLD), "clear-list", "clear", "").hover(|s| s.text_color(GOLD_HI)).child(icon('\u{f01e}', XS)).child("Clear list").tooltip(tip("Forget these runes. You can undo.")))
                        .children(s.clear_key.as_ref().map(|k| keys(k))))
            }))
    }
    fn act(&mut self, act: &str, _: &str, w: &mut World) {
        match act {
            "watch" | "game-click" => self.0.act(solver::Do::Watch),
            "clear" => { self.0.act(solver::Do::Clear); w.note(SOLVER, CLEARED, Some((PUT_BACK, ""))) }
            PUT_BACK => self.0.act(solver::Do::PutBack),
            "area" => self.0.act(solver::Do::Area),
            "help" => w.change(|s| { let shown = !Row::of(s).tip_closed(HELP); set_tip(s, HELP, !shown) }),
            _ => {}
        }
    }
    /// Put away by hand: it stays away until it's switched on again.
    fn sight(&mut self, w: &mut World) { if !w.seen.contains(SOLVER) && w.away.contains(SOLVER) { self.0.act(solver::Do::Gone) } }
}
/// What the marks over the game look like (crates/over), and what each says.
fn legend(prices: bool) -> impl IntoElement {
    let square = || div().relative().flex().flex_none().items_center().justify_center().size(px(18.)).rounded(px(2.)).bg(PANEL_2);
    let line = |sign: Div, says: &'static str| div().flex().items_center().gap(px(6.)).child(div().flex().flex_none().w(px(38.)).justify_center().child(sign)).child(div().flex_1().min_w_0().child(says));
    let star = div().absolute().top(px(-5.)).right(px(-5.)).size(px(14.)).flex().items_center().justify_center().rounded_full().border_1().border_color(c(0xc99a5b)).bg(linear_gradient(135., linear_color_stop(c(0xa8743a), 0.), linear_color_stop(c(0x5c3a17), 1.))).child(icon('\u{f005}', px(7.)).text_color(c(0xffd76a)));
    div().placed("legend").flex().flex_col().gap(px(4.)).mt(px(5.)).px(px(7.)).py(px(5.)).bg(WELL).border_1().border_color(LINE_SOFT).body(XS).text_color(DIM)
        .child(line(square().border_2().border_color(c(0xffe2a0)).shadow(vec![shadow(0., 0., 6., 1., ca(0xffe2a0, 0.55), false)]), "weight above 2: worth carrying"))
        .child(line(square().child(star), "best pick: top new rune of the best row (only when weights differ)"))
        .child(line(square().child(div().absolute().left(px(3.)).right(px(3.)).bottom(px(2.)).h(px(2.)).rounded(px(1.)).bg(c(0x6fd36f))), "weight 2 or less"))
        .child(line(square().border_1().border_color(BAD_LINE).child(woke_over::look::slash(BAD_FG)), "already in your list below"))
        .child(line(square().child(div().bold().child("?")), "not recognised: name it once in the Expedition Solver window"))
        .children(prices.then(|| line(div().px(px(2.)).border_1().border_color(UP).rounded(px(2.)).num(XS).semibold().text_color(UP).child("price"), "reward price (poe.ninja); green is the highest")))
}

// ---- Wickerman ----

const WICKERMAN: Id = "wickerman";
/// In a zone whose boss drops a Viscera, and nowhere else.
pub struct WickermanIcon(Handle<Wickerman>);
impl WickermanIcon {
    pub fn new(of: Handle<Wickerman>) -> WickermanIcon { WickermanIcon(of) }
    fn state(&self, w: &World) -> Option<Arc<wickerman::State>> { self.0.state().filter(|_| !w.poe2()) }
}
impl Tool for WickermanIcon {
    fn id(&self) -> Id { WICKERMAN }
    fn look(&self, w: &World) -> Look {
        let here = self.state(w).map_or(0, |s| s.here.len());
        Look { badge: (here > 1).then(|| here.to_string()), pinnable: true, card_width: 416., ..Look::of(w.facts, WICKERMAN, "Wickerman", here > 0) }
    }
    fn card(&self, w: &World, ink: &Ink) -> AnyElement {
        let Some(s) = self.state(w) else { return div().into_any_element() };
        card(ink, div().gap(px(6.)).px(PAD).pt(px(4.)).pb(px(6.)).child(div().label(MD).text_color(ACCENT).truncate().child(s.zone.clone()))
            .children(s.here.iter().map(|h| {
                let id = |what: &str| SharedString::from(format!("{what}-{}", h.v.name));
                div().flex().flex_col().gap(px(1.)).pt(px(4.)).border_t_1().border_color(LINE)
                    .child(div().flex().items_center().gap(px(6.))
                        .child(tipped(div().placed(id("here")), Named::new(h.v.name.clone()).kind(Some("Viscera"))).min_w_0().truncate().child(h.v.name.clone()))
                        .child(div().flex_none().text_color(DIM).child(format!("\u{b7} {}", h.v.slot))).child(div().flex_1())
                        .child(unsure(div().min_w_0().truncate().text_color(DIM), id("boss"), h.unsure).child(h.boss.clone())))
                    .children(h.v.tiers.iter().enumerate().map(|(i, t)| tier(&s, &h.v, i, t)))
            })))
    }
}
