//! A listed PoE 2 gem, as the game's skill tooltip draws it: its numbers at the
//! level and quality it is listed at, and a ring for each support socket.
use woke_ui::places::Placed as _;
use super::text::*;
use super::named::{Priced, ROOM};
use super::{MIN, data_file, data_records, keywords};
use gpui::{Bounds, Context, Div, Pixels, Rgba, Window, canvas, div, prelude::*, px};
use serde_json::Value;
use std::rc::Rc;
use crate::tables::Table;
use std::sync::Arc;
use woke_core::data::Records;
use woke_net::related::tips::GrantedSkills;
use woke_net::table::tip::gem_tip;
use woke_ui::art;
use woke_ui::look;
use woke_ui::theme::*;
use woke_ui::widgets::picture;

/// Narrower than a listing with tiers.
const MAX: f32 = 432.;
/// The bar's height and its picture's size, as the game has them beside text of this size.
const BAR: f32 = 52.;
const PICTURE: f32 = 40.;
const PICTURE_LEFT: f32 = 17.;
const GAP: f32 = 7.;
const SOCKET: f32 = 26.;
const NAME: Rgba = c(0x73c9be);
const KIND: Rgba = c(0x6e9a97);
const LABEL_C: Rgba = c(0x7a9a95);
const OTHER: Rgba = c(0xa3a3a3);
const VALUE: Rgba = c(0xdedcd8);
const MOD: Rgba = c(0x8e8cf0);
const DESC: Rgba = c(0xb9af9c);
const DIMMED: Rgba = c(0x848484);

/// `requires`: the level a gem's own level asks for, where it has no list of its own.
/// The `item_` ones: the skills only an item gives.
pub(super) struct Texts { gems: Records, item_gems: Option<Records>, levels: Option<Records>, item_levels: Option<Records>, requires: Value, granted: GrantedSkills }
impl Texts {
    /// `given`: the skill an item gives, whose name a support can have too ("Unleash").
    fn gem(&self, name: &str, given: bool) -> Option<Value> {
        let [gem, item] = [Some(&self.gems), self.item_gems.as_ref()].map(|r| r.and_then(|r| r.get(name)));
        if given { item.or(gem) } else { gem.or(item) }
    }
    fn level(&self, name: &str, given: bool) -> Option<Value> {
        let [gem, item] = [&self.levels, &self.item_levels].map(|r| r.as_ref().and_then(|r| r.get(name)));
        if given { item.or(gem) } else { gem.or(item) }
    }
    pub fn knows(&self, name: &str, support: bool) -> bool { self.gem(name, !support).is_some_and(|g| support || g["class"] != "support") }
}
static READ: Table<Texts> = Table::new();
pub(super) fn is_read() -> bool { READ.is_settled() }
pub(super) fn texts() -> Option<Arc<Texts>> {
    READ.get_or_read_all(|root| {
        #[derive(Default, serde::Deserialize)]
        struct Shared { requires: Value }
        let levels = "poe2/gem-levels.json";
        let shared = data_file(root, levels).and_then(|j| serde_json::from_str::<Shared>(&j).ok());
        let (gems, levels) = (data_records(root, "poe2/item-text.json", Some("gems"))?, data_records(root, levels, Some("gems")));
        let whole = shared.is_some() && levels.is_some();
        let of_items = |part| data_records(root, "poe2/item-skills.json", Some(part));
        Some((Texts { gems, levels, item_gems: of_items("gems"), item_levels: of_items("levels"), requires: shared.unwrap_or_default().requires, granted: data_file(root, GrantedSkills::FILE).and_then(|j| serde_json::from_str(&j).ok()).unwrap_or_default() }, whole))
    })
}

pub fn is_gem(item: &Value) -> bool { gem_tip(item, None, None).is_some() }

