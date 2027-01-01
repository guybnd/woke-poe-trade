//! The tools whose settings are a list of the player's own: Regex library, Trade searches,
//! Atlas strategies.
use serde_json::{Value, json};
use std::collections::HashSet;
use woke_base::text::trim;
use woke_options::{At, Doc, List, Page, Place, Row, by, next_id, tool};
use woke_regex_library as library;
use woke_searches::link;
use woke_tree::paths::clean;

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
fn title() -> Row { Row::text("title", "Window Title", tool("wmTitle"), "").sign('\u{f031}').words("name of its window") }

// ---- Regex library ----

fn library_list() -> Place { by(Doc::Tool, |v, a| library::list::list_of(v, a.poe2)["entries"].clone(), |v, list, a| library::change::list_mut(v, a.poe2)["entries"] = list) }
fn new_regex(all: &[Value]) -> Value { library::starters::empty(next_id(all)) }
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
    let string = by(Doc::Tool, |e, _| e["text"].clone(), |e, v, _| { e["text"] = v; e["patch"] = library::starters::patch().into() });
    let (shown, can) = (at.at(by(Doc::Tool, |e, _| e.clone(), |_, _, _| ())), at.field("text"));
    vec![
        Row::text("text", "Search String", at.at(string), "search string or regex").wide().shown(move |see| match library::list::Regex::read(&see.get(&shown)).marks() {
            m if m.too_long => format!("{}/{} characters: too long, the game cuts it off. Drop terms, or build map strings with the Map regex builder.", m.length, library::starters::most()),
            m => format!("{}/{} characters", m.length, library::starters::most()),
        }),
        Row::text("name", "Name", at.field("name"), ""),
        Row::text("category", "Folder", at.field("category"), "Maps, Vendor"),
        Row::text("tags", "Tags", tags(at.field("tags")), "with commas between them"),
        Row::key("hotkey", "Hotkey", at.field("hotkey")),
        Row::text("notes", "Notes", at.field("notes"), ""),
        Row::switch("negate", "Exclude Matches", at.field("negate"), false).no_reset().hint("Wraps the term as \"!…\", so the search lights up everything that doesn't have it.").when(move |see| library::text::can_negate(text(&see.get(&can)))),
    ]
}
pub fn regex_library(_poe2: bool) -> Page {
    let name = |e: &Value| [&e["name"], &e["text"]].map(text).into_iter().find(|t| !t.is_empty()).unwrap_or("New String").to_string();
    Page::new(library::KIND)
        .part("", vec![
            title(),
            Row::switch("keys", "String Hotkeys", tool("enableHotkeys"), true).sign('\u{f11c}').words("use string hotkeys use each string's hotkey"),
        ])
        .part("Saved Strings", vec![Row::list("entries", "", List::new(library_list(), name, regex_rows).add("Add a String", |all, _| new_regex(all)).ordered().share(regexes_out, |t, all, _| regexes_in(t, all)))]).sign('\u{f02d}')
        .opens(|all, id, poe2| {
            if poe2 { library::poe2::make_for(all, id) }
            if library::poe2::needs(all, poe2) { library::poe2::set_up(all) }
        })
}

// ---- Trade searches ----

