//! Expedition over the game (PoE 2): the gilded runes to take, what each row
//! pays, and how good the island rumours are. Its reading is kept, and what is
//! drawn of it worked out again when the prices or the player's list change.
use crate::look::*;
use crate::rules::essence2::{self, Counted, Essence, Rated, Tier, Verdict};
use crate::rules::rumour::{self, Rumour};
use crate::rules::rune::{self, FoundRow, Mark, Place, Reward, Row, Rules, SAME, Table};
use crate::{Over, OverEvent, Sources};
use gpui::{AnyElement, Context, Div, Pixels, Rgba, Size, div, prelude::*, px, relative};
use serde::Deserialize;
use serde_json::{Value, json};
use std::sync::Arc;
use woke_net::boss2::{self, Chance, Fight};
use woke_net::prices::book::Query;
use woke_net::prices::units::Rates;
use woke_net::prices::variable::is_variable;
use woke_ui::theme::*;
use woke_ui::widgets::{picture, picture_or};

pub const KIND: &str = "woke-runeshape-scan";
const TABLE: &str = "runeshape-combinations.json";

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
enum Found { Combos { rows: Vec<FoundRow> }, Rumours { body: Place, lines: Vec<Line> }, Map { title: String, rect: Place, mods: Option<Place> }, Essences { labels: Vec<Label> }, /** A passive that lets you pick one. */ Options { lines: Vec<Line> } }
#[derive(Deserialize)]
struct Line { text: String, rect: Place }
/// An imprisoned monster's.
#[derive(Deserialize)]
struct Label { lines: Vec<Line>, at: Middle }
#[derive(Clone, Copy, Deserialize)]
struct Middle { x: f64 }

