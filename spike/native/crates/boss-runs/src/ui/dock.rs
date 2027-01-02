//! The Boss runs icon over the game, in a boss's arena: what can drop and how
//! often in its card, then your own runs once you logged any.
use super::bits::{Money, PAD, sign_of};
use super::words;
use crate::calc::{Weighed, dearest};
use crate::feature::{BossRuns, Do, KIND, State};
use crate::prefs::Mode;
use gpui::{AnyElement, Entity, IntoElement, MouseButton, MouseDownEvent, SharedString, div, prelude::*, px};
use std::sync::Arc;
use woke_dock::play::look::{Choice, Look};
use woke_dock::play::{Id, Ink, Tool, World};
use woke_feature::Handle;
use woke_ui::parts::item::{Named, names};
use woke_ui::parts::look::*;
use woke_ui::parts::popup::Popups;
use woke_ui::parts::price::{window_price, units_menu};
use woke_ui::places::Placed as _;
use woke_ui::widgets::tip;

const ID: Id = "boss-runs";
/// So many of a boss's drops, the dearest.
const DROPS: usize = 8;

pub struct BossRunsIcon(Handle<BossRuns>);
impl BossRunsIcon {
    pub fn new(of: Handle<BossRuns>) -> BossRunsIcon { BossRunsIcon(of) }
    fn state(&self, w: &World) -> Option<Arc<State>> { self.0.state().filter(|s| s.poe2 == w.poe2()) }
}
impl Tool for BossRunsIcon {
    fn id(&self) -> Id { ID }
    fn look(&self, w: &World) -> Look {
        let Some(s) = self.state(w) else { return Look::of(w.facts, ID, "Boss Runs", false) };
        let kills = match &s.here[..] { [one] => one.worth.kills, _ => 0 };
        Look {
            badge: (kills > 0).then(|| kills.to_string()), wm_id: Some(w.window(KIND)), card_width: 352., menu: vec![Choice::new("Log a Kill", "fas fa-plus", "log")],
            ..Look::of(w.facts, ID, "Boss Runs", !s.here.is_empty())
        }
    }
    fn card(&self, w: &World, ink: &Ink) -> AnyElement {
        let Some(s) = self.state(w) else { return div().into_any_element() };
        let (popups, menus) = (ink.popups(), ink.popups().clone());
        // A pinned card can be smaller.
        gpui::zoomed(ink.z, div().flex().flex_col().gap(px(8.)).px(PAD).pt(px(4.)).pb(px(6.)).body(MD).children(s.here.iter().map(|b| boss(&s, b, popups)))
            // On a price: an item's name took its own.
            .on_mouse_down(MouseButton::Right, move |e: &MouseDownEvent, _, cx| if units_menu(e.position, &menus, cx) { cx.stop_propagation() })).into_any_element()
    }
    fn act(&mut self, act: &str, _: &str, _: &mut World) {
        match act { "activate" => self.0.act(Do::OpenHere), "log" => self.0.act(Do::LogHere), _ => {} }
    }
}
fn boss(s: &State, b: &Weighed, popups: &Entity<Popups>) -> impl IntoElement + use<> {
    let (w, money) = (&b.worth, Money { rates: s.rates, poe2: s.poe2 });
    let id = |what: &str| SharedString::from(format!("{what}-{}", w.boss.id));
    let faint = |words: String| div().text_size(XS).text_color(FAINT).child(words);
    let line = |label: &'static str| div().flex().justify_between().child(div().text_color(DIM).child(label));
    let drops = dearest(&w.drops, DROPS).into_iter().map(|d| {
        let named = Named::new(SharedString::from(d.name.clone())).kind(s.shop.as_ref().and_then(|p| p.kind(&d.name)).map(|k| k.to_string())).variant(d.variant.clone());
        let now = woke_base::time::now_ms() as f64;
        let old = d.price.at.is_some_and(|at| woke_net::prices::unid::is_old(at, now));
        let hidden = (d.price.mode == Some(Mode::Unid)).then(|| d.price.listings.map_or("Depends on the hidden roll. Open Boss Runs to check unidentified copies on trade.".into(), |n| format!("Middle of the cheapest unidentified instant buyouts on trade, {} listed\n{}", woke_net::js::num(n), words::checked(d.price.at.unwrap_or(now), now, false))));
        div().flex().items_center().gap(px(6.))
            .child(names(div().placed(SharedString::from(format!("here-{}", d.name))), named, popups, Vec::new).flex_1().min_w_0().flex().flex_col().child(div().truncate().child(d.name.clone())).when(d.price.mode == Some(Mode::Unid), |x| x.child(div().text_size(XS).text_color(MOD_CORRUPTED).child("Unidentified"))))
            .child(div().flex_none().w(px(46.)).text_right().text_color(if d.chance.is_none() { FAINT } else { DIM }).child(d.chance.map_or("?".into(), words::percent)))
            .child(div().placed(SharedString::from(format!("price-{}", d.name))).flex().flex_none().justify_end().w(px(58.)).child(money.show("cost", d.price.chaos, MD).when(old, |p| p.text_color(WARN))).when_some(hidden, |x, says| x.tooltip(tip(says))))
    }).collect::<Vec<_>>();
    let more = w.drops.len().saturating_sub(DROPS);
    div().placed(id("here")).flex().flex_col().gap(px(2.)).num(MD)
        .child(div().label(MD).text_color(ACCENT).truncate().child(w.boss.name.clone()))
        .children(drops)
        .children(if w.drops.is_empty() { Some(faint("No drop list for this boss yet.".into())) } else { (more > 0).then(|| faint(format!("+{more} more"))) })
        .children((!w.drops.is_empty() && !w.drops.iter().any(|d| d.chance.is_some_and(|c| c > 0.))).then(|| faint("Drop chances aren't known yet.".into())))
        .when(w.kills > 0, |x| {
            let missing = !w.entry_missing.is_empty();
            let entry = if missing { div().placed("no-entry").text_color(FAINT).child(window_price("\u{2014}", MD.into(), money.poe2)).tooltip(tip(format!("No poe.ninja price yet for {}", w.entry_missing.join(", ")))) } else { money.show("entry", Some(-w.entry), MD) };
            x.child(line("Entry").mt(px(4.)).child(entry.when(!missing, |d| d.text_color(DOWN))))
                .child(line("Your Average Drop").child(money.show("average", w.my_loot, MD)))
                .when(w.ready, |x| x.child(line("Per Run").child(money.show("per-run", Some(w.profit), MD).text_color(sign_of(w.profit)))))
                .child(div().text_size(XS).text_color(DIM).child(format!("{} kill{} logged", w.kills, if w.kills == 1 { "" } else { "s" })))
        })
}
