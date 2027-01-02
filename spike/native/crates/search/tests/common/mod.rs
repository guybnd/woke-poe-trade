//! The app as it was when today's searches were written down.
#![allow(dead_code)]
use serde_json::{Value, json};
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};
use woke_core::data::{Game as Data, GameData};
use woke_net::prices::book::PriceBook;
use woke_search::found::Section;
use woke_search::items::Corrupted;
use woke_search::world::World;
use woke_search::{Ask, Search};
use woke_search_rows::saved::{Keeps, Saved, SavedItems};
use woke_search_rows::{Card, Cx, Offers, Prices};
use woke_settings::{Game, Settings};

struct Silent(&'static str);
impl Offers for Silent {
    fn id(&self) -> &'static str { self.0 }
    fn look_up(&self, _: &str, _: &Cx) -> Vec<Card> { vec![] }
}

/// Today's answers, a search a line. Read when a test asks for them: most need none.
pub struct Searches(PathBuf, OnceLock<Vec<Value>>);
impl Searches {
    fn lines(&self) -> impl Iterator<Item = String> { BufReader::new(flate2::read::GzDecoder::new(std::fs::File::open(&self.0).expect("goldens"))).lines().map(Result::unwrap) }
    /// Those for these words alone.
    pub fn of(&self, words: &[&str]) -> Vec<Value> {
        let starts: Vec<String> = words.iter().map(|q| format!("{{\"q\":{},", json!(q))).collect();
        let found: Vec<Value> = self.lines().filter(|l| starts.iter().any(|s| l.starts_with(s))).map(|l| serde_json::from_str(&l).unwrap()).collect();
        assert_eq!(found.len(), words.len(), "some of these weren't written down");
        found
    }
    pub fn all(&self) -> &[Value] { self.1.get_or_init(|| self.lines().skip(1).map(|l| serde_json::from_str(&l).unwrap()).collect()) }
    pub fn len(&self) -> usize { self.all().len() }
}
impl<'a> IntoIterator for &'a Searches {
    type Item = &'a Value;
    type IntoIter = std::slice::Iter<'a, Value>;
    fn into_iter(self) -> Self::IntoIter { self.all().iter() }
}
/// Searches that have every label, kind of answer and kind of row between them.
pub fn one_of_each(poe2: bool) -> &'static [&'static str] {
    if poe2 { &["", "50 / 7", "all flasks", "anoint life", "bases for boots", "best waystone mods for effectiveness", "blood mist", "boots movement speed", "boots rune mods", "breeding mod", "countdown", "dic", "divine trend", "dps 45-87 1.5", "exaltd orb", "expedition", "fire penetration", "flips", "gold juice", "headhunter vs mageblood", "keys", "last maps", "loot filter", "mageblood", "megalo", "minion supports", "movers", "of the titan", "omen of wh", "pale sovereign", "precursor tablet", "quality gems", "reforge", "regex spirit 30", "remnant crit", "sagas", "sale", "skill levels", "splinters", "thawing charm", "this session", "uncut support", "unid belt", "unid gold ring", "unid ruby ring", "unid silk robe", "unid utility belt", "unidentified heavy belt", "unique maps", "uniques under 5 div", "vaal orb", "waystone 16", "waystone planner", "witchhunter", "xp 80 70"] }
    else { &["", "2 d", "70x38", "an", "anoint life", "arakaal", "bo", "body armour mods", "boots level 20", "catalyst life", "claw bases", "curse gems", "di", "divine orb history", "dps 45-87 1.5", "elementalist", "essence", "ex", "forbidden", "harvest", "headhunter", "headhuntr", "iir", "jeweller", "jewellers", "kaom's heart vs belly of the beast", "keys", "lab reset", "last maps", "league end", "listed", "ma", "mageblod", "megalo", "net worth", "nightmare", "regex ms", "res", "ring mods", "run", "sacrifice", "scry", "syndicate", "teal oil", "th", "the d", "this session", "timeless", "top weapons", "trade", "trade ring", "valdo headhunter", "watcher's eye", "worth selling", "xp 80 t1", "zealotry"] }
}

