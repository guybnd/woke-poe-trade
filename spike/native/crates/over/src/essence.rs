//! The card beside an essence monolith while it's scanned, and the pins on
//! every monolith after one read of the screen.
use crate::look::*;
use crate::prices::Prices;
use crate::rules::essence::{Rated, Verdict, parse, rate};
use crate::{Over, Sources};
use gpui::{AnyElement, Context, Div, Pixels, Rgba, Stateful, Task, div, prelude::*, px, relative};
use serde_json::{Value, json};
use std::time::Duration;
use woke_net::prices::units::Rates;
use woke_ui::theme::*;
use woke_ui::widgets::{picture, picture_or};

pub const KIND: &str = "woke-essence-scan";
const PINS_STAY: Duration = Duration::from_secs(10);

/// What was read at a place, given in shares of the game's picture.
struct Label { lines: Vec<String>, at: (f32, f32), rated: Rated }
#[derive(Default)]
pub(crate) struct Essence { running: bool, now: Option<Label>, pins: Vec<Label>, ending: Option<Task<()>>, /** Pins are read anew: the window stays, empty. */ again: bool, /** Every label is being read, at the player's key. */ asked: bool }

/// What the page's settings say of it.
struct Rules { flags: Vec<String>, alert: f64 }
fn rules(s: &Sources) -> Rules {
    let set = s.settings.borrow();
    let w = set.widget(KIND);
    let flags = w["flagTypes"].as_array().map(|f| f.iter().filter_map(|t| t.as_str().map(str::to_owned)).collect());
    Rules { flags: flags.unwrap_or_else(|| crate::rules::essence::MEDS.map(str::to_owned).to_vec()), alert: w["valueAlertChaos"].as_f64().unwrap_or(50.) }
}
fn label(v: &Value, flags: &[String], prices: &Prices) -> Option<Label> {
    let lines: Vec<String> = v["lines"].as_array()?.iter().filter_map(|l| l.as_str().map(str::to_owned)).collect();
    let rated = rate(&parse(&lines)?, flags, &|n| prices.essence(n), prices.vaal());
    Some(Label { lines, at: (v["at"]["x"].as_f64()? as f32, v["at"]["y"].as_f64()? as f32), rated })
}

impl Essence {
    pub fn any(&self) -> bool { self.now.is_some() || !self.pins.is_empty() || self.again }
    pub fn clear(&mut self) { (self.now, self.pins, self.ending, self.again, self.asked) = (None, vec![], None, false, false) }
    /// The scan's event, as the page gets it. True: something changed.
    pub fn heard(&mut self, d: &Value, s: &Sources, prices: &Prices) -> bool {
        let had = self.now.is_some();
        match d["type"].as_str() {
            Some("state") => {
                self.running = d["running"] == true;
                if !self.running { self.now = None }
            }
            Some("clear") => self.now = None,
            // One that comes late, after the stop, isn't drawn.
            Some("reading") => { self.now = label(&d["reading"], &rules(s).flags, prices).filter(|_| self.running); return had || self.now.is_some() }
            _ => {}
        }
        had && self.now.is_none()
    }
    /// The answer of one read of the screen.
    pub fn pin(&mut self, answer: &Value, s: &Sources, prices: &Prices, cx: &mut Context<Over>) {
        let flags = rules(s).flags;
        (self.again, self.asked) = (false, false);
        self.pins = answer["labels"].as_array().map_or(&[][..], |l| l).iter().filter_map(|l| label(l, &flags, prices)).collect();
        self.ending = (!self.pins.is_empty()).then(|| cx.spawn(async move |this, cx| {
            cx.background_executor().timer(PINS_STAY).await;
            let _ = this.update(cx, |o, cx| { o.essence.pins.clear(); o.changed(cx) });
        }));
    }
    /// A read at the player's key. The old pins stay while the screen is the one they were read off.
    pub fn ask(&mut self) { self.asked = true }
    /// The reader needs the marks gone. Pins about to be read anew don't come back after it.
    pub fn unpin(&mut self) { if self.asked && !self.pins.is_empty() { self.again = true; (self.pins, self.ending) = (vec![], None) } }
    pub fn not_read(&mut self) { (self.again, self.asked) = (false, false) }
    /// The prices came after the reading.
    pub fn rate_again(&mut self, s: &Sources, prices: &Prices) {
        let flags = rules(s).flags;
        for l in self.now.iter_mut().chain(&mut self.pins) {
            if let Some(m) = parse(&l.lines) { l.rated = rate(&m, &flags, &|n| prices.essence(n), prices.vaal()) }
        }
    }
    /// For a test.
    pub fn says(&self) -> Value {
        let one = |l: &Label| {
            let r = &l.rated;
            let rows: Vec<Value> = r.rows.iter().map(|x| json!([x.essence.name, x.chaos, x.flagged])).collect();
            json!({ "at": [l.at.0, l.at.1], "verdict": r.verdict, "total": r.total_chaos, "rows": rows })
        };
        json!({ "card": self.now.as_ref().map(one), "pins": self.pins.iter().map(one).collect::<Vec<_>>() })
    }
    pub fn draw(&self, s: &Sources, prices: &Prices, rates: &Rates, places: &Places, tips: Tips) -> Vec<AnyElement> {
        let d = Draw { s, rates, places, tips };
        self.now.iter().map(|l| d.card(l, rules(s).alert, prices.has_essences())).chain(self.pins.iter().enumerate().map(|(i, l)| d.pin(i, l))).collect()
    }
}

