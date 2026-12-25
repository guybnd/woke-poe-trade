//! Which rule takes an item the page names, and whether it shows: what
//! Ctrl + Space says of it in PoE 2 (poe2/search.ts).
use crate::altf::{Source, find, step_name};
use crate::model::Job;
use serde_json::{Map, Value, json};
use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};
use woke_base::names::by_name;
use woke_base::text::{trim, utf16};
use woke_search_rows::{Action, Card, Cx, Offers, Row, Section, Tip};
use woke_loot::Str;
use woke_loot::compose::Built;
use woke_loot::matcher::Facts;
use woke_loot::names::rule_label;

fn facts(v: &Value, area: f64) -> Facts {
    let text = |k: &str| v[k].as_str().map(Str::from);
    Facts {
        name: text("name").unwrap_or_default(), base_type: text("baseType"), item_class: text("itemClass"), rarity: text("rarity"),
        stack_size: v["stackSize"].as_f64(), gem_level: v["gemLevel"].as_f64(), item_level: v["itemLevel"].as_f64(), waystone_tier: v["waystoneTier"].as_f64(), socket_count: v["socketCount"].as_f64(),
        identified: v["identified"].as_bool(), corrupted: v["corrupted"].as_bool(), area_level: Some(area), ..Facts::default()
    }
}
/// Whether it shows, and the place of the rule that says so.
fn taken(b: &Built, f: &Facts, prices: bool) -> (bool, String) {
    let x = find(b, f, prices);
    let place = match (&x.rule, &x.row) {
        // The safety net's own word, not the rule it overrides.
        _ if x.source == Source::Net => b.matcher().find(f).rule.map_or(String::new(), |r| rule_label(b.game, &r.kind, &r.tier)),
        // A step with no item of the Loot tab to name it by.
        (Some(r), None) if let Some(step) = step_name(&r.kind, &r.tier) => format!("Loot › {step}"),
        (Some(r), _) => r.place.clone(),
        (None, _) => rule_label(b.game, "", ""),
    };
    (!x.hidden, place)
}
/// `asked`: the items' facts by the page's own keys. `prices`: the Loot tab's steps are on.
pub fn takes(b: &Built, asked: &Value, area: f64, prices: bool) -> Value {
    let one = |v: &Value| { let (shown, place) = taken(b, &facts(v, area), prices); json!({ "shown": shown, "where": place }) };
    Value::Object(asked.as_object().into_iter().flatten().map(|(k, v)| (k.clone(), one(v))).collect::<Map<_, _>>())
}

// ---- its rows in the native search ----

/// The filter as the search reads it, on a thread of its own.
#[derive(Clone)]
struct Now { job: Job, area: f64, prices: bool, /** What was asked before, by the item's place. */ said: Arc<Mutex<HashMap<usize, (bool, String)>>> }
/// PoE 2: type an item and see whether the filter shows it, and which rule says
/// so. It has nothing to say until the filter is built (`tell`).
#[derive(Default)]
pub struct InSearch { now: Mutex<Option<Now>>, items: Mutex<Option<Arc<Vec<(Facts, String)>>>> }
const MOST: usize = 3;
impl InSearch {
    /// The filter as it is now. True when that's another than before.
    pub fn tell(&self, job: Job, area: f64, prices: bool) -> bool {
        let mut now = self.now.lock().unwrap_or_else(PoisonError::into_inner);
        if now.as_ref().is_some_and(|n| Arc::ptr_eq(&n.job.built, &job.built) && n.area == area && n.prices == prices) { return false }
        *now = Some(Now { job, area, prices, said: Arc::default() });
        true
    }
    /// Its tool is off, or the game another: it lets the filter go.
    pub fn forget(&self) {
        *self.now.lock().unwrap_or_else(PoisonError::into_inner) = None;
        *self.items.lock().unwrap_or_else(PoisonError::into_inner) = None;
    }
}
impl Offers for InSearch {
    fn id(&self) -> &'static str { "loot-filter" }
    fn order(&self, _: bool) -> i32 { 90 }
    fn look_up(&self, typed: &str, cx: &Cx) -> Vec<Card> {
        if !cx.poe2 { return vec![] }
        // Neither lock is held while it works: the window's own thread takes them too.
        let Some(Now { job, area, prices, said }) = self.now.lock().unwrap_or_else(PoisonError::into_inner).clone() else { return vec![] };
        let had = self.items.lock().unwrap_or_else(PoisonError::into_inner).clone();
        let items = had.unwrap_or_else(|| {
            let all = Arc::new(items(job.ctx().tables));
            // Let go of meanwhile, it stays so.
            if self.now.lock().unwrap_or_else(PoisonError::into_inner).is_some() { *self.items.lock().unwrap_or_else(PoisonError::into_inner) = Some(all.clone()) }
            all
        });
        let mut said = said.lock().unwrap_or_else(PoisonError::into_inner);
        named(&items, typed).into_iter().map(|i| {
            let f = &items[i].0;
            let (shown, place) = said.entry(i).or_insert_with(|| taken(&job.built, &Facts { area_level: Some(area), ..f.clone() }, prices)).clone();
            card(f, shown, place)
        }).collect()
    }
}
/// One drop of each item, and its name in small letters.
pub fn items(t: &woke_loot::GameTables) -> Vec<(Facts, String)> {
    woke_loot::safety::samples2(t).into_iter().map(|f| { let small = f.name.to_lowercase(); (Facts { socket_count: Some(0.), ..f }, small) }).collect()
}
/// Those of that name, by their places: the whole name first, then by name.
pub fn named(items: &[(Facts, String)], typed: &str) -> Vec<usize> {
    let typed = trim(typed).to_lowercase();
    let letters = utf16(&typed);
    if letters < 3 { return vec![] }
    let mut found: Vec<usize> = (0..items.len()).filter(|i| { let n = &items[*i].1; n.starts_with(&typed) || letters >= 4 && n.contains(&typed) }).collect();
    found.sort_by(|a, b| (items[*b].1 == typed).cmp(&(items[*a].1 == typed)).then_with(|| by_name(&items[*a].0.name, &items[*b].0.name)));
    found.truncate(MOST);
    found
}
fn card(f: &Facts, shown: bool, place: String) -> Card {
    let unique = f.rarity.as_deref() == Some("Unique");
    let (word, name) = (if shown { "Shown" } else { "Hidden" }, f.name.to_string());
    Card::new(format!("loot2:{}|{name}", if unique { "unique" } else { "item" }), "Loot filter", name.clone(),
        format!("{}{word} by {place}", if unique { "Unique: " } else { "" }), if shown { "fas fa-filter" } else { "fas fa-eye-slash" })
        .tip(Tip::of(name))
        .section(Section::rows(vec![Row::new(if unique { "Loot filter, as a unique" } else { "Loot filter" }).value(word), Row::new("Rule").value(place)]))
        .action(Action::tool("Open loot filter", "woke-loot-filter"))
}
