//! Pale Sovereign's Demand's tab (PoE 2): the Affinities of your build's tags, each with a box for every tier it comes in.
use woke_ui::parts::moves::Folds as _;
use super::bits::{Ask, Foot, MOD, Tagged, finder, foot, grow, head, small, tag_chip, tag_icon};
use super::{JewelWindow, Part, U};
use crate::feature::{Affinities, Got, Tab};
use crate::pale::{self, Affinity, Row, TIERS, Tier};
use crate::picks::{max_div, words};
use gpui::{AnyElement, App, Context, Entity, SharedString, Window, div, prelude::*, px};
use serde_json::{Value, json};
use std::collections::HashSet;
use std::rc::Rc;
use woke_panel::mod_tip;
use woke_ui::look::{tall, wide};
use woke_ui::parts::bits::{ghost, info};
use woke_ui::parts::choose::segmented;
use woke_ui::parts::look::*;
use woke_ui::parts::on;
use woke_ui::parts::reach::ByKey as _;
use woke_ui::places::{Placed as _, word};
use woke_ui::text_input::Field;
use woke_ui::widgets::tip;

const ABOUT: &str = "Each Pale Sovereign's Demand rolls 1 Lesser, 1 Moderate and sometimes 1 Greater Affinity.\n- Pick the tags your build uses: the list shows the Affinities with those tags.\n- Each Affinity's lines unlock as more of your equipped items carry its tag (Lesser 3 lines, Moderate 5, Greater 7).\n- Select L, M or G on a row for that tier. Hover a box for its lines.\n- [[Click]] a name to open it: each tier's lines with how many items with the tag unlock each one.";

pub struct Pale { pub find: Entity<Field>, /** The names unfolded. */ open: HashSet<String> }
impl Pale { pub fn new(w: &mut Window, cx: &mut Context<JewelWindow>) -> Pale { Pale { find: super::field("Search Affinities: name or line, e.g. ambush, crit", w, cx), open: HashSet::new() } } }

/// Puts it in the list under `pale`, or takes it out.
fn flip(what: String, list: &'static str) -> crate::picks::Change {
    Box::new(move |v| {
        let mut all = words(&v["pale"][list]);
        let had = all.len();
        all.retain(|x| *x != what);
        if all.len() == had { all.push(what) }
        v["pale"][list] = json!(all);
    })
}
fn card(a: &Affinity) -> impl Fn(&mut Window, &mut App) -> gpui::AnyView + 'static + use<> {
    mod_tip(format!("{} {} Affinity", a.tier.word(), a.name), &a.lines.join("\n"), vec![format!("{0} Affinity: each line unlocks with one more equipped item carrying {0} modifiers.", a.tag)])
}

