//! A plan on a tree: its passives and lines in the tree's own measure, points
//! along each line to look at, and what the lit ones mean (tree-overlay.ts).
use indexmap::IndexMap;
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};
use std::f64::consts::{FRAC_PI_2, PI};
use std::sync::Arc;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind { Small, Notable, Key, Jewel, Mastery, Start, /** The atlas's gateways. */ Wormhole, /** Of an ascendancy. */ Asc, AscStart }
/// A passive, where the game draws it.
#[derive(Clone, Debug)]
pub struct Dot {
    pub id: u64,
    pub x: f64,
    pub y: f64,
    pub kind: Kind,
    /// Small ones of an ascendancy have no name.
    pub named: bool,
    pub out: Vec<u64>,
    /// Of `Tree::groups`, its ring's radius round that, and where on it: clockwise from up.
    pub group: usize,
    pub radius: f64,
    pub angle: f64,
}
impl Dot {
    fn size(&self) -> f64 {
        match self.kind { Kind::Small => 34., Kind::Notable | Kind::Jewel | Kind::Wormhole => 54., Kind::Key => 82., Kind::Mastery => 70., Kind::Start | Kind::AscStart => 40., Kind::Asc => if self.named { 60. } else { 40. } }
    }
    fn asc(&self) -> bool { matches!(self.kind, Kind::Asc | Kind::AscStart) }
    fn big(&self) -> bool { matches!(self.kind, Kind::Notable | Kind::Key | Kind::Jewel) || self.kind == Kind::Asc && self.named }
}
pub type Dots = IndexMap<u64, Dot>;
/// The whole tree, the same `Arc` for as long as it's the same data: the screen reader keeps its points.
#[derive(Default)]
pub struct Tree { pub dots: Dots, pub groups: Vec<(f64, f64)> }
impl Tree {
    /// What the screen reader looks for.
    pub fn points(&self) -> Value {
        let all: Vec<&Dot> = self.dots.values().filter(|d| !d.asc()).collect();
        let of = |f: fn(&Dot) -> f64| all.iter().map(|d| f(d)).collect::<Vec<_>>();
        json!({ "x": of(|d| d.x), "y": of(|d| d.y), "r": of(Dot::size) })
    }
}

/// One of a plan's trees.
#[derive(Clone, Default)]
pub struct Stage {
    /// Said beside the count; empty: there's only the one.
    pub title: String,
    pub ids: Vec<u64>,
    /// An ascendancy where this tree has it, and where its rings are, after the tree's own `groups`.
    pub placed: Vec<Dot>,
    pub groups: Vec<(f64, f64)>,
    /// In small print under the count: the words and their colour, `#rrggbb`.
    pub under: Vec<(String, String)>,
}
/// How each passive is coloured by what it's for: the atlas's mechanics.
#[derive(Clone, Default)]
pub struct Inks { pub of: HashMap<u64, String>, /** One that is for nothing in particular. */ pub none: String }
#[derive(Clone)]
pub struct Plan {
    /// Another one is drawn anew. What is drawn stays for the same.
    pub name: String,
    pub tree: Arc<Tree>,
    /// The one to draw, then those that come after it once all of it is taken.
    pub stages: Vec<Stage>,
    /// Points taken off the plan are marked.
    pub refunds: bool,
    /// Where every point starts from, when the plan leaves it out: always taken (the atlas).
    pub start: Option<u64>,
    /// None: a build's own colours.
    pub inks: Option<Inks>,
}

#[derive(Clone, Copy, PartialEq, Debug)]
struct Bend { x: f64, y: f64, r: f64, from: f64, to: f64 }
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Line { a: u64, b: u64, arc: Option<Bend> }
impl Line { fn ends(&self) -> (u64, u64) { (self.a.min(self.b), self.a.max(self.b)) } }

