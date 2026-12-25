//! In the hideout, while you set up the map device: the picked strategy's icon, menu and
//! card (WidgetAtlas.vue and AtlasCard.vue).
use super::bits::*;
use crate::KIND;
use crate::feature::{Atlas, Do, Shown};
use crate::strategies::Strategy;
use gpui::{AnyElement, div, prelude::*, px};
use std::sync::Arc;
use woke_base::text::trim;
use woke_dock::play::look::{Choice, Look};
use woke_dock::play::zone::Kind;
use woke_dock::play::{Id, Ink, PlayEvent, Tool, World};
use woke_feature::Handle;
use woke_ui::parts::item::{art, tipped};
use woke_ui::parts::look::*;
use woke_ui::places::{Placed as _, word};

const ID: Id = "atlas";

pub struct AtlasIcon { of: Handle<Atlas> }
impl AtlasIcon { pub fn new(of: Handle<Atlas>) -> AtlasIcon { AtlasIcon { of } } }
fn picked(s: &Shown) -> Option<&Strategy> { s.library.picked() }
impl AtlasIcon {
    fn state(&self, w: &World) -> Option<Arc<Shown>> { self.of.state().filter(|s| !s.poe2 && !w.poe2() && picked(s).is_some()) }
    /// By its place in the menu and the card.
    fn search(&self, i: &str) -> Option<String> { let s = self.of.state()?; searches(&s, picked(&s)?.id).nth(i.parse().ok()?).map(|r| r.1.to_string()) }
}
impl Tool for AtlasIcon {
    fn id(&self) -> Id { ID }
    fn look(&self, w: &World) -> Look {
        let Some((s, of)) = self.state(w).and_then(|s| { let of = picked(&s)?.clone(); Some((s, of)) }) else { return Look::of(w.facts, ID, "Atlas strategy", false) };
        let menu = searches(&s, of.id).enumerate().flat_map(|(i, (name, _))| [Choice::new(format!("Search: {name}"), "fas fa-search", "search").arg(i.to_string()), Choice::new(format!("Copy: {name}"), "far fa-copy", "copy").arg(i.to_string())]).collect();
        Look { wm_id: Some(w.window(KIND)), card_width: 336., menu, ..Look::of(w.facts, ID, if of.name.is_empty() { "Atlas strategy" } else { &of.name }, w.zone.kind == Some(Kind::Hideout)) }
    }
    fn card(&self, w: &World, ink: &Ink) -> AnyElement {
        let Some(s) = self.state(w) else { return div().into_any_element() };
        let Some(of) = picked(&s) else { return div().into_any_element() };
        let money = |c: f64| price(c, &s.rates).text_size(ink.px(12.));
        let row = |gap: f32| ink.row(gap).min_w_0();
        let threads = of.threads.iter().enumerate().map(|(i, t)| {
            let (cost, tip) = thread_tip(t, &s);
            let name = format!("{} Thread", t.kind);
            tipped(row(8.).placed(("thread", i)).child(edged(&t.kind, 26.)).child(div().flex_none().num(ink.px(12.)).text_color(DIM).child(format!("{}×", t.count))).child(div().relative().flex_1().min_w_0().truncate().children(word(|| name.clone())).child(name.clone())).children(cost.map(money)), tip)
        });
        let lines = cost_lines(&of.costs, &s).into_iter().enumerate().map(|(i, l)| {
            let name = if l.count > 1 { format!("{}× {}", l.count, l.name) } else { l.name.to_string() };
            tipped(row(6.).placed(("cost", i)).child(art(&l.named, 18., '\u{f51e}')).child(div().relative().flex_1().min_w_0().truncate().children(word(|| name.clone())).child(name.clone())).children(l.chaos.map(|c| money(c).text_color(DIM))), l.named)
        });
        ink.col(2.).px(ink.px(12.)).pt(ink.px(4.)).pb(ink.px(6.)).text_size(ink.px(13.)).line_height(ink.px(20.)).children(threads).children(lines)
            .children(map_cost(of, &s).map(|c| row(8.).placed("per-map").justify_between().child(div().text_color(DIM).child("Per map")).child(money(c).text_color(ACCENT))))
            .children(Some(trim(&of.device)).filter(|d| !d.is_empty()).map(|d| div().placed("device").text_size(ink.px(11.5)).text_color(DIM).child(d.to_string())))
            .children(searches(&s, of.id).enumerate().map(|(i, (name, text))| row(4.).text_size(ink.px(11.5)).child(div().flex_none().max_w(ink.px(96.)).truncate().text_color(DIM).child(name)).child(div().flex_1().min_w_0().truncate().mono(ink.px(11.)).child(text))
                .child(ink.does(div().flex().flex_none().items_center().justify_center().size(ink.px(24.)).text_color(DIM), ("copy", i), "copy", &i.to_string()).hover(|s| s.text_color(GOLD_HI)).child(outline_icon('\u{f0c5}', px(11.))))))
            .into_any_element()
    }
    fn act(&mut self, act: &str, arg: &str, w: &mut World) {
        let Some(text) = self.search(arg) else { return };
        match act {
            "search" => { w.shut(ID); self.of.act(Do::Search(text)) }
            "copy" => { w.say(PlayEvent::Copy(text)); w.note(ID, "Copied", None) }
            _ => {}
        }
    }
}
