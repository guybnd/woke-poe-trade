//! The tools whose settings are a list of the player's own: Regex library, Trade searches,
//! Atlas strategies.
use crate::data::Data;
use serde_json::{Value, json};
use std::collections::HashSet;
use woke_base::text::{trim, utf16};
use woke_options::{At, Doc, List, Page, Place, Row, by, next_id, tool};
use woke_searches::link;

fn text(v: &Value) -> &str { v.as_str().unwrap_or("") }
fn each(v: &Value) -> impl Iterator<Item = &Value> { v.as_array().into_iter().flatten() }
fn texts(v: &Value) -> Vec<&str> { each(v).filter_map(Value::as_str).collect() }
/// "maps, safe" as a list, and back.
fn tags(at: Place) -> Place {
    at.as_(|v| texts(&v).join(", ").into(), |v| text(&v).split(',').map(trim).filter(|t| !t.is_empty()).collect())
}
/// `[..]` or `{ "entries": [..] }`.
fn pasted(json: &str) -> Result<Vec<Value>, String> {
    let v: Value = serde_json::from_str(json).map_err(|_| "That isn't a list copied from here.")?;
    let list = if v.is_array() { v } else { v["entries"].clone() };
    let Value::Array(list) = list else { return Err("That isn't a list copied from here.".into()) };
    Ok(list.into_iter().filter(|e| e.is_object()).collect())
}
fn copied(all: &[Value], one: impl Fn(&Value) -> Value) -> String { serde_json::to_string_pretty(&all.iter().map(one).collect::<Vec<_>>()).unwrap_or_default() }
fn title() -> Row { Row::text("title", "Name of its window", tool("wmTitle"), "") }

// ---- Regex library ----

/// The game's patch now. Raise it each league (regex-library/widget.ts).
const PATCH: &str = "3.30";
/// The game's search box takes no more.
const MOST: usize = 250;
const ATLAS_FOLDER: &str = "Atlas strategies";
const POB_FOLDER: &str = "PoB builds";
const LIBRARY: &str = "woke-regex-library";