/// Two on one ring of a group are joined along it.
fn arc(n: &Dot, m: &Dot, groups: &dyn Fn(usize) -> Option<(f64, f64)>) -> Option<Bend> {
    let (x, y) = groups(n.group).filter(|_| n.group == m.group && n.radius == m.radius && n.radius > 0.)?;
    let mut turn = m.angle - n.angle;
    while turn > PI { turn -= 2. * PI }
    while turn < -PI { turn += 2. * PI }
    let from = n.angle - FRAC_PI_2;
    Some(Bend { x, y, r: n.radius, from, to: from + turn })
}
/// The lines the game draws between those of `of` that `in_it` has.
fn lines<'a>(of: impl Iterator<Item = &'a Dot>, get: &dyn Fn(u64) -> Option<&'a Dot>, in_it: &dyn Fn(&Dot) -> bool, groups: &dyn Fn(usize) -> Option<(f64, f64)>) -> Vec<Line> {
    let (mut out, mut seen) = (vec![], HashSet::new());
    for n in of {
        for m in n.out.iter().filter_map(|id| get(*id)).filter(|m| in_it(m)) {
            // Paired gateways: linked, but no line on screen.
            if n.kind == Kind::Wormhole && m.kind == Kind::Wormhole || !seen.insert((n.id.min(m.id), n.id.max(m.id))) { continue }
            out.push(Line { a: n.id, b: m.id, arc: arc(n, m, groups) });
        }
    }
    out
}
/// Along the middle of each line, clear of the frames at its ends.
const MIDDLE: [f64; 5] = [0.35, 0.42, 0.5, 0.58, 0.65];
/// Along most of it: the reader leaves out what lands on a frame.
const MOST: [f64; 9] = [0.12, 0.22, 0.32, 0.42, 0.5, 0.58, 0.68, 0.78, 0.88];

/// One stage, ready to be looked for.
pub struct Course {
    plan: Arc<Plan>,
    pub stage: usize,
    /// Those of the stage on another place than the tree has them.
    placed: Dots,
    nodes: Vec<u64>,
    asc: Vec<u64>,
    lines: Vec<Line>,
    off: Vec<Line>,
    /// Never to refund: the plan's own, and those a later stage takes.
    keep: HashSet<u64>,
    /// Class starts the plan leaves from: PoB leaves them out of a tree.
    starts: HashSet<u64>,
}
/// What a look at the screen says of it.
#[derive(Debug, PartialEq)]
pub struct Found { taken: HashSet<u64>, refund: HashSet<u64>, refund_lines: Vec<Line>, pub left: usize, pub left_asc: usize }
impl Found { pub fn to_refund(&self) -> Vec<u64> { let mut all: Vec<u64> = self.refund.iter().copied().collect(); all.sort_unstable(); all } }

impl Course {
    pub fn new(plan: &Arc<Plan>, stage: usize) -> Course {
        let (tree, s) = (&plan.tree, &plan.stages[stage]);
        let placed: Dots = s.placed.iter().map(|d| (d.id, d.clone())).collect();
        let groups = |g: usize| tree.groups.get(g).or_else(|| s.groups.get(g.checked_sub(tree.groups.len())?)).copied();
        let ids: Vec<u64> = plan.start.into_iter().chain(s.ids.iter().copied()).collect();
        let mine: HashSet<u64> = ids.iter().copied().collect();
        // In no place the game's tree draws a line to: masteries, and ascendancies but for `placed`.
        let drawn = |d: &Dot| !d.asc() && d.kind != Kind::Mastery;
        let get = |id: u64| tree.dots.get(&id);
        let own: Vec<&Dot> = ids.iter().filter_map(|id| get(*id)).filter(|d| drawn(d)).collect();
        let mut all = lines(own.iter().copied(), &get, &|d| drawn(d) && mine.contains(&d.id), &groups);
        // Its start is never in a build's list, yet every path leaves from it.
        let of_asc = |d: &Dot| mine.contains(&d.id) || d.kind == Kind::AscStart;
        let asc_lines = lines(placed.values().filter(|d| of_asc(d)), &|id| placed.get(&id), &of_asc, &groups);
        let asc = placed.values().filter(|d| of_asc(d) && (d.kind != Kind::AscStart || asc_lines.iter().any(|l| l.a == d.id || l.b == d.id))).map(|d| d.id).collect();
        all.extend(asc_lines);
        let off: Vec<Line> = if plan.refunds { lines(tree.dots.values().filter(|d| drawn(d)), &get, &drawn, &groups).into_iter().filter(|l| !(mine.contains(&l.a) && mine.contains(&l.b))).collect() } else { vec![] };
        let start = |a: u64, b: u64| (get(a).is_some_and(|d| d.kind == Kind::Start) && mine.contains(&b)).then_some(a);
        let starts = off.iter().flat_map(|l| [start(l.a, l.b), start(l.b, l.a)]).flatten().collect();
        let keep = plan.stages[stage..].iter().flat_map(|s| s.ids.iter().copied()).chain(plan.start).collect();
        Course { nodes: own.iter().map(|d| d.id).collect(), plan: plan.clone(), stage, asc, lines: all, off, keep, starts, placed }
    }
    pub fn plan(&self) -> &Arc<Plan> { &self.plan }
    fn dot(&self, id: u64) -> Option<&Dot> { self.placed.get(&id).or_else(|| self.plan.tree.dots.get(&id)) }
    fn along(&self, lines: &[Line], at: &[f64]) -> Vec<Vec<f64>> {
        lines.iter().map(|l| at.iter().flat_map(|t| match (l.arc, self.dot(l.a), self.dot(l.b)) {
            (Some(c), ..) => { let a = c.from + (c.to - c.from) * t; [c.x + a.cos() * c.r, c.y + a.sin() * c.r] }
            (None, Some(a), Some(b)) => [a.x + (b.x - a.x) * t, a.y + (b.y - a.y) * t],
            _ => [f64::NAN; 2],
        }).collect()).collect()
    }
    /// Where to look for its own lines, and for every other one.
    pub fn probes(&self) -> Vec<Vec<f64>> { self.along(&self.lines, &MIDDLE) }
    pub fn off_probes(&self) -> Vec<Vec<f64>> { self.along(&self.off, &MOST) }
    pub fn off(&self) -> usize { self.off.len() }
    /// The passives each of `probes` and `off_probes` lies between, the lower number first.
    pub fn lines(&self) -> Vec<(u64, u64)> { self.lines.iter().map(Line::ends).collect() }
    pub fn off_lines(&self) -> Vec<(u64, u64)> { self.off.iter().map(Line::ends).collect() }

