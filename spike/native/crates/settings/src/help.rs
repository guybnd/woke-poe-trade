//! First-run help and tips, as today's app keeps them (tab-bar/welcome.ts, shared/hints.ts).
use super::{Settings, text, truthy};
use serde_json::{Value, json};

/// How many times a tip shows before it gives up.
const SHOWS: i64 = 3;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Welcome { /** The card, until it's closed or a tool is opened. */ Card, /** The dock's buttons named beside them, for a few openings. */ Labels }

/// "Next time: Alt + G from the game", once a window was opened by hand. The
/// page says it for its own windows (shared/key-peek.ts).
#[derive(Clone, PartialEq, Debug)]
pub struct NextTime { pub keys: String, /** What it does. */ pub what: &'static str }
/// Those that say it: the entry's key, what it does, and whether opening the tool's window from the game says it was used.
const PEEKS: [(&str, &str, &str, bool); 3] = [("woke-loot-filter", "editorHotkey", "from the game", false), ("woke-map-mods", "hotkey", "on a map checks it", false), ("woke-challenges", "hotkey", "from the game", true)];

impl Settings {
    pub fn welcome(&self) -> Option<Welcome> {
        let w = &self.value["woke"]["welcome"];
        if truthy(&w["due"]) { return Some(Welcome::Card) }
        (w["labelOpens"].as_i64()? > 0).then_some(Welcome::Labels)
    }
    pub fn end_welcome(&mut self) { if self.welcome() == Some(Welcome::Card) { self.value["woke"]["welcome"]["due"] = false.into() } }
    /// The overlay closed after showing the names.
    pub fn labels_shown(&mut self) {
        if self.welcome() == Some(Welcome::Labels) {
            let left = &mut self.value["woke"]["welcome"]["labelOpens"];
            *left = (left.as_i64().unwrap_or(1) - 1).into();
        }
    }
    /// The key that checks a price, while price checks are on.
    pub fn price_key(&self) -> Option<String> {
        if !self.module_on("apt-price-check") { return None }
        let w = self.widget("price-check");
        let set = |v: &Value| Some(text(v).to_string()).filter(|k| !k.is_empty());
        let held = || set(&w["hotkeyHold"]).unwrap_or("Ctrl".into());
        set(&w["hotkey"]).map(|k| format!("{} + {k}", held())).or_else(|| set(&w["hotkeyLocked"]))
    }
    pub fn search_key(&self) -> Option<String> { Some(text(&self.widget("woke-search")["hotkey"]).to_string()).filter(|k| !k.is_empty()) }

    /// The tool's key, if there is one to say and it wasn't said often enough. Counts as said.
    pub fn next_time(&mut self, id: i64) -> Option<NextTime> {
        let w = self.widget_by_id(id)?.clone();
        let (kind, key, what, _) = PEEKS.iter().find(|p| w["wmType"] == p.0)?;
        let keys = Some(text(&w[*key]).to_string()).filter(|k| !k.is_empty())?;
        let tip = format!("key-peek:{kind}");
        let woke = &mut self.value["woke"];
        let hints = &woke["hints"];
        let shown = hints["shows"][&tip].as_i64().unwrap_or(0);
        if !woke.is_object() || truthy(&hints["off"]) || hints["done"].as_array().is_some_and(|d| d.iter().any(|d| *d == *tip)) || shown >= SHOWS { return None }
        if !woke["hints"].is_object() { woke["hints"] = json!({}) }
        if !woke["hints"]["shows"].is_object() { woke["hints"]["shows"] = json!({}) }
        woke["hints"]["shows"][&tip] = (shown + 1).into();
        Some(NextTime { keys, what })
    }
    /// The tool's window was opened from the game: its key is known, and isn't said again. False: nothing changed.
    pub fn key_known(&mut self, kind: &str) -> bool {
        if !PEEKS.iter().any(|p| p.0 == kind && p.3) || !self.value["woke"].is_object() { return false }
        let tip = format!("key-peek:{kind}");
        let hints = &mut self.value["woke"]["hints"];
        if !hints.is_object() { *hints = json!({}) }
        if !hints["done"].is_array() { hints["done"] = json!([]) }
        let Some(done) = hints["done"].as_array_mut().filter(|d| !d.iter().any(|d| *d == *tip)) else { return false };
        done.push(tip.into());
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Book, Game};

    fn new(game: Game) -> Settings { Settings::new(game, Book::of(game).default.clone()) }

    #[test]
    fn the_card_then_three_openings() {
        for game in [Game::Poe1, Game::Poe2] {
            let mut s = new(game);
            assert_eq!(s.welcome(), None);
            s.value["woke"]["welcome"] = json!({ "due": true, "labelOpens": 3 });
            s.labels_shown();
            assert_eq!(s.welcome(), Some(Welcome::Card));
            s.end_welcome();
            for _ in 0..3 { assert_eq!(s.welcome(), Some(Welcome::Labels)); s.labels_shown() }
            s.labels_shown();
            assert_eq!((s.welcome(), &s.value["woke"]["welcome"]), (None, &json!({ "due": false, "labelOpens": 0 })));
        }
    }
    #[test]
    fn a_key_is_said_three_times() {
        for game in [Game::Poe1, Game::Poe2] {
            let mut s = new(game);
            let id = s.place("woke-loot-filter");
            s.widget_by_id(id).unwrap()["editorHotkey"] = "".into();
            assert_eq!(s.next_time(id), None);
            s.widget_by_id(id).unwrap()["editorHotkey"] = "Alt + G".into();
            for _ in 0..3 { assert_eq!(s.next_time(id), Some(NextTime { keys: "Alt + G".into(), what: "from the game" })) }
            assert_eq!(s.next_time(id), None);
            let mut s = new(game);
            let id = s.place("woke-loot-filter");
            s.widget_by_id(id).unwrap()["editorHotkey"] = "Alt + G".into();
            s.value["woke"]["hints"] = json!({ "off": true });
            assert_eq!(s.next_time(id), None);
        }
    }
    #[test]
    fn the_keys_the_card_names() {
        for game in [Game::Poe1, Game::Poe2] {
            let mut s = new(game);
            assert_eq!((s.price_key().as_deref(), s.search_key().as_deref()), (Some("Ctrl + D"), Some("Ctrl + Space")));
            let w = s.widget_mut("price-check").unwrap();
            (w["hotkey"], w["hotkeyHold"]) = ("Q".into(), "Alt".into());
            assert_eq!(s.price_key().as_deref(), Some("Alt + Q"));
            s.set_module("apt-price-check", false);
            assert_eq!(s.price_key(), None);
        }
    }
}
