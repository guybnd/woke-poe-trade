//! Pages on the web, the keys that are set, and things to try.
use super::*;
use crate::groups::WEB;
use crate::text::plain;
use woke_net::js::encode_uri_component as enc;
use woke_search_rows::Row;

pub fn web(_: &World, typed: &str, ask: &Ask) -> Vec<Card> {
    let q = typed.trim();
    let (wiki, db, tld) = if ask.cx.poe2 { ("poe2wiki", "poe2db", "poe2db.tw") } else { ("poewiki", "poedb", "poedb.tw") };
    // The database site's own search only leads to its front page.
    let sites = [(wiki, format!("https://www.{wiki}.net/index.php?search={}", enc(q)), "fas fa-book"), (db, format!("https://www.google.com/search?q={}", enc(&format!("site:{tld}/us {q}"))), "fas fa-database")];
    sites.into_iter().map(|(site, url, icon)| {
        Card::new(format!("web:{site}"), WEB, format!("Search {site} for \"{q}\""), "Opens in your browser", icon).section(Section::line(format!("Opens {site}'s search with what you typed."))).action(Action::url(format!("Open {site}"), url))
    }).collect()
}

const TRICKS: [(&str, &str); 14] = [
    ("Right-click an item", "Wiki, trade, copy, price check, more"),
    ("Ctrl + Click a mod", "Price check: search only that mod"),
    ("Alt + Click a mod", "Price check: leave it out"),
    ("Right-click a mod", "Price check: search only it, leave it out, always select it"),
    ("Click a dashed number", "Your own price or count (Net Worth, decks)"),
    ("Wheel over a number", "Step it up or down"),
    ("Double-click a title", "Minimize, or back to its size"),
    ("Right-click a dock icon", "Its menu"),
    ("Wheel over a dock icon", "Change what it shows"),
    ("Drag a popup", "With the overlay open; its spot is kept"),
    ("Type in the overlay", "Opens this search"),
    ("Ctrl + V in this search", "Price an item you copied"),
    ("F2 / Delete in a saved list", "Rename / remove (with Undo)"),
    ("Ctrl / Shift + Click a saved row", "Pick several"),
];
pub fn keys(_: &World, typed: &str, ask: &Ask) -> Vec<Card> {
    if !["keys", "hotkeys", "shortcuts", "keyboard shortcuts", "tips", "mouse", "key list"].contains(&plain(typed).as_str()) { return vec![] }
    let set = ask.settings.keys_set();
    let sub = format!("{} hotkeys set · {} mouse tricks", set.len(), TRICKS.len());
    vec![Card::new("keys", "Answer", "Keys and Mouse", sub, "fas fa-keyboard")
        .sections((!set.is_empty()).then(|| Section::rows(set.into_iter().map(|(l, k)| Row::new(l).value(k)).collect()).label("Your Hotkeys")))
        .section(Section::rows(TRICKS.iter().map(|t| Row::new(t.0).value(t.1)).collect()).label("Mouse and Keys"))
        .action(Action::search("Change Hotkeys", "hotkeys settings"))]
}

