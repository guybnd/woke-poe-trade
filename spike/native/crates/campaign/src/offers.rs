//! What the campaign answers in the Ctrl + Space search: its zones, where a gem
//! comes from (PoE 1), and the run going (PoE 2). As today's cards say it.
use crate::acts::Campaign;
use crate::feature::{GUIDE, TIMER};
use crate::route::{Fragment, Options, Route, arena_name, flat};
use crate::runs::{Rules, Store};
use crate::timer::Look;
use crate::words::{clock, delta};
use indexmap::IndexMap;
use serde::Deserialize;
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::{Arc, LazyLock, Mutex};
use woke_base::text::trim;
use woke_core::data::Namespace;
use woke_net::js::encode_uri_component;
use woke_pob::in_use::{From, Gems};
use woke_search_rows::text::{Typed, norm};
use woke_search_rows::{Action, Card, Cx, Offers, Row, Section, Table, TableRow, Tip};

/// All of them, for the app's list.
pub fn all() -> Vec<Arc<dyn Offers>> { vec![Arc::new(GemSources::default()), Arc::new(Zones::default()), Arc::new(Zones2::default()), Arc::new(RunCard)] }

/// Read from the game's files once, and again when newer ones are in use.
struct Read<T>(Mutex<Option<(PathBuf, Arc<T>)>>);
impl<T> Default for Read<T> { fn default() -> Read<T> { Read(Mutex::new(None)) } }
impl<T> Read<T> {
    fn get(&self, cx: &Cx, make: impl FnOnce(&Cx) -> T) -> Arc<T> {
        let mut had = self.0.lock().unwrap_or_else(|e| e.into_inner());
        if let Some((from, t)) = &*had && from == cx.root { return t.clone() }
        let new = Arc::new(make(cx));
        *had = Some((cx.root.into(), new.clone()));
        new
    }
}
fn letters(t: &str) -> usize { t.encode_utf16().count() }
fn page(name: &str) -> String { encode_uri_component(&name.replace(' ', "_")) }

// ---- PoE 1's zones ----