    /// `lit`: of `probes`; `off`: of `off_probes`. Fewer count as dark.
    pub fn found(&self, lit: &[bool], off: &[bool]) -> Found {
        let is = |all: &[bool], i: usize| all.get(i) == Some(&true);
        let mine: Vec<&Line> = self.lines.iter().enumerate().filter(|(i, _)| is(lit, *i)).map(|l| l.1).collect();
        let others: Vec<&Line> = self.off.iter().enumerate().filter(|(i, _)| is(off, *i)).map(|l| l.1).collect();
        let ends = |all: &[&Line]| all.iter().flat_map(|l| [l.a, l.b]).collect::<Vec<_>>();
        let mut taken: HashSet<u64> = ends(&mine).into_iter().collect();
        taken.extend(self.nodes.iter().chain(&self.asc).filter(|id| self.dot(**id).is_some_and(|d| matches!(d.kind, Kind::Start | Kind::AscStart))));
        taken.extend(self.plan.start);
        // One reached off the plan's own lines, by another way or right from the start, is taken all the same.
        let nodes: HashSet<u64> = self.nodes.iter().copied().collect();
        taken.extend(ends(&others).into_iter().filter(|id| nodes.contains(id)));
        // The atlas's start hides its own lines under its art: a passive beside it with another lit line hangs on it.
        let mut by_start = vec![];
        if let Some(start) = self.plan.start {
            let lit: HashSet<u64> = ends(&mine).into_iter().chain(ends(&others)).collect();
            let near = |d: &Dot| d.id != start && (d.out.contains(&start) || self.dot(start).is_some_and(|s| s.out.contains(&d.id)));
            for d in self.plan.tree.dots.values().filter(|d| lit.contains(&d.id) && near(d)) { if self.keep.contains(&d.id) { taken.insert(d.id); } else { by_start.push(d.id) } }
        }
        // To refund: what lit lines join to something that is surely taken. A lit line on its own is the game's
        // golden art, or a branch that leaves the screen.
        let mut next: HashMap<u64, Vec<u64>> = HashMap::new();
        for l in &others { next.entry(l.a).or_default().push(l.b); next.entry(l.b).or_default().push(l.a); }
        let mut to_go: Vec<u64> = taken.iter().chain(&self.starts).chain(&by_start).copied().filter(|id| next.contains_key(id)).collect();
        let mut reached: HashSet<u64> = to_go.iter().copied().collect();
        while let Some(id) = to_go.pop() { for m in next.get(&id).into_iter().flatten() { if reached.insert(*m) { to_go.push(*m) } } }
        let mut refund: HashSet<u64> = reached.into_iter().filter(|id| !taken.contains(id) && !self.starts.contains(id) && !self.keep.contains(id)).collect();
        refund.extend(by_start);
        let refund_lines = others.into_iter().filter(|l| refund.contains(&l.a) || refund.contains(&l.b)).copied().collect();
        let left = |all: &[u64]| all.iter().filter(|id| !taken.contains(id)).count();
        Found { left: left(&self.nodes), left_asc: left(&self.asc), taken, refund, refund_lines }
    }

