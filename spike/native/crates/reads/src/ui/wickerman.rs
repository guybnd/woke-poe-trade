//! Wickerman's window: every Viscera, those of the zone you're in first.
use super::{NO_PRICE, PAD, lines, price, unsure};
use crate::wickerman::{Do, KIND, State, Wickerman};
use gpui::{AnyElement, App, Context, Div, Entity, EventEmitter, FocusHandle, Focusable, IntoElement, KeyDownEvent, Pixels, Render, SharedString, Subscription, Window, div, prelude::*, px};
use serde_json::{Value, json};
use std::collections::HashSet;
use std::sync::Arc;
use woke_feature::Handle;
use woke_net::prices::special::{Act, Tier, Viscera, level_label};
use woke_ui::look::{tall, wide};
use woke_ui::parts::bits::{info, measured};
use woke_ui::parts::choose::drop_chip;
use woke_ui::parts::item::{Named, names};
use woke_ui::parts::look::*;
use woke_ui::parts::on;
use woke_ui::parts::popup::{Entry, Popups, item};
use woke_ui::parts::search::search;
use woke_ui::parts::states::{chip, empty_with, no_match, sign};
use woke_ui::parts::table::{Rows, Table};
use woke_ui::places::Placed as _;
use woke_ui::text_input::{Field, FieldEvent};
use woke_ui::widgets::tip;
use woke_window::{Age, At, Body, Head, Say, Spec, Tall, follow};

/// Al-Hezmin's Head (public/data/league/ninja-icons.json).
const HEAD: &str = "https://web.poecdn.com/gen/image/WzI1LDE0LHsiZiI6IjJESXRlbXMvVmlzY2VyYS9QaW5uYWNsZUFuZE1hcEJvc3Nlcy9WaXNjZXJhQWxIZXptaW5zSGVhZCIsInciOjIsImgiOjIsInNjYWxlIjoxfV0/5e908f0e64/VisceraAlHezminsHead.png";
const BONE: char = '\u{f5d7}';
/// The sign of all slots.
const CHILD: char = '\u{f1ae}';
const SLOTS: [(&str, &str); 5] = [("", "All slots"), ("Head", "Head"), ("Torso", "Torso"), ("Upper Limb", "Upper"), ("Lower Limb", "Lower")];
const TIERS: &str = "Rows show the version for your last zone's area level. GGG hasn't published these, so they are a guess:\n- **Lesser** in the acts\n- **Plain** in maps up to area level 77\n- **Greater** from area level 78\n\nHover a row for every version. Left-click it for prices and sources.";
/// Fewer letters find nothing.
const LETTERS: usize = 3;
/// A line of a version's words, and the words before it.
const LINE_TALL: f32 = 16.;
const LABEL_WIDE: f32 = 58.;
const PRICE_WIDE: f32 = 64.;

/// "Hillock, The Coast".
fn act_line(a: &Act) -> String { a.zone.as_ref().map_or(a.boss.clone(), |z| format!("{}, {z}", a.boss)) }
fn sources(v: &Viscera) -> String { v.act.iter().map(|a| a.boss.clone()).chain(v.maps.iter().map(|m| format!("{}, {}", m.boss, m.map))).collect::<Vec<_>>().join(" \u{b7} ") }
/// Every version with its price, for the hover.
fn versions(s: &State, v: &Viscera, here: bool) -> String {
    let all = v.tiers.iter().enumerate().map(|(i, t)| format!("{}: {}{}", t.label, t.text.replace('\n', " \u{b7} "), s.price(v, i).map_or(String::new(), |p| format!(" ({})", s.rates.price(p)))));
    here.then(|| "Dropped in this zone".into()).into_iter().chain(all).collect::<Vec<_>>().join("\n")
}
/// A version and its price, in the window and in the card.
pub(super) fn tier(s: &State, v: &Viscera, i: usize, t: &Tier) -> impl IntoElement + use<> {
    div().flex().items_start().gap(px(8.)).child(label(&t.label)).child(div().flex_1().min_w_0().text_color(MAGIC).child(t.text.clone()))
        .children(s.price(v, i).map(|p| price(SharedString::from(format!("{}-{i}", v.name)), &s.rates, Some(p), SM, NO_PRICE)))
}
fn label(text: &str) -> Div { div().flex_none().w(wide(LABEL_WIDE)).label(SM).text_color(GOLD).child(text.to_string()) }

#[derive(Clone)]
enum Line { Row(Viscera), Detail(Viscera) }