/// `Hint(title)`: words about it, not a search. `Of(id, tool)`: only while that kind of answer is
/// here and its tool, if any, is on. `Ran(tool)`: the same of the maps you ran. `Part(id, words)`:
/// with other words while that kind isn't here; "ran" stands for the maps you ran.
#[derive(Clone, Copy)]
enum Try { Says, Live, Of(&'static str, &'static str), Ran(&'static str), Part(&'static str, &'static str), Hint(&'static str) }
use Try::*;
type Example = (&'static str, &'static str, &'static str, Try);
const EXAMPLES1: [Example; 21] = [
    ("mageblood", "Price per flask count; 24h and 7d change", "fa-coins", Says),
    ("the doctor", "8-card set price vs Headhunter", "fa-layer-group", Says),
    ("1 mirror in div", "Value in Divines", "fa-calculator", Live),
    ("2 div + 30c", "Sums with currency at poe.ninja prices", "fa-calculator", Live),
    ("dunes map", "Its divination cards, odds and value", "fa-map", Says),
    ("valdo headhunter", "Valdo maps with that reward, priced", "fa-box-open", Says),
    ("vault", "All four Templar Vaults and their rewards", "fa-vault", Says),
    ("sold", "Today's and this week's sales", "fa-handshake", Of("sales", "woke-net-worth")),
    ("awakened enlighten", "Where it drops, drop chance", "fa-gift", Of("boss-drops", "")),
    ("rustic sash", "Weapon + sash + whetstone → 40-84% inc. phys", "fa-store", Says),
    ("herald of ash", "Quest reward and vendors, by class", "fa-gem", Says),
    ("item rarity", "Every unique with that mod, priced", "fa-list", Says),
    ("resolute technique", "Keystone stats; uniques that grant it", "fa-dharmachakra", Says),
    ("lord of drought", "Cluster Jewel Notable Stats", "fa-circle-nodes", Says),
    ("the coast", "Act, area level, waypoint, next zones", "fa-map-location-dot", Says),
    ("soul of lunaris", "Pantheon powers; maps for the upgrade souls", "fa-sun", Says),
    ("lab reset", "Time to the lab layout reset", "fa-hourglass-half", Says),
    ("market", "Opens Market", "fa-chart-line", Says),
    ("keys", "Every hotkey you have set and every mouse trick", "fa-keyboard", Says),
    ("a saved name or folder", "Your regexes, trade searches, PoB builds, atlas strategies", "fa-bookmark", Hint("Find your saved items")),
    ("any words", "poewiki and poedb search", "fa-book", Hint("Search the Web")),
];
const EXAMPLES2: [Example; 18] = [
    ("headhunter", "poe.ninja price, mods and where it drops", "fa-coins", Part("boss-drops", "poe.ninja price and mods")),
    ("1 div in ex", "Value in Exalts", "fa-calculator", Live),
    ("2 div + 30 ex", "Sums with currency at poe.ninja prices", "fa-calculator", Live),
    ("burial bog", "Its boss and your runs this league", "fa-map", Part("ran", "Its boss and what it says")),
    ("waystone mods more rarity", "Waystone mods that add rarity, best first", "fa-scroll", Says),
    ("exalted", "Omens for an Exalted Orb, priced", "fa-eye", Says),
    ("life boots", "Essences that add life to boots, each tier priced", "fa-flask", Says),
    ("vaal boots", "Every enchantment a Vaal Orb can add to boots", "fa-skull", Says),
    ("dangerous waystone mods", "Build weaknesses, with your ratings", "fa-skull-crossbones", Says),
    ("unid gold ring", "Every unique it can be, priced", "fa-question", Says),
    ("item rarity", "Every unique with that mod, priced", "fa-list", Says),
    ("breach", "What its panel prices, best first", "fa-circle-notch", Says),
    ("atlas", "Your maps, towers and highest tier this league", "fa-globe", Ran("woke-session-analytics")),
    ("death", "Your last death and the waystone's mods", "fa-skull-crossbones", Of("death-recap", "woke-session-analytics")),
    ("league", "Which day of the league it is", "fa-calendar-day", Says),
    ("keys", "Every hotkey you have set and every mouse trick", "fa-keyboard", Says),
    ("a saved name or folder", "Your regexes, trade searches and PoB Builds", "fa-bookmark", Hint("Find your saved items")),
    ("any words", "poe2wiki and poe2db search", "fa-book", Hint("Search the Web")),
];
pub fn examples(w: &World, ask: &Ask) -> Vec<Card> {
    let list: &[Example] = if ask.cx.poe2 { &EXAMPLES2 } else { &EXAMPLES1 };
    let has = |id: &str| if id == "ran" { ask.cx.ran.is_some() } else { ask.offers.iter().any(|o| o.id() == id) };
    let on = |tool: &str| tool.is_empty() || (ask.cx.on)(tool);
    list.iter().filter(|e| match e.3 { Of(id, tool) => has(id) && on(tool), Ran(tool) => has("ran") && on(tool), _ => true }).map(|(q, shows, icon, how)| {
        let shows = match how { Part(id, less) if !has(id) => less, _ => shows };
        let live = matches!(how, Live).then(|| sums::calc(w, q, ask).into_iter().chain(sums::currency(w, q, ask)).next().map(|c| c.name)).flatten();
        let (title, button, search) = if let Hint(title) = how { (title.to_string(), "Type anything".into(), "") } else { (format!("Try \"{q}\""), format!("Search \"{q}\""), *q) };
        Card::new(format!("example:{q}"), "Things to Try", *q, live.unwrap_or(shows.to_string()), format!("fas {icon}")).title(title).section(Section::line(*shows)).action(Action::search(button, search))
    }).collect()
}
/// What the empty box says, another one each time it opens.
pub fn placeholder(poe2: bool, opens: usize) -> String {
    let tries = if poe2 { ["2 div + 30 ex", "burial bog", "life boots", "vaal boots", "exalted", "headhunter", "unid gold ring", "keys"] } else { ["2 div + 30c", "dunes map", "50d / 7", "valdo headhunter", "keys", "mageblood", "vault", "the doctor"] };
    format!("Item, tool or setting. Try: {}", tries[opens % tries.len()])
}
