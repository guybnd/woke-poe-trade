//! The card of a map you copied (MapVerdictCard.vue, Poe2CheckCard.vue): can
//! your build run it, what does it give, and its mods to rate right there.
use super::bits::*;
use super::{PICTURE, Tell};
use crate::card::{MapCard, WaystoneCard, juice_word};
use crate::entry::Entry;
use crate::feature::{CARD, Card, Do, MapMods, Shown, card_first};
use crate::poe2::Reward;
use crate::search::Number;
use gpui::{AnyElement, App, Context, Div, EventEmitter, FocusHandle, Focusable, HighlightStyle, IntoElement, Render, Rgba, SharedString, StyledText, Window, div, prelude::*, px};
use serde_json::Value;
use std::rc::Rc;
use std::sync::Arc;
use woke_feature::Handle;
use woke_price::maps::check::Verdict;
use woke_price::maps::num;
use woke_price::maps::poe2::{Facts, Tab};
use woke_price::maps::settings::Rating;
use woke_ui::parts::bits::ghost;
use woke_ui::parts::look::*;
use woke_ui::parts::reach::ByKey as _;
use woke_ui::parts::on;
use woke_ui::parts::states::empty_with;
use woke_ui::places::{Placed as _, word};
use woke_ui::widgets::{picture, tip};
use woke_window::{At, Body, Head, Say, Spec, Tall};

pub struct MapCheckWindow { at: At, feature: Handle<MapMods>, focus: FocusHandle }
impl EventEmitter<Say> for MapCheckWindow {}
impl Focusable for MapCheckWindow { fn focus_handle(&self, _: &App) -> FocusHandle { self.focus.clone() } }
impl MapCheckWindow {
    pub fn new(at: At, feature: Handle<MapMods>, _: &mut Window, cx: &mut Context<Self>) -> MapCheckWindow {
        woke_window::follow(&feature, cx);
        MapCheckWindow { at, feature, focus: cx.focus_handle() }
    }
    fn state(&self) -> Option<Arc<Shown>> { self.feature.state().filter(|s| s.poe2 == self.at.poe2) }
    fn to_window(&self, rewards: bool, cx: &mut Context<Self>) { cx.emit(Say::Away); self.feature.act(Do::ToWindow { rewards }) }
}
impl Body for MapCheckWindow {
    const KIND: &'static str = CARD;
    const SETTINGS: bool = false;
    const ALONE: bool = true;
    const FOLDS: bool = true;
    fn spec(_: bool) -> Spec { Spec { title: "Map check", picture: Some(PICTURE), width: 416., tall: Tall::Fits(0.8), least: (320., 160.) } }
    fn first(_: bool) -> Value { card_first() }
    fn head(&mut self, _: &mut Window, _: &mut Context<Self>) -> Head {
        let Some(s) = self.state() else { return Head::default() };
        let title = match s.card.as_deref() { Some(Card::Map(c)) => Some(c.name.clone()), Some(Card::Waystone(c)) => Some(c.name.clone()), _ => None };
        Head { title: title.map(Into::into), hotkey: s.entry.as_ref().and_then(|e| e.raw["hotkey"].as_str()).filter(|k| !k.is_empty()).map(Into::into), ..Head::default() }
    }
    fn row_under(&mut self, _: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        self.state()?;
        Some(div().flex().items_center().justify_between()
            .child(ghost("to-map-mods").child(icon('\u{f060}', XS)).child("Map mods").on_click(cx.listener(|this, _, _, cx| this.to_window(false, cx))))
            .child(ghost("close-card").child(icon('\u{f00d}', XS)).child("Close").on_click(cx.listener(|_, _, _, cx| cx.emit(Say::ToGame)))).into_any_element())
    }
    fn shown(&mut self, on: bool, cx: &mut Context<Self>) { self.feature.act(Do::Card(on)); cx.notify() }
}
impl Render for MapCheckWindow {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let root = div().flex().flex_col().flex_auto().min_h_0().body(MD);
        let Some((s, own, card)) = self.state().and_then(|s| Some((s.clone(), s.entry.clone()?, s.card.clone()?))) else { return root };
        let _ = s;
        let tell: Tell = { let f = self.feature.clone(); Rc::new(move |what| f.act(what)) };
        let page = match &*card {
            Card::Map(c) => self.map(c, &own, &tell, cx),
            Card::Waystone(c) => self.waystone(c, &tell),
            Card::Expedition { facts, .. } => self.expedition(facts, &tell),
            Card::Nothing(why) => div().relative().children(word(|| *why)).child(empty_with(Some(picture(PICTURE.trim_start_matches("/images/"), 28.)), *why, vec![])),
        };
        root.child(div().placed("card").flex().flex_col().flex_auto().min_h_0().overflow_y_scroll().child(page))
    }
}

