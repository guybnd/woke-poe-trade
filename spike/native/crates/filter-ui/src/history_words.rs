//! The History in words (history-words.ts): each step as the values it moved,
//! and steps in a row that moved the same thing folded into one line.
use crate::always::{PAGES, page_label, section};
use serde_json::{Map, Value, json};
use std::collections::BTreeSet;
use woke_loot::cats::Cat;
use woke_loot::currency::STEP_NAMES;
use woke_loot::history::{Part, Step, describe, describe_patch, preset_name};
use woke_loot::js::{log2, round};
use woke_loot::json::{of, same, same_or_none};
use woke_loot::presets::Presets;
use woke_loot::style::Patch;
use woke_loot::tuning::Game;
use woke_loot::weight_settings::{Look, Wk};
use woke_net::js::locale;

/// The editor's tab a change was made on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum On { Loot, Equipment, Prices, Presets, Rules }
pub const TABS: [(On, &str, char); 5] = [(On::Loot, "Loot", '\u{f51e}'), (On::Equipment, "Equipment", '\u{f3ed}'), (On::Prices, "Prices", '\u{f201}'), (On::Presets, "Presets", '\u{f1de}'), (On::Rules, "Rules", '\u{f304}')];

#[derive(Debug, Clone, PartialEq)]
pub struct Change {
    pub tab: On,
    /// The same control every time it moves: steps in a row with the same keys fold.
    pub key: String,
    pub place: String,
    pub what: String,
    pub from: Option<String>,
    pub to: Option<String>,
    /// The line's place is an item.
    pub item: bool,
}
impl Change {
    fn new(tab: On, key: impl Into<String>, place: impl Into<String>, what: impl Into<String>) -> Change { Change { tab, key: key.into(), place: place.into(), what: what.into(), from: None, to: None, item: false } }
    fn moved(mut self, from: Option<String>, to: Option<String>) -> Change { (self.from, self.to) = (from, to); self }
    fn named(mut self) -> Change { self.item = true; self }
    pub fn words(&self) -> String {
        let to = |v: &Option<String>| v.clone().unwrap_or_else(|| "—".into());
        if self.from.is_none() && self.to.is_none() { return format!("{} · {}", self.place, self.what) }
        format!("{} · {} {} → {}", self.place, self.what, to(&self.from), to(&self.to))
    }
}

