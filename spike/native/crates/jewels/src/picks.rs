//! What you picked on the Megalomaniac tab, as it lies in the window's entry of the settings, and
//! what the tab shows of it: the tags, the notables in their groups, the rule in a few words. A
//! change is a function of the entry, for `Do::Change`.
use crate::megalo::{self, Edits, Found, Pick, Read, Rule, Scored, Tick, default_on, num};
use serde_json::{Map, Value, json};
use std::sync::Arc;
use woke_base::text::locale_cmp;

/// The entry under `key` in `map`, made when it isn't there.
pub fn place<'a>(of: &'a mut Value, map: &str, key: &str) -> &'a mut Map<String, Value> {
    if !of[map].is_object() { of[map] = json!({}) }
    let at = &mut of[map][key];
    if !at.is_object() { *at = json!({}) }
    at.as_object_mut().expect("just made")
}
pub fn words(v: &Value) -> Vec<String> { v.as_array().into_iter().flatten().filter_map(|x| x.as_str().map(Into::into)).collect() }
/// None, or any price.
pub fn max_div(of: &Value) -> Option<f64> { of["maxDiv"].as_f64().filter(|m| *m > 0.) }
pub fn weighted(of: &Value, first: bool) -> bool { match of["mode"].as_str() { Some("weight") => true, Some("count") => false, _ => first } }
/// A box's number: a whole one, not under 0.
pub fn whole(v: f64) -> f64 { woke_base::num::half_up(v).max(0.) }

// ---- Megalomaniac ----

