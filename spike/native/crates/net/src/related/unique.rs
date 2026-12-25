//! What the side list shows about a checked unique: its versions, its Foulborn
//! kinds against a plain copy, the Vestigial mod it leaves (and the uniques a
//! Vestigial implicit comes from), and whether an Orb of Chance makes it.

use super::tips::{Drop, Tips, UniqueRow, UniqueTip};
use super::{locale_cmp, re};
use std::collections::{BTreeMap, HashMap, HashSet};
use unicode_normalization::UnicodeNormalization;

/// Past these the data lists a pool to roll from, not one item's mods.
pub const MOST_IMPLICITS: usize = 4;
pub const MOST_EXPLICITS: usize = 12;
/// More uniques than this leave the same Vestigial mod: too vague to name.
const MOST_SOURCES: usize = 4;
const NOT_A_MOD: &str = "Item sells for much more to vendors";

/// "[Keyword|Shown]" and "[Keyword]" are links in the data, plain text in game.
pub fn plain_line(line: &str) -> String {
    if !line.contains('[') {
        return line.into();
    }
    let shown = re!(r"\[([^\]|]*)\|([^\]]*)\]").replace_all(line, "$2");
    re!(r"\[([^\]]*)\]").replace_all(&shown, "$1").into_owned()
}

/// A line with its numbers taken out: two rolls of one mod read the same.
pub fn mod_shape(line: &str) -> String {
    re!(r"[+-]?\(-?[\d.]+-[\d.]+\)|[+-]?\d+(?:\.\d+)?").replace_all(&plain_line(line), "#").to_lowercase()
}

/// A line of the game's advanced copy as the data writes it.
pub fn item_line(line: &str) -> String {
    let line = line.trim();
    let line = re!(r" \((?:implicit|crafted|fractured|enchant)\)$").replace(line, "");
    let line = line.strip_suffix(" — Unscalable Value").unwrap_or(&line);
    // "22(15-30)%": the rolled value goes, its range stays.
    re!(r"[+-]?\d+(?:\.\d+)?(\(-?[\d.]+-[\d.]+\))").replace_all(line, "$1").into_owned()
}

/// The lines under "{ Vestigial Implicit Modifier }", without the keyword
/// reminders the copy prints under a mod.
pub fn vestigial_lines(raw: &str) -> Vec<String> {
    let (mut out, mut inside) = (vec![], false);
    for line in raw.lines() {
        if line.starts_with('{') {
            inside = line.contains("Vestigial Implicit Modifier");
        } else if line.starts_with("--------") {
            inside = false;
        } else if inside {
            let text = item_line(line);
            if !text.is_empty() && !(text.starts_with('(') && text.ends_with(')')) { out.push(text) }
        }
    }
    out
}

/// Path of Building and the game word skill mods apart: drop the words that differ.
fn gem_wording(line: &str) -> String {
    let mut l = plain_line(line).trim().to_string();
    if l.to_lowercase().contains("supported by ")
        && let Some(cut) = l.strip_suffix(" Support")
    {
        l = cut.into();
    }
    if l.to_lowercase().starts_with("grants ") {
        l = re!(r"^Grants Level [+-]?\d+ ").replace(&l, "Grants ").into_owned();
        if let Some(cut) = l.strip_suffix(" Skill") { l = cut.into() }
    }
    l
}

fn shape_key<'a>(lines: impl Iterator<Item = &'a str>, f: fn(&str) -> String) -> Vec<String> {
    let mut k: Vec<String> = lines.map(|l| f(&gem_wording(l))).collect();
    k.sort_unstable();
    k
}

/// The uniques whose Vestigial mod reads as these lines: by its exact numbers,
/// else, when no unique leaves those, with numbers aside.
pub fn vestigial_sources(lines: &[String], vestigial: &BTreeMap<String, Vec<Vec<String>>>, me: &str, same_slot: impl Fn(&str) -> bool) -> Vec<String> {
    if lines.is_empty() {
        return vec![];
    }
    let find = |f: fn(&str) -> String| {
        let want = shape_key(lines.iter().map(String::as_str), f);
        let has = |mods: &Vec<Vec<String>>| mods.iter().any(|m| shape_key(m.iter().flat_map(|l| l.split('\n')), f) == want);
        let mut out: Vec<String> = vestigial.iter().filter(|(n, mods)| *n != me && has(mods) && same_slot(n)).map(|(n, _)| n.clone()).collect();
        out.sort_by(|a, b| locale_cmp(a, b));
        out
    };
    let mut out = find(|l| l.trim().to_lowercase());
    if out.is_empty() { out = find(mod_shape) }
    if out.len() <= MOST_SOURCES { out } else { vec![] }
}

