//! Every hotkey the app has, by the settings as they are: the Hotkeys page lists them, a
//! tool's page has its own, and what is wrong with one is said in both.
use crate::data::Data;
use crate::modules;
use serde_json::Value;
use std::collections::HashMap;
use woke_options::{Doc, Place, See, all, at_tool, by, entry_of};
use woke_settings::keys::{RESCUE, RESERVED, key_id};
use woke_settings::{Book, Game, NET_WORTH, Settings};

pub struct Key {
    /// "overlay", "pc-locked", "chat-2", "31-hotkey".
    pub id: String,
    pub label: String,
    /// What it is under on the Hotkeys page: its tool.
    pub group: String,
    /// Its page in Settings.
    pub page: Option<&'static str>,
    pub at: Place,
    /// It can't be taken off.
    pub required: bool,
    /// Ctrl or Alt is picked beside it.
    pub hold: Option<Place>,
    /// Its tool is off, and the key free.
    pub off: bool,
    /// It reads the screen.
    pub scan: bool,
    /// What it is until someone sets it.
    pub first: &'static str,
    /// Its text in `Data::help`.
    help: String,
}
impl Key {
    pub fn now(&self, see: &See) -> Option<String> { see.get(&self.at).as_str().filter(|k| !k.is_empty()).map(String::from) }
    /// With the one held beside it.
    pub fn whole(&self, see: &See) -> Option<String> {
        let k = self.now(see)?;
        Some(match &self.hold { Some(h) => format!("{} + {k}", see.get(h).as_str().unwrap_or("Ctrl")), None => k })
    }
    pub fn help(&self, poe2: bool) -> &'static str { Data::of(poe2).help.get(&self.help).map_or("", |h| h) }
}
fn text(v: &Value) -> &str { v.as_str().unwrap_or("") }
const MAP_KEY: &str = "Alt + M";
const TREE_KEY: &str = "Alt + T";
const SCANS: [&str; 2] = ["woke-essence-scan", "woke-runeshape-scan"];
/// Those the other game has, by their page here.
fn page_of(kind: &str, poe2: bool) -> Option<&'static str> {
    if kind == "woke-craft" { return Some("hotkeys") }
    let of = |p2: bool| Data::of(p2).pages.iter().find(|p| p.kinds.iter().any(|k| k == kind)).map(|p| p.id.as_str());
    of(poe2).or_else(|| of(!poe2)).or((kind == "woke-search").then_some("search"))
}
/// This one's own entry of the settings' commands.
fn command(i: usize) -> Place {
    by(Doc::All, move |v, _| v["commands"][i]["hotkey"].clone(), move |v, k, _| if let Some(c) = v["commands"].get_mut(i) { c["hotkey"] = k })
}
fn saved(id: i64, entry: usize, field: &'static str) -> Place {
    let of = move |v: &Value, poe2: bool| if poe2 { v["poe2"]["entries"][entry][field].clone() } else { v["entries"][entry][field].clone() };
    at_tool(id, by(Doc::Tool, move |v, x| of(v, x.poe2), move |v, k, x| {
        let v = if x.poe2 { &mut v["poe2"] } else { v };
        if let Some(e) = v["entries"].get_mut(entry) { e[field] = k }
    }))
}