/// One term, quoted or a word: it can be turned round.
fn can_negate(t: &str) -> bool {
    let t = trim(t);
    if t.is_empty() { return false }
    match t.strip_prefix('"').and_then(|t| t.strip_suffix('"')) { Some(inner) => !inner.contains('"'), None => !t.contains(|c: char| c == '"' || c.is_whitespace()) }
}
/// What goes into the game's search box.
fn in_game(e: &Value) -> String {
    let (all, t) = (text(&e["text"]), trim(text(&e["text"])));
    if e["negate"] != true || !can_negate(t) { return all.into() }
    let inner = t.strip_prefix('"').and_then(|t| t.strip_suffix('"')).unwrap_or(t);
    if inner.starts_with('!') { format!("\"{inner}\"") } else { format!("\"!{inner}\"") }
}
fn library_list() -> Place {
    by(Doc::Tool, |v, a| if a.poe2 { v["poe2"]["entries"].clone() } else { v["entries"].clone() }, |v, list, a| {
        if a.poe2 && !v["poe2"].is_object() { v["poe2"] = json!({}) }
        if a.poe2 { v["poe2"]["entries"] = list } else { v["entries"] = list }
    })
}
fn new_regex(all: &[Value]) -> Value { json!({ "id": next_id(all), "name": "", "text": "", "category": "", "tags": [], "notes": "", "hotkey": null }) }
/// One string per line, "name = string" too; or what was copied from here.
fn regexes_in(input: &str, all: &[Value]) -> Result<Vec<Value>, String> {
    let input = trim(input);
    let next = next_id(all);
    let starts = |c: char| input.strip_prefix('[').map(|r| r.trim_start()).is_some_and(|r| r.starts_with(c));
    // A search string can start with a bracket too.
    if input.starts_with('{') || starts('{') || starts(']') {
        return Ok(pasted(input)?.into_iter().filter(|e| !text(&e["text"]).is_empty()).enumerate().map(|(i, e)| {
            let mut out = json!({ "id": next + i as i64, "name": text(&e["name"]), "text": e["text"], "category": text(&e["category"]), "tags": texts(&e["tags"]), "notes": text(&e["notes"]), "hotkey": null, "negate": e["negate"] == true });
            if !text(&e["patch"]).is_empty() { out["patch"] = e["patch"].clone() }
            out
        }).collect());
    }
    let mut out: Vec<Value> = vec![];
    for line in input.lines().map(trim).filter(|l| !l.is_empty() && !l.starts_with('#') && !l.starts_with("//")) {
        let cut = [line.find('\t').map(|i| (i, 1)), line.find(" = ").map(|i| (i, 3))].into_iter().flatten().filter(|c| c.0 > 0).min();
        let (name, string) = match cut { Some((i, n)) if !trim(&line[i + n..]).is_empty() => (trim(&line[..i]), trim(&line[i + n..])), _ => ("", line) };
        out.push(json!({ "id": next + out.len() as i64, "name": name, "text": string, "category": "Imported", "tags": [], "notes": "", "hotkey": null }));
    }
    if out.is_empty() { Err("Nothing to add: copy one search string per line first.".into()) } else { Ok(out) }
}
fn regexes_out(all: &[Value]) -> String {
    copied(all, |e| {
        let mut out = json!({ "name": e["name"], "text": e["text"], "category": e["category"], "tags": e["tags"], "notes": e["notes"] });
        if e["negate"] == true { out["negate"] = true.into() }
        if !text(&e["patch"]).is_empty() { out["patch"] = e["patch"].clone() }
        out
    })
}
fn regex_rows(at: &At) -> Vec<Row> {
    // Written in the words of the patch it's written in.
    let string = by(Doc::Tool, |e, _| e["text"].clone(), |e, v, _| { e["text"] = v; e["patch"] = PATCH.into() });
    let (shown, can) = (at.at(by(Doc::Tool, |e, _| e.clone(), |_, _, _| ())), at.field("text"));
    vec![
        Row::text("text", "Search string", at.at(string), "search string or regex").wide().shown(move |see| match utf16(&in_game(&see.get(&shown))) {
            n if n > MOST => format!("{n}/{MOST} characters: too long, the game cuts it off. Drop terms, or build map strings with the Map regex builder."),
            n => format!("{n}/{MOST} characters"),
        }),
        Row::text("name", "Name", at.field("name"), ""),
        Row::text("category", "Folder", at.field("category"), "Maps, Vendor"),
        Row::text("tags", "Tags", tags(at.field("tags")), "with commas between them"),
        Row::key("hotkey", "Hotkey", at.field("hotkey")),
        Row::text("notes", "Notes", at.field("notes"), ""),
        Row::switch("negate", "Highlight items without it", at.field("negate"), false).no_reset().hint("Wraps the term as \"!…\", so the search lights up everything that doesn't have it.").when(move |see| can_negate(text(&see.get(&can)))),
    ]
}
pub fn regex_library(_poe2: bool) -> Page {
    let name = |e: &Value| [&e["name"], &e["text"]].map(text).into_iter().find(|t| !t.is_empty()).unwrap_or("New string").to_string();
    Page::new(LIBRARY)
        .part("", vec![
            title(),
            Row::switch("keys", "Use each string's hotkey", tool("enableHotkeys"), true),
        ])
        .part("Saved strings", vec![Row::list("entries", "", List::new(library_list(), name, regex_rows).add("Add a string", |all, _| new_regex(all)).ordered().share(regexes_out, |t, all, _| regexes_in(t, all)))])
        .opens(first_poe2_list)
}

