//! Share codes: your changes, or some of their pages, as text (share.ts,
//! share-parts.ts).

use crate::cats::{self, Cat, Kind};
use crate::currency::{Currency, poe2, section_id};
use crate::edits::Edit;
use crate::json::{keys, of, same_or_none};
use crate::loot::RECIPES;
use crate::own_rules::{KINDS, KINDS2, Kinds, OwnRule, cut};
use crate::presets::Presets;
use crate::tuning::Game;
use crate::weight_settings::{Wk, default_mult};
use crate::{Ctx, js};
use flate2::Compression;
use flate2::read::{DeflateDecoder, DeflateEncoder};
use serde_json::{Map, Value, json};
use std::io::Read;

const DEFLATED: &str = "WOKEF1.";
const PLAIN: &str = "WOKEF0.";
const MAX: usize = 2_000_000;
/// The most a code may unpack to: far over any real one.
const MAX_JSON: u64 = 64 << 20;

crate::words! {
    /// The pages a code can hold.
    pub enum Page {
        Loot "loot",
        Currency "currency",
        Fragments "fragments",
        Cards "cards",
        Uniques "uniques",
        Gems "gems",
        Maps "maps",
        Jewels "jewels",
        League "league",
        Gear "gear",
        Presets "presets",
        Changes "changes",
    }
}
impl Page {
    pub fn label(self) -> &'static str {
        match self {
            Page::Loot => "All loot: ruler, steps, bias",
            Page::Currency => "Currency",
            Page::Fragments => "Fragments",
            Page::Cards => "Cards",
            Page::Uniques => "Uniques",
            Page::Gems => "Gems",
            Page::Maps => "Maps",
            Page::Jewels => "Jewels",
            Page::League => "League",
            Page::Gear => "Equipment, flasks, recipes",
            Page::Presets => "Looks, sounds, presets",
            Page::Changes => "Rule changes, own rules",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Shared {
    pub edits: Vec<Edit>,
    pub rules: Vec<OwnRule>,
    pub presets: Presets,
    pub locks: Vec<String>,
    /// None: everything.
    pub parts: Option<Vec<Page>>,
    pub name: Option<String>,
    /// The section of each item with settings of its own.
    pub item_cats: Option<Vec<(String, String)>>,
}

// ---- the code ----

const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

fn to_b64(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 4 / 3 + 3);
    for c in bytes.chunks(3) {
        let n = c.iter().fold(0u32, |n, b| (n << 8) | *b as u32) << (8 * (3 - c.len()));
        for i in 0..=c.len() {
            out.push(ALPHABET[(n >> (18 - 6 * i)) as usize & 63] as char);
        }
    }
    out
}
fn from_b64(text: &str) -> Option<Vec<u8>> {
    let text = if text.len() % 4 == 0 { text.strip_suffix("==").or(text.strip_suffix('=')).unwrap_or(text) } else { text };
    if text.len() % 4 == 1 {
        return None;
    }
    let mut out = Vec::with_capacity(text.len() * 3 / 4);
    for c in text.as_bytes().chunks(4) {
        let mut n = 0u32;
        for b in c {
            let b = match b {
                b'+' => b'-',
                b'/' => b'_',
                b => *b,
            };
            n = (n << 6) | ALPHABET.iter().position(|a| *a == b)? as u32;
        }
        n <<= 6 * (4 - c.len());
        out.extend_from_slice(&n.to_be_bytes()[1..c.len()]);
    }
    Some(out)
}
fn pack(v: &Value) -> String {
    let json = v.to_string();
    let mut out = vec![];
    match DeflateEncoder::new(json.as_bytes(), Compression::default()).read_to_end(&mut out) {
        Ok(_) => format!("{DEFLATED}{}", to_b64(&out)),
        Err(_) => format!("{PLAIN}{}", to_b64(json.as_bytes())),
    }
}

const NOT_CODE: &str = "That isn't a loot filter changes code (it starts with WOKEF1.)";
const DAMAGED: &str = "That code is damaged; copy it again";

fn unpack(text: &str) -> Result<Value, &'static str> {
    if text.len() > MAX {
        return Err("That code is too long");
    }
    let json = if let Some(b) = text.strip_prefix(DEFLATED) {
        let bytes = from_b64(b).ok_or(NOT_CODE)?;
        let mut out = vec![];
        DeflateDecoder::new(&bytes[..]).take(MAX_JSON).read_to_end(&mut out).map_err(|_| NOT_CODE)?;
        out
    } else {
        from_b64(text.strip_prefix(PLAIN).ok_or(NOT_CODE)?).ok_or(NOT_CODE)?
    };
    serde_json::from_str(&String::from_utf8_lossy(&json)).map_err(|_| DAMAGED)
}