// ---- Foulborn ----

#[derive(Clone, Debug, PartialEq)]
pub struct Foul {
    /// poe.ninja's name for the kind ("Aura Effect").
    pub name: Option<String>,
    pub adds: Vec<String>,
    pub replaces: Vec<String>,
    pub chaos: Option<f64>,
    /// Its price over a plain copy's.
    pub ratio: Option<f64>,
    /// The checked item is this kind.
    pub own: bool,
}

fn lines_of(r: &UniqueRow) -> impl Iterator<Item = &String> {
    r.i.iter().chain(&r.e)
}
fn shape_counts(r: &UniqueRow) -> HashMap<String, usize> {
    let mut out = HashMap::new();
    lines_of(r).for_each(|l| *out.entry(mod_shape(l)).or_default() += 1);
    out
}
/// Lines with no counterpart left, each counterpart used once.
fn unmatched<'a>(r: &'a UniqueRow, counts: &HashMap<String, usize>) -> Vec<&'a String> {
    let mut left = counts.clone();
    lines_of(r).filter(|l| match left.get_mut(&mod_shape(l)) {
        Some(n) if *n > 0 => { *n -= 1; false }
        _ => true,
    }).collect()
}

/// `prices`: poe.ninja's Foulborn rows, a variant each. `raw`: the item's copy.
pub fn foulborn(tips: &Tips, name: &str, is_foulborn: bool, raw: &str, prices: &[(Option<String>, f64)], plain: Option<f64>) -> Vec<Foul> {
    let Some(foul) = tips.uniques.get(&format!("Foulborn {name}")) else { return vec![] };
    let plain_rows = tips.uniques.get(name).map_or(&[][..], |t| &t.v);
    let shapes: HashSet<String> = raw.lines().map(|l| mod_shape(&item_line(l))).collect();
    let kinds: Vec<&UniqueRow> = foul.v.iter().filter(|r| !r.m.is_empty()).collect();
    let mut out: Vec<Foul> = kinds.iter().map(|r| {
        let kept = shape_counts(r);
        // The plain version this copy came from: the same name, else the one
        // sharing most of its lines.
        let shared = |p: &UniqueRow| lines_of(p).count() - unmatched(p, &kept).len();
        let most = || {
            let top = plain_rows.iter().map(shared).max()?;
            plain_rows.iter().find(|p| shared(p) == top)
        };
        let from = plain_rows.iter().find(|p| p.n.is_some() && p.n == r.n).or_else(most);
        let row = prices.iter().find(|(v, _)| r.n.is_some() && *v == r.n).or_else(|| prices.first().filter(|_| kinds.len() == 1 && prices.len() == 1));
        let chaos = row.map(|(_, c)| *c);
        let adds: Vec<String> = r.m.iter().map(|l| plain_line(l)).collect();
        Foul {
            name: r.n.clone(),
            own: is_foulborn && adds.iter().flat_map(|a| a.split('\n')).all(|l| shapes.contains(&mod_shape(l))),
            replaces: from.map_or(vec![], |p| unmatched(p, &kept).into_iter().filter(|l| *l != NOT_A_MOD).map(|l| plain_line(l)).collect()),
            adds,
            chaos,
            ratio: chaos.zip(plain.filter(|p| *p > 0.0)).map(|(c, p)| c / p),
        }
    }).collect();
    // A copy is one kind at most: of two that match, the one with more mods.
    let most = out.iter().filter(|k| k.own).map(|k| k.adds.len()).max();
    let mut kept = false;
    for k in out.iter_mut().filter(|k| k.own) {
        k.own = Some(k.adds.len()) == most && !kept;
        kept |= k.own;
    }
    out
}