fn folder(path: &str) -> String { path.split('/').map(trim).filter(|p| !p.is_empty()).collect::<Vec<_>>().join("/") }
fn under(path: &str, root: &str) -> bool { path == root || path.strip_prefix(root).is_some_and(|r| r.starts_with('/')) }
/// The builds each game's Path of Building settings name, as folders of the library.
fn pob_folders(widgets: &[Value]) -> [HashSet<String>; 2] {
    let mut out = [HashSet::new(), HashSet::new()];
    let mut add = |game: &str, f: &Value| {
        let Some(out) = (match game { "poe1" => Some(0), "poe2" => Some(1), _ => None }).map(|i| &mut out[i]) else { return };
        let keys = |v: &Value| v.as_object().into_iter().flatten().map(|e| e.0.clone()).collect::<Vec<_>>();
        let all = [&f["buildOrder"], &f["pinned"]].into_iter().flat_map(each).chain([&f["activeBuild"]]).chain(f["followChars"].as_object().into_iter().flatten().map(|e| e.1)).filter_map(Value::as_str).map(String::from);
        for p in all.chain(keys(&f["loadouts"])).chain(keys(&f["myNotes"])).filter(|p| !p.is_empty()) {
            let cut = if p.to_lowercase().ends_with(".xml") { &p[..p.len() - 4] } else { &p };
            out.insert(folder(&format!("{POB_FOLDER}/{cut}")));
        }
    };
    for w in widgets.iter().filter(|w| w["wmType"] == "woke-pob-builds") {
        add(w["fieldsGame"].as_str().unwrap_or("poe1"), w);
        for (g, f) in w["byGame"].as_object().into_iter().flatten() { add(g, f) }
    }
    out
}
/// Only PoE 1 has something to put there.
fn poe1_only(path: &str, pob: &[HashSet<String>; 2]) -> bool {
    let p = folder(path);
    if under(&p, ATLAS_FOLDER) { return true }
    if under(&p, POB_FOLDER) { return pob[0].contains(&p) && !pob[1].contains(&p) }
    ["Heist", "Charts", "Bestiary", "Tattoo", "Runegraft", "Scarab", "Boat", "poe.re"].contains(&p.as_str())
}
/// PoE 1's own first strings, those of before too. "unidentified" is both games'.
fn poe1_starter(e: &Value) -> bool {
    const ALL: [(&str, &str); 14] = [
        ("Maps", "\"!eflec\""), ("Maps", "\"!eflec|t regen\""), ("Maps", "\"ops: \\+([89]\\d|\\d{3})%\""), ("Maps", "\"ze: \\+([3-9]\\d|\\d{3})%\""),
        ("Dump sorting", "\"m level: (6\\d|7[0-4])\""), ("Dump sorting", "\"quality: \\+20%\""),
        ("Maps", "\"tity: \\+([89]\\d|\\d{3})%\""), ("Maps", "\"Pack Size: +3\""), ("Maps", "Reflect"), ("Maps", "\"Cannot Leech\""),
        ("Dump sorting", "Currency"), ("Dump sorting", "\"Divination Card\""), ("Dump sorting", "\"Map Tier\""), ("", ""),
    ];
    ALL[..13].contains(&(folder(text(&e["category"])).as_str(), trim(text(&e["text"]))))
}
/// PoE 2's list, the first time its page is opened (regex-library/game-list.ts): what the
/// player had put into the shared one comes over, else it starts with the ready-made ones.
fn first_poe2_list(all: &mut Value, id: i64, poe2: bool) {
    if !poe2 { return }
    let widgets = all["widgets"].as_array().cloned().unwrap_or_default();
    let Some(i) = widgets.iter().position(|w| w["wmId"] == id) else { return };
    let mine = &widgets[i];
    if mine["poe2"]["entries"].is_array() { return }
    let mut list = json!({ "entries": [] });
    if widgets.iter().any(|w| w["wmType"] == LIBRARY && w["poe2Starters"] == true) {
        let pob = pob_folders(&widgets);
        let entries: Vec<Value> = each(&mine["entries"]).filter(|e| e["text"].is_string() && !poe1_starter(e) && !poe1_only(text(&e["category"]), &pob)).cloned().collect();
        let used: HashSet<String> = entries.iter().map(|e| folder(text(&e["category"]))).collect();
        let wanted = |v: &Value| -> Value {
            texts(v).into_iter().filter(|f| !poe1_only(f, &pob) && (!["Maps", "Dump sorting"].contains(f) || used.iter().any(|u| under(u, f)))).collect()
        };
        list["entries"] = entries.into();
        let folders = wanted(&mine["folders"]);
        if folders.as_array().is_some_and(|f| !f.is_empty()) { list["folders"] = folders }
        for k in ["folderOrder", "closedFolders"] { if mine[k].is_array() { list[k] = wanted(&mine[k]) } }
        if !text(&mine["sortBy"]).is_empty() { list["sortBy"] = mine["sortBy"].clone() }
        list["starters"] = true.into();
    }
    if list["starters"] != true && !widgets.iter().any(|w| w["wmType"] == LIBRARY && w["poe2"]["starters"] == true) {
        let new = Data::of(true).regexes.iter().enumerate().map(|(i, s)| { let mut e = json!({ "id": i + 1, "name": "", "text": "", "category": "", "tags": [], "notes": "", "hotkey": null }); for (k, v) in s.as_object().into_iter().flatten() { e[k] = v.clone() } e });
        list["entries"] = new.collect();
        list["starters"] = true.into();
    }
    all["widgets"][i]["poe2"] = list;
}