fn list<'a>(v: &'a Value) -> impl Iterator<Item = &'a str> { v.as_array().into_iter().flatten().filter_map(Value::as_str) }
/// A number or text of the file as the page writes it.
fn shown(v: &Value) -> Option<String> {
    match v { Value::Null => None, Value::String(s) => (!s.is_empty()).then(|| s.clone()), v => Some(v.to_string()) }
}

/// Str, Dex and Int at a character level, from how the gem's requirement splits.
fn attribute(level: f64, percent: i64) -> i64 {
    let (a, b) = match percent { 100 => (1.7, 4.), 75 => (1.31, 4.1), 50 => (0.91, 4.), 25 => (0.48, 4.4), _ => return 0 };
    let n = (level * a + b + 0.5).floor() as i64;
    if n < 8 { 0 } else { n }
}
fn roman(mut n: i64) -> String {
    let mut out = String::new();
    for (v, s) in [(10, "X"), (9, "IX"), (5, "V"), (4, "IV"), (1, "I")] { while n >= v { out += s; n -= v } }
    out
}

/// Where it comes from: the words, and the lowest uncut gem that cuts it.
/// No words where nothing known gives it.
fn source(name: &str, g: &Value, given: &GrantedSkills) -> (Option<String>, Option<i64>) {
    let tags: Vec<&str> = list(&g["tags"]).collect();
    if tags.contains(&"Lineage") { return (Some(woke_net::boss2::gem(name).map_or_else(|| "Lineage support: no uncut gem makes it. It drops from bosses, or trade for it".into(), |g| g.lines().join("\n"))), None) }
    let Some(tier) = g["tier"].as_i64() else { return (given.giver(name).filter(|_| g["class"] != "support"), None) };
    let kind = if g["class"] == "support" { "Support" } else if tags.contains(&"Persistent") && tags.contains(&"Buff") { "Spirit" } else { "Skill" };
    (Some(format!("Cut from an Uncut {kind} Gem of level {tier} or higher")), Some(tier))
}

/// The uncut gem that makes a PoE 2 gem, its level in the game's numerals, and that in words.
pub fn cut_from(name: &str) -> Option<(String, String, String)> {
    if !is_read() { return None }
    let texts = texts()?;
    let (says, level) = source(name, &texts.gems.get(name)?, &texts.granted);
    let (says, level) = (says?, level?);
    let kind = says.strip_prefix("Cut from an ")?.split(" of level").next()?;
    Some((format!("{kind} (Level {level})"), roman(level), says.clone()))
}

/// The app's picture of a skill: they are named after it.
pub(crate) fn skill_icon(name: &str) -> Option<String> { picture_of("poe2-skill-icons", name) }
/// The game's painting of a skill.
pub(crate) fn skill_scene(name: &str) -> Option<String> { picture_of("poe2-gem-art", name) }
fn picture_of(dir: &str, name: &str) -> Option<String> {
    let slug = name.split(|ch: char| !ch.is_ascii_alphanumeric()).filter(|p| !p.is_empty()).collect::<Vec<_>>().join("-");
    Some(format!("{dir}/{slug}.webp")).filter(|p| art::image(p).is_some())
}

pub struct GemView {
    item: Value,
    /// The level shown, and the least and most the wheel takes it to.
    level: Option<(i64, i64, i64)>,
    /// Which of its tabs is in front.
    tab: usize,
    /// The wheel's turn so far, in pixels, and which way.
    turned: (f32, i64),
    w: f32,
    /// How wide a room it's drawn in, when it's no tooltip over things; and which line has the level.
    in_place: Option<f32>,
    level_row: usize,
    name: Rc<Rich>,
    kind: Option<Rc<Rich>>,
    icon: Option<String>,
    /// The skill's picture, behind the text.
    scene: Option<String>,
    sockets: usize,
    tier: Option<String>,
    left: Vec<Rc<Rich>>,
    /// Each with the tabs over it, if it has any.
    sections: Vec<(Vec<String>, Vec<Rc<Rich>>)>,
    strip: Option<Rc<Priced>>,
}