    /// As crates/over draws them. `view`: where the tree is on the screen.
    pub fn marks(&self, f: &Found, view: Value) -> Value {
        const TAKE: &str = "rgba(70, 215, 255, 0.95)";
        const REFUND: &str = "rgba(235, 64, 52, 0.95)";
        let atlas = self.plan.inks.is_some();
        let line = |l: &Line| match (l.arc, self.dot(l.a), self.dot(l.b)) { (Some(c), ..) => json!([c.x, c.y, c.r, c.from, c.to]), (None, Some(a), Some(b)) => json!([a.x, a.y, b.x, b.y]), _ => Value::Null };
        let rings = |all: &[&Dot]| all.iter().map(|d| json!([d.x, d.y, d.size()])).collect::<Vec<_>>();
        let lines: Vec<&Line> = self.lines.iter().filter(|l| !f.taken.contains(&l.a) || !f.taken.contains(&l.b)).collect();
        let dots: Vec<&Dot> = self.nodes.iter().chain(&self.asc).filter(|id| !f.taken.contains(id)).filter_map(|id| self.dot(*id)).collect();
        let mut strokes = vec![];
        match &self.plan.inks {
            None => {
                let (big, small): (Vec<&Dot>, Vec<&Dot>) = dots.into_iter().partition(|d| d.big());
                strokes.push(json!({ "colour": "rgba(70, 215, 255, 0.9)", "lines": lines.into_iter().map(line).collect::<Vec<_>>() }));
                strokes.push(json!({ "colour": TAKE, "rings": rings(&small) }));
                strokes.push(json!({ "colour": "rgba(255, 220, 90, 0.95)", "rings": rings(&big) }));
            }
            Some(inks) => {
                let ink = |id: u64| inks.of.get(&id).unwrap_or(&inks.none);
                // A line is of the passive it leads to, else of the one it comes from.
                let mut by: IndexMap<&String, Vec<Value>> = IndexMap::new();
                for l in lines { by.entry(if inks.of.contains_key(&l.b) { ink(l.b) } else { ink(l.a) }).or_default().push(line(l)) }
                strokes.extend(by.into_iter().map(|(c, l)| json!({ "colour": c, "lines": l })));
                let mut by: IndexMap<(&String, bool), Vec<&Dot>> = IndexMap::new();
                for d in dots { by.entry((ink(d.id), matches!(d.kind, Kind::Notable | Kind::Key))).or_default().push(d) }
                strokes.extend(by.into_iter().map(|((c, bold), all)| json!({ "colour": c, "bold": bold, "rings": rings(&all) })));
            }
        }
        if !f.refund.is_empty() {
            let mut all: Vec<&Dot> = f.refund.iter().filter_map(|id| self.dot(*id)).collect();
            all.sort_by_key(|d| d.id);
            strokes.push(json!({ "colour": REFUND, "lines": f.refund_lines.iter().map(line).collect::<Vec<_>>() }));
            strokes.push(json!({ "colour": REFUND, "rings": rings(&all), "cross": true }));
        }
        let s = &self.plan.stages[self.stage];
        let mut count = if f.left > 0 { format!("{} to take", f.left) } else if atlas { "Strategy done".into() } else { "Tree done".into() };
        if f.left_asc > 0 { count += &format!(" · {} ascendancy", f.left_asc) }
        let mut words = vec![json!({ "text": count })];
        if !f.refund.is_empty() { words.push(json!({ "text": format!(" · {} to refund", f.refund.len()), "colour": "rgb(235, 64, 52)" })) }
        if !s.title.is_empty() { words.push(json!({ "text": format!(" · {}", s.title) })) }
        // Below the buttons at the top of each of the game's trees.
        let top = if atlas { 250. } else { 305. } / 1440.;
        json!({ "view": view, "strokes": strokes, "note": { "top": top, "line": words, "under": s.under.iter().map(|(t, c)| json!({ "text": t, "colour": c })).collect::<Vec<_>>(), "underBold": atlas } })
    }
}