pub fn trade_searches(poe2: bool) -> Page {
    let list = by(Doc::Tool, |v, a| woke_searches::saved::list_of(v, a.poe2)["entries"].clone(), |v, list, a| woke_searches::change::list_mut(v, a.poe2)["entries"] = list);
    let name = |e: &Value| [&e["name"], &e["url"]].map(text).into_iter().find(|t| !t.is_empty()).unwrap_or("New Search").to_string();
    let fields = move |at: &At| {
        // Your own link is no ready-made one any more.
        let url = by(Doc::Tool, |e, _| e["url"].clone(), |e, v, _| { e["url"] = v; if let Some(e) = e.as_object_mut() { e.shift_remove("preset"); } });
        vec![
            Row::text("url", "Link", at.at(url), if poe2 { "https://www.pathofexile.com/trade2/search/poe2/…" } else { "https://www.pathofexile.com/trade/search/…" }).wide().whole()
                .hint("Paste a pathofexile.com/trade search link. Live searches end in /live.").wrong(|t| (!trim(t).is_empty() && !link::valid(trim(t))).then(|| "This isn't a link".into())),
            Row::text("name", "Name", at.field("name"), ""),
            Row::text("category", "Folder", at.field("category"), "Flips, Gear"),
            Row::text("tags", "Tags", tags(at.field("tags")), "with commas between them"),
            Row::text("notes", "Notes", at.field("notes"), ""),
            Row::key("overlay", "Overlay Hotkey", at.field("hotkeyOverlay")).words("key to open it in the overlay"),
            Row::key("browser", "Browser Hotkey", at.field("hotkeyExternal")).words("key to open it in your browser"),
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
            Row::switch("keys", "Search Hotkeys", tool("enableHotkeys"), true).sign('\u{f11c}').words("use search hotkeys use each search's hotkey"),
            Row::switch("league", "Current League", tool("followLeague"), true).sign('\u{f024}').words("use current league open searches in the league you play").hint("Even if they were saved in an older league. It's the league picked under Game & League."),
        ])
        .part("Saved Searches", vec![Row::list("entries", "", List::new(list, name, fields).ordered().share(out, back)
            .add("Add a Search", |all, _| json!({ "id": next_id(all), "name": "", "url": "", "category": "", "tags": [], "notes": "", "hotkeyOverlay": null, "hotkeyExternal": null })))]).sign('\u{f02d}')
}

// ---- Atlas strategies ----

/// Its place in the Regex library: one no strategy holds and nothing is filed in, so it
/// never starts with the strings of one that's gone.
fn own_folder(s: &Value, all: &[Value], settings: &Value) -> String {
    let name = match text(&s["name"]) { "" => "Untitled", n => n };
    let mut one = String::new();
    // A "/" in the name would nest it.
    for c in name.chars() { if matches!(c, '/' | '\\') { if !one.ends_with('-') { one.push('-') } } else { one.push(c) } }
    let base = clean(&format!("{}/{}/{}", library::ATLAS, text(&s["folder"]), trim(&one)));
    let held: HashSet<&str> = all.iter().filter(|o| o["id"] != s["id"]).filter_map(|o| o["regexFolder"].as_str()).collect();
    let filed: HashSet<String> = each(&settings["widgets"]).filter(|w| w["wmType"] == library::KIND).flat_map(|w| each(&w["entries"])).map(|e| clean(text(&e["category"]))).collect();
    (1..).map(|i| if i == 1 { base.clone() } else { format!("{base} ({i})") }).find(|f| !held.contains(f.as_str()) && !filed.contains(f)).unwrap_or(base)
}
fn threads(v: &Value) -> Value {
    each(v).filter(|t| !text(&t["type"]).is_empty()).take(3).map(|t| json!({ "type": t["type"], "count": t["count"].as_f64().filter(|n| *n != 0.).unwrap_or(1.).round().clamp(1., 10.) as i64 })).collect()
}
fn drop_draft(tool: &mut Value, id: &Value) { if let Some(d) = tool["drafts"].as_object_mut() { d.shift_remove(&id.to_string()); } }

