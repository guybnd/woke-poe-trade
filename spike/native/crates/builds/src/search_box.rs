//! Builds in the Ctrl + Space search: every saved one among the other things
//! you saved, and in PoE 2 the build in use, its skills, and your character against
//! it (search/lookups/saved.ts, search/poe2/builds.ts, pob-builds/poe2/search.ts).
use crate::character::{Fit, Mine};
use crate::feature::{Builds, Do, KIND, Shown, against_import, leaf};
use crate::open::Open;
use std::time::{Duration, Instant};
use std::sync::Mutex;
use woke_base::text::{trim, utf16};
use woke_feature::Handle;
use woke_pob::Entry;
use woke_pob::model::{all_links, dps, layout, ordered, short, slot_label};
use woke_pob::parse::{Gem, Summary};
use woke_search_rows::saved::{Keeps, Saved};
use woke_search_rows::text::{Typed, starts};
use woke_search_rows::{Action, Card, Cx, Offers, Row, Section, Tip};

const ICON: &str = "fas fa-diagram-project";
const YOURS: &str = "Your build";
/// So many rows of the build in use.
const MOST: usize = 6;
/// The folder is read again when the search opens this long after.
const OLD: Duration = Duration::from_secs(300);

fn open(rel: &str) -> Action { Action::open("Open in PoB builds", KIND, rel) }
fn class(s: &Summary) -> &str { if s.ascend_class_name.is_empty() { &s.class_name } else { &s.ascend_class_name } }
/// Its class with its level, and its main skill.
fn about(class: &str, s: &Summary) -> Vec<Row> {
    let level = s.level.map(|l| format!(", level {l}")).unwrap_or_default();
    [("Class", (!class.is_empty()).then(|| format!("{class}{level}"))), ("Main skill", Some(s.main_skill.clone()).filter(|m| !m.is_empty()))].into_iter().filter_map(|(k, v)| Some(Row::new(k).value(v?))).collect()
}

pub struct InSearch { of: Handle<Builds>, read: Mutex<Option<Instant>> }
impl InSearch { pub fn new(of: Handle<Builds>) -> InSearch { InSearch { of, read: Mutex::default() } } }
impl Keeps for InSearch {
    fn kept(&self, cx: &Cx) -> Vec<Saved> { self.of.state().filter(|s| s.poe2 == cx.poe2).map(|s| s.builds.iter().map(|b| saved(&b.e)).collect()).unwrap_or_default() }
    fn open(&self, _: &Cx) {
        let mut read = woke_base::lock(&self.read);
        if read.is_some_and(|r| r.elapsed() < OLD) { return }
        *read = Some(Instant::now());
        self.of.act(Do::Refresh { anew: false });
    }
}
pub fn saved(e: &Entry) -> Saved {
    // PoB writes the word for a character with no ascendancy.
    let class = if e.summary.ascend_class_name == "None" { &e.summary.class_name } else { class(&e.summary) };
    let mut rows = vec![Row::new("PoB builds").value(if e.folder.is_empty() { "Top level" } else { &e.folder })];
    rows.extend(about(class, &e.summary));
    Saved {
        card: Card { id: format!("saved:build:{}", e.rel_path), name: e.name.clone(), sub: if e.folder.is_empty() { "PoB build".into() } else { format!("PoB build · {}", e.folder) }, icon: ICON.into(), sections: vec![Section::rows(rows)], actions: vec![open(&e.rel_path)], ..Card::default() },
        folder: e.folder.clone(), tags: [&e.summary.main_skill, class].into_iter().filter(|t| !t.is_empty()).map(|t| t.to_string()).collect(),
    }
}

