//! Each tool's own settings. What a tool's keys are comes from the settings' list of tools.
use crate::data::{Data, Flip};
use serde_json::{Value, json};
use std::rc::Rc;
use woke_options::{Around, Do, Doc, Dress, List, Page, Place, Row, See, all, button, by, fact, next_id, num, numbers, picks, tool};
use woke_settings::game_fields::on_top;
use woke_ui::theme::{DIM, INFO, WARN};

fn text(v: &Value) -> &str { v.as_str().unwrap_or("") }
fn each(v: &Value) -> impl Iterator<Item = &Value> { v.as_array().into_iter().flatten() }
/// A field of the first tool of that kind, from a page that isn't its own.
pub fn of_first(kind: &'static str, name: &'static str) -> Place {
    let at = || if ["woke-loot-filter", "woke-pob-builds"].contains(&kind) { by_game(name) } else { tool(name) };
    let (a, b) = (at(), at());
    let is = move |w: &Value| w["wmType"] == kind;
    by(Doc::All, move |v, x| each(&v["widgets"]).find(|w| is(w)).map_or(Value::Null, |w| a.read(w, x)), move |v, n, x| {
        if let Some(w) = v["widgets"].as_array_mut().and_then(|l| l.iter_mut().find(|w| is(w))) { b.write(w, n, x) }
    })
}
/// As `name`, but PoE 2's own in PoE 2, in `poe2`. `fresh`: what stands there before anything was set.
fn per_game(name: &'static str, fresh: Value) -> Place {
    let (one, two) = (tool(name), tool("poe2").at(name));
    // "route.leagueStart" is two steps down.
    let two = if name.contains('.') { name.split('.').fold(tool("poe2"), |p, k| p.at(k)) } else { two };
    let (a, b) = (one.clone(), two.clone());
    by(Doc::Tool, move |v, x| if x.poe2 { b.read(v, x) } else { a.read(v, x) }, move |v, n, x| {
        if !x.poe2 { return one.write(v, n, x) }
        if !v["poe2"].is_object() { v["poe2"] = fresh.clone() }
        two.write(v, n, x)
    })
}
/// A field that the loot filter or PoB builds keeps for each game: at the top of the entry for the game that
/// `fieldsGame` says, else under `byGame` (woke_settings::game_fields).
fn by_game(name: &'static str) -> Place {
    fn here(x: &Around) -> &'static str { if x.poe2 { "poe2" } else { "poe1" } }
    let (a, b) = (tool(name), tool(name));
    by(Doc::Tool, move |v, x| a.read(if on_top(v) == here(x) { v } else { &v["byGame"][here(x)] }, x), move |v, n, x| {
        if on_top(v) == here(x) { return b.write(v, n, x) }
        if n.is_null() && !v["byGame"][here(x)].is_object() { return }
        if !v["byGame"].is_object() { v["byGame"] = json!({}) }
        // What a game's first start puts there (loot-filter/game-fields.ts, pob-builds/game-fields.ts).
        let fresh = if v["wmType"] == "woke-loot-filter" { json!({ "ownBase": true, "lootFresh": true }) } else {
            json!({ "buildsDir": "", "pobExe": "", "pinned": [], "activeBuild": null, "followChars": {}, "followOff": [], "loadouts": {} })
        };
        let mine = &mut v["byGame"][here(x)];
        if !mine.is_object() { *mine = fresh }
        b.write(mine, n, x)
    })
}
/// PoE 2's stands under a name of its own.
fn or_poe2(one: &'static str, two: &'static str) -> Place {
    let pick = move |p2: bool| tool(if p2 { two } else { one });
    by(Doc::Tool, move |v, x| pick(x.poe2).read(v, x), move |v, n, x| pick(x.poe2).write(v, n, x))
}
/// A list of those left out, shown as those that are in. `all`: every one there is.
fn left_out(at: Place, all: Vec<String>) -> Place {
    let (read, write, names) = (at.clone(), at, all.clone());
    let out = |v: &Value| -> Vec<String> { each(v).filter_map(|v| v.as_str().map(String::from)).collect() };
    by(read.doc, move |v, x| { let gone = out(&read.read(v, x)); names.iter().filter(|n| !gone.contains(n)).cloned().collect() }, move |v, on, x| {
        let on = out(&on);
        let mut gone: Vec<String> = out(&write.read(v, x)).into_iter().filter(|g| !on.contains(g)).collect();
        gone.extend(all.iter().filter(|n| !on.contains(n)).filter(|n| !gone.contains(n)).cloned().collect::<Vec<_>>());
        write.write(v, json!(gone), x)
    })
}
fn title() -> Row { Row::text("title", "Window Title", tool("wmTitle"), "").sign('\u{f031}').words("name of its window") }
const ANY: (f64, f64) = (0., f64::MAX);
const OVER_NONE: (f64, f64) = (f64::MIN_POSITIVE, f64::MAX);

pub fn pob_builds(poe2: bool) -> Page {
    let signed_in = |see: &See| see.on(&fact("signedIn"));
    let mut rows = vec![
        title(),
        Row::folder("folder", "Builds Folder", by_game("buildsDir"), "Documents\\Path of Building\\Builds", "The usual one").sign('\u{f07c}'),
        Row::file("exe", "Path of Building", by_game("pobExe"), &["exe"], "C:\\…\\Path of Building.exe", "The one installed on this PC").sign('\u{f542}').hint("What \"Open in PoB\" opens. Empty: the one installed on this PC."),
    ];
    if !poe2 {
        rows.extend([
            Row::switch("icon", "Draw Tree on Click", tool("treeOnIconClick"), true).sign('\u{f2d0}').words("dock icon draws tree dock icon click draws on the passive tree").hint("With the tree open in game, a click on the build's dock icon draws the build over it.\n- A second click hides it.\n- Anywhere else the click opens this window as before.\n- Its [[Right-click]] menu and hover card have the same option."),
            Row::switch("refunds", "Mark Refund Nodes", tool("treeRefunds"), true).sign('\u{f0e2}').words("mark nodes to refund on the passive tree").hint("The build drawing marks in red the nodes you've taken that this tree doesn't have.\n- Only nodes on screen and joined to your taken ones are checked.\n- Masteries and the ascendancy aren't."),
        ]);
    }
    rows.extend([
        Row::switch("marks", "Compare Gems", tool("characterGemMarks"), false).words("mark gems against your character").hint("In the build window, beside each gem:\n- Your level/quality in amber where yours is lower.\n- **none** where you don't socket it.\n- Hover a gem for your numbers. Also on the Links heading.").when(signed_in),
        Row::switch("read", "Auto Read Character", tool("characterAutoRead"), false).words("read your character on area changes").hint("For the build window's **Character** tab, which compares the character you play with a build.\n- At most every 5 minutes.\n- Off, it's read only when you press **Read now**.\n- Reading never changes the build.").when(signed_in),
        Row::switch("live", "Save as PoB Build", tool("characterLiveBuild"), true).words("save your character as a pob build").hint("Each read writes **Live/(character name).xml** to your builds folder, so PoB opens your real gear, gems and tree.\n- The build you picked is never changed.").when(signed_in),
    ]);
    Page::new("woke-pob-builds").part("", rows)
}