/// The verdict in a word, and why.
fn verdict(badge: &str, tone: Option<Rgba>, headline: String, under: Vec<SharedString>) -> Div {
    let headline: SharedString = headline.into();
    div().flex().flex_none().items_center().gap(px(12.)).px(px(PAD)).py(px(10.)).border_b_1().border_color(LINE).when_some(tone, |d, t| d.bg(Rgba { a: 0.11, ..t }))
        .child(div().placed("verdict").flex().flex_none().items_center().justify_center().min_w(px(44.)).h(px(44.)).px(px(8.)).rounded(px(4.)).semibold().map(|d| match tone { Some(t) => d.bg(t).text_color(c(0x17130c)), None => d.bg(PANEL_3).text_color(DIM) })
            .children(word(|| badge.to_owned())).child(badge.to_owned()))
        .child(div().flex().flex_col().min_w_0().child(div().semibold().when_some(tone, |d, t| d.text_color(t)).children(word(|| headline.clone())).child(headline)).children(under.into_iter().map(|t| div().body(SM).text_color(DIM).truncate().child(t))))
}
fn tone(v: Verdict) -> Rgba { match v { Verdict::Skip => DOWN, Verdict::Careful => WARN, Verdict::Run => UP } }
fn section() -> Div { div().flex().flex_col().flex_none().gap(px(5.)).px(px(PAD)).py(px(9.)).border_b_1().border_color(LINE) }
/// From edge to edge, as over the lists of other windows.
fn mods() -> Div { div().child(woke_ui::parts::carved::group("Mods", woke_ui::look::worn())) }
fn row() -> Div { div().flex().flex_none().items_center().gap(px(8.)).px(px(PAD)).py(px(4.)) }
/// PoE 2's have a line under each.
fn lined() -> Div { row().border_b_1().border_color(LINE_SOFT) }
fn words(i: usize, head: &'static str, text: &str, note: &str, quiet: bool, unread: bool) -> AnyElement {
    div().id(("mod-text", i)).flex_1().min_w_0().line_height(px(17.5)).text_color(if quiet { DIM } else { FG }).children(word(|| text.to_owned())).child(if unread { let all = format!("{text} (not recognised)"); let to = all.len(); StyledText::new(all).with_highlights([(text.len()..to, HighlightStyle { color: Some(FAINT.into()), ..Default::default() })]).into_any_element() } else { text.to_owned().into_any_element() })
        .tooltip(woke_panel::mod_tip(head, text, vec![note.to_owned()])).into_any_element()
}
const UNREAD: &str = "Not a mod this list knows, so it has no rating";

