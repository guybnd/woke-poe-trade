//! Prices found by typing part of a name, as today's app matches, groups and
//! orders them (woke/search/search.ts).
use super::book::PriceBook;
use std::collections::{HashMap, HashSet};
use unicode_normalization::{UnicodeNormalization, char::is_combining_mark};

/// A shorter query finds nothing.
const MIN_QUERY: usize = 2;

/// Tens of thousands of rows, a price per item level and influence: no use in a list.
const LEFT_OUT: &str = "BaseType";

/// Latin letters lose their accents; other scripts stay whole.
fn fold(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.to_lowercase().chars() {
        match c {
            '\'' | '’' => {}
            '\u{c0}'..='\u{24f}' => out.extend(c.nfd().filter(|c| !is_combining_mark(*c))),
            c => out.push(c),
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// 0: the name starts with it. 1: every word of it starts a word. 2: it is inside.
fn rank(name: &str, query: &str) -> Option<u8> {
    if name.starts_with(query) {
        return Some(0);
    }
    let mut parts = query.split(' ');
    if !parts.clone().all(|p| name.contains(p)) {
        return None;
    }
    let starts = |p: &str| name.split(|c: char| !c.is_alphanumeric()).any(|w| w.starts_with(p));
    Some(if parts.all(starts) { 1 } else { 2 })
}

/// One item with all its prices, the dearest first.
#[derive(Clone, Debug, PartialEq)]
pub struct Group {
    pub kind: String,
    pub ns: &'static str,
    pub name: String,
    folded: String,
    pub prices: Vec<(Option<String>, f64)>,
}
impl Group {
    pub fn high(&self) -> f64 { self.prices.first().map_or(0., |p| p.1) }
    pub fn low(&self) -> f64 { self.prices.last().map_or(0., |p| p.1) }
}

/// Every name in a price book. Reading all rows takes a moment: make it off the main thread.
#[derive(Default)]
pub struct Names(Vec<Group>);
impl Names {
    pub fn of(book: &PriceBook) -> Names {
        let mut groups: Vec<Group> = vec![];
        let mut at: HashMap<(String, String), usize> = HashMap::new();
        // poe.ninja sends some rows twice.
        let mut seen: HashSet<(usize, Option<String>)> = HashSet::new();
        for block in book.blocks.iter().filter(|b| !b.lookup_only && b.kind != LEFT_OUT) {
            for row in book.rows(block) {
                let i = *at.entry((block.kind.clone(), row.name.clone())).or_insert_with(|| {
                    groups.push(Group { kind: block.kind.clone(), ns: block.ns, folded: fold(&row.name), name: row.name.clone(), prices: vec![] });
                    groups.len() - 1
                });
                let variant = row.variant.filter(|v| !v.is_empty());
                if seen.insert((i, variant.clone())) {
                    groups[i].prices.push((variant, row.chaos));
                }
            }
        }
        for g in &mut groups {
            g.prices.sort_by(|a, b| b.1.total_cmp(&a.1));
        }
        Names(groups)
    }

    pub fn find(&self, query: &str, limit: usize) -> Vec<Group> {
        let query = fold(query);
        if query.chars().count() < MIN_QUERY {
            return vec![];
        }
        let mut hits: Vec<(u8, &Group)> = self.0.iter().filter_map(|g| Some((rank(&g.folded, &query)?, g))).collect();
        hits.sort_by(|a, b| a.0.cmp(&b.0).then(b.1.high().total_cmp(&a.1.high())).then_with(|| a.1.folded.cmp(&b.1.folded)));
        hits.into_iter().take(limit).map(|h| h.1.clone()).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(poe2: bool) -> Names {
        let text = r#"{"lines":[
            {"type":"Currency","lines":[{"name":"Chaos Orb","chaos":1},{"name":"Essence Shard","chaos":0.02}]},
            {"type":"Currency","lines":[{"name":"Chaos Orb","chaos":1}],"more":1},
            {"type":"UniqueAccessory","lines":[{"name":"Mageblood","variant":"4 Flasks","chaos":40000},{"name":"Mageblood","variant":"5 Flasks","chaos":90000},{"name":"Mageblood","variant":"4 Flasks","chaos":40000}]},
            {"type":"UniqueArmour","lines":[{"name":"Kaom's Heart","chaos":15},{"name":"Black Mórrigan","chaos":3}]},
            {"type":"SkillGem","lines":[{"name":"Minion Damage Support","variant":"20","chaos":5}]},
            {"type":"ValdoMap","lines":[{"name":"Mage Map","chaos":5}]}]}"#;
        Names::of(&PriceBook::read(text.replace("\n            ", ""), "Test", poe2, 0.).unwrap())
    }
    fn found(q: &str) -> Vec<String> { names(false).find(q, 5).into_iter().map(|g| g.name).collect() }

    #[test]
    fn names_match_as_today() {
        assert_eq!(found("mage"), ["Mageblood", "Minion Damage Support"]);
        assert_eq!(found("KAOMS  heart"), ["Kaom's Heart"]);
        assert_eq!(found("morrigan"), ["Black Mórrigan"]);
        assert_eq!(found("dam min"), ["Minion Damage Support"]);
        assert!(found("m").is_empty() && found("mirror").is_empty());
    }
    #[test]
    fn one_line_an_item_with_its_range() {
        for poe2 in [false, true] {
            let all = names(poe2).find("mageblood", 5);
            assert_eq!((all.len(), all[0].prices.len(), all[0].low(), all[0].high()), (1, 2, 40000., 90000.));
            assert_eq!(names(poe2).find("chaos", 5)[0].prices, [(None, 1.)]);
        }
    }
}