pub const PINS: [(&str, &str); 8] = [("run", "Run Time"), ("act", "Act Time"), ("delta", "Ahead or Behind Your Best"), ("boss", "Time to Next Boss, Against Your Best"), ("zone", "Time in This Zone"), ("level", "Level and XP Penalty"), ("step", "Current Step"), ("hint", "Area Hint for the Current Step")];
pub fn campaign(poe2: bool) -> Page {
    let fresh = json!({ "step": 0, "state": { "townTrip": null }, "route": { "leagueStart": true, "library": true, "bandit": "kill" }, "craftsFolded": true });
    let fresh = { let mut f = fresh; f["state"] = json!({}); f };
    let of = move |name| per_game(name, fresh.clone());
    let (league, library, bandit) = (of("route.leagueStart"), of("route.library"), of("route.bandit"));
    let step = {
        let at = [of("step"), league.clone(), library.clone(), bandit.clone()];
        move |see: &See| {
            let [step, league, library, bandit] = at.each_ref().map(|p| see.get(p));
            let of = Data::of(see.poe2).steps.get(&format!("{} {} {}", league != false, library != false, bandit.as_str().unwrap_or("kill"))).copied().unwrap_or(0);
            format!("Step {} of {of}", (step.as_i64().unwrap_or(0) + 1).min(of))
        }
    };
    let again = Do::Change(Doc::Tool, Rc::new(move |v: &mut Value, x: &Around| {
        let p = if x.poe2 { &mut v["poe2"] } else { v };
        if !p.is_object() { return }
        p["step"] = 0.into();
        if let Some(s) = p["state"].as_object_mut() { s.shift_remove("townTrip"); }
    }));
    let mut route = vec![Row::switch("start", "League Start", league, true).sign('\u{f024}').shown(move |_| if poe2 { "Vendor checks, the Act 1 workshop and other extra stops" } else { "Trials, the Den and other extra stops" }.into())];
    if !poe2 {
        route.push(Row::switch("library", "Siosa's Library", library, true).sign('\u{f02d}').words("siosa's library in act 3").hint("The stop for gems"));
        route.push(Row::pick("bandits", "Bandits", bandit, "kill", picks(&[("kill", "Kill All"), ("oak", "Help Oak"), ("kraityn", "Help Kraityn"), ("alira", "Help Alira")])).sign('\u{f0e3}').drop());
    }
    route.push(Row::buttons("again", "Current Step", vec![button("Restart Route", again).sure("Back to step 1?")]).sign('\u{f3c5}').words("where you are").shown(step));
    let mut card = vec![
        Row::number("steps", "Steps Shown", tool("cardSteps"), 3., (1., 8.), "").sign('\u{f0ae}').words("steps on the card"),
        Row::number("behind", "Finished Steps", tool("cardBehind"), 1., (0., 5.), "").sign('\u{f00c}').words("finished steps shown finished steps on the card").hint("Shown faded above the current step, with how long each took. 0 hides them."),
    ];
    if !poe2 { card.push(Row::switch("build", "Active Build", tool("showBuild"), true).sign('\u{f542}').words("show active build active build on the card").hint("Its tree and main gems, from Path of Building")) }
    let notes = tool("actNotes");
    let acts = if poe2 { 6 } else { 11 };
    let act = |n: i32| if !poe2 && n == 11 { "Epilogue".to_string() } else { format!("Act {n}") };
    Page::new("woke-campaign")
        .part("", vec![title(), follow_char()])
        .part("Route", route).sign('\u{f4d7}').hint(if poe2 { "Steps move on as you enter each zone." } else { "Steps move on as you enter each zone. Route from exile-leveling (MIT)." })
        .part("Guide Card", card).sign('\u{f2bb}')
        .part("Levelling Overlay", vec![Row::many("pins", "", tool("pins").or(json!([])), picks(&PINS)).words("pins times level xp")]).sign('\u{f06e}')
        
        .part("Act Notes", (1..=acts).map(|n| Row::lines(format!("act-{n}"), act(n), notes.at(if poe2 { format!("poe2-{n}") } else { n.to_string() }), "Notes")).collect()).sign('\u{f249}')
        .folded()
        .part("Zone Notes", vec![Row::list("zones", "", List::new(tool("zoneNotes"), |e| match text(&e["zone"]) { "" => "New Note".into(), z => z.into() }, |at| vec![Row::text("zone", "Zone", at.field("zone"), "The Ledge"), Row::lines("text", "Reminder", at.field("text"), "")])
            .add("Add a Zone Note", |all, _| json!({ "id": next_id(all), "zone": "", "text": "" })))]).sign('\u{f249}').folded()
}
/// Campaign's and the run timer's own: each game has one.
fn follow_char() -> Row { Row::text("char", "Character", or_poe2("charName", "charNamePoe2"), "The One You Play").sign('\u{f007}').whole().hint("Only follow this character's level-ups. Empty: whoever you played last.") }

