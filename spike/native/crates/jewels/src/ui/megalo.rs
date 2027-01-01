//! Megalomaniac's tab: your build's tags, and every notable the jewel can have, under the tag it fits best.
use super::bits::{Ask, Box, Foot, NONE, Tagged, bare_number, finder, foot, grow, head, number, small, tag_chip, tag_icon, tag_name, tick, tick_button};
use super::{JewelWindow, Part, U};
use crate::feature::{Got, Tab};
use crate::megalo::{self, Tick};
use crate::picks::{From, Ticked, View, only_top, whole};
use gpui::{AnyElement, App, Context, Entity, FontWeight, SharedString, Window, div, prelude::*, px};
use serde_json::{Value, json};
use std::rc::Rc;

use woke_panel::mod_tip;
use woke_ui::look::{tall, wide};
use woke_ui::parts::bits::{ghost, info};
use woke_ui::parts::choose::segmented;
use woke_ui::parts::in_sight::in_sight;
use woke_ui::parts::look::*;
use woke_ui::parts::reach::ByKey as _;
use woke_ui::parts::states::no_match;
use woke_ui::parts::{On, on};
use woke_ui::places::{Placed as _, word};
use woke_ui::text_input::Field;
use woke_ui::widgets::tip;

const ROW: f32 = 22.;
const TAGS: &str = "Tags found in your build by itself have the gold •; the crown marks your main skill's tags, which count most.\n- [[Click]] a tag to drop it, or add any tag below.\n- Your changes stay with this build.";
const TAGS_2: &str = "Pick the tags your build uses: each notable is scored by the ones it fits.\n- [[Click]] a tag to drop it, or add any tag below.\n- With Minions picked, minion lines count in full and your own damage lines count less.";
const NOTABLES: &str = "Which notables count, and how much.\n- [[Click]] a notable for Want (it counts), Must (up to 3: every result has it) or off.\n- The box on a tag's head selects all of it; the one by Notables selects every fit. Deselecting keeps must-haves.\n- The number is its weight; the best fit is 100. [[Click]] it to change it, ↺ goes back to the suggestion.\n- Hover a notable to see what it does.";
const FULL: &str = "Up to 3 must-haves: a Megalomaniac has 3 notables";

pub struct Megalo { browse: bool, others: bool, tags: Entity<Field>, pub filter: Entity<Field>, seen: Option<(From, Rc<View>)> }
impl Megalo {
    pub fn new(w: &mut Window, cx: &mut Context<JewelWindow>) -> Megalo { Megalo { browse: false, others: false, tags: super::field("Find a Tag", w, cx), filter: super::field("Filter Notables or Tags", w, cx), seen: None } }
    pub fn forget(&mut self) { self.seen = None }
    fn view(&mut self, from: From) -> Rc<View> {
        if let Some((_, v)) = self.seen.as_ref().filter(|s| s.0 == from) { return v.clone() }
        let v = Rc::new(View::of(&from));
        self.seen = Some((from, v.clone()));
        v
    }
}
fn boxed(s: Ticked) -> Box { match s { Ticked::None => Box::Off, Ticked::Some => Box::Some, Ticked::All => Box::On } }