/// What there is to draw of it.
enum Seen {
    Combos { rows: Vec<(Row, Place, Option<(Reward, Option<f64>)>)>, best: Option<f64>, priced: bool },
    Rumours { right: f64, lines: Vec<(Place, Option<&'static Rumour>)>, best: Option<usize> },
    Map { title: String, rect: Place, mods: Option<Place>, rumour: Option<&'static Rumour> },
    /// A boss's map: its drops, the dearest first.
    Boss { fight: &'static Fight, rect: Place, mods: Option<Place>, rumour: Option<&'static Rumour>, drops: Vec<Drop> },
    Essences(Vec<Monster>),
    Options(Vec<Choice>),
}
/// An option that names essences: each with its price, and whether no other of its tier there sells for more.
struct Choice { rect: Place, held: Vec<(Essence, Option<f64>, bool)> }
struct Monster { held: Vec<(String, Place)>, rated: Rated, /** Its middle and its foot. */ at: (f64, f64) }
#[derive(Default)]
pub(crate) struct Expedition { running: bool, /** A single look. */ once: bool, found: Option<Found>, seen: Option<Seen>, table: Arc<Table>, /** The list before it was cleared. */ before: Option<Vec<String>> }

impl Expedition {
    pub fn any(&self) -> bool { self.running && self.seen.is_some() }
    pub fn clear(&mut self) { (self.found, self.seen, self.before) = (None, None, None) }
    /// The scan's event, as the page gets it. True: something changed.
    pub fn heard(&mut self, d: &Value, s: &Sources) -> bool {
        let had = self.any();
        match d["type"].as_str() {
            Some("state") => { (self.running, self.once) = (d["running"] == true, d["once"] == true); if !self.running { (self.found, self.seen) = (None, None) } }
            Some("clear") => (self.found, self.seen) = (None, None),
            Some("reading") => { self.found = serde_json::from_value(d["reading"]["data"].clone()).ok(); self.work_out(s); return had || self.any() }
            _ => {}
        }
        had && !self.any()
    }
    /// A single look found a map there is nothing to say about: it may end.
    pub fn is_idle(&self) -> bool { self.running && self.once && self.seen.is_none() && matches!(self.found, Some(Found::Map { mods: None, .. })) }
    pub fn table(&mut self, table: Table) { self.table = Arc::new(table) }

    /// From the reading, with the prices, the list and the settings of now.
    pub fn work_out(&mut self, s: &Sources) {
        let settings = s.settings.borrow();
        let w = settings.widget(KIND);
        // Both are on unless switched off.
        let (priced, rumours) = (w["showPrices"] != false, w["showRumours"] != false);
        self.seen = match &self.found {
            Some(Found::Combos { rows }) => {
                let book = (s.book)();
                let each = |name: &str| { let b = book.as_ref()?; if name == "Chaos Orb" && b.updated_at.is_some() { Some(1.) } else { b.find(&Query::item(name)).map(|f| f.row.chaos) } };
                let rows: Vec<_> = rune::score(rows, &self.table, &Rules::of(w)).into_iter().zip(rows).map(|(r, f)| {
                    (r, f.text_rect, self.table.reward(&f.text).map(|r| { let p = each(&r.name).map(|p| p * r.quantity as f64); (r, p) }))
                }).collect();
                let best = rune::best_price(rows.iter().map(|r| r.2.as_ref()?.1));
                Some(Seen::Combos { rows, best, priced })
            }
            Some(Found::Rumours { body, lines }) if rumours => {
                let (rated, best) = rumour::rate(lines.iter().map(|l| l.text.as_str()));
                Some(Seen::Rumours { right: 1. - body.x + 0.006, lines: lines.iter().map(|l| l.rect).zip(rated).collect(), best })
            }
            Some(Found::Essences { labels }) if w[ESSENCES] != false => {
                let book = (s.book)();
                let price = |name: &str| book.as_ref()?.find(&Query::item(name)).map(|f| essence2::Traded { chaos: f.row.chaos, vol: f.row.vol });
                // Within an Exalted Orb it's neither.
                let even = book.as_ref().and_then(|b| b.exalt).unwrap_or(0.);
                let all: Vec<Monster> = labels.iter().filter_map(|l| {
                    let (held, at): (Vec<_>, Vec<_>) = l.lines.iter().filter_map(|l| Some((essence2::match_line(&l.text)?, l.rect))).unzip();
                    if held.is_empty() { return None }
                    let rated = essence2::rate(&held, l.lines.iter().any(|l| essence2::says_corrupted(&l.text)), &price, even);
                    let foot = |all: &mut dyn Iterator<Item = &Place>| all.map(|r| r.y + r.height).fold(0., f64::max);
                    // Clear of the grey sentence that ends a label, which isn't read.
                    let foot = foot(&mut at.iter()).max(foot(&mut l.lines.iter().map(|l| &l.rect)) - 0.038) + 0.047;
                    Some(Monster { held: held.into_iter().map(|e| e.name).zip(at).collect(), rated, at: (l.at.x, foot) })
                }).collect();
                (!all.is_empty()).then_some(Seen::Essences(all))
            }
            Some(Found::Options { lines }) if w[ESSENCES] != false => {
                let book = (s.book)();
                let mut all: Vec<Choice> = lines.iter().map(|l| Choice { rect: l.rect, held: essence2::match_option(&l.text).into_iter().map(|e| { let p = book.as_ref().and_then(|b| b.find(&Query::item(&e.name))).map(|f| f.row.chaos); (e, p, false) }).collect() }).filter(|c| !c.held.is_empty()).collect();
                for tier in [Tier::Greater, Tier::Perfect] {
                    let best = all.iter().flat_map(|c| &c.held).filter(|h| h.0.tier == tier).filter_map(|h| h.1).fold(0., f64::max);
                    for h in all.iter_mut().flat_map(|c| &mut c.held).filter(|h| h.0.tier == tier) { h.2 = h.1.is_some_and(|p| p >= best) }
                }
                (!all.is_empty()).then_some(Seen::Options(all))
            }
            Some(Found::Map { title, rect, mods }) if w[BOSSES] != false && let Some(fight) = rumour::boss_of(title) => {
                let book = (s.book)();
                let mut drops: Vec<_> = fight.all_drops().map(|(name, chance)| {
                    // None: its roll doesn't set its worth.
                    let unid = is_variable(name, true).then(|| (s.unid)(name));
                    Drop { name, chance, chaos: book.as_ref().and_then(|b| boss2::drop_price(b, name, |_| unid.flatten().map(|u| u.0))), unid: unid.map(|u| u.is_some_and(|u| u.1)) }
                }).collect();
                // Those with no price by how often they drop.
                let worth = |d: &Drop| (d.chaos.unwrap_or(-1.), d.chance.share().unwrap_or(-1.));
                drops.sort_by(|a, b| { let (a, b) = (worth(a), worth(b)); b.0.total_cmp(&a.0).then(b.1.total_cmp(&a.1)) });
                Some(Seen::Boss { fight, rect: *rect, mods: *mods, rumour: rumour::of_map(title).filter(|_| rumours), drops })
            }
            // One with no mods is no island with a rumour.
            Some(Found::Map { title, rect, mods }) if rumours && mods.is_some() => Some(Seen::Map { title: title.clone(), rect: *rect, mods: *mods, rumour: rumour::of_map(title) }),
            _ => None,
        };
    }

    /// The gilded rune at a point: on its cell, or just beside it.
    fn key_at(&self, x: f64, y: f64) -> Option<String> {
        let Some(Seen::Combos { rows, .. }) = &self.seen else { return None };
        let off = |r: &Place| ((x - r.x - r.width / 2.) / r.width).hypot((y - r.y - r.height / 2.) / r.height);
        rows.iter().flat_map(|r| &r.0.keys).map(|k| (off(&k.rect), k)).filter(|k| k.0 < 0.75).min_by(|a, b| a.0.total_cmp(&b.0)).map(|k| k.1.carry_id.clone())
    }

    /// For a test.
    pub fn says(&self) -> Value {
        match self.seen.as_ref().filter(|_| self.running) {
            None => Value::Null,
            Some(Seen::Combos { rows, best, .. }) => {
                let rows: Vec<Value> = rows.iter().map(|(row, _, pays)| {
                    let keys: Vec<Value> = row.keys.iter().map(|k| json!({ "says": k.says(), "mark": k.mark, "top": k.top_pick, "at": [k.rect.x + k.rect.width / 2., k.rect.y + k.rect.height / 2.] })).collect();
                    json!({ "pays": pays.as_ref().map(|p| &p.0), "chaos": pays.as_ref().and_then(|p| p.1), "keys": keys })
                }).collect();
                json!({ "rows": rows, "best": best })
            }
            Some(Seen::Rumours { lines, best, .. }) => json!({ "rumours": lines.iter().map(|(_, r)| r.map(|r| [&r.name, &r.map, &r.rating])).collect::<Vec<_>>(), "best": best }),
            Some(Seen::Essences(all)) => json!({ "essences": all.iter().map(|m| json!({ "held": m.held.iter().map(|h| &h.0).collect::<Vec<_>>(), "prices": m.rated.rows.iter().map(|r| r.map(|c| c.chaos)).collect::<Vec<_>>(), "total": m.rated.total, "verdict": m.rated.verdict, "gain": m.rated.gain })).collect::<Vec<_>>() }),
            Some(Seen::Options(all)) => json!({ "options": all.iter().map(|c| c.held.iter().map(|h| json!([h.0.name, h.1, h.2])).collect::<Vec<_>>()).collect::<Vec<_>>() }),
            Some(Seen::Boss { fight, rumour, drops, .. }) => json!({ "boss": fight.name, "rating": rumour.map(|r| &r.rating), "drops": drops.iter().map(|d| json!([d.name, d.chance.text(fight.about), d.chaos])).collect::<Vec<_>>() }),
            Some(Seen::Map { title, rumour, .. }) => json!({ "map": title, "rumour": rumour.map(|r| [&r.name, &r.map, &r.rating]) }),
        }
    }
    pub fn draw(&self, s: &Sources, rates: &Rates, all: Size<Pixels>, places: &Places, tips: Tips) -> Vec<AnyElement> {
        let poe2 = s.settings.borrow().poe2();
        match &self.seen {
            _ if !self.running => vec![],
            None => vec![],
            Some(Seen::Combos { rows, best, priced }) => {
                // One column of prices, right of the widest row.
                let column = rows.iter().map(|r| r.1.x + r.1.width).fold(0., f64::max);
                let is_best = |p: &Option<f64>| best.zip(*p).is_some_and(|(b, p)| p >= b * SAME);
                rows.iter().enumerate().flat_map(|(i, (row, text, pays))| {
                    let chip = pays.as_ref().filter(|_| *priced).map(|(reward, p)| {
                        let lit = is_best(p);
                        beside(column, text.y + text.height / 2.).pl(px(8.)).child(
                            tips.item(div().relative().flex().flex_none().items_center().gap(px(4.)).px(px(8.)).py(px(2.)).h(high(LG) + px(if lit { 8. } else { 6. })).rounded(px(2.)).bg(ca(0x0c0a08, 0.92)).text_color(FG)
                                .map(|d| if lit { d.border_2().border_color(UP).text_color(UP).children(glow(UP, 0.55, 8., 1., 2., 2.)) } else { d.border_1().border_color(LINE_STRONG) })
                                .children(lit.then(|| icon('\u{f062}', LG)))
                                .child(price(rates, *p, LG, poe2).semibold())
                                .child(places.note_with(if lit { 9. } else { 1. }, if lit { 9. } else { 1. })), ("over-price", i), &reward.name)).into_any_element()
                    });
                    let around = (*priced && pays.as_ref().is_some_and(|p| is_best(&p.1))).then(|| at(text).border_2().border_color(UP).rounded(px(2.)).children(glow(UP, 0.45, 8., 1., 2., 2.)).child(places.note_with(9., 9.)).into_any_element());
                    row.keys.iter().enumerate().map(move |(n, k)| mark(k, places, tips, ("over-rune", i * 100 + n))).chain(around).chain(chip).collect::<Vec<_>>()
                }).collect()
            }
            Some(Seen::Essences(all)) => all.iter().enumerate().flat_map(|(i, m)| m.draw(i, s, rates, places, tips)).collect(),
            Some(Seen::Options(held)) => options(held, s, rates, all.width, places, tips),
            Some(Seen::Rumours { right, lines, best }) => lines.iter().enumerate().map(|(i, (at, r))| {
                div().absolute().right(relative(*right as f32)).top(relative((at.y + at.height / 2.) as f32)).h_0().flex().items_center().child(match r {
                    Some(r) => rated(false).child(div().flex_none().text_color(MAP).child(r.map.as_str())).child(tips.words(mods(r), ("over-mods", i), r.mods.clone())).child(tier(&r.rating, *best == Some(i), false, tips, i)),
                    None => rated(false).child(div().text_color(FAINT).child("Can't read this one")),
                }.child(places.note())).into_any_element()
            }).collect(),
            Some(Seen::Boss { fight, rect, mods, rumour, drops }) => vec![boss(fight, rect, mods.as_ref(), *rumour, drops, s, rates, all, places, tips)],
            Some(Seen::Map { title, rect, mods: under, rumour }) => {
                let said = match rumour {
                    Some(r) => rated(true).child(div().flex_none().text_color(MAP).child(r.name.as_str())).child(tips.words(mods(r), "over-mods", r.mods.clone())).child(tier(&r.rating, false, true, tips, 0)),
                    None => rated(true).child(div().flex_none().text_color(MAP).child(title.clone())).child(div().text_color(FAINT).child("not rated")),
                }.child(places.note());
                let right = |p: &Place| p.x + p.width;
                vec![match under {
                    // Beside the tooltip, clear of the mouse on the island above it.
                    Some(m) => beside(right(rect).max(right(m)), rect.y + rect.height / 2.).pl(all.height * 0.04).child(said),
                    None => div().absolute().left(relative((rect.x + rect.width / 2.) as f32)).bottom(relative((1. - rect.y) as f32)).pb(px(8.)).w_0().flex().justify_center().child(said),
                }.into_any_element()]
            }
        }
    }
}

/// The settings that leave essences and bosses out.
const ESSENCES: &str = "showEssences";
const BOSSES: &str = "showBosses";

/// `unid`: shown at what unidentified copies sell for, and whether that price is old.
struct Drop { name: &'static str, chance: Chance, chaos: Option<f64>, unid: Option<bool> }

/// Beside a boss's map: who is there and what it drops.
#[allow(clippy::too_many_arguments)]
fn boss(f: &'static Fight, title: &Place, mods: Option<&Place>, rumour: Option<&'static Rumour>, drops: &[Drop], s: &Sources, rates: &Rates, all: Size<Pixels>, places: &Places, tips: Tips) -> AnyElement {
    let (wide, high_up) = (all.width.as_f32(), all.height.as_f32());
    let line = high(LG) + px(4.);
    let (width, tall) = (high(LG).as_f32() * if drops.iter().any(|d| d.unid.is_some()) { 21. } else { 16.5 }, line.as_f32() * drops.len() as f32 + high(XL).as_f32() + 24.);
    // The tooltip's own frame: a part of the window's height, or as wide as its mods.
    let half = (high_up * 0.215).max(mods.map_or(0., |m| m.width as f32 * wide / 2. + high_up * 0.04));
    let middle = (title.x + title.width / 2.) as f32 * wide;
    let left = if middle + half + width <= wide { middle + half } else { (middle - half - width).max(0.) };
    let top = (title.y as f32 * high_up - 8.).min(high_up - tall - 8.).max(0.);
    let rows = drops.iter().enumerate().map(|(i, Drop { name, chance, chaos, unid })| {
        let item = tips.item(div().flex().flex_1().min_w_0().items_center().gap(px(6.))
            .child(div().flex().flex_none().size(px(20.)).items_center().justify_center().children((s.icon)(name).map(|url| picture_or(&url, 20., || div().into_any_element()))))
            .child(div().min_w_0().truncate().text_color(FG).child(*name))
            .when(unid.is_some(), |d| d.child(div().flex_none().body(MD).text_color(MOD_CORRUPTED).child("Unidentified")))
            .children((*unid == Some(true) && chaos.is_some()).then(|| div().flex_none().body(MD).text_color(WARN).child("Old"))), ("over-drop", i), name);
        div().flex().items_center().h(line).gap(px(10.)).child(item)
            .child(tips.words(div().flex_none().num(LG).text_color(DIM).child(chance.text(f.about)), ("over-chance", i), f.drop_basis(name)))
            .child(price(rates, *chaos, LG, true).min_w(px(58.)).justify_end())
    });
    div().absolute().left(px(left)).top(px(top)).w(px(width)).flex().flex_col().px(px(10.)).py(px(6.)).rounded(px(2.)).bg(PANEL).border_1().border_color(LINE_STRONG).shadow(panel_shadow()).text_color(FG).body(LG)
        .child(div().flex().items_center().justify_between().gap(px(10.)).pb(px(4.)).child(div().min_w_0().truncate().body(XL).text_color(GOLD).child(f.name.as_str())).children(rumour.map(|r| tier(&r.rating, false, false, tips, 0))))
        .children(rows).child(places.note()).into_any_element()
}

fn chip() -> Div { div().relative().flex().flex_none().items_center().gap(px(4.)).px(px(8.)).py(px(2.)).h(high(LG) + px(6.)).rounded(px(2.)).bg(ca(0x0c0a08, 0.92)).border_1().border_color(LINE_STRONG).text_color(FG) }

/// Beside each option its essences' prices, in its order and below each other; the dearest of each tier in green.
fn options(all: &[Choice], s: &Sources, rates: &Rates, wide: Pixels, places: &Places, tips: Tips) -> Vec<AnyElement> {
    /// As wide as four prices get, with the room before them.
    const FOUR: f32 = 400.;
    let left = all.iter().map(|c| c.rect.x).fold(1., f64::min);
    let right = all.iter().map(|c| c.rect.x + c.rect.width).fold(0., f64::max);
    all.iter().enumerate().map(|(i, c)| {
        let middle = c.rect.y + c.rect.height / 2.;
        // Clear of the passive's own frame; left of its numbers when the screen ends right of it.
        let place = if right as f32 * wide.as_f32() + FOUR < wide.as_f32() { beside(right, middle).pl(px(20.)) } else { div().absolute().right(relative((1. - left) as f32)).top(relative(middle as f32)).h_0().flex().items_center().pr(relative(0.04)) };
        let held = c.held.iter().enumerate().map(|(n, (e, p, best))| tips.item(div().flex().flex_none().items_center().gap(px(5.)).when(n + 1 < c.held.len(), |d| d.min_w(px(84.))).when(*best, |d| d.text_color(UP))
            .children((s.icon)(&e.name).map(|url| picture_or(&url, 20., || div().into_any_element()))).child(price(rates, *p, LG, true).semibold()), ("over-option", i * 10 + n), &e.name));
        place.child(chip().children(held).child(places.note_with(1., 1.))).into_any_element()
    }).collect()
}

impl Monster {
    /// A price beside each essence, and the word with the total under the label.
    fn draw(&self, n: usize, s: &Sources, rates: &Rates, places: &Places, tips: Tips) -> Vec<AnyElement> {
        let left = self.held.iter().map(|h| h.1.x).fold(1., f64::min);
        let right = self.held.iter().map(|h| h.1.x + h.1.width).fold(0., f64::max);
        let prices = self.held.iter().zip(&self.rated.rows).enumerate().map(|(i, ((name, at), row))| {
            let id = n * 100 + i;
            let few = row.and_then(|r: Counted| r.said).map(|said| tips.words(div().flex_none().text_color(DIM).child("!"), ("over-few", id),
                format!("poe.ninja: {}, on fewer trades than the Greater one. It counts at the Greater's price.", rates.price(said))));
            let price = tips.item(div().flex_none().child(price(rates, row.map(|r| r.chaos), LG, true).semibold()), ("over-essence", id), name);
            let middle = at.y + at.height / 2.;
            // Left of the label when the screen ends right of it.
            let place = if right < 0.92 { beside(right, middle).pl(px(8.)) } else { div().absolute().right(relative((1. - left) as f32)).top(relative(middle as f32)).h_0().flex().items_center().pr(px(8.)) };
            place.child(chip().child(price).children(few).child(places.note_with(1., 1.))).into_any_element()
        });
        let total = self.rated.total.map(|t| tips.words(div().flex_none().child(price(rates, Some(t), LG, true).semibold()), ("over-total", n), if self.rated.rows.iter().all(Option::is_some) { "What they sell for together, from poe.ninja" } else { "What they sell for together, from poe.ninja. One or more has no price there" }));
        let word = self.rated.verdict.map(|v| {
            let (word, colour, art, why) = said(v, s);
            tips.words(div().flex().flex_none().items_center().gap(px(4.)).text_color(colour).children(art).child(heavy(word)), ("over-vaal", n), why)
        });
        let none = (total.is_none() && word.is_none()).then(|| div().text_color(FAINT).child("No prices yet"));
        let foot = div().absolute().left(relative(self.at.0 as f32)).top(relative(self.at.1 as f32)).w_0().flex().justify_center()
            .child(chip().gap(px(8.)).when(self.rated.verdict == Some(Verdict::Vaal), |d| d.border_color(faded(CORRUPT, 0.7))).children(word).children(total).children(none).child(places.note_with(1., 1.)));
        prices.chain([foot.into_any_element()]).collect()
    }
}
fn said(v: Verdict, s: &Sources) -> (&'static str, Rgba, Option<AnyElement>, &'static str) {
    match v {
        Verdict::Vaal => ("Vaal", CORRUPT, (s.icon)("Vaal Orb").map(|url| picture_or(&url, 16., || div().into_any_element())), "A Vaal Orb pays here on average: 1% turn a Greater one into Horror, Hysteria, Delirium or Insanity. Odds as players counted them."),
        Verdict::Open => ("Open", UP, Some(picture("essence.png", 16.)), "Open it as it is: on average a Vaal Orb loses here. Odds as players counted them."),
        Verdict::Even => ("Even", FG, None, "On average a Vaal Orb changes less than an Exalted Orb here. Odds as players counted them."),
        Verdict::Done => ("Done", FAINT, None, "Already corrupted"),
    }
}

const MAP: Rgba = c(0xe8d3a0);

fn at(r: &Place) -> Div { div().absolute().left(relative(r.x as f32)).top(relative(r.y as f32)).w(relative(r.width as f32)).h(relative(r.height as f32)) }
/// Starts at a point, centred on its height.
fn beside(x: f64, y: f64) -> Div { div().absolute().left(relative(x as f32)).top(relative(y as f32)).h_0().flex().items_center() }

fn mark(k: &rune::Key, places: &Places, tips: Tips, id: (&'static str, usize)) -> AnyElement {
    let round = |size: f32, off: f32| div().absolute().top(px(off)).right(px(off)).size(px(size)).rounded_full().flex().items_center().justify_center();
    tips.words(at(&k.rect).rounded(px(2.)), id, k.says()).map(|d| match k.mark {
        // Dimmed, with a slash from corner to corner.
        Mark::Carried => d.child(div().absolute().inset_0().overflow_hidden().rounded(px(2.)).bg(ca(0x050404, 0.62)).child(slash(BAD_FG)))
            .child(ring(1., 1., BAD_LINE, 2.)),
        Mark::Valuable => d.children(glow(GOLD_HI, 0.55, 10., 2., 2., 0.)).child(ring(3., 3., ca(0x0a0806, 0.85), 2.)).child(ring(2., 2., GOLD_HI, 2.)),
        Mark::New => d.child(div().absolute().left(relative(0.18)).right(relative(0.18)).bottom(px(-5.)).h(px(2.)).rounded(px(1.)).bg(c(0x6fd36f)).shadow(vec![shadow(0., 0., 2., 0., c(0), false)])),
    }).children(if k.top_pick {
        Some(round(20., -9.).shadow(vec![shadow(0., 0., 4., 0., c(0), false)]).child(star_ground().absolute().inset_0().size_full()).child(icon('\u{f005}', XS).relative().text_color(STAR)))
    } else if k.rune_id.is_none() {
        Some(round(16., -8.).bg(ca(0x0c0a08, 0.9)).border_1().border_color(LINE_STRONG).body(XS).line_height(XS).bold().text_color(DIM).child("?"))
    } else { None }).child(places.note_with(14., 14.)).into_any_element()
}

/// The game's look: gold Fontin on black.
fn rated(big: bool) -> Div {
    div().relative().flex().flex_none().items_center().whitespace_nowrap().rounded(px(2.)).bg(ca(0x0c0a08, 0.9)).border_1().border_color(LINE_STRONG).shadow(panel_shadow()).text_color(GOLD)
        .map(|d| if big { d.body(XL).line_height(XL * LINE_HEIGHT).gap(px(10.)).pt(px(6.)).pr(px(6.)).pb(px(6.)).pl(px(12.)).max_w(px(640.)) } else { d.body(LG).line_height(LG * LINE_HEIGHT).gap(px(6.)).pt(px(2.)).pr(px(3.)).pb(px(2.)).pl(px(7.)).max_w(px(416.)) })
}
fn mods(r: &Rumour) -> Div { div().min_w_0().truncate().text_color(DIM).child(r.mods.clone()) }
fn tier(rating: &str, best: bool, big: bool, tips: Tips, i: usize) -> Div {
    let colour = match rating.trim().chars().next().map(|c| c.to_ascii_uppercase()) { Some('S') => c(0xf480f6), Some('A') if rating.contains('+') => c(0xffec6e), Some('A') => c(0x78d878), Some('B') => c(0x60b0e8), Some('D') => c(0xd66060), _ => c(0xb0b0b0) };
    div().relative().flex_none().flex().items_center().justify_center().gap(px(4.)).rounded(px(2.)).label(if big { XL } else { LG }).bg(PANEL_SOLID).border_1().border_color(if best { FRAME_HI } else { FRAME }).text_color(colour)
        .map(|d| if big { d.min_w(px(40.)).px(px(8.)).py(px(2.)) } else { d.min_w(px(26.)).px(px(5.)).py(px(1.)) })
        .when(best, |d| d.children(glow(GOLD_HI, 0.45, 6., 0., 2., 1.)).child(tips.words(div().child(icon('\u{f005}', LG).text_color(STAR)), ("over-best", i), "Best rumour here")))
        .child(rating.to_owned())
}

/// What a key asks the reader, off the drawing thread.
type Reply = Option<Result<String, String>>;
pub(crate) fn value(r: Reply) -> Result<Value, String> { r.unwrap_or(Ok("null".into())).map(|t| serde_json::from_str(&t).unwrap_or_default()) }

impl Over {
    /// Read once: again while it watches, off when one read is up already.
    pub(crate) fn expedition_read(&mut self, cx: &mut Context<Self>) {
        let ask = self.from.ask.clone();
        let essences = self.from.settings.borrow().widget(KIND)[ESSENCES] != false;
        self.asked_for(Some(crate::RUNESHAPE), cx, move || {
            let is = value(ask("runeshape-scan-status", &Value::Null))?;
            let op = match (is["running"] == true, is["once"] == true, is["paused"] == true) { (true, false, _) => "reread", (true, true, false) => "stop", _ => "start" };
            value(ask(&format!("runeshape-scan-{op}"), &match op { "start" => json!({ "once": true, "essences": essences }), "reread" => json!({ "essences": essences }), _ => Value::Null }))
        }, |_, _, _| {});
    }
    /// The rune under the mouse, by its cell or by a socketed one's tooltip.
    pub(crate) fn expedition_carry(&mut self, cx: &mut Context<Self>) {
        let ask = self.from.ask.clone();
        let tip = { let ask = ask.clone(); move || value(ask("runeshape-scan-tooltip", &Value::Null)) };
        let by_tip = move |o: &mut Over, cx: &mut Context<Over>| o.asked_for(None, cx, tip, |o, is, cx| {
            let lines: Vec<String> = serde_json::from_value(is["lines"].clone()).unwrap_or_default();
            let Some(r) = rune::of_tooltip(&lines) else { return cx.emit(OverEvent::Say { text: "No rune under the mouse: hover a gilded rune or a socketed rune's tooltip".into(), undo: false }) };
            let on = o.toggle(&r.id, cx);
            cx.emit(OverEvent::Say { text: if on { format!("{}: carried", r.name) } else { format!("{}: off the list", r.name) }, undo: false });
        });
        if !matches!(self.expedition.seen, Some(Seen::Combos { .. })) { return by_tip(self, cx) }
        self.asked_for(None, cx, move || value(ask("runeshape-scan-cursor", &Value::Null)), move |o, at, cx| {
            match at["x"].as_f64().zip(at["y"].as_f64()).and_then(|(x, y)| o.expedition.key_at(x, y)) { Some(id) => { o.toggle(&id, cx); } None => by_tip(o, cx) }
        });
    }
    /// A right-click on a gilded rune: taken, or not after all.
    pub(crate) fn expedition_click(&mut self, at: &Value, cx: &mut Context<Self>) {
        if let Some(id) = at["x"].as_f64().zip(at["y"].as_f64()).and_then(|(x, y)| self.expedition.key_at(x, y)) { self.toggle(&id, cx); }
    }
    pub(crate) fn expedition_reset(&mut self, cx: &mut Context<Self>) {
        let was = rune::carried(self.from.settings.borrow().widget(KIND));
        if was.is_empty() { return }
        self.expedition.before = Some(was);
        self.carry(vec![], cx);
        cx.emit(OverEvent::Say { text: "Carried Runes cleared".into(), undo: true });
    }
    /// Undo on the note that the list was cleared.
    pub fn undo(&mut self, cx: &mut Context<Self>) { if let Some(l) = self.expedition.before.take() { self.carry(l, cx) } }

    /// True: it's on the list now.
    fn toggle(&mut self, id: &str, cx: &mut Context<Self>) -> bool {
        let mut list = rune::carried(self.from.settings.borrow().widget(KIND));
        let was = list.len();
        list.retain(|c| c != id);
        let on = list.len() == was;
        if on { list.push(id.into()) }
        self.carry(list, cx);
        on
    }
    fn carry(&mut self, list: Vec<String>, cx: &mut Context<Self>) {
        if let Some(w) = self.from.settings.borrow_mut().widget_mut(KIND) { w["carried"] = json!(list) }
        cx.emit(OverEvent::Settings);
        self.known(cx);
    }
    /// The Combinations table, read anew with each start: the app may have got a newer one.
    pub(crate) fn want_table(&mut self, cx: &mut Context<Self>) {
        let file = self.from.file.clone();
        cx.spawn(async move |this, cx| {
            let Some(t) = cx.background_executor().spawn(async move { Table::parse(&file(TABLE)?) }).await else { return };
            let _ = this.update(cx, |o, cx| { o.expedition.table(t); o.known(cx) });
        }).detach();
    }
}
