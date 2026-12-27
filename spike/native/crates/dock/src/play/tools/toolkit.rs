//! Something of the app's own is wrong: a key another program holds, the
//! game's log not found. Nothing wrong, no icon.
use super::super::look::{Choice, Led, Look, Tone};
use super::super::view::Ink;
use super::super::{Id, PlayEvent, Tool, World};
use gpui::{AnyElement, prelude::*};
use serde_json::Value;
use woke_ui::theme::*;
use crate::FAINT;

#[derive(Default)]
pub struct Toolkit { /** Key and text, the hotkeys' first. */ lines: Vec<(String, String)>, seen: Vec<String>, wake: u32 }

/// What the app finds out by itself (app/src/overlay/health.rs).
const OWN: [&str; 4] = ["hotkeys", "client-log", "game-settings", "pob-active-build"];
/// The page of the settings that fixes it.
fn page(key: &str) -> Option<&'static str> {
    match key { "hotkeys" => Some("Hotkeys"), "client-log" | "game-settings" => Some("Game & league"), _ => None }
}
impl Tool for Toolkit {
    fn id(&self) -> Id { "toolkit" }
    fn look(&self, w: &World) -> Look {
        let mut menu = vec![Choice::new("Copy the problems", "far fa-copy", "copy"), Choice::new("Open Hotkeys", "far fa-keyboard", "go").arg("Hotkeys")];
        if self.lines.iter().any(|l| page(&l.0) == Some("Game & league")) { menu.push(Choice::new("Open Game & league", "fas fa-gamepad", "go").arg("Game & league")) }
        Look {
            badge: Some(self.lines.len().to_string()), tone: Tone::Down, led: Some(Led::Error), card_width: 352., menu, wake: self.wake,
            ..Look::of(w.facts, "toolkit", "Toolkit", !self.lines.is_empty())
        }
    }
    fn card(&self, _: &World, ink: &Ink) -> AnyElement {
        ink.col(4.).px(ink.px(12.)).pt(ink.px(6.)).pb(ink.px(8.)).children(self.lines.iter().enumerate().map(|(i, (key, text))| {
            let line = ink.row(6.).items_start().text_color(DOWN).child(ink.sign("fa-exclamation-triangle", 11.).mt(ink.px(3.))).child(gpui::div().flex_1().min_w_0().child(text.clone()).children(woke_ui::places::word(|| text.clone())));
            match page(key) { Some(p) => ink.does(line, ("problem", i), "go", p).hover(|s| s.underline()).into_any_element(), None => line.into_any_element() }
        })).child(ink.does(ink.row(0.).body(ink.px(11.5)).text_color(FAINT).child("Hotkey problems: ").child(gpui::div().underline().child("Settings › Hotkeys")), "keys", "go", "Hotkeys").hover(|s| s.text_color(FG))).into_any_element()
    }
    fn act(&mut self, act: &str, arg: &str, w: &mut World) {
        match act {
            "copy" => w.say(PlayEvent::Copy(self.lines.iter().map(|l| l.1.as_str()).collect::<Vec<_>>().join("\n"))),
            "go" => w.say(PlayEvent::Settings(arg.into())),
            _ => {}
        }
    }
    /// "problem": `{key, text}`, text null once it's fixed. "problems": all the page knows of, but for those the app looks at itself.
    fn told(&mut self, what: &str, v: &Value, w: &mut World) {
        if what == "problems" {
            self.lines.retain(|l| OWN.contains(&l.0.as_str()));
            for p in v.as_array().into_iter().flatten().filter(|p| !p["key"].as_str().is_some_and(|k| OWN.contains(&k))) { self.told("problem", p, w) }
            return
        }
        let Some(key) = v["key"].as_str().filter(|_| what == "problem") else { return };
        self.lines.retain(|l| l.0 != key);
        let Some(text) = v["text"].as_str().filter(|t| !t.is_empty()) else { return };
        let at = if key == "hotkeys" { 0 } else { self.lines.len() };
        self.lines.insert(at, (key.into(), text.into()));
        if !self.seen.iter().any(|s| s == key) { self.seen.push(key.into()); self.wake += 1 }
    }
}