pub fn encode(s: &Shared, game: Game) -> String {
    let game = if game == Game::Poe2 { "poe2" } else { "poe1" };
    let mut v = json!({ "v": 2, "game": game, "edits": of(&s.edits), "rules": of(&s.rules), "presets": of(&s.presets), "locks": &s.locks });
    if let Some(p) = &s.parts {
        v["parts"] = of(p);
    }
    if let Some(n) = &s.name {
        v["name"] = json!(n);
    }
    if let Some(c) = &s.item_cats {
        v["itemCats"] = Value::Object(c.iter().map(|(n, c)| (n.clone(), json!(c))).collect());
    }
    pack(&v)
}

/// Reads a code. An error is ready to show.
pub fn decode(code: &str, game: Game) -> Result<Shared, String> {
    let text: String = code.split_whitespace().collect();
    if text.starts_with("WOKE2F1.") || text.starts_with("WOKE2F0.") {
        let why = if game == Game::Poe2 { "That code is from the old PoE 2 loot filter, which can't be imported any more" } else { "That is a PoE 2 loot filter code: import it in PoE 2" };
        return Err(why.to_string());
    }
    let raw = unpack(&text)?;
    if raw.is_null() {
        return Err(NOT_CODE.to_string());
    }
    if !matches!(raw["v"].as_f64(), Some(v) if v == 1.0 || v == 2.0) {
        return Err("That code is from a newer version of the toolkit".to_string());
    }
    let from = match raw["game"].as_str() {
        Some("poe1") => Some(Game::Poe1),
        Some("poe2") => Some(Game::Poe2),
        _ => guess_game(&raw),
    };
    if let Some(from) = from.filter(|g| *g != game) {
        let from = if from == Game::Poe2 { "PoE 2" } else { "PoE 1" };
        return Err(format!("That is a {from} loot filter code: import it in {from}"));
    }
    let list = |k: &str| raw[k].as_array().map_or(&[][..], |l| l);
    let kinds: Vec<Kinds> = if game == Game::Poe2 { vec![KINDS, KINDS2] } else { vec![KINDS] };
    let presets = Presets::read(&raw["presets"], game, true);
    let parts = raw["parts"].is_array().then(|| {
        let mut out: Vec<Page> = vec![];
        for p in list("parts").iter().filter_map(|p| Page::parse(p.as_str()?)) {
            if !out.contains(&p) {
                out.push(p);
            }
        }
        out
    });
    let name = raw["name"].as_str().map(|n| {
        let n = n.replace(|c: char| c < ' ' || c == '"', " ");
        cut(&n.split_whitespace().collect::<Vec<_>>().join(" "), 40).to_string()
    });
    let item_cats = raw["itemCats"].as_object().map(|m| {
        let mut out = vec![];
        for (n, c) in m {
            if let Some(c) = c.as_str().filter(|c| section_id(c) && presets.currency.items.contains_key(n.as_str())) {
                out.push((n.clone(), c.to_string()));
            }
        }
        out
    });
    Ok(Shared {
        edits: list("edits").iter().filter(|e| safe(e, 0)).filter_map(Edit::read).collect(),
        rules: list("rules").iter().filter(|r| safe(r, 0)).filter_map(|r| rule(r, &kinds)).collect(),
        locks: list("locks").iter().filter_map(Value::as_str).map(String::from).collect(),
        parts,
        name: name.filter(|n| !n.is_empty()),
        item_cats,
        presets,
    })
}
/// No text that could break out of a filter line.
fn safe(v: &Value, depth: usize) -> bool {
    let text = |s: &str| depth < 6 && !s.contains(['"', '\r', '\n']) && js::len(s) < 200;
    match v {
        _ if depth > 6 => false,
        Value::String(s) => !s.contains(['"', '\r', '\n']) && js::len(s) < 200,
        Value::Array(l) => l.iter().all(|x| safe(x, depth + 1)),
        Value::Object(m) => m.iter().all(|(k, x)| text(k) && safe(x, depth + 1)),
        _ => true,
    }
}
fn rule(v: &Value, kinds: &[Kinds]) -> Option<OwnRule> {
    let known = |k: &str| kinds.iter().any(|l| l.iter().any(|x| x.0 == k));
    // One that doesn't say it's on is off.
    let mut v = v.clone();
    if !v["on"].is_boolean() {
        v.as_object_mut()?.insert("on".to_string(), Value::Bool(false));
    }
    OwnRule::read(&v).filter(|r| r.conditions.iter().all(|c| known(&c.key)))
}