// ---- Trade searches ----

pub fn trade_searches(poe2: bool) -> Page {
    let list = by(Doc::Tool, |v, a| woke_searches::saved::list_of(v, a.poe2)["entries"].clone(), |v, list, a| woke_searches::change::list_mut(v, a.poe2)["entries"] = list);
    let name = |e: &Value| [&e["name"], &e["url"]].map(text).into_iter().find(|t| !t.is_empty()).unwrap_or("New search").to_string();
    let fields = move |at: &At| {
        // Your own link is no ready-made one any more.
        let url = by(Doc::Tool, |e, _| e["url"].clone(), |e, v, _| { e["url"] = v; if let Some(e) = e.as_object_mut() { e.shift_remove("preset"); } });
        vec![
            Row::text("url", "Link", at.at(url), if poe2 { "https://www.pathofexile.com/trade2/search/poe2/…" } else { "https://www.pathofexile.com/trade/search/…" }).wide()
                .hint("Paste a pathofexile.com/trade search link. Live searches end in /live.").wrong(|t| (!trim(t).is_empty() && !link::valid(trim(t))).then(|| "This isn't a link".into())),
            Row::text("name", "Name", at.field("name"), ""),
            Row::text("category", "Folder", at.field("category"), "Flips, Gear"),
            Row::text("tags", "Tags", tags(at.field("tags")), "with commas between them"),
            Row::text("notes", "Notes", at.field("notes"), ""),
            Row::key("overlay", "Key to open it in the overlay", at.field("hotkeyOverlay")),
            Row::key("browser", "Key to open it in your browser", at.field("hotkeyExternal")),
        ]
    };
    let out = |all: &[Value]| copied(all, |e| {
        let mut out = json!({ "name": e["name"], "url": e["url"], "category": e["category"], "tags": e["tags"], "notes": e["notes"] });
        if e["pinned"] == true { out["pinned"] = true.into() }
        out
    });
    let back = |t: &str, all: &[Value], _: &woke_options::See| {
        let next = next_id(all);
        let new: Vec<Value> = pasted(trim(t))?.into_iter().filter(|e| link::valid(text(&e["url"]))).enumerate().map(|(i, e)| {
            let mut out = json!({ "id": next + i as i64, "name": text(&e["name"]), "url": e["url"], "category": text(&e["category"]), "tags": texts(&e["tags"]), "notes": text(&e["notes"]), "hotkeyOverlay": null, "hotkeyExternal": null });
            if e["pinned"] == true { out["pinned"] = true.into() }
            out
        }).collect();
        if new.is_empty() { Err("There are no searches in what you copied.".into()) } else { Ok(new) }
    };
    Page::new("woke-trade-searches")
        .part("", vec![
            title(),
            Row::switch("keys", "Use each search's hotkey", tool("enableHotkeys"), true),
            Row::switch("league", "Open searches in the league you play", tool("followLeague"), true).hint("Even if they were saved in an older league. It's the league picked under Game & league."),
        ])
        .part("Saved searches", vec![Row::list("entries", "", List::new(list, name, fields).ordered().share(out, back)
            .add("Add a search", |all, _| json!({ "id": next_id(all), "name": "", "url": "", "category": "", "tags": [], "notes": "", "hotkeyOverlay": null, "hotkeyExternal": null })))])
}

// ---- Atlas strategies ----

