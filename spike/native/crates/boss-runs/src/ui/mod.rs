//! The Boss runs window: the bosses by what they give, and the one picked with
//! its drops, your kills and where the chances are from. It draws the feature's
//! `State` and asks it for changes; of its own it has the tab, a half-typed
//! number and the form of a kill.
mod bits;
mod detail;
mod dock;
mod drops;
mod gems;
mod kills;
mod list;
mod rates;
mod words;

pub use dock::BossRunsIcon;

use crate::calc::Weighed;
use crate::feature::{BossRuns, Do, KIND, State};
use crate::nightmare::per_kill;
use crate::prefs::{Edit, Got, Shown, Sort};
use crate::table::{self, Tier};
use crate::times;
use bits::{Finder, Money, PAD, chip};
use gpui::{Context, Entity, EventEmitter, FocusHandle, Focusable, IntoElement, MouseDownEvent, Render, ScrollHandle, SharedString, Subscription, Window, div, prelude::*, px};
use serde_json::{Value, json};
use std::sync::Arc;
use std::time::{Duration, Instant};
use woke_feature::Handle;
use woke_net::boss2::Kind;
use woke_ui::parts::choose::segmented;
use woke_ui::parts::item::Named;
use woke_ui::parts::look::*;
use woke_ui::parts::popup::{Entry, open_menu};
use woke_ui::parts::on;
use woke_ui::text_input::{Field, FieldEvent};
use woke_ui::widgets::tip;
use woke_window::{Age, At, Body, Head, Say, Spec, Tall, follow};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Tab { #[default] Drops, Kills, Rates }

/// A number that is typed in its place.
#[derive(Clone, Debug, PartialEq)]
enum What {
    RunTime, Frags,
    /** Of a drop, in its row. `rolled`: it has a way to price it, which goes with this. */ Price { drop: String, rolled: bool },
    /** The one kept for "My price". */ Custom(String),
    Rate(String),
}
struct Typing { what: What, boss: String, was: String, /** What one is worth in chaos. */ unit: f64, field: Entity<Field>, _heard: Subscription }
/// The form of a kill, of one boss.
struct Log { boss: String, drops: Vec<Got> }
/// Turns of the wheel are ahead of the numbers that come back.
struct Ahead { what: What, boss: String, value: f64, at: Instant }

pub struct BossRunsWindow {
    of: Handle<BossRuns>,
    at: At,
    focus: FocusHandle,
    /// As last drawn.
    now: Arc<State>,
    /// How often the icon had opened it, once there was something to draw.
    opened: Option<u32>,
    in_sight: bool,
    /// The boss that is open.
    boss: String,
    tab: Tab,
    typing: Option<Typing>,
    ahead: Option<Ahead>,
    /// The drop whose way of pricing is being picked.
    pricing: Option<String>,
    log: Option<Log>,
    /// Finds what else a kill gave, and a drop to add.
    other: Finder,
    more: Finder,
    /// Of the bosses, and of the open tab.
    scroll: [ScrollHandle; 2],
    /// PoE 2: the lineage gems in place of the bosses, and which of them.
    gems: bool,
    kind: Kind,
}
impl EventEmitter<Say> for BossRunsWindow {}
impl Focusable for BossRunsWindow { fn focus_handle(&self, _: &gpui::App) -> FocusHandle { self.focus.clone() } }

impl Body for BossRunsWindow {
    const KIND: &'static str = KIND;
    fn spec(_: bool) -> Spec { Spec { title: "Boss Runs", picture: Some("/images/maven-witness.png"), width: 1088., tall: Tall::Px(640.), least: (760., 300.) } }
    fn first(_: bool) -> Value {
        json!({
            "wmFlags": ["invisible-on-blur"], "wmTitle": "Boss runs", "anchor": { "pos": "tl", "x": 10, "y": 12 },
            "selected": table::poe1()[0].id, "sort": "hour", "tier": "all", "runSeconds": {}, "rates": {}, "extraDrops": {}, "kills": {}, "ownEntry": false, "plannedRuns": 0,
            "dropToggles": {}, "priceModes": {}, "customPrices": {},
        })
    }
    fn head(&mut self, _: &mut Window, _: &mut Context<Self>) -> Head {
        let Some(s) = self.of.state() else { return Head::default() };
        Head { title: s.title.clone().map(Into::into), updated: s.prices_at.map(|at| (at as i64, Age { fresh: 40, old: 180 })), hotkey: s.hotkey.clone(), ..Head::default() }
    }
    fn go(&mut self, to: &Value, _: &mut Window, cx: &mut Context<Self>) {
        // "Log a kill" of the dock's icon, of the boss it just picked.
        self.gems = to["saved"] == "gems" || to["tab"] == "gems";
        if let Some(boss) = to["log"].as_str() { return self.start_log(boss.into(), cx) }
        match to["tab"].as_str() { Some("drops") => self.tab = Tab::Drops, Some("kills") => self.tab = Tab::Kills, Some("rates") => self.tab = Tab::Rates, _ => {} }
    }
    fn shown(&mut self, on: bool, _: &mut Context<Self>) { self.in_sight = on; self.of.act(Do::Open(on)) }
    fn up(&mut self, on: bool, _: &mut Context<Self>) { if !on { self.of.act(Do::Away) } }
    fn back_out(&mut self, _: &mut Window, cx: &mut Context<Self>) -> bool {
        cx.notify();
        // What was typed is dropped.
        let form = self.tab == Tab::Kills && self.log.is_some();
        self.typing.take().is_some() || (form && self.other.clear(cx)) || (self.tab == Tab::Rates && self.more.clear(cx)) || (self.tab == Tab::Drops && self.pricing.take().is_some())
    }
}

impl BossRunsWindow {
    pub fn new(of: Handle<BossRuns>, at: At, w: &mut Window, cx: &mut Context<Self>) -> Self {
        follow(&of, cx);
        let other = Finder::new("Something else… (search prices)", |this| &mut this.other, w, cx);
        let more = Finder::new("Add a drop to this boss…", |this| &mut this.more, w, cx);
        BossRunsWindow { of, at, focus: cx.focus_handle(), now: Arc::default(), opened: None, in_sight: false, boss: String::new(), tab: Tab::default(), typing: None, ahead: None, pricing: None, log: None, other, more, scroll: Default::default(), gems: false, kind: Kind::default() }
    }
    fn edit(&self, e: Edit) { self.of.act(Do::Edit(e)) }
    fn open(&self) -> Option<&Weighed> { self.now.bosses.get(self.now.open) }
    fn money(&self) -> Money { Money { rates: self.now.rates, poe2: self.now.poe2 } }
    /// An item with all that is known of it, for its tooltip and menu.
    fn named(&self, name: &str, variant: Option<&str>) -> Named {
        Named::new(SharedString::from(name.to_string())).kind(self.now.shop.as_ref().and_then(|s| s.kind(name)).map(|k| k.to_string())).variant(variant.map(str::to_string))
    }

    // ---- a number typed in its place ----

    fn is_typing(&self, what: &What) -> bool { self.typing.as_ref().is_some_and(|t| t.what == *what && t.boss == self.boss) }
    fn type_in(&mut self, what: What, was: String, unit: f64, w: &mut Window, cx: &mut Context<Self>) {
        self.keep(cx);
        let digits = !matches!(what, What::RunTime | What::Frags);
        let steps = if matches!(what, What::Rate(_)) { woke_ui::steps::Steps::within(0., 100.).by(0.01) } else { woke_ui::steps::Steps::price() };
        let field = cx.new(|cx| {
            let mut f = if digits { Field::number("", w, cx).steps(steps) } else { Field::new("", w, cx) };
            f.set(was.clone(), cx);
            f.select_all_text(cx);
            f
        });
        let _heard = cx.subscribe(&field, |this, _, e, cx| if matches!(e, FieldEvent::Submit | FieldEvent::Blur) { this.keep(cx) });
        w.focus(&field.focus_handle(cx), cx);
        self.typing = Some(Typing { what, boss: self.boss.clone(), was, unit, field, _heard });
        cx.notify();
    }
    /// Takes what was typed, when it's another number.
    fn keep(&mut self, cx: &mut Context<Self>) {
        let Some(t) = self.typing.take() else { return };
        cx.notify();
        // What was typed is newer than the wheel's.
        self.ahead = None;
        let text = t.field.read(cx).text().trim().to_string();
        if text == t.was { return }
        let number = times::number(&text).filter(|n| *n >= 0.);
        let boss = t.boss;
        match t.what {
            What::RunTime => if let Some(seconds) = times::parse(&text) { self.edit(Edit::RunSeconds { boss, seconds }) },
            What::Frags => if let Some(n) = times::parse_frags(&text) { self.edit(Edit::Frags(n)) },
            What::Price { drop, rolled } => if let Some(n) = number { self.edit(Edit::Price { drop, chaos: Some(n * t.unit), rolled }) },
            What::Custom(drop) => if number.is_some() || text.is_empty() { self.edit(Edit::Custom { drop, chaos: number.map(|n| n * t.unit) }) },
            What::Rate(drop) => if number.is_some() || text.is_empty() { self.edit(Edit::Rate { boss, drop, chance: number.map(|n| n.min(100.) / 100.) }) },
        }
    }
    /// The run time or the fragments, as they are or were just turned to.
    fn turned(&self, what: &What) -> f64 {
        if let Some(a) = self.ahead.as_ref().filter(|a| a.what == *what && a.boss == self.boss && a.at.elapsed() < Duration::from_secs(1)) { return a.value }
        if *what == What::Frags { per_kill(&self.now.prefs) } else { self.open().map_or(0., |w| w.worth.run_seconds) }
    }
    fn turn(&mut self, what: What, up: bool, cx: &mut Context<Self>) {
        let (now, boss) = (self.turned(&what), self.boss.clone());
        let value = if what == What::Frags { times::step_frags(now, up) } else { times::step(now, up) };
        self.edit(if what == What::Frags { Edit::Frags(value) } else { Edit::RunSeconds { boss: boss.clone(), seconds: value } });
        self.ahead = Some(Ahead { what, boss, value, at: Instant::now() });
        cx.notify();
    }

    // ---- drops and kills ----

    fn start_log(&mut self, boss: String, cx: &mut Context<Self>) {
        (self.log, self.tab) = (Some(Log { boss, drops: vec![] }), Tab::Kills);
        cx.notify();
    }
    /// It dropped, or didn't after all. A Nightmare boss gives several of one fragment: 1, 2, 3, none.
    fn dropped(&mut self, name: &str, variant: Option<&str>, cx: &mut Context<Self>) {
        let several = self.open().is_some_and(|w| w.worth.boss.tier == Tier::Nightmare);
        let Some(log) = &mut self.log else { return };
        match log.drops.iter().position(|d| d.name == name) {
            None => log.drops.push(Got { name: name.into(), variant: variant.map(Into::into), qty: 1. }),
            Some(i) if several && log.drops[i].qty < 3. => log.drops[i].qty += 1.,
            Some(i) => { log.drops.remove(i); }
        }
        cx.notify();
    }
    /// A menu at the mouse. The row has its own: the window's stays shut.
    fn menu(&self, e: &MouseDownEvent, entries: Vec<Entry>, cx: &mut Context<Self>) {
        cx.stop_propagation();
        open_menu("boss-menu", entries, e.position, &self.at.popups, cx);
    }

    fn tools(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let s = &self.now;
        let me = cx.entity().downgrade();
        let tell = |make: fn(&Self, Sort, Shown) -> Edit| { let me = me.clone(); move |sort, shown, cx: &mut gpui::App| { let _ = me.update(cx, |this, _| this.edit(make(this, sort, shown))); } };
        let (sort, tier) = (tell(|_, s, _| Edit::Sort(s)), tell(|_, _, t| Edit::Show(t)));
        let asked = s.to_look_up.iter().any(|n| s.asked.contains(n));
        let page = |set: fn(&mut Self, bool)| { let me = me.clone(); on(move |v: bool, _: &mut Window, cx: &mut gpui::App| { let _ = me.update(cx, |this, cx| { set(this, v); cx.notify() }); }) };
        let kind = { let me = me.clone(); on(move |k: Kind, _: &mut Window, cx: &mut gpui::App| { let _ = me.update(cx, |this, cx| { this.kind = k; cx.notify() }); }) };
        let kinds = [(Kind::All, "All"), (Kind::Pinnacle, "Pinnacle"), (Kind::Anomaly, "Anomaly Maps"), (Kind::League, "League"), (Kind::AnyMap, "Any Map")].map(|(k, w)| (k, w, None, GOLD_HI));
        div().flex().flex_none().flex_wrap().items_center().gap(px(6.)).p(px(8.))
            .when(s.poe2, |d| d.child(segmented("page", self.gems, &[(false, "Bosses", None, GOLD_HI), (true, "Lineage Gems", None, GOLD_HI)], page(|this, v| this.gems = v)).min_h(woke_ui::look::row_height())))
            .when(s.poe2 && self.gems, |d| d.child(segmented("kind", self.kind, &kinds, kind).min_h(woke_ui::look::row_height())))
            .when(!s.poe2, |d| d.child(segmented("tier", s.shown, &[(Shown::All, "All", None, GOLD_HI), (Shown::Uber, "Uber", None, GOLD_HI), (Shown::Pinnacle, "Normal", None, GOLD_HI), (Shown::Nightmare, "Nightmare", None, GOLD_HI)], on(move |t, _, cx| tier(Sort::Hour, t, cx))).min_h(woke_ui::look::row_height())))
            .when(!s.poe2 || !self.gems, |d| d.child(segmented("sort", s.sort, &[(Sort::Hour, "Per Hour", None, GOLD_HI), (Sort::Run, "Per Run", None, GOLD_HI), (Sort::Safe, "Safest", None, GOLD_HI)], on(move |v, _, cx| sort(v, Shown::All, cx))).min_h(woke_ui::look::row_height())))
            .when(!s.poe2, |d| {
                let skip = s.prefs.skip_thin;
                d.child(chip("skip-thin", skip, true).min_h(woke_ui::look::row_height()).child(icon('\u{f06a}', XS)).child("Skip Low Confidence").tooltip(tip("Count drops priced from a thin poe.ninja market as 0, so loot and profit are a floor. Entry costs stay as they are."))
                    .on_click(cx.listener(move |this, _, _, _| this.edit(Edit::SkipThin(!skip)))))
            })
            .when(!s.poe2 || !self.gems, |d| {
                let what = if s.poe2 { "This boss's unidentified uniques. One search every 10 seconds" } else { "This boss's unidentified uniques, and drops poe.ninja doesn't list. One search every 10 seconds" };
                d.child(chip("search-trade", asked, true).min_h(woke_ui::look::row_height()).child(icon(if asked { '\u{f110}' } else { '\u{f002}' }, XS)).child("Search Trade").tooltip(tip(what))
                        .on_click(cx.listener(|this, _, _, cx| this.look_up(cx))))
            })
    }
    /// Says so when it can't.
    fn can_look_up(&self, cx: &mut Context<Self>) -> bool {
        let can = self.now.shop.is_some() && self.now.can_check();
        if !can { cx.emit(Say::Note("No currency prices yet".into(), None)) }
        can
    }
    fn look_up(&self, cx: &mut Context<Self>) {
        if !self.can_look_up(cx) { return }
        if self.now.to_look_up.is_empty() { cx.emit(Say::Note("Nothing to look up for this boss".into(), None)) } else { self.of.act(Do::LookUp { all: false }) }
    }
}

impl Render for BossRunsWindow {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let body = div().flex().flex_col().flex_1().min_h_0();
        let Some(now) = self.of.state() else { return body };
        // The icon over the game opened it.
        if self.opened.replace(now.opened).is_some_and(|n| n != now.opened) { (self.tab, self.gems) = (Tab::Drops, false) }
        // Made anew after a fault, it doesn't know of this window.
        if self.in_sight && !now.looked_at { self.of.act(Do::Open(true)) }
        self.now = now;
        // Its form goes with the boss it's for.
        let boss = self.open().map_or(String::new(), |w| w.worth.boss.id.clone());
        if self.boss != boss { self.keep(cx); self.scroll[1].set_offset(Default::default()); self.log = self.log.take().filter(|l| l.boss == boss); (self.boss, self.pricing) = (boss, None) }
        let waits = self.now.prices_at.is_none();
        body.child(self.tools(cx))
            .when(waits, |d| d.child(div().flex().flex_none().items_center().gap(px(8.)).px(PAD).py(px(6.)).body(SM).border_1().border_color(LINE).bg(ca(0, 0.55)).child(icon('\u{f05a}', XS).text_color(INFO)).child("Waiting for poe.ninja prices.")))
            .when(self.now.no_table, |d| d.child(woke_ui::parts::bits::empty("Couldn't read the bosses: restart the app")))
            .when(self.now.poe2 && self.gems, |d| d.child(self.lineage(cx)))
            .when(!self.now.poe2 || !self.gems, |d| d.child(div().flex().flex_1().min_h_0().border_t_1().border_color(LINE)
                .child(self.list(waits, cx))
                .children((!self.now.bosses.is_empty()).then(|| self.detail(w, cx)))))
    }
}
