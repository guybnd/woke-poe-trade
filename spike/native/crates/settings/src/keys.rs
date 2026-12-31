//! The hotkeys that are set. Ported from config/host.ts, woke/shortcuts.ts,
//! woke/shared/hotkey-def.ts and main's pick-actions.ts.
use crate::{Action, Settings, Shortcut, ToolKey, text, truthy};
use serde_json::Value;

/// Gives every click back to the game, whatever the settings.
pub const RESCUE: &str = "Ctrl + Shift + Alt + Space";
/// Keys the game uses itself.
pub const RESERVED: &[&str] = &["Ctrl + C", "Ctrl + V", "Ctrl + A", "Ctrl + F", "Ctrl + Enter", "Home", "Delete", "Enter", "ArrowUp", "ArrowRight", "ArrowLeft"];

/// The Ctrl + Space search.
pub const SEARCH: &str = "woke-search-open";
pub const PRICE_CHECK: &str = "price-check";
pub const PRICE_PIN: &str = "price-check-pin";
/// In the price check's settings: unticks every mod, and ticks the best. Never set isn't the same as taken off.
pub const TICK_KEYS: [(&str, &str); 2] = [("wokeNoTicksKey", "Alt + N"), ("wokeBestTicksKey", "Alt + B")];
/// Those that are set, of the price check's own settings.
pub fn tick_keys(check: &Value) -> [Option<String>; 2] { TICK_KEYS.map(|(prop, new)| Some(check.get(prop).map_or(new, text)).filter(|k| !k.is_empty() && !RESERVED.contains(k) && *k != RESCUE).map(Into::into)) }
pub const BOOKMARKS: &str = "item-lookup-bookmarks";
pub const HIDE_ALL: &str = "woke-hide-all";
pub const MAP_CHECK: &str = "woke-map-mods";
pub const TREE: &str = "woke-pob-tree-overlay";
pub const FILTER_RULE: &str = "woke-loot-filter";
const ITEM_INFO: &[&str] = &["item-check", "open-wiki", "open-craft-of-exile", "open-poedb", "search-similar"];
/// The tool that an item is copied for: "woke-craft-item" is the key of "woke-craft", and Item info has six.
pub fn tool_of(target: &str) -> &str { if ITEM_INFO.contains(&target) || target == BOOKMARKS { "item-check" } else { target.strip_suffix("-item").unwrap_or(target) } }

fn copy(target: &str, focus: Option<bool>) -> Action { Action::CopyItem { target: target.into(), focus_overlay: focus } }
fn event(target: impl Into<String>, focus: Option<bool>) -> Action { Action::TriggerEvent { target: target.into(), focus_overlay: focus } }

struct List(Vec<Shortcut>);
impl List {
    fn add(&mut self, key: &Value, action: Action, keep: bool) { self.add_text(text(key), action, keep) }
    fn add_text(&mut self, key: &str, action: Action, keep: bool) {
        if !key.is_empty() { self.0.push(Shortcut { shortcut: key.into(), action, keep_mod_keys: keep }) }
    }
}

/// The map regex to paste: each game has its own.
fn map_regex(w: &Value, poe2: bool) -> &str {
    if !poe2 { return text(&w["regexText"]) }
    text(&w["poe2"]["regexText"][if w["poe2"]["kind"] == "tablet" { "tablet" } else { "waystone" }])
}

fn can_negate(t: &str) -> bool {
    if t.is_empty() { return false }
    if t.len() >= 2 && t.starts_with('"') && t.ends_with('"') && !t[1..t.len() - 1].contains('"') { return true }
    !t.contains(|c: char| c.is_whitespace() || c == '"')
}
/// A saved stash search as it's pasted.
pub fn regex_text(e: &Value) -> String {
    let t = text(&e["text"]).trim();
    if !truthy(&e["negate"]) || !can_negate(t) { return text(&e["text"]).into() }
    let inner = if t.starts_with('"') { &t[1..t.len() - 1] } else { t };
    if inner.starts_with('!') { format!("\"{inner}\"") } else { format!("\"!{inner}\"") }
}

/// A switch that is on until it is put off, as its page in Settings shows one never set.
fn not_off(v: &Value) -> bool { v.is_null() || truthy(v) }
/// Whether a key that depends on another setting does something now.
fn works(kind: &str, key: &ToolKey, w: &Value, poe2: bool) -> bool {
    match (kind, key.prop.as_str()) {
        ("woke-map-mods", "regexHotkey") => !map_regex(w, poe2).is_empty(),
        ("woke-loot-filter", "reloadHotkey") => not_off(&w["reloadViaChat"]),
        // Today's PoE 1 waits for a filter of ours; here it always is one.
        ("woke-loot-filter", "stricterHotkey" | "looserHotkey") => true,
        _ => !key.when,
    }
}

