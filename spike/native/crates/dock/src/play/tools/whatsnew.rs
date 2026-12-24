//! What's new: after an update, a line for each new thing until it's shown or
//! dismissed, and one thing a day worth knowing. Ported from WhatsNew.vue,
//! tab-bar/news.ts, news-groups.ts and worth-knowing.ts.
use super::super::facts::{Facts, News};
use super::super::look::{Choice, Look};
use super::super::view::Ink;
use super::super::zone::Kind;
use super::super::{Id, PlayEvent, Tool, World};
use crate::tool_icon;
use gpui::{AnyElement, Div, div, prelude::*};
use serde_json::{Value, json};
use woke_settings::Settings;
use woke_ui::theme::*;
use woke_ui::widgets::tip;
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
    let s = note.strip_prefix("New: ").unwrap_or(note);
    let mut c = s.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().chain(c).collect())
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
pub struct WhatsNew { /** The group opened or, empty, all folded; this time only. */ picked: Option<String> }

impl WhatsNew {
    fn unseen(w: &World) -> Vec<&'static News> { unseen(&w.settings.borrow(), w.facts) }
    /// The page picks the day's line; here it's only checked that it still fits.
    fn worth(w: &World, lines: &[&News]) -> Option<&'static News> {
        let s = w.settings.borrow();
        let (woke, hints) = (&s.value["woke"], &s.value["woke"]["hints"]);
        if !woke.is_object() || woke["newsOff"] == true || hints["off"] == true || has(&woke["dock"]["hidden"], "whats-new") { return None }
        // Never in a map.
        if !w.active && !matches!(w.zone.kind, None | Some(Kind::Town | Kind::Hideout)) { return None }
        let f: &'static Facts = w.facts;
        let n = f.worth.iter().find(|n| hints["wk"]["id"] == n.id.as_str())?;
        let gone = |id: &str| has(&hints["done"], id);
        let fits = !gone(&n.id) && !n.retired_by.as_deref().is_some_and(gone) && !n.same_as.as_ref().is_some_and(|a| lines.iter().any(|l| l.id == *a)) && (!n.by_name || !w.poe2()) && s.widget_on(&n.wm_type);
        (fits && n.show).then_some(n)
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
        let today = day(w.now + w.offset * 60_000.);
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
/// "2026-12-24", of a time already moved to this PC's zone.
fn day(ms: f64) -> String {
    let z = (ms / 86_400_000.).floor() as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    format!("{:04}-{m:02}-{:02}", yoe + era * 400 + i64::from(m <= 2), doy - (153 * mp + 2) / 5 + 1)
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
        let n = lines.len() + usize::from(Self::worth(w, &lines).is_some());
        Look {
            badge: Some(n.to_string()), wake: n as u32, card_width: 384., pinnable: true,
            head: Some(Choice::new("Dismiss all", "fas fa-check-double", "all")),
            menu: vec![Choice::new("Dismiss all", "fas fa-check", "all"), Choice::new("Turn off What's new", "fas fa-bell-slash", "off")],
            ..Look::of(w.facts, "whats-new", "What's new", n > 0)
        }
    }
    fn card(&self, w: &World, ink: &Ink) -> AnyElement {
        let lines = Self::unseen(w);
        let worth = Self::worth(w, &lines);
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
            .children(n.show.then(|| ink.does(ghost(div()).child("Show me"), gpui::SharedString::from(format!("show-{}", n.id)), "show", &n.id).hover(|s| s.text_color(c(0xf0dcb2)))))
            .child(cross(format!("seen-{}", n.id), "seen", &n.id).tooltip(tip("Dismiss")));
        let mut out: Vec<Div> = groups.iter().map(|g| {
            let many = g.lines.len() > 1;
            let on = many && open.as_deref() == Some(&g.key);
            let head = many.then(|| ink.row(4.).child(ink.does(ink.row(6.).flex_1().min_w_0().py(ink.px(1.)), gpui::SharedString::from(format!("fold-{}", g.key)), "fold", &g.key)
                .child(div().w(ink.px(10.)).flex_none().text_color(FAINT).child(ink.sign(if on { "fa-chevron-down" } else { "fa-chevron-right" }, 10.)))
                .child(name(&g.lines[0].wm_type, &g.name, g.topic.as_deref()))
                .child(div().flex_none().text_size(ink.px(10.5)).px(ink.px(6.)).rounded(ink.px(8.)).border_1().border_color(LINE).child(g.lines.len().to_string()))
                .children((!on).then(|| div().flex_1().min_w_0().truncate().text_size(ink.px(11.5)).text_color(FAINT).child(sentence(&g.lines[0].note)))))
                .child(cross(format!("group-{}", g.key), "group", &g.key).tooltip(tip(format!("Dismiss these {}", g.lines.len())))));
            let list = (!many || on).then(|| ink.col(6.).pl(ink.px(16.)).when(many, |d| d.pt(ink.px(4.))).children(g.lines.iter().map(|n| line(n, (!many).then(|| name(&n.wm_type, &n.name, None)), sentence(&n.note).into_any_element()))));
            div().children(head).children(list)
        }).collect();
        if let Some(n) = worth { out.push(div().child(ink.col(6.).pl(ink.px(16.)).child(line(n, Some(name(&n.wm_type, &n.name, Some("Worth knowing"))), note(ink, &n.note, key.as_deref()).into_any_element())))) }
        ink.col(6.).px(ink.px(12.)).pt(ink.px(6.)).pb(ink.px(8.)).children(out.into_iter().enumerate().map(|(i, d)| d.when(i > 0, |d| d.border_t_1().border_color(LINE_SOFT).pt(ink.px(6.))))).into_any_element()
    }
    fn act(&mut self, act: &str, arg: &str, w: &mut World) {
        let lines = Self::unseen(w);
        match act {
            "all" => {
                let ids: Vec<String> = lines.iter().copied().chain(Self::worth(w, &lines)).map(|n| n.id.clone()).collect();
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
#[test]
fn days() { assert_eq!((day(1_766_532_600_000.), day(0.), day(951_782_400_000.)), ("2025-12-23".into(), "1970-01-01".into(), "2000-02-29".into())) }