impl JewelWindow {
    pub(super) fn megalo(&mut self, u: &U, w: &mut Window, cx: &mut Context<Self>) -> Part {
        let poe2 = u.s.poe2;
        let read = match &u.s.megalo { Got::Is(r) => r.clone(), other => {
            let failed = other.failed().map(Into::into);
            let empty = self.tags_part(u, None, w, cx);
            return Part { body: vec![empty, notables_head(None, &self.megalo.filter, u, w, cx), super::load(u, Tab::Megalo, failed, 8, !poe2)], ..Part::default() };
        } };
        let query = self.megalo.filter.read(cx).text().trim().to_string();
        let v = self.megalo.view(From { tool: u.s.tool.clone(), read, key: u.source.key.clone(), build: u.source.build.clone(), query: query.clone(), others: self.megalo.others });
        let mut body = vec![self.tags_part(u, Some(&v), w, cx), notables_head(Some(&v), &self.megalo.filter, u, w, cx)];
        for (i, g) in v.groups.iter().enumerate() { group(i, g, &v, u, &mut body) }
        if v.others > 0 {
            let label = format!("{} {} notables that fit none of your tags", if self.megalo.others { "Hide" } else { "Show" }, v.others);
            body.push(div().flex().flex_none().child(ghost("others").children(word(|| label.clone())).child(label.clone()).on_click(cx.listener(|this, _, _, cx| { this.megalo.others = !this.megalo.others; cx.notify() }))).into_any_element());
        }
        if v.groups.is_empty() && !query.is_empty() { let f = self.megalo.filter.clone(); body.push(no_match(&query, None, on(move |(), _, cx: &mut App| f.update(cx, |f, cx| f.set("", cx)))).into_any_element()) }
        let lost = v.read.pool.unknown;
        if lost > 0 {
            let (is, they) = if lost == 1 { ("notable isn't", "it's") } else { ("notables aren't", "they're") };
            body.push(small(if poe2 { format!("{lost} tree {is} on the trade site's \"Allocates\" list, so {they} left out.") } else { format!("{lost} new {is} in the trade data yet, so {they} left out.") }).placed("unknown").into_any_element());
        }
        Part { body, foot: Some(self.megalo_foot(&v, u, w, cx)), ..Part::default() }
    }
    fn tags_part(&self, u: &U, v: Option<&Rc<View>>, w: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let (poe2, open) = (u.s.poe2, self.megalo.browse);
        let head = head().child("Your Build's Tags").child(info("about-tags", if poe2 { TAGS_2 } else { TAGS })).child(grow())
            .child(ghost("add-tags").child(icon(if open { '\u{f00c}' } else { '\u{2b}' }, XS)).child(if open { "Done" } else { "Tags" }).on_click(cx.listener(|this, _, _, cx| { this.megalo.browse = !this.megalo.browse; cx.notify() })));
        let flip = |v: &Rc<View>, id: &'static str| { let v = v.clone(); u.click(move || v.flip_tag(id)) };
        let chips = v.map(|v| div().flex().flex_none().flex_wrap().gap(px(4.)).children(v.weights.iter().map(|(id, _)| {
            let found = v.found.found.contains(id);
            tag_chip(SharedString::from(format!("tag-{id}")), id, Tagged { lit: true, found, main: v.found.main.contains(id), count: None }, poe2)
                .tooltip(tip(if found { "Found in your build\n[[Click]] to drop it" } else { "Added by you\n[[Click]] to remove it" })).on_click(flip(v, id))
        })).when(v.weights.is_empty(), |d| d.child(small("No tags yet. Add the ones your build uses."))));
        let browser = v.filter(|_| open).map(|v| {
            let typed = self.megalo.tags.read(cx).text().trim().to_string();
            let all = v.read.browse(&typed.to_lowercase());
            let none = all.is_empty();
            let clear = self.megalo.tags.clone();
            div().placed("tag-browser").flex().flex_none().flex_col().gap(px(6.)).p(px(6.)).bg(WELL).border_1().border_color(WELL_LINE).child(finder("find-tag", &self.megalo.tags, 0., w, cx))
                .children(all.into_iter().map(|(g, tags)| div().flex().flex_none().gap(px(8.)).child(div().flex_none().w(wide(136.)).pt(px(2.)).body(XS).text_color(DIM).child(g.label()))
                    .child(div().flex().flex_1().min_w_0().flex_wrap().gap(px(4.)).children(tags.into_iter().map(|(id, n)| tag_chip(SharedString::from(format!("add-{id}")), id, Tagged { lit: v.weights.iter().any(|w| w.0 == id), count: Some(n), ..Tagged::default() }, poe2).on_click(flip(v, id)))))))
                .when(none, |d| d.child(if typed.is_empty() { small("No tags light any notable yet.") } else { no_match(&typed, None, on(move |(), _, cx: &mut App| clear.update(cx, |f, cx| f.set("", cx)))) }))
        });
        div().flex().flex_none().flex_col().gap(px(5.)).child(head).children(chips).children(browser).into_any_element()
    }
    fn megalo_foot(&self, v: &Rc<View>, u: &U, w: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let plain = |all: &[(usize, &'static str)]| all.iter().map(|(v, l)| (*v, *l, None, GOLD_HI)).collect::<Vec<_>>();
        let mode = segmented("mode", usize::from(v.weighted), &plain(&[(0, "Count"), (1, "Weight")]), u.sets(|m: usize, t: &mut Value| t["mode"] = ["count", "weight"][m].into()));
        let how = if v.weighted {
            let least = u.s.tool["minWeight"].as_f64();
            number("least", icon('\u{f5cd}', px(11.)).text_color(DIM).into_any_element(), woke_ui::steps::Steps::from(0.).by(10.).at(least), megalo::num(v.suggested).to_string(), "The lowest total weight of the selected notables a jewel has", u.sets(|n: Option<f64>, t: &mut Value| t["minWeight"] = n.map_or(Value::Null, |n| megalo::num(whole(n)))), w, cx).into_any_element()
        } else {
            div().placed("need-box").child(segmented("need", v.need, &plain(&[(1, "1"), (2, "2"), (3, "3")]), u.sets(|n: usize, t: &mut Value| t["need"] = json!(n)))).tooltip(tip("How many of the selected notables a jewel needs")).into_any_element()
        };
        let (asked, titled, cleared, poe2, me) = (v.clone(), v.clone(), v.clone(), u.s.poe2, u.clone());
        let ask: Ask = Rc::new(move || asked.query(poe2).map(|q| (q, None)).ok_or("Select at least one notable first"));
        foot(Foot {
            own: vec![mode.into_any_element(), how], rule: v.rule(), tip: v.summary(), max_div: v.max_div, set_max: super::set_max(u, None), can: !v.ticked.is_empty(),
            clear: on(move |(), _: &mut Window, _: &mut App| me.does(cleared.clear())), ask, title: Rc::new(move || titled.title()), warn: v.over().then(only_top),
        }, u, w, cx)
    }
}
fn notables_head(v: Option<&Rc<View>>, filter: &Entity<Field>, u: &U, w: &Window, cx: &App) -> AnyElement {
    let all = v.and_then(|v| {
        let fits = v.fits();
        if fits.is_empty() { return None }
        let (state, v) = (v.state(&fits), v.clone());
        Some(tick_button("tick-fits", boxed(state), if state == Ticked::All { "Deselect every notable that fits your tags" } else { "Select every notable that fits your tags" }).ml(px(4.)).on_click(u.click(move || v.tick(&fits, state != Ticked::All))))
    });
    head().children(all).child("Notables").child(info("about-notables", NOTABLES)).child(grow()).child(finder("find-notable", filter, 176., w, cx)).into_any_element()
}
fn group(at: usize, g: &crate::picks::Group, v: &Rc<View>, u: &U, out: &mut Vec<AnyElement>) {
    let state = v.state(&g.rows);
    let all = g.fits.then(|| {
        let (v, rows) = (v.clone(), g.rows.clone());
        tick_button(SharedString::from(format!("tick-{}", g.tag)), boxed(state), format!("{} every {} notable", if state == Ticked::All { "Deselect" } else { "Select" }, g.tag)).ml(px(4.)).mr(px(1.)).on_click(u.click(move || v.tick(&rows, state != Ticked::All)))
    });
    out.push(div().placed(SharedString::from(format!("group-{}", g.tag))).flex().flex_none().items_center().gap(px(6.)).pt(px(4.)).label(SM).children(all).child(tag_icon(g.tag, 14., u.s.poe2)).child(tag_name(g.tag)).child(div().num(XS).text_color(DIM).child(g.rows.len().to_string())).into_any_element());
    // Two to a line.
    for i in 0..g.rows.len().div_ceil(2) {
        let (v, u, tall_row) = (v.clone(), u.clone(), f32::from(tall(ROW)));
        out.push(in_sight(tall_row, move |w, cx| {
            let g = &v.groups[at];
            div().flex().w_full().gap(px(10.)).children((0..2).map(|n| match g.rows.get(i * 2 + n) { Some(r) => row(*r, &v, &u, w, cx), None => div().flex_1().min_w_0().px(px(4.)).into_any_element() })).into_any_element()
        }).into_any_element());
    }
}
fn row(at: usize, v: &Rc<View>, u: &U, w: &mut Window, cx: &mut App) -> AnyElement {
    let r = &v.rows[at];
    let n = v.read.of(&r.s);
    let name: SharedString = n.name.clone().into();
    let on_it = r.tick != Tick::Off;
    let id = |what: &str| SharedString::from(format!("{what}-{name}"));
    let set: On<Option<f64>> = { let (v, u) = (v.clone(), u.clone()); on(move |n, _: &mut Window, _: &mut App| u.does(v.weigh(at, n))) };
    let ink = if r.edited { MAGIC } else if on_it { GOLD_HI } else { DIM };
    let back = r.edited.then(|| { let v = v.clone(); div().placed(id("back")).cursor_pointer().text_color(MAGIC).hover(|s| s.text_color(FG)).child(icon('\u{f2ea}', px(10.))).tooltip(tip(format!("Back to the suggested {}", megalo::num(r.s.weight)))).on_click(u.click(move || v.weigh(at, None))) });
    let step = { let (v, u) = (v.clone(), u.clone()); move |cx: &mut App| { let (c, full) = v.step(at); if full { u.note(FULL, cx) } u.does(c) } };
    div().placed(id("notable")).flex().flex_1().min_w_0().h(tall(ROW)).items_center().gap(px(5.)).px(px(4.)).border_b_1().border_color(LINE_SOFT).body(SM).text_color(if on_it { FG } else { DIM }).cursor(woke_ui::cursors::ROW).reach().hover(|s| s.bg(WELL).text_color(FG))
        .on_click(move |_, _, cx| step(cx))
        .child(tick(match r.tick { Tick::Off => Box::Off, Tick::Want => Box::On, Tick::Must => Box::Must }))
        .child(div().placed(id("name")).relative().flex_1().min_w_0().truncate().font_weight(FontWeight::NORMAL).children(word(|| name.clone())).child(name.clone()).tooltip(mod_tip(name.clone(), &n.stats.join("\n"), v.notes(r))))
        .children(r.s.matched.iter().take(2).map(|t| tag_icon(t, 12., u.s.poe2)))
        .child(bare_number(id("weight"), woke_ui::steps::Steps::within(0., 100.).by(5.).at(r.weight), 38., ink, set, w, cx))
        .child(div().flex().flex_none().justify_center().w(px(13.)).bg(NONE).children(back)).into_any_element()
}
