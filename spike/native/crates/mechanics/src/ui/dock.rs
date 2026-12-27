//! The League mechanics icon over the game, where there is a mechanic: what it
//! drops first and what that sells for, Betrayal's goals, and the Expedition
//! vendor who is there.
use super::bits::{Money, PAD, art_of, faint, named, picture, row};
use super::prices::Prices;
use crate::betrayal::{divisions, goals, reward_first, top};
use crate::feature::{BETRAYAL, Do, EXPEDITION, KIND, Mechanics, State, View};
use crate::prefs::Edit;
use crate::rows::{Row, on_card};
use crate::table::table;
use gpui::{AnyElement, IntoElement, SharedString, div, prelude::*, px};
use std::sync::Arc;
use woke_dock::play::look::{Choice, Look};
use woke_dock::play::{Id, Ink, Tool, World};
use woke_feature::Handle;
use woke_ui::look::art;
use woke_ui::parts::bits::keys;
use woke_ui::parts::group;
use woke_ui::parts::item::names;
use woke_ui::parts::look::*;
use woke_ui::parts::states::{delta, skeleton};
use woke_ui::places::Placed as _;
use woke_ui::tips;
use woke_ui::widgets::tip;

const ID: Id = "mechanics";
/// So many rows of a group on the card.
const ROWS: usize = 3;
/// PoE 2's Expedition: the key that reads the Runeshape panel, until it was used once.
const RUNESHAPE_KEY: &str = "expedition-runeshape-key";
/// In so many openings of the overlay at most.
const SHOWS: u64 = 3;
const WEEK: &str = "Change over the last 7 days";

/// A hotkey was used. PoE 2's Expedition card needs to teach that one no more.
pub fn key_used(target: &str) { if ["woke-runeshape-scan:", "woke-runeshape-read:"].iter().any(|k| target.starts_with(k)) { tips::retire(RUNESHAPE_KEY) } }