pub fn all_keys(see: &See, reader: bool) -> Vec<Key> {
    let (poe2, settings, data) = (see.poe2, see.all(), Data::of(see.poe2));
    let game = if poe2 { Game::Poe2 } else { Game::Poe1 };
    let book = Book::of(game);
    let on = |id: &str| modules::on(settings, poe2, id);
    let mut out: Vec<Key> = vec![];
    let key = |id: String, label: &str, group: &str, page, at: Place, off| Key { help: id.clone(), id, label: label.into(), group: group.into(), page, at: at.nulls(), required: false, hold: None, off, scan: false, first: "" };
    out.push(Key { required: true, first: "Shift + Space", ..key("overlay".into(), "Show / hide the overlay", "Overlay", None, all("overlayKey"), false) });
    out.push(key("hide-all".into(), "Hide all toolkit panels", "Overlay", None, all("woke.hideAllHotkey"), false));
    let widgets: Vec<&Value> = settings["widgets"].as_array().into_iter().flatten().collect();
    let find = |kind: &str| widgets.iter().find(|w| w["wmType"] == kind).and_then(|w| w["wmId"].as_i64());
    let field = |id: i64, name: String| at_tool(id, woke_options::tool_field(name));
    if let Some(id) = find("price-check") {
        let off = !on("apt-price-check");
        let k = |name: &str, label, prop: &str| key(name.into(), label, "Price check", Some("price-check"), field(id, prop.into()), off);
        out.push(k("pc-locked", "Price check", "hotkeyLocked"));
        out.push(Key { hold: Some(field(id, "hotkeyHold".into()).or("Ctrl")), ..k("pc", "Price check (closes when the mouse moves away)", "hotkey") });
        out.push(k("pc-pin", "Price check: pin open / unpin", "wokePinKey"));
        for ((name, label), (prop, first)) in [("pc-no-ticks", "Price check: untick every mod"), ("pc-best-ticks", "Price check: tick the best mods")].into_iter().zip(woke_settings::keys::TICK_KEYS) {
            let (a, b) = (field(id, prop.into()), field(id, prop.into()));
            let at = by(Doc::All, move |v, x| if entry_of(v, id).is_some_and(|w| w.get(prop).is_none()) { first.into() } else { a.read(v, x) }, move |v, k, x| b.write_as_is(v, k, x));
            out.push(Key { first, ..key(name.into(), label, "Price check", Some("price-check"), at, off) });
        }
    }
    if let Some(id) = find("item-check") {
        for (prop, label) in [("hotkey", "Item info"), ("wikiKey", "Open item on the wiki"), ("poedbKey", "Open item on poedb"), ("craftOfExileKey", "Open item on Craft of Exile"), ("stashSearchKey", "Search similar items in stash"), ("bookmarksKey", "Open bookmarks")] {
            out.push(key(format!("ic-{prop}"), label, "Item info", Some("item-info"), field(id, prop.into()), !on("apt-item-info")));
        }
    }
    for (i, c) in settings["commands"].as_array().into_iter().flatten().enumerate() {
        let what = match text(&c["text"]) { "" => "(empty)", t => t };
        out.push(Key { help: "chat".into(), ..key(format!("chat-{i}"), &format!("Chat: {what}"), "Chat commands", Some("chat"), command(i), false) });
    }
    let name = |kind: &str| data.modules.iter().find(|m| m.kinds.iter().any(|k| k == kind)).map_or("Toolkit", |m| m.name.as_str());
    // The map check works before its window was ever placed: another key places it.
    if on("map-mods") && find("woke-map-mods").is_none() {
        out.push(Key { first: MAP_KEY, ..key("map-check-default".into(), "Check the hovered map", name("woke-map-mods"), Some("map-mods"), by(Doc::All, |_, _| MAP_KEY.into(), |v, k, x| {
            let mut s = Settings::new(if x.poe2 { Game::Poe2 } else { Game::Poe1 }, v.take());
            let id = s.place("woke-map-mods");
            if let Some(w) = s.widget_by_id(id) { w["wmWants"] = "hide".into(); w["hotkey"] = k }
            *v = s.value;
        }), false) });
    }
    let first_pob = find("woke-pob-builds");
    for w in &widgets {
        let (kind, Some(id)) = (text(&w["wmType"]), w["wmId"].as_i64()) else { continue };
        let module = data.modules.iter().find(|m| m.kinds.iter().any(|k| k == kind));
        let here = !modules::other_games(kind, poe2);
        let off = !here || if kind == NET_WORTH { !reader } else { module.is_some_and(|m| !on(&m.id)) };
        if kind == NET_WORTH && off { continue }
        let (group, page) = (name(kind), page_of(kind, poe2));
        match kind {
            "woke-pob-builds" => if Some(id) == first_pob && !poe2 {
                // The atlas strategy is drawn with it too.
                let label = "Draw the build (or atlas strategy) on the game's tree";
                let at = field(id, "treeHotkey".into());
                let (a, b) = (at.clone(), at);
                let at = by(Doc::All, move |v, x| if entry_of(v, id).is_some_and(|w| w.get("treeHotkey").is_none()) { TREE_KEY.into() } else { a.read(v, x) }, move |v, k, x| b.write_as_is(v, k, x));
                out.push(Key { first: TREE_KEY, help: format!("{kind}.treeHotkey"), ..key(format!("{id}-treeHotkey"), label, group, page, at, off && !on("atlas")) });
            },
            "woke-regex-library" | "woke-trade-searches" => {
                let list = if poe2 { &w["poe2"]["entries"] } else { &w["entries"] };
                let off = off || w["enableHotkeys"] == false;
                for (i, e) in list.as_array().into_iter().flatten().enumerate() {
                    let entry = woke_options::show_id(&e["id"]);
                    let mut add = |tail: &str, label: String, prop: &'static str| out.push(Key { help: format!("{kind}.{}", tail.trim_start_matches('-')), ..key(format!("{id}-{entry}{tail}"), &label, group, page, saved(id, i, prop), off) });
                    if kind == "woke-regex-library" {
                        add("", format!("Regex: {}", if text(&e["name"]).is_empty() { text(&e["text"]) } else { text(&e["name"]) }), "hotkey");
                        continue;
                    }
                    let called = if text(&e["name"]).is_empty() { "Search" } else { text(&e["name"]) };
                    add("-o", format!("{called} in the overlay"), "hotkeyOverlay");
                    add("-x", format!("{called} in your browser"), "hotkeyExternal");
                }
            }
            // A tool of the other game alone keeps its rows, as off.
            _ => for k in book.tool(kind).or_else(|| Book::of(if poe2 { Game::Poe1 } else { Game::Poe2 }).tool(kind)).map_or(&[][..], |t| &t.keys) {
                if here && k.games.as_ref().is_some_and(|g| !g.iter().any(|g| g == if poe2 { "poe2" } else { "poe1" })) { continue }
                out.push(Key { scan: SCANS.contains(&kind), help: format!("{kind}.{}", k.prop), ..key(format!("{id}-{}", k.prop), &k.label, group, page, field(id, k.prop.clone()), off) });
            },
        }
    }
    out
}

