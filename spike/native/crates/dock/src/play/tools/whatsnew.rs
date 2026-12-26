//! What's new: after an update, a line for each new thing until it's shown or
//! dismissed, and one thing a day worth knowing. Ported from WhatsNew.vue,
//! tab-bar/news.ts, news-groups.ts and worth-knowing.ts.
use woke_ui::parts::moves::Folds as _;
use super::super::facts::{Facts, News};
use super::super::look::{Choice, Look};
use super::super::view::Ink;
use super::super::zone::Kind;
use super::super::{Id, PlayEvent, Tool, World};
use crate::tool_icon;
use gpui::{AnyElement, Div, div, prelude::*};
use serde_json::{Value, json};
use woke_base::time::{days_from_civil, utc_date};
use woke_settings::Settings;
use woke_ui::theme::*;
use woke_ui::widgets::{tip, whole};
use crate::FAINT;

/// A line shows for the release it came in and the next one.
const RELEASES: u32 = 2;
fn three(v: &str) -> Option<[u32; 3]> {
    let mut n = v.split('.').map(|p| p.parse().ok());
    let all = [n.next()??, n.next()??, n.next()??];
    n.next().is_none().then_some(all)
}
/// A new league starts the count again; a version that isn't a release ends nothing.
pub fn expired(since: &str, version: &str) -> bool {
    match (three(version), three(since)) {
        // A line of this app isn't news in the one before it, whose numbers all start with 1.
        (Some(v), Some(s)) if v[0] == 1 && s[0] >= 2 => true,
        (Some(v), Some(s)) if v[0] != 0 => if v[..2] == s[..2] { v[2] >= s[2] + RELEASES } else { v[..2] > s[..2] && v[2] >= RELEASES - 1 },
        _ => false,
    }
}

