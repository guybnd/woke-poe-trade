//! The character you play: gear, gems and passive tree, three calls a read.
//! Ported from main/src/woke/personal/{character-sync,worn-items}.ts.
use super::items::{clean, clean_mod, jn, property, query, s, socket_colour, worn};
use super::run::{AppRun, Shared};
use super::{Reader, Reply, SITE, is_signed_out};
use crate::files::write;
use crate::game::Game;
use crate::json::{lined, parse};
use serde_json::{Map, Value, json};
use std::path::PathBuf;
use std::sync::{Arc, Condvar, Mutex};
use std::time::SystemTime;
use woke_core::js::number;
use woke_net::http::Request;
use woke_base::sync::{Anyway, on_panic};

/// 2 reads 3.30's mods, 3 keeps jewels' radius. An older read is read again
/// from the replies saved beside it.
const VERSION: i64 = 3;
const AUTO_MS: f64 = 5. * 60_000.;
const MANUAL_MS: f64 = 30_000.;
const MAX_WAIT_MS: f64 = 10_000.;
const SIGNED_OUT: &str = "Signed out of pathofexile.com.";
const SLOW: &str = "pathofexile.com asked to slow down; reading again later.";

fn slot(raw: &Value) -> Option<String> {
    Some(match s(&raw["inventoryId"]) {
        "Flask" => format!("Flask {}", woke_net::js::num(raw["x"].as_f64().filter(|x| *x >= 0. && *x < 5.)? + 1.)),
        "Helm" => "Helmet".into(),
        "BodyArmour" => "Body Armour".into(),
        "Ring" => "Ring 1".into(),
        "Ring2" => "Ring 2".into(),
        "Ring3" => "Ring 3".into(),
        "Weapon" => "Weapon 1".into(),
        "Offhand" => "Weapon 2".into(),
        "Weapon2" => "Weapon 1 Swap".into(),
        "Offhand2" => "Weapon 2 Swap".into(),
        same @ ("Gloves" | "Boots" | "Belt" | "Amulet") => same.into(),
        _ => return None,
    })
}

/// Linked groups of gems in one item, in socket order.
fn gem_groups(slot: &str, raw: &Value) -> Vec<Value> {
    let mut groups: Vec<(f64, Vec<Value>)> = vec![];
    // Abyss jewels sit in sockets too.
    for g in raw["socketedItems"].as_array().into_iter().flatten().filter(|g| g["frameType"].as_f64() == Some(4.)) {
        let at = g["socket"].as_f64().filter(|n| *n >= 0. && n.fract() == 0.);
        let socket = at.map_or(&Value::Null, |n| &raw["sockets"][n as usize]);
        let name = Some(s(&g["baseType"])).filter(|b| !b.is_empty()).unwrap_or(s(&g["typeLine"]));
        let gem = json!({
            "name": clean(&clean_mod(name)), "level": property(g, "Level").map(jn), "quality": property(g, "Quality").map(jn),
            "support": g["support"] == json!(true), "colour": socket_colour(socket),
        });
        let group = socket["group"].as_f64().unwrap_or(0.);
        match groups.iter_mut().find(|(k, _)| *k == group) {
            Some((_, gems)) => gems.push(gem),
            None => groups.push((group, vec![gem])),
        }
    }
    groups.sort_by(|a, b| a.0.total_cmp(&b.0));
    groups.into_iter().map(|(_, gems)| json!({ "slot": slot, "gems": gems })).collect()
}

/// Gear and gems.
fn read_items(body: &str) -> Option<(Value, Value)> {
    let json = parse(body.as_bytes()).ok()?;
    let (mut gear, mut gems) = (vec![], vec![]);
    for raw in json["items"].as_array()? {
        if let Some(slot) = slot(raw) {
            gems.extend(gem_groups(&slot, raw));
            gear.push(json!({ "slot": slot, "item": worn(raw) }));
        }
    }
    Some((gear.into(), gems.into()))
}

/// A whole number, or one in a text.
fn whole(v: &Value) -> Option<f64> {
    v.as_str().map(number).or_else(|| v.as_f64()).filter(|n| n.is_finite() && n.fract() == 0.)
}

