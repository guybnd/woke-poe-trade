//! The lines of the game's log that trading is about: trade whispers both ways,
//! players who come and go, and how a trade ended. English client only, like
//! the other readers. After trade/whispers.ts and trade/poe2/trade-lines.ts.
//!
//! What PoE 2 writes differently: no "You have entered", a new area is the
//! "Generating level" line; it names who isn't online; its bulk whispers have
//! no full stop; and its trade site has currency tags of its own.
use crate::currency;
use regex::{Captures, Regex};
use serde::{Deserialize, Serialize};
use std::sync::LazyLock;
use woke_base::text::trim;
use woke_core::{Game, js};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Price {
    #[serde(serialize_with = "js::ser_num")]
    pub amount: f64,
    /// The currency's full name.
    pub currency: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tab { pub name: String, pub left: u32, pub top: u32 }

/// What a trade whisper asks for.
#[derive(Clone, Debug, PartialEq)]
pub struct Asked {
    /// As the whisper names it: "Headhunter Leather Belt", "Divine Orb".
    pub item: String,
    /// How many, for a bulk offer; else 1.
    pub qty: f64,
    pub price: Option<Price>,
    pub league: String,
    pub tab: Option<Tab>,
    /// What the player typed after the site's own words.
    pub note: String,
    pub bulk: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    Whisper { /** From you, not to you. */ sent: bool, who: String, body: String, asked: Option<Asked> },
    Joined(String),
    Left(String),
    /// You changed area: nobody from before is with you now.
    Entered,
    Accepted,
    Cancelled,
    /// PoE 2 says who. In PoE 1 it's the last one you wrote to.
    Offline(Option<String>),
    Afk(bool),
}

macro_rules! re {
    ($($name:ident = $text:expr;)*) => { $(static $name: LazyLock<Regex> = LazyLock::new(|| Regex::new($text).expect("a pattern"));)* };
}
// An item's name can hold " in " ("A Note in the Wind"): the priced forms take it up
// to " listed for", the others up to the last " in ".
re! {
    PRICED = r#"^Hi, I would like to buy your (?<item>.+?) listed for (?<price>.+?) in (?<league>.+?) \(stash tab "(?<tab>.*)"; position: left (?<left>[0-9]+), top (?<top>[0-9]+)\)(?<note>.*)$"#;
    UNPRICED = r#"^Hi, I would like to buy your (?<item>.+) in (?<league>.+?) \(stash tab "(?<tab>.*)"; position: left (?<left>[0-9]+), top (?<top>[0-9]+)\)(?<note>.*)$"#;
    BULK = r"^Hi, I'd like to buy your (?<item>.+?) for my (?<price>.+?) in (?<league>.+?)\.(?<note>.*)$";
    BULK_POE2 = r"^Hi, I'd like to buy your (?<item>.+?) for my (?<price>.+?) in (?<league>.+?)\.?$";
    PRICED_NO_TAB = r"^Hi, I would like to buy your (?<item>.+?) listed for (?<price>.+?)(?: in (?<league>[^()]+?))?\.?$";
    UNPRICED_NO_TAB = r"^Hi, I would like to buy your (?<item>.+) in (?<league>[^()]+?)\.?$";
    BARE = r"^Hi, I would like to buy your (?<item>.+?)\.?$";
    AMOUNT = r"^([0-9]+(?:[.,][0-9]+)?)\s+(.+)$";
    WHISPER = r"^@(?<way>From|To) (?:<.+?> )?(?<who>[^:]+?): (?<body>.+)$";
    WHISPER_POE2 = r"^@(?<way>From|To) (?:<.+?> )?(?<who>.+?): (?<body>.*)$";
    CAME = r"^: (?<who>\S+) has (?<how>joined|left) the area\.$";
    ENTERED = r"^: You have entered .+$";
    AFK = r"\] : AFK mode is now (ON|OFF)";
    BODY_POE2 = r"\[[A-Z]+ Client [0-9]+\] (.*?)\s*$";
    AREA_POE2 = r#"^Generating level [0-9]+ area "[^"]+"(?: with seed [0-9]+)?$"#;
    AFK_POE2 = r#"^: AFK mode is now (ON|OFF)\.?(?: Autoreply ".*")?$"#;
    OFFLINE_POE2 = r"^: (\S+) is not online\.$";
}

/// "120 divine", "1,5 divine", "10 Divine Orb": the number and what follows.
fn amount(text: &str) -> Option<(f64, &str)> {
    let m = AMOUNT.captures(trim(text))?;
    Some((m[1].replace(',', ".").parse().ok()?, m.get(2)?.as_str()))
}
pub fn price(text: &str, game: Game) -> Option<Price> {
    amount(text).map(|(amount, tag)| Price { amount, currency: currency::name(tag, game) })
}

/// What a whisper's own words ask for; None for any other whisper.
pub fn asked(body: &str, game: Game) -> Option<Asked> {
    let has = |m: &Captures, k: &str| m.name(k).map(|t| t.as_str().to_string()).unwrap_or_default();
    let cost = |m: &Captures| m.name("price").and_then(|p| price(p.as_str(), game));
    if let Some(m) = PRICED.captures(body).or_else(|| UNPRICED.captures(body)) {
        let n = |k: &str| m[k].parse().unwrap_or(u32::MAX);
        return Some(Asked { item: has(&m, "item"), qty: 1., price: cost(&m), league: has(&m, "league"), tab: Some(Tab { name: has(&m, "tab"), left: n("left"), top: n("top") }), note: trim(&m["note"]).into(), bulk: false })
    }
    let bulk = |m: Captures| {
        let (qty, item) = amount(&m["item"]).unwrap_or((1., trim(&m["item"])));
        Asked { item: item.into(), qty, price: cost(&m), league: has(&m, "league"), tab: None, note: trim(&has(&m, "note")).into(), bulk: true }
    };
    if let Some(m) = BULK.captures(body) { return Some(bulk(m)) }
    // A public tab without a place in it: an older form, and some items.
    if let Some(m) = PRICED_NO_TAB.captures(body).or_else(|| UNPRICED_NO_TAB.captures(body)).or_else(|| BARE.captures(body)) {
        return Some(Asked { item: has(&m, "item"), qty: 1., price: cost(&m), league: has(&m, "league"), tab: None, note: String::new(), bulk: false })
    }
    (game == Game::Poe2).then(|| BULK_POE2.captures(body)).flatten().map(bulk)
}

/// A line of the log. Its time is the caller's to read.
pub fn line(line: &str, game: Game) -> Option<Event> {
    // Nearly every line is something else: chat, and what the game says to itself.
    let text = match game {
        Game::Poe1 => line.split_once("] ")?.1.trim_end_matches(woke_base::text::is_space),
        Game::Poe2 => {
            if !(line.contains("] @") || line.contains("] : ") || line.contains("] Generating level ")) { return None }
            BODY_POE2.captures(line)?.get(1)?.as_str()
        }
    };
    if text.starts_with('@') {
        let m = (if game == Game::Poe1 { &WHISPER } else { &WHISPER_POE2 }).captures(text)?;
        let body = &m["body"];
        return Some(Event::Whisper { sent: &m["way"] == "To", who: m["who"].into(), body: body.into(), asked: asked(body, game) })
    }
    if game == Game::Poe2 && AREA_POE2.is_match(text) { return Some(Event::Entered) }
    // Player chat has a sign before the name, so it can't pass as the game's own words.
    if !text.starts_with(": ") { return None }
    if let Some(m) = CAME.captures(text) {
        let who = m["who"].to_string();
        return Some(if &m["how"] == "joined" { Event::Joined(who) } else { Event::Left(who) })
    }
    match text {
        ": Trade accepted." => return Some(Event::Accepted),
        ": Trade cancelled." => return Some(Event::Cancelled),
        ": That character is not online." => return Some(Event::Offline(None)),
        _ => {}
    }
    match game {
        Game::Poe1 if ENTERED.is_match(text) => Some(Event::Entered),
        Game::Poe1 => AFK.captures(line).map(|m| Event::Afk(&m[1] == "ON")),
        Game::Poe2 => AFK_POE2.captures(text).map(|m| Event::Afk(&m[1] == "ON"))
            .or_else(|| OFFLINE_POE2.captures(text).map(|m| Event::Offline(Some(m[1].into())))),
    }
}

/// "Headhunter Leather Belt", "10 × Divine Orb".
pub fn label(item: &str, qty: f64, bulk: bool) -> String {
    if bulk && qty != 1. { format!("{} × {item}", woke_net::js::num(qty)) } else { item.into() }
}
pub fn price_label(p: Option<&Price>, game: Game) -> String {
    p.map_or("no price".into(), |p| format!("{} {}", woke_net::js::num(woke_net::js::fixed(p.amount, 2)), currency::unit(&p.currency, game)))
}

/// The names to look for one item's picture by, longest first: a whisper names a
/// unique with its base ("Doedre's Damning, Paua Ring") and a gem with its level.
pub fn picture_names(item: &str) -> Vec<String> {
    static GEM: LazyLock<Regex> = LazyLock::new(|| Regex::new("^level [0-9]+ [0-9]+% ").expect("a pattern"));
    let text = GEM.replace(item, "").replace(',', "");
    let words: Vec<&str> = text.split(' ').collect();
    (words.len().saturating_sub(3).max(1)..=words.len()).rev().map(|n| words[..n].join(" ")).collect()
}