impl GemView {
    pub fn read(item: &Value, window: &Window) -> Option<GemView> { GemView::read_at(item, None, 0, None, window) }
    /// The gem of this name, drawn in place in a room this wide: the wheel moves its level on the level's own line alone.
    pub fn in_place(name: &str, wide: f32, window: &Window) -> Option<GemView> { if !is_read() { return None } GemView::read_at(&serde_json::json!({ "frameType": 4, "typeLine": name }), None, 0, Some(wide), window) }
    /// The level shown.
    pub fn level(&self) -> Option<i64> { self.level.map(|l| l.0) }
    /// `to`: the level the wheel chose.
    fn read_at(item: &Value, to: Option<i64>, tab_at: usize, in_place: Option<f32>, window: &Window) -> Option<GemView> {
        let first = |name: &str, kind: u64| item["properties"].as_array()?.iter().find(|p| p["name"] == name || p["type"] == kind)?.pointer("/values/0/0")?.as_str();
        // By name for the level: its type isn't the same on every gem.
        let tip = gem_tip(item, first("Level", u64::MAX), first("Quality", 6))?;
        let texts = texts()?;
        let given = item["given"] == true;
        let g = texts.gem(&tip.name, given)?;
        let l = texts.level(&tip.name, given).unwrap_or_default();
        let support = g["class"] == "support";
        let variant = tip.variant.as_ref().map(|v| {
            let mut n = v.trim_end_matches('c').split('/').map(|n| n.parse::<i64>().unwrap_or(0));
            (n.next().unwrap_or(1), n.next().unwrap_or(0))
        });
        let (asked, quality) = variant.unwrap_or((1, 0));
        let mut have: Vec<i64> = l["levels"].as_object().into_iter().flatten().filter_map(|(k, _)| k.parse().ok()).collect();
        have.sort_unstable();
        // The lowest it can be is its uncut gem's level.
        let least = (have.len() > 1).then(|| have[have.len() - 1].min(have[0].max(g["tier"].as_i64().unwrap_or(1))));
        let level = if to.is_some() { to } else if variant.is_some() { Some(least.map_or(asked, |m| m.max(asked))) } else { least };
        let at = have.iter().rev().find(|h| **h <= level.unwrap_or(1)).or(have.first()).copied();
        let none = Value::Null;
        // An item that doesn't say at which level it gives it: only what every level has.
        let unsure = given && variant.is_none() && have.len() > 1;
        let of_level = |n: i64| &l["levels"][n.to_string()];
        let same = have.first().zip(have.last()).filter(|_| unsure).map(|(a, z)| {
            let mut row = of_level(*a).clone();
            if let Some(r) = row.as_object_mut() { r.retain(|k, v| of_level(*z)[k.as_str()] == *v) }
            row
        });
        let (level, at) = if unsure { (None, None) } else { (level, at) };
        let row = same.as_ref().unwrap_or_else(|| at.map_or(&none, of_level));
        let table = if l["requires"].is_array() { &l["requires"] } else { &texts.requires };
        let needs = match (level, table.as_array()) {
            (Some(n), Some(t)) if !support && !t.is_empty() && !l.is_null() => t[(n.max(0) as usize).min(t.len() - 1)].as_f64().unwrap_or(0.),
            _ => g["level"].as_f64().unwrap_or(0.),
        };

        let kw = keywords(true);
        let text = |s: &str, color: Rgba| kw.spans(s, LINE_FACE, color);
        let most = in_place.unwrap_or(MAX);
        let room = most - 2. - 28.;
        let mut rows: Vec<Vec<Span>> = vec![];
        let tags: Vec<&str> = list(&g["tags"]).collect();
        if tags.len() > 1 { rows.push(kw.spans(&tags[1..].join(", "), KIND_FACE, OTHER).into_iter().map(|s| Span { color: OTHER.into(), under: s.under.map(|_| gpui::Hsla::from(Rgba { a: 0.7, ..OTHER })), ..s }).collect()) }
        let attack = tags.contains(&"Attack");
        let mut pair = |label: &str, value: String, color: Rgba| rows.push([text(&format!("{label}: "), LABEL_C), vec![span(value, LINE_FACE, color)]].concat());
        if let Some(n) = level.filter(|_| !support) { pair("Level", n.to_string(), VALUE) }
        if quality > 0 { pair("Quality", format!("+{quality}%"), MOD) }
        if let Some(v) = shown(&row["reserve"]) { pair("Reservation", v, VALUE) }
        if let Some(v) = shown(&row["cost"]) { pair("Cost", v, VALUE) }
        // The first tab's own damage and crit take the place of the gem's.
        let tabs = l["tabs"].as_array().filter(|t| t.len() > 1);
        let tab = tabs.map_or(&none, |t| &t[tab_at.min(t.len() - 1)]);
        let damage = at.and_then(|a| shown(&tab["damage"][a.to_string()]));
        if attack {
            if let Some(v) = shown(&row["speed"]) { pair("Attack Speed", format!("{v}% of base"), VALUE) }
            if let Some(v) = shown(&row["damage"]).map(|v| damage.unwrap_or(v)) { pair("Attack Damage", format!("{v}%"), VALUE) }
        } else if let Some(v) = shown(&l["cast"]).filter(|_| !support && item["triggered"] != true) { pair("Cast Time", format!("{v} sec"), VALUE) }
        if let Some(v) = shown(&row["cooldown"]) { pair("Cooldown Time", format!("{v} sec"), VALUE) }
        if let Some(v) = shown(&l["crit"]) { pair("Critical Hit Chance", format!("{}%", shown(&tab["crit"]).unwrap_or(v)), VALUE) }
        let value = |s: String| span(s, LINE_FACE, VALUE);
        if needs > 1. && !given {
            let mut line = [text("Requires: ", OTHER), vec![value(format!("Level {needs}"))]].concat();
            for (split, name) in l["attributes"].as_array().filter(|_| !support).into_iter().flatten().zip(["Str", "Dex", "Int"]) {
                let n = attribute(needs, split.as_i64().unwrap_or(0));
                if n > 0 { line.extend([span(", ", LINE_FACE, OTHER), value(n.to_string()), span(format!(" {name}"), LINE_FACE, OTHER)]) }
            }
            rows.push(line);
        }
        let weapons: Vec<&str> = list(&l["weapons"]).collect();
        if !weapons.is_empty() && !support && !given { rows.push([text("Requires: ", OTHER), text(&weapons.join(", "), VALUE)].concat()) }
        let left = rows.iter().map(|r| Rc::new(lay(r, LINE_FACE, room, true, window))).collect();

        let mid = |spans: Vec<Span>| Rc::new(lay(&spans, LINE_FACE, room, false, window));
        let mut sections: Vec<(Vec<String>, Vec<Rc<Rich>>)> = vec![];
        if let Some(t) = g["text"].as_str().and_then(woke_base::text::finished) { sections.push((vec![], vec![Rc::new(lay(&kw.spans(t, DESC_FACE, DESC), DESC_FACE, room, false, window))])) }
        let own: Vec<&str> = match at {
            _ if tabs.is_none() => list(&l["static"]).chain(list(&row["lines"])).collect(),
            Some(a) => list(&tab["static"]).chain(list(&tab["levels"][a.to_string()])).collect(),
            None => list(&tab["static"]).collect(),
        };
        let names = tabs.into_iter().flatten().map(|t| shown(&t["name"]).unwrap_or_else(|| tip.name.clone())).collect::<Vec<_>>();
        if names.len() > 1 { woke_ui::kept::says() }
        if !own.is_empty() { sections.push((names, own.iter().map(|t| mid(text(t, MOD))).collect())) }
        if let (Some(a), true) = (at, level != at && level.is_some() && (list(&row["lines"]).next().is_some() || !row["cost"].is_null())) {
            sections.push((vec![], vec![mid(text(&format!("Numbers at level {a}: the game data stops there"), DIMMED))]));
        }
        let quality_line = l["quality"].as_str();
        if let Some(q) = quality_line { sections.push((vec![], vec![mid(text("Additional Effects From 20% Quality:", LABEL_C)), mid(text(q, MOD))])) }
        if let Some(q) = l["altQuality"].as_str() {
            let head = if quality_line.is_some() { "Gemling (Advanced Thaumaturgy):" } else { "Gemling (Advanced Thaumaturgy), 20% Quality:" };
            sections.push((vec![], vec![mid(text(head, DIMMED)), mid(text(q, MOD))]));
        }
        let (words, tier) = source(&tip.name, &g, &texts.granted);
        // Where to get the gem isn't what an item that gives the skill is asked. A place's name is no word of the game to look up.
        if let Some(words) = words.filter(|_| !given) { sections.push((vec![], words.lines().map(|l| mid(text(l, DIMMED).into_iter().map(|s| Span { under: None, say: None, color: DIMMED.into(), ..s }).collect())).collect())) }

        let called = item["shown"].as_str().unwrap_or(&tip.name);
        let picture = |dir: &str| picture_of(dir, called);
        let left: Vec<Rc<Rich>> = left;
        let icon = picture("poe2-skill-icons");
        let name = Rc::new(lay(&[span(called, NAME_FACE, NAME)], NAME_FACE, most, true, window));
        let sockets = tip.sockets.unwrap_or(0);
        let head = name.w + PICTURE_LEFT + 14. + if icon.is_some() { PICTURE + GAP } else { GAP } + if sockets > 0 { sockets as f32 * (SOCKET + 5.) + 16. } else { 0. };
        let inner = left.iter().chain(sections.iter().flat_map(|s| &s.1)).map(|r| r.w + 28.).fold(head, f32::max);
        Some(GemView {
            item: item.clone(), tab: tab_at, turned: (0., 0), level: level.zip(least).map(|(at, least)| (at, least, have[have.len() - 1])),
            in_place, level_row: usize::from(tags.len() > 1),
            w: in_place.unwrap_or((inner + 2.).ceil().clamp(MIN, MAX)), name, icon, scene: picture("poe2-gem-art"), left, sections,
            kind: tags.first().map(|t| Rc::new(lay(&kw.spans(t, KIND_FACE, KIND), KIND_FACE, most, true, window))),
            sockets, tier: tier.map(roman), strip: None,
        })
    }
    /// With what it sells for under it.
    pub(crate) fn sell(&mut self, strip: Option<Rc<Priced>>) {
        if strip.is_some() { self.w = self.w.max(ROOM) }
        self.strip = strip;
    }
    fn change(&mut self, to: Option<i64>, tab: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(mut next) = GemView::read_at(&self.item, to, tab, self.in_place, window) else { return };
        // Its box doesn't jump about under the pointer.
        next.w = next.w.max(self.w);
        (next.strip, next.turned) = (self.strip.take(), self.turned);
        *self = next;
        cx.notify();
    }
    /// A notch of the wheel is a level; a touchpad's small steps add up to one. False
    /// at either end, where the list under the pointer scrolls on.
    pub(crate) fn wheel(&mut self, up: f32, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some((at, least, most)) = self.level.filter(|_| up != 0.) else { return false };
        let way = if up > 0. { 1 } else { -1 };
        if !(least..=most).contains(&(at + way)) { self.turned.0 = 0.; return false }
        if way != self.turned.1 { self.turned = (0., way) }
        self.turned.0 += up.abs();
        if self.turned.0 >= 50. { self.turned.0 = 0.; self.change(Some(at + way), self.tab, window, cx) }
        true
    }