/// What to do with a monolith: a game icon and a coloured word, and what it means. The lists show the same.
pub fn verdict(v: Verdict, vaal_orb: AnyElement) -> (Div, &'static str) {
    let (word, sign, why) = match v {
        Verdict::Corrupt => ("Corrupt", vaal_orb, "Worth corrupting: it holds an essence you flag"),
        Verdict::Open => ("Open", picture("essence.png", 16.), "Open it as it is: nothing flagged to corrupt"),
        Verdict::Done => ("Done", icon('\u{f00c}', px(11.2)).size(px(16.)).flex().items_center().justify_center().into_any_element(), "Already corrupted"),
    };
    (div().flex().flex_none().items_center().gap(px(4.)).min_w(px(68.)).text_color(colour(v)).child(sign).child(heavy(word)), why)
}

struct Draw<'a> { s: &'a Sources, rates: &'a Rates, places: &'a Places, tips: Tips<'a> }
fn colour(v: Verdict) -> Rgba { match v { Verdict::Corrupt => CORRUPT, Verdict::Open => UP, Verdict::Done => FAINT } }

fn best_case(complete: bool) -> String {
    let rough = if complete { "" } else { " Some prices are missing, so this is a rough figure." };
    format!("Best case: every essence goes up a tier, or one Misery, Envy, Dread or Scorn becomes the priciest corruption-only essence. The odds aren't published, so this is what it can reach, not what to expect.{rough}")
}