/// PoE 2's build in use, by its name, "build" or "pob", and its skills by any of their gems.
pub struct InUse(pub Handle<Builds>);
impl Offers for InUse {
    fn id(&self) -> &'static str { "builds" }
    fn order(&self, _: bool) -> i32 { 95 }
    fn look_up(&self, typed: &str, cx: &Cx) -> Vec<Card> {
        if !cx.poe2 { return vec![] }
        self.0.state().filter(|s: &std::sync::Arc<Shown>| s.poe2).and_then(|s| Some(in_use(s.in_use.as_ref()?, typed))).unwrap_or_default()
    }
}
pub fn in_use(o: &Open, typed: &str) -> Vec<Card> {
    let (typed, name) = (trim(typed), leaf(&o.rel));
    if utf16(typed) < 3 { return vec![] }
    let l = o.loadout();
    let groups = l.skills.as_ref().map_or(&[][..], |s| &s.item.groups);
    let mut out = vec![];
    let low = typed.to_lowercase();
    if low.starts_with("build") || low.starts_with("pob") || Typed::new(typed).on(name).is_some() {
        let (s, class) = (&o.d.summary, class(&o.d.summary));
        let set = |k: &str, least: f64| s.stats.get(k).filter(|n| *n > least).map(short);
        let mut rows = about(class, s);
        rows.extend([("DPS", Some(dps(&s.stats)).filter(|n| *n != 0.).map(short)), ("Life", set("Life", 1.)), ("Energy Shield", set("EnergyShield", 0.)), ("EHP", set("TotalEHP", 0.))].into_iter().filter_map(|(k, v)| Some(Row::new(k).value(v?))));
        let all = layout(l.gear.as_ref().map_or(&[][..], |g| &g.item.slots), groups);
        // A rare's name is its own; a unique is an item with a tooltip.
        let gear: Vec<Row> = all.main.iter().chain(&all.linked).chain(&all.plain).filter_map(|r| { let i = r.item?; let row = Row::new(slot_label(r.slot)).value(i.name.clone()); Some(if i.rarity == "UNIQUE" { row.item(i.name.clone()) } else { row }) }).collect();
        let sub = [class, &s.main_skill].into_iter().filter(|t| !t.is_empty()).collect::<Vec<_>>().join(" · ");
        out.push(Card::new(format!("poe2-build:{}", o.rel), YOURS, name, if sub.is_empty() { "PoB build".into() } else { sub }, ICON)
            .section(Section::rows(rows)).sections((!gear.is_empty()).then(|| Section::rows(gear).label("Gear"))).action(open(&o.rel)));
    }
    for g in all_links(groups) {
        let gems: Vec<&Gem> = ordered(g).collect();
        let Some(hit) = gems.iter().position(|x| starts(&x.name, typed)) else { continue };
        let tip = |x: &Gem| Tip::of(x.name.clone()).kind("SkillGem");
        let rows = gems.iter().map(|x| {
            let row = Row::new(x.name.clone()).tip(tip(x));
            if x.level.is_none() && x.quality.is_none() { row } else { row.value(format!("{}/{}", x.level.map_or("?".into(), |l| l.to_string()), x.quality.unwrap_or(0.))) }
        }).collect();
        out.push(Card::new(format!("poe2-build-skill:{}:{}", o.rel, out.len()), YOURS, gems[0].name.clone(), if hit == 0 { format!("In {name}") } else { format!("{} supports it · in {name}", gems[hit].name) }, "fas fa-gem")
            .tip(tip(gems[0])).section(Section::rows(rows).label(if g.label.is_empty() { "Skill" } else { &g.label })).action(open(&o.rel)));
        if out.len() >= MOST { break }
    }
    out
}