    fn head(&self) -> Div {
        div().relative().flex().items_center().gap(px(GAP)).min_h(px(BAR)).pl(px(if self.icon.is_some() { PICTURE_LEFT } else { PICTURE_LEFT + GAP })).pr(px(14.))
            .child(canvas(|_, _, _| (), |b: Bounds<Pixels>, _, w, _| if let Some(img) = art::image("item-frame/poe2/skill-title.png") {
                // Cut at the tooltip's edge.
                let wide = f32::from(b.size.width).min(755. * BAR / 118.);
                let (x, y) = (f32::from(b.origin.x), f32::from(b.origin.y));
                art::part(w, &img, (0., 0., wide * 118. / BAR, 118.), art::rect(x, y, wide, BAR));
            }).absolute().top_0().left_0().size_full())
            .children(self.icon.iter().map(|i| div().relative().flex_none().size(px(PICTURE)).border_1().border_color(c(0x5b4e2c)).bg(c(0)).child(picture(i, PICTURE - 2.))))
            .child(div().relative().flex().flex_col().child(self.name.draw_plain()).children(self.kind.iter().map(|k| div().mt(px(-2.)).child(if self.in_place.is_some() { k.draw_live(true).into_any_element() } else { k.draw_plain().into_any_element() }))))
            .child(div().absolute().top(px((BAR - SOCKET) / 2.)).right(px(if self.tier.is_some() { 46. } else { 10. })).flex().gap(px(5.)).children((0..self.sockets).map(|_| picture("item-frame/poe2/support-socket.png", SOCKET))))
            .children(self.tier.iter().map(|t| div().absolute().top(px((BAR - 24.) / 2.)).right(px(18.)).size(px(24.)).flex().items_center().justify_center()
                .child(icon('\u{f3a5}', px(12.)).text_color(DIM))
                .child(div().absolute().right(px(-2.)).bottom(px(-3.)).label(MD).line_height(px(13.)).text_color(c(0xffffff)).child(woke_ui::widgets::shaded(t.clone().into())))))
    }
}

