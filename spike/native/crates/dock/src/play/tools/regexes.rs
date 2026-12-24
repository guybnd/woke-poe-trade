//! The regex library's searches, one click from the stash.
use super::super::look::{Choice, Look};
use super::super::view::Ink;
use super::super::{Id, PlayEvent, Tool, World};
use gpui::{AnyElement, div, prelude::*};
use serde_json::Value;
use woke_ui::theme::*;
use woke_ui::widgets::{Act, tip_acts};
use crate::FAINT;

const KIND: &str = "woke-regex-library";
#[derive(Default)]
pub struct Regexes;

struct Entry { name: String, text: String, key: Option<String> }

/// What goes into the stash's search box. One term can be turned round.
pub fn effective(text: &str, negate: bool) -> String {
    let t = text.trim();
    let quoted = t.len() >= 2 && t.starts_with('"') && t.ends_with('"') && !t[1..t.len() - 1].contains('"');
    let one = quoted || (!t.is_empty() && !t.contains(|c: char| c.is_whitespace() || c == '"'));
    if !negate || !one { return text.into() }
    let inner = if quoted { &t[1..t.len() - 1] } else { t };
    if inner.starts_with('!') { format!("\"{inner}\"") } else { format!("\"!{inner}\"") }
}
fn entries(w: &World) -> Vec<Entry> {
    let s = w.settings.borrow();
    let own = s.widget(KIND);
    let list = if w.poe2() { &own["poe2"]["entries"] } else { &own["entries"] };
    list.as_array().into_iter().flatten().map(|e| {
        let text = effective(e["text"].as_str().unwrap_or(""), e["negate"] == true);
        let name = e["name"].as_str().filter(|n| !n.is_empty()).map_or(text.clone(), Into::into);
        Entry { name, text, key: e["hotkey"].as_str().map(Into::into) }
    }).collect()
}
/// Those with a key first, six at most.
fn first(mut all: Vec<Entry>) -> Vec<Entry> { all.sort_by_key(|e| e.key.is_none()); all.truncate(6); all }
fn keys_on(w: &World) -> bool { let s = w.settings.borrow(); let v = &s.widget(KIND)["enableHotkeys"]; *v == true }

impl Tool for Regexes {
    fn id(&self) -> Id { "regex-library" }
    fn look(&self, w: &World) -> Look {
        let all = entries(w);
        let show = !all.is_empty() && w.zone.at_home() && w.settings.borrow().widget_on(KIND);
        let keyed = all.iter().any(|e| e.key.is_some());
        let mut menu: Vec<Choice> = first(all).into_iter().take(3).map(|e| Choice::new(format!("Search stash: {}", e.name), "fas fa-search", "search").arg(e.text)).collect();
        if keyed { menu.push(Choice::new("Entry hotkeys", "far fa-keyboard", "keys").checked(keys_on(w))) }
        Look { wm_id: super::window(w, KIND), menu, ..Look::of(w.facts, "regex-library", "Regex library", show) }
    }
    fn card(&self, w: &World, ink: &Ink) -> AnyElement {
        let on = keys_on(w);
        div().pt(ink.px(4.)).pb(ink.px(6.)).children(first(entries(w)).into_iter().enumerate().map(|(i, e)| {
            let row = ink.row(8.).h(woke_ui::look::tall(28. * ink.z)).px(ink.px(12.)).border_b_1().border_color(ca(0x8a7040, 0.35)).hover(|s| s.bg(ACCENT_SOFT)).child(ink.sign("fa-search", 11.).text_color(FAINT))
                .child(div().flex_1().min_w_0().truncate().child(e.name)).children(e.key.filter(|_| on).map(|k| ink.keys(&k)));
            ink.does(row, ("entry", i), "search", &e.text).tooltip(tip_acts(e.text, vec![(Act::Click, "Search stash".into())], None))
        })).into_any_element()
    }
    fn act(&mut self, act: &str, arg: &str, w: &mut World) {
        match act {
            "search" => w.say(PlayEvent::Search(arg.into())),
            "keys" => { let on = !keys_on(w); w.change(|s| if let Some(own) = s.widget_mut(KIND) { own["enableHotkeys"] = Value::Bool(on) }) }
            _ => {}
        }
    }
}