/// The mods this unique leaves on another of its slot.
pub fn vestigial_of(tips: &Tips, name: &str) -> Vec<Vec<String>> {
    // Path of Building writes "Doppelganger Guise" for the game's "Doppelgänger Guise".
    let folded = || name.nfd().filter(|c| !('\u{300}'..='\u{36f}').contains(c)).collect::<String>();
    tips.vestigial.get(name).or_else(|| tips.vestigial.get(&folded())).cloned().unwrap_or_default()
}

/// The trade site's search texts for a mod: "#% to Chaos Resistance", and the signed form.
pub fn stat_match_texts(line: &str) -> Vec<String> {
    let plain = plain_line(line);
    let unsigned = re!(r"[+-]?\(-?[\d.]+-[\d.]+\)").replace_all(&plain, "#");
    let unsigned = re!(r"[+-]?\d+(?:\.\d+)?").replace_all(&unsigned, "#").into_owned();
    let signed = re!(r"\(-?[\d.]+-[\d.]+\)").replace_all(&plain, "#");
    let signed = re!(r"\d+(?:\.\d+)?").replace_all(&signed, "#").into_owned();
    if unsigned == signed { vec![unsigned] } else { vec![unsigned, signed] }
}

// ---- versions ----

#[derive(Clone, Debug, PartialEq)]
pub struct Version {
    /// poe.ninja's variant.
    pub variant: String,
    /// The variant without the unique's one base.
    pub label: String,
    /// The data's name for it ("Fire"), whose mods a check of it takes.
    pub tip_variant: Option<String>,
    /// Lines only this version has.
    pub lines: Vec<String>,
    pub chaos: f64,
    pub own: bool,
}

fn is_link(part: &str) -> bool {
    matches!(part.as_bytes(), [d, b'L'] if d.is_ascii_digit())
}

/// A unique's poe.ninja rows as versions, linked ones left out: two or more, or none.
pub fn versions(tip: Option<&UniqueTip>, rows: &[(Option<String>, f64)], own: Option<&str>, one_base: Option<&str>) -> Vec<Version> {
    let known: Vec<&UniqueRow> = tip.map_or(vec![], |t| t.v.iter().filter(|r| r.i.len() <= MOST_IMPLICITS && r.e.len() <= MOST_EXPLICITS).collect());
    let shared = |l: &String| known.iter().all(|r| lines_of(r).any(|x| x == l));
    let own = own.map(|v| v.split(", ").filter(|p| !is_link(p)).collect::<Vec<_>>().join(", "));
    let mut out: Vec<Version> = vec![];
    for (variant, chaos) in rows {
        let Some(variant) = variant.as_ref().filter(|v| !v.is_empty()) else { continue };
        let parts: Vec<&str> = variant.split(", ").collect();
        if parts.last().is_some_and(|p| is_link(p)) || out.iter().any(|v| v.variant == *variant) { continue }
        let label = parts.iter().copied().filter(|p| Some(*p) != one_base).collect::<Vec<_>>().join(", ");
        if label.is_empty() { continue }
        let tip = known.iter().find(|r| lines_of(r).next().is_some() && r.n.as_deref().is_some_and(|n| parts.contains(&n)));
        out.push(Version {
            label,
            tip_variant: tip.and_then(|r| r.n.clone()),
            lines: tip.filter(|_| known.len() > 1).map_or(vec![], |r| lines_of(r).filter(|l| !shared(l)).map(|l| plain_line(l)).collect()),
            chaos: *chaos,
            own: own.as_ref() == Some(variant),
            variant: variant.clone(),
        });
    }
    out.sort_by(|a, b| b.chaos.total_cmp(&a.chaos));
    if out.len() >= 2 { out } else { vec![] }
}

// ---- chance ----