/// The game's tabs: a click with Alt held, or on a kept tooltip, brings one to the front.
fn tab_row(names: &[String], front: usize, cx: &mut Context<GemView>) -> Div {
    div().flex().justify_center().gap(px(3.)).mb(px(6.)).children(names.iter().enumerate().map(|(i, name)| {
        let kind = if i == front { "active" } else { "inactive" };
        div().placed(("skill-tab", i)).debug_selector(move || format!("skill-tab-{i}")).relative().flex().flex_none().items_center().h(look::tall(26.)).px(px(12.)).label(SM).text_color(if i == front { c(0xc8e8e0) } else { c(0x7d8f8a) })
            .child(canvas(|_, _, _| (), move |b: Bounds<Pixels>, _, w, _| {
                let get = |side: &str| art::image(&format!("item-frame/poe2/skill-tab-{kind}-{side}.png"));
                let (Some(l), Some(m), Some(r)) = (get("left"), get("center"), get("right")) else { return };
                let (x, y, wide, h) = (f32::from(b.origin.x), f32::from(b.origin.y), f32::from(b.size.width), f32::from(b.size.height));
                let end = 9. * h / 29.;
                art::tile(w, &m, b, (end, h), ((wide - end) / 2., 0.));
                art::whole(w, &r, art::rect(x + wide - end, y, end, h));
                art::whole(w, &l, art::rect(x, y, end, h));
            }).absolute().top_0().left_0().size_full())
            .child(div().relative().child(name.clone())).cursor_pointer()
            .on_mouse_down(gpui::MouseButton::Left, cx.listener(move |this, _, w, cx| { let level = this.level.map(|l| l.0); this.change(level, i, w, cx); cx.stop_propagation() }))
    }))
}