impl Draw<'_> {
    fn price(&self, chaos: Option<f64>, size: Pixels) -> Div {
        let shown = price(self.rates, chaos, size, false);
        if chaos.is_some() { shown } else { div().flex_none().child(self.tips.words(shown, "no-price", "No poe.ninja price yet")) }
    }
    fn art(&self, name: &str) -> AnyElement {
        match (self.s.icon)(name) {
            Some(url) => picture_or(&url, 16., || icon('\u{f0c3}', px(12.)).size(px(16.)).flex().items_center().justify_center().text_color(DIM).into_any_element()),
            None => div().size(px(16.)).flex_none().into_any_element(),
        }
    }
    fn total(&self, r: &Rated) -> Div { self.price(Some(r.total_chaos).filter(|t| *t != 0.), MD) }

    fn verdict(&self, v: Verdict) -> Stateful<Div> {
        let (tag, why) = verdict(v, self.art("Vaal Orb"));
        self.tips.words(tag, "verdict", why)
    }

    fn card(&self, l: &Label, alert: f64, priced: bool) -> AnyElement {
        let r = &l.rated;
        let big = alert > 0. && r.total_chaos >= alert;
        let row = |i: usize, size: Pixels| div().id(("essence", i)).flex().justify_between().items_center().gap(px(8.)).h(high(size)).text_size(size);
        let head = div().flex().items_center().gap(px(8.)).h(high(MD)).child(self.verdict(r.verdict))
            .child(div().flex_1().text_size(px(12.)).line_height(px(16.)).text_color(DIM).children((big && r.verdict == Verdict::Open).then_some("worth opening")))
            .child(self.total(r).text_color(ACCENT).semibold());
        let rows = r.rows.iter().enumerate().map(|(i, x)| row(i, MD)
            .child(self.tips.item(div().when(x.flagged, |d| d.text_color(CORRUPT).semibold()).child(x.essence.short()), "name", &x.essence.name))
            .child(self.price(x.chaos, MD).when(!x.flagged, |d| d.text_color(DIM))));
        let faint = |t: &'static str| div().text_color(FAINT).child(t);
        let strip = r.estimate.as_ref().map(|e| self.tips.words(div().flex().items_center().gap(px(5.)).py(px(3.)).mt(px(2.)).border_t_1().border_color(LINE_SOFT).h(high(SM) + px(7.)).text_size(SM)
            .child(faint("now")).child(self.price(Some(e.now), SM)).child(faint("→")).child(self.art("Vaal Orb")).child(faint("best")).child(self.price(Some(e.best), SM))
            .child(signed(self.rates, e.best_gain, SM, false).ml_auto().text_color(if e.best_gain >= 0. { UP } else { DOWN })), "strip", best_case(e.complete)));
        let specials = r.specials.iter().enumerate().map(|(i, x)| row(100 + i, SM)
            .child(div().flex().items_center().gap(px(4.))
                .child(self.tips.words(div().flex().items_center().gap(px(4.)).child(self.art("Vaal Orb")).child(faint("→")), "vaal", "What a Vaal Orb can turn a flagged essence into"))
                .child(self.tips.item(div().flex().items_center().gap(px(4.)).text_color(CORRUPT).semibold().child(self.art(&x.name)).child(x.name.trim_start_matches("Essence of ").to_owned()), "name", &x.name)))
            .child(self.price(x.chaos, SM)));
        let top = relative((l.at.1 - 0.18).max(0.02));
        panel().id("essence-card").absolute().top(top).map(|d| if l.at.0 < 0.75 { d.left(relative(l.at.0 + 0.06)) } else { d.right(relative(1. - l.at.0 + 0.06)) })
            .min_w(px(240.)).flex().flex_col().gap(px(2.)).px(px(9.)).py(px(7.))
            .when(r.verdict == Verdict::Corrupt, |d| d.border_color(faded(CORRUPT, 0.7))).when(big, |d| d.border_color(faded(UP, 0.6)))
            .child(head).children(rows).children(strip).children(specials)
            .children((!priced).then(|| div().h(high(XS)).text_size(XS).text_color(FAINT).child("Waiting for poe.ninja prices.")))
            .child(self.places.note())
            .into_any_element()
    }

    /// Centred over its label, its foot a little above it.
    fn pin(&self, i: usize, l: &Label) -> AnyElement {
        const WIDE: f32 = 600.;
        let r = &l.rated;
        let tall = high(MD) + px(8.);
        let gain = r.estimate.as_ref().filter(|e| e.best_gain > 0.)
            .map(|e| self.tips.words(div().flex().items_center().gap(px(3.)).ml_auto().child(self.art("Vaal Orb")).child(signed(self.rates, e.best_gain, SM, false).text_color(UP)), "gain", "Best case after a Vaal Orb; the odds aren't published"));
        div().id(("essence-pin", i)).absolute().left(relative(l.at.0)).top(relative(l.at.1)).ml(px(-WIDE / 2.)).mt(tall * -1.4).w(px(WIDE)).flex().justify_center()
            .child(panel().flex().flex_none().items_center().gap(px(6.)).px(px(6.)).py(px(3.)).when(r.verdict == Verdict::Corrupt, |d| d.border_color(faded(CORRUPT, 0.7)))
                .child(self.verdict(r.verdict)).child(self.total(r)).children(gain).child(self.places.note()))
            .into_any_element()
    }
}