pub fn run_timer(poe2: bool) -> Page {
    let runs = move |see: &See| each(if see.poe2 { &see.tool()["poe2"]["history"] } else { &see.tool()["history"] }).count();
    let clear = Do::Change(Doc::Tool, Rc::new(|v: &mut Value, x: &Around| {
        let of = if x.poe2 { &mut v["poe2"] } else { v };
        if of.is_object() { of["history"] = json!([]); of["compareTo"] = Value::Null }
    }));
    Page::new("woke-run-timer").part("", vec![
        title(),
        follow_char(),
        Row::switch("start", "Auto Start", tool("autoStart"), true).sign('\u{f0e7}').words("start a run by itself").shown(move |_| format!("When a character enters {}", if poe2 { "The Riverbank" } else { "The Twilight Strand" })),
        Row::switch("sub", "Boss Splits", tool("subSplits"), true).sign('\u{f0ae}').words("sub-splits for key bosses each act's last boss").shown(move |_| if poe2 { "Count Geonor, Jamanra, Doryani…: timed when you enter their area" } else { "Brutus, Merveil, Dominus, Kitava…: timed when they first speak, or when you enter their area" }.into()),
        Row::buttons("clear", "Saved Runs", vec![button("Clear Past Runs", clear).sure("Delete every saved run, your best too?").off(move |see| runs(see) == 0)]).sign('\u{f1da}').shown(move |see| match runs(see) { 0 => "None yet".into(), 1 => "1 run".into(), n => format!("{n} runs") }),
    ]).hint(if poe2 {
        "A run splits as you enter each act and ends at The Ziggurat Refuge. PoE 1 and PoE 2 runs are kept apart.\nStart, pause or end it with the buttons at the top of the Run Timer window."
    } else {
        "A run splits as you enter each act and ends at the Epilogue after Kitava.\nStart, pause or end it with the buttons at the top of the Run Timer window."
    })
}

pub fn lab(_: bool) -> Page {
    const URLS: [(&str, &str, &str); 4] = [("normal", "Normal", "https://www.poelab.com/gtgax"), ("cruel", "Cruel", "https://www.poelab.com/r8aws"), ("merciless", "Merciless", "https://www.poelab.com/riikv"), ("uber", "Uber", "https://www.poelab.com/wfbra")];
    Page::new("woke-lab")
        .part("", vec![
            Row::pick("which", "Default Difficulty", tool("defaultDifficulty"), "uber", Rc::new(|_: &See| URLS.iter().map(|u| (u.0.into(), u.1.into())).collect())).words("usual difficulty").sign('\u{f091}'),
            Row::switch("auto", "Auto Load Layout", tool("autoOpen"), true).sign('\u{f0e7}').words("load the layout at aspirants' plaza").hint("Into the lab icon as you enter: the usual difficulty first, then the real one from the first room."),
            Row::lines("notes", "Lab Notes", tool("notes"), "Gems you're after, trial status, tips…").sign('\u{f249}'),
        ])
        .part("Layout Pages", URLS.iter().map(|u| Row::text(format!("url-{}", u.0), u.1, tool("urls").at(u.0), u.2).whole()).collect()).sign('\u{f0ac}').hint("Leave empty to use poelab.com's daily pages.")
}
pub fn lab_gems(_: bool) -> Page {
    Page::new("woke-lab-gems").part("", vec![
        Row::pick("top", "Gems per Colour", tool("topN"), 5, numbers(&[(3, "Top 3"), (5, "Top 5"), (8, "Top 8")])).sign('\u{f3a5}').words("gems shown per colour"),
        Row::pick("lab", "Runner: Lab", tool("runnerLab"), "merciless", picks(&[("merciless", "Merciless"), ("eternal", "Eternal")])).sign('\u{f554}').hint("Merciless: free entry. Eternal: takes an Offering. Used with the panel's Runner chip."),
        Row::number("cost", "Runner: Gem Cost", tool("runnerGemCost"), 1., ANY, "c").sign('\u{f51e}').hint("What the gem you put in the font costs, in chaos."),
        Row::number("minutes", "Runner: Minutes per Run", tool("runnerMinutes"), 6., ANY, "min").sign('\u{f2f2}'),
    ])
}
pub fn challenges(_: bool) -> Page {
    Page::new("woke-challenges").ask("stash-auth-status", json!({})).part("", vec![
        super::general::account_name("Name#1234").hint("Progress syncs from your public profile. No login needed.")
            .shown(|see| if text(&see.all()["accountName"]).trim().is_empty() && super::general::signed_name(see.facts()).is_empty() { "Set it to sync progress from your profile".into() } else { String::new() }),
        Row::switch("dock", "Dock Icon", tool("dockIcon"), false).sign('\u{f2d0}').words("show an icon in the dock").hint("With your count and the next challenges."),
        Row::text("url", "Guide Page", tool("url"), "https://craniumviolence.github.io/").sign('\u{f0ac}').wide().whole(),
    ])
}