pub struct App { pub poe2: bool, pub searches: Searches, pub now: f64, pub start: Option<f64>, pub settings: Settings, pub prices: Prices, pub search: Search, offers: Vec<Arc<dyn Offers>> }
impl App {
    pub fn new(game: &str) -> App {
        // Today's answers were written down in Sydney, and some say the hour there.
        #[cfg(unix)]
        unsafe { std::env::set_var("TZ", "Australia/Sydney") }
        let poe2 = game == "poe2";
        let here = Path::new(env!("CARGO_MANIFEST_DIR"));
        let searches = Searches(here.join(format!("../../goldens/search/found-{game}.ndjson.gz")), OnceLock::new());
        let mut first: Value = serde_json::from_str(&searches.lines().next().unwrap()).unwrap();
        let root: PathBuf = here.join("../../../../renderer/public");
        let data = Arc::new(GameData::load(&root, if poe2 { Data::Poe2 } else { Data::Poe1 }).unwrap());
        let mut text = first["prices"].as_str().unwrap().to_string();
        if poe2 { stand_ins(&mut text, first["league"].as_str().unwrap(), first["at"].as_f64().unwrap(), &root) }
        let book = PriceBook::read(text.into(), first["league"].as_str().unwrap(), poe2, first["at"].as_f64().unwrap()).unwrap();
        let settings = Settings::new(if poe2 { Game::Poe2 } else { Game::Poe1 }, first["settings"].take());
        let mut offers: Vec<Arc<dyn Offers>> = vec![Arc::new(SavedItems(vec![Arc::new(Regexes), Arc::new(Strategies), Arc::new(OneBuild)]))];
        offers.extend(woke_mechanics::offers::all());
        // Other tools' answers: here in name, so that all is suggested as today.
        offers.extend(["sales", "boss-drops", "death-recap"].map(|id| Arc::new(Silent(id)) as Arc<dyn Offers>));
        let world = World::new(data, &root);
        // Today's app doesn't know them.
        world.kept(|_| woke_net::related::tips::GrantedSkills::default());
        App { poe2, searches, now: first["now"].as_f64().unwrap(), start: first["start"].as_f64(), settings, prices: Prices::new(Arc::new(book)), search: Search::new(world), offers }
    }
    pub fn ask<T>(&self, run: impl FnOnce(&Ask) -> T) -> T {
        // The stash reader was on when they were written down, and its page of the settings wasn't in yet.
        let on = |k: &str| k == "woke-net-worth" || self.settings.widget_on(k);
        let tool = |k: &str| Some(self.settings.widget(k)).filter(|w| !w.is_null()).cloned();
        let cx = Cx { poe2: self.poe2, league: &self.prices.book.league, league_start: self.start, now: self.now, prices: &self.prices, rates: self.prices.book.rates(Default::default()), data: &self.search.world.data, root: &self.search.world.root, on: &on, unid: &|_| None, checked: &|_| Default::default(), tool: &tool, ran: Some(&[]) };
        run(&Ask { cx, settings: &self.settings, offers: &self.offers, corrupted: Corrupted::Any, exchange: exchange(), version: "0.0.00000", ui_size: 100 })
    }
    /// With nothing from other tools, and no map runs read.
    pub fn alone<T>(&self, run: impl FnOnce(&Ask) -> T) -> T { self.ask(|a| run(&Ask { cx: Cx { ran: None, rates: a.cx.rates.clone(), ..a.cx }, settings: a.settings, offers: &[], corrupted: a.corrupted, exchange: exchange(), version: a.version, ui_size: a.ui_size })) }
    pub fn find(&self, q: &str) -> Vec<Section> { self.ask(|a| self.search.find(q, a)) }
    pub fn cards(&self, q: &str) -> Vec<Card> { self.ask(|a| woke_search::cards(&self.search, q, a)) }
}

/// The Regex library's own, off the settings.
struct Regexes;
impl Keeps for Regexes {
    fn kept(&self, cx: &Cx) -> Vec<Saved> { (cx.tool)(woke_regex_library::KIND).map_or(vec![], |t| woke_regex_library::search_box::kept(&woke_regex_library::list::Library::read(&t, cx.poe2))) }
}
/// Atlas strategies' own, the same way.
struct Strategies;
impl Keeps for Strategies {
    fn kept(&self, cx: &Cx) -> Vec<Saved> { (cx.tool)(woke_atlas::KIND).map_or(vec![], |t| woke_atlas::search_box::kept(&woke_atlas::strategies::Library::read(&t))) }
}
/// The build that was in the list (search.golden.ts).
struct OneBuild;
impl Keeps for OneBuild {
    fn kept(&self, _: &Cx) -> Vec<Saved> { vec![woke_builds::search_box::saved(&woke_pob::Entry::of(&json!({ "relPath": "3.30/Breach farmer LA.xml", "name": "Breach farmer LA", "folder": "3.30", "className": "Ranger", "ascendClassName": "Deadeye", "level": 92, "mainSkill": "Lightning Arrow" })).unwrap())] }
}