/// Its place in the Regex library: one no strategy holds and nothing is filed in, so it
/// never starts with the strings of one that's gone.
fn own_folder(s: &Value, all: &[Value], settings: &Value) -> String {
    let name = match text(&s["name"]) { "" => "Untitled", n => n };
    let mut one = String::new();
    // A "/" in the name would nest it.
    for c in name.chars() { if matches!(c, '/' | '\\') { if !one.ends_with('-') { one.push('-') } } else { one.push(c) } }
    let base = folder(&format!("{ATLAS_FOLDER}/{}/{}", text(&s["folder"]), trim(&one)));
    let held: HashSet<&str> = all.iter().filter(|o| o["id"] != s["id"]).filter_map(|o| o["regexFolder"].as_str()).collect();
    let filed: HashSet<String> = each(&settings["widgets"]).filter(|w| w["wmType"] == LIBRARY).flat_map(|w| each(&w["entries"])).map(|e| folder(text(&e["category"]))).collect();
    (1..).map(|i| if i == 1 { base.clone() } else { format!("{base} ({i})") }).find(|f| !held.contains(f.as_str()) && !filed.contains(f)).unwrap_or(base)
}
fn threads(v: &Value) -> Value {
    each(v).filter(|t| !text(&t["type"]).is_empty()).take(3).map(|t| json!({ "type": t["type"], "count": t["count"].as_f64().filter(|n| *n != 0.).unwrap_or(1.).round().clamp(1., 10.) as i64 })).collect()
}
fn drop_draft(tool: &mut Value, id: &Value) { if let Some(d) = tool["drafts"].as_object_mut() { d.shift_remove(&id.to_string()); } }