#[derive(Clone, Debug)]
pub struct Row { pub s: Scored, pub tick: Tick, /** Yours, or as suggested. */ pub weight: f64, pub edited: bool }
#[derive(Clone, Debug, PartialEq)]
pub struct Group { /** The tag, or what is said over those that fit none. */ pub tag: &'static str, pub fits: bool, pub rows: Vec<usize> }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ticked { None, Some, All }

pub struct View {
    pub read: Arc<Read>,
    pub key: String,
    pub found: Found,
    /// The build's tags with their weight, the heaviest first.
    pub weights: Vec<(&'static str, f64)>,
    /// The best fit first.
    pub rows: Vec<Row>,
    pub groups: Vec<Group>,
    /// How many fit none of your tags.
    pub others: usize,
    /// The musts first, then by weight.
    pub ticked: Vec<usize>,
    pub musts: usize,
    pub weighted: bool,
    pub need: usize,
    pub least: f64,
    pub suggested: f64,
    pub max_div: Option<f64>,
}
/// Everything a view is made from; the same again needs no new one.
#[derive(Clone)]
pub struct From { pub tool: Arc<Value>, pub read: Arc<Read>, pub key: String, pub build: Option<megalo::Source>, pub query: String, pub others: bool }
impl PartialEq for From {
    fn eq(&self, o: &From) -> bool { Arc::ptr_eq(&self.tool, &o.tool) && Arc::ptr_eq(&self.read, &o.read) && (&self.key, &self.build, &self.query, self.others) == (&o.key, &o.build, &o.query, o.others) }
}

impl View {
    pub fn of(f: &From) -> View {
        let tags = f.read.tags();
        let found = f.build.as_ref().map(megalo::build_tags).unwrap_or_default();
        let kept = &f.tool["edits"][&f.key];
        let weights = megalo::weights(&found, &Edits { add: words(&kept["add"]), drop: words(&kept["drop"]) }, tags);
        let scored = f.read.score(&weights);
        let first = default_on(&scored);
        let picks = &f.tool["picks"][&f.key];
        let rows: Vec<Row> = scored.into_iter().map(|s| {
            let p = &picks[&f.read.of(&s).name];
            let tick = if p["must"] == true { Tick::Must } else if p["on"].as_bool().unwrap_or_else(|| first.contains(&s.at)) { Tick::Want } else { Tick::Off };
            let own = p["weight"].as_f64();
            Row { weight: own.unwrap_or(s.weight), edited: own.is_some(), tick, s }
        }).collect();
        let mut ticked: Vec<usize> = (0..rows.len()).filter(|i| rows[*i].tick != Tick::Off).collect();
        ticked.sort_by(|a, b| { let (a, b) = (&rows[*a], &rows[*b]); (b.tick == Tick::Must).cmp(&(a.tick == Tick::Must)).then_with(|| b.weight.total_cmp(&a.weight)) });
        let suggested = megalo::suggested(ticked.iter().map(|i| rows[*i].weight));
        View {
            groups: groups(&f.read, &rows, &weights, &f.query, f.others), others: rows.iter().filter(|r| r.s.matched.is_empty()).count(),
            musts: ticked.iter().filter(|i| rows[**i].tick == Tick::Must).count(),
            weighted: weighted(&f.tool, false), need: f.tool["need"].as_u64().unwrap_or(2) as usize, least: f.tool["minWeight"].as_f64().unwrap_or(suggested), suggested, max_div: max_div(&f.tool),
            read: f.read.clone(), key: f.key.clone(), found, weights, rows, ticked,
        }
    }
    /// There is no build to read yet: the list shows, and changes aren't kept.
    pub fn waits(&self) -> bool { self.key.is_empty() }
    pub fn name(&self, r: &Row) -> &str { &self.read.of(&r.s).name }
    pub fn state(&self, rows: &[usize]) -> Ticked {
        match rows.iter().filter(|i| self.rows[**i].tick != Tick::Off).count() { 0 => Ticked::None, n if n == rows.len() => Ticked::All, _ => Ticked::Some }
    }
    /// Every row under one of your tags, as filtered.
    pub fn fits(&self) -> Vec<usize> { self.groups.iter().filter(|g| g.fits).flat_map(|g| g.rows.iter().copied()).collect() }
    /// Of those that aren't musts, how many a jewel needs.
    fn left(&self) -> usize { let n = self.ticked.len(); self.need.min(n).saturating_sub(self.musts).min(n - self.musts) }
    /// How many musts, and the rest of the rule: "1 of 6", "180+ weight".
    pub fn rule(&self) -> Option<(usize, String)> {
        let n = self.ticked.len();
        if n == 0 { return None }
        if self.weighted { return Some((self.musts, format!("{}+ weight", num(self.least)))) }
        if self.musts == n { return Some((self.musts, "all".into())) }
        let left = self.left();
        Some((self.musts, if self.musts > 0 && left == 0 { String::new() } else { format!("{left} of {}", n - self.musts) }))
    }
    pub fn over(&self) -> bool { self.ticked.len() > megalo::MAX_FILTERS }
    pub fn summary(&self) -> String {
        let n = self.ticked.len();
        if n == 0 { return "Tick at least one notable to search.".into() }
        let over = if self.over() { format!(" {}", only_top()) } else { String::new() };
        let must: Vec<&str> = self.ticked[..self.musts].iter().map(|i| self.name(&self.rows[*i])).collect();
        let has = if must.is_empty() { "Jewels".to_string() } else { format!("Jewels with {}", must.join(" and ")) };
        if self.weighted { return format!("{has}{} whose ticked notables add up to {} or more, out of {n}.{over}", if must.is_empty() { "" } else { "," }, num(self.least)) }
        if must.is_empty() { return format!("Jewels with at least {} of these {n} notables.{over}", self.need.min(n)) }
        match self.left() { 0 => format!("{has}.{over}"), left => format!("{has}, and {left} more of the other {}.{over}", n - must.len()) }
    }
    /// For the box that saves the search.
    pub fn title(&self) -> String {
        let names: Vec<&str> = self.ticked.iter().map(|i| self.name(&self.rows[*i])).collect();
        let more = if names.len() > 2 { format!(" +{}", names.len() - 2) } else { String::new() };
        let rule = if self.weighted { format!("weight {}+", num(self.least)) } else { format!("{} of {}", self.need.min(names.len()), names.len()) };
        format!("Megalomaniac: {}{more} ({rule})", names[..names.len().min(2)].join(", "))
    }
    pub fn query(&self, poe2: bool) -> Option<Value> {
        let picks: Vec<Pick> = self.ticked.iter().map(|i| &self.rows[*i]).map(|r| Pick { find: &self.read.of(&r.s).find, weight: r.weight, must: r.tick == Tick::Must }).collect();
        (!picks.is_empty()).then(|| megalo::query(&picks, &Rule { weighted: self.weighted, need: self.need.min(picks.len()), least: self.least, max_div: self.max_div }, poe2))
    }
    /// The card on a row.
    pub fn notes(&self, r: &Row) -> Vec<String> {
        let list = |all: &[&str]| all.join(", ");
        let hits: Vec<String> = r.s.matched.iter().map(|t| if r.s.weak.contains(t) { format!("{t} (yours, not your minions')") } else { t.to_string() }).collect();
        [
            Some(format!("Tags: {}", if r.s.tags.is_empty() { "none".into() } else { list(&r.s.tags) })),
            Some(if hits.is_empty() { "Fits none of your tags.".into() } else { format!("Suggested {}: fits {}.", num(r.s.weight), hits.join(", ")) }),
            r.edited.then(|| format!("Your weight: {}.", num(r.weight))),
            Some(match r.tick { Tick::Must => "Must: every result has it. Click to leave it out.", Tick::Want => "Want: it counts. Click to make it a must.", Tick::Off => "Off. Click to want it." }.into()),
        ].into_iter().flatten().collect()
    }
}
pub fn only_top() -> String { format!("Only the top {} go in: the trade site takes no more.", megalo::MAX_FILTERS) }

const NO_FIT: &str = "Fits none of your tags";
const OTHER_HITS: &str = "Other matches (outside your tags)";
/// Under the tag each fits best, by weight then name.
fn groups(read: &Read, rows: &[Row], weights: &[(&'static str, f64)], query: &str, others: bool) -> Vec<Group> {
    let query = query.trim().to_lowercase();
    let hit = |r: &Row| query.is_empty() || { let n = read.of(&r.s); n.name.to_lowercase().contains(&query) || r.s.tags.iter().any(|t| t.to_lowercase().contains(&query)) || n.stats.iter().any(|s| s.to_lowercase().contains(&query)) };
    let mut order: Vec<usize> = (0..rows.len()).filter(|i| hit(&rows[*i])).collect();
    order.sort_by(|a, b| { let (a, b) = (&rows[*a], &rows[*b]); b.weight.total_cmp(&a.weight).then_with(|| locale_cmp(&read.of(&a.s).name, &read.of(&b.s).name)) });
    let mut out: Vec<Group> = weights.iter().map(|w| Group { tag: w.0, fits: true, rows: vec![] }).collect();
    let mut rest = vec![];
    for i in order {
        let s = &rows[i].s;
        let home = weights.iter().position(|w| s.matched.contains(&w.0) && !s.weak.contains(&w.0)).or_else(|| weights.iter().position(|w| s.matched.contains(&w.0)));
        match home { Some(g) => out[g].rows.push(i), None if others || !query.is_empty() => rest.push(i), None => {} }
    }
    out.retain(|g| !g.rows.is_empty());
    if !rest.is_empty() { out.push(Group { tag: if query.is_empty() { NO_FIT } else { OTHER_HITS }, fits: false, rows: rest }) }
    out
}

pub type Change = Box<dyn FnOnce(&mut Value) + Send>;
fn pick(of: &mut Value, key: &str, name: &str, f: impl FnOnce(&mut Map<String, Value>)) {
    let all = place(of, "picks", key);
    let p = all.entry(name).or_insert_with(|| json!({}));
    if !p.is_object() { *p = json!({}) }
    f(p.as_object_mut().expect("just made"));
}
impl View {
    /// A click on a tag: dropped when it's there, else added.
    pub fn flip_tag(&self, id: &'static str) -> Option<Change> {
        if self.waits() { return None }
        let (key, there, found) = (self.key.clone(), self.weights.iter().any(|w| w.0 == id), self.found.found.contains(&id));
        Some(Box::new(move |v| {
            let e = place(v, "edits", &key);
            let (mut add, mut drop) = (words(e.get("add").unwrap_or(&Value::Null)), words(e.get("drop").unwrap_or(&Value::Null)));
            let (from, to) = if there { (&mut add, &mut drop) } else { (&mut drop, &mut add) };
            from.retain(|x| x != id);
            // Found tags are dropped, others added; the other way round there is nothing to keep.
            if found == there && !to.iter().any(|x| x == id) { to.push(id.into()) }
            e.insert("add".into(), json!(add));
            e.insert("drop".into(), json!(drop));
        }))
    }
    /// A click on a notable. True: there was no room for another must.
    pub fn step(&self, row: usize) -> (Option<Change>, bool) {
        let r = &self.rows[row];
        let (to, full) = megalo::next(r.tick, self.musts, megalo::MAX_MUST);
        if self.waits() { return (None, full) }
        let (key, name) = (self.key.clone(), self.name(r).to_string());
        (Some(Box::new(move |v| pick(v, &key, &name, |p| {
            p.insert("on".into(), json!(to != Tick::Off));
            if to == Tick::Must { p.insert("must".into(), json!(true)); } else { p.remove("must"); }
        }))), full)
    }
    /// All of them, or none but the musts. Weights stay as they are.
    pub fn tick(&self, rows: &[usize], on: bool) -> Option<Change> {
        if self.waits() || rows.is_empty() { return None }
        let names: Vec<String> = rows.iter().map(|i| &self.rows[*i]).filter(|r| on || r.tick != Tick::Must).map(|r| self.name(r).to_string()).collect();
        let key = self.key.clone();
        Some(Box::new(move |v| for n in names { pick(v, &key, &n, |p| { p.insert("on".into(), json!(on)); }) }))
    }
    /// None: back to the suggestion.
    pub fn weigh(&self, row: usize, to: Option<f64>) -> Option<Change> {
        if self.waits() { return None }
        let r = &self.rows[row];
        let to = to.map(|w| whole(w).min(100.)).filter(|w| *w != r.s.weight);
        let (key, name) = (self.key.clone(), self.name(r).to_string());
        Some(Box::new(move |v| pick(v, &key, &name, |p| { match to { Some(w) => { p.insert("weight".into(), num(w)); } None => { p.remove("weight"); } } })))
    }
    /// Every one off, the suggested ones too; weights stay.
    pub fn clear(&self) -> Option<Change> {
        if self.waits() { return None }
        let (key, names) = (self.key.clone(), self.ticked.iter().map(|i| self.name(&self.rows[*i]).to_string()).collect::<Vec<_>>());
        Some(Box::new(move |v| for n in names { pick(v, &key, &n, |p| { p.insert("on".into(), json!(false)); p.remove("must"); }) }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::megalo::{Find, Notable, Pool};
    fn read() -> Arc<Read> {
        let n = |name: &str, line: &str| Notable { name: name.into(), stats: vec![line.into()], find: Find::Stat(format!("explicit.{name}")) };
        Arc::new(Read::new(Pool { list: vec![n("Ash", "20% increased Fire Damage"), n("Bone", "Minions deal 10% increased Damage"), n("Coal", "10% increased Fire Damage"), n("Dew", "5% increased maximum Life")], unknown: 0 }, crate::tags::of(false)))
    }
    struct Desk { tool: Value, read: Arc<Read>, query: &'static str, others: bool }
    impl Desk {
        fn view(&self) -> View { View::of(&From { tool: Arc::new(self.tool.clone()), read: self.read.clone(), key: "none".into(), build: None, query: self.query.into(), others: self.others }) }
        fn does(&mut self, c: Option<Change>) { c.unwrap()(&mut self.tool) }
        fn at(v: &View, name: &str) -> usize { v.rows.iter().position(|r| v.name(r) == name).unwrap() }
    }
    #[test]
    fn tags_notables_and_the_rule() {
        let mut d = Desk { tool: json!({}), read: read(), query: "", others: false };
        assert_eq!((d.view().groups.len(), d.view().others, d.view().rule()), (0, 4, None));
        for t in ["Fire", "Life"] { let c = d.view().flip_tag(t); d.does(c) }
        let v = d.view();
        assert_eq!(v.groups.iter().map(|g| (g.tag, g.rows.iter().map(|i| v.name(&v.rows[*i])).collect::<Vec<_>>())).collect::<Vec<_>>(), [("Fire", vec!["Ash", "Coal"]), ("Life", vec!["Dew"])]);
        // All three fit as well as each other: ticked by themselves.
        assert_eq!((v.others, v.ticked.len(), v.rule().unwrap(), v.suggested), (1, 3, (0, "2 of 3".into()), 200.));
        assert_eq!(v.summary(), "Jewels with at least 2 of these 3 notables.");
        assert_eq!(v.title(), "Megalomaniac: Ash, Coal +1 (2 of 3)");
        // Want, then must, then off.
        let c = v.step(Desk::at(&v, "Dew")); d.does(c.0);
        let v = d.view();
        assert_eq!((v.rule().unwrap(), v.name(&v.rows[v.ticked[0]])), ((1, "1 of 2".into()), "Dew"));
        assert_eq!(v.summary(), "Jewels with Dew, and 1 more of the other 2.");
        assert_eq!(v.state(&v.fits()), Ticked::All);
        // Unticking a group keeps the must.
        let c = v.tick(&v.fits(), false); d.does(c);
        let v = d.view();
        assert_eq!((v.rule().unwrap(), v.state(&v.fits()), v.summary()), ((1, "all".into()), Ticked::Some, "Jewels with Dew.".into()));
        let c = v.step(Desk::at(&v, "Dew")); d.does(c.0);
        assert!(d.view().query(false).is_none());
        // A weight of your own moves the row, out of bounds it's held, and as suggested it isn't yours.
        let v = d.view();
        let c = v.weigh(Desk::at(&v, "Ash"), Some(12.4)); d.does(c);
        let v = d.view();
        assert_eq!(v.groups[0].rows.iter().map(|i| (v.name(&v.rows[*i]), v.rows[*i].weight, v.rows[*i].edited)).collect::<Vec<_>>(), [("Coal", 100., false), ("Ash", 12., true)]);
        let c = v.weigh(Desk::at(&v, "Ash"), Some(170.)); d.does(c);
        assert!(!d.view().rows.iter().any(|r| r.edited));
        // A tag added by hand is just taken away again.
        let c = d.view().flip_tag("Life"); d.does(c);
        assert_eq!(d.tool["edits"]["none"], json!({ "add": ["Fire"], "drop": [] }));
        // What fits nothing shows when it's asked for, or found by a search.
        d.others = true;
        assert_eq!(d.view().groups.last().unwrap().tag, NO_FIT);
        (d.others, d.query) = (false, "minion");
        let v = d.view();
        assert_eq!((v.groups.len(), v.groups[0].tag, v.groups[0].fits), (1, OTHER_HITS, false));
    }
    #[test]
    fn found_tags_are_dropped_not_forgotten() {
        let f = |tool: &Value| View::of(&From { tool: Arc::new(tool.clone()), read: read(), key: "pob:a".into(), build: Some(megalo::Source { main: vec!["Fireball".into()], ..Default::default() }), query: String::new(), others: false });
        let mut tool = json!({});
        assert!(f(&tool).weights.iter().any(|w| *w == ("Fire", 3.)));
        f(&tool).flip_tag("Fire").unwrap()(&mut tool);
        assert_eq!(tool["edits"]["pob:a"], json!({ "add": [], "drop": ["Fire"] }));
        assert!(!f(&tool).weights.iter().any(|w| w.0 == "Fire"));
        f(&tool).flip_tag("Fire").unwrap()(&mut tool);
        assert_eq!(tool["edits"]["pob:a"], json!({ "add": [], "drop": [] }));
    }
}