/// Whose settings a code from before codes said so has, when they tell.
fn guess_game(raw: &Value) -> Option<Game> {
    const ONE: [&str; 4] = ["Maps", "Warstaves", "Rune Daggers", "Thrusting One Hand Swords"];
    const TWO: [&str; 11] = ["Waystones", "Tablet", "Augment", "Omen", "Quarterstaves", "Crossbows", "Spears", "Flails", "Talismans", "Foci", "Bucklers"];
    let (c, w) = (&raw["presets"]["currency"], &raw["presets"]["weights"]);
    let from2 = c["from"].as_array().is_some_and(|l| l.len() == 4 && l.iter().zip(poe2::FROM).all(|(a, b)| a.as_f64() == Some(b)));
    let mut two = !c["divV"].is_null() || !c["exceptional"].is_null() || from2;
    let mut one = raw["v"].as_f64() == Some(1.0) || w["v"].as_f64().is_some_and(|v| v < 8.0);
    let mut sections: Vec<&str> = vec![];
    for k in ["bias", "cats", "rulers", "offBy", "catMode"] {
        sections.extend(c[k].as_object().into_iter().flat_map(|m| m.keys()).map(|s| s.as_str()));
    }
    sections.extend(raw["itemCats"].as_object().into_iter().flat_map(|m| m.values()).filter_map(Value::as_str));
    for id in sections {
        let Some(cat) = Cat::parse(id) else { continue };
        if id.ends_with('2') {
            two = true;
        } else if matches!(cat.kind(), Kind::Currency | Kind::Fragments | Kind::Cards | Kind::Gems) {
            one = true;
        }
    }
    let (d1, d2) = (default_mult(Game::Poe1), default_mult(Game::Poe2));
    let mut lean = 0;
    for k in Wk::ALL.iter().copied().filter(|k| d1[*k] != d2[*k]) {
        let v = w["mult"][k.as_str()].as_f64();
        lean += if v == Some(d2[k]) { 1 } else if v == Some(d1[k]) { -1 } else { 0 };
    }
    if lean >= 5 {
        two = true;
    } else if lean <= -5 && w["v"].as_f64().is_some_and(|v| v >= 11.0) {
        one = true;
    }
    let none = vec![];
    for r in raw["rules"].as_array().unwrap_or(&none) {
        for x in r["conditions"].as_array().unwrap_or(&none) {
            let key = x["key"].as_str().unwrap_or("");
            let has = |kinds: Kinds| kinds.iter().any(|k| k.0 == key);
            let class = |of: &[&str]| key == "Class" && x["values"].as_array().unwrap_or(&none).iter().any(|v| v.as_str().is_some_and(|v| of.contains(&v)));
            two |= (has(KINDS2) && !has(KINDS)) || class(&TWO);
            one |= (has(KINDS) && !has(KINDS2)) || class(&ONE);
        }
    }
    match (one, two) {
        (true, false) => Some(Game::Poe1),
        (false, true) => Some(Game::Poe2),
        _ => None,
    }
}

