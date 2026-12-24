//! Which stash tabs are read, per league. Ported from
//! main/src/woke/personal/{stash-parse,tab-choice}.ts.
use super::items::{STASH_FIELDS, jn, re, s, stash_item};
use crate::files::{read_strict, write};
use crate::json::{parse, text, there};
use crate::spread;
use serde::de::{IgnoredAny, MapAccess, Visitor};
use serde::{Deserialize, Deserializer};
use serde_json::value::RawValue;
use serde_json::{Map, Value, json};
use std::path::PathBuf;
use std::sync::Mutex;
use woke_core::js::trim;

re!(REMOVE_ONLY, r"(?i-u:\(Remove-only\))");
re!(PRICED, r"^\s*(\$|(?i-u:~price)([^0-9A-Za-z_]|$)|(?i-u:~b/o)([^0-9A-Za-z_]|$))");

pub const TEMPLATES: [&str; 3] = ["reasonable", "currency", "league"];

/// Refused by the site: its words, and its code (6: not signed in).
pub struct Refused {
    pub text: String,
    pub code: Option<f64>,
}

const NOT_STASH: &str = "pathofexile.com sent something that isn't stash data.";

fn reply(body: &str) -> Result<Value, Refused> {
    let not = || Refused { text: NOT_STASH.into(), code: None };
    let json = parse(body.as_bytes()).map_err(|_| not())?;
    let e = &json["error"];
    if e.is_object() || e.is_array() {
        let text = Some(s(&e["message"])).filter(|m| !m.is_empty()).unwrap_or("pathofexile.com refused the read.");
        return Err(Refused { text: text.into(), code: e["code"].as_f64() });
    }
    // PHP's empty object is an empty list.
    if json.is_object() || json.is_array() { Ok(json) } else { Err(not()) }
}

fn colour(tab: &Value) -> Value {
    let c = |k: &str| tab["colour"][k].as_f64().map(|v| v.clamp(0., 255.) as u8);
    match (c("r"), c("g"), c("b")) {
        (Some(r), Some(g), Some(b)) => format!("#{r:02x}{g:02x}{b:02x}").into(),
        _ => Value::Null,
    }
}

pub fn parse_tabs(list: &Value) -> Vec<Value> {
    let one = |t: &Value| {
        let index = t["i"].as_f64()?;
        let or = |k: &str, other: String| Some(s(&t[k]).to_string()).filter(|v| !v.is_empty()).unwrap_or(other);
        let shown = |n: f64| woke_net::js::num(n);
        Some(json!({
            "id": or("id", format!("i{}", shown(index))), "index": jn(index), "name": or("n", format!("Tab {}", shown(index + 1.))),
            "type": s(&t["type"]), "colour": colour(t), "hidden": t["hidden"] == json!(true),
        }))
    };
    list.as_array().into_iter().flatten().filter_map(one).collect()
}

fn items_of(v: &Value) -> Vec<Value> {
    v.as_array().into_iter().flatten().filter_map(stash_item).collect()
}

/// Only what `stash_item` looks at: a reply says five times more of an item.
struct Slim(Value);
impl<'de> Deserialize<'de> for Slim {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct Object;
        impl<'de> Visitor<'de> for Object {
            type Value = Slim;
            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str("an item")
            }
            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Slim, A::Error> {
                let mut out = Map::new();
                while let Some(key) = map.next_key::<String>()? {
                    if STASH_FIELDS.contains(&&*key) {
                        out.insert(key, map.next_value()?);
                    } else {
                        map.next_value::<IgnoredAny>()?;
                    }
                }
                Ok(Slim(Value::Object(out)))
            }
        }
        d.deserialize_map(Object)
    }
}

/// The tab list, when the reply has one, and the items as a JSON list.
pub fn parse_stash(body: &str) -> Result<(Option<Vec<Value>>, String), Refused> {
    #[derive(Deserialize)]
    struct Parts<'a> {
        #[serde(borrow, default)]
        error: Option<&'a RawValue>,
        #[serde(borrow, default, deserialize_with = "there")]
        tabs: Option<&'a RawValue>,
        #[serde(borrow)]
        items: Vec<&'a RawValue>,
    }
    // A tab can hold thousands: a few threads take them apart.
    if body.trim_start().starts_with('{')
        && let Ok(Parts { error: None, tabs, items }) = serde_json::from_str(body)
    {
        let whole = |r: &RawValue| parse(r.get().as_bytes()).unwrap_or_default();
        let one = |r: &&RawValue| {
            let item = serde_json::from_str::<Slim>(r.get()).map_or_else(|_| whole(r), |s| s.0);
            stash_item(&item).map(|i| text(&i))
        };
        let items: Vec<String> = spread(&items, 300, one).into_iter().flatten().collect();
        return Ok((tabs.map(|t| parse_tabs(&whole(t))), format!("[{}]", items.join(","))));
    }
    let json = reply(body)?;
    Ok((json.get("tabs").map(parse_tabs), text(&items_of(&json["items"]))))
}

/// A map tab, through /api/stash: a section per tier, unique and special map,
/// with how many it holds; a section's own reply has its items.
pub fn parse_api(body: &str) -> Result<(Vec<Value>, Vec<Value>), Refused> {
    let json = reply(body)?;
    let stash = &json["stash"];
    if !stash.is_object() {
        return Err(Refused { text: NOT_STASH.into(), code: None });
    }
    let section = |c: &Value| {
        let id = Some(s(&c["id"])).filter(|id| !id.is_empty())?;
        let map = &c["metadata"]["map"];
        let count = c["metadata"]["items"].as_f64().unwrap_or(0.).max(0.);
        Some(json!({ "id": id, "section": s(&map["section"]), "name": super::items::clean(s(&map["name"])), "count": jn(count) }))
    };
    Ok((stash["children"].as_array().into_iter().flatten().filter_map(section).collect(), items_of(&stash["items"])))
}