const SKIP: &str = "Zealot's Vault\nScholar's Vault\nArkhon's Vault\nMachinist's Vault";
pub fn sessions(_: bool) -> Page {
    let areas = tool("skipAreas").as_(|v| match v { Value::Null => SKIP.into(), v => each(&v).map(text).collect::<Vec<_>>().join("\n").into() }, |v| {
        let Value::String(typed) = v else { return Value::Null };
        let mut out: Vec<&str> = vec![];
        for a in typed.split([',', '\n']).map(woke_base::text::trim) { if !a.is_empty() && !out.iter().any(|o| o.to_lowercase() == a.to_lowercase()) { out.push(a) } }
        json!(out)
    });
    let fields = tool("glanceFields").or(json!(["map", "time", "maps", "profit", "last"]));
    let (after, bar) = (|see: &See| see.tool()["afterMap"] != false, |see: &See| see.tool()["glance"] != false);
    Page::new("woke-session-analytics").part("After a Map", vec![
        Row::switch("after", "Map Summary", tool("afterMap"), true).sign('\u{f15c}').words("summary after each map").hint("When you leave a map: its time against your usual, deaths and what you met.\n- [[Click]] to dismiss\n- [[Drag]] to move, or its corner to resize"),
        Row::pick("after-stays", "Summary Duration", tool("chipSeconds"), 8, numbers(&[(5, "5 s"), (8, "8 s"), (15, "15 s"), (30, "30 s"), (0, "Next Map")])).sign('\u{f2f2}').words("it stays until the next map").when(after).hint("**Next Map**: until you enter another map."),
    ]).sign('\u{f024}').part("During a Map", vec![
        Row::switch("bar", "Progress Bar", tool("glance"), true).sign('\u{f828}').hint("A thin line over the game: the map you're in, its time so far, and this session.\n- [[Drag]] to move, with the overlay open"),
        Row::pick("bar-shows", "Bar Visibility", tool("glanceShow"), "map", picks(&[("map", "Maps"), ("run", "Runs"), ("game", "Always")])).sign('\u{f06e}').words("show bar bar shows").when(bar).hint("- **Maps**: only in a map.\n- **Runs**: also between the maps of a Net Worth strategy run.\n- **Always**: also between maps, for the whole session."),
        Row::many("bar-fields", "Bar Contents", fields, picks(&[("map", "Map and Tier"), ("time", "Map Time"), ("deaths", "Deaths"), ("mechanics", "Mechanics"), ("maps", "Maps"), ("profit", "Profit"), ("perHour", "Per Hour"), ("total", "Total Time"), ("avg", "Average Map"), ("last", "Last Map")])).words("on the bar").sign('\u{f0ae}').when(bar)
            .hint("**Map time** turns amber once past your usual time for it.\n**Deaths** and **Mechanics** come up once there are any.\n**Maps** to **Average map** are the strategy run's, or this session's with no run going.\n**Last map** shows between maps."),
    ]).sign('\u{f279}').part("Maps", vec![
        Row::lines("skip", "Excluded Areas", areas, "One area per line").words("not counted as maps").back(|see| !see.tool()["skipAreas"].is_null())
        .hint("One area per line, by the name the game shows when you enter it.\nFrom now on, left out of the session's maps, map and hideout time, averages and the strip."),
    ]).sign('\u{f5a0}')
}
pub fn stacked_decks(_: bool) -> Page {
    Page::new("woke-stacked-decks").part("", vec![
        Row::number("hit", "Big Hit Value", tool("hitDiv"), 1., OVER_NONE, "div").words("big hit at").sign('\u{f51e}').hint("A card worth this many divines or more is a big hit."),
        Row::switch("popup", "Big Hit Popup", tool("hitPopup"), true).sign('\u{f27a}').words("popup on a big hit").hint("Shows the card, its value, which deck it was and the session's result for a few seconds."),
        Row::switch("sound", "Big Hit Sound", tool("hitSound"), false).sign('\u{f028}').words("sound on a big hit").hint("A short chime."),
        Row::number("under", "Hide Below", tool("cheapUnder"), 2., ANY, "c").sign('\u{f070}').words("hide cards under").hint("Cards worth less than this fold into one line under the card list. 0 lists every card."),
        Row::switch("count", "Count Cheap Cards", tool("countCheap"), true).sign('\u{f1ec}').words("count them in got and result").hint("Off: Got, Result and the chart only count cards worth the amount above or more, as if you never sold the cheap ones."),
        Row::buttons("weights", "Prohibited Library", vec![button("See Them", Do::Link("https://docs.google.com/spreadsheets/d/1PmGES_e1on6K7O5ghHuoorEjruAVb7dQ5m7PGrW7t80".into()))]).sign('\u{f02d}').words("card weights from the community's prohibited library, with thanks"),
    ]).hint("A session starts with the first card and ends after 15 minutes without one. You can start a new one from the icon.\nThe price check of a Stacked Deck says whether to open or sell them.")
}

const WEIGHTS: [(&str, &str, f64); 7] = [("quantity", "Atlas Drops", 1.), ("rarity", "Item Rarity", 0.4), ("packSize", "Pack Size", 0.8), ("currency", "More Currency", 1.), ("scarabs", "More Threads", 1.), ("maps", "More Maps", 0.6), ("divCards", "More Div Cards", 0.6)];
/// The profile in use, else the first.
fn profile(v: &Value) -> Option<usize> { let l = v["profiles"].as_array()?; l.iter().position(|p| p["id"] == v["activeProfile"]).or((!l.is_empty()).then_some(0)) }
/// What the profile in use rates that isn't in the game any more.
fn dead_ratings(tool: &Value, facts: &Value) -> Vec<String> {
    let gone = &facts["asked"][crate::feature::MAP_MODS_GONE];
    let ratings = profile(tool).and_then(|i| tool["profiles"][i]["ratings"].as_object());
    ratings.into_iter().flat_map(|r| r.keys()).filter(|m| each(gone).any(|g| g == m.as_str())).cloned().collect()
}
pub fn map_mods(poe2: bool) -> Page {
    let page = Page::new("woke-map-mods").part("", vec![Row::switch("strip", "Verdict Strip", tool("stripOnPriceCheck"), true).sign('\u{f06e}').words("verdict strip on price check and item info").hint("Shown on the price check and Item Info.")]);
    if poe2 { return page }
    let names: woke_options::Picks = Rc::new(|see: &See| each(&see.tool()["profiles"]).map(|p| (p["id"].clone(), match text(&p["name"]) { "" => "Unnamed".to_string(), n => n.into() }.into())).collect());
    let name = by(Doc::Tool, |v, _| profile(v).map_or(Value::Null, |i| v["profiles"][i]["name"].clone()), |v, n, _| if let Some(i) = profile(v) { v["profiles"][i]["name"] = if n.is_null() { "".into() } else { n } });
    let add = |make: fn(&Value, i64) -> Value| Do::Change(Doc::Tool, Rc::new(move |v: &mut Value, _: &Around| {
        let id = next_id(v["profiles"].as_array().map_or(&[], |l| l));
        let new = make(&profile(v).map_or(Value::Null, |i| v["profiles"][i].clone()), id);
        if !v["profiles"].is_array() { v["profiles"] = json!([]) }
        v["profiles"].as_array_mut().unwrap().push(new);
        v["activeProfile"] = id.into();
    }));
    let gone = Do::Change(Doc::Tool, Rc::new(|v: &mut Value, _: &Around| {
        let Some(i) = profile(v) else { return };
        let l = v["profiles"].as_array_mut().unwrap();
        if l.len() < 2 { return }
        l.remove(i);
        v["activeProfile"] = v["profiles"][0]["id"].clone();
    }));
    // Ratings nothing in the game has any more: they can't match a map.
    let clean = Do::Change(Doc::Tool, Rc::new(|v: &mut Value, a: &Around| {
        let dead = dead_ratings(v, a.facts);
        if let Some(r) = profile(v).and_then(|i| v["profiles"][i]["ratings"].as_object_mut()) { r.retain(|m, _| !dead.contains(m)) }
    }));
    page.ask(crate::feature::MAP_MODS_GONE, Value::Null).part("Profiles", vec![
        Row::pick("profile", "Active Profile", tool("activeProfile"), 1, names).words("profile in use").drop().no_reset(),
        Row::text("name", "Profile Name", name, "Profile name").words("its name"),
        Row::buttons("profiles", "", vec![
            button("New", add(|_, id| json!({ "id": id, "name": format!("Build {id}"), "ratings": {}, "mins": {}, "highlight": "good" }))).sign('\u{f067}'),
            button("Copy", add(|was, id| { let mut p = was.clone(); p["id"] = id.into(); p["name"] = format!("{} copy", text(&was["name"])).into(); for k in ["ratings", "heistRatings", "chartRatings", "tabSearch", "mins"] { if p[k].is_null() { p[k] = json!({}) } } p })).sign('\u{f0c5}'),
            button("Remove", gone).sure("Remove this profile, with its ratings?").when(|see| each(&see.tool()["profiles"]).count() > 1),
        ]),
        Row::buttons("gone", "Removed Mods", vec![button("Remove Them", clean)]).words("ratings of the past").when(|see| !dead_ratings(see.tool(), see.facts()).is_empty()).shown(|see| {
            let dead = dead_ratings(see.tool(), see.facts());
            let one = dead.len() == 1;
            format!("{} rated {} in the game any more, so {} can't match a map:\n{}", dead.len(), if one { "mod isn't" } else { "mods aren't" }, if one { "it" } else { "they" }, dead.join("\n"))
        }),
    ]).sign('\u{f007}').hint("Rate mods and set rewards in the Map Mods window. Maps, heist and charts each keep their own picks.")
    .part("Juice Weights", WEIGHTS.iter().map(|(k, name, first)| Row::slider(format!("weight-{k}"), *name, tool("weights").at(*k), *first, (0., 2., 0.1), "")).collect()).sign('\u{f24e}').hint("0 leaves the stat out of the juice score.")
}