pub struct Lines { pub key: String, pub name: String, pub topic: Option<String>, pub lines: Vec<&'static News> }
/// By tool, price check's by topic too; the one with the newest line first.
pub fn groups(lines: &[&'static News]) -> Vec<Lines> {
    let mut all: Vec<Lines> = vec![];
    for &n in lines {
        let key = n.topic.as_ref().map_or(n.wm_type.clone(), |t| format!("{}:{t}", n.wm_type));
        match all.iter_mut().find(|g| g.key == key) { Some(g) => g.lines.push(n), None => all.push(Lines { key, name: n.name.clone(), topic: n.topic.clone(), lines: vec![n] }) }
    }
    all
}
/// "New: a Planner tab…" reads "A Planner tab…" under the tool's name.
fn sentence(note: &str) -> String {
    woke_base::text::capital(note.strip_prefix("New: ").unwrap_or(note))
}
fn has(v: &Value, id: &str) -> bool { v.as_array().is_some_and(|a| a.iter().any(|x| x == id)) }
fn add(v: &mut Value, id: &str) {
    if !v.is_array() { *v = json!([]) }
    if !has(v, id) { v.as_array_mut().unwrap().push(id.into()) }
}

pub fn unseen(s: &Settings, facts: &'static Facts) -> Vec<&'static News> {
    let woke = &s.value["woke"];
    // Before setup's end nothing is new.
    if woke["setupDone"] != true || woke["newsOff"] == true || has(&woke["dock"]["hidden"], "whats-new") { return vec![] }
    facts.news.iter().filter(|n| !expired(&n.since, &facts.version) && !has(&woke["seenNews"], &n.id)).collect()
}
pub fn mark_seen(s: &mut Settings, id: &str) { add(&mut s.value["woke"]["seenNews"], id) }

#[derive(Default)]
pub struct WhatsNew { /** The group opened or, empty, all folded; this time only. */ picked: Option<String>, /** Signed in to pathofexile.com. None: not known yet, and no line is picked before. */ signed: Option<bool>, /** Has a build in this game's list. */ builds: bool }

/// Days after the first start before the first line worth knowing.
const WORTH_AFTER: i64 = 2;
fn day(d: &str) -> Option<i64> {
    let mut n = d.split('-').map(|p| p.parse::<i64>().ok());
    Some(days_from_civil(n.next()??, n.next()??, n.next()??))
}
/// Brings the line of the day up to date (worth-knowing.ts refreshWorth). True: `h` changed.
fn refresh(h: &mut Value, today: &str, all: &[News], fits: impl Fn(&News, &Value) -> bool) -> bool {
    if h["off"] == true { return false }
    let Some(since) = h["since"].as_str().filter(|s| !s.is_empty()) else { h["since"] = today.into(); return true };
    if let (Some(a), Some(b)) = (day(since), day(today)) && b - a < WORTH_AFTER { return false }
    if h["wk"]["day"] == today { return false }
    // The one there waits until it's shown or dismissed, and its day moves on with it: the next comes the day after it went.
    let kept = all.iter().find(|n| h["wk"]["id"] == n.id.as_str() && fits(n, h));
    match kept.or_else(|| all.iter().find(|n| fits(n, h))) {
        Some(n) => { h["wk"] = json!({ "id": n.id, "day": today }); true }
        None => h.as_object_mut().is_some_and(|h| h.remove("wk").is_some()),
    }
}

impl WhatsNew {
    fn unseen(w: &World) -> Vec<&'static News> { unseen(&w.settings.borrow(), w.facts) }
    /// Whether a line worth knowing is one for this player now.
    fn fits(&self, n: &News, hints: &Value, lines: &[&News], s: &Settings, poe2: bool) -> bool {
        let gone = |id: &str| has(&hints["done"], id);
        !gone(&n.id) && !n.retired_by.as_deref().is_some_and(gone) && !n.same_as.as_ref().is_some_and(|a| lines.iter().any(|l| l.id == *a)) && (!n.by_name || !poe2) && (!n.reader || self.signed == Some(true)) && s.widget_on(&n.wm_type)
    }
    /// Never in a map.
    fn place_ok(w: &World) -> bool { w.active || matches!(w.zone.kind, None | Some(Kind::Town | Kind::Hideout)) }
    /// The day's line, picked at the start, as the overlay opens, and on reaching town or a hideout.
    fn pick(&self, w: &mut World) {
        if self.signed.is_none() || !Self::place_ok(w) { return }
        let mut hints = {
            let s = w.settings.borrow();
            let woke = &s.value["woke"];
            if woke["setupDone"] != true || woke["newsOff"] == true || has(&woke["dock"]["hidden"], "whats-new") { return }
            woke["hints"].clone()
        };
        if !hints.is_object() { hints = json!({}) }
        let (lines, today) = (Self::unseen(w), Self::today(w));
        if !{ let s = w.settings.borrow(); refresh(&mut hints, &today, &w.facts.worth, |n, h| self.fits(n, h, &lines, &s, w.poe2())) } { return }
        w.change(|s| {
            let h = &mut s.value["woke"]["hints"];
            if !h.is_object() { *h = json!({}) }
            for k in ["since", "wk"] { if hints[k].is_null() { h.as_object_mut().unwrap().remove(k); } else { h[k] = hints[k].take() } }
        });
    }
    /// On this PC's clock.
    fn today(w: &World) -> String { utc_date(w.now + w.offset * 60_000.) }
    /// Whether Show me has somewhere to go.
    fn shows(&self, n: &News) -> bool {
        n.show && (n.wm_type != "woke-net-worth" || self.signed == Some(true) || n.id == "net-worth-default") && (n.needs.as_deref() != Some("build") || self.builds)
    }
    fn worth(&self, w: &World, lines: &[&News]) -> Option<&'static News> {
        let s = w.settings.borrow();
        let (woke, hints) = (&s.value["woke"], &s.value["woke"]["hints"]);
        if !woke.is_object() || woke["newsOff"] == true || hints["off"] == true || has(&woke["dock"]["hidden"], "whats-new") { return None }
        if !Self::place_ok(w) { return None }
        let f: &'static Facts = w.facts;
        let n = f.worth.iter().find(|n| hints["wk"]["id"] == n.id.as_str())?;
        (self.fits(n, hints, lines, &s, w.poe2()) && self.shows(n)).then_some(n)
    }
    fn open(&self, w: &World, groups: &[Lines]) -> Option<String> {
        let saved = w.settings.borrow().value["woke"]["newsOpen"].as_str().map(str::to_owned);
        match self.picked.clone().or(saved) {
            Some(k) if k.is_empty() || groups.iter().any(|g| g.key == k && g.lines.len() > 1) => Some(k),
            _ => groups.iter().find(|g| g.lines.len() > 1).map(|g| g.key.clone()),
        }
    }
    fn seen(w: &mut World, ids: &[String]) {
        if ids.is_empty() { return }
        let today = Self::today(w);
        w.change(|s| {
            let woke = &mut s.value["woke"];
            if !woke.is_object() { *woke = json!({}) }
            for id in ids {
                if !id.starts_with("wk-") { add(&mut woke["seenNews"], id); continue }
                // Once, like a tip. The next one comes tomorrow.
                if !woke["hints"].is_object() { woke["hints"] = json!({}) }
                add(&mut woke["hints"]["done"], id);
                if woke["hints"]["wk"]["id"] == id.as_str() { woke["hints"]["wk"]["day"] = today.clone().into() }
            }
        });
    }
}
/// A note's keys as key caps; Ctrl + Space as the player's own key for Search.
fn note(ink: &Ink, text: &str, key: Option<&str>) -> Div {
    let mut d = div().flex().flex_wrap().items_center().gap_x(ink.px(3.5));
    let mut rest = text;
    while !rest.is_empty() {
        let next = ["Ctrl + Space", "Ctrl + Click", "Right-click"].iter().filter_map(|k| Some((rest.find(k)?, *k))).min();
        let (words, cap) = match next { Some((at, k)) => { let t = &rest[..at]; rest = &rest[at + k.len()..]; (t, Some(k)) } None => (std::mem::take(&mut rest), None) };
        d = d.children(words.split_whitespace().map(str::to_owned).collect::<Vec<_>>());
        d = match (cap, key) {
            (Some("Ctrl + Space"), Some(k)) => d.child(ink.row(4.).child(ink.sign("fa-search", 11.).text_color(ACCENT)).child(ink.keys(k))),
            (Some(k @ "Ctrl + Space"), None) => d.child(k),
            (Some(k), _) => d.child(ink.keys(k)),
            _ => d,
        };
    }
    d
}

impl Tool for WhatsNew {
    fn id(&self) -> Id { "whats-new" }
    fn look(&self, w: &World) -> Look {
        let lines = Self::unseen(w);
        let n = lines.len() + usize::from(self.worth(w, &lines).is_some());
        Look {
            badge: Some(n.to_string()), wake: n as u32, card_width: 384., pinnable: true,
            head: Some(Choice::new("Dismiss all", "fas fa-check-double", "all")),
            menu: vec![Choice::new("Dismiss all", "fas fa-check", "all"), Choice::new("Turn off What's new", "fas fa-bell-slash", "off")],
            ..Look::of(w.facts, "whats-new", "What's new", n > 0)
        }
    }
    fn card(&self, w: &World, ink: &Ink) -> AnyElement {
        let lines = Self::unseen(w);
        let worth = self.worth(w, &lines);
        let groups = groups(&lines);
        let open = self.open(w, &groups);
        let key = w.settings.borrow().widget("woke-search")["hotkey"].as_str().filter(|k| !k.is_empty()).map(str::to_owned);
        let name = |kind: &str, name: &str, topic: Option<&str>| {
            let i = w.facts.tool_icons.get(kind);
            ink.row(5.).flex_none().label(ink.px(13.)).text_color(ACCENT).child(tool_icon(i.and_then(|i| i.art.as_deref()), i.map_or("fa-window-maximize", |i| &i.fa), 16. * ink.z, 13. * ink.z)).child(name.to_owned())
                .children(topic.map(|t| div().opacity(0.8).child(format!("· {t}"))))
        };
        let ghost = |d: Div| d.flex_none().flex().items_center().h(woke_ui::look::tall(22. * ink.z)).px(ink.px(8.)).rounded(ink.px(2.)).label(ink.px(13.)).text_color(c(0xab774c));
        let cross = |id: String, act: &str, arg: &str| ink.does(ghost(ink.row(0.)).child(ink.sign("fa-times", 11.)), gpui::SharedString::from(id), act, arg).hover(|s| s.text_color(c(0xf0dcb2)));
        let line = |n: &News, head: Option<Div>, text: AnyElement| ink.row(4.).child(ink.col(1.).flex_1().min_w_0().children(head).child(text))
            .children(self.shows(n).then(|| ink.does(ghost(div()).child("Show me"), gpui::SharedString::from(format!("show-{}", n.id)), "show", &n.id).hover(|s| s.text_color(c(0xf0dcb2)))))
            .child(cross(format!("seen-{}", n.id), "seen", &n.id).tooltip(tip("Dismiss")));
        let mut out: Vec<Div> = groups.iter().map(|g| {
            let many = g.lines.len() > 1;
            let on = many && open.as_deref() == Some(&g.key);
            let head = many.then(|| ink.row(4.).child(ink.does(ink.row(6.).flex_1().min_w_0().py(ink.px(1.)), gpui::SharedString::from(format!("fold-{}", g.key)), "fold", &g.key).folds(on)
                .child(div().w(ink.px(10.)).flex_none().text_color(FAINT).child(ink.sign(if on { "fa-chevron-down" } else { "fa-chevron-right" }, 10.)))
                .child(name(&g.lines[0].wm_type, &g.name, g.topic.as_deref()))
                .child(div().flex_none().text_size(ink.px(10.5)).px(ink.px(6.)).rounded(ink.px(8.)).border_1().border_color(LINE).child(g.lines.len().to_string()))
                .children((!on).then(|| whole("note", sentence(&g.lines[0].note)).flex_1().text_size(ink.px(11.5)).text_color(FAINT))))
                .child(cross(format!("group-{}", g.key), "group", &g.key).tooltip(tip(format!("Dismiss these {}", g.lines.len())))));
            let list = (!many || on).then(|| ink.col(6.).pl(ink.px(16.)).when(many, |d| d.pt(ink.px(4.))).children(g.lines.iter().map(|n| line(n, (!many).then(|| name(&n.wm_type, &n.name, None)), sentence(&n.note).into_any_element()))));
            div().children(head).children(list)
        }).collect();
        if let Some(n) = worth { out.push(div().child(ink.col(6.).pl(ink.px(16.)).child(line(n, Some(name(&n.wm_type, &n.name, Some("Worth knowing"))), note(ink, &n.note, key.as_deref()).into_any_element())))) }
        if !groups.is_empty() { out.push(div().pl(ink.px(16.)).text_size(ink.px(11.5)).text_color(FAINT).child(format!("Version {}, made for {}", w.facts.version, super::super::facts::made_for()))) }
        ink.col(6.).px(ink.px(12.)).pt(ink.px(6.)).pb(ink.px(8.)).children(out.into_iter().enumerate().map(|(i, d)| d.when(i > 0, |d| d.border_t_1().border_color(LINE_SOFT).pt(ink.px(6.))))).into_any_element()
    }
    fn changed(&mut self, w: &mut World) { self.pick(w) }
    fn overlay(&mut self, on: bool, w: &mut World) { if on { self.pick(w) } }
    fn moved(&mut self, w: &mut World) { self.pick(w) }
    /// "signed": in to pathofexile.com, or not. "builds": the player has one in this game.
    fn told(&mut self, what: &str, v: &Value, w: &mut World) {
        match what {
            "signed" => { self.signed = Some(v == true); self.pick(w) }
            "builds" => self.builds = v == true,
            _ => {}
        }
    }
    fn act(&mut self, act: &str, arg: &str, w: &mut World) {
        let lines = Self::unseen(w);
        match act {
            "all" => {
                let ids: Vec<String> = lines.iter().copied().chain(self.worth(w, &lines)).map(|n| n.id.clone()).collect();
                Self::seen(w, &ids);
            }
            "group" => { let ids: Vec<String> = groups(&lines).into_iter().filter(|g| g.key == arg).flat_map(|g| g.lines).map(|n| n.id.clone()).collect(); Self::seen(w, &ids) }
            "seen" => Self::seen(w, &[arg.into()]),
            "show" => { Self::seen(w, &[arg.into()]); w.say(PlayEvent::ShowNews(arg.into())) }
            "fold" => {
                let shut = self.open(w, &groups(&lines)).as_deref() == Some(arg);
                self.picked = Some(if shut { String::new() } else { arg.into() });
                // One opened is remembered; folding it all forgets, so the newest opens next time.
                w.change(|s| s.value["woke"]["newsOpen"] = if shut { Value::Null } else { arg.into() });
            }
            "off" => {
                let ids: Vec<String> = w.facts.news.iter().map(|n| n.id.clone()).collect();
                Self::seen(w, &ids);
                w.change(|s| s.value["woke"]["newsOff"] = true.into());
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use woke_settings::Game;
    /// Day after day, as today's app (worth-knowing.test.ts).
    #[test]
    fn a_line_a_day_worth_knowing() {
        let all = &Facts::of(Game::Poe1).worth;
        let mut h = json!({});
        let mut on = |h: &mut Value, day: &str| { let new = refresh(h, day, all, |n, h| !has(&h["done"], &n.id)); (new, h["wk"]["id"].as_str().map(str::to_owned)) };
        assert_eq!(on(&mut h, "2026-12-30"), (true, None));
        assert_eq!(h["since"], "2026-12-30");
        assert_eq!(on(&mut h, "2026-12-31"), (false, None));
        let first = Some(all[0].id.clone());
        assert_eq!(on(&mut h, "2027-01-01"), (true, first.clone()), "the third day");
        assert_eq!(on(&mut h, "2027-01-01"), (false, first.clone()));
        assert_eq!(on(&mut h, "2027-01-05"), (true, first.clone()), "it waits to be seen");
        h["done"] = json!([all[0].id]);
        assert_eq!(on(&mut h, "2027-01-05"), (false, first), "no second one that day");
        assert_eq!(on(&mut h, "2027-01-06"), (true, Some(all[1].id.clone())));
        h["done"] = all.iter().map(|n| n.id.clone()).collect();
        assert_eq!(on(&mut h, "2027-01-07"), (true, None));
        assert_eq!(on(&mut h, "2027-01-08"), (false, None));
        h["off"] = true.into();
        assert_eq!(on(&mut h, "2027-02-08"), (false, None));
    }
    #[test]
    fn a_sample_has_what_it_shows() {
        for g in [Game::Poe1, Game::Poe2] {
            let f = Facts::of(g);
            for n in f.news.iter().chain(&f.worth) {
                if let Some(c) = &n.check { assert!(n.spot.is_some() && !c.name.is_empty(), "{}", n.id) }
            }
            assert!(f.news.iter().any(|n| n.check.is_some()) && f.worth.iter().any(|n| n.search.is_some()));
        }
    }
}