/// "3 changes, 1 own rule, 2 presets".
pub fn describe(s: &Shared) -> String {
    let presets = of(&s.presets);
    let on = |k: &str, p: &Value| match k {
        "look" | "clusterPrices" => false,
        "chancing" => p["on"] != true || p["div"].as_f64() != Some(2.0),
        _ => p["on"] == true,
    };
    let presets = presets.as_object().map_or(0, |m| m.iter().filter(|(k, p)| on(k, p)).count());
    let mut parts = vec![];
    for (n, one) in [(s.edits.len(), "change"), (s.rules.len(), "own rule"), (presets, "preset"), (s.locks.len(), "locked price tier")] {
        if n > 0 {
            parts.push(format!("{n} {one}{}", if n == 1 { "" } else { "s" }));
        }
    }
    if parts.is_empty() { "nothing".to_string() } else { parts.join(", ") }
}

// ---- pages ----

fn page_of_kind(k: Kind) -> Page {
    match k {
        Kind::Gold => Page::Currency,
        Kind::Special | Kind::Flasks => Page::Gear,
        k => Page::parse(k.as_str()).unwrap_or(Page::Loot),
    }
}
/// The page a key of the Loot settings belongs to: a section, a page or a recipe.
pub fn page_of_key(k: &str) -> Page {
    if k == "rcmig" || k.strip_prefix("rc").is_some_and(|r| RECIPES.iter().any(|x| x.id == r)) {
        return Page::Gear;
    }
    if k == "gold" || Cat::parse(k).is_some() {
        return page_of_kind(cats::kind_of_key(k));
    }
    match Kind::parse(k) {
        Some(Kind::Special | Kind::Flasks) | None => Page::Loot,
        Some(k) => page_of_kind(k),
    }
}
fn page_of_field(k: &str) -> Option<Page> {
    match k {
        "mapFrom" => Some(Page::Maps),
        "gold" => Some(Page::Currency),
        "sizeCut" | "chaseLook" | "notAvg" => Some(Page::Uniques),
        _ => None,
    }
}
fn skipped(k: &str) -> bool {
    matches!(k, "sizeOn" | "estLine" | "level" | "bossIn" | "review")
}
pub fn page_of_preset(k: &str) -> Option<Page> {
    match k {
        "currency" => None,
        "clusterPrices" => Some(Page::Jewels),
        "gear" | "weights" | "lowTiers" | "hideGear" | "weapons" | "chaosRecipe" | "sixSockets" | "msBoots" | "hideRgb" | "vendorQuality" | "hideFlasks" => Some(Page::Gear),
        _ => Some(Page::Presets),
    }
}

/// An item's section, for the page its own settings are on.
pub type CatOf<'a> = &'a dyn Fn(&str) -> Option<String>;