pub fn essence_scan(_: bool) -> Page {
    let d = &Data::of(false).essences;
    let flags = || tool("flagTypes").or(json!(d.meds));
    let set = |all: Vec<String>| Do::Change(Doc::Tool, Rc::new(move |v: &mut Value, _: &Around| v["flagTypes"] = json!(all)));
    Page::new("woke-essence-scan")
        .part("", vec![
            Row::switch("auto", "Auto Start", tool("autoInMaps"), false).words("auto start in maps").sign('\u{f0e7}').hint("Scans by itself in every map, and stops in town and hideout. Uses about 40 MB more memory while in maps."),
            Row::switch("icon", "Icon While Off", tool("iconWhenOff"), true).sign('\u{f06e}').words("in maps, show the dock icon while the scan is off").hint("Click it to start."),
            Row::number("value", "Minimum Value", tool("valueAlertChaos"), 50., ANY, "c").sign('\u{f51e}').words("highlight value also highlight a monolith worth at least").hint("0: never by its value."),
        ]).hint("Prices the essence monolith under your mouse.\n- **Corrupt**: it holds an essence selected below.\n- Number below: the best case after a Vaal Orb.")
        .part("Essences to Corrupt", vec![
            Row::many("types", "", flags(), Rc::new(move |_: &See| d.types.iter().map(|t| (t.as_str().into(), t.as_str().into())).collect())).first(json!(d.meds)),
            Row::buttons("sets", "", vec![button("MEDS Only", set(d.meds.clone())), button("None", set(vec![]))]),
        ]).sign('\u{f0c3}')
}
pub fn runeshape(_: bool) -> Page {
    let mut runes: Vec<_> = Data::of(true).runes.iter().collect();
    // As the scan ranks them.
    runes.sort_by(|a, b| b.weight.total_cmp(&a.weight).then_with(|| a.name.cmp(&b.name)));
    let weights = |id: &str, first: f64| {
        let (read, write) = (tool("weights").at(id), tool("weights").at(id));
        by(Doc::Tool, move |v, x| read.read(v, x), move |v, n, x| write.write(v, if woke_options::same(&n, &num(first)) { Value::Null } else { n }, x))
    };
    let named = |id: &str| Data::of(true).runes.iter().find(|r| r.id == id).map_or(id.to_string(), |r| r.name.clone());
    Page::new("woke-runeshape-scan")
        .part("", vec![
            Row::switch("prices", "Combination Prices", tool("showPrices"), true).sign('\u{f51e}').words("price each combinations reward").hint("From poe.ninja."),
            Row::switch("rumours", "Island Rumours", tool("showRumours"), true).sign('\u{f5a0}').words("rate island rumours").hint("Beside the Uncharted Waters panel."),
            Row::switch("essences", "Essence Prices", tool("showEssences"), true).sign('\u{f0c3}').words("price essences").hint("Read once on a monster's label: what each essence sells for, and whether a Vaal Orb pays on average. The odds are players' counts.\nOn Essence Dowsing and Crystalline Patterns: what each option's essences sell for."),
            Row::switch("bosses", "Boss Drops", tool("showBosses"), true).sign('\u{f6d5}').words("boss island map drops atlas").hint("Beside a boss's map on the Atlas."),
        ]).hint("It only reads the screen. You pick the runes yourself.\n- **Gold glow**: worth carrying.\n- **Green line**: new.\n- **Slash**: you carry it already.\n- **Star**: the best pick, by weight.\n- **Island Rumours**: tier, map and what it holds. A star marks the best.\n\nWeights and tiers are community biased. You can edit the weights below.")
        .part("Rune Weights", runes.into_iter().map(|r| Row::number(format!("rune-{}", r.id), r.name.trim_end_matches(" Rune").to_string(), weights(&r.id, r.weight), r.weight, ANY, "").hint(r.effect.clone())
            .art(r.icon.then(|| format!("/images/runeshape/{}.png", r.id).into()), match &*r.tier { "gold" => Some(gpui::rgb(0xe6c35c)), "purple" => Some(gpui::rgb(0xb07cff)), "blue" => Some(gpui::rgb(0x5aa0ff)), _ => None })).collect()).sign('\u{f24e}').columns(2).hint("Higher is more worth carrying. Above 2 gets the gold glow.")
        .part("Named Glyphs", vec![Row::list("glyphs", "", List::new(tool("glyphs"), move |g| named(text(&g[2])), |_| vec![])).when(|see| each(&see.tool()["glyphs"]).count() > 0)]).sign('\u{f02b}').hint("Taken off the list, a glyph shows ? again.")
}