type V<'a> = Option<&'a Value>;
/// A field; None for none, null or not an object.
fn at<'a>(v: V<'a>, k: &str) -> V<'a> { v?.get(k).filter(|x| !x.is_null()) }
fn nth(v: V, i: usize) -> V { v?.get(i).filter(|x| !x.is_null()) }
fn keys(b: V, a: V) -> BTreeSet<String> { [b, a].into_iter().flatten().filter_map(Value::as_object).flat_map(|m| m.keys().cloned()).collect() }
fn differ(b: V, a: V) -> bool { !same_or_none(b, a) }
fn num(v: f64) -> String {
    let a = v.abs();
    let to = |by: f64| round(v * by) / by;
    locale(if a >= 100. { to(1.) } else if a >= 10. { to(10.) } else if a >= 1. { to(100.) } else { to(1000.) })
}
fn chaos(v: V) -> Option<String> { v?.as_f64().map(|n| format!("{}c", num(n))) }
fn plain(v: V) -> Option<String> {
    Some(match v? {
        Value::Number(n) => num(n.as_f64()?),
        Value::Bool(b) => if *b { "on" } else { "off" }.into(),
        Value::String(s) => s.clone(),
        v => v.to_string(),
    })
}
/// A score as the editor shows it: points, +10 for twice as much.
fn pts(v: V) -> Option<String> {
    let Some(n) = v?.as_f64() else { return plain(v) };
    if n <= 0. { return Some("never".into()) }
    let r = round(10. * log2(n));
    Some(format!("{}{r} pts", if r > 0. { "+" } else { "" }))
}
fn bias(v: V) -> Option<String> { Some(format!("{}%", v.and_then(Value::as_f64).map_or(100., round))) }
fn mult(v: V) -> Option<String> { Some(format!("{}%", v.and_then(Value::as_f64).map_or(100., |m| round(m * 100.)))) }
fn step(i: usize) -> String { STEP_NAMES.get(i).map_or_else(|| i.to_string(), |s| s.to_string()) }
fn step_of(v: V) -> Option<String> { Some(v.and_then(Value::as_f64).map_or_else(|| "price decides".into(), |n| step(n as usize))) }
fn cat(id: &str) -> String {
    if let Some(c) = Cat::ALL.iter().find(|c| c.as_str() == id) { return section(*c).0.into() }
    match id { "all" => "Every page".into(), "cards" => "Cards".into(), _ => PAGES.iter().find(|p| p.0.as_str() == id).map_or(id.into(), |p| page_label(p.0).into()) }
}
fn mode(v: V) -> Option<String> { Some(match v.and_then(Value::as_str) { None | Some("auto") => "By price estimate".into(), Some("off") => "Always hide".into(), Some("always") => "Always show".into(), Some(m) => m.into() }) }
fn names(v: V) -> Vec<String> { v.and_then(Value::as_array).into_iter().flatten().filter_map(|x| x.as_str().map(Into::into).or_else(|| plain(Some(x)))).collect() }
/// What a list gained and lost.
fn sets(b: V, a: V) -> (Vec<String>, Vec<String>) {
    let (b, a) = (names(b), names(a));
    (a.iter().filter(|x| !b.contains(x)).cloned().collect(), b.iter().filter(|x| !a.contains(x)).cloned().collect())
}
fn off_names(l: &[String]) -> String { if l.is_empty() { "none".into() } else { l.iter().map(|n| n.parse().map_or(n.clone(), step)).collect::<Vec<_>>().join(", ") } }
fn look(tab: On, key: impl Into<String>, place: impl Into<String>, b: V, a: V) -> Change {
    let none = json!({});
    let words = describe_patch(a.unwrap_or(&none), b.unwrap_or(&none));
    let has = a.and_then(Value::as_object).is_some_and(|m| !m.is_empty());
    Change::new(tab, key, place, if !has { "look back to default".into() } else if words.is_empty() { "look changed".into() } else { format!("look: {words}") })
}
/// "catMode" as "cat mode".
fn spaced(k: &str) -> String {
    let mut out = String::new();
    let mut low = false;
    for c in k.chars() {
        if c.is_ascii_uppercase() && low { out.push(' ') }
        low = c.is_ascii_lowercase();
        out.push(c.to_ascii_lowercase());
    }
    out
}
/// Any value with no words of its own, by its path.
fn leaves(tab: On, key: String, place: &str, b: V, a: V, path: &str, out: &mut Vec<Change>) {
    if !differ(b, a) { return }
    if [b, a].into_iter().flatten().any(Value::is_object) {
        for k in keys(b, a) { leaves(tab, format!("{key}.{k}"), place, at(b, &k), at(a, &k), &if path.is_empty() { spaced(&k) } else { format!("{path} › {}", spaced(&k)) }, out) }
        return;
    }
    let none = || Some("none".to_string());
    out.push(Change::new(tab, key, place, if path.is_empty() { "changed" } else { path }).moved(plain(b).or_else(none), plain(a).or_else(none)));
}
fn rest(tab: On, key: &str, place: &str, b: V, a: V, known: &[&str], out: &mut Vec<Change>) {
    for k in keys(b, a).iter().filter(|k| !known.contains(&k.as_str())) { leaves(tab, format!("{key}.{k}"), place, at(b, k), at(a, k), &spaced(k), out) }
}