fn node_ids(v: &Value) -> Vec<Value> {
    let mut seen = std::collections::HashSet::new();
    v.as_array().into_iter().flatten().filter_map(whole).filter(|n| seen.insert((n + 0.).to_bits())).map(jn).collect()
}

/// { "node": effect }, or in older replies one number with both in it.
fn masteries(v: &Value) -> Value {
    let mut out: Vec<(i64, f64)> = vec![];
    let mut put = |node: i64, effect: f64| match out.iter_mut().find(|(n, _)| *n == node) {
        Some(o) => o.1 = effect,
        None => out.push((node, effect)),
    };
    match v {
        Value::Array(list) => list.iter().filter_map(whole).filter(|n| *n > 0.).for_each(|n| put(n as i64 & 0xffff, (n / 65536.).floor())),
        Value::Object(map) => {
            for (node, effect) in map {
                if let (Some(node), Some(effect)) = (Some(number(node)).filter(|n| n.fract() == 0.), whole(effect)) {
                    put(node as i64, effect);
                }
            }
        }
        _ => {}
    }
    // JavaScript keeps numbered keys in order.
    out.sort_by_key(|(n, _)| if *n < 0 { i64::MAX } else { *n });
    out.into_iter().map(|(n, e)| (n.to_string(), jn(e))).collect::<Map<_, _>>().into()
}

fn read_tree(body: &str) -> Option<Value> {
    let json = parse(body.as_bytes()).ok()?;
    json["hashes"].as_array()?;
    let jewels = json["items"].as_array().into_iter().flatten().filter(|j| j["x"].is_number());
    let mut out = json!({
        "nodes": node_ids(&json["hashes"]), "clusterNodes": node_ids(&json["hashes_ex"]), "masteries": masteries(&json["mastery_effects"]),
        "jewels": jewels.map(|j| json!({ "x": j["x"], "item": worn(j) })).collect::<Vec<_>>(),
    });
    for (key, from) in [("classId", "character"), ("ascendClassId", "ascendancy")] {
        if json[from].is_number() {
            out[key] = json[from].clone();
        }
    }
    Some(out)
}

/// Which character to read: the site's last played; else the one the game log
/// names; else your highest in the app's league, else in any.
fn pick(body: &str, hint: &str, league: Option<&str>) -> Option<Value> {
    let json = parse(body.as_bytes()).ok()?;
    let all = if json.is_array() { &json } else { &json["characters"] };
    let list: Vec<&Value> = all.as_array()?.iter().filter(|c| c["name"].is_string()).collect();
    let best = |league: Option<&str>| {
        let mut best: Option<&Value> = None;
        for c in list.iter().filter(|c| league.is_none() || c["league"].as_str() == league) {
            let level = |c: &Value| c["level"].as_f64().unwrap_or(0.);
            if best.is_none_or(|b| level(c) > level(b)) {
                best = Some(c);
            }
        }
        best
    };
    let named = || list.iter().find(|c| !hint.is_empty() && s(&c["name"]) == hint).copied();
    let active = list.iter().find(|c| c["lastActive"] == json!(true)).copied();
    active.or_else(named).or_else(|| league.and_then(|l| best(Some(l)))).or_else(|| best(None)).cloned()
}