/// Where Loot filter saves: what the native editor says, else as its profile is called (loot-filter/widget.ts outputName).
fn saves_to(see: &See) -> String {
    let w = see.tool();
    let game = if see.poe2 { "poe2" } else { "poe1" };
    let file = text(&w["native"][game]["file"]);
    if file.is_empty() { "The first save says where".into() } else { file.into() }
}
pub fn loot_filter(_: bool) -> Page {
    let chat = tool("reloadViaChat").or(true);
    Page::new("woke-loot-filter").part("", vec![
        Row::folder("folder", "Filter Folder", by_game("folder").or(""), "Documents\\My Games\\Path of Exile", "The game's own").sign('\u{f07c}'),
        Row::note("saves", "Save Location").sign('\u{f0c7}').words("saves to where saves go").shown(|see| format!("{}. Pick it in game once.", saves_to(see))),
        Row::number("level", "Default Area Level", by_game("fallbackAreaLevel").as_(|v| v, |v| v.as_f64().map_or(Value::Null, |n| num(n.round()))), 83., (1., 86.), "").sign('\u{f279}').words("area level when unknown"),
        Row::switch("chat", "Auto Reload Filter", chat.clone(), true).sign('\u{f2f1}').words("reload the filter in game after saving").hint("Types [[/itemfilter]] and its name in chat."),
        Row::switch("safe", "Reload Only in Town", tool("reloadWhenSafe"), true).sign('\u{f015}').words("quick fixes reload at once only in town or hideout").off(move |see| !see.on(&chat)).hint("Elsewhere they wait for \"Reload now\". Automatic saves always wait: GGG's rules need a key press or click for every command."),
    ]).hint("Your edits stay when our filter updates. One that no longer fits waits under **History**.\nIf updating fails, try to refresh the filter list in the game's Options › Game.")
}
pub fn trades(_: bool) -> Page {
    Page::new("woke-trade")
        .part("Offers", vec![
            Row::pick("bubble", "Offer Duration", tool("bubbleSeconds"), 30, numbers(&[(0, "Until No Offers Are Open"), (5, "5 Seconds"), (30, "30 Seconds"), (60, "1 Minute"), (300, "5 Minutes")])).sign('\u{f2f2}').words("keep the offer bubble").drop().hint("The bubble with the buyer and item, timed from the last whisper or reply. Offers you haven't looked at leave a ! on the icon."),
            Row::switch("ping", "Offer Sound", tool("ping"), true).sign('\u{f0f3}').words("ping on a new offer").hint("A short sound when a buyer whispers you."),
            Row::switch("buying", "Track Sent Whispers", tool("trackBuying"), true).sign('\u{f27a}').words("track whispers i send").hint("Trade whispers you send from the trade site show under your offers, and purchases go into the log."),
        ]).sign('\u{f4ad}')
        // A box left empty turns the button off: that isn't the same as never set.
        .part("Replies", woke_trades::replies::ALL.iter().map(|(k, name, first)| { let mut r = Row::text(format!("reply-{k}"), *name, tool("replies").at(*k), *first); if let woke_options::Control::Text { at, .. } = &mut r.control { *at = at.clone().or(*first) } r.first(*first).wide() }).collect()).sign('\u{f27a}')
        .hint("{who}: the player. {item}: the item. {price}: the price. An empty reply has no button.")
}

