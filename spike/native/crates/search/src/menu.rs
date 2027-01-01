//! Tools to open, things to do, and pages and rows of Settings.
use crate::Ask;
use crate::found::{Act, Do, Entry, Section, What};
use crate::text::{MIN_QUERY, Typed, norm, plain, rank};
use serde::Deserialize;
use serde_json::Value;
use std::collections::HashSet;
use std::sync::{Arc, OnceLock};
use woke_search_rows::Command;
use woke_settings::{Game, Settings};

fn row(id: String, name: &str, sub: &str, what: Do) -> Entry { Entry::new(id, name, sub, What::Do(Arc::new(what))) }
/// Those found by their name or an alias, the best first.
fn named(rows: Vec<Entry>, typed: &Typed) -> Vec<Entry> {
    let best = |e: &Entry| {
        let What::Do(d) = &e.what else { return None };
        std::iter::once(&e.name).chain(&d.aliases).filter_map(|n| typed.on(n)).min()
    };
    let mut hits: Vec<(u8, Entry)> = rows.into_iter().filter_map(|e| Some((best(&e)?, e))).collect();
    hits.sort_by_key(|h| h.0);
    hits.into_iter().take(8).map(|h| h.1).collect()
}
fn text(v: &Value) -> &str { v.as_str().unwrap_or("") }

/// Old names of tools that the dock's list (`Tool.names`) hasn't: they find the tool there is now.
const OLD: [(&str, &[&str]); 2] = [("woke-map-mods", &["Map Check", "Map Planner"]), ("woke-session-analytics", &["Session Analytics", "Session Story", "Death Recap"])];

/// Every window of a tool that's switched on.
pub fn tools(s: &Settings, typed: &Typed) -> Vec<Entry> {
    let labels = &s.menu()["labels"];
    let rows = s.widgets().iter().filter(|w| {
        let kind = text(&w["wmType"]);
        !w["wmFlags"].as_array().is_some_and(|f| f.iter().any(|f| f == "menu::skip")) && !matches!(kind, "item-search" | "settings" | "woke-search") && s.widget_on(kind)
    }).map(|w| {
        let (kind, id) = (text(&w["wmType"]), w["wmId"].as_i64().unwrap_or(0));
        let tool = s.book().tool(kind);
        let title = text(&w["wmTitle"]);
        let title = title.strip_prefix("{icon=").and_then(|t| t.split_once('}')).map_or(title, |t| t.1.trim());
        let known = tool.map_or(kind, |t| &t.name);
        // A name the player gave it on the dock finds it too.
        let label = Some(text(&labels[id.to_string()])).filter(|l| !l.is_empty());
        let aliases = OLD.iter().filter(|o| o.0 == kind).flat_map(|o| o.1).copied().chain(tool.iter().flat_map(|t| &t.names).map(String::as_str)).chain(label).map(String::from).collect();
        row(format!("t:{id}"), if title.is_empty() || title.eq_ignore_ascii_case(known) { known } else { title }, "Tool", Do {
            icon: format!("fas {}", tool.map_or("fa-window-maximize", |t| &t.icon)), about: tool.map_or("", |t| &t.about).into(), verb: "Open", keys: None, aliases, act: Act::Tool(id),
        })
    }).collect();
    named(rows, typed)
}