pub struct WickermanWindow { of: Handle<Wickerman>, focus: FocusHandle, popups: Entity<Popups>, typed: Entity<Field>, _typed: Subscription, in_sight: bool, open: Option<String>, table: Table }
impl EventEmitter<Say> for WickermanWindow {}
impl Focusable for WickermanWindow { fn focus_handle(&self, _: &App) -> FocusHandle { self.focus.clone() } }
impl WickermanWindow {
    pub fn new(of: Handle<Wickerman>, at: At, w: &mut Window, cx: &mut Context<Self>) -> Self {
        follow(&of, cx);
        let typed = cx.new(|cx| Field::new("Filter by Viscera, boss, map or effect", w, cx));
        let _typed = cx.subscribe(&typed, |this, _, e, cx| if matches!(e, FieldEvent::Changed) { this.table.top(); cx.notify() });
        WickermanWindow { of, focus: cx.focus_handle(), popups: at.popups, typed, _typed, in_sight: false, open: None, table: Table::new() }
    }
    fn found(&self, s: &State, typed: &str) -> Vec<Viscera> {
        let Some(t) = &s.table else { return vec![] };
        let all: Vec<&Viscera> = if typed.chars().count() >= LETTERS { t.search(typed).into_iter().map(|h| h.v).collect() } else { t.all().iter().collect() };
        let mut all: Vec<Viscera> = all.into_iter().filter(|v| s.slot.as_ref().is_none_or(|x| *x == v.slot)).cloned().collect();
        let here: HashSet<&str> = s.here.iter().map(|h| h.v.name.as_str()).collect();
        // The sort keeps the rest as it was.
        all.sort_by_key(|v| !here.contains(v.name.as_str()));
        all
    }
    fn rows(&self, s: &Arc<State>, found: Vec<Viscera>, w: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let (width, mark) = measured("viscera-width", 606., w, cx);
        let room = width - 24.;
        let all: Arc<Vec<Line>> = Arc::new(found.into_iter().flat_map(|v| { let open = self.open.as_ref() == Some(&v.name); let more = open.then(|| Line::Detail(v.clone())); std::iter::once(Line::Row(v)).chain(more) }).collect());
        let high: Vec<Pixels> = all.iter().map(|l| match l {
            Line::Row(v) => tall(28.) + tall(LINE_TALL) * lines(&v.tiers[v.tier_at(s.level)].text, room, SM, w) as f32,
            Line::Detail(v) => px(11.) + tall(LINE_TALL) * (v.tiers.iter().map(|t| lines(&t.text, room - 10. - LABEL_WIDE - PRICE_WIDE - 16., SM, w)).sum::<usize>() + usize::from(v.act.is_some()) + v.maps.len()) as f32,
        }).collect();
        let skip: Vec<bool> = all.iter().map(|l| matches!(l, Line::Detail(_))).collect();
        let (me, popups, state, made, open) = (cx.entity().downgrade(), self.popups.clone(), s.clone(), all.clone(), self.open.clone());
        let rows = Rows::new(all.len(), move |line, _, _| match &made[line.i] {
            Line::Row(v) => {
                let (s, at) = (&state, v.tier_at(state.level));
                let here = s.here.iter().any(|h| h.v.name == v.name);
                let says = versions(s, v, here);
                line.row().flex_col().items_stretch().justify_center().gap(px(0.)).when(open.as_ref() == Some(&v.name), |d| d.bg(ACCENT_SOFT)).when(here, |d| d.child(div().absolute().left_0().top_0().bottom_0().w(px(2.)).bg(ACCENT)))
                    .child(div().flex().items_center().gap(px(10.)).h(tall(20.)).body(MD)
                        .child(div().flex().flex_none().w(wide(208.)).child(names(div().placed(SharedString::from(format!("viscera-{}", v.name))), Named::new(v.name.clone()).kind(Some("Viscera")), &popups, Vec::new).min_w_0().truncate().child(v.name.clone())))
                        .child(div().id("from").flex().items_center().flex_1().min_w_0().gap(px(10.)).text_color(DIM).tooltip(tip(says.clone()))
                            .child(div().flex_none().w(wide(80.)).child(v.slot.clone())).child(div().flex_1().min_w_0().truncate().body(XS).child(sources(v))))
                        .child(div().flex().flex_none().w(wide(PRICE_WIDE)).justify_end().child(price("price", &s.rates, s.price(v, at), MD, NO_PRICE))))
                    .child(div().id("mod").body(SM).line_height(tall(LINE_TALL)).text_color(MAGIC).child(v.tiers[at].text.clone()).tooltip(tip(says)))
                    .into_any_element()
            }
            Line::Detail(v) => {
                let from = |id: String, what: String, who: String, is: bool| div().flex().gap(px(8.)).child(label(&what)).child(unsure(div().min_w_0().truncate(), SharedString::from(id), is).child(who));
                div().flex().flex_col().size_full().pl(px(22.)).pr(PAD).pt(px(4.)).pb(px(6.)).border_b_1().border_color(LINE).body(SM).line_height(tall(LINE_TALL))
                    .children(v.tiers.iter().enumerate().map(|(i, t)| tier(&state, v, i, t)))
                    .children(v.act.as_ref().map(|a| from("act".into(), format!("Act {}", a.n), act_line(a), a.unsure)))
                    .children(v.maps.iter().enumerate().map(|(i, m)| from(format!("map-{i}"), if m.kind == "Map boss" { "Map".into() } else { m.kind.clone() }, format!("{}, {}", m.boss, m.map), m.unsure)))
                    .into_any_element()
            }
        }).tall(move |i| high[i]).skip(move |i| skip[i]).open(on(move |i: usize, _, cx| if let Line::Row(v) = &all[i] {
            let name = v.name.clone();
            let _ = me.update(cx, |this, cx| { this.open = Some(name).filter(|n| this.open.as_ref() != Some(n)); cx.notify() });
        }));
        div().relative().flex().flex_col().flex_1().min_h_0().child(mark).child(self.table.rows("viscera", &[], rows, w, cx)).into_any_element()
    }
}