#[derive(Debug, Default)]
pub struct Boss { pub name: String, /** Its own arena inside the zone. */ pub arena: Option<String>, pub level: Option<i64> }
/// A zone, and what the route does there.
#[derive(Debug, Default)]
pub struct Zone {
    pub id: String, pub name: String, norm: String, short: String,
    pub act: i64, pub level: i64, pub town: bool, pub waypoint: bool,
    /// The town a portal goes to.
    pub home: Option<String>,
    pub crafts: Vec<String>, pub bosses: Vec<Boss>, pub trial: bool,
    pub objectives: Vec<String>,
    /// Handed in here.
    pub quests: Vec<String>,
    /// Where the route goes on to.
    pub next: Vec<String>,
}
/// Every zone the league's route goes through, in its order.
pub fn zones(game: &Campaign) -> Vec<Zone> {
    let (route, said) = game.all_of_it();
    let areas = &game.data.areas;
    let mut out: IndexMap<String, Zone> = IndexMap::new();
    let mut add = |id: &str, out: &mut IndexMap<String, Zone>| -> Option<usize> {
        let a = areas.get(id)?;
        if let Some(i) = out.get_index_of(id) { return Some(i) }
        let home = a.parent.as_ref().and_then(|p| areas.get(p)).map(|t| t.name.clone());
        let short = norm(a.name.strip_prefix("The ").unwrap_or(&a.name));
        let z = Zone { id: id.into(), name: a.name.clone(), norm: norm(&a.name), short, act: a.act, level: a.level, town: a.town, waypoint: a.waypoint, home, crafts: a.crafts.clone(), ..Zone::default() };
        Some(out.insert_full(id.into(), z).0)
    };
    let put = |list: &mut Vec<String>, v: &str| if !list.iter().any(|l| l == v) { list.push(v.into()) };
    // A kill later in the same step is in that arena.
    let mut arena: Option<(usize, String)> = None;
    for Fragment { raw, before, after, step } in &said {
        let Some(at) = add(before, &mut out) else { continue };
        let mut words = raw.split('|');
        let (kind, first) = (words.next().unwrap_or(""), words.next().unwrap_or(""));
        match kind {
            "enter" => if let Some(to) = add(after, &mut out) && to != at && !out[to].town && !out[at].town { let name = out[to].name.clone(); put(&mut out[at].next, &name) },
            "arena" => arena = Some((*step, arena_name(first).into())),
            "kill" => {
                // "Kill Everything" is clearing the zone, not a boss.
                let z = &mut out[at];
                if z.town || first == "Everything" || z.bosses.iter().any(|b| b.name == first) { continue }
                z.bosses.push(Boss { name: first.into(), arena: arena.as_ref().filter(|a| a.0 == *step).map(|a| a.1.clone()), level: route.steps.get(*step).and_then(|s| s.level) });
            }
            "trial" => out[at].trial = true,
            "quest_text" => put(&mut out[at].objectives, first),
            "quest" if out[at].town && !first.is_empty() => { let q = game.data.quests.get(first).map_or(first, |q| q); put(&mut out[at].quests, q) }
            _ => {}
        }
    }
    out.into_values().collect()
}
/// How many gems each quest lets you pick from, for all classes together.
fn rewards() -> &'static HashMap<&'static str, usize> {
    static ALL: LazyLock<HashMap<&str, usize>> = LazyLock::new(|| {
        let gems = Gems::load();
        let mut out = HashMap::new();
        for g in gems.names().filter_map(|n| gems.find(n)) {
            for q in g.from.iter().filter(|s| s.3 == "q").map(|s| s.1.as_str()).collect::<HashSet<_>>() { *out.entry(q).or_default() += 1 }
        }
        out
    });
    &ALL
}
fn zone_card(z: &Zone) -> Card {
    // Past act 10 is the epilogue.
    let act = if z.act > 10 { "Epilogue".to_string() } else { z.act.to_string() };
    let act_name = if z.act > 10 { act.clone() } else { format!("Act {act}") };
    let mut facts = vec![Row::new("Act").value(act)];
    if !z.town { facts.push(Row::new("Area level").value(z.level.to_string())) }
    facts.push(Row::new("Waypoint").value(if z.waypoint { "Yes" } else { "No" }));
    if let Some(home) = z.home.as_ref().filter(|_| !z.town) { facts.push(Row::new("Town").value(home)) }
    let list = |label: &str, of: &[String]| (!of.is_empty()).then(|| Section::rows(of.iter().map(Row::new).collect()).label(label));
    let bosses = z.bosses.iter().map(|b| {
        let what: Vec<String> = b.arena.iter().cloned().chain(b.level.map(|l| format!("level {l}"))).collect();
        Row { value: (!what.is_empty()).then(|| what.join(" · ")), ..Row::new(&b.name) }
    });
    let quests = z.quests.iter().map(|q| Row { value: rewards().get(q.as_str()).map(|n| format!("gem reward: pick from {n}, all classes")), ..Row::new(q) });
    let sections = [
        Some(Section::rows(facts)),
        (!z.bosses.is_empty()).then(|| Section::rows(bosses.collect()).label("Bosses")),
        z.trial.then(|| Section::text(vec!["One of the six trials for the Labyrinth is here.".into()]).label("Trial of Ascendancy")),
        list("Quest objectives", &z.objectives),
        (!z.quests.is_empty()).then(|| Section::rows(quests.collect()).label("Quests handed in here")),
        list("Crafting recipes", &z.crafts),
        (!z.next.is_empty()).then(|| Section::text(vec![z.next.join(", ")]).label("Next on the route")),
        Some(Section::text(vec!["From the levelling route (exile-leveling). Bosses are the ones the route kills.".into()])),
    ];
    Card {
        id: format!("zone:{}", z.id), group: "Zones".into(), name: z.name.clone(),
        sub: if z.town { format!("{act_name} town") } else { format!("{act_name} · level {}{}", z.level, if z.trial { " · trial" } else { "" }) },
        icon: if z.town { "fas fa-campground" } else { "fas fa-map-location-dot" }.into(),
        sections: sections.into_iter().flatten().collect(),
        actions: vec![Action::url("poedb", format!("https://poedb.tw/us/{}", page(&z.name))), Action::url("Wiki", format!("https://www.poewiki.net/wiki/{}", page(&z.name)))],
        ..Card::default()
    }
}
#[derive(Default)]
pub struct Zones(Read<Vec<Zone>>);
impl Zones { fn read(&self, cx: &Cx) -> Arc<Vec<Zone>> { self.0.get(cx, |_| zones(&Campaign::poe1())) } }
impl Offers for Zones {
    fn id(&self) -> &'static str { "zones" }
    fn order(&self) -> i32 { 240 }
    fn open(&self, cx: &Cx) { if !cx.poe2 { self.read(cx); } }
    fn look_up(&self, typed: &str, cx: &Cx) -> Vec<Card> {
        // "the" alone matches nothing. "lunaris temple" is four zones in two acts, "lunaris" six.
        const MOST: usize = 8;
        let q = trim(typed);
        let q = q.get(..3).filter(|t| t.eq_ignore_ascii_case("the")).map(|_| q[3..].trim_start()).filter(|r| q[3..].len() > r.len()).unwrap_or(q);
        if cx.poe2 || letters(q) < 4 { return vec![] }
        let (whole, bare) = (Typed::new(typed), Typed::new(q));
        let all = self.read(cx);
        let mut hits: Vec<(u8, &Zone)> = all.iter().filter_map(|z| Some((whole.rank(&z.norm).into_iter().chain(bare.rank(&z.short)).min().filter(|r| *r < 2)?, z))).collect();
        hits.sort_by_key(|(r, z)| (*r, z.act));
        hits.into_iter().take(MOST).map(|(_, z)| zone_card(z)).collect()
    }
}