pub struct MechanicsIcon { of: Handle<Mechanics>, /** Its card teaches the key this time. */ tip: bool }
impl MechanicsIcon {
    pub fn new(of: Handle<Mechanics>) -> MechanicsIcon { MechanicsIcon { of, tip: false } }
    fn state(&self, w: &World) -> Option<Arc<State>> { self.of.state().filter(|s| s.poe2 == w.poe2()) }
}
impl Tool for MechanicsIcon {
    fn id(&self) -> Id { ID }
    fn look(&self, w: &World) -> Look {
        let Some((s, m)) = self.state(w).and_then(|s| Some((s.clone(), s.here?))) else { return Look::of(w.facts, ID, "League mechanics", false) };
        Look {
            art: art_of(m), icon: m.sign.clone(), wm_id: Some(w.window(KIND)), card_width: 304.,
            menu: vec![
                Choice::new("Switch mechanic by zone", "fas fa-random", "follow").arg(if s.prefs.follow { "off" } else { "on" }).checked(s.prefs.follow),
                Choice::new(format!("Never show {}", m.label), "fas fa-eye-slash", "hide"),
            ],
            head: w.active.then(|| Choice::new("Expand", "fas fa-expand-alt", "activate")),
            ..Look::of(w.facts, ID, &m.label, true)
        }
    }
    fn card(&self, w: &World, ink: &Ink) -> AnyElement {
        let Some((s, v)) = self.state(w).and_then(|s| Some((s.clone(), s.card.clone()?))) else { return div().into_any_element() };
        // A pinned card can be smaller.
        gpui::zoomed(ink.z, div().flex().flex_col().pb(px(4.)).children(card(&s, &v, ink)).children(self.runeshape(w, ink))).into_any_element()
    }
    fn opened(&mut self, on: bool, w: &mut World) { self.tip = on && self.scan_key(w).is_some() && tips::line(RUNESHAPE_KEY, SHOWS) }
    fn act(&mut self, act: &str, arg: &str, w: &mut World) {
        let here = self.state(w).and_then(|s| s.here);
        match act {
            "activate" => self.of.act(Do::OpenHere),
            "follow" => self.of.act(Do::Edit(Edit::Follow(arg == "on"))),
            "hide" => if let Some(m) = here {
                self.of.act(Do::Edit(Edit::Hide(m.id.clone())));
                w.note(ID, &format!("{} won't show", m.label), Some(("undo", &m.id)));
            },
            "undo" => if table(w.poe2()).find(arg).is_some() { self.of.act(Do::Edit(Edit::Unhide(arg.into()))) },
            "no-key-tip" => tips::retire(RUNESHAPE_KEY),
            _ => {}
        }
    }
}
impl MechanicsIcon {
    /// The key, where there is something to scan.
    fn scan_key(&self, w: &World) -> Option<String> {
        if !w.poe2() || self.state(w)?.here?.id != EXPEDITION || tips::gone(RUNESHAPE_KEY) { return None }
        let set = w.settings.borrow();
        if !set.module_on("runeshape-scan") { return None }
        let tool = set.widget("woke-runeshape-scan");
        // Set to nothing the first one still counts: then there's only the other.
        ["scanHotkey", "hotkey"].iter().find_map(|k| tool[*k].as_str()).filter(|k| !k.is_empty()).map(Into::into)
    }
    fn runeshape(&self, w: &World, ink: &Ink) -> Option<impl IntoElement + use<>> {
        let key = self.scan_key(w).filter(|_| self.tip)?;
        Some(div().placed("key-tip").flex().items_center().gap(px(8.)).px(PAD).py(px(5.)).mt(px(4.)).border_t_1().border_color(LINE_STRONG).bg(PANEL_2).body(XS)
            .child(div().flex_1().min_w_0().flex().flex_wrap().items_center().gap(px(4.)).child("On the Runeshape Combinations panel, press").child(keys(&key)).child("to scan it."))
            .child(ink.does(div().flex_none().text_color(DIM).hover(|s| s.text_color(FG)).child(icon('\u{f00d}', XS)), "key-tip-shut", "no-key-tip", "").tooltip(tip("Don't show this tip again"))))
    }
}
fn card(s: &State, v: &View, ink: &Ink) -> Vec<AnyElement> {
    let (money, set) = (Money { rates: s.rates, poe2: s.poe2 }, art(s.poe2));
    let loaded = s.prices_at.is_some();
    if v.of.id == BETRAYAL { return syndicate(s, money, loaded) }
    if v.of.id == EXPEDITION && !s.poe2 { return vendors(s, v, money, loaded, ink) }
    if v.of.groups.is_empty() { return vec![div().px(PAD).pt(px(4.)).pb(px(8.)).body(SM).text_color(DIM).child(v.of.tips.first().cloned().unwrap_or_else(|| "No prices for it on poe.ninja.".into())).into_any_element()] }
    Prices { groups: on_card(v.of, &v.groups, loaded), loaded, money, set, popups: ink.popups(), top: Some(ROWS), pick: None }.show()
}
/// Who isn't where you want them yet, or the slots worth having.
fn syndicate(s: &State, money: Money, loaded: bool) -> Vec<AnyElement> {
    let set = art(s.poe2);
    let goals = goals(&s.prefs.stars);
    let lead = |name: &str| div().flex_none().text_color(ACCENT).child(name.to_string());
    if !goals.is_empty() {
        let at = |m: &str| s.prefs.at.get(m).copied();
        let (done, open): (Vec<_>, Vec<_>) = goals.iter().partition(|g| at(&g.member) == Some(g.division));
        return std::iter::once(group(format!("Goals · {} of {} in place", done.len(), goals.len()), set).into_any_element()).chain(open.into_iter().map(|g| {
            let now = at(&g.member).and_then(|d| divisions().get(d)).map_or("where now?".into(), |d| format!("now {}", d.0));
            row().placed(SharedString::from(format!("goal-{}", g.member))).child(div().flex().flex_1().min_w_0().gap(px(4.)).child(lead(&g.member)).child(div().truncate().child(format!("→ {}", divisions()[g.division].0))))
                .child(div().flex_none().body(SM).text_color(DIM).child(now)).into_any_element()
        })).collect();
    }
    let mut out = vec![group("Most valuable slots", set).into_any_element()];
    if !loaded { out.push(skeleton("waits", 3).into_any_element()) }
    out.extend(top(&s.slots).into_iter().map(|t| row().placed(SharedString::from(format!("slot-{}", t.key())))
        .child(div().id("reward").flex().flex_1().min_w_0().gap(px(4.)).child(lead(t.member)).child(div().min_w_0().truncate().child(format!("· {}", reward_first(&t.reward)))).tooltip(tip(t.reward.clone())))
        .children(t.chaos().map(|c| money.show("price", c))).into_any_element()));
    out
}
/// PoE 1's Expedition: what each vendor's currency is worth, the one who is here on top. None is best:
/// the four don't drop in the same amounts.
fn vendors(s: &State, v: &View, money: Money, loaded: bool, ink: &Ink) -> Vec<AnyElement> {
    let set = art(s.poe2);
    let all: Vec<&Row> = v.groups.first().map(|g| g.rows.iter().collect()).unwrap_or_default();
    let here = all.iter().position(|r| r.tag.is_some() && r.tag == s.vendor);
    let week = |r: &Row| r.of.week().map(|c| div().id("week").flex().flex_none().justify_end().min_w(px(40.)).child(delta(Some(c))).tooltip(tip(WEEK)));
    let item = |r: &Row| names(div().placed(SharedString::from(r.of.name.to_string())).flex().items_center().gap(px(5.)).min_w_0(), named(&r.of), ink.popups(), Vec::new)
        .child(picture(&r.of, 18.)).child(div().min_w_0().truncate().child(r.of.name.to_string()));
    let mut out = vec![];
    if let Some(r) = here.map(|i| all[i]) {
        out.push(div().placed("vendor-here").flex().flex_none().flex_col().gap(px(3.)).mx(px(8.)).mt(px(8.)).mb(px(4.)).px(px(10.)).py(px(8.)).border_1().border_color(LINE_STRONG).rounded(px(2.)).bg(ACCENT_SOFT)
            .child(div().label(MD).text_color(ACCENT).child(format!("{} is here", r.tag.as_deref().unwrap_or_default())))
            .child(div().flex().items_center().justify_between().gap(px(8.)).body(MD).child(item(r)).child(div().flex().flex_none().items_center().gap(px(8.)).child(money.each("price", r.chaos).bold()).children(week(r)))).into_any_element());
    }
    out.push(group(if here.is_some() { "Others, each · week" } else { "Refresh currency, each · week" }, set).into_any_element());
    if !loaded { out.push(skeleton("waits", 4).into_any_element()) }
    else if all.is_empty() { out.push(faint("poe.ninja has no prices for these.").into_any_element()) }
    out.extend(all.iter().enumerate().filter(|(i, _)| Some(*i) != here).map(|(_, r)| {
        row().id(SharedString::from(format!("vendor-{}", r.of.name))).child(item(r)).children(r.tag.clone().map(|t| div().flex_none().body(SM).text_color(DIM).child(t))).child(div().flex_1()).child(money.each("price", r.chaos)).child(week(r).unwrap_or_else(|| div().id("week").flex_none().w(px(40.)))).into_any_element()
    }));
    out
}