/// PoE 2's character, by its name, "character", "refund" or "respec": what the build in use has that it hasn't.
/// It's PoB's import of it: `InSearch` has the folder read again now and then.
pub struct Yours(pub Handle<Builds>);
impl Offers for Yours {
    fn id(&self) -> &'static str { "character" }
    fn order(&self, _: bool) -> i32 { 96 }
    fn look_up(&self, typed: &str, cx: &Cx) -> Vec<Card> {
        if !cx.poe2 { return vec![] }
        self.0.state().filter(|s| s.poe2).and_then(|s| yours(&s, typed)).into_iter().collect()
    }
}
fn asks_for_you(typed: &str) -> bool {
    let low = typed.to_ascii_lowercase();
    if ["character", "refund", "respec", "my char"].iter().any(|w| low.starts_with(w)) || low == "chars" { return true }
    low.strip_prefix("char").is_some_and(|rest| !rest.starts_with(|c: char| c.is_ascii_alphanumeric() || c == '_'))
}
pub fn yours(s: &Shown, typed: &str) -> Option<Card> {
    let typed = trim(typed);
    let (name, import) = (&s.me.name, s.character.import.as_ref());
    let on = |n: &str| Typed::new(typed).on(n);
    if utf16(typed) < 3 || !(asks_for_you(typed) || !name.is_empty() && on(name).is_some_and(|r| r < 2) || import.is_some_and(|i| on(&i.name) == Some(0))) { return None }
    let card = |name: &str, sub: String| Card::new("poe2-character", YOURS, name, sub, "fas fa-user").actions(s.active().map(open));
    let Some(i) = import else {
        let (title, who) = if name.is_empty() { ("Your character", "your character") } else { (&**name, &**name) };
        return Some(card(title, if s.character.looked { "No PoB import yet" } else { "Looking for its PoB import…" }.into())
            .section(Section::line(format!("Import {who} in Path of Building (PoE 2) (Import/Export Build › Import from website) and save: the Character tab then compares it with your build."))))
    };
    let who = if name.is_empty() { &i.name } else { name };
    let Some(o) = s.in_use.as_ref().filter(|o| o.rel != i.rel) else {
        return Some(card(who, "Pick the build you follow in PoB builds".into()).section(Section::line("The build in use is your character's import: pick the build you follow to compare with it.")))
    };
    let it = against_import(&Mine::of_import(&i.d), o, s.mine(), s.passives.as_deref());
    let (mut sections, mut sub) = (vec![], vec![]);
    if let Some(t) = &it.tree {
        let named = |all: &[std::sync::Arc<crate::passives::Node>], what: &str| all.iter().take(5).map(|n| Row::new(&*n.name).value(what).dim()).collect::<Vec<_>>();
        let mut rows = vec![Row::new("To take").value(t.added.to_string()), Row::new("To refund").value(t.removed.to_string())];
        rows.extend(named(&t.added_names, "take"));
        rows.extend(named(&t.removed_names, "refund"));
        sections.push(Section::rows(rows).label("Passive tree"));
        sub.push(format!("{} to take, {} to refund", t.added, t.removed));
    }
    let gear: Vec<Row> = it.gear.iter().filter(|r| matches!(r.fit, Fit::Differs | Fit::Missing)).filter_map(|r| {
        let b = r.build.as_ref()?;
        let row = Row::new(slot_label(&r.slot)).value(b.name.clone());
        Some(if b.rarity == "UNIQUE" { row.item(b.name.clone()) } else { row })
    }).collect();
    if !gear.is_empty() { sub.push(format!("{} gear", gear.len())); sections.push(Section::rows(gear).label("Gear to change")) }
    let missing: Vec<Row> = it.gems.iter().flat_map(|g| &g.gems).filter(|x| !x.2).take(10).map(|x| Row::new(x.0.clone()).tip(Tip::of(x.0.clone()).kind("SkillGem"))).collect();
    if !missing.is_empty() { sections.push(Section::rows(missing).label("Skills missing")) }
    if sections.is_empty() { sections.push(Section::line("Your character matches the build.")) }
    let sub = [format!("Against {}", leaf(&o.rel)), sub.join(" · ")].into_iter().filter(|t| !t.is_empty()).collect::<Vec<_>>().join(" · ");
    Some(card(who, sub).sections(sections))
}