// ---- PoE 2's zones ----

#[derive(Default)]
pub struct Zones2(Read<(Campaign, Route)>);
impl Zones2 { fn read(&self, cx: &Cx) -> Arc<(Campaign, Route)> { self.0.get(cx, |cx| { let game = Campaign::load(cx.root, true); let route = game.route(Options::default()); (game, route) }) } }
impl Offers for Zones2 {
    fn id(&self) -> &'static str { "campaign" }
    fn order(&self) -> i32 { 80 }
    fn open(&self, cx: &Cx) { if cx.poe2 { self.read(cx); } }
    fn look_up(&self, typed: &str, cx: &Cx) -> Vec<Card> {
        const MOST: usize = 6;
        const STEPS: usize = 8;
        if !cx.poe2 || letters(trim(typed)) < 3 { return vec![] }
        let typed = Typed::new(typed);
        let read = self.read(cx);
        let (game, route) = &*read;
        let mut hits: Vec<_> = game.data.areas.iter().filter(|(_, a)| a.act != 0).filter_map(|(id, a)| Some((typed.on(&a.name)?, id, a))).collect();
        hits.sort_by_key(|h| (h.0, h.2.act));
        hits.into_iter().take(MOST).map(|(_, id, a)| {
            let mut rows = vec![Row::new("Area level").value(a.level.to_string())];
            if let Some((lo, hi)) = game.suggested(id) { rows.push(Row::new("Suggested character level").value(format!("{lo}–{hi}"))) }
            rows.push(Row::new("Waypoint").value(if a.town { "Town" } else if a.waypoint { "Yes" } else { "No" }));
            let text: Vec<String> = route.steps.iter().filter(|s| s.before == *id).take(STEPS).flat_map(|s| [flat(&s.parts)].into_iter().chain(s.subs.iter().map(|p| format!("  {}", flat(p))))).collect();
            Card {
                id: format!("poe2-zone:{id}"), group: "Campaign zones".into(), name: a.name.clone(),
                sub: format!("{} · level {}{}", game.act_label(a.act), a.level, if a.town { " · town" } else { "" }),
                icon: if a.town { "fas fa-campground" } else { "fas fa-route" }.into(),
                sections: [Some(Section::rows(rows)), (!text.is_empty()).then(|| Section::text(text).label("On the route"))].into_iter().flatten().collect(),
                actions: vec![Action::tool("Open Campaign", GUIDE)],
                ..Card::default()
            }
        }).collect()
    }
}

// ---- where to get a gem (PoE 1) ----

