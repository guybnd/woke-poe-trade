//! A PoE 2 gem's numbers at each level: a column for each number that changes.
use super::*;
use std::collections::BTreeMap;
use woke_core::data::Records;
use woke_net::js::num;
use woke_search_rows::{Cell, Head, Table, TableRow};

#[derive(Clone, Default, Deserialize)]
#[serde(default)]
pub struct Level { cost: String, reserve: String, cooldown: Option<f64>, damage: Option<f64>, speed: Option<f64>, lines: Vec<String> }
#[derive(Default, Deserialize)]
#[serde(default)]
pub struct Levels { #[serde(rename = "static")] pub fixed: Vec<String>, /** The character level each gem level needs. */ requires: Option<Vec<f64>>, /** Str, Dex and Int, in percent. */ attributes: Vec<u32>, levels: HashMap<String, Level> }
/// `requires`: of a gem without its own.
struct File { gems: Option<Records>, requires: Vec<f64> }
impl Levels {
    pub fn of(w: &World, gem: &str) -> Option<Levels> {
        #[derive(Default, Deserialize)]
        struct Shared { #[serde(default)] requires: Vec<f64> }
        let file = w.kept(|w| File { gems: w.records("poe2/gem-levels.json", Some("gems")), requires: w.json::<Shared>("poe2/gem-levels.json").requires });
        let mut l: Levels = file.gems.as_ref()?.get(gem)?;
        if l.requires.is_none() && !file.requires.is_empty() { l.requires = Some(file.requires.clone()) }
        Some(l)
    }
    fn all(&self) -> BTreeMap<u32, &Level> { self.levels.iter().filter_map(|(l, v)| Some((l.parse().ok()?, v))).collect() }
    /// The lowest level a gem of this tier can be; none for one whose numbers don't change.
    pub fn least(&self, tier: Option<u32>) -> Option<u32> {
        let all = self.all();
        let (first, last) = (*all.first_key_value()?.0, *all.last_key_value()?.0);
        (all.len() > 1).then(|| last.min(first.max(tier.unwrap_or(1))))
    }
}

/// What the game works out in its code for a share of the requirement; it matches every gem the wiki lists.
fn attribute(level: f64, percent: u32) -> f64 {
    let (a, b) = match percent { 100 => (1.7, 4.), 75 => (1.31, 4.1), 50 => (0.91, 4.), 25 => (0.48, 4.4), _ => return 0. };
    let n = (level * a + b + 0.5).floor();
    if level == 0. || n < 8. { 0. } else { n }
}

fn numbers() -> &'static regex::Regex { re!(r"-?[0-9]+(?:\.[0-9]+)?") }
/// "36% reduced" is -36% increased.
fn signed(t: &str) -> String {
    let t = re!(r"\bevery second\b").replace_all(t, "every 1 seconds");
    let t = re!(r"([0-9]+(?:\.[0-9]+)?)% reduced").replace_all(&t, "-$1% increased");
    re!(r"([0-9]+(?:\.[0-9]+)?)% less").replace_all(&t, "-$1% more").into_owned()
}
/// "Grants a Frenzy Charge" is 1 of them.
fn counted(t: &str) -> String { re!(r"\b(?:a|an) ([A-Z])").replace_all(t, "1 $1").into_owned() }
/// A line's wording, whatever its numbers, and one or many.
fn wording(t: &str) -> String {
    let t = counted(&signed(t));
    let t = numbers().replace_all(&t, "#");
    re!(r"(\w)s\b").replace_all(&re!(r"oes\b").replace_all(&t, "o"), "$1").into_owned()
}
fn unit(shape: &str) -> &'static str {
    match re!(r"#(%| metres?\b| seconds?\b)?").captures(shape).and_then(|m| m.get(1)).map_or("", |m| m.as_str()) { "" => "", "%" => "%", u if u.starts_with(" m") => " m", _ => " s" }
}

struct Column { pre: Option<String>, head: String, title: Option<String>, cells: Vec<String> }
fn varies(cells: &[String]) -> bool { cells.iter().any(|c| *c != cells[0]) }
/// `from`: the lowest level it can be. Past 20 it takes a corruption, or more levels: folded away.
pub fn table(g: &Levels, from: u32) -> Option<Section> {
    const NATURAL: u32 = 20;
    let levels: Vec<(u32, &Level)> = g.all().into_iter().filter(|l| l.0 >= from).collect();
    if levels.len() < 2 { return None }
    let mut cols: Vec<Column> = vec![];
    let mut add = |head: &str, cell: &dyn Fn(u32, &Level) -> String| {
        let cells: Vec<String> = levels.iter().map(|(l, r)| cell(*l, r)).collect();
        if varies(&cells) { cols.push(Column { pre: None, head: head.into(), title: None, cells }) }
    };
    let needs = g.requires.as_deref().unwrap_or_default();
    // The game's list stops at 20.
    let level = |l: u32| needs.get((l as usize).min(needs.len().saturating_sub(1))).copied().unwrap_or(0.);
    add("Char level", &|l, _| if g.requires.is_some() { num(level(l).max(1.)) } else { String::new() });
    let full = |n: f64| if n == 0. { String::new() } else { num(n) };
    for (p, name) in g.attributes.iter().zip(["Str", "Dex", "Int"]).filter(|a| *a.0 > 0) { add(name, &|l, _| full(attribute(level(l), *p))) }
    let mana = levels.iter().all(|(_, r)| r.cost.is_empty() || r.cost.ends_with(" Mana"));
    add(if mana { "Mana" } else { "Cost" }, &|_, r| if mana { r.cost.strip_suffix(" Mana").unwrap_or("").into() } else { r.cost.clone() });
    add("Reserves", &|_, r| r.reserve.clone());
    add("Cooldown", &|_, r| r.cooldown.filter(|c| *c != 0.).map_or(String::new(), |c| format!("{} s", num(c))));
    let percent = |n: Option<f64>| n.map_or(String::new(), |n| format!("{}%", num(n)));
    add("Damage", &|_, r| percent(r.damage));
    add("Speed", &|_, r| percent(r.speed));
    // Each line by its wording, with the most numbers any level has in it.
    let count = |t: &str| numbers().find_iter(t).count();
    let mut shapes: Vec<(String, String, usize)> = vec![];
    for t in levels.iter().flat_map(|l| &l.1.lines) {
        let (key, own) = (wording(t), signed(t));
        let at = shapes.iter().position(|s| s.0 == key).unwrap_or_else(|| { shapes.push((key, String::new(), 0)); shapes.len() - 1 });
        let most = count(&own).max(shapes[at].2);
        let text = if count(&own) < most { counted(&own) } else { own };
        (shapes[at].1, shapes[at].2) = (numbers().replace_all(&text, "#").into_owned(), most);
    }
    let mut lines: Vec<(String, Vec<String>)> = vec![];
    for (key, shape, most) in shapes {
        let cells: Vec<String> = levels.iter().map(|(_, r)| {
            let Some(raw) = r.lines.iter().find(|l| wording(l) == key) else { return String::new() };
            let own = signed(raw);
            let own = if count(&own) < most { counted(&own) } else { own };
            let n: Vec<&str> = numbers().find_iter(&own).map(|m| m.as_str()).collect();
            match &n[..] {
                [] => String::new(),
                [a, b] if shape.contains("# to #") => if a == b { a.to_string() } else { format!("{a}–{b}") },
                [first, rest @ ..] => std::iter::once(format!("{first}{}", unit(&shape))).chain(rest.iter().map(|n| n.to_string())).collect::<Vec<_>>().join(" / "),
            }
        }).collect();
        if !varies(&cells) { continue }
        // Lines with the same numbers share a column.
        match lines.iter_mut().find(|l| l.1 == cells) { Some(l) => l.0 += &format!(" · {shape}"), None => lines.push((shape, cells)) }
    }
    cols.extend(lines.into_iter().map(|(title, cells)| {
        let first = title.split(" · ").next().unwrap_or("");
        // "Vines: Deals # to #": the part on a small line of its own.
        let (pre, head) = re!(r"^([^:]{1,30}): (.+)$").captures(first).map_or((None, first.to_string()), |m| (Some(m[1].to_string()), m[2].to_string()));
        Column { pre, head, title: Some(title), cells }
    }));
    if cols.is_empty() { return None }
    let natural = levels.iter().filter(|l| l.0 <= NATURAL).count();
    // One that holds still for half the levels and then steps is lit where it does.
    let steps: Vec<Vec<usize>> = cols.iter().map(|c| {
        let at: Vec<usize> = (1..natural).filter(|i| c.cells[*i] != c.cells[i - 1]).collect();
        if at.len() * 2 <= natural.saturating_sub(1).max(1) { at } else { vec![] }
    }).collect();
    let head = std::iter::once(Head::from("Level")).chain(cols.iter().zip(&steps).map(|(c, at)| {
        if at.is_empty() && c.title.is_none() { return Head::Text(c.head.clone()) }
        let sub = (!at.is_empty()).then(|| format!("steps at {}{}", at.iter().take(6).map(|i| levels[*i].0.to_string()).collect::<Vec<_>>().join(" "), if at.len() > 6 { " …" } else { "" }));
        Head::Full { pre: c.pre.clone(), text: c.head.clone(), title: c.title.clone(), sub }
    })).collect();
    let rows = levels.iter().enumerate().map(|(i, (l, _))| TableRow { level: Some(*l), ..TableRow::new(std::iter::once(Cell::from(l.to_string())).chain(cols.iter().zip(&steps).map(|(c, at)| {
        let t = &c.cells[i];
        let lit = !t.is_empty() && !at.is_empty() && i > 0 && *t != c.cells[i - 1];
        Cell::Full { text: if t.is_empty() { "–".into() } else { t.clone() }, sub: None, items: vec![], hi: lit }
    })).collect()) }).collect();
    let fold = (natural > 0 && natural < levels.len()).then_some(natural);
    Some(Section::table(Table { head, rows, numeric: true, fold, fold_label: fold.map(|_| format!("Levels {} to {}", NATURAL + 1, levels[levels.len() - 1].0)), ..Table::default() }).label("By level"))
}