pub fn atlas(_poe2: bool) -> Page {
    let all = || tool("strategies");
    let name = |e: &Value| match text(&e["name"]) { "" => "New strategy".to_string(), n => n.into() };
    let fields = move |at: &At| {
        let (read, write, which) = (at.field("treeUrl"), at.field("treeUrl"), at.which());
        // A link typed here goes over an unsaved change of the tree, which would hide it.
        let url = by(Doc::Tool, move |v, a| read.read(v, a), move |v, n, a| {
            write.write(v, n, a);
            let id = v["strategies"].as_array().and_then(|l| Some(l[which.find(l)?]["id"].clone()));
            if let Some(id) = id { drop_draft(v, &id) }
        });
        vec![
            Row::text("name", "Name", at.field("name"), "Strategy name"),
            Row::text("league", "League", at.field("league"), "Optional"),
            Row::text("tree", "Atlas tree link", url, "pathofexile.com, poeplanner or poeatlasplanner").wide(),
            Row::text("tags", "Tags", tags(at.field("tags")), "with commas between them"),
            Row::lines("scarabs", "Scarabs", at.field("scarabs"), "One per line"),
            Row::lines("device", "Map device, crafting, sextants", at.field("device"), ""),
            Row::text("regex", "Map mod regex", at.field("regex"), ""),
            Row::lines("notes", "Notes", at.field("notes"), ""),
        ]
    };
    let out = |all: &[Value]| copied(all, |e| { let mut out = json!({}); for k in ["name", "folder", "league", "tags", "treeUrl", "threads", "scarabs", "device", "regex", "notes"] { if !e[k].is_null() { out[k] = e[k].clone() } } out });
    let back = |t: &str, all: &[Value], see: &woke_options::See| {
        let mut had = all.to_vec();
        for e in pasted(trim(t))?.into_iter().filter(|e| e["name"].is_string() || e["treeUrl"].is_string()) {
            let mut s = json!({ "id": next_id(&had), "name": match text(&e["name"]) { "" => "Imported strategy", n => n }, "folder": folder(&text(&e["folder"]).replace('\\', "/")), "league": text(&e["league"]), "tags": texts(&e["tags"]), "treeUrl": text(&e["treeUrl"]), "threads": threads(&e["threads"]) });
            for k in ["scarabs", "device", "regex", "notes"] { s[k] = text(&e[k]).into() }
            s["regexFolder"] = own_folder(&s, &had, see.all()).into();
            had.push(s);
        }
        if had.len() == all.len() { Err("There are no strategies in what you copied.".into()) } else { Ok(had.split_off(all.len())) }
    };
    Page::new("woke-atlas-strategies")
        .part("", vec![title()])
        .part("Strategies", vec![Row::list("strategies", "", List::new(all(), name, fields).ordered().share(out, back)
            .add("Add a strategy", |all, see| {
                let mut s = json!({ "id": next_id(all), "name": "", "folder": "", "league": "", "tags": [], "treeUrl": "", "threads": [], "scarabs": "", "device": "", "regex": "", "notes": "" });
                s["regexFolder"] = own_folder(&s, all, see.all()).into();
                s
            })
            .came(|tool, s| if tool["selectedId"].is_null() { tool["selectedId"] = s["id"].clone() })
            .gone(|tool, s| {
                if tool["selectedId"] == s["id"] { tool["selectedId"] = Value::Null }
                // A strategy added next gets the same number.
                drop_draft(tool, &s["id"]);
                if let (Some(at), Some(id)) = (tool["pointsAt"].as_object_mut(), s["id"].as_i64()) { at.remove(&id.to_string()); }
            }))])
        .part("Atlas tree data", vec![Row::text("data", "Address", tool("dataUrl"), "https://raw.githubusercontent.com/grindinggear/atlastree-export/master/data.json").wide().hint("Leave it empty for GGG's own.")])
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn strings_are_taken_from_plain_lines() {
        let got = regexes_in("# mine\nNo reflect = \"!eflec\"\n\nquality\nA\tb = c\n", &[json!({ "id": 4 })]).unwrap();
        let short: Vec<_> = got.iter().map(|e| (e["id"].as_i64().unwrap(), text(&e["name"]), text(&e["text"]))).collect();
        assert_eq!(short, [(5, "No reflect", "\"!eflec\""), (6, "", "quality"), (7, "A", "b = c")]);
        assert_eq!(text(&regexes_in("[89]\\d%", &[]).unwrap()[0]["text"]), "[89]\\d%");
        assert!(regexes_in("  \n#x", &[]).is_err());
    }
    #[test]
    fn what_is_copied_comes_back() {
        let all = [json!({ "id": 9, "name": "a", "text": "x", "category": "Maps", "tags": ["t"], "notes": "n", "hotkey": "Alt + Z", "negate": true, "patch": "3.29" })];
        let back = regexes_in(&regexes_out(&all), &all).unwrap();
        assert_eq!(back, [json!({ "id": 10, "name": "a", "text": "x", "category": "Maps", "tags": ["t"], "notes": "n", "hotkey": null, "negate": true, "patch": "3.29" })]);
    }
    #[test]
    fn a_term_is_turned_round_as_the_game_reads_it() {
        let of = |t: &str| in_game(&json!({ "text": t, "negate": true }));
        assert_eq!([of("eflec"), of("\"a b\""), of("\"!a\""), of("a b")], ["\"!eflec\"", "\"!a b\"", "\"!a\"", "a b"]);
    }
    #[test]
    fn poe2_gets_a_list_of_its_own_once() {
        let mut all = json!({ "widgets": [{ "wmId": 3, "wmType": LIBRARY, "entries": [{ "id": 1, "text": "\"!eflec\"", "category": "Maps" }, { "id": 2, "text": "mine", "category": "Maps" }, { "id": 3, "text": "x", "category": "Heist" }], "folders": ["Maps", "Dump sorting", "Heist", "Mine"] }] });
        let shared = { let mut s = all.clone(); s["widgets"][0]["poe2Starters"] = true.into(); s };
        first_poe2_list(&mut all, 3, false);
        assert!(all["widgets"][0]["poe2"].is_null());
        first_poe2_list(&mut all, 3, true);
        assert_eq!(all["widgets"][0]["poe2"]["entries"].as_array().unwrap().len(), Data::of(true).regexes.len());
        let mut all = shared;
        first_poe2_list(&mut all, 3, true);
        assert_eq!(all["widgets"][0]["poe2"], json!({ "entries": [{ "id": 2, "text": "mine", "category": "Maps" }], "folders": ["Maps", "Mine"], "starters": true }));
    }
}