const CLASSES: [&str; 7] = ["Duelist", "Marauder", "Ranger", "Scion", "Shadow", "Templar", "Witch"];
fn classes(mask: &str) -> String {
    let of = |on: bool| CLASSES.iter().enumerate().filter(|(i, _)| (mask.as_bytes().get(*i) == Some(&b'1')) == on).map(|(_, n)| *n).collect::<Vec<_>>();
    let names = of(true);
    match names.len() { 7 => "Every class".into(), 5.. => format!("Every class but {}", of(false).join(" and ")), _ => names.join(", ") }
}
/// Where the gems the campaign never gives come from (gem-drops.ts, as goldens/campaign/search.golden.ts writes it).
#[derive(Deserialize, Clone)]
struct Drop { sub: String, text: Vec<String>, #[serde(default)] voidstone: bool }
const VOIDSTONE: &str = "Exceptional gems only drop once the Originator Voidstone is socketed in your Atlas.";
fn drop_of(name: &str) -> Option<Drop> {
    static ALL: LazyLock<HashMap<String, Drop>> = LazyLock::new(|| serde_json::from_str(include_str!("../data/gem-drops.json")).expect("the crate's own file"));
    if let Some(d) = ALL.get(name) { return Some(d.clone()) }
    let plain = name.strip_prefix("Awakened ")?;
    // Those stopped dropping in 3.28; Exceptional gems replaced them.
    let mut text = vec!["Awakened supports no longer drop anywhere since 3.28: only old copies remain, traded in Standard. The Exceptional gems replaced them.".to_string()];
    let greater = if plain == "Blasphemy Support" { "Eldritch Blasphemy Support".into() } else { format!("Greater {plain}") };
    if let Some(d) = ALL.get(&greater).filter(|_| is_gem(&greater)) { text.push(format!("Its replacement, {greater}: {}.", woke_search_rows::text::small(&d.sub))) }
    Some(Drop { sub: "No longer drops: Standard trade only".into(), text, voidstone: false })
}
fn is_gem(name: &str) -> bool { Gems::load().find(name).is_some_and(|g| !g.other && g.name == name) }
fn gem_card(name: &str) -> Option<Card> {
    let g = Gems::load().find(name)?;
    let mut rows = vec![Row::new("Needs level").value(g.level.to_string())];
    if g.coloured { rows.push(Row::new("Colour").value(match g.colour { "r" => "Strength (red)", "g" => "Dexterity (green)", "b" => "Intelligence (blue)", "w" => "White", c => c })) }
    let mut sections = vec![Section::rows(rows)];
    let sub;
    if g.other {
        let base = &name[..name.rfind(" of ")?];
        sections.push(Section::text(vec![format!("A transfigured {base}. No quest or vendor gives it: use the Divine Font in the Labyrinth on {base}, find one, or buy one.")]));
        sub = "Transfigured gem".into();
    } else {
        let by = |kind: &str| { let mut l: Vec<&From> = g.from.iter().filter(|s| s.3 == kind).collect(); l.sort_by_key(|s| s.0); l };
        let (free, sold) = (by("q"), by("v"));
        if !free.is_empty() { sections.push(Section::rows(free.iter().map(|s| Row::new(format!("Act {} · {}", s.0, s.1)).value(classes(&s.4))).collect()).label("Quest reward (free)")) }
        if !sold.is_empty() { sections.push(Section::rows(sold.iter().map(|s| Row::new(format!("Act {} · {}, after {}", s.0, s.2, s.1)).value(classes(&s.4))).collect()).label("Sold by")) }
        sub = if let Some(s) = free.first() { format!("Reward, Act {}", s.0) } else if let Some(s) = sold.first() { format!("Sold by {}, Act {}", s.2, s.0) } else if let Some(d) = drop_of(name) {
            sections.push(Section::text(d.text.into_iter().chain(d.voidstone.then(|| VOIDSTONE.into())).collect()).label("Where it drops"));
            d.sub
        } else {
            sections.push(Section::text(vec![match name.strip_prefix("Vaal ").filter(|n| is_gem(n)) {
                Some(of) => format!("No quest or vendor gives it: corrupt a {of} with a Vaal Orb (it may turn into this), find one, or buy one."),
                None => "No quest or vendor gives it in the campaign: it drops, or comes from a league mechanic. Buy one.".into(),
            }]));
            "Not in the campaign".into()
        };
    }
    Some(Card {
        id: format!("gem:{name}"), group: "Where to get gems".into(), name: format!("Where to get {name}"), title: Some(name.into()), sub, icon: "fas fa-gem".into(),
        tip: Some(Tip::of(name).kind("SkillGem")), sections,
        actions: vec![Action::url("poedb", format!("https://poedb.tw/us/{}", page(&name.replace('\'', ""))))],
        ..Card::default()
    })
}
/// The game's gems that the table knows, by name and as the search holds them against what is typed.
#[derive(Default)]
pub struct GemSources(Read<Vec<(String, String)>>);
impl GemSources {
    fn read(&self, cx: &Cx) -> Arc<Vec<(String, String)>> {
        self.0.get(cx, |cx| {
            let mut seen = HashSet::new();
            let known = |i: &woke_core::data::BaseType| Gems::load().find(&i.ref_name).is_some_and(|g| g.name == i.ref_name && (!g.other || i.gem.as_ref().is_some_and(|g| g.transfigured == Some(true))));
            cx.data.items("\"namespace\":\"GEM\"", &[]).filter(|i| i.namespace == Namespace::Gem && seen.insert(i.name.clone()) && known(i)).map(|i| (norm(&i.ref_name), i.ref_name)).collect()
        })
    }
}
impl Offers for GemSources {
    fn id(&self) -> &'static str { "gems" }
    fn order(&self) -> i32 { 140 }
    fn open(&self, cx: &Cx) { if !cx.poe2 { self.read(cx); } }
    fn look_up(&self, typed: &str, cx: &Cx) -> Vec<Card> {
        const MOST: usize = 3;
        let q = trim(typed);
        if cx.poe2 || letters(q) < 3 { return vec![] }
        let (words, low) = (Typed::new(typed), q.to_lowercase());
        let all = self.read(cx);
        // Three letters only for a whole name: "arc".
        let mut hits: Vec<(u8, usize, &str)> = all.iter().filter(|(_, name)| letters(q) > 3 || name.to_lowercase() == low).filter_map(|(norm, name)| Some((words.rank(norm).filter(|r| *r < 2)?, letters(name), name.as_str()))).collect();
        hits.sort_by_key(|h| (h.0, h.1));
        hits.into_iter().take(MOST).filter_map(|h| gem_card(h.2)).collect()
    }
}

// ---- the run (PoE 2) ----

pub struct RunCard;
impl RunCard {
    /// The start of one of these: "tim", "run t", "pb".
    fn meant(typed: &str) -> bool {
        const WORDS: [&str; 8] = ["run timer", "timer", "pb", "personal best", "splits", "sum of best", "speedrun", "campaign timer"];
        let q = trim(typed).to_lowercase();
        letters(&q) > 1 && WORDS.iter().any(|w| w.starts_with(&q))
    }
    pub fn card(st: &Store, now: i64) -> Card {
        let rules = Rules::Poe2;
        // With town and AFK time in, whatever its window leaves out.
        let whole = Store { skip_town: false, skip_afk: false, ..st.clone() };
        let look = Look::of(&whole, rules, now);
        let pb = look.best.and_then(|(id, ms)| Some((st.history.iter().find(|r| r.id == id)?, ms)));
        let mut rows = vec![];
        let sub = match st.run.as_ref().filter(|r| !r.finished) {
            Some(run) => {
                let act = rules.label(run.act);
                rows.push(Row::new(format!("Run · {act}{}", if run.zone.is_empty() { String::new() } else { format!(" · {}", run.zone) })).value(clock(look.total)));
                if let Some(d) = look.delta { rows.push(Row::new("vs PB").value(delta(d))) }
                if run.running_since.is_none() { rows.push(Row::new("Paused").dim()) }
                format!("Run {} · {act}", clock(look.total))
            }
            None => pb.map_or_else(|| "No run yet · starts on The Riverbank".into(), |(_, ms)| format!("PB {}", clock(ms))),
        };
        if let Some((r, ms)) = pb { rows.push(Row::new(format!("PB{}", if r.char_name.is_empty() { String::new() } else { format!(" · {}", r.char_name) })).value(clock(ms))) }
        if let Some(ms) = look.sum_of_best { rows.push(Row::new("Sum of best").value(clock(ms))) }
        rows.push(Row::new("Saved PoE 2 runs").value(st.history.len().to_string()).dim());
        let splits = pb.map(|(r, _)| {
            let none = || "—".to_string();
            let acts = r.splits.iter().map(|s| s.act).chain(rules.chapters().iter().copied().filter(|c| r.split(*c).is_none()));
            let rows = acts.map(|c| TableRow { cells: vec![rules.label(c).into(), rules.segment(r, c).map_or_else(none, clock).into(), r.split(c).map_or_else(none, |s| clock(s.total_ms)).into()], ..TableRow::default() }).collect();
            Section::table(Table { head: vec!["".into(), "Time".into(), "Total".into()], rows, ..Table::default() }).label("PB splits")
        });
        Card { id: "poe2-run-timer".into(), group: "Run timer".into(), name: "Run timer".into(), sub, icon: "fas fa-stopwatch".into(), sections: [Some(Section::rows(rows)), splits].into_iter().flatten().collect(), actions: vec![Action::tool("Open the run timer", TIMER)], ..Card::default() }
    }
}
impl Offers for RunCard {
    fn id(&self) -> &'static str { "run-timer" }
    fn order(&self) -> i32 { 82 }
    fn look_up(&self, typed: &str, cx: &Cx) -> Vec<Card> {
        if !cx.poe2 || !RunCard::meant(typed) { return vec![] }
        // Its settings have every run: the feature saves with each change.
        let Some(st) = (cx.tool)(TIMER).and_then(|w| serde_json::from_value::<Store>(w["poe2"].clone()).ok()) else { return vec![] };
        vec![RunCard::card(&st, cx.now as i64)]
    }
}