/// By the key, whichever way round it's written: what is on it, of what is on.
pub fn uses(keys: &[Key], see: &See) -> HashMap<String, Vec<String>> {
    let mut out: HashMap<String, Vec<String>> = HashMap::new();
    for k in keys.iter().filter(|k| !k.off) { if let Some(w) = k.whole(see) { out.entry(key_id(&w)).or_default().push(k.label.clone()) } }
    out
}

#[derive(Default, Debug, PartialEq)]
pub struct Said {
    /// Something is wrong with it.
    pub wrong: String,
    /// The others on the same key.
    pub with: Vec<String>,
    /// Good to know.
    pub note: String,
}
/// What is on each key, asked once for all of them.
pub struct Taken { uses: HashMap<String, Vec<String>>, /** Held by another program. */ failed: Vec<String>, /** What the game has on a key. */ game: Vec<(String, String)> }
impl Taken {
    pub fn new(keys: &[Key], see: &See) -> Taken {
        let f = see.facts();
        Taken {
            uses: uses(keys, see),
            failed: f["failed"].as_array().into_iter().flatten().filter_map(|k| k.as_str().map(key_id)).collect(),
            game: f["binds"].as_array().into_iter().flatten().filter_map(|b| Some((key_id(b["hotkey"].as_str()?), b["action"].as_str()?.to_string()))).collect(),
        }
    }
    pub fn of(&self, k: &Key, see: &See) -> Said {
        let mut said = Said::default();
        let Some(whole) = k.whole(see) else { if k.off { said.note = "Module off, key is free".into() } return said };
        if whole == RESCUE { said.wrong = "Kept for giving clicks back to the game, so it won't work here".into(); return said }
        if RESERVED.contains(&whole.as_str()) { said.wrong = "The game uses this key, so it won't work here".into(); return said }
        let id = key_id(&whole);
        let on = self.uses.get(&id).map_or(&[][..], |u| u);
        if k.off {
            match on.first() { Some(u) => said.wrong = format!("Would clash with {u} if turned on"), None => said.note = "Module off, key is free".into() }
            return said;
        }
        let game = self.game.iter().find(|g| g.0 == id).map(|g| format!("PoE uses this key: {}. While the game has focus, this hotkey wins.", g.1));
        if on.len() > 1 { said.with = on.iter().filter(|l| **l != k.label).cloned().collect() }
        if self.failed.contains(&id) { said.wrong = "Another program holds this key".into() }
        else if on.len() > 1 { said.wrong = format!("Same key as {}", if said.with.is_empty() { "another action".into() } else { said.with.join(", ") }) }
        else if let Some(g) = game { said.note = g }
        said
    }
    /// Keys with something wrong, each counted once.
    pub fn count(&self, keys: &[Key], see: &See) -> usize {
        let mut ids: Vec<_> = keys.iter().filter(|k| !k.off && !self.of(k, see).wrong.is_empty()).filter_map(|k| k.whole(see)).map(|k| key_id(&k)).collect();
        ids.sort();
        ids.dedup();
        ids.len()
    }
}

