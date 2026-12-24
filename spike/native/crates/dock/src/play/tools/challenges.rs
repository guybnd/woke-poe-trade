//! Your next league challenges, from when you last opened the guide.
use super::super::look::{Choice, Look};
use super::super::view::Ink;
use super::super::{Id, PlayEvent, Tool, World};
use gpui::{AnyElement, SharedString, div, prelude::*, relative};
use serde_json::json;
use woke_ui::places::Placed as _;
use woke_ui::theme::*;
use woke_ui::widgets::{tip, whole};
use crate::DIM;

const KIND: &str = "woke-challenges";
#[derive(Default)]
pub struct Challenges;

/// The league whose challenges these are; none for Standard and private leagues.
fn league(id: &str) -> Option<String> {
    let low = id.to_ascii_lowercase();
    let private = low.split("(pl").skip(1).any(|r| { let n = r.bytes().take_while(u8::is_ascii_digit).count(); n > 0 && r[n..].starts_with(')') });
    if private || matches!(low.as_str(), "" | "standard" | "hardcore" | "ssf standard" | "ssf hardcore" | "ruthless") { return None }
    let mut own = id;
    while let Some(p) = ["hardcore ", "hc ", "ssf ", "ruthless "].iter().find(|p| own.get(..p.len()).is_some_and(|s| s.eq_ignore_ascii_case(p))) { own = &own[p.len()..] }
    Some(own.trim().into()).filter(|s: &String| !s.is_empty())
}
/// "just now", "4m ago".
pub fn ago(then: f64, now: f64) -> String {
    match ((now - then) / 1000.).max(0.) as u64 { 0..60 => "just now".into(), s @ 60..3600 => format!("{}m ago", s / 60), s @ 3600..86400 => format!("{}h ago", s / 3600), s => format!("{}d ago", s / 86400) }
}
impl Challenges {
    fn fresh(&self, w: &World) -> bool {
        let s = w.settings.borrow();
        let own = s.widget(KIND);
        own["summary"].is_object() && match (league(own["summaryLeague"].as_str().unwrap_or("")), league(&w.league)) { (Some(a), Some(b)) => a == b, _ => true }
    }
}
impl Tool for Challenges {
    fn id(&self) -> Id { "challenges" }
    fn look(&self, w: &World) -> Look {
        let s = w.settings.borrow();
        let own = s.widget(KIND);
        Look {
            badge: own["summary"]["done"].as_i64().filter(|_| self.fresh(w)).map(|n| n.to_string()), wm_id: own["wmId"].as_i64(),
            menu: vec![Choice::new("Sync from your profile", "fas fa-sync-alt", "sync"), Choice::new("Open in your browser", "fas fa-external-link-alt", "browser")],
            ..Look::of(w.facts, "challenges", "Challenges", own["dockIcon"] == true && s.widget_on(KIND))
        }
    }
    fn card(&self, w: &World, ink: &Ink) -> AnyElement {
        let s = w.settings.borrow();
        let own = s.widget(KIND);
        let sum = &own["summary"];
        let head = |key: String| ink.row(6.).justify_between().px(ink.px(12.)).pt(ink.px(6.)).pb(ink.px(4.)).child(div().text_size(ink.px(11.5)).text_color(DIM).child(key));
        if !sum.is_object() { return div().px(ink.px(12.)).py(ink.px(6.)).text_size(ink.px(11.5)).text_color(DIM).child("Open the guide once to see your next challenges.").into_any_element() }
        if !self.fresh(w) { return head(league(&w.league).unwrap_or(w.league.clone())).placed("new-league").tooltip(tip("A new league started: open the guide to see its challenges")).child(ink.chip().child("0")).into_any_element() }
        let next = sum["next"].as_array().cloned().unwrap_or_default();
        let synced = own["lastSynced"].as_f64().filter(|t| *t > 0.).map(|t| ago(t, w.now))
            .map(|t| ink.chip().child(ink.sign("fa-sync-alt", 11.)).child(t.clone()).placed("synced").tooltip(tip(format!("Synced from your profile {t}. The list is from when you last opened the guide."))));
        let none = next.is_empty().then(|| div().px(ink.px(12.)).py(ink.px(2.)).child(format!("All {} done.", sum["total"])));
        div().pb(ink.px(4.)).child(head("Next".into()).children(synced)).children(next.into_iter().map(|c| {
            let (have, need) = (c["have"].as_f64(), c["need"].as_f64());
            let part = have.zip(need).filter(|(h, n)| *h > 0. && *n > 0. && c["done"] != true).map(|(h, n)| (h / n).min(1.) as f32);
            ink.row(6.).relative().pl(ink.px(6.)).pr(ink.px(12.)).pt(ink.px(2.)).pb(ink.px(2.))
                .child(div().w(ink.px(19.)).flex_none().child(div().size(ink.px(10.)).rounded_full().border(ink.px(1.)).border_color(DIM)))
                .child(whole(SharedString::from(format!("name-{}", c["n"])), format!("{} {}", c["n"], c["name"].as_str().unwrap_or(""))).flex_1())
                .children(need.map(|n| div().num(ink.px(11.5)).text_color(if part.is_some() { FG } else { DIM }).child(format!("{}/{n}", c["have"]))))
                .children(part.map(|p| div().absolute().left(ink.px(6.)).right(ink.px(8.)).bottom(ink.px(1.)).h(ink.px(3.)).child(div().h_full().w(relative(p)).rounded(ink.px(2.)).bg(ACCENT))))
        })).children(none).into_any_element()
    }
    fn act(&mut self, act: &str, _: &str, w: &mut World) {
        // Both are the window's own work: its page does them.
        let own = match act { "sync" => "Sync from your profile", "browser" => "Open in your browser", _ => return };
        w.say(PlayEvent::Page(json!({ "id": "challenges", "do": "menu", "arg": own })));
        if act == "sync" && let Some(id) = super::window(w, KIND) { w.say(PlayEvent::Open(id)) }
    }
}
