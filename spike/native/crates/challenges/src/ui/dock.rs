//! Your next league challenges over the game, from when the guide was last read.
use crate::KIND;
use crate::feature::{Challenges, Do};
use crate::progress::{is_of, league, part};
use gpui::{AnyElement, IntoElement, SharedString, div, prelude::*, relative};
use woke_dock::play::look::{Choice, Look};
use woke_dock::play::{Id, Ink, Tool, World};
use woke_feature::Handle;
use woke_net::prices::units::ago_phrase;
use woke_ui::parts::look::*;
use woke_ui::places::Placed as _;
use woke_ui::widgets::{tip, whole};

pub struct ChallengesIcon(Handle<Challenges>);
impl ChallengesIcon {
    pub fn new(of: Handle<Challenges>) -> ChallengesIcon { ChallengesIcon(of) }
    fn fresh(&self, w: &World) -> bool {
        let s = w.settings.borrow();
        let own = s.widget(KIND);
        own["summary"].is_object() && is_of(own["summaryLeague"].as_str().unwrap_or(""), &w.league)
    }
}
impl Tool for ChallengesIcon {
    fn id(&self) -> Id { "challenges" }
    fn look(&self, w: &World) -> Look {
        let s = w.settings.borrow();
        let own = s.widget(KIND);
        Look {
            badge: own["summary"]["done"].as_i64().filter(|_| self.fresh(w)).map(|n| n.to_string()), wm_id: Some(w.window(KIND)),
            menu: vec![Choice::new("Sync from Your Profile", "fas fa-sync-alt", "sync"), Choice::new("Open in Your Browser", "fas fa-external-link-alt", "browser")],
            ..Look::of(w.facts, "challenges", "Challenges", own["dockIcon"] == true && s.widget_on(KIND))
        }
    }
    fn card(&self, w: &World, ink: &Ink) -> AnyElement {
        let s = w.settings.borrow();
        let own = s.widget(KIND);
        let sum = &own["summary"];
        let head = |key: String| ink.row(6.).justify_between().px(ink.px(12.)).pt(ink.px(6.)).pb(ink.px(4.)).child(div().text_size(ink.px(11.5)).text_color(DIM).child(key));
        if !sum.is_object() { return div().id("unread").tooltip(tip("Open the guide to read them")).px(ink.px(12.)).py(ink.px(6.)).text_size(ink.px(11.5)).text_color(DIM).child("No challenges read yet").into_any_element() }
        if !self.fresh(w) { return head(league(&w.league).unwrap_or(&w.league).to_string()).placed("new-league").tooltip(tip("A new league started: open the guide to see its challenges")).child(ink.chip().child("0")).into_any_element() }
        let next = sum["next"].as_array().cloned().unwrap_or_default();
        let synced = own["lastSynced"].as_f64().filter(|t| *t > 0.).map(|t| ago_phrase(Some(t), w.now))
            .map(|t| ink.chip().child(ink.sign("fa-sync-alt", 11.)).child(t.clone()).placed("synced").tooltip(tip(format!("Synced from your profile {t}. The list is from when you last opened the guide."))));
        let none = next.is_empty().then(|| div().px(ink.px(12.)).py(ink.px(2.)).child(format!("All {} done.", sum["total"])));
        div().pb(ink.px(4.)).child(head("Next".into()).children(synced)).children(next.into_iter().map(|c| {
            let (have, need) = (c["have"].as_i64(), c["need"].as_i64());
            let part = part(false, have, need).map(|p| p as f32);
            ink.row(6.).relative().pl(ink.px(6.)).pr(ink.px(12.)).pt(ink.px(2.)).pb(ink.px(2.))
                .child(div().w(ink.px(19.)).flex_none().child(div().size(ink.px(10.)).rounded_full().border(ink.px(1.)).border_color(DIM)))
                .child(whole(SharedString::from(format!("name-{}", c["n"])), format!("{} {}", c["n"], c["name"].as_str().unwrap_or(""))).flex_1())
                .children(need.map(|n| div().num(ink.px(11.5)).text_color(if part.is_some() { FG } else { DIM }).child(format!("{}/{n}", c["have"]))))
                .children(part.map(|p| div().absolute().left(ink.px(6.)).right(ink.px(8.)).bottom(ink.px(1.)).h(ink.px(3.)).child(div().h_full().w(relative(p)).rounded(ink.px(2.)).bg(ACCENT))))
        })).children(none).into_any_element()
    }
    fn act(&mut self, act: &str, _: &str, _: &mut World) {
        self.0.act(match act { "sync" => Do::OpenSync, "browser" => Do::Browser, _ => return })
    }
}
