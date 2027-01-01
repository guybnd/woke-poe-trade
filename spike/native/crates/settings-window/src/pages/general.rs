//! Settings of no tool: the game, how the app looks, the price check's own, updates.
use super::tools::of_first;
use crate::data::Data;
use crate::{icons, modules, says};
use gpui::{AnyElement, IntoElement, div, prelude::*, px, relative};
use serde_json::{Value, json};
use std::rc::Rc;
use woke_ui::parts::ink;
use woke_ui::parts::look::*;
use woke_ui::parts::reach::ByKey;
use woke_ui::places::{Placed as _, word};
use woke_ui::widgets::{bevel, picture};
use woke_options::{Button, Do, Doc, Dress, Hands, List, Page, Part, Picks, Place, Row, See, When, all, app, button, by, fact, look, num, picks, show_id};

fn text(v: &Value) -> &str { v.as_str().unwrap_or("") }
fn each(v: &Value) -> impl Iterator<Item = &Value> { v.as_array().into_iter().flatten() }
/// What was asked of the app answered.
fn asked(name: &'static str) -> Place { fact("asked").at(name) }
fn ask(words: &'static str, op: &'static str) -> Button { button(words, Do::Ask(op, Value::Null)) }
fn when(f: impl Fn(&See) -> bool + 'static) -> Option<When> { Some(Rc::new(f)) }
fn link(words: &'static str, to: &'static str) -> Button { button(words, Do::Link(to.into())) }
/// PoE 1's stands where it always did, PoE 2's under `woke.poe2`.
fn of_game(one: &'static str, two: &'static str) -> Place {
    let pick = move |p2: bool| all(if p2 { two } else { one });
    by(Doc::All, move |v, x| pick(x.poe2).read(v, x), move |v, n, x| pick(x.poe2).write_as_is(v, n, x))
}
const DISCORD: &str = "https://discord.gg/XrUcvXrt4e";
const KOFI: &str = "https://ko-fi.com/wheks";

pub fn game_log() -> Place { of_game("clientLog", "woke.poe2.clientLog") }

// ---- setup ----

/// The league of the game setup is for: nothing there to ask again, its step says when the list failed.
pub fn setup_league(poe2: bool) -> Page {
    let mut row = game(poe2).parts.remove(0).rows.remove(0);
    (row.status, row.hint, row.label) = (None, "".into(), "".into());
    row.beside.clear();
    row.wide = true;
    Page::new("").part("", vec![row.no_reset()])
}
/// The tools' switches, each with what it costs to run.
pub fn setup_tools(poe2: bool) -> Page {
    let d = Data::of(poe2);
    let mut p = Page::new("").part("Start from", vec![start(poe2)]).dress(Dress::Tools);
    for g in d.module_groups.iter().filter(|g| g.id != "apt") {
        let rows = d.modules.iter().filter(|m| m.group == g.id && !m.opt).map(|m| {
            let costs: Vec<&str> = m.needs.iter().filter_map(|n| Some(match n.as_str() { "poll" => "poe.ninja", "prices" => "prices", "log" => "Client.txt", "ocr" => "OCR", "hotkeys" => "hotkeys", "account" => "account name", _ => return None })).collect();
            let costs = costs.join(" · ");
            module(m, poe2).shown(move |_| m.about.clone()).no_reset().status(move |_| costs.clone())
        }).collect();
        p = p.part(g.label.clone(), rows).dress(Dress::Tools);
    }
    p
}
pub fn setup_updates() -> Page {
    let can = |name: &'static str| move |see: &See| see.docs.app[name] == true;
    let cannot = |see: &See| see.docs.app["canAutoUpdate"] == false;
    Page::new("").part("", vec![
        Row::switch("updates", "Install updates automatically", app("autoUpdate"), true).no_reset().when(can("canAutoUpdate")).hint("Downloads in the background and installs when Path of Exile is closed, or when you quit. Never in the middle of a map."),
        Row::note("by-hand", "Updates").when(cannot).hint("This copy can't update itself (portable or development build). Get new versions from the releases page."),
        Row::switch("crashes", "Offer to report crashes", app("crashPrompt"), true).no_reset().hint("If the app crashes, it asks next time whether to report it. Nothing is sent unless you press Report, and you see the report first."),
        Row::switch("login", "Start with Windows", app("openAtLogin"), false).no_reset().when(can("canOpenAtLogin")).hint("Waits in the tray, ready when the game is."),
    ])
}

pub fn game(poe2: bool) -> Page {
    let name = if poe2 { "Path of Exile 2" } else { "Path of Exile" };
    let config = if poe2 { "poe2_production_Config.ini" } else { "production_Config.ini" };
    let leagues: Picks = Rc::new(|see| each(&see.facts()["leagues"]).map(|l| (l.clone(), text(l).to_string().into())).collect());
    let units: &[(&str, &str)] = if poe2 { &[("ex", "Exalted"), ("chaos", "Chaos"), ("div", "Divines")] } else { &[("chaos", "Chaos"), ("div", "Divines")] };
    // As every price reads it, an older pick too.
    let unit = by(Doc::All, move |v, _| json!(woke_choices::unit(v, poe2)), move |v, n, x| all("woke.priceUnit").at(if poe2 { "poe2" } else { "poe1" }).write(v, if n.is_null() && poe2 { "ex".into() } else { n }, x));
    let log = game_log();
    let found: Picks = Rc::new(|see| each(&see.get(&asked("setup-game-logs"))).take(4).map(|f| (f["path"].clone(), format!("{} · {}", text(&f["path"]), if f["source"] == "running" { "running game".into() } else { format!("written {}", says::ago(&f["modified"], see.facts())) }).into())).collect());
    let filter = by(Doc::All, |v, x| of_first("woke-loot-filter", "folder").read(v, x), |v, n, x| of_first("woke-loot-filter", "folder").write(v, if n.is_null() { "".into() } else { n }, x));
    let has_filter = |see: &See| !see.other("woke-loot-filter").is_null();
    // One character for the campaign and the run timer.
    let char = if poe2 { "charNamePoe2" } else { "charName" };
    let follow = by(Doc::All, move |v, x| ["woke-campaign", "woke-run-timer"].iter().map(|k| of_first(k, char).read(v, x)).find(|n| !text(n).trim().is_empty()).unwrap_or("".into()), move |v, n, x| {
        for k in ["woke-campaign", "woke-run-timer"] { of_first(k, char).write(v, text(&n).trim().into(), x) }
    });
    let time = by(Doc::All, |v, _| match text(&v["woke"]["rateTime"]) {
        t @ ("play" | "hub" | "all") => t.into(),
        _ => if each(&v["widgets"]).find(|w| w["wmType"] == "woke-net-worth").is_some_and(|w| w["rateWithHub"] == true) { "hub" } else { "play" }.into(),
    }, |v, n, x| all("woke.rateTime").write(v, n, x));
    Page::new("").ask("leagues", Value::Null)
        .part("League", vec![Row::chips("league", "League", of_game("leagueId", "woke.poe2.leagueId"), leagues).typed("Private", "My League (PL12345)", "A private league: type its full name, like My League (PL12345)")
            .hint(if poe2 { "Price check, market, trade searches and your sales all use this one." } else { "Price check, market, lab gems, trade searches and sessions all use this one." }).words("private league")
            .status(|see| if see.facts()["leaguesLoading"] == true { "Loading leagues…" } else if each(&see.facts()["leagues"]).next().is_none() { "Couldn't load the league list" } else { "" }.into())
            .beside(button("", Do::Ask("leagues", json!({ "again": true }))).sign('\u{f2f1}').says("Load the league list again").off(|see| see.facts()["leaguesLoading"] == true)).beside_words(),
            Row::note("english", "").shown(move |_| format!("Set {name} to English: price checks and the tools that read its log need it."))])
        .part("Prices", vec![Row::pick("unit", "Prices in", unit, units[0].0, picks(if poe2 { &[("ex", "Exalted"), ("chaos", "Chaos"), ("div", "Divines")] } else { &[("chaos", "Chaos"), ("div", "Divines")] }))
            .hint(if poe2 { "Prices under a divine show in exalts or chaos, or pick Divines for every price. Right-click any price to change it too." } else { "Prices under a divine show in chaos, or pick Divines for every price. Right-click any price to change it too." })])
        .part("Game folders", vec![
            Row::file("log", "Game log (Client.txt)", log.clone(), &["txt"], format!("…\\{name}\\logs\\Client.txt"), "Found automatically").hint("Zones, level-ups and chat come from here. Leave empty to follow the running game automatically.").beside(ask("Find", "setup-game-logs")),
            Row::chips("log-found", "Found", log, found).when(|see| each(&see.get(&asked("setup-game-logs"))).next().is_some()),
            Row::note("log-none", "No Client.txt found. Start the game once, or use Browse.").when(|see| see.get(&asked("setup-game-logs")).as_array().is_some_and(|l| l.is_empty())),
            Row::file("config", format!("Game settings ({config})"), of_game("gameConfig", "woke.poe2.gameConfig"), &["ini"], format!("…\\Documents\\My Games\\{name}\\{config}"), "Not set").hint("Used to read your in-game keys, like the one that opens chat."),
            Row::folder("filters", "Loot filter folder", filter, format!("Documents\\My Games\\{name}"), "Default folder").hint("Where the loot filter editor finds your filters.").when(has_filter),
        ])
        .part("Character", vec![
            Row::text("follow", "Follow character", follow, "Latest from Client.txt").whole().hint(format!("The campaign guide and run timer follow this {}character's level-ups. Empty: whoever you played last.", if poe2 { "Path of Exile 2 " } else { "" })),
            account_name("Account name").hint(if poe2 { "Highlights your own listings in price check. Empty: the account you're signed in with." } else { "Highlights your own listings in price check, and syncs the challenge guide from your public profile. Empty: the account you're signed in with." }),
        ])
        .part("Per hour", vec![Row::pick("time", "Time counted", time, "play", picks(&[("play", "Play"), ("hub", "+ Hideout"), ("all", "All")]))
            .hint(format!("Used by {}Sessions and [[Ctrl + Space]].\n- **Play**: maps and other areas.\n- **+ Hideout**: hideout and town too.\n- **All**: AFK and the game closed too.", if poe2 { "" } else { "Net worth, strategy runs, " }))])
        .part("Stash reader", vec![sign_in()]).when(|see| see.on(&app("stashReader"))).ask("stash-auth-status", json!({ "verify": true }))
}
/// Who is signed in to pathofexile.com, as the page asked; empty when nobody is.
pub(crate) fn signed_name(facts: &Value) -> &str { let who = &facts["asked"]["stash-auth-status"]; if who["signedIn"] == true { text(&who["account"]) } else { "" } }
/// Left empty, the account you're signed in with counts, and stands there.
pub(super) fn account_name(like: &'static str) -> Row { Row::text("account", "Account name", all("accountName"), like).whole().stands(|see| signed_name(see.facts()).into()) }
const TERMS: &str = "It uses a pathofexile.com page GGG doesn't support for tools. Their terms don't allow it. No bans are known, but it can stop working any time. Your login stays in the app and is never shared.";
const SIGNED: &str = "Signs in inside the app. The login stays in the app's own store and is never shown or copied.";
pub(super) fn sign_in() -> Row {
    let who = |see: &See| see.get(&asked("stash-auth-status"));
    Row::note("sign-in", "pathofexile.com").hint(SIGNED)
        // On the screen until you are signed in, not behind the coin.
        .shown(move |see| if who(see)["signedIn"] == true { String::new() } else { TERMS.into() })
        .tells(move |see| if who(see)["signedIn"] == true { SIGNED.into() } else { String::new() })
        .status(move |see| match who(see) { v if v.is_null() => "Checking…".into(), v if v["signedIn"] == true => format!("● Signed in as {}", text(&v["account"])), _ => "Not signed in".into() })
        .beside(ask("Sign out", "stash-sign-out").when(move |see| who(see)["signedIn"] == true))
        .beside(ask("Sign in", "stash-sign-in").main().when(move |see| who(see)["signedIn"] == false).off(|see| see.facts()["asking"]["stash-sign-in"] == true))
}

/// Texts there, numbers here. `first`: what it is while it's not one.
fn look_number(name: &'static str, first: f64) -> Place { look(name).as_(move |v| num(text(&v).parse::<f64>().ok().filter(|n| n.is_finite()).unwrap_or(first)), as_text) }
fn as_text(v: Value) -> Value { if v.is_null() { v } else { show_id(&v).into() } }
/// "1" and "0" there. `first` stands for anything else.
fn look_switch(name: &'static str, first: bool) -> Place { look(name).as_(move |v| match text(&v) { "1" => true, "0" => false, _ => first }.into(), |v| if v.is_null() { v } else if v == true { "1".into() } else { "0".into() }) }
const NO_BACKDROP: &str = "rgba(255, 255, 255, 0)";
/// How strong a colour over the game is, in percent. What isn't one covers all.
fn strength(colour: &str) -> f64 {
    let s = colour.trim().to_lowercase();
    if s.is_empty() || s == "transparent" { return 0. }
    let Some(inner) = s.strip_prefix("rgba(").or(s.strip_prefix("rgb(")).and_then(|r| r.strip_suffix(')')) else { return 100. };
    let Some(a) = inner.split(|c: char| c.is_whitespace() || c == ',' || c == '/').filter(|p| !p.is_empty()).nth(3) else { return 100. };
    let a = match a.strip_suffix('%') { Some(p) => p.parse::<f64>().map(|p| p / 100.), None => a.parse() };
    (a.unwrap_or(1.).clamp(0., 1.) * 100. + 0.5).floor()
}
fn shade(pct: f64) -> String { let p = (pct + 0.5).floor().clamp(0., 60.); if p == 0. { NO_BACKDROP.into() } else { format!("rgba(0, 0, 0, {})", p / 100.) } }
/// Those listed at `at`, the other way round: on is not in it.
fn unlisted(at: Place, id: String) -> Place {
    let (a, b, i) = (at.clone(), at, id.clone());
    by(Doc::All, move |v, x| (!each(&a.read(v, x)).any(|o| *o == *i)).into(), move |v, on, x| {
        let mut now: Vec<Value> = each(&b.read(v, x)).filter(|o| **o != *id).cloned().collect();
        if on != true { now.push(id.clone().into()) }
        b.write(v, now.into(), x);
    })
}
/// The icon row as a new player has it (today's dock.ts DEFAULT_DOCK).
fn first_dock() -> Value { json!({ "x": 50, "y": 92, "centred": true, "vertical": false, "peeks": true, "noPeek": [], "hidden": [], "dismissed": {} }) }
/// One of its settings. The first one changed brings the rest: half of them says nothing of where it stands.
fn dock(field: &'static str) -> Place {
    by(Doc::All, move |v, _| match &v["woke"]["dock"][field] { Value::Null => first_dock()[field].clone(), f => f.clone() }, move |v, n, _| {
        if !v["woke"]["dock"].is_object() { v["woke"]["dock"] = first_dock() }
        v["woke"]["dock"][field] = n;
    })
}
fn news_off(v: &Value) -> bool { v["woke"]["newsOff"] == true || each(&v["woke"]["dock"]["hidden"]).any(|h| h == "whats-new") }

/// `poe2`: the game's own art under a name of its own.
pub fn look_page(poe2: bool) -> Page {
    let d = Data::of(poe2);
    let window = all("fontSize").or(16).as_(|v| num(v.as_f64().unwrap_or(16.) / 16. * 100.), |v| v.as_f64().map_or(Value::Null, |p| num(p * 16. / 100.)));
    let auto = |see: &See| matches!(text(&see.get(&look("woke.uiScale"))), "" | "auto");
    let match_window = look("woke.uiScale").as_(|v| matches!(text(&v), "" | "auto").into(), |on| if on == true { "auto" } else { "100" }.into());
    let art = if poe2 { "woke.uiArt.poe2" } else { "woke.uiArt" };
    let looks: Picks = Rc::new(move |_| d.looks.iter().map(|l| (l.id.as_str().into(), l.label.clone().into())).collect());
    let colours = look("woke.appColors").as_(|v| serde_json::from_str::<Value>(text(&v)).ok().filter(Value::is_object).unwrap_or(Value::Null), |v| if v.is_null() { v } else { v.to_string().into() });
    let set = |c: &crate::data::Colours| json!({ "accent": c.accent, "panel": c.panel, "fg": c.fg });
    let presets: Picks = Rc::new(move |_| d.colours.iter().map(|c| (set(c), c.name.clone().into())).collect());
    let first = set(&d.colours[0]);
    let own = colours.as_(|v| v.is_object().into(), move |on| if on == true { first.clone() } else { Value::Null });
    let c = colours.clone();
    let coloured = move |see: &See| see.get(&c).is_object();
    let backdrop = all("overlayBackground").as_(|v| num(strength(text(&v))), |v| v.as_f64().map_or(Value::Null, |p| shade(p).into()));
    let dark = |see: &See| strength(text(&see.all()["overlayBackground"])) > 0.;
    let see_through = |see: &See| look_number("woke.panelOpacity", 100.).read(&see.docs.looks, &see.around()).as_f64() < Some(100.);
    let app_icons: Picks = Rc::new(move |_| d.icons.iter().map(|i| (i.id.as_str().into(), i.name.clone().into())).collect());
    let mut colour_rows = vec![
        Row::switch("own-colours", "Custom Colours", own, false).words("own colours for the app colors").hint("Settings, the tab bar and the dock in colours you pick. Tool panels keep the theme."),
        Row::cards("colours", "Presets", colours.clone(), presets, |v, _, _| div().size(px(16.)).child(ink::swatch(says::hex(&v["panel"]), Some(says::hex(&v["accent"])))).into_any_element()).when(coloured.clone()),
    ];
    for (key, label) in [("accent", "Accent"), ("panel", "Background"), ("fg", "Text")] { colour_rows.push(Row::colour(key, label, colours.at(key)).when(coloured.clone())) }
    let hidden = dock("hidden").or(json!([]));
    let mut p = Page::new("")
        .part("Size", vec![Row::slider("size", "UI size", look_number("woke.uiSize", 100.), 100., (70., 160., 5.), "%").late().hint("Makes everything bigger or smaller together: panels, the price check, pinned things, menus and tooltips. Fine-tune each part below.").words("scale zoom bigger")])
        .part("Fine-tune each part", vec![
            Row::slider("text", "Text size", look_number("woke.textScale", 100.), 100., (70., 150., 5.), "%").late().hint("Makes text bigger or smaller everywhere. Windows keep their width."),
            Row::slider("panels", "Panel size", look_number("woke.uiScale", 100.), 100., (70., 160., 5.), "%").late().hint("Sizes the toolkit's panels, text included.").off(auto).no_reset(),
            Row::switch("auto", "Match the game window", match_window, true).hint("Panel size 100% at 1080p, about 135% at 1440p."),
            Row::slider("window", "Price check window size", window, 100., (62.5, 200., 6.25), "%").late().hint("Mainly sizes price check, map check and this settings window, text included."),
            Row::slider("pinned", "Pinned size", look_number("woke.pinScale", 100.), 100., (50., 100., 5.), "%").hint("Sizes the cards you pinned to stay on screen while you play, apart from the rest."),
        ]).folded_at(look_switch("woke.sizeFineTune", false))
        .part("Theme", vec![
            Row::cards("theme", "", look(art).or(if poe2 { "poe2" } else { "poe1" }), looks, |v, _, _| icons::theme(*v == "poe2")).grid(2).each(move |v| d.looks.iter().find(|l| *v == *l.id).map_or("".into(), |l| l.hint.clone().into())),
            Row::pick("density", "Row density", look("woke.density"), "comfortable", picks(&[("comfortable", "Comfortable"), ("compact", "Compact")])).tells(|see| if see.get(&look("woke.density")) == "compact" { "24 px rows, more on screen at 1440p and up." } else { "28 px rows, easiest to hit mid-map." }.into()),
        ])
        .part("App colours", colour_rows)
        .part("App icon", vec![Row::cards("icon", "", all("appIcon").or("eternal-orb"), app_icons, |v, _, _| icons::app(text(v))).grid(3)])
        .part("Overlay", vec![
            Row::slider("opacity", "Panel opacity", look_number("woke.panelOpacity", 100.), 100., (30., 100., 5.), "%").hint("How much of the game shows through panels. Text stays solid."),
            Row::switch("solid", "Solid when the mouse is over a panel", look_switch("woke.panelSolidOnHover", true), true).hint("Works while the overlay is open or the mouse is on a dock icon.").when(see_through),
            Row::slider("backdrop", "Darken the game while the overlay is open", backdrop, 15., (0., 60., 5.), "%"),
            Row::switch("backdrop-close", "Click the dark area to go back to the game", all("overlayBackgroundClose"), true).when(dark),
            Row::switch("animations", "Animations", all("animations"), true),
            Row::switch("ready", "Say when the overlay is ready", all("showAttachNotification"), true),
            Row::switch("clipboard", "Put back what was on the clipboard", all("restoreClipboard"), false),
            Row::text("title", "Game window title", all("windowTitle"), "Path of Exile").whole().hint("Only change this for a renamed game window.").restart(),
        ])
        .part("Icon row", icon_row());
    let rows = d.dock.iter().map(|i| {
        let shown = if i.id == "whats-new" {
            let at = unlisted(hidden.clone(), i.id.clone());
            let b = at.clone();
            // To hide it is to switch it off: back again, it shows only what came after.
            by(Doc::All, move |v, x| at.read(v, x), move |v, on, x| { b.write(v, on.clone(), x); if on != true { seen(v, x.facts) } })
        } else { unlisted(hidden.clone(), i.id.clone()) };
        let (h, id) = (hidden.clone(), i.id.clone());
        let quiet = when(move |see: &See| see.get(&dock("peeks")) == false || each(&see.get(&h)).any(|o| *o == *id));
        let (h, id) = (hidden.clone(), i.id.clone());
        let away = when(move |see: &See| each(&see.get(&h)).any(|o| *o == *id));
        let row = Row::switches(format!("dock-{}", i.id), i.name.clone(), vec![(shown, None), (unlisted(dock("noTown").or(json!([])), i.id.clone()), away.clone()), (unlisted(dock("noMaps").or(json!([])), i.id.clone()), away), (unlisted(dock("noPeek").or(json!([])), i.id.clone()), quiet)]);
        if i.id == "net-worth" { row.when(|see| see.on(&app("stashReader"))) } else { row }
    }).collect();
    p.parts.push(Part { title: "Icon".into(), rows, hint: "**Town** is your hideout too. **Maps** is everywhere else, the campaign as well.".into(), heads: &["Show", "Town", "Maps", "Messages"], dress: Dress::Close, when: Some(Rc::new(|see: &See| see.get(&dock("shown")) != false)), ..Part::default() });
    p
}
/// All that is new counts as seen.
fn seen(v: &mut Value, facts: &Value) {
    let mut now: Vec<Value> = each(&v["woke"]["seenNews"]).cloned().collect();
    for n in each(&facts["news"]) { if !now.contains(n) { now.push(n.clone()) } }
    v["woke"]["seenNews"] = now.into();
}
fn icon_row() -> Vec<Row> {
    let on = |see: &See| see.get(&dock("shown")) != false;
    let peeks = dock("peeks").or(true);
    let news = by(Doc::All, |v, _| (!news_off(v)).into(), |v, on, x| {
        if on != true { seen(v, x.facts) }
        all("woke.newsOff").write(v, if on == true { Value::Null } else { true.into() }, x);
        if on == true && news_off(v) { let at = dock("hidden"); unlisted(at, "whats-new".into()).write(v, on, x) }
    });
    let tips = by(Doc::All, |v, _| (v["woke"]["hints"]["off"] != true).into(), |v, on, x| {
        if on == true && !v["woke"]["hints"].is_object() { return }
        all("woke.hints.off").write(v, if on == true { Value::Null } else { true.into() }, x)
    });
    let again = Do::Change(Doc::All, Rc::new(|v, _| { let h = &mut v["woke"]["hints"]; *h = if h["off"] == true { json!({ "off": true }) } else { json!({}) } }));
    let back = Do::Change(Doc::All, Rc::new(|v, x| {
        for k in ["x", "y", "centred", "vertical", "order"] { dock(k).write(v, first_dock()[k].clone(), x) }
    }));
    vec![
        Row::switch("shown", "Show the icon row", dock("shown"), true).words("dock hide turn off disable").hint("Off: no icons and no messages over the game. Pinned cards stay, and every tool still opens with its key or from the toolbar."),
        Row::note("how", "How the icons work").hint("Small icons show while you play.\n- Hover one for its card.\n- [[Right-click]] for its menu.\n- [[Click]] for its full window.\n- With the overlay open, drag the row by its grip.\n- Drag an icon to its own place.\n- Beside the icons: the plus adds and removes icons, the bell silences messages for 30 minutes, the gear has the usual switches.").when(on),
        Row::switch("hover", "Open cards on hover", dock("hoverOpens"), true).hint("Off: clicking an icon opens its card, and the card's Open row opens the full window.").when(on),
        Row::switch("messages", "Messages", peeks.clone(), true).hint("A trade offer, new zone or live search hit shows a line in one strip by the icon row. The icons never move.\n- The strip sits above the row when the row is low on the screen.\n- Click a line's icon for its card, or its x to close it.").when(on),
        Row::pick("stay", "Messages stay", dock("messageSeconds"), 30, woke_options::numbers(&[(10, "10 seconds"), (30, "30 seconds"), (60, "1 minute"), (300, "5 minutes")])).drop().off(move |see| see.get(&peeks) == false).hint("Each line counts down, then goes. Trade offers follow Trades' own setting.").when(on),
        Row::switch("news", "What's new after updates", news, true).hint("Off: no What's new icon, no New seals in All tools, no count on the toolbar."),
        Row::switch("tips", "Tips", tips, true).hint("A short line for a key or click you might not know.\n- Shows at the foot of a window or a tooltip.\n- Each one goes once you've used it.\n- Never in a map.")
            .beside(button("Show tips again", again).when(|see| { let h = &see.all()["woke"]["hints"]; each(&h["done"]).next().is_some() || h["shows"].as_object().is_some_and(|s| !s.is_empty()) })),
        Row::switch("side", "Stand the row on its side", dock("vertical"), false).when(on),
        Row::buttons("place", "Position", vec![button("Move back", back)]).hint("Back to the bottom middle of the screen, with the icons in our order.").when(on),
        Row::pick("icon-size", "Icon size", dock("size"), "m", picks(&[("s", "S"), ("m", "M"), ("l", "L"), ("xl", "XL"), ("xxl", "XXL")])).hint("For the icon row and its messages only. [[Ctrl + Wheel]] over the row does it too, with the overlay open.").when(on),
        Row::switch("fade", "Fade while you play", dock("fade"), true).hint("The icons are pale until the mouse is near. One with something new stays bright.").when(on),
    ]
}

pub fn screen(poe2: bool) -> Page {
    let ocr = || asked("ocr-check");
    let scans = Data::of(poe2).modules.iter().filter(|m| m.needs.iter().any(|n| n == "ocr"));
    Page::new("").ask("ocr-check", Value::Null)
        .part("Text recognition", vec![Row::note("ocr", "OCR engine")
            .shown(move |see| { let o = see.get(&ocr()); if o.is_null() { "Checking…".into() } else if o["ok"] == true { String::new() } else { o["message"].as_str().unwrap_or("Not available").into() } })
            .status(move |see| match &see.get(&ocr())["ok"] { Value::Bool(true) => "Ready", Value::Bool(false) => "Problem", _ => "" }.into()).tag(move |see| if see.get(&ocr())["ok"] == true { UP } else { DOWN })])
        .part("What reads the screen", scans.map(|m| module(m, poe2)).collect())
}
/// A tool's switch.
pub fn module(m: &'static crate::data::Module, poe2: bool) -> Row {
    let id = m.id.as_str();
    Row::switch(format!("on-{id}"), m.name.clone(), by(Doc::All, move |v, _| modules::on(v, poe2, id).into(), move |v, on, _| modules::set(v, id, on == true)), true).tells(move |_| m.about.clone())
}

/// The ready-made sets of them.
fn start(poe2: bool) -> Row {
    let d = Data::of(poe2);
    let sets: Picks = Rc::new(move |_| d.presets.iter().map(|p| (p.id.as_str().into(), p.name.clone().into())).collect());
    let start = by(Doc::All, move |v, _| json!(modules::active(v, poe2).map(|p| &p.id)), move |v, n, _| if let Some(p) = d.presets.iter().find(|p| n == *p.id) { modules::apply(v, poe2, p) });
    Row::chips("start", "Start from", start, sets)
}
pub fn modules_page(poe2: bool) -> Page {
    let d = Data::of(poe2);
    let mut p = Page::new("")
        .part("", vec![Row::note("setup", "Modules").words("setup").beside(ask("Run setup again", "setup-open")).hint("Off: it doesn't run or take hotkeys. Its settings are kept.")]).dress(Dress::Line)
        .part("Start from", vec![start(poe2)]).dress(Dress::Tools);
    for g in &d.module_groups {
        let mut rows: Vec<Row> = d.modules.iter().filter(|m| m.group == g.id && !m.opt).map(|m| module(m, poe2).shown(move |see| {
            let n = modules::placed(see.all(), m);
            if g.id == "apt" || m.kinds.is_empty() || m.bare && n == 0 { return m.about.clone() }
            format!("{} · {}", m.about, match n { 0 => "no widget placed".into(), 1 => "1 widget".into(), n => format!("{n} widgets") })
        }).status(move |see| if !modules::on(see.all(), poe2, &m.id) { "Off" } else if g.id == "apt" { "On" } else if modules::runs(see.all(), poe2, m) { "Running" } else { "Not placed" }.into())).collect();
        if g.id == "economy" { rows.extend(stash(poe2)) }
        p = p.part(g.label.clone(), rows).dress(Dress::Tools);
    }
    let needs = |label: &'static str, need: &'static [&'static str], used: &'static str, none: &'static str| {
        let who = move |see: &See| need.iter().flat_map(|n| modules::needing(see.all(), see.poe2, n)).map(|m| m.name.as_str()).collect::<Vec<_>>();
        Row::note(format!("service-{}", need[need.len() - 1]), label).shown(move |see| match who(see) { l if l.is_empty() => none.into(), l => format!("{used} {}", l.join(", ")) }).status(move |see| if who(see).is_empty() { "Off" } else { "On" }.into())
    };
    if poe2 { p = p.ask(SYNC_KINDS, json!({})) }
    p.part("Shared services", vec![
        needs("Client.txt reader", &["log"], "Needed by", ""),
        needs("poe.ninja refresh every 10 min", &["poll"], "Needed by", "Off; prices still load when you price check"),
        needs("Saved price snapshots", &["poll", "prices"], "Used by", "Nothing is written to price history"),
        needs("OCR worker", &["ocr"], "Loads on first use by", "Never loaded"),
    ]).dress(Dress::Tools).part("", vec![Row::key("hide-all", "Hide all toolkit panels", all("woke.hideAllHotkey")).hint("Press once to hide every panel, again to bring them back.\n- For clearing the screen: panels never take clicks while the game has focus.")]).dress(Dress::Line)
}
/// Net worth: it reads the stash, so it's asked first.
pub fn stash(poe2: bool) -> Vec<Row> {
    let reads = |see: &See| see.on(&app("stashReader"));
    let forced = |see: &See| see.facts()["stashForced"] == true;
    let mut rows = vec![
        Row::switch("stash", "Net worth", app("stashReader"), true).no_reset().words("stash reader").sure("Turn on the stash reader?", TERMS).off(forced)
            .shown(move |see| if forced(see) { "Reads your stash tabs. Kept on by personal.flag." } else if reads(see) { "Reads your stash tabs (PoE 1) and sales once you sign in. Unofficial." } else { "Reads your stash tabs. Unofficial, see the note when you turn it on." }.into()),
        sign_in().when(reads).over("Stash reader"),
    ];
    if poe2 { rows.extend(sync()) }
    rows.push(Row::buttons("experimental", "Experimental settings", vec![button("Hide", Do::Change(Doc::App, Rc::new(|v, _| v["experimental"] = false.into())))]).when(move |see| see.on(&app("experimental")) && !forced(see)));
    rows
}
/// The kinds a sync can leave out: a page that shows `sync` asks for them.
pub const SYNC_KINDS: &str = "poe2-sync-exclusions";
/// Net worth's page has them too.
pub fn sync() -> Vec<Row> {
    let reads = |see: &See| see.on(&app("stashReader"));
    let syncs = move |see: &See| reads(see) && see.on(&app("poe2StashSync"));
    let kinds: Picks = Rc::new(|see| each(&see.get(&asked(SYNC_KINDS))["options"]).map(|o| (o["key"].clone(), text(&o["label"]).to_string().into())).collect());
    vec![
        Row::switch("sync", "PoE 2 stash sync", app("poe2StashSync"), false).when(reads).words("experimental public tabs").status(|_| "experimental".into()).tag(|_| WARN)
            .sure("Turn on PoE 2 stash sync?", "- It reads your **public** PoE 2 stash tabs through the trade site. Only public tabs are read: private ones are never counted.\n- Items in public tabs are visible to buyers and sell at the tab's price note.\n- It uses part of the same trade site allowance as price checks (at most a third, and it waits while a price check runs).\n- It is experimental: totals may be incomplete for a big stash.")
            .shown(move |see| if syncs(see) { "Net worth reads your public PoE 2 tabs from the trade site, between maps at most once an hour." } else { "Net worth in PoE 2 can count your public tabs, read from the trade site." }.into()),
        Row::buttons("sync-now", "Read my stash", vec![button("Read my stash now", Do::At("woke-net-worth", "holdings", "first-read"))]).when(syncs).hint("Opens Net worth, which shows how far it is. Then you pick which tabs count."),
        Row::many("sync-out", "Leave out of the sync", app("poe2StashExclude"), kinds).when(syncs).hint("Left out: not searched, read or counted. It saves trade requests."),
    ]
}

pub fn price_check(poe2: bool) -> Page {
    let p = |name: &'static str| of_first("price-check", name);
    let currency = if poe2 {
        by(Doc::All, |v, x| all("woke.poe2.defaultCurrency").read(v, x), |v, n, x| all("woke.poe2.defaultCurrency").write_as_is(v, n, x))
    } else { p("defaultCurrency").nulls() };
    let any = |all: &'static [(&'static str, &'static str)]| -> Picks { Rc::new(move |_| std::iter::once((Value::Null, "Any Currency".into())).chain(all.iter().map(|(v, n)| ((*v).into(), (*n).into()))).collect()) };
    let first = |see: &See| see.get(&of_first("price-check", "wokeNinjaFirst").or(true)) == true;
    // Under half a second the site says no; more than ten nobody waits.
    let delay = p("apiLatencySeconds").as_(|v| v, |v| v.as_f64().map_or(Value::Null, |n| num(n.clamp(0.5, 10.))));
    let key = |name: &'static str| move |see: &See| see.other("price-check")[name].as_str().filter(|k| !k.is_empty()).map(String::from);
    let (quick, locked) = (key("hotkey"), key("hotkeyLocked"));
    let hold = |see: &See| see.other("price-check")["hotkeyHold"].as_str().unwrap_or("Ctrl").to_string();
    let tooltip = |see: &See| see.get(&of_first("price-check", "wokeTooltipLook").or(true)) == true;
    let good = |see: &See| see.get(&of_first("price-check", "wokeRareAutoTick")) == "wanted";
    // The pictures of the price check's own gear.
    let coin = |name: &str| Some(format!("/images/{}{name}.png", if poe2 { "poe2/" } else { "" }).into());
    let mut out = Page::new("").ask("stash-auth-status", json!({}))
        .part("Auto Select", vec![
            Row::pick("rares", "Rare Mods", p("wokeRareAutoTick"), "obvious", picks(&[("off", "None"), ("obvious", "Obvious"), ("wanted", "Best")])).sign('\u{f521}').words("mods ticked on rares").hint("What a new check of a rare searches for.\n- **Obvious**: what that gear is bought for, such as life on boots.\n- **Best**: those, and the rarer mods people pay for.\n\nThe gear on the price check has more."),
            Row::number("most", "Best Mods, Up To", p("wokeBestMods"), 4., (1., 6.), "").sign('\u{f162}').when(good),
            Row::pick("fractured-start", "Fractured Mods", p("wokeFracturedStart"), "good", picks(&[("good", "Good"), ("always", "Always"), ("never", "Never")])).art(Some("/images/app-icons/fracturing-orb.png".into()), None).words("fractured mods ticked only good ones").hint("Good: only when it's a mod people want on this gear."),
            Row::pick("state", "Corruption", p("wokeCorruptedStart"), "any", picks(&[("any", "Any"), ("mine", "Match")])).sign('\u{f0e7}').words("corrupted and sanctified like mine").hint(if poe2 { "Any: every copy, and the listings say which are corrupted.\nMatch: only copies that are corrupted or sanctified as yours is." } else { "Any: every copy, and the listings say which are corrupted.\nMatch: only corrupted copies if yours is, else only clean ones." }),
            Row::number("range", "Minimum Roll", p("searchStatRange"), 10., (0., 50.), "%").sign('\u{f1de}').words("fill stat values rolls start at around the roll exact value").hint("How far below your roll a search starts.\nAt 10%, 100 life on your item finds 90 and up. 0 finds your exact roll.").beside(button("Exact", Do::Change(Doc::All, Rc::new(|v, x| of_first("price-check", "searchStatRange").write(v, 0.into(), x)))).off(|see| see.other("price-check")["searchStatRange"] == 0)),
        ]).sign('\u{f14a}')
        .part("Window", vec![
            Row::switch("tooltip-look", "In Game Tooltip Style", p("wokeTooltipLook"), true).sign('\u{f553}').words("item tooltip style").hint("The price check looks like the item in the game: click its words and lines to search for them."),
            Row::switch("tooltip-moves", "Tooltip Animations", p("wokeTooltipMoves"), true).sign('\u{f72b}').words("animations in that style").hint("Lines light up, numbers count, and a gold line runs round the checked item. Off, all of it is there at once.").when(tooltip),
            Row::switch("cursor", "Item Highlight", p("showCursor"), true).sign('\u{f5cb}').hint("The gold box around the item you check, in the game.").words("outline the checked item, gold box around, circle"),
            Row::pick("roll-ranges", "Roll Ranges", p("wokeRollRanges"), "always", picks(&[("always", "Always"), ("ticked", "Selected"), ("off", "Off")])).sign('\u{f337}').words("ticked").hint("What each mod could have rolled, in grey.").when(tooltip),
            Row::switch("tight", "Compact Lines", p("wokeTightLines"), false).sign('\u{f7a4}').words("tight lines line spacing").hint("Fits long items on the screen with less scrolling.").when(tooltip),
            Row::switch("mod-tiers", "Mod Tiers", p("wokeTiersShown"), false).sign('\u{f012}').words("show mod tiers").hint("P1, S2 and so on beside each mod. Off, they show while you hold [[Alt]].").when(tooltip),
            Row::switch("roll-percent", "Roll Quality", p("wokeRollPercent"), true).art(coin("divine"), None).words("roll percentage").hint("How good the rolls behind DPS and defences are, beside each.").when(tooltip),
            Row::switch("runes-added", "Rune Preview", p("wokeRunesAdded"), true).sign('\u{f3a5}').words("what runes would add").hint("A button beside DPS and defences: what they would be with iron runes in the item's sockets.").when(move |see| poe2 && tooltip(see)),
        ]).sign('\u{f06e}')
        .part("Search", vec![
            Row::switch("merchant", "Merchant Only", p("merchantOnly"), true).sign('\u{f54e}').hint("Every search starts with this and the currency below."),
            Row::pick("currency", "Currency", currency, Value::Null, if poe2 { any(&[("exalted", "Exalted Orb"), ("divine", "Divine Orb"), ("chaos", "Chaos Orb"), ("exalted_divine", "Exalted or Divine Orbs")]) } else { any(&[("chaos", "Chaos Orb"), ("divine", "Divine Orb"), ("chaos_divine", "Both Orbs")]) }).drop().art(coin("chaos"), None),
            Row::switch("stock", "Stock Filter", p("activateStockFilter"), false).sign('\u{f466}').words("always select \"stock\" filter").hint("For items that stack: only sellers with at least as many as you checked."),
            Row::switch("auto-quick", "Instant Search", p("smartInitialSearch"), true).sign('\u{f0e7}').words("search at once auto search").shown({ let quick = quick.clone(); move |see| format!("With {} + {}", hold(see), quick(see).unwrap_or_default()) }).when(move |see| quick(see).is_some()),
            Row::switch("auto-locked", "Instant Search", p("lockedInitialSearch"), true).sign('\u{f0e7}').words("search at once auto search").shown({ let locked = locked.clone(); move |see| format!("With {}", locked(see).unwrap_or_default()) }).when(move |see| locked(see).is_some()),
            Row::switch("rares-at-once", "Instant Rare Search", p("wokeRaresAtOnce"), false).sign('\u{f0e7}').words("search rares at once").hint("With the mods selected at the start. Each check then uses a search, so many quick ones reach the site's limit sooner."),
            Row::switch("ninja", "poe.ninja First", p("wokeNinjaFirst"), true).sign('\u{f201}').words("poe.ninja price first").hint("For currency and other exchange items: search live only on a click."),
            Row::switch("instant", "Instant Price Card", p("wokeNinjaInstant"), true).sign('\u{f2bb}').hint("A small card next to the item instead of the window. [[Space]] brings the live offers.").when(first),
            Row::number("delay", "Request Delay", delay, 2., (0., f64::MAX), "s").sign('\u{f2f2}').words("extra time to prevent spurious rate limiting requests to the trade site").hint("Extra seconds between requests to the trade site, so it doesn't make you wait."),
        ]).sign('\u{f002}')
        .part("Listings", vec![
            Row::pick("seller", "Seller Name", p("showSeller"), false, Rc::new(|_| vec![(false.into(), "Off".into()), ("account".into(), "Account".into()), ("ign".into(), "Character".into())])).sign('\u{f007}').words("show seller last character name").hint("Your own listings are highlighted either way."),
            Row::switch("travel-shuts", "Close on Travel", p("wokeTravelShuts"), false).sign('\u{f015}').words("close after travel to hideout").hint("The price check closes once the trade site lets you travel to the seller's hideout. A pinned check stays."),
            Row::switch("browser", "Built-in Browser", p("builtinBrowser"), false).sign('\u{f0ac}').words("enable builtin browser").hint("Logged in to your PoE account, searches can be more complex, but you may get slightly fewer a minute."),
        ]).sign('\u{f03a}');
    if !poe2 {
        let verdict = |field: &'static str| by(Doc::All, move |v, _| v["woke"]["disenchantVerdict"][field].clone(), move |v, n, _| {
            let d = &mut v["woke"]["disenchantVerdict"];
            if !d.is_object() { *d = json!({ "on": false, "line": 5000 }) }
            d[field] = n;
        });
        out = out.part("Disenchant or sell", vec![
            Row::switch("dust", "Dust per Chaos", verdict("on"), false).hint("For a unique, price check shows its dust per chaos, and says to disenchant it when that's at the line or above."),
            Row::number("dust-line", "Disenchant at", verdict("line"), 5000., (f64::MIN_POSITIVE, f64::MAX), "dust/c").hint("Dust per chaos. 5,000 is a common line.").when(|see| see.all()["woke"]["disenchantVerdict"]["on"] == true),
        ]).sign('\u{f1b8}');
    }
    out.part("League and account", vec![game(poe2).parts.remove(0).rows.remove(0), account_name("Account name")]).sign('\u{f024}')
}
/// Its keys are all it has.
pub fn item_info(poe2: bool) -> Page {
    let here = Data::of(poe2).modules.iter().any(|m| m.id == "map-mods");
    Page::new("").part("", if here { vec![Row::buttons("map-mods", "Map, heist and chart mod ratings are in Map mods now.", vec![button("Open Map mods", Do::Page("map-mods"))])] } else { vec![] })
}
pub fn chat(_: bool) -> Page {
    let list = List::new(all("commands"), |c| match text(&c["text"]) { "" => "New command".into(), t => t.into() }, |at| vec![
        Row::text("text", "Line", at.field("text"), "/hideout").hint("What is typed in the game chat. **@last** is whoever whispered you last."),
        Row::switch("send", "Press Enter", at.field("send"), true).no_reset(),
        Row::key("key", "Hotkey", at.field("hotkey")),
    ]).add("Add command", |_, _| json!({ "text": "", "hotkey": null, "send": true }));
    Page::new("").part("", vec![Row::list("commands", "", list)])
}

pub fn install(_: bool) -> Page {
    let prefs = |name: &'static str| move |see: &See| see.docs.app[name] == true;
    let (updates, restarts) = (prefs("canAutoUpdate"), prefs("canRestart"));
    let back = |see: &See| see.facts()["rollback"].clone();
    let phase = move |see: &See| text(&back(see)["phase"]).to_string();
    let offered = move |see: &See| back(see)["offered"] == true && (phase(see) != "idle" || !text(&back(see)["previous"]).is_empty());
    let game_waits = |see: &See| { let a = &see.docs.app; a["game"] != "auto" && !a["game"].is_null() && a["game"] != a["gameNow"] };
    let card_waits = |see: &See| see.docs.app["gpuDrawing"] != see.docs.app["gpuDrawingNow"];
    let restart = move |waits: fn(&See) -> bool| ask("Restart now", "app-restart").when(move |see| waits(see) && restarts(see));
    Page::new("").ask("setup-prefs", Value::Null).ask("rollback-state", Value::Null)
        .part("Updates", vec![
            Row::note("version", "Version").words("check for updates").shown(|_| format!("Made for {}", woke_feature::facts::made_for())).status(|see| text(&see.facts()["update"]["text"]).trim_end_matches('.').into())
                .tag(|see| { let u = &see.facts()["update"]; if text(&u["text"]).starts_with("Up to date") { UP } else if u["checking"] == true || text(&u["text"]).starts_with("Checking") || text(&u["text"]).starts_with("Downloading") { DIM } else if text(&u["text"]).starts_with("Couldn't") { WARN } else { ACCENT } })
                .before(|see| text(&see.docs.app["version"]).into())
                .beside(ask("Install now", "update-install").main().when(|see| see.facts()["update"]["install"] == true))
                .beside(button("Release page", Do::Ask("update-page", Value::Null)).when(|see| !text(&see.facts()["update"]["url"]).is_empty()))
                .beside(ask("Check now", "update-check").off(|see| see.facts()["update"]["checking"] == true)),
            Row::note("back", "Previous version").when(offered)
                .shown(move |see| { let b = back(see); match phase(see).as_str() { "downloading" => format!("Going back to {}. Downloading{}", text(&b["target"]), b["progress"].as_f64().map_or(String::new(), |p| format!(", {}%", (p * 100.).floor()))), "ready" => format!("Going back to {}. Installs when Path of Exile is closed", text(&b["target"])), "installing" => format!("Going back to {}. Installing", text(&b["target"])), "failed" => format!("Couldn't go back to {}. {}", b["target"].as_str().unwrap_or("the previous version"), text(&b["error"])), _ => format!("{}. Installs when Path of Exile is closed", text(&b["previous"])) } })
                .beside(ask("Cancel", "rollback-cancel").when(move |see| ["downloading", "ready"].contains(&phase(see).as_str())))
                .beside(ask("Try again", "rollback-start").when(move |see| phase(see) == "failed" && back(see)["leaves"] != true))
                .beside(ask("Try again", "rollback-today").when(move |see| phase(see) == "failed" && back(see)["leaves"] == true))
                .beside(ask("Go back", "rollback-start").when(move |see| phase(see) == "idle")),
            // The app a player had before this one came as its update.
            Row::note("today", "The app before this one").when(move |see| phase(see) == "idle" && !text(&back(see)["today"]).is_empty())
                .shown(move |see| format!("{}, as you left it. Comes back when Path of Exile is closed. What you changed or recorded here stays here. Updates are off there until you turn them on in Settings \u{203a} Install & updates", text(&back(see)["today"])))
                .beside(ask("Go back", "rollback-today")),
            Row::note("skip", "Skipping a version").when(move |see| !text(&back(see)["skip"]).is_empty() && ["idle", "failed"].contains(&phase(see).as_str())).shown(move |see| format!("{}. Updates resume from the next version", text(&back(see)["skip"]))).beside(ask("Undo", "rollback-undo-skip")),
            Row::switch("auto", "Update automatically", app("autoUpdate"), true).off(move |see| !updates(see)).shown(move |see| if updates(see) || see.docs.app["canAutoUpdate"].is_null() { "" } else { "This copy updates by hand (portable or development build)." }.into())
                .tells(move |see| if updates(see) { "Downloads in the background. Installs when you open the app, when Path of Exile is closed, or when you quit.".into() } else { String::new() }),
            Row::switch("playing", "Restart to update while playing", app("updateWhilePlaying"), false).when(updates).off(move |see| !prefs("autoUpdate")(see)).hint("Installs a ready update after 3 minutes without using the overlay. The game keeps running; timers and pinned panels start again."),
        ])
        .part("Game", vec![Row::pick("game", "Game", app("game"), "auto", picks(&[("auto", "Auto"), ("poe1", "PoE 1"), ("poe2", "PoE 2")])).no_reset().beside(restart(game_waits))
            .shown(move |see| if game_waits(see) { "Takes effect after a restart." } else { "Auto follows the game you start." }.into())]).when(prefs("experimental"))
        .part("Windows", vec![Row::switch("login", "Start with Windows", app("openAtLogin"), false).off(move |see| !prefs("canOpenAtLogin")(see))])
        .part("Drawing", vec![Row::switch("card", "Use the graphics card", app("gpuDrawing"), false).beside(restart(card_waits))
            .shown(move |see| if card_waits(see) { if restarts(see) { "Takes effect after a restart." } else { "Takes effect when the development build restarts." } } else { "" }.into())
            .tells(move |see| if card_waits(see) { String::new() } else { "Off by default, as the game needs the card. Turn it on if your processor is slow. Some tools use the card either way.".into() })])
        .part("When something breaks", vec![
            Row::switch("crash", "Offer to report a crash", app("crashPrompt"), true).hint("After a crash, the next start asks whether to open a ready-made report. Nothing is sent by itself."),
            Row::buttons("crashes", "Crash reports folder", vec![ask("Open folder", "crash-folder")]),
            Row::buttons("report", "Report an issue", vec![ask("Report an issue…", "report").sign('\u{f188}')]).hint("A bug or an idea. Opens a pre-filled GitHub issue in your browser; nothing is sent by itself."),
            Row::buttons("discord", "Discord", vec![link("Join the Discord", DISCORD).sign(woke_ui::signs::DISCORD)]).hint("Ask questions and share ideas with other players. Opens in your browser."),
        ])
        .part("Setup", vec![Row::buttons("setup", "Setup window", vec![ask("Open setup again", "setup-open")]).hint("The first-run guide: finds the game log and picks modules. Opens as its own window.")])
}
pub fn performance(_: bool) -> Page {
    let more = look_switch("woke.perfAdvanced", false);
    let m = more.clone();
    Page::new("").ask("perf-stats", Value::Null).part("", vec![
        Row::switch("more", "Advanced", more, false).no_reset().shown(|see| says::health(&see.get(&asked("perf-stats")))).tag(|see| says::light(&see.get(&asked("perf-stats")))),
    ]).dress(Dress::Light).part("", vec![
        Row::own("report", "This session", |see, _, w, cx| super::numbers::numbers(&see.get(&asked("perf-stats")), w, cx)).when(move |see| see.on(&m)),
    ])
}
pub fn debug(_: bool) -> Page {
    Page::new("").ask("app-log", Value::Null).part("", vec![
        Row::switch("keys", "Record all key presses", all("logKeys"), false),
        Row::block("log", "Log", |see| text(&see.get(&asked("app-log"))).into()),
    ])
}
pub fn about(_: bool) -> Page {
    Page::new("").ask("setup-prefs", Value::Null)
        .part("", vec![Row::own("app", "", |see, hands, _, _| about_block(see, hands))])
        .part("Support Woke PoE Trade", vec![
            Row::buttons("kofi", "Leave a tip", vec![link("Tip on Ko-fi", KOFI).sign('\u{f004}')]).hint("Woke PoE Trade is free. If it helps you, you can leave a tip. Opens in your browser."),
            Row::buttons("discord", "Discord", vec![link("Join the Discord", DISCORD).sign(woke_ui::signs::DISCORD)]).hint("Ask questions and share ideas with other players. Opens in your browser."),
        ])
}
/// Words that do something, underlined under the mouse.
fn says_link(id: &'static str, words: &'static str, act: Do, hands: &Hands) -> gpui::Stateful<gpui::Div> {
    let act_on = hands.act.clone();
    div().placed(id).relative().flex_none().cursor_pointer().reach().children(word(|| words)).child(words).hover(|s| s.underline()).on_click(move |_, w, cx| act_on(act.clone(), words, w, cx))
}
/// The app's picture, name and version, and where to find out more.
fn about_block(see: &See, hands: &Hands) -> AnyElement {
    let lined = |id, words, act: Do| says_link(id, words, act, hands).border_b_1().border_color(FG);
    let icon_id = see.all()["appIcon"].as_str().filter(|i| !i.is_empty()).unwrap_or("eternal-orb").to_string();
    let act = hands.act.clone();
    let version = text(&see.docs.app["version"]).to_string();
    div().flex().flex_col().items_center().w_full().pt(px(8.)).pb(px(24.)).body(MD).text_color(FG)
        .child(picture(&format!("app-icons/{icon_id}.png"), 48.)).child(div().text_size(LG).child("Woke PoE Trade")).child(div().relative().children(word(|| version.clone())).child(format!("Version {version}")))
        .child(div().text_color(DIM).child(format!("Made for {}", woke_feature::facts::made_for())))
        .child(div().flex().text_color(DIM).child("Built on\u{a0}").child(says_link("apt", "Awakened PoE Trade", Do::Link("https://github.com/SnosMe/awakened-poe-trade".into()), hands).border_b_1().border_color(DIM)).child("\u{a0}by SnosMe"))
        .child(div().text_color(DIM).text_center().child("Unofficial fan project, not affiliated with or endorsed by Grinding Gear Games"))
        .child(div().flex().flex_wrap().justify_center().gap(px(8.)).pt(px(2.)).child(lined("notes", "Release notes", Do::Link("https://github.com/guybnd/woke-poe-trade/releases".into()))).child(lined("report", "Report a bug on GitHub", Do::Ask("report", Value::Null)))
            .child(lined("discord", "Join the Discord", Do::Link(DISCORD.into()))).child(lined("crashes", "Crash reports folder", Do::Ask("crash-folder", Value::Null))))
        .child(bevel("updates").mt(px(24.)).reach().children(word(|| "Updates")).child("Updates").child(icon('\u{f061}', XS)).on_click(move |_, w, cx| act(Do::Page("install"), "Updates", w, cx)))
        .child(div().pt(px(32.)).child("Contact me on the r/pathofexile Discord,")).child(div().num(MD).text_color(DIM).child("@whec"))
        .child(div().flex().items_center().gap(px(6.)).pt(px(4.)).child(picture("dc_reddit.png", 32.)).child(lined("reddit", "r/pathofexile", Do::Link("https://discord.gg/pathofexile".into())))).into_any_element()
}
fn thanks(words: &'static str) -> AnyElement {
    div().flex().items_center().gap(px(12.)).w_full().p(px(12.)).bg(ACCENT_SOFT).border_1().border_color(LINE).rounded(px(3.)).child(picture("peepoLove2x.webp", 40.))
        .child(div().flex_1().min_w_0().body(MD).line_height(relative(1.5)).text_color(FG).child(div().label(LG).text_color(ACCENT).child("Thank you, exiles")).child(words)).into_any_element()
}
pub fn credits(poe2: bool) -> Page {
    let mut p = Page::new("").part("", vec![Row::own("thanks", "", |_, _, _, _| thanks("Path of Exile has one of the most generous communities in gaming. The people below build tools, run sites, dig through game data and write guides on their own time, mostly for free, and this toolkit stands on their work. If one of these projects helps you, go tell them, star the repo or support them. Stay sane, exile."))]);
    for g in each(&Data::of(poe2).credits) {
        p = p.part(text(&g["title"]).to_string(), each(&g["credits"]).map(|c| {
            let (use_, licence) = (text(&c["use"]).to_string(), text(&c["license"]).to_string());
            Row::buttons(format!("credit-{}", text(&c["name"])), text(&c["name"]).to_string(), vec![button("Open", Do::Link(text(&c["url"]).to_string().into()))]).shown(move |_| use_.clone()).status(move |_| licence.clone())
        }).collect()).dress(Dress::Links);
    }
    let notices = || asked("licences");
    p.part("Licence texts", vec![
        Row::buttons("licences", "The full licence of every project above and of every package inside the app", vec![ask("Show licence texts", "licences")]).hint("It is also THIRD_PARTY_NOTICES.txt in the install folder.").when(move |see| see.get(&notices()).is_null()),
        Row::note("no-licences", "Only the installed app has them.").when(move |see| see.get(&notices()) == false),
        Row::block("texts", "", move |see| text(&see.get(&notices())).into()).when(move |see| see.get(&notices()).is_string()),
        Row::note("unofficial", "Woke PoE Trade is an unofficial fan project, not affiliated with or endorsed by Grinding Gear Games."),
    ])
}
/// Under the keys on their own page.
pub fn hotkeys(_: bool) -> Page {
    Page::new("")
        .part("Stash", vec![Row::switch("scroll", "Scroll stash tabs with Ctrl + mouse wheel", all("stashScroll"), true)])
        .part("Overlay", vec![Row::note("rescue", "Give clicks back to the game").hint("If the overlay ever keeps your clicks. Always on.").status(|_| woke_settings::keys::RESCUE.into())])
}