impl JewelWindow {
    pub(super) fn pale(&mut self, u: &U, w: &mut Window, cx: &mut Context<Self>) -> Part {
        let own = &u.s.tool["pale"];
        let (tags, picks) = (words(&own["tags"]), words(&own["picks"]));
        let top = head().child("Your Build's Tags").child(info("about-tags", ABOUT)).child(grow()).when(!tags.is_empty(), |d| d.child(ghost("clear-tags").child("Clear Tags").on_click(u.click(|| Some(Box::new(|v| v["pale"]["tags"] = json!([])))))));
        let all = match &u.s.pale { Got::Is(a) => a.clone(), other => return Part { body: vec![top.into_any_element(), super::load(u, Tab::Pale, other.failed().map(Into::into), 8, false)], ..Part::default() } };
        let query = self.pale.find.read(cx).text().trim().to_string();
        let chips = div().flex().flex_none().flex_wrap().gap(px(4.)).pt(px(3.)).pb(px(6.)).children(pale::counts(&all.list).into_iter().map(|(t, n)| tag_chip(SharedString::from(format!("tag-{t}")), t, Tagged { lit: tags.iter().any(|x| x == t), count: Some(n), ..Tagged::default() }, true).on_click(u.click(move || Some(flip(t.into(), "tags"))))));
        let mut body = vec![top.into_any_element(), chips.into_any_element(), finder("find-affinity", &self.pale.find, 0., w, cx).into_any_element()];
        let groups = pale::groups(&all.list, &tags, &query);
        if groups.is_empty() { body.push(small(if query.is_empty() { "Pick a tag or search to see Affinities." } else { "No Affinity has those words." }).pt(px(8.)).into_any_element()) }
        for (tag, rows) in groups {
            body.push(head().placed(SharedString::from(format!("group-{tag}"))).pt(px(8.)).child(tag_icon(tag, 13., true)).child(tag).child(div().num(XS).text_color(DIM).child(rows.len().to_string())).into_any_element());
            for r in rows {
                let open = self.pale.open.contains(r.name);
                body.push(self.affinity(&r, &picks, open, u, cx));
                if open { body.push(drill(&r, &picks)) }
            }
        }
        Part { body, foot: Some(pale_foot(&all, &picks, own, u, w, cx)), ..Part::default() }
    }
    fn affinity(&self, r: &Row, picks: &[String], open: bool, u: &U, cx: &mut Context<Self>) -> AnyElement {
        let name: SharedString = r.name.to_string().into();
        let id = |what: &str| SharedString::from(format!("{what}-{name}"));
        let has = |t: Tier| picks.contains(&pale::key(t, &name));
        let lit = TIERS.iter().any(|t| has(*t));
        let (toggled, best) = (r.name.to_string(), r.best());
        div().placed(id("row")).relative().flex().flex_none().items_center().gap(px(8.)).min_h(tall(24.)).px(px(4.)).py(px(1.)).border_b_1().border_color(LINE_SOFT).body(SM).hover(|s| s.bg(WELL))
            .when(lit, |d| d.bg(WELL).child(div().absolute().left_0().top_0().bottom_0().w(px(2.)).bg(GOLD_HI)))
            .child(div().placed(id("open")).folds(open).flex().flex_none().items_center().gap(px(5.)).w(wide(112.)).text_color(GOLD_HI).cursor_pointer().reach().hover(|s| s.text_color(FG)).tooltip(tip(if open { "Close" } else { "Show every line and the items it needs" }))
                .on_click(cx.listener(move |this, _, _, cx| { if !this.pale.open.remove(&toggled) { this.pale.open.insert(toggled.clone()); } cx.notify() }))
                .child(div().flex().flex_none().w(px(9.)).child(icon(if open { '\u{f078}' } else { '\u{f054}' }, px(9.)).text_color(DIM))).child(div().relative().min_w_0().truncate().children(word(|| name.clone())).child(name.clone())))
            .child(div().flex().flex_none().gap(px(3.)).children(TIERS.map(|t| match r.tiers[t as usize] {
                None => div().size(tall(20.)).into_any_element(),
                Some(a) => {
                    let (on_it, key) = (has(t), pale::key(t, &name));
                    div().placed(id(t.letter())).flex().items_center().justify_center().size(tall(20.)).rounded(px(2.)).border_1().num(XS).cursor_pointer().reach()
                        .map(|d| if on_it { d.bg(GOLD_HI).border_color(GOLD_HI).text_color(PANEL_SOLID) } else { d.bg(CHIP_GROUND).border_color(CHIP_LINE).text_color(DIM).hover(|s| s.text_color(FG).border_color(FRAME_HI)) })
                        .child(t.letter()).tooltip(card(a)).on_click(u.click(move || Some(flip(key.clone(), "picks")))).into_any_element()
                }
            })))
            .child(div().placed(id("line")).flex_1().min_w_0().truncate().text_color(MOD).children(best.lines.first().cloned()).tooltip(card(best))).into_any_element()
    }
}
/// Each tier's lines, with how many items with the tag each one needs.
fn drill(r: &Row, picks: &[String]) -> AnyElement {
    div().placed(SharedString::from(format!("drill-{}", r.name))).flex().flex_none().flex_wrap().items_start().gap(px(6.)).pt(px(4.)).pb(px(6.)).pl(px(18.)).pr(px(4.)).bg(WELL).border_b_1().border_color(LINE_SOFT).body(SM)
        .children(r.tiers.iter().flatten().map(|a| {
            div().placed(SharedString::from(format!("drill-{}-{}", a.tier.letter(), r.name))).flex().flex_col().flex_1().min_w(wide(224.)).gap(px(1.)).px(px(6.)).py(px(3.)).border_1().rounded(px(2.)).border_color(if picks.contains(&pale::key(a.tier, r.name)) { GOLD_HI } else { LINE_SOFT }).tooltip(card(a))
                .child(div().flex().justify_between().gap(px(6.)).child(a.tier.word()).child(div().flex().items_center().gap(px(4.)).text_color(DIM).child(icon('\u{f3a5}', px(10.))).child(format!("{} items", a.tag))))
                .children(a.lines.iter().enumerate().map(|(i, l)| div().flex().items_start().gap(px(6.))
                    .child(div().flex().flex_none().justify_center().min_w(px(18.)).border_1().border_color(CHIP_LINE).rounded(px(2.)).num(XS).text_color(GOLD_HI).child((i + 1).to_string()))
                    .child(div().flex_1().min_w_0().text_color(MOD).child(l.clone()))))
        })).into_any_element()
}
fn pale_foot(all: &Affinities, picks: &[String], own: &Value, u: &U, w: &mut Window, cx: &mut App) -> AnyElement {
    // Ticks stay when their tag is dropped: they still search. What the list no longer has doesn't.
    let picked: Vec<(Tier, String)> = picks.iter().filter_map(|k| pale::of_key(k)).filter(|p| all.list.iter().any(|a| a.tier == p.0 && a.name == p.1)).map(|p| (p.0, p.1.to_string())).collect();
    let need = own["need"].as_u64().unwrap_or(2) as usize;
    let any = (own["mode"] == "any").then_some(need);
    let by = |all: &[(usize, &'static str)]| all.iter().map(|(v, l)| (*v, *l, None, GOLD_HI)).collect::<Vec<_>>();
    let mut left = vec![segmented("mode", usize::from(any.is_some()), &by(&[(0, "One per Tier"), (1, "Any")]), u.sets(|m: usize, t: &mut Value| t["pale"]["mode"] = ["tier", "any"][m].into())).into_any_element()];
    if any.is_some() { left.push(div().placed("need-box").child(segmented("need", need, &by(&[(1, "1"), (2, "2"), (3, "3")]), u.sets(|n: usize, t: &mut Value| t["pale"]["need"] = json!(n)))).tooltip(tip("How many of the selected Affinities a jewel needs")).into_any_element()) }
    let n = picked.len();
    let stats: Vec<(Tier, String)> = picked.iter().filter_map(|(t, name)| Some((*t, all.stats.get(&pale::key(*t, name))?.clone()))).collect();
    let max = max_div(own);
    let ask: Ask = Rc::new(move || if stats.is_empty() { Err("Select at least one Affinity first") } else { Ok((pale::query(&stats, any, max), None)) });
    let names: Vec<String> = picked.iter().map(|(t, n)| format!("{} {n}", t.word())).collect();
    let title = format!("{}: {}{}", pale::NAME, names[..n.min(2)].join(", "), if n > 2 { format!(" +{}", n - 2) } else { String::new() });
    let me = u.clone();
    foot(Foot {
        own: left, rule: any.filter(|_| n > 0).map(|need| (0, format!("{} of {n}", need.min(n)))), tip: pale::summary(&picked.iter().map(|(t, n)| (*t, &**n)).collect::<Vec<_>>(), any), max_div: max, set_max: super::set_max(u, Some("pale")), can: n > 0,
        clear: on(move |(), _: &mut Window, _: &mut App| me.does(Some(Box::new(|v| v["pale"]["picks"] = json!([]))))), ask, title: Rc::new(move || title.clone()), warn: None,
    }, u, w, cx)
}