impl Settings {
    /// This game's list of a tool that keeps one a game.
    pub fn entries<'a>(&self, w: &'a Value) -> &'a [Value] {
        let list = if self.poe2() { &w["poe2"]["entries"] } else { &w["entries"] };
        list.as_array().map_or(&[], |l| l)
    }

    fn tool_keys(&self, w: &Value, out: &mut List) {
        let kind = text(&w["wmType"]);
        if !self.widget_on(kind) { return }
        let id = w["wmId"].as_i64().unwrap_or(0);
        match kind {
            "woke-regex-library" => if not_off(&w["enableHotkeys"]) {
                for e in self.entries(w).iter().filter(|e| truthy(&e["text"])) { out.add(&e["hotkey"], Action::StashSearch { text: regex_text(e) }, false) }
            },
            "woke-trade-searches" => if not_off(&w["enableHotkeys"]) {
                for e in self.entries(w).iter().filter(|e| truthy(&e["url"])) {
                    out.add(&e["hotkeyOverlay"], event(format!("woke-trade:{id}:{}:overlay", e["id"]), None), true);
                    out.add(&e["hotkeyExternal"], event(format!("woke-trade:{id}:{}:external", e["id"]), None), true);
                }
            },
            _ => for key in self.book().tool(kind).map_or(&[][..], |t| &t.keys) {
                let here = if self.poe2() { "poe2" } else { "poe1" };
                if key.games.as_ref().is_some_and(|g| !g.iter().any(|g| g == here)) || !works(kind, key, w, self.poe2()) { continue }
                let action = if key.prop == "regexHotkey" { Action::StashSearch { text: map_regex(w, self.poe2()).into() } } else {
                    let Ok(a) = serde_json::from_str(&key.action.to_string().replace("{id}", &id.to_string())) else { continue };
                    a
                };
                out.add(&w[&key.prop], action, key.keep);
            },
        }
    }

    /// Every hotkey that is set, in the order they're taken.
    pub fn shortcuts(&self) -> Vec<Shortcut> {
        let mut out = List(vec![]);
        let price = self.widget("price-check");
        if truthy(&price["hotkey"]) { out.add_text(&format!("{} + {}", text(&price["hotkeyHold"]), text(&price["hotkey"])), copy(PRICE_CHECK, Some(false)), true) }
        let locked = &price["hotkeyLocked"];
        // A plain Ctrl key keeps Ctrl held: let go at the press, a second D would reach the game as a plain D.
        let plain_ctrl = text(locked).strip_prefix("Ctrl + ").is_some_and(|k| !k.is_empty() && !k.contains('+'));
        out.add(locked, copy(PRICE_CHECK, Some(true)), plain_ctrl);
        out.add(&price["wokePinKey"], event(PRICE_PIN, None), false);
        out.0.push(Shortcut { shortcut: text(&self.value["overlayKey"]).into(), action: Action::ToggleOverlay, keep_mod_keys: true });

        let item = self.widget("item-check");
        out.add(&item["wikiKey"], copy("open-wiki", Some(true)), false);
        out.add(&item["craftOfExileKey"], copy("open-craft-of-exile", Some(true)), false);
        out.add(&item["poedbKey"], copy("open-poedb", Some(true)), false);
        out.add(&item["bookmarksKey"], event(BOOKMARKS, Some(true)), false);
        out.add(&item["stashSearchKey"], copy("search-similar", None), false);
        out.add(&item["hotkey"], copy("item-check", Some(true)), false);
        for c in self.value["commands"].as_array().into_iter().flatten() {
            out.add(&c["hotkey"], Action::PasteInChat { text: text(&c["text"]).into(), send: truthy(&c["send"]) }, false);
        }

        out.add(&self.value["woke"]["hideAllHotkey"], event(HIDE_ALL, None), true);
        // The map check works before its window was ever opened.
        if self.module_on("map-mods") && self.widget("woke-map-mods").is_null() { out.add_text("Alt + M", copy(MAP_CHECK, Some(true)), false) }
        let pob = self.widget("woke-pob-builds");
        if !self.poe2() && !pob.is_null() && (self.module_on("pob-builds") || self.module_on("atlas")) {
            // Never set isn't the same as taken off.
            match pob.get("treeHotkey") { None => out.add_text("Alt + T", event(TREE, None), true), Some(k) => out.add(k, event(TREE, None), true) }
        }
        for w in self.widgets() { self.tool_keys(w, &mut out) }

        let (check, info) = (self.module_on("apt-price-check"), self.module_on("apt-item-info"));
        out.0.retain(|s| match &s.action {
            Action::CopyItem { target, .. } if target == PRICE_CHECK => check,
            Action::TriggerEvent { target, .. } if target == PRICE_PIN => check,
            Action::CopyItem { target, .. } if ITEM_INFO.contains(&target.as_str()) => info,
            Action::TriggerEvent { target, .. } if target == BOOKMARKS => info,
            _ => true,
        });
        out.0
    }
}