/// A character's name as a file's.
fn file_safe(name: &str) -> String {
    let ok = |u: u16| char::from_u32(u.into()).filter(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-')).unwrap_or('_');
    let out: String = name.encode_utf16().take(64).map(ok).collect();
    if out.is_empty() { "_".into() } else { out }
}

#[derive(Default)]
struct State {
    snapshot: Option<Value>,
    loaded: bool,
    error: Option<String>,
    running: bool,
    /// The last run's answer, for whoever asked during it.
    answer: Value,
    hint: String,
    auto: bool,
}

pub struct Character {
    dir: PathBuf,
    limiter: Shared,
    last_try: Arc<Mutex<f64>>,
    state: Mutex<State>,
    done: Condvar,
}

impl Character {
    pub fn new(dir: PathBuf, game: Game, run: &AppRun) -> Self {
        Character { dir, limiter: run.character.clone(), last_try: run.times(game).character.clone(), state: Mutex::default(), done: Condvar::new() }
    }

    /// The character in play, and whether entering an area reads it.
    pub fn told(&self, hint: Option<&str>, auto: Option<bool>) {
        let mut st = self.state.lock().anyway();
        if let Some(h) = hint {
            st.hint = h.into();
        }
        st.auto = auto.unwrap_or(st.auto);
    }

    pub fn auto(&self) -> bool {
        self.state.lock().anyway().auto
    }

    /// The last read, from the file.
    fn load(&self) -> Option<Value> {
        let v = parse(&std::fs::read(self.dir.join("current.json")).ok()?).ok()?;
        let ok = v["account"].is_string() && v["character"]["name"].is_string() && v["gear"].is_array() && v["gems"].is_array() && v["tree"]["nodes"].is_array();
        match v["version"].as_f64().filter(|_| ok)? {
            3. => Some(v),
            old @ (1. | 2.) => {
                let again = self.again(&v);
                if let Some(again) = &again {
                    let _ = self.save(again);
                }
                // A version 2 read is whole, only without jewel radii.
                again.or_else(|| Some(v).filter(|_| old == 2.))
            }
            _ => None,
        }
    }

    /// Read from the replies beside it, only when they are that read's.
    fn again(&self, v: &Value) -> Option<Value> {
        let reply = |kind: &str| {
            let file = self.dir.join(format!("last-{kind}-reply.json"));
            let at = std::fs::metadata(&file).ok()?.modified().ok()?.duration_since(SystemTime::UNIX_EPOCH).ok()?.as_secs_f64() * 1000.;
            if at > v["readAt"].as_f64()? + 1000. { return None }
            Some(String::from_utf8_lossy(&std::fs::read(file).ok()?).into_owned())
        };
        let (items, passives) = (reply("items")?, reply("passives")?);
        let named = &parse(items.as_bytes()).ok()?["character"]["name"];
        if named.is_string() && *named != v["character"]["name"] {
            return None;
        }
        let ((gear, gems), tree) = (read_items(&items)?, read_tree(&passives)?);
        let mut out = v.clone();
        for (k, new) in [("version", json!(VERSION)), ("gear", gear), ("gems", gems), ("tree", tree)] {
            out[k] = new;
        }
        Some(out)
    }

    fn save(&self, v: &Value) -> Result<(), String> {
        let data = lined(v, " ");
        write(&self.dir.join("characters").join(format!("{}.json", file_safe(s(&v["character"]["name"])))), &data)?;
        write(&self.dir.join("current.json"), &data)
    }

    pub fn status(&self, r: &Reader) -> Value {
        let account = r.account();
        let mut st = self.state.lock().anyway();
        if !st.loaded {
            st.loaded = true;
            st.snapshot = self.load();
        }
        let last_try = *self.last_try.lock().anyway();
        // A read of another account isn't yours.
        let mine = |v: &&Value| account.as_ref().is_some_and(|a| a.to_lowercase() == s(&v["account"]).to_lowercase());
        json!({
            "snapshot": st.snapshot.as_ref().filter(mine), "error": if account.is_some() { st.error.as_deref() } else { Some(SIGNED_OUT) },
            "pending": st.running, "auto": st.auto, "nextAutoAt": jn(if last_try != 0. { last_try + AUTO_MS } else { 0. }),
        })
    }

    /// `manual`: Read now, at most every 30 s. Else an area was entered: only
    /// when that is on, at most every 5 min.
    pub fn read(&self, r: &Reader, manual: bool) -> Value {
        let account = r.account();
        {
            let mut st = self.state.lock().anyway();
            if st.running {
                st = self.done.wait_while(st, |st| st.running).anyway();
                if st.answer.is_null() {
                    // That read broke off.
                    drop(st);
                    return self.status(r);
                }
                return st.answer.clone();
            }
            let gap = if manual { MANUAL_MS } else { AUTO_MS };
            let now = r.site.now();
            let mut last_try = self.last_try.lock().anyway();
            let wait = if *last_try != 0. { *last_try + gap - now } else { 0. };
            if account.is_none() || !manual && !st.auto || wait > 0. {
                drop((st, last_try));
                let mut out = self.status(r);
                if manual && account.is_some() {
                    // Too soon: said, but not kept as the read's error.
                    out["error"] = format!("Read just now; again in {} s.", (wait / 1000.).ceil()).into();
                }
                return out;
            }
            *last_try = now;
            st.running = true;
        }
        let ended = on_panic(|| {
            let mut st = self.state.lock().anyway();
            (st.running, st.error, st.answer) = (false, Some(super::BROKE.into()), Value::Null);
            drop(st);
            self.done.notify_all();
            r.site.event("character-sync", self.status(r));
        });
        r.site.event("character-sync", self.status(r));
        let error = self.run(r).err();
        if let Some(e) = &error
            && e != SIGNED_OUT
        {
            r.site.log(&format!("warn [character-sync] {e}"));
        }
        self.state.lock().anyway().error = error;
        // As today's: the answer is made while the read still counts as under way.
        let answer = self.status(r);
        {
            let mut st = self.state.lock().anyway();
            st.answer = answer.clone();
            st.running = false;
        }
        drop(ended);
        self.done.notify_all();
        r.site.event("character-sync", self.status(r));
        answer
    }

    fn run(&self, r: &Reader) -> Result<(), String> {
        let Some(account) = r.account() else { return Ok(()) };
        let window = |what: &str, q: &str| format!("/character-window/{what}?{q}");
        let list = self.get(r, window("get-characters", &query(&[("accountName", &account), ("realm", "pc")])))?.body;
        let hint = self.state.lock().anyway().hint.clone();
        let who = pick(&list, &hint, r.stash.league().as_deref()).ok_or("pathofexile.com didn't list your characters.")?;
        let name = s(&who["name"]);
        let q = query(&[("accountName", &account), ("character", name), ("realm", "pc")]);
        // The replies as they came, to read again after an update.
        let keep = |kind: &str, body: &str| drop(write(&self.dir.join(format!("last-{kind}-reply.json")), body));
        let items = self.get(r, window("get-items", &q))?.body;
        keep("items", &items);
        let (gear, gems) = read_items(&items).ok_or_else(|| format!("Couldn't read {name}'s gear."))?;
        let passives = self.get(r, window("get-passive-skills", &q))?.body;
        keep("passives", &passives);
        let tree = read_tree(&passives).ok_or_else(|| format!("Couldn't read {name}'s passive tree."))?;
        if !r.site.live() {
            return Ok(());
        }
        let level = Some(&who["level"]).filter(|l| l.is_number());
        let snapshot = json!({
            "version": VERSION, "account": account, "readAt": jn(r.site.now()),
            "character": { "name": name, "league": s(&who["league"]), "class": s(&who["class"]), "level": level },
            "gear": gear, "gems": gems, "tree": tree,
        });
        if let Err(e) = self.save(&snapshot) {
            r.site.log(&format!("warn [character-sync] couldn't save: {e}"));
        }
        self.state.lock().anyway().snapshot = Some(snapshot);
        Ok(())
    }

    fn get(&self, r: &Reader, path: String) -> Result<Reply, String> {
        let wait = self.limiter.lock().anyway().delay(r.site.now());
        if wait > MAX_WAIT_MS {
            return Err(SLOW.into());
        }
        r.site.sleep(wait);
        self.limiter.lock().anyway().record(r.site.now());
        let reply = r.site.send(Request::get(SITE, path))?;
        self.limiter.lock().anyway().update(reply.status, &reply.headers, r.site.now());
        if is_signed_out(&reply) {
            r.login_lost();
            return Err(SIGNED_OUT.into());
        }
        match reply.status {
            200 => Ok(reply),
            429 => Err(SLOW.into()),
            n => Err(format!("pathofexile.com answered {n}.")),
        }
    }
}