fn item(name: &str, b: V, a: V, out: &mut Vec<Change>) {
    let c = |f: &str, what: &str| Change::new(On::Loot, format!("cur.items.{name}{}{f}", if f.is_empty() { "" } else { "." }), name, what).named();
    if a.is_none() { return out.push(c("", "back to its section")) }
    let get = |k: &str| (at(b, k), at(a, k));
    let mut put = |f: &str, what: &str, words: &dyn Fn(V) -> Option<String>| { let (b, a) = get(f); if differ(b, a) { out.push(c(f, what).moved(words(b), words(a))) } };
    put("step", "step", &step_of);
    put("price", "price", &|v| chaos(v).or(Some("poe.ninja".into())));
    put("mult", "price bias", &mult);
    put("supply", "always shows from stack", &|v| plain(v).or(Some("off".into())));
    let (b2, a2) = get("min");
    if differ(b2, a2) { out.push(c("min", if a2.is_some_and(|v| v != &json!(false)) { "Collecting (at least Normal)" } else { "Collecting off" })) }
    let (b2, a2) = get("look");
    if differ(b2, a2) { out.push(look(On::Loot, format!("cur.items.{name}.look"), name, b2, a2).named()) }
}
fn chase(v: V) -> Option<String> { let id = v.and_then(Value::as_str); Some(id.map_or("default", |id| crate::pages::chase_name(id).unwrap_or(id)).into()) }

