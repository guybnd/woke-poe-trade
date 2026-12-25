//! What a passive tree adds up to, and finding nodes by what they say. Only the tree
//! itself: ascendancy has its own points and would swamp the sums (tree-totals.ts).
use crate::passives::{Kind, Node};
use indexmap::IndexMap;
use regex::Regex;
use std::sync::{Arc, LazyLock};
use woke_base::num::round;
use woke_base::text::trim;
use woke_net::js::num;

macro_rules! re { ($name:ident, $text:literal) => { static $name: LazyLock<Regex> = LazyLock::new(|| Regex::new($text).unwrap()); } }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Group { Pools, Resistances, Crit, Speed, Damage, Defence, Other }
impl Group {
    pub const ALL: [(Group, &str); 7] = [(Group::Pools, "Attributes and pools"), (Group::Resistances, "Resistances"), (Group::Crit, "Critical strikes"), (Group::Speed, "Speed"), (Group::Damage, "Damage"), (Group::Defence, "Defence"), (Group::Other, "Other")];
    /// The first that fits, so a line about two things lands where it's most of use:
    /// penetration is damage, damage taken or leeched is defence.
    fn of(text: &str) -> Group {
        re!(RES, r"Resistances?(?-u:\b)");
        re!(POOLS, r"^(to )?(Strength|Dexterity|Intelligence|all Attributes)(?-u:\b)|maximum (Life|Mana|Energy Shield)(?-u:\b)");
        re!(DEFENCE, r"Armour|Evasion|Block|Suppress|Recovery|Regenerat|Leech|Recoup|Damage taken|taken as");
        re!(SPEED, r"Speed(?-u:\b)");
        if text.contains("Penetrat") { Group::Damage } else if RES.is_match(text) { Group::Resistances } else if text.contains("Critical") { Group::Crit } else if POOLS.is_match(text) { Group::Pools }
        else if DEFENCE.is_match(text) { Group::Defence } else if SPEED.is_match(text) { Group::Speed } else if text.contains("Damage") { Group::Damage } else { Group::Other }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct Total {
    /// "115%", "+300"; empty when the number can't stand apart from the text.
    pub amount: String,
    pub text: String,
    /// The line as the game words it, for searching.
    pub search: String,
    pub group: Group,
    /// The nodes it comes from, to light them.
    pub ids: Vec<u64>,
}
/// PoB wraps long lines: one that starts in lower case, or with a number that isn't a
/// percentage of something, carries on the one before.
fn lines(stat: &str) -> Vec<String> {
    re!(PERCENT, r"^[0-9]+(\.[0-9]+)?%");
    let mut out: Vec<String> = vec![];
    for l in stat.split('\n').map(trim).filter(|l| !l.is_empty()) {
        let on = l.starts_with(|c: char| c.is_ascii_lowercase()) || l.starts_with(|c: char| c.is_ascii_digit()) && !PERCENT.is_match(l);
        match out.last_mut().filter(|_| on) { Some(last) => { last.push(' '); last.push_str(l) } None => out.push(l.into()) }
    }
    out
}
/// `nodes`: those of the tree, each once.
pub fn totals<'a>(nodes: impl Iterator<Item = &'a Arc<Node>>) -> Vec<Total> {
    re!(NUMBER, r"[0-9]+(?:\.[0-9]+)?");
    re!(LEADING, r"^([+-]?)([0-9]+(?:\.[0-9]+)?)(%?)\s+(.*)$");
    struct Sum { plus: bool, sum: f64, line: String, ids: Vec<u64> }
    let (mut leading, mut inside, mut plain) = (IndexMap::<(bool, String), Sum>::new(), IndexMap::<String, Sum>::new(), IndexMap::<String, Vec<u64>>::new());
    for n in nodes.filter(|n| n.kind != Kind::Asc) {
        for line in n.stats.iter().flat_map(|s| lines(s)) {
            let value = |s: &str| s.parse::<f64>().unwrap_or(0.);
            if let Some(m) = LEADING.captures(&line).filter(|m| !NUMBER.is_match(&m[4])) {
                // The sign is of the number: +3% and -10% of one thing add up.
                let row = leading.entry((&m[3] == "%", m[4].into())).or_insert_with(|| Sum { plus: false, sum: 0., line: line.clone(), ids: vec![] });
                row.plus |= &m[1] == "+";
                row.sum += if &m[1] == "-" { -value(&m[2]) } else { value(&m[2]) };
                row.ids.push(n.id);
                continue
            }
            // One number in the middle adds up in its place: "Sword Attacks deal 12% ..".
            let mut found = NUMBER.find_iter(&line);
            match (found.next(), found.next()) {
                (Some(m), None) => {
                    let row = inside.entry(NUMBER.replace_all(&line, "#").into_owned()).or_insert_with(|| Sum { plus: false, sum: 0., line: line.clone(), ids: vec![] });
                    row.sum += value(m.as_str());
                    row.ids.push(n.id);
                }
                _ => plain.entry(line).or_default().push(n.id),
            }
        }
    }
    let shown = |n: f64| num(round(n * 100.) / 100.);
    let mut lead: Vec<_> = leading.into_iter().collect();
    lead.sort_by(|a, b| b.1.sum.abs().total_cmp(&a.1.sum.abs()));
    lead.into_iter().map(|((percent, rest), r)| Total {
        amount: format!("{}{}{}", if r.plus && round(r.sum * 100.) > 0. { "+" } else { "" }, shown(r.sum), if percent { "%" } else { "" }),
        text: rest.strip_prefix("to ").unwrap_or(&rest).into(), search: r.line, group: Group::of(&rest), ids: r.ids,
    }).chain(inside.into_values().map(|r| { let text = NUMBER.replace_all(&r.line, regex::NoExpand(&shown(r.sum))).into_owned(); Total { amount: String::new(), search: text.clone(), text, group: Group::of(&r.line), ids: r.ids } }))
        .chain(plain.into_iter().map(|(line, ids)| Total { amount: String::new(), text: if ids.len() > 1 { format!("{line} ({} times)", ids.len()) } else { line.clone() }, group: Group::of(&line), search: line, ids })).collect()
}
impl Total { /** `q`: trimmed, in lower case. */ pub fn fits(&self, q: &str) -> bool { q.is_empty() || format!("{} {} {}", self.amount, self.text, self.search).to_lowercase().contains(q) } }
/// Every node whose name or text has it, to light them. One letter would light half the tree.
pub fn matching<'a>(nodes: impl Iterator<Item = &'a Arc<Node>>, typed: &str) -> Vec<u64> {
    re!(BREAK, r"\s*\n\s*");
    let q = trim(typed).to_lowercase();
    if woke_base::text::utf16(&q) < 2 { return vec![] }
    nodes.filter(|n| !matches!(n.kind, Kind::Asc | Kind::AscStart | Kind::Start) && (n.name.to_lowercase().contains(&q) || n.stats.iter().any(|s| BREAK.replace_all(s, " ").to_lowercase().contains(&q)))).map(|n| n.id).collect()
}