pub fn atlas(_poe2: bool) -> Page {
    let all = || tool("strategies");
    let name = |e: &Value| match text(&e["name"]) { "" => "New Strategy".to_string(), n => n.into() };
    let fields = move |at: &At| {
        let (read, write, which) = (at.field("treeUrl"), at.field("treeUrl"), at.which());
        // A link typed here goes over an unsaved change of the tree, which would hide it.
        let url = by(Doc::Tool, move |v, a| read.read(v, a), move |v, n, a| {
            write.write(v, n, a);
            let id = v["strategies"].as_array().and_then(|l| Some(l[which.find(l)?]["id"].clone()));
            if let Some(id) = id { drop_draft(v, &id) }
        });
        vec![
            Row::text("name", "Name", at.field("name"), "Strategy Name"),
            Row::text("league", "League", at.field("league"), "Optional"),
            Row::text("tree", "Atlas Tree Link", url, "pathofexile.com, poeplanner or poeatlasplanner").wide().whole(),
            Row::text("tags", "Tags", tags(at.field("tags")), "with commas between them"),
            Row::lines("scarabs", "Scarabs", at.field("scarabs"), "One per line"),
            Row::lines("device", "Map Device", at.field("device"), ""),
            Row::text("regex", "Map Regex", at.field("regex"), "").words("map mod regex"),
            Row::lines("notes", "Notes", at.field("notes"), ""),
        ]
    };
    let out = |all: &[Value]| copied(all, |e| { let mut out = json!({}); for k in ["name", "folder", "league", "tags", "treeUrl", "threads", "scarabs", "device", "regex", "notes"] { if !e[k].is_null() { out[k] = e[k].clone() } } out });
    let back = |t: &str, all: &[Value], see: &woke_options::See| {
        let mut had = all.to_vec();
        for e in pasted(trim(t))?.into_iter().filter(|e| e["name"].is_string() || e["treeUrl"].is_string()) {
            let mut s = json!({ "id": next_id(&had), "name": match text(&e["name"]) { "" => "Imported strategy", n => n }, "folder": clean(&text(&e["folder"]).replace('\\', "/")), "league": text(&e["league"]), "tags": texts(&e["tags"]), "treeUrl": text(&e["treeUrl"]), "threads": threads(&e["threads"]) });
            for k in ["scarabs", "device", "regex", "notes"] { s[k] = text(&e[k]).into() }
            s["regexFolder"] = own_folder(&s, &had, see.all()).into();
            had.push(s);
        }
        if had.len() == all.len() { Err("There are no strategies in what you copied.".into()) } else { Ok(had.split_off(all.len())) }
    };
    Page::new("woke-atlas-strategies")
        .part("", vec![title()])
        .part("Strategies", vec![Row::list("strategies", "", List::new(all(), name, fields).ordered().share(out, back)
            .add("Add a Strategy", |all, see| {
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
            }))]).sign('\u{f279}')
        .part("Atlas Tree Data", vec![Row::text("data", "Address", tool("dataUrl"), "https://raw.githubusercontent.com/grindinggear/atlastree-export/master/data.json").wide().whole().hint("Empty: GGG's own.")]).sign('\u{f0ac}')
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
    fn a_second_library_brings_its_own_strings_to_poe2() {
        let of = |id: i64, text: &str| json!({ "wmId": id, "wmType": library::KIND, "poe2Starters": true, "entries": [{ "id": 1, "name": "", "text": text, "category": "Mine", "tags": [], "notes": "" }] });
        let mut all = json!({ "widgets": [of(3, "first"), of(4, "second")] });
        (regex_library(true).opens.unwrap())(&mut all, 4, true);
        let texts = |i: usize| all["widgets"][i]["poe2"]["entries"].as_array().unwrap().iter().map(|e| text(&e["text"]).to_string()).collect::<Vec<_>>();
        assert!(texts(0).contains(&"first".into()) && !texts(0).contains(&"second".into()));
        assert_eq!(texts(1), ["second"]);
    }
    #[test]
    fn what_is_copied_comes_back() {
        let all = [json!({ "id": 9, "name": "a", "text": "x", "category": "Maps", "tags": ["t"], "notes": "n", "hotkey": "Alt + Z", "negate": true, "patch": "3.29" })];
        let back = regexes_in(&regexes_out(&all), &all).unwrap();
        assert_eq!(back, [json!({ "id": 10, "name": "a", "text": "x", "category": "Maps", "tags": ["t"], "notes": "n", "hotkey": null, "negate": true, "patch": "3.29" })]);
    }
}