fn fields(v: Value) -> Map<String, Value> {
    match v {
        Value::Object(m) => m,
        _ => Map::new(),
    }
}
/// Prices in today's units, so two sets can be mixed.
fn in_units(cx: &Ctx, c: &Currency, level: usize) -> Map<String, Value> {
    let mut c = c.clone();
    if cx.poe2() && c.div_v.is_none() && c.from == poe2::FROM {
        c.div_v = Some(2);
    } else if cx.poe2() {
        c.div_reset();
    }
    c.slot_follows(cx, level);
    fields(of(&c))
}
/// `base` with these pages taken from `from`. `level`: the strictness in use.
pub fn merge(cx: &Ctx, base: &Presets, from: &Presets, pages: &[Page], cat_of: CatOf, level: usize) -> Presets {
    let (b, f) = (fields(of(base)), fields(of(from)));
    let mut out = Map::new();
    for k in keys(&b, &f) {
        let Some(page) = page_of_preset(k) else { continue };
        let src = if pages.contains(&page) { &f } else { &b };
        if let Some(v) = src.get(k) {
            out.insert(k.clone(), v.clone());
        }
    }
    let (b, f) = (in_units(cx, &base.currency, level), in_units(cx, &from.currency, level));
    let none = Map::new();
    let mut c = Map::new();
    for k in keys(&b, &f).filter(|k| !skipped(k)) {
        let (bv, fv) = (b.get(k), f.get(k));
        let (bm, fm) = (bv.and_then(Value::as_object), fv.and_then(Value::as_object));
        let page = page_of_field(k);
        if k != "items" && (page.is_some() || matches!(k.as_str(), "steps" | "faint") || (bm.is_none() && fm.is_none())) {
            if let Some(v) = if pages.contains(&page.unwrap_or(Page::Loot)) { fv } else { bv } {
                c.insert(k.clone(), v.clone());
            }
            continue;
        }
        let (bm, fm) = (bm.unwrap_or(&none), fm.unwrap_or(&none));
        let mut m = Map::new();
        if k == "items" {
            for (src, theirs) in [(bm, false), (fm, true)] {
                for (n, e) in src {
                    if pages.contains(&page_of_key(&cat_of(n).unwrap_or_default())) == theirs {
                        m.insert(n.clone(), e.clone());
                    }
                }
            }
        } else {
            for key in keys(bm, fm) {
                let src = if pages.contains(&page_of_key(key)) { fm } else { bm };
                if let Some(v) = src.get(key) {
                    m.insert(key.clone(), v.clone());
                }
            }
        }
        c.insert(k.clone(), Value::Object(m));
    }
    if let Some(r) = b.get("review") {
        c.insert("review".to_string(), r.clone());
    }
    out.insert("currency".to_string(), Value::Object(c));
    Presets::read(&Value::Object(out), cx.game, true)
}

/// How much on each page differs from the defaults. `changes`: your rule changes.
pub fn counts(p: &Presets, game: Game, cat_of: CatOf, changes: usize) -> Vec<(Page, usize)> {
    let mut out: Vec<(Page, usize)> = Page::ALL.iter().map(|p| (*p, 0)).collect();
    let mut add = |p: Page| out[p as usize].1 += 1;
    let (p, d) = (of(p), of(&Presets::read(&Value::Null, game, false)));
    for (k, v) in p.as_object().into_iter().flatten() {
        if let Some(page) = page_of_preset(k)
            && !same_or_none(Some(v), d.get(k.as_str()))
        {
            add(page);
        }
    }
    let d = &d["currency"];
    for (k, v) in p["currency"].as_object().into_iter().flatten() {
        if skipped(k) || k == "divV" {
            continue;
        }
        let page = page_of_field(k);
        match v.as_object() {
            Some(m) if k == "items" => {
                for n in m.keys() {
                    add(page_of_key(&cat_of(n).unwrap_or_default()));
                }
            }
            Some(m) if page.is_none() && k != "steps" && k != "faint" => {
                for (key, v) in m {
                    if !same_or_none(Some(v), d[k.as_str()].get(key.as_str())) {
                        add(page_of_key(key));
                    }
                }
            }
            _ => {
                if !same_or_none(Some(v), d.get(k.as_str())) {
                    add(page.unwrap_or(Page::Loot));
                }
            }
        }
    }
    out[Page::Changes as usize].1 = changes;
    out
}