/// Beside the level where the gem is drawn in place: how far up it is, and the wheel moves it.
fn level_box((at, least, most): (i64, i64, i64), cx: &mut Context<GemView>) -> impl IntoElement {
    const LONG: f32 = 84.;
    let part = (at - least) as f32 / (most - least).max(1) as f32;
    div().id("level").debug_selector(|| "gem-level".into()).placed("gem-level").flex().flex_none().items_center().gap(px(5.)).px(px(6.)).py(px(2.)).border_1().border_color(LINE_STRONG).rounded(px(3.)).bg(ca(0, 0.4))
        .on_scroll(cx.listener(|g, e: &gpui::ScrollEvent, w, cx| {
            // At either end too: the list under it doesn't start to move.
            cx.stop_propagation();
            g.wheel(f32::from(e.delta.pixel_delta(px(40.)).y), w, cx);
        }))
        .child(div().relative().w(px(LONG)).h(px(4.)).bg(c(0x3a3630)).child(div().absolute().left_0().top_0().h_full().w(px(LONG * part)).bg(DIM)).child(div().absolute().top(px(-4.)).left(px((LONG - 3.) * part)).w(px(3.)).h(px(12.)).bg(VALUE)))
        .child(div().num(XS).text_color(DIM).child(format!("{least}–{most}"))).child(woke_ui::widgets::Act::Wheel.sign())
}