/// A new league's estimates, which today's app has in a block of their own that wasn't written down.
fn stand_ins(text: &mut String, league: &str, now: f64, root: &Path) {
    use woke_net::prices::{book::Row, poe2::{Day1Table, Source, overviews}};
    let live: Value = serde_json::from_str(text).unwrap();
    let (mut answers, mut rows) = (vec![], std::collections::HashMap::new());
    for b in live["overviews"].as_array().unwrap() {
        let kind = b["type"].as_str().unwrap();
        answers.push((Source { kind: kind.into(), exchange: false, path: String::new() }, None));
        rows.insert(format!("{league}|{kind}"), serde_json::from_value::<Vec<Row>>(b["lines"].clone()).unwrap());
    }
    let table = Day1Table::read(&root.join("data"));
    let all = overviews(league, &answers, &mut rows, &mut Default::default(), table.as_ref(), now).unwrap();
    let est = regex::Regex::new(r#"\{"type":"[^"]+","est":1,.*"#).unwrap().find(&all).expect("estimates").as_str();
    text.truncate(text.rfind("]}").unwrap());
    text.push(',');
    text.push_str(est);
}

/// Its answers had no pairs, so only the names show: the 25 busiest, of which these were asked for.
fn exchange() -> woke_search::Reading<woke_net::prices::exchange::Exchange> {
    use woke_net::prices::exchange::{Exchange, Traded};
    let names = ["Perfect Exalted Orb", "Exalted Orb", "Greater Exalted Orb"].into_iter().map(String::from).chain((3..25).map(|n| format!("Currency {n}")));
    woke_search::Reading::Read(Arc::new(Exchange { items: names.map(|name| Traded { name, pairs: vec![] }).collect(), divines: [1., 1. / 400., 0.1] }))
}

/// 1 and 1.0 are the same to today's app.
pub fn even(v: &Value) -> Value {
    match v {
        Value::Number(n) => json!(n.as_f64().unwrap() + 0.),
        Value::Array(l) => l.iter().map(even).collect(),
        // Names have the game's capitals now, also inside a sentence or an id.
        Value::String(s) => s.to_lowercase().into(),
        Value::Object(o) => o.iter().map(|(k, v)| (k.clone(), even(v))).collect(),
        v => v.clone(),
    }
}
/// The first place two differ, in words.
fn differ(at: &str, got: &Value, want: &Value) -> Option<String> {
    if got == want { return None }
    match (got, want) {
        (Value::Array(g), Value::Array(w)) => {
            let inside = g.iter().zip(w).enumerate().find_map(|(i, (g, w))| differ(&format!("{at}[{i}]"), g, w));
            Some(inside.unwrap_or_else(|| format!("{at}: {} for {}; next {}", g.len(), w.len(), g.get(w.len()).or(w.get(g.len())).unwrap_or(&Value::Null))))
        }
        (Value::Object(g), Value::Object(w)) => {
            let k = g.keys().chain(w.keys()).find(|k| g.get(*k) != w.get(*k))?;
            differ(&format!("{at}.{k}"), g.get(k).unwrap_or(&Value::Null), w.get(k).unwrap_or(&Value::Null))
        }
        _ => Some(format!("{at}: {got} for {want}")),
    }
}
pub fn check(wrong: &mut Vec<String>, what: &str, got: &Value, want: &Value) {
    if let Some(d) = differ("", &even(got), &even(want)) { wrong.push(format!("{what} {}", d.chars().take(700).collect::<String>())) }
}
pub fn done(wrong: Vec<String>, checked: usize) {
    println!("{checked} checked");
    assert!(checked > 0 && wrong.is_empty(), "{} of {checked} differ\n{}", wrong.len(), wrong.iter().take(std::env::var("SHOW").ok().and_then(|n| n.parse().ok()).unwrap_or(25)).cloned().collect::<Vec<_>>().join("\n"));
}