/// What a tool's own key does: its entry, the setting with the key, what the row says, what the key sends.
const KEYS: [(&str, &str, &str, &str); 9] = [
    ("woke-loot-filter", "reloadHotkey", "Reload the Saved Loot Filter in Game", "woke-loot-filter:{}:reload"),
    ("woke-loot-filter", "stricterHotkey", "Make the Loot Filter Stricter", "woke-loot-filter:{}:stricter"),
    ("woke-loot-filter", "looserHotkey", "Make the Loot Filter Looser", "woke-loot-filter:{}:looser"),
    ("woke-runeshape-scan", "hotkey", "Expedition Mode On or Off", "woke-runeshape-scan:{}"),
    ("woke-runeshape-scan", "scanHotkey", "Read the Screen Once: Rune Chart or Island", "woke-runeshape-read:{}"),
    ("woke-runeshape-scan", "resetHotkey", "Expedition Solver: New Run", "woke-runeshape-reset:{}"),
    ("woke-essence-scan", "hotkey", "Essence Scan On or Off", "woke-essence-scan:{}"),
    ("woke-essence-scan", "onceHotkey", "Read Every Essence Once", "woke-essence-once:{}"),
    ("woke-run-timer", "hotkeyPause", "Pause or Resume the Run Timer", "woke-run-timer:{}:pause"),
];
fn keys(s: &Settings) -> Vec<Command> {
    let not_here = if s.poe2() { "woke-essence-scan" } else { "woke-runeshape-scan" };
    s.widgets().iter().filter(|w| w["wmType"] != not_here && s.widget_on(text(&w["wmType"]))).flat_map(|w| {
        KEYS.iter().filter(|k| w["wmType"] == k.0 && (k.1 != "reloadHotkey" || w["reloadViaChat"] != false)).map(|k| Command {
            name: k.2.into(), keys: Some(text(&w[k.1]).to_string()).filter(|k| !k.is_empty()), target: k.3.replace("{}", &w["wmId"].to_string()),
        })
    }).collect()
}

/// "Do it now": what a tool does by a key, and the app's own.
pub fn commands(ask: &Ask, typed: &Typed) -> Section {
    let mut all: Vec<Entry> = keys(ask.settings).into_iter().chain(ask.offers.iter().flat_map(|o| o.commands(ask.cx.poe2))).map(|c| {
        let about = format!("{}, then back to the game.", c.name);
        row(format!("c:{}", c.target), &c.name, "Do It Now", Do { icon: "fas fa-bolt".into(), about, verb: "Do It", keys: c.keys, aliases: vec![], act: Act::Send(c.target) })
    }).collect();
    let mut add = |id: &str, name: &str, sub: &str, icon: &str, about: &str, verb, aliases: &[&str], act| {
        all.push(row(format!("c:{id}"), name, sub, Do { icon: icon.into(), about: about.into(), verb, keys: None, aliases: aliases.iter().map(|a| a.to_string()).collect(), act }))
    };
    add("check-updates", "Check for Updates", &format!("Version {}", ask.version), "fas fa-download", "Asks for a new version now and opens Settings > Install & Updates with the answer.", "Check Now", &[], Act::Updates);
    for (dir, icon, steps) in [("bigger", "fas fa-search-plus", 1), ("smaller", "fas fa-search-minus", -1)] {
        let about = format!("UI size one step {dir}: panels, the price check, pinned things, menus and tooltips. Fine-tune in Settings > Look & icon row.");
        add(&format!("ui-size-{dir}"), &format!("Make Everything {dir} (UI Size)"), &format!("UI size {}%", ask.ui_size), icon, &about, "Do It", &[], Act::Size(steps));
    }
    add("report-issue", "Report an Issue", "Bug or idea, on GitHub", "fas fa-bug", "Write up a bug or an idea. Opens a pre-filled GitHub issue in your browser; nothing is sent by itself.", "Open", &["report", "bug", "issue", "feedback", "github", "idea"], Act::Report);
    add("discord", "Join the Discord", "Questions and ideas, with other players", "fab fa-discord", "The Woke PoE Trade Discord server. Opens the invite in your browser.", "Open", &["discord", "community", "chat", "help", "support", "server"], Act::Discord);
    Section::new("Do It Now", named(all, typed))
}