/// Right after the price check, while one of their keys is on.
const LIFTED: [&str; 4] = ["Toolkit", "Craft", "Loot filter editor", "Expedition Solver"];
/// As the page shows them. `clash`: what is wrong comes first.
pub fn grouped<'a>(keys: &[&'a Key], clash: impl Fn(&Key) -> bool) -> Vec<(String, Vec<&'a Key>)> {
    let mut groups: Vec<(String, Vec<&Key>)> = vec![];
    let (wrong, rest): (Vec<&Key>, Vec<&Key>) = keys.iter().copied().partition(|k| !k.off && clash(k));
    let first = usize::from(!wrong.is_empty());
    if first == 1 { groups.push(("Clashes".into(), wrong)) }
    for k in rest { match groups.iter_mut().skip(first).find(|g| g.0 == k.group) { Some(g) => g.1.push(k), None => groups.push((k.group.clone(), vec![k])) } }
    let mut up = vec![];
    for name in LIFTED { if let Some(i) = groups.iter().position(|g| g.0 == name && g.1.iter().any(|k| !k.off)) { up.push(groups.remove(i)) } }
    let at = groups.iter().rposition(|g| ["Clashes", "Overlay", "Price check"].contains(&g.0.as_str())).map_or(0, |i| i + 1);
    groups.splice(at..at, up);
    groups
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pages::tests::golden;
    use flate2::read::GzDecoder;
    use serde_json::json;
    use std::io::{BufRead, BufReader};
    use std::sync::Arc;
    use woke_options::Docs;

    /// Today's Hotkeys page for shaken settings of each game: the groups and their order,
    /// each key and what it's on, which clash, and what each ready-made set does. Of the 80
    /// recorded, eight that have nearly all there is: each key set, empty and off, each clash.
    #[test]
    fn as_todays_page_lists_them() {
        let some = [0, 4, 6, 15, 38, 51, 76, 77];
        for (poe2, game) in [(false, "poe1"), (true, "poe2")] {
            let file = format!("{}/../../goldens/settings/settings-{game}.ndjson.gz", env!("CARGO_MANIFEST_DIR"));
            let configs: Vec<Value> = BufReader::new(GzDecoder::new(std::fs::File::open(file).unwrap())).lines().skip(1).take(80).enumerate().filter(|(i, _)| some.contains(i)).map(|(_, l)| serde_json::from_str::<Value>(&l.unwrap()).unwrap()["config"].take()).collect();
            let want = golden(poe2).keys;
            assert_eq!(want.as_array().unwrap().len(), 80);
            assert_eq!(configs.len(), some.len());
            for (settings, want) in configs.into_iter().zip(some.map(|i| &want[i])) {
                let docs = Docs { settings: Arc::new(settings.clone()), ..Docs::default() };
                let see = See { docs: &docs, tool: None, poe2 };
                let mut keys = all_keys(&see, false);
                // The two that tick mods, which today's page doesn't have: on from the start, and off stays off.
                let new = |k: &Key| ["pc-no-ticks", "pc-best-ticks"].contains(&k.id.as_str());
                let ticks: Vec<Key> = keys.extract_if(.., |k| new(k)).collect();
                assert_eq!(ticks.iter().filter_map(|k| k.now(&see)).collect::<Vec<_>>(), ["Alt + N", "Alt + B"]);
                for k in &ticks {
                    let mut now = settings.clone();
                    k.at.write(&mut now, Value::Null, &see.around());
                    let docs = Docs { settings: Arc::new(now), ..Docs::default() };
                    assert_eq!(k.now(&See { docs: &docs, tool: None, poe2 }), None);
                }
                let all: Vec<&Key> = keys.iter().collect();
                let said: Vec<Value> = grouped(&all, |_| false).iter().map(|(name, keys)| json!({ "name": name, "keys": keys.iter().map(|k| json!({
                    "id": k.id, "label": k.label, "page": k.page, "off": k.off, "required": k.required, "bare": k.hold.is_some(), "hold": k.hold.as_ref().map(|h| see.get(h)), "scan": k.scan, "key": k.now(&see) })).collect::<Vec<_>>() })).collect();
                let line = &want["line"];
                for (a, b) in said.iter().zip(want["groups"].as_array().unwrap()) { assert_eq!(a, b, "{game} {line}") }
                assert_eq!(said.len(), want["groups"].as_array().unwrap().len(), "{game} {line}");
                let clash: serde_json::Map<String, Value> = uses(&keys, &see).into_iter().filter(|u| u.1.len() > 1).map(|(k, l)| (k, json!(l))).collect();
                assert_eq!(&Value::Object(clash), &want["uses"], "{game} {line}");
                assert_eq!(json!(modules::active(&settings, poe2).map(|p| &p.id)), want["preset"], "{game} {line}");
                for (p, off) in Data::of(poe2).presets.iter().zip(want["presets"].as_array().unwrap()) {
                    let mut now = settings.clone();
                    modules::apply(&mut now, poe2, p);
                    assert_eq!(&now["woke"]["off"], off, "{game} {line} {}", p.id);
                }
                // Another key goes where that one is, and nowhere else; none is written down as none.
                for k in keys.iter().filter(|k| k.id != "map-check-default") {
                    let mut now = settings.clone();
                    k.at.write(&mut now, "Alt + F12".into(), &see.around());
                    let docs = Docs { settings: Arc::new(now.clone()), ..Docs::default() };
                    let then = See { docs: &docs, tool: None, poe2 };
                    let after = all_keys(&then, false);
                    for (a, b) in keys.iter().zip(after.iter().filter(|k| !new(k))) { assert_eq!(b.now(&then), if a.id == k.id { Some("Alt + F12".into()) } else { a.now(&see) }, "{game} {line} {} {}", k.id, a.id) }
                    k.at.write(&mut now, Value::Null, &see.around());
                    let docs = Docs { settings: Arc::new(now), ..Docs::default() };
                    let then = See { docs: &docs, tool: None, poe2 };
                    if !k.required { assert_eq!(all_keys(&then, false).iter().find(|a| a.id == k.id).and_then(|a| a.now(&then)), None, "{game} {line} {}", k.id) }
                }
            }
        }
    }
    #[test]
    fn another_map_key_places_map_mods() {
        for poe2 in [false, true] {
            let docs = Docs { settings: Arc::new(golden(poe2).base), ..Docs::default() };
            let mut settings = (*docs.settings).clone();
            settings["widgets"].as_array_mut().unwrap().retain(|w| w["wmType"] != "woke-map-mods");
            let docs = Docs { settings: Arc::new(settings.clone()), ..Docs::default() };
            let see = See { docs: &docs, tool: None, poe2 };
            let k = all_keys(&see, false).into_iter().find(|k| k.id == "map-check-default").unwrap();
            assert_eq!(k.now(&see).as_deref(), Some("Alt + M"));
            k.at.write(&mut settings, Value::Null, &see.around());
            let placed = settings["widgets"].as_array().unwrap().iter().find(|w| w["wmType"] == "woke-map-mods").unwrap();
            assert_eq!((placed.get("hotkey"), &placed["wmWants"]), (Some(&Value::Null), &json!("hide")));
        }
    }
}