/// The id a map tab has there: the start of the one it is listed by.
pub fn api_id(id: &str) -> Option<String> {
    id.get(..10).filter(|i| i.bytes().all(|b| b.is_ascii_hexdigit())).map(str::to_ascii_lowercase)
}

pub fn is_remove_only(tab: &Value) -> bool {
    REMOVE_ONLY.is_match(s(&tab["name"]))
}

fn is_plain(tab: &Value) -> bool {
    matches!(s(&tab["type"]), "NormalStash" | "PremiumStash" | "QuadStash")
}

/// Listed, but the site sends none of its items.
fn unreadable(tab: &Value) -> bool {
    s(&tab["type"]) == "UniqueStash"
}

pub fn fits(template: &str, tab: &Value) -> bool {
    if is_remove_only(tab) || unreadable(tab) {
        return false;
    }
    let folder = s(&tab["type"]) == "Folder";
    match template {
        "league" => !folder,
        "currency" => s(&tab["type"]) == "CurrencyStash",
        _ => !is_plain(tab) && !folder || is_plain(tab) && PRICED.is_match(s(&tab["name"])),
    }
}

/// The tabs to read, in their order.
pub fn chosen<'a>(choice: &Value, tabs: &'a [Value]) -> Vec<&'a Value> {
    let template = s(&choice["template"]);
    let ids: Vec<&str> = choice["ids"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
    let fit = |t: &&Value| if template == "custom" { ids.contains(&s(&t["id"])) && !is_remove_only(t) && !unreadable(t) } else { fits(template, t) };
    tabs.iter().filter(fit).collect()
}

pub fn is_template(t: &Value) -> bool {
    t.as_str().is_some_and(|t| t == "custom" || TEMPLATES.contains(&t))
}

pub fn strings(v: &Value) -> Vec<Value> {
    v.as_array().into_iter().flatten().filter(|x| x.is_string()).cloned().collect()
}

fn clean_choice(c: &Value) -> Value {
    if !is_template(&c["template"]) {
        return Value::Null;
    }
    let mut out = json!({ "template": c["template"], "ids": strings(&c["ids"]) });
    if c["set"].is_string() {
        out["set"] = c["set"].clone();
    }
    out
}

fn clean(league: Option<&Value>) -> Value {
    let league = league.unwrap_or(&Value::Null);
    let set = |v: &Value| Some(json!({ "name": trim(v["name"].as_str()?), "ids": strings(&v["ids"]) })).filter(|v| v["name"] != json!(""));
    let sets: Vec<Value> = league["sets"].as_array().into_iter().flatten().filter_map(set).collect();
    json!({ "choice": clean_choice(&league["choice"]), "sets": sets })
}

/// What is chosen, and the sets the player saved: one file for every league.
pub struct Choices {
    file: PathBuf,
    writing: Mutex<()>,
}

impl Choices {
    pub fn new(file: PathBuf) -> Self {
        Choices { file, writing: Mutex::default() }
    }

    pub fn read(&self, league: &str) -> Value {
        let store = std::fs::read(&self.file).ok().and_then(|b| parse(&b).ok()).unwrap_or_default();
        clean(store.get(league))
    }

    fn update(&self, league: &str, change: impl FnOnce(Value) -> Value) -> Result<Value, String> {
        let _one = self.writing.lock().unwrap();
        let mut store = match read_strict(&self.file)? {
            Some(Value::Object(m)) => m,
            _ => Map::new(),
        };
        let out = change(clean(store.get(league)));
        store.insert(league.into(), out.clone());
        write(&self.file, &text(&Value::Object(store)))?;
        Ok(out)
    }

    pub fn choose(&self, league: &str, choice: &Value) -> Result<Value, String> {
        self.update(league, |t| json!({ "choice": clean_choice(choice), "sets": t["sets"] }))
    }

    /// Saves a set and reads it from now on. `at`: puts a deleted one back in
    /// its place, and leaves the choice alone.
    pub fn save_set(&self, league: &str, name: &str, ids: Vec<Value>, at: Option<f64>) -> Result<Value, String> {
        // JavaScript counts 40 halves of UTF-16.
        let name = String::from_utf16_lossy(&trim(name).encode_utf16().take(40).collect::<Vec<_>>());
        if name.is_empty() {
            return Ok(self.read(league));
        }
        self.update(league, |mut t| {
            let mut sets: Vec<Value> = t["sets"].as_array().into_iter().flatten().filter(|s| s["name"] != json!(name)).cloned().collect();
            let set = json!({ "name": name, "ids": ids });
            match at {
                None => {
                    sets.push(set);
                    json!({ "sets": sets, "choice": { "template": "custom", "ids": ids, "set": name } })
                }
                Some(at) => {
                    sets.insert(at.floor().clamp(0., sets.len() as f64) as usize, set);
                    json!({ "sets": sets, "choice": t["choice"].take() })
                }
            }
        })
    }

    pub fn delete_set(&self, league: &str, name: &str) -> Result<Value, String> {
        self.update(league, |mut t| {
            let sets: Vec<Value> = t["sets"].as_array().into_iter().flatten().filter(|s| s["name"] != json!(name)).cloned().collect();
            let mut choice = t["choice"].take();
            if choice["set"] == json!(name) {
                choice = json!({ "template": "custom", "ids": choice["ids"] });
            }
            json!({ "sets": sets, "choice": choice })
        })
    }
}