impl Settings {
    /// The keys that are set, each with what it does, as the Hotkeys page lists them.
    pub fn keys_set(&self) -> Vec<(String, String)> {
        let mut out: Vec<(String, String)> = vec![];
        let mut add = |label: &str, key: &str| if !key.is_empty() { out.push((label.into(), key.into())) };
        add("Show / hide the overlay", text(&self.value["overlayKey"]));
        add("Hide all toolkit panels", text(&self.value["woke"]["hideAllHotkey"]));
        if self.module_on("apt-price-check") {
            let w = self.widget("price-check");
            add("Price check", text(&w["hotkeyLocked"]));
            let hold = Some(text(&w["hotkeyHold"])).filter(|h| !h.is_empty()).unwrap_or("Ctrl");
            if truthy(&w["hotkey"]) { add("Price check (closes when the mouse moves away)", &format!("{hold} + {}", text(&w["hotkey"]))) }
            add("Price check: pin open / unpin", text(&w["wokePinKey"]));
            for (label, key) in ["Price check: untick every mod", "Price check: tick the best mods"].into_iter().zip(tick_keys(w)) { add(label, key.as_deref().unwrap_or("")) }
        }
        if self.module_on("apt-item-info") {
            let w = self.widget("item-check");
            for (prop, label) in [("hotkey", "Item info"), ("wikiKey", "Open item on the wiki"), ("poedbKey", "Open item on poedb"), ("craftOfExileKey", "Open item on Craft of Exile"), ("stashSearchKey", "Search similar items in stash"), ("bookmarksKey", "Open bookmarks")] { add(label, text(&w[prop])) }
        }
        for c in self.value["commands"].as_array().into_iter().flatten() {
            add(&format!("Chat: {}", Some(text(&c["text"])).filter(|t| !t.is_empty()).unwrap_or("(empty)")), text(&c["hotkey"]));
        }
        if self.module_on("map-mods") && self.widget("woke-map-mods").is_null() { add("Check the hovered map", "Alt + M") }
        let mut tree = false;
        for w in self.widgets() {
            let kind = text(&w["wmType"]);
            // Its key draws the atlas strategy too, with the builds off.
            if kind == "woke-pob-builds" && !self.poe2() && !std::mem::replace(&mut tree, true) && (self.widget_on(kind) || self.module_on("atlas")) {
                add("Draw the build (or atlas strategy) on the game's tree", w.get("treeHotkey").map_or("Alt + T", text));
            }
            if !self.widget_on(kind) { continue }
            let named = |e: &Value, or: &str| [text(&e["name"]), or].into_iter().find(|n| !n.is_empty()).unwrap_or("").to_string();
            match kind {
                "woke-regex-library" => if not_off(&w["enableHotkeys"]) {
                    for e in self.entries(w) { add(&format!("Regex: {}", named(e, text(&e["text"]))), text(&e["hotkey"])) }
                },
                "woke-trade-searches" => if not_off(&w["enableHotkeys"]) {
                    for e in self.entries(w) {
                        add(&format!("{} in the overlay", named(e, "Search")), text(&e["hotkeyOverlay"]));
                        add(&format!("{} in your browser", named(e, "Search")), text(&e["hotkeyExternal"]));
                    }
                },
                _ => for key in self.book().tool(kind).map_or(&[][..], |t| &t.keys) {
                    let here = if self.poe2() { "poe2" } else { "poe1" };
                    if key.games.as_ref().is_none_or(|g| g.iter().any(|g| g == here)) && works(kind, key, w, self.poe2()) { add(&key.label, text(&w[&key.prop])) }
                },
            }
        }
        out
    }
}

/// The tool whose window a key shows or hides, and its id. Only a key that takes
/// the overlay with it does that: every other one is the tool's own to act on,
/// with the game still in front (a scan, a step, a pause).
pub fn window_key(target: &str, focus_overlay: bool) -> Option<(&str, i64)> {
    let (kind, id) = target.rsplit_once(':').filter(|_| focus_overlay)?;
    Some((kind, id.parse().ok()?))
}

/// "Shift + Alt + F" and "Alt + Shift + F" are one key.
pub fn key_id(shortcut: &str) -> String {
    let parts: Vec<String> = shortcut.split('+').map(|p| p.trim().to_lowercase()).filter(|p| !p.is_empty()).collect();
    let mods = ["ctrl", "shift", "alt"];
    let held = mods.iter().filter(|m| parts.iter().any(|p| p == *m)).map(|m| m.to_string());
    held.chain(parts.iter().filter(|p| !mods.contains(&p.as_str())).cloned()).collect::<Vec<_>>().join(" + ")
}

pub struct Picked { pub keep: Vec<Shortcut>, /** Keys on more than one action. */ pub clash: Vec<String>, /** The game's own. */ pub reserved: Vec<String> }

/// What gets registered: a key on two actions keeps its first, but opening the
/// overlay always wins, being the way back to the settings.
pub fn pick(list: Vec<Shortcut>) -> Picked {
    let mut out = Picked { keep: vec![], clash: vec![], reserved: vec![] };
    let mut ids: Vec<String> = vec![];
    for s in list {
        if RESERVED.contains(&s.shortcut.as_str()) || s.shortcut == RESCUE { out.reserved.push(s.shortcut); continue }
        let id = key_id(&s.shortcut);
        match ids.iter().position(|i| *i == id) {
            None => { ids.push(id); out.keep.push(s) }
            Some(i) => {
                out.clash.push(s.shortcut.clone());
                if s.action == Action::ToggleOverlay && out.keep[i].action != Action::ToggleOverlay { out.keep[i] = s }
            }
        }
    }
    out
}