/// What a weight is as a share of its group, among the others as they are now.
fn share(f: &Flip, own: &Value, i: usize) -> Option<f64> {
    let me = &f.items[i];
    let of = |x: &crate::data::FlipItem| own[&x.name].as_f64().or(x.weight);
    let all: f64 = f.items.iter().filter(|x| x.group == me.group).filter_map(of).sum();
    of(me).filter(|_| all > 0.).map(|w| w / all * 100.)
}
/// The share typed for one, as a weight: the rest stay as they are.
fn weight_for(f: &Flip, own: &Value, i: usize, percent: f64) -> f64 {
    let others: f64 = f.items.iter().enumerate().filter(|(n, x)| *n != i && x.group == f.items[i].group).filter_map(|(_, x)| own[&x.name].as_f64().or(x.weight)).sum();
    percent * others / (100. - percent)
}
fn weight_row(f: &'static Flip, i: usize) -> Row {
    let item = &f.items[i];
    let at = by(Doc::Tool, move |v, _| share(f, &v["weights"][&f.id], i).map_or(Value::Null, |p| { let k = if p < 1. { 100. } else { 10. }; num((p * k).round() / k) }), move |v, n, x| {
        let n = n.as_f64().map(|p| weight_for(f, &v["weights"][&f.id], i, p.clamp(0., 99.)));
        let of = tool("weights").at(f.id.as_str());
        of.at(item.name.as_str()).write(v, n.map_or(Value::Null, num), x);
        // Nothing of a family's own left: nothing of it stays.
        if of.read(v, x).as_object().is_some_and(|o| o.is_empty()) { of.write(v, Value::Null, x) }
    });
    let own = move |see: &See| !see.tool()["weights"][&f.id][&item.name].is_null();
    Row::number(format!("{}-{}", f.id, item.name), item.short.clone(), at, // More than 99 is 99, as it's written.
        0., (0., 1e6), "").clears("–").back(own)
        .shown(move |see| if own(see) { "Yours".into() } else if item.estimate { "Estimated".into() } else if item.weight.is_some() { f.source.clone() } else { "No weight".into() })
        .tag(move |see| if own(see) { INFO } else if item.estimate { WARN } else { DIM })
}
pub fn flips(_: bool) -> Page {
    let page = Page::new("woke-scarab-flip").part("", vec![
        Row::number("lifeforce", "Lifeforce per Reroll", tool("lifeforcePerItem"), 30., OVER_NONE, "").sign('\u{f06d}').words("lifeforce per item for harvest rerolls").clears("30").hint("Lifeforce one item costs at the Horticrafting bench, in the craft's colour.\n- Blank uses 30, from the wiki.\n- Flips times it by poe.ninja's lifeforce price."),
        Row::pick("discount", "Sell Discount", tool("sellDiscount"), 0, numbers(&[(0, "0%"), (5, "5%"), (10, "10%"), (20, "20%")])).sign('\u{f295}').hint("What you lose selling results below the listed price."),
        Row::switch("reroll", "Reroll Cheap Results", tool("reroll"), false).sign('\u{f074}').hint("Flip results again when that is worth more than selling them."),
        Row::switch("untraded", "Hide Untraded", tool("hideUntraded"), true).sign('\u{f070}').hint("Hide items with under 1c traded a day. Their price means little."),
    ]);
    Data::of(false).flips.iter().fold(page, |p, f| {
        let reset = Do::Change(Doc::Tool, Rc::new(move |v: &mut Value, x: &Around| tool("weights").at(f.id.as_str()).write(v, Value::Null, x)));
        let mut rows: Vec<Row> = (0..f.items.len()).map(|i| weight_row(f, i)).collect();
        rows.push(Row::buttons(format!("{}-reset", f.id), "", vec![button("Reset This Tab", reset).when(move |see| see.tool()["weights"][&f.id].is_object())]));
        p.part(format!("Drop Weights: {}", f.name), rows).tab(f.name.clone(), woke_base::text::capital(&f.noun), move |see| see.tool()["family"] == f.id).hint("Changing one weight changes the share of the rest. Blank: the listed weight. 0: never comes up. Yours stay through updates.")
    })
}
pub fn disenchant(_: bool) -> Page {
    Page::new("woke-disenchant").part("", vec![
        Row::pick("level", "Minimum Item Level", tool("tradeIlvl"), 84, numbers(&[(84, "84+"), (83, "83+"), (82, "82+"), (80, "80+"), (75, "75+")])).sign('\u{f062}').words("trade link item level").hint("Dust in the list is for item level 84. Lower items give less: about 90% at 82 and 65% at 77."),
        Row::number("gold", "10,000 Gold Value", tool("goldChaosPer10k"), 5., ANY, "c").sign('\u{f51e}').words("what 10,000 gold is worth").hint("Used by the With gold ranking, which adds the trade fee to the price."),
    ])
}
pub fn boss_runs(_: bool) -> Page {
    let of = |name| per_game(name, json!({}));
    Page::new("woke-boss-runs").part("", vec![
        Row::number("runs", "Planned Runs", of("plannedRuns"), 0., ANY, "").sign('\u{f162}').hint("Leaves out drops rarer than 1 in this many runs. **0** counts every drop."),
        Row::switch("entry", "Free Entry", of("ownEntry"), false).sign('\u{f3ff}').words("i own the entry items").hint("Count the entry cost as free."),
    ])
}
/// Prices are kept in divines, and typed in the player's own unit. In the facts: `unit`, "c", "ex" or
/// "div", and `perDiv`, how many of it a divine is. Without a rate it's divines.
fn per_div(facts: &Value) -> f64 { facts["perDiv"].as_f64().filter(|n| *n > 0.).unwrap_or(1.) }
pub fn market(_: bool) -> Page {
    let div = per_game("minDiv", json!({ "watchlist": [], "minChaos": 5, "typeFilter": "" })).or(0.03);
    let write = div.clone();
    // No tails: what was typed reads back as typed.
    let short = |n: f64| format!("{n:.5e}").parse().unwrap_or(n);
    let at = by(Doc::Tool, move |v, x| num(short(div.read(v, x).as_f64().unwrap_or(0.03) * per_div(x.facts))), move |v, n, x| write.write(v, n.as_f64().map_or(Value::Null, |n| num(n / per_div(x.facts))), x));
    Page::new("woke-market-tracker").part("", vec![
        Row::number("least", "Minimum Price", at, 0.03, ANY, "").sign('\u{f51e}').words("lowest price in movers").unit(|see| if per_div(see.facts()) == 1. { "div".into() } else { text(&see.facts()["unit"]).into() }).back(|see| !see.tool().pointer(if see.poe2 { "/poe2/minDiv" } else { "/minDiv" }).unwrap_or(&Value::Null).is_null()).hint("Items below this are left out of Movers."),
        Row::switch("thin", "Low Confidence Items", tool("showThin"), false).words("show thin items").sign('\u{f06e}').hint("Include items poe.ninja barely saw trade on. Their prices are easy to fix."),
    ])
}
pub fn net_worth(poe2: bool) -> Page {
    let icon = Row::switch("dock", "Dock Icon", tool("dockIcon"), true).sign('\u{f2d0}').words("show an icon in the dock");
    // PoE 2's window is your sales only: the stash's settings stay PoE 1's.
    if poe2 { return Page::new("woke-net-worth").part("", vec![icon]) }
    const PARTS: [(&str, &str); 8] = [("chart", "Chart"), ("perHour", "Per Hour"), ("numbers", "Numbers"), ("moves", "Price Moves"), ("changes", "Since Last Refresh"), ("sold", "Sold"), ("where", "Where It Is"), ("tabs", "Tab Labels")];
    // Its two parts go together, as the window reads them.
    let goal = |k: &'static str| by(Doc::Tool, move |v, _| v["goal"][k].clone(), move |v, n, _| {
        let mut g = json!({ "name": text(&v["goal"]["name"]), "div": if v["goal"]["div"].is_null() { json!(0) } else { v["goal"]["div"].clone() } });
        g[k] = if n.is_null() { if k == "name" { "".into() } else { 0.into() } } else { n };
        v["goal"] = g;
    });
    Page::new("woke-net-worth")
        .part("", vec![
            icon,
            Row::switch("listed", "Include Faustus Listings", tool("countListed"), true).sign('\u{f54e}').words("count your unsold faustus listings").hint("In your net worth, at poe.ninja's price where known."),
            Row::switch("auto", "Auto Refresh Faustus", tool("listedAuto"), true).sign('\u{f2f1}').words("refresh your faustus listings by itself").hint("In hideout, at most every 30 minutes, with one trade search. Starts after a Refresh on the Listed tab or a run's Start."),
            Row::number("hide-div", "Hide Below (Divine)", tool("hideBelowDiv"), 1., ANY, "div").sign('\u{f070}').words("hide below, divine prices hide items under").hint("What the list's \"Hide <\" switch leaves out while prices read in divines."),
            Row::number("hide-chaos", "Hide Below (Chaos)", tool("hideBelowChaos"), 10., ANY, "c").sign('\u{f070}').words("hide below, chaos prices hide items under").hint("The same while prices read in chaos."),
        ])
        .part("Goal", vec![Row::text("goal", "Name", goal("name"), "Mirror"), Row::number("goal-div", "Worth", goal("div"), 0., ANY, "div").hint("0: no goal.")]).sign('\u{f091}')
        .part("Window Sections", vec![Row::many("parts", "", left_out(tool("hiddenSections"), PARTS.iter().map(|p| p.0.into()).collect()), picks(&PARTS)).first(json!(PARTS.map(|p| p.0)))]).sign('\u{f0ae}')
}