impl Body for WickermanWindow {
    const KIND: &'static str = KIND;
    fn spec(_: bool) -> Spec { Spec { title: "Wickerman", picture: Some(HEAD), width: 608., tall: Tall::Share(0.7), least: (460., 240.) } }
    fn first(_: bool) -> Value { json!({ "wmFlags": ["invisible-on-blur"], "wmTitle": "Wickerman", "anchor": { "pos": "tl", "x": 10, "y": 12 }, "slot": "all" }) }
    fn head(&mut self, _: &mut Window, _: &mut Context<Self>) -> Head {
        let Some(s) = self.of.state() else { return Head::default() };
        Head { title: s.title.clone().map(Into::into), updated: s.prices_at.map(|at| (at as i64, Age { fresh: 40, old: 180 })), hotkey: s.hotkey.clone(), ..Head::default() }
    }
    fn shown(&mut self, on: bool, _: &mut Context<Self>) { self.in_sight = on; self.of.act(Do::Open(on)) }
    fn back_out(&mut self, _: &mut Window, cx: &mut Context<Self>) -> bool { cx.notify(); self.open.take().is_some() }
    fn key(&mut self, e: &KeyDownEvent, w: &mut Window, cx: &mut Context<Self>) -> bool { self.table.key(e, w, cx) }
    fn search_box(&self) -> Option<Entity<Field>> { Some(self.typed.clone()) }
}
impl Render for WickermanWindow {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let body = div().flex().flex_col().flex_1().min_h_0();
        let Some(s) = self.of.state() else { return body };
        // Made anew after a fault, it doesn't know of this window.
        if self.in_sight && !s.looked_at { self.of.act(Do::Open(true)) }
        let typed = self.typed.read(cx).text().trim().to_string();
        let found = self.found(&s, &typed);
        let count = found.len();
        let (of, now) = (self.of.clone(), s.slot.clone().unwrap_or_default());
        let (sign_of, shown) = (now.is_empty().then(|| icon(CHILD, px(12.)).into_any_element()), SLOTS.iter().find(|x| x.0 == now).map_or("", |x| x.1));
        let slots = drop_chip("slot", sign_of, shown, &self.popups, move || std::iter::once(Entry::Head("Slot".into())).chain(SLOTS.map(|(v, name)| {
            let (of, lit) = (of.clone(), v == now);
            let row = item(name, on(move |(), _, _| if !lit { of.act(Do::Slot(Some(v.to_string()).filter(|v| !v.is_empty()))) })).checked(lit);
            if v.is_empty() { row.sign(CHILD) } else { row }.into()
        })).collect()).tooltip(tip("Slot"));
        let version = match level_label(s.level) { "Low" => "Lesser", "High" => "Greater", _ => "Plain" };
        let clear = self.typed.clone();
        let inside = if s.no_table { empty_with(Some(sign(BONE)), "The Viscera list couldn't be read. A restart of the app reads it again.", vec![]).into_any_element() }
            else if s.table.is_none() { empty_with(Some(sign(BONE)), "Reading the Viscera list.", vec![]).into_any_element() }
            else if count > 0 { self.rows(&s, found, w, cx) }
            else if !typed.is_empty() { no_match(&typed, None, on(move |(), _, cx| clear.update(cx, |f, cx| { f.set("", cx); cx.emit(FieldEvent::Changed) }))).into_any_element() }
            else { empty_with(Some(sign(BONE)), "No Viscera for this slot.", vec![]).into_any_element() };
        body.child(div().flex().flex_none().items_center().gap(px(8.)).px(PAD).py(px(6.)).child(slots)
                .child(chip(true).child(match s.level { Some(l) => format!("{version} \u{b7} AL {l}"), None => version.into() }).child(info("versions", TIERS)))
                .child(div().flex_1()).child(div().num(XS).text_color(DIM).child(count.to_string())))
            .child(div().flex_none().px(PAD).pb(px(6.)).border_b_1().border_color(LINE_SOFT).child(search(&self.typed, 0., w, cx)))
            .child(div().flex().flex_col().flex_1().min_h_0().child(inside))
    }
}