/// Ok: an Orb of Chance on a normal base can make it. Err: why not, in a word or two.
pub fn chance(name: &str, drop: Option<&Drop>) -> Result<(), String> {
    // A Heist replica is stolen, never dropped.
    if name.starts_with("Replica ") {
        return Err("Heist".into());
    }
    let on = |f: Option<u8>| f.is_some_and(|n| n != 0);
    match drop {
        Some(d) if on(d.d) || on(d.r) => Err(d.s.clone().unwrap_or_else(|| if on(d.d) { "No drop" } else { "Restricted" }.into())),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(l: &[&str]) -> Vec<String> {
        l.iter().map(|x| x.to_string()).collect()
    }
    fn row(n: Option<&str>, e: &[&str], m: &[&str]) -> UniqueRow {
        UniqueRow { n: n.map(String::from), e: s(e), m: s(m), ..UniqueRow::default() }
    }
    fn tips() -> Tips {
        let plain = UniqueTip { b: "Leather Belt".into(), v: vec![row(None, &["+(40-66) to Strength", "+(50-72) to maximum Life"], &[])], ..UniqueTip::default() };
        let foul = UniqueTip {
            b: "Leather Belt".into(),
            v: vec![
                row(Some("Culling"), &["+(50-72) to maximum Life"], &["Culling Strike"]),
                row(Some("Culling, Soul"), &["+(40-66) to Strength"], &["Culling Strike", "Eat a [Soul|Soul]"]),
            ],
            ..UniqueTip::default()
        };
        Tips { uniques: [("X".to_string(), plain), ("Foulborn X".to_string(), foul)].into(), ..Tips::default() }
    }

    #[test]
    fn a_line_loses_its_roll_and_numbers() {
        assert_eq!(item_line("22(15-30)% to Fire Resistance (implicit)"), "(15-30)% to Fire Resistance");
        assert_eq!(item_line("+40% increased Rarity — Unscalable Value"), "+40% increased Rarity");
        assert_eq!(mod_shape("+(15-30)% to [Fire|Fire] Resistance"), "#% to fire resistance");
        assert_eq!(stat_match_texts("+(1-2) to Level of Gems"), ["# to Level of Gems", "+# to Level of Gems"]);
    }

    #[test]
    fn a_foulborn_kind_says_what_it_adds_and_gives_up() {
        let prices = [(Some("Culling".to_string()), 30.0)];
        let kinds = foulborn(&tips(), "X", true, "Culling Strike\nEat a Soul", &prices, Some(10.0));
        assert_eq!(kinds[0].replaces, ["+(40-66) to Strength"]);
        assert_eq!((kinds[0].chaos, kinds[0].ratio, kinds[0].own), (Some(30.0), Some(3.0), false));
        assert_eq!((kinds[1].chaos, kinds[1].own), (None, true));
        assert_eq!(kinds[1].adds, ["Culling Strike", "Eat a Soul"]);
    }

    #[test]
    fn versions_leave_out_links_and_the_one_base() {
        let rows = [(Some("Fire, Garb".to_string()), 5.0), (Some("Cold, Garb".into()), 9.0), (Some("Cold, Garb, 6L".into()), 90.0), (Some("Garb".into()), 1.0)];
        let tip = UniqueTip { b: "Garb".into(), v: vec![row(Some("Fire"), &["life", "fire"], &[]), row(Some("Cold"), &["life", "cold"], &[])], ..UniqueTip::default() };
        let v = versions(Some(&tip), &rows, Some("Fire, Garb, 6L"), Some("Garb"));
        assert_eq!(v.iter().map(|v| (v.label.as_str(), v.own)).collect::<Vec<_>>(), [("Cold", false), ("Fire", true)]);
        assert_eq!(v[0].lines, ["cold"]);
        assert!(versions(None, &rows[3..], None, None).is_empty());
    }

    #[test]
    fn a_vestigial_mod_names_its_source_by_its_numbers() {
        let table: BTreeMap<String, Vec<Vec<String>>> =
            [("A".to_string(), vec![s(&["+40% to Rarity"])]), ("B".to_string(), vec![s(&["+20% to Rarity"])])].into();
        assert_eq!(vestigial_sources(&s(&["+40% to Rarity"]), &table, "Z", |_| true), ["A"]);
        assert_eq!(vestigial_sources(&s(&["+30% to Rarity"]), &table, "Z", |_| true), ["A", "B"]);
        assert_eq!(vestigial_lines("{ Vestigial Implicit Modifier }\n+40% to Rarity\n(Rarity is good)\n--------\nx"), ["+40% to Rarity"]);
    }

    #[test]
    fn chance_reads_the_drop_data() {
        assert_eq!(chance("Replica X", None), Err("Heist".into()));
        assert_eq!(chance("X", None), Ok(()));
        assert_eq!(chance("X", Some(&Drop { r: Some(1), s: Some("Uber Eater".into()), ..Drop::default() })), Err("Uber Eater".into()));
        assert_eq!(chance("X", Some(&Drop { d: Some(1), ..Drop::default() })), Err("No drop".into()));
    }
}