pub fn mechanics(poe2: bool) -> Page {
    let d = woke_mechanics::table::table(poe2);
    let name = if poe2 { "poe2Hidden" } else { "hidden" };
    let mut page = Page::new("woke-mechanics").part("", vec![Row::switch("follow", "Follow Zone", tool("autoSwitch"), true).sign('\u{f3c5}').words("follow my zone panel follows my zone").hint("With the panel open, entering a mechanic's zone switches it to that mechanic.")])
        .hint("An icon shows in the dock in a zone with a mechanic.\nHover it for top prices, click it with the overlay open for the full panel. All tools opens it any time.");
    for g in &d.page.groups {
        let rows = d.mechanics.iter().filter(|m| g.kinds.contains(&m.guide.kind)).map(|m| {
            let at = by(Doc::Tool, move |v, _| (!each(&v[name]).any(|h| h == m.id.as_str())).into(), move |v, on, _| {
                let mut gone: Vec<Value> = each(&v[name]).filter(|h| *h != m.id.as_str()).cloned().collect();
                if on == false { gone.push(m.id.as_str().into()) }
                v[name] = gone.into();
            });
            let mut hint = format!("{}\n\nWhen it comes up:", m.guide.gets);
            for w in &m.guide.when { hint += &format!("\n- {w}") }
            if d.speakers.values().any(|s| *s == m.id) { hint += "\nIf two NPCs speak in one map, the last one decides the card." }
            if let Some(gap) = &m.guide.gap { hint += &format!("\n{gap}") }
            let row = Row::switch(format!("on-{}", m.id), &*m.label, at, true).hint(hint);
            match &m.guide.tool { Some(t) => row.beside(button(&*t.go, Do::Page(&t.page))), None => row }
        });
        page = page.part(&*g.label, rows.collect());
    }
    if poe2 { return page }
    let rows = d.members.iter().flat_map(|(member, rewards)| rewards.iter().zip(&d.divisions).enumerate().map(move |(i, (first, (div, _)))| {
        let key = woke_mechanics::betrayal::slot_key(member, i);
        let id = format!("reward-{key}");
        let read = key.clone();
        // Kept as typed; one of only spaces is none.
        let at = by(Doc::Tool, move |v, _| v["betrayalOverrides"][&read].clone(), move |v, n, _| {
            if !v["betrayalOverrides"].is_object() { v["betrayalOverrides"] = json!({}) }
            let own = v["betrayalOverrides"].as_object_mut().unwrap();
            if text(&n).trim().is_empty() { own.remove(&key); } else { own.insert(key.clone(), n); }
        });
        Row::text(id, format!("{member}: {div}"), at, first.clone())
    }));
    page.part("Betrayal Rewards", rows.collect()).sign('\u{f0e3}').columns(2).folded().hint("Only if a patch changes one. Empty keeps the listed one.")
}
pub fn search(poe2: bool) -> Page {
    let rows = Data::of(poe2).search_groups.iter().map(|g| {
        let own = tool("groups").at(g.name.as_str()).or("folded");
        let write = own.clone();
        let at = by(Doc::Tool, move |v, x| own.read(v, x), move |v, n, x| {
            write.write(v, if n == "folded" { Value::Null } else { n }, x);
            if v["groups"].as_object().is_some_and(|o| o.is_empty()) { tool("groups").write(v, Value::Null, x) }
        });
        Row::pick(format!("group-{}", g.name), g.name.clone(), at, "folded", picks(&[("open", "Open"), ("folded", "Folded"), ("off", "Off")])).shown(|_| g.note.clone()).signs(&['\u{f03a}', '\u{f422}', '\u{f070}'])
    });
    Page::new("woke-search").part("Search Results", rows.collect()).hint("Open shows every result. Folded shows the top 3, then \"+N more\". Off leaves the group out, and the list end says so. Prices and answers always show in full, and a chip above the results shows its groups in full.").dress(Dress::Close)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn each_game_has_its_own_folder() {
        let facts = json!({});
        let (one, two) = (Around { poe2: false, facts: &facts }, Around { poe2: true, facts: &facts });
        let at = by_game("folder");
        let mut w = json!({ "wmType": "woke-loot-filter", "folder": "C:\\One", "native": {} });
        at.write(&mut w, Value::Null, &two);
        assert_eq!((w.get("byGame"), at.read(&w, &two)), (None, Value::Null));
        at.write(&mut w, "C:\\Two".into(), &two);
        assert_eq!((at.read(&w, &one), at.read(&w, &two)), (json!("C:\\One"), json!("C:\\Two")));
        assert_eq!(w["byGame"]["poe2"], json!({ "ownBase": true, "lootFresh": true, "folder": "C:\\Two" }));
        // As today's page leaves it once PoE 2 was played: its own fields at the top.
        let mut w = woke_settings::game_fields::with_on_top(&w, "poe2").into_owned();
        at.write(&mut w, "C:\\Three".into(), &two);
        assert_eq!((&w["folder"], at.read(&w, &one)), (&json!("C:\\Three"), json!("C:\\One")));
        // From Game & league and first setup, which go by the first entry of its kind.
        let mut all = json!({ "widgets": [{ "wmType": "woke-loot-filter", "folder": "C:\\One" }] });
        of_first("woke-loot-filter", "folder").write(&mut all, "C:\\Two".into(), &two);
        assert_eq!((&all["widgets"][0]["folder"], &all["widgets"][0]["byGame"]["poe2"]["folder"]), (&json!("C:\\One"), &json!("C:\\Two")));
    }
}