fn currency(b: V, a: V, out: &mut Vec<Change>) {
    use On::Loot as L;
    let get = |k: &str| (at(b, k), at(a, k));
    let moved = |k: &str| { let (b, a) = get(k); differ(b, a) };
    let on = |v: V| v == Some(&json!(true));
    if moved("on") { out.push(Change::new(L, "cur.on", "Loot tab", if on(at(a, "on")) { "turned on" } else { "turned off" })) }
    if moved("line") { out.push(Change::new(L, "cur.line", "Main ruler", "Small starts").moved(chaos(at(b, "line")), chaos(at(a, "line")))) }
    let (fb, fa) = get("from");
    for i in 0..4 { if differ(nth(fb, i), nth(fa, i)) { out.push(Change::new(L, format!("cur.from.{i}"), "Main ruler", format!("{} starts", step(i + 2))).moved(chaos(nth(fb, i)), chaos(nth(fa, i)))) } }
    if moved("mult") {
        let w = |v: V| Some(v.and_then(Value::as_f64).map_or_else(|| "follows the filter".into(), |n| format!("×{}", num(n))));
        out.push(Change::new(L, "cur.mult", "Loot tab", "Strictness").moved(w(at(b, "mult")), w(at(a, "mult"))));
    }
    // One line for each section or page that moved in one of the maps.
    let each = |k: &str| { let (b, a) = get(k); keys(b, a).into_iter().filter(|c| differ(at(b, c), at(a, c))).map(|c| { let v = (at(b, &c), at(a, &c)); (c, v.0, v.1) }).collect::<Vec<_>>() };
    for (c, b, a) in each("bias") { out.push(Change::new(L, format!("cur.bias.{c}"), cat(&c), "price bias").moved(bias(b), bias(a))) }
    for (c, b, a) in each("catMode") { out.push(Change::new(L, format!("cur.mode.{c}"), cat(&c), "shows").moved(mode(b), mode(a))) }
    for (c, b, a) in each("rulers") {
        let (key, place) = (format!("cur.ruler.{c}"), format!("{} ruler", cat(&c)));
        match (b, a) {
            (_, None) => out.push(Change::new(L, key, place, "back to the main ruler")),
            (None, _) => out.push(Change::new(L, key, place, "own ruler, starting from the main one")),
            _ => for i in 0..5 { if differ(nth(b, i), nth(a, i)) { out.push(Change::new(L, format!("{key}.{i}"), place.clone(), step(i + 1)).moved(chaos(nth(b, i)), chaos(nth(a, i)))) } },
        }
    }
    for (p, b, a) in each("offBy") {
        let (added, removed) = sets(b, a);
        let c = |what: String| Change::new(L, format!("cur.off.{p}"), format!("{} steps", cat(&p)), what);
        out.push(if a.is_none() { c("back to the row above".into()) } else if !added.is_empty() && removed.is_empty() { c(format!("{} turned off", off_names(&added))) }
            else if !removed.is_empty() && added.is_empty() { c(format!("{} turned on", off_names(&removed))) } else { c("off".into()).moved(Some(off_names(&names(b))), Some(off_names(&names(a)))) });
    }
    for (n, b, a) in each("items") { item(&n, b, a, out) }
    for (s, b, a) in each("steps") { out.push(look(L, format!("cur.steplook.{s}"), format!("{} step", s.parse().map_or(s.clone(), step)), b, a)) }
    for (c, b, a) in each("cats") { out.push(look(L, format!("cur.catlook.{c}"), cat(&c), b, a)) }
    let (fb, fa) = get("faint");
    if fb.is_some() && fa.is_some() && differ(at(fb, "on"), at(fa, "on")) { out.push(Change::new(L, "cur.faint.on", "Faint step", if on(at(fa, "on")) { "turned on" } else { "turned off" })) }
    if let (Some(x), Some(y)) = (at(fb, "until").and_then(Value::as_f64), at(fa, "until").and_then(Value::as_f64)) && x != y { out.push(Change::new(L, "cur.faint.until", "Faint step", "shows below Strictness").moved(Some(format!("×{}", num(x))), Some(format!("×{}", num(y))))) }
    if moved("mapFrom") { out.push(Change::new(L, "cur.mapFrom", "Maps", "normal maps shown from tier").moved(plain(at(b, "mapFrom")), plain(at(a, "mapFrom")))) }
    let (gb, ga) = get("gold");
    for i in 0..5 { if differ(nth(gb, i), nth(ga, i)) { out.push(Change::new(L, format!("cur.gold.{i}"), "Gold ruler", format!("{} from pile", step(i + 1))).moved(plain(nth(gb, i)), plain(nth(ga, i)))) } }
    let mut choice = |k: &str, place: &str, what: &str, w: &dyn Fn(V) -> Option<String>| if moved(k) { out.push(Change::new(L, format!("cur.{k}"), place, what).moved(w(at(b, k)), w(at(a, k)))) };
    choice("mapLook", "Special maps", "style", &|v| Some(match v.and_then(Value::as_str) { Some("dark") => "Dark card", Some("edge") => "White card", _ => "Tinted card" }.into()));
    choice("palette", "All loot", "palette", &|v| Some(if v.and_then(Value::as_str) == Some("vivid") { "Colourful" } else { "Classic" }.into()));
    choice("chaseLook", "Chase uniques", "look", &chase);
    choice("sizeCut", "Uniques", "size cut", &|v| Some(match v.and_then(Value::as_str) { Some("on") => "On", Some("off") => "Off", _ => "Auto" }.into()));
    for (k, into, out_of) in [("notAvg", "left out of its base's average", "counted in its base's average again"), ("bossIn", "a boss drop counted in its base’s average", "a boss drop left out of its base’s average again")] {
        let (added, removed) = sets(at(b, k), at(a, k));
        for (l, what) in [(added, into), (removed, out_of)] { for n in l { out.push(Change::new(L, format!("cur.{k}.{n}"), n, what).named()) } }
    }
    if moved("review") {
        let w = |v: V| Some(match v { Some(Value::String(s)) if s == "drops" => "Review drops only", Some(Value::Bool(true)) => "Review first", _ => "Automatic" }.to_string());
        out.push(Change::new(On::Prices, "cur.review", "Prices", "price moves").moved(w(at(b, "review")), w(at(a, "review"))));
    }
    const KNOWN: [&str; 24] = ["on", "line", "from", "mult", "bias", "catMode", "rulers", "offBy", "items", "steps", "cats", "faint", "mapFrom", "gold", "chaseLook", "mapLook", "palette", "notAvg", "bossIn", "sizeCut", "sizeOn", "slotV", "estLine", "level"];
    rest(L, "cur", "Loot tab", b, a, &[&KNOWN[..], &["review"]].concat(), out);
}
fn row(k: &str) -> String { Wk::ALL.iter().find(|w| w.as_str() == k).map_or(k.into(), |w| w.label().into()) }
fn weights(b: V, a: V, out: &mut Vec<Change>) {
    const W: &str = "Rare gear";
    use On::Equipment as E;
    let get = |k: &str| (at(b, k), at(a, k));
    let on = |v: V| v == Some(&json!(true));
    if differ(at(b, "on"), at(a, "on")) { out.push(Change::new(E, "w.on", W, if on(at(a, "on")) { "scoring turned on" } else { "scoring turned off" })) }
    for (k, place, what) in [("need", W, "Gear line (at Strict)"), ("flaskLine", "Flasks", "score needed to show")] { let (b, a) = get(k); if differ(b, a) { out.push(Change::new(E, format!("w.{k}"), place, what).moved(pts(b), pts(a))) } }
    let (lb, la) = get("loud");
    for (i, n) in ["Normal", "Big", "Beam"].iter().enumerate() { if differ(nth(lb, i), nth(la, i)) { out.push(Change::new(E, format!("w.loud.{i}"), W, format!("{n} from score")).moved(pts(nth(lb, i)), pts(nth(la, i)))) } }
    let (mb, ma) = get("mult");
    for k in keys(mb, ma) { let (b, a) = (at(mb, &k), at(ma, &k)); if differ(b, a) { out.push(Change::new(E, format!("w.mult.{k}"), W, format!("{} weight", row(&k))).moved(pts(b), pts(a))) } }
    let (added, removed) = sets(at(b, "always"), at(a, "always"));
    for (l, what) in [(added, "always shows"), (removed, "goes by score again")] { for k in l { out.push(Change::new(E, format!("w.always.{k}"), W, format!("{} {what}", row(&k)))) } }
    let (lb, la) = get("look");
    for (k, n) in [("border", "border"), ("bg", "background"), ("text", "text colour")] {
        let first = |v: V| Some(nth(v, 0).and_then(Value::as_str).map_or("none".into(), |k| format!("{} first", Look::ALL.iter().find(|l| l.as_str() == k).map_or(k, |l| l.label()))));
        if differ(at(lb, k), at(la, k)) { out.push(Change::new(E, format!("w.look.{k}"), format!("{W} {n}"), "order").moved(first(at(lb, k)), first(at(la, k)))) }
    }
    let (rb, ra) = get("ranks");
    for n in keys(rb, ra) {
        let r = |v: V| Some(v.and_then(Value::as_str).map_or("filter's rank".into(), row));
        if differ(at(rb, &n), at(ra, &n)) { out.push(Change::new(E, format!("w.rank.{n}"), n.clone(), "rank").moved(r(at(rb, &n)), r(at(ra, &n))).named()) }
    }
    rest(E, "w", W, b, a, &["on", "need", "flaskLine", "loud", "mult", "always", "look", "ranks"], out);
}
fn gear(b: V, a: V, out: &mut Vec<Change>) {
    const G: &str = "Gear table";
    use On::Equipment as E;
    let lane = |k: &str| match k { "build" => "Build", "exotic" => "Exotic", "r1" => "Rank 1", "r2" => "Rank 2", "r3" => "Rank 3", "any" => "Any base", "none" => "no rank", "never" => "Never", k => k }.to_string();
    let on = |v: V| v == Some(&json!(true));
    if differ(at(b, "on"), at(a, "on")) { out.push(Change::new(E, "g.on", G, if on(at(a, "on")) { "turned on" } else { "turned off" })) }
    let (sb, sa) = (at(b, "show"), at(a, "show"));
    for k in keys(sb, sa) { for r in ["magic", "rare"] { let (b, a) = (at(at(sb, &k), r), at(at(sa, &k), r)); if differ(b, a) { out.push(Change::new(E, format!("g.show.{k}.{r}"), format!("{G} · {}", lane(&k)), r).moved(plain(b), plain(a))) } } }
    let (mb, ma) = (at(b, "moves"), at(a, "moves"));
    for n in keys(mb, ma) {
        let l = |v: V| Some(v.and_then(Value::as_str).map_or("filter's rank".into(), lane));
        if differ(at(mb, &n), at(ma, &n)) { out.push(Change::new(E, format!("g.move.{n}"), n.clone(), "rank").moved(l(at(mb, &n)), l(at(ma, &n))).named()) }
    }
    let (lb, la) = (at(b, "look"), at(a, "look"));
    for k in ["magic", "rare", "quality"] { if differ(at(lb, k), at(la, k)) { out.push(look(E, format!("g.look.{k}"), format!("{G} · {}", if k == "quality" { "over-quality mark" } else { k }), at(lb, k), at(la, k))) } }
    if differ(at(lb, "rarityText"), at(la, "rarityText")) { out.push(Change::new(E, "g.look.rarityText", G, if on(at(la, "rarityText")) { "rarity colour text on" } else { "rarity colour text off" })) }
    rest(E, "g", G, b, a, &["on", "show", "moves", "look"], out);
}
fn presets(b: V, a: V, game: Game, out: &mut Vec<Change>) {
    let defaults = of(&Presets::read(&Value::Null, game, false));
    for k in keys(b, a) {
        let (was, now) = (at(b, &k).or(at(Some(&defaults), &k)), at(a, &k).or(at(Some(&defaults), &k)));
        if !differ(was, now) { continue }
        match k.as_str() {
            "currency" => currency(was, now, out),
            "weights" => weights(was, now, out),
            "gear" => gear(was, now, out),
            k => {
                let mut name = preset_name(k).to_string();
                if let Some(c) = name.get_mut(..1) { c.make_ascii_uppercase() }
                if differ(at(was, "on"), at(now, "on")) { out.push(Change::new(On::Presets, format!("p.{k}.on"), name.clone(), if at(now, "on") == Some(&json!(true)) { "turned on" } else { "turned off" })) }
                if [was, now].into_iter().flatten().any(Value::is_object) { rest(On::Presets, &format!("p.{k}"), &name, was, now, &["on"], out) } else { leaves(On::Presets, format!("p.{k}"), &name, was, now, "", out) }
            }
        }
    }
}
/// Everything a step changed, one line for each value.
pub fn changes(before: &Part, after: &Part, game: Game) -> Vec<Change> {
    let mut out = vec![];
    let list = |p: &Part, k: &str| p.get(k).cloned().unwrap_or_else(|| json!([]));
    let words = |k: &str| { let one = |p: &Part| -> Part { [(k.to_string(), list(p, k))].into_iter().collect::<Map<_, _>>() }; describe(&one(before), &one(after), game, &|_, _| Patch::default()) };
    let ids = |k: &str, id: &dyn Fn(&Value) -> String| {
        let (b, a) = (list(before, k), list(after, k));
        let (b, a) = (b.as_array().cloned().unwrap_or_default(), a.as_array().cloned().unwrap_or_default());
        let lone = |l: &[Value], o: &[Value]| l.iter().filter(|x| !o.iter().any(|y| same(x, y))).map(id).collect::<Vec<_>>();
        [lone(&b, &a), lone(&a, &b)].concat().into_iter().collect::<BTreeSet<_>>().into_iter().collect::<Vec<_>>().join(",")
    };
    let plain_id = |v: &Value| v["id"].to_string();
    let move_id = |m: &Value| format!("{}|{}|{}", m["type"], m["base"], m["to"]);
    for (k, tab, place, id) in [("edits", On::Rules, "Drop tiers", &plain_id as &dyn Fn(&Value) -> String), ("rules", On::Rules, "Your rules", &plain_id), ("moves", On::Prices, "Prices", &move_id), ("locks", On::Prices, "Prices", &|v: &Value| v.to_string())] {
        if !same(&list(before, k), &list(after, k)) { out.push(Change::new(tab, format!("{k}:{}", ids(k, id)), place, words(k))) }
    }
    if differ(before.get("presets"), after.get("presets")) { presets(before.get("presets"), after.get("presets"), game, &mut out) }
    out
}