/// The green line between two sections.
fn divider() -> impl IntoElement {
    canvas(|_, _, _| (), |b: Bounds<Pixels>, _, w, _| if let Some(img) = art::image("item-frame/poe2/skill-divider.png") {
        let wide = f32::from(b.size.width) * 0.92;
        art::whole(w, &img, art::rect(f32::from(b.center().x) - wide / 2., f32::from(b.origin.y), wide, 2.));
    }).absolute().top_0().left_0().w_full().h(px(2.))
}

impl Render for GemView {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // In place its words open under the pointer.
        let here = self.in_place.is_some();
        let line = |l: &Rc<Rich>| if here { l.draw_live(true).into_any_element() } else { l.draw().into_any_element() };
        let block = || div().relative().flex().flex_col().px(px(14.)).py(px(5.));
        let scene = self.scene.clone().and_then(|s| art::image(&s)).map(|img| {
            let s = img.size(0);
            let wide = (self.w - 2.) * 0.72;
            gpui::img(img).absolute().top_0().right_0().w(px(wide)).h(px(wide * s.height.0 as f32 / s.width.0 as f32)).opacity(0.6)
        });
        let me = cx.entity().downgrade();
        let wheel = self.level.filter(|_| self.in_place.is_none()).map(|_| canvas(|_, _, _| woke_ui::kept::is_kept(), move |b: Bounds<Pixels>, kept, w, _| {
            w.on_mouse_event(move |e: &gpui::ScrollEvent, phase, w, cx| {
                if !phase.capture() || kept && !b.contains(&e.position) { return }
                let up = f32::from(e.delta.pixel_delta(px(40.)).y);
                if me.update(cx, |g, cx| g.wheel(up, w, cx)).unwrap_or(false) { cx.stop_propagation() }
            });
        }).absolute().top_0().left_0().size_full());
        super::Look::new(true, "").shell(self.w).children(wheel).children(scene).child(self.head())
            .child(block().children(self.left.iter().enumerate().map(|(i, l)| {
                let bar = self.level.filter(|_| self.in_place.is_some() && i == self.level_row).map(|at| level_box(at, cx));
                let row = div().flex().items_center().gap(px(8.)).child(line(l)).children(bar);
                // The game's thin line under the kinds.
                if i > 0 || self.level_row == 0 { return row }
                let fades = gpui::linear_gradient(90., gpui::linear_color_stop(c(0x2f5a55), 0.), gpui::linear_color_stop(ca(0x2f5a55, 0.), 1.));
                row.relative().pb(px(3.)).mb(px(3.)).child(div().absolute().left_0().bottom_0().w(px(260.)).h(px(1.)).bg(fades))
            })))
            .children(self.sections.iter().map(|(tabs, lines)| block().items_center().child(divider())
                .when(!tabs.is_empty(), |d| d.child(tab_row(tabs, self.tab, cx))).children(lines.iter().map(line))))
            .children(self.strip.as_ref().map(|s| s.draw(0x84c5bf, w)))
    }
}