impl MapCheckWindow {
    fn chip(&self, i: usize, now: Rating, key: &str, profile: Option<&str>, tell: &Tell) -> AnyElement {
        let (tell, key) = (tell.clone(), key.to_owned());
        rate_chip(("rate", i), now, profile, &self.at.popups, on(move |r: Rating, _: &mut Window, _: &mut App| tell(Do::RateCard(key.clone(), r)))).into_any_element()
    }
    fn map(&self, c: &MapCard, own: &Entry, tell: &Tell, cx: &mut Context<Self>) -> Div {
        let k = &c.check;
        let name = own.set.profile().name.clone();
        let (badge, ink) = if k.unsure() { ("?", None) } else { (k.verdict.label(), Some(tone(k.verdict))) };
        let head = verdict(badge, ink, c.headline(), vec![c.sub.clone().into(), format!("Profile: {name}").into()]);
        let juice = k.juice.map(|score| {
            let props = div().flex().gap(px(4.)).children(k.props.iter().map(|(label, v)| div().flex().flex_1().flex_col().min_w_0().px(px(6.)).py(px(4.)).rounded(px(2.)).bg(PANEL_2).body(SM).child(div().truncate().text_color(DIM).child(*label)).child(div().num(SM).child(format!("+{}%", num(*v))))).chain((k.props.len()..4).map(|_| div().flex_1().px(px(6.)))));
            section().child(div().flex().items_baseline().gap(px(8.)).child(group("Juice").flex_1()).child(div().placed("juice").num(XL).semibold().text_color(ACCENT).child(num(score))).child(div().body(SM).text_color(DIM).child(format!("/ 100 · {}", juice_word(score)))))
                .child(div().flex().child(meter(score as f32 / 100., 6., ACCENT))).when(!k.props.is_empty(), |d| d.child(props))
        });
        let wanted: Vec<_> = k.mods.iter().filter(|m| m.rating == Rating::Good).collect();
        let goals = c.goals.as_ref().filter(|_| !k.unidentified).map(|goals| {
            let met = c.met();
            let edit = div().placed("edit-rewards").flex().flex_none().items_center().gap(px(4.)).body(SM).text_color(ACCENT).whitespace_nowrap().cursor_pointer().reach().hover(|s| s.underline()).child(if goals.is_empty() && wanted.is_empty() { "Set rewards" } else { "Edit rewards" }).child(icon('\u{f054}', px(8.))).on_click(cx.listener(|this, _, _, cx| this.to_window(true, cx)));
            section().gap(px(4.)).child(div().flex().items_baseline().gap(px(8.)).child(group("Your rewards").flex_1()).when(!goals.is_empty(), |d| d.child(div().num(SM).text_color(if c.all_met() { UP } else { DOWN }).child(format!("{met} of {} met{}", goals.len(), if c.any { " · any one" } else { "" })))))
                .children(goals.iter().map(|g| div().flex().items_baseline().gap(px(10.)).body(SM).child(div().flex_1().child(g.label)).child(div().body(SM).text_color(DIM).child(format!("need {}", num(g.need))))
                    .child(div().flex().items_center().justify_end().gap(px(4.)).num(SM).w(px(88.)).text_color(if g.met() { UP } else { DOWN }).child(format!("+{}%", num(g.value))).child(icon(if g.met() { '\u{f00c}' } else { '\u{f00d}' }, XS)))))
                .child(div().flex().flex_wrap().items_center().gap(px(4.)).when(goals.is_empty() && wanted.is_empty(), |d| d.child(div().body(SM).text_color(DIM).child("No rewards set")))
                    .children(wanted.iter().enumerate().map(|(i, m)| pill(("want", i), Some(UP)).max_w(px(224.)).child(icon('\u{f00c}', XS)).child(div().min_w_0().truncate().child(crate::card::short_label(&m.matcher))).tooltip(tip(m.matcher.clone())))).child(div().flex_1()).child(edit))
        });
        let list = k.mods.iter().enumerate().map(|(i, m)| row().child(self.chip(i, m.rating, &m.matcher, Some(&name), tell)).child(words(i, "Mod", &m.text, m.rating.title(), m.rating == Rating::Ok, false)));
        let n = k.mods.len();
        let unread = k.unknown.iter().enumerate().map(move |(i, t)| row().child(div().flex_none().w(px(CHIP))).child(words(n + i, "Mod", t, UNREAD, true, true)));
        div().flex().flex_col().child(head).children(juice).children(goals).child(mods()).when(k.mods.is_empty() && k.unknown.is_empty(), |d| d.child(nothing())).children(list).children(unread)
    }
    fn waystone(&self, c: &WaystoneCard, tell: &Tell) -> Div {
        let head = verdict(c.verdict.label(), Some(tone(c.verdict)), c.headline.clone(), Some(c.facts.clone()).filter(|f| !f.is_empty()).map(Into::into).into_iter().collect());
        let numbers = c.numbers.map(|_| div().flex().flex_none().gap(px(4.)).px(px(PAD)).py(px(8.)).border_b_1().border_color(LINE).children(Number::ALL.map(|k| {
            let need = c.mins.iter().find(|m| m.0 == k).map(|m| m.1);
            let title = need.map_or(k.word().to_owned(), |v| format!("{}: you want {}{}", k.title(), num(v), if k == Number::Revives { "" } else { "%" }));
            div().placed(k.key()).flex().flex_1().flex_col().items_center().px(px(6.)).py(px(4.)).rounded(px(2.)).bg(PANEL_2)
                .child(div().num(LG).semibold().when_some(c.meets(k), |d, met| d.text_color(if met { UP } else { DOWN })).child(k.shown(c.value(k)))).child(div().flex().items_center().gap(px(4.)).body(SM).text_color(DIM).child(number_pic(k).draw(13.)).child(k.word())).tooltip(tip(title))
        })));
        let met = (!c.mins.is_empty()).then(|| div().flex().flex_none().px(px(PAD)).py(px(4.)).body(SM).child(div().flex_1().text_color(DIM).child("Your minimums")).child(div().num(SM).text_color(if c.met() == c.mins.len() { UP } else { DOWN }).child(format!("{} of {} met", c.met(), c.mins.len()))));
        let kind = if c.tab == Tab::Tablet { "Tablet mod" } else { "Waystone mod" };
        let list = c.lines.iter().enumerate().map(|(i, m)| {
            let Some(f) = &m.family else { return lined().child(div().flex_none().w(px(CHIP))).child(words(i, "Mod", &m.text, UNREAD, true, true)) };
            lined().child(self.chip(i, m.rating, f.key(), None, tell)).child(words(i, kind, &m.text, m.rating.title(), m.rating == Rating::Ok, false))
                .when(c.tab == Tab::Waystone, |d| d.child(rewards(format!("adds-{i}"), Reward::ALL.into_iter().map(|r| (r, r.from(f))).filter(|r| r.1 > 0.))))
        });
        div().flex().flex_col().child(head).children(numbers).children(met).child(mods()).when(c.lines.is_empty(), |d| d.child(nothing())).children(list)
    }
    /// A Logbook or a Saga has no mods: what it does, and the remnants you marked.
    fn expedition(&self, f: &Facts, tell: &Tell) -> Div {
        div().flex().flex_col().gap(px(3.)).px(px(PAD)).py(px(8.))
            .child(div().flex().items_center().gap(px(8.)).child(div().flex_none().px(px(6.)).py(px(1.)).rounded(px(2.)).body(XS).semibold().bg(ACCENT).text_color(c(0x17130c)).child(f.badge)).child(div().flex_1().min_w_0().body(SM).child(f.headline.clone())))
            .children(f.note.map(hint))
            .children(f.rows.iter().enumerate().map(|(i, r)| div().flex().items_center().gap(px(8.)).body(SM).child(self.chip(i, r.rating, &r.key, None, tell)).child(div().id(("remnant", i)).flex_1().min_w_0().truncate().children(word(|| r.text.clone())).child(r.text.clone()).tooltip(woke_panel::mod_tip(r.head, &r.tip, vec![r.rating.title()])))))
    }
}
fn nothing() -> Div { div().px(px(PAD)).pb(px(8.)).text_color(DIM).child("No mods") }