/// One line of the History.
#[derive(Debug, Clone, PartialEq)]
pub struct Row {
    /// The newest step in the row: "Back to here" goes right after it.
    pub n: usize,
    pub ts: f64,
    pub first_ts: f64,
    pub count: usize,
    pub changes: Vec<Change>,
    /// Each folded value's path, oldest first, where it moved more than once; by the changes' order.
    pub trails: Vec<Option<Vec<String>>>,
    pub tabs: Vec<On>,
}
impl Row {
    pub fn words(&self) -> String {
        match self.changes.as_slice() { [] => "Changed settings".into(), [one] => one.words(), [one, more @ ..] => format!("{}, and {} more", one.words(), more.len()) }
    }
}
pub const FOLD_GAP: f64 = 10. * 60_000.;
/// The rows, newest first. `at`: how many steps are in effect; a row never spans it.
pub fn rows(steps: &[Step], at: usize, words: &[Vec<Change>]) -> Vec<Row> {
    struct Group<'a> { n: usize, ts: f64, first: f64, sign: Vec<&'a str>, all: Vec<&'a Vec<Change>> }
    let mut groups: Vec<Group> = vec![];
    for (n, (s, cs)) in steps.iter().zip(words).enumerate() {
        // Only values from one to another fold: words would lose the earlier steps' part.
        let mut sign: Vec<&str> = if cs.iter().all(|c| c.from.is_some() && c.to.is_some()) { cs.iter().map(|c| c.key.as_str()).collect() } else { vec![] };
        sign.sort_unstable();
        match groups.last_mut() {
            Some(g) if !sign.is_empty() && g.sign == sign && n != at && s.ts - g.ts <= FOLD_GAP => { g.n = n; g.ts = s.ts; g.all.push(cs) }
            _ => groups.push(Group { n, ts: s.ts, first: s.ts, sign, all: vec![cs] }),
        }
    }
    groups.iter().rev().map(|g| {
        let find = |cs: &[Change], k: &str| cs.iter().find(|c| c.key == k).cloned();
        let (first, last) = (g.all[0], g.all[g.all.len() - 1]);
        let changes: Vec<Change> = last.iter().map(|c| Change { from: find(first, &c.key).and_then(|w| w.from), ..c.clone() }).collect();
        let trails = changes.iter().map(|c| {
            let mut t = vec![c.from.clone().unwrap_or_else(|| "—".into())];
            t.extend(g.all.iter().map(|cs| find(cs, &c.key).and_then(|x| x.to).unwrap_or_else(|| "—".into())));
            t.dedup();
            (g.all.len() > 1 && t.len() > 2).then_some(t)
        }).collect();
        let mut tabs = vec![];
        for c in &changes { if !tabs.contains(&c.tab) { tabs.push(c.tab) } }
        Row { n: g.n, ts: g.ts, first_ts: g.first, count: g.all.len(), changes, trails, tabs }
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn part(c: Value) -> Part { [("presets".to_string(), json!({ "currency": c }))].into_iter().collect() }
    fn step(ts: f64, b: Value, a: Value) -> Step { Step { ts, label: String::new(), before: part(b), after: part(a) } }
    fn said(b: Value, a: Value) -> Vec<String> { changes(&part(b), &part(a), Game::Poe1).iter().map(Change::words).collect() }
    #[test]
    fn values_in_words() {
        assert_eq!(said(json!({ "line": 0.2 }), json!({ "line": 0.35 })), ["Main ruler · Small starts 0.2c → 0.35c"]);
        assert_eq!(said(json!({}), json!({ "bias": { "essences": 150 } })), ["Essences · price bias 100% → 150%"]);
        assert_eq!(said(json!({ "offBy": { "cards": [1] } }), json!({ "offBy": { "cards": [1, 2] } })), ["Cards steps · Normal turned off"]);
        assert_eq!(said(json!({}), json!({ "items": { "Chaos Orb": { "step": 5 } } })), ["Chaos Orb · step price decides → Tink"]);
        assert_eq!(said(json!({ "newThing": 1 }), json!({ "newThing": 2 })), ["Loot tab · new thing 1 → 2"]);
    }
    #[test]
    fn the_same_number_folds() {
        let l = |v: f64| json!({ "line": v });
        let steps = [step(0., l(1.), l(2.)), step(60_000., l(2.), l(3.)), step(120_000., l(3.), l(4.)), step(9e6, l(4.), l(5.))];
        let words: Vec<_> = steps.iter().map(|s| changes(&s.before, &s.after, Game::Poe1)).collect();
        let all = rows(&steps, 4, &words);
        assert_eq!(all.iter().map(|r| r.count).collect::<Vec<_>>(), [1, 3]);
        assert_eq!(all[1].trails[0].as_deref(), Some(&["1c", "2c", "3c", "4c"].map(String::from)[..]));
        assert_eq!(all[1].words(), "Main ruler · Small starts 1c → 4c");
        // Never across the undo point.
        assert_eq!(rows(&steps, 1, &words).iter().map(|r| r.count).collect::<Vec<_>>(), [1, 2, 1]);
    }
}