/// A page of Settings and the rows on it (data/pages-<game>.json, written by
/// goldens/search). `reader`: there only while the stash reader is on.
#[derive(Deserialize)]
struct Page { id: String, name: String, about: String, aliases: Vec<String>, find: Vec<String>, #[serde(default)] reader: bool }
fn pages(game: Game) -> &'static [Page] {
    static PAGES: [OnceLock<Vec<Page>>; 2] = [OnceLock::new(), OnceLock::new()];
    let (i, text) = if game == Game::Poe1 { (0, include_str!("../data/pages-poe1.json")) } else { (1, include_str!("../data/pages-poe2.json")) };
    PAGES[i].get_or_init(|| serde_json::from_str(text).expect("the pages"))
}
/// A word that means the Settings window itself, or the start of one: "sett".
fn says_settings(w: &str) -> bool { w.len() >= 4 && ["settings", "setting", "options", "option", "preferences", "prefs"].iter().any(|s| s.starts_with(w)) }

pub fn settings(s: &Settings, typed: &str) -> Section {
    const MOST: usize = 8;
    let label = |rows| Section::new("Settings", rows);
    let line = plain(typed);
    let len = |s: &str| s.encode_utf16().count();
    if len(&line) < MIN_QUERY { return label(vec![]) }
    let all: Vec<&str> = line.split(' ').collect();
    let rest: Vec<&str> = all.iter().filter(|w| !says_settings(w)).copied().collect();
    let pages: Vec<&Page> = pages(s.game).iter().filter(|p| !p.reader || s.reader).collect();
    let go = |icon: &str, about: String, verb, page: Option<&Page>, find: Option<&str>| Do {
        icon: icon.into(), about, verb, keys: None, aliases: vec![], act: Act::Settings { page: page.map(|p| p.id.clone()), find: find.map(String::from) },
    };
    let open = || row("s:open".into(), "Open Settings", "Settings", go("fas fa-cog", "The settings window, where you left it.".into(), "Open Settings", None, None));
    let page = |p: &Page| row(format!("s:{}", p.id), &p.name, "Settings Page", go("fas fa-cog", format!("The {} page in Settings. {}", p.name, p.about), "Open Settings", Some(p), None));
    let q = rest.join(" ");
    // "settings" alone, or "settings h" on the way to "settings hotkeys".
    if len(&q) < MIN_QUERY { return label(std::iter::once(open()).chain(pages.iter().map(|p| page(p))).collect()) }
    let typed = Typed::new(&q);
    let mut out = vec![];
    if rest.len() < all.len() || rank("Open Settings", &q) == Some(0) { out.push(open()) }
    let mut hits: Vec<(u8, &Page)> = pages.iter().filter_map(|p| Some((std::iter::once(&p.name).chain(&p.aliases).filter_map(|n| typed.on(n)).min()?, *p))).collect();
    hits.sort_by_key(|h| h.0);
    out.extend(hits.into_iter().take(MOST).map(|h| page(h.1)));
    // A label once, on its first page; a page's own name is its page.
    let mut seen = HashSet::new();
    let mut rows: Vec<(u8, Entry)> = vec![];
    for p in &pages {
        for l in &p.find {
            let low = l.to_lowercase();
            if seen.contains(&low) || low == p.name.to_lowercase() || p.aliases.iter().any(|a| a.to_lowercase() == low) { continue }
            let Some(r) = typed.on(l) else { continue };
            seen.insert(low);
            rows.push((r, row(format!("s:{}:{l}", p.id), l, &format!("Setting · {}", p.name), go("fas fa-sliders", format!("{l}, on the {} page in Settings.", p.name), "Go to the setting", Some(p), Some(l)))));
        }
    }
    rows.sort_by_key(|r| r.0);
    out.extend(rows.into_iter().take(MOST).map(|r| r.1));
    label(out)
}

/// A name a tool leads with: "watcher" opens the Watcher's Eye finder ahead of everything.
pub fn leads(tools: &[Entry], typed: &Typed) -> bool { typed.norm.encode_utf16().count() >= 4 && tools.iter().any(|t| typed.rank(&norm(&t.name)) == Some(0)) }
