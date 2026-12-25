//! Cards that open the Jewel searcher, the Watcher's Eye finder and PoE 2's
//! Mageblood lookup, on what was typed.
use super::*;
use crate::text::{letters_of, rank};
use std::sync::Arc;
use woke_core::data::Namespace;
use woke_net::related::tips::UniqueTip;
use woke_price::filters::pick_list::{FLAME, FLESH, ONLY_HERE, Pair, pairs};
use woke_search_rows::{Does, Row, Tip};

const SEARCHER: &str = "woke-megalo";
const PALE: &str = "Pale Sovereign's Demand";
fn any(names: &[&str], typed: &str) -> bool { names.iter().any(|n| rank(n, typed).is_some()) }
fn jewel(name: &str, cx: &Cx) -> Row { Row::new(name).item(name).chaos(cx.price(name)) }

pub fn searcher(_: &World, typed: &str, ask: &Ask) -> Vec<Card> {
    let (q, cx) = (typed.trim(), &ask.cx);
    if letters_of(q) < 4 || !(cx.on)(SEARCHER) { return vec![] }
    let card = |id: &str, name: &str, sub: &str, tip: &str, text: String, jewels: &[&str], tab: &str| vec![Card::new(id, "Megalomaniac", name, sub, "fas fa-circle-nodes").tip(Tip::of(tip))
        .section(Section::line(text)).section(Section::rows(jewels.iter().map(|j| jewel(j, cx)).collect())).action(Action::open("Open the searcher", SEARCHER, tab))];
    // Only by its own words: "jewel" is the whole searcher's.
    if !cx.poe2 && re!(r"(?i)\b(timel\w*|seeds?)\b").is_match(q) && any(&["Timeless jewel seed finder", "Timeless seeds", "Seed finder"], q) {
        return card("jewel-searcher-timeless", "Jewel searcher: Timeless seeds", "The best Timeless jewel seeds for the stats you want", "Lethal Pride",
            "Pick a Timeless jewel, a socket and the stats you want. It goes through every seed, lists the best ones, shows what each does to your passives, and looks up their prices.".into(),
            &["Lethal Pride", "Brutal Restraint", "Militant Faith", "Elegant Hubris", "Glorious Vanity", "Heroic Tragedy"], "timeless");
    }
    if cx.poe2 && any(&[PALE, "Pale Sovereign finder", "Affinity search"], q) {
        return card("jewel-searcher-pale", "Jewel searcher: Pale Sovereign", "Trade search for the Affinities your build wants", PALE,
            format!("Pick your build's tags and tick the Affinities you want at each tier: it searches trade for a {PALE} with them."), &["Megalomaniac", PALE], "pale");
    }
    if !any(&["Jewel searcher", "Megalomaniac searcher", "Megalo search"], q) { return vec![] }
    let text = if cx.poe2 { format!("A tab per jewel. Megalomaniac: scores every notable it can roll and searches for jewels with the ones you tick. Pale Sovereign: the Affinities {PALE} can roll, by tag.") }
        else { "A tab per jewel. Megalomaniac: reads your build, scores every notable it can roll and searches for 2 or 3 you tick. Forbidden Flame and Flesh: the notables a pair can give your class, with what each pair costs. Timeless: the best seeds for the stats you want.".into() };
    card("megalo-searcher", "Jewel searcher", "Trade search for the notables your build wants", "Megalomaniac", text, if cx.poe2 { &["Megalomaniac", PALE] } else { &["Megalomaniac", FLAME, FLESH] }, "megalo")
}

/// "bone barrier": an ascendancy notable's Forbidden Flame and Flesh.
pub fn forbidden(w: &World, typed: &str, ask: &Ask) -> Vec<Card> {
    const MOST: usize = 3;
    let (q, cx) = (typed.trim(), &ask.cx);
    if letters_of(q) < 4 || !(cx.on)(SEARCHER) { return vec![] }
    let card = |id: String, name: &str, sub: String| Card::new(id, "Forbidden pairs", name, sub, "fas fa-fire");
    let both = || [Row::new(FLAME).item(FLAME), Row::new(FLESH).item(FLESH)];
    let mut out = vec![];
    if any(&["Forbidden pair finder", "Forbidden Flame Flesh"], q) {
        out.push(card("forbidden-finder".into(), "Jewel searcher: Forbidden Flame and Flesh", "The notables your class can take, and what each pair costs".into()).tip(Tip::of(FLAME))
            .section(Section::line("Lists the ascendancy notables a Forbidden Flame and Flesh pair can give your class, with poe.ninja's price of each pair. Price runs two trade searches for the real cheapest pair, and Flame or Flesh opens the price check on that jewel."))
            .section(Section::rows(both().into())).action(Action::open("Open the searcher", SEARCHER, "forbidden")));
    }
    struct Pairs(Vec<Pair>);
    let all: Arc<Pairs> = w.kept(|w| Pairs(pairs(&w.data, &|f| Some(w.text(f)).filter(|t| !t.is_empty())).unwrap_or_default()));
    let mut hits: Vec<(u8, &Pair)> = all.0.iter().filter_map(|p| Some((rank(&p.name, q).filter(|r| *r < 2)?, p))).collect();
    hits.sort_by_key(|h| (h.0, h.1.name.encode_utf16().count()));
    out.extend(hits.into_iter().take(MOST).map(|(_, p)| {
        // One price for each jewel; anything else is another notable's too.
        let worth: Vec<f64> = cx.prices.rows(&p.name).filter(|i| &*i.kind == "ForbiddenJewel").map(|i| i.chaos).collect();
        let pair = match worth[..] { [a, b] if a > 0. && b > 0. => Some(a + b), _ => None };
        let only = p.group == ONLY_HERE;
        let lines = if !p.lines.is_empty() { p.lines.clone() } else { vec![if p.group == "Ascendant" { format!("The Ascendant's {} node.", p.name) } else { "No stats in the tree data.".into() }] };
        let mut rows = both().to_vec();
        rows.push(Row { dim: pair.is_none(), ..Row::new("The pair, poe.ninja").chaos(pair) });
        card(format!("forbidden:{}", p.node), &p.name, format!("Forbidden pair · {}", if only { format!("{} only", p.class) } else { p.group.clone() }))
            .section(Section::text(lines).label(if only { format!("Only on Forbidden jewels ({})", p.class) } else { format!("{} notable ({})", p.group, p.class) }))
            .section(Section::rows(rows).label("Both jewels name it")).action(Action::open("Open in the searcher", SEARCHER, format!("forbidden:{}", p.name)))
    }));
    out
}

const EYE: &str = "Watcher's Eye";
const FINDER: &str = "woke-watchers-eye";
const AURAS: [&str; 17] = [
    "Anger", "Hatred", "Wrath", "Determination", "Grace", "Discipline", "Haste", "Zealotry", "Pride", "Precision", "Malevolence", "Vitality", "Clarity",
    "Purity of Elements", "Purity of Fire", "Purity of Ice", "Purity of Lightning",
];
/// A mod of the jewel's; `id` is its line with "#" for the numbers.
struct EyeMod { id: String, aura: &'static str, line: String, words: Vec<String> }
struct Eye { mods: Vec<EyeMod>, icon: String }
/// Its words, "'" left out: they're Latin letters all.
fn eye_words(s: &str) -> Vec<String> { s.to_lowercase().replace(['’', '\''], "").split(|c: char| !(c.is_ascii_lowercase() || c.is_ascii_digit())).filter(|w| !w.is_empty()).map(String::from).collect() }
impl Eye {
    fn read(w: &World) -> Eye {
        let all: std::collections::HashMap<String, UniqueTip> = w.json("tips/uniques.json");
        let mut mods: Vec<EyeMod> = vec![];
        for line in all.get(EYE).into_iter().flat_map(|u| &u.v).flat_map(|v| &v.e) {
            let line = crate::text::one_line(line);
            let said = |a: &str| ["affected by ", "using "].iter().any(|s| line.match_indices(&format!("{s}{a}")).any(|(i, m)| !line[i + m.len()..].starts_with(|c: char| c.is_ascii_lowercase())));
            // What every one of them has names no aura.
            let Some(aura) = AURAS.into_iter().find(|a| said(a)) else { continue };
            let ranges = re!(r"\((-?[0-9]+(?:\.[0-9]+)?)-(-?[0-9]+(?:\.[0-9]+)?)\)").replace_all(&line, "#");
            let id = re!(r"[+-]?[0-9]+(?:\.[0-9]+)?").replace_all(&ranges, "#").into_owned();
            if mods.iter().any(|m| m.id == id) { continue }
            mods.push(EyeMod { id, aura, words: eye_words(&line), line });
        }
        mods.sort_by_key(|m| AURAS.iter().position(|a| *a == m.aura));
        let icon = w.data.items_by_ref(Namespace::Unique, EYE).and_then(|l| l.first().map(|b| b.icon.clone())).filter(|i| gear::is_web(i));
        Eye { mods, icon: icon.unwrap_or("fas fa-eye".into()) }
    }
}
/// "grace": that aura's. A mod's words: the mod.
pub fn watchers_eye(w: &World, typed: &str, ask: &Ask) -> Vec<Card> {
    const MOST: usize = 3;
    let q = typed.trim();
    if letters_of(q) < 4 || !(ask.cx.on)(FINDER) { return vec![] }
    let eye = w.kept(Eye::read);
    let card = |id: String, name: &str, sub: String| Card::new(id, "Watcher's Eye mods", name, sub, &eye.icon).tip(Tip::of(EYE));
    let mut out: Vec<Card> = AURAS.into_iter().filter(|a| rank(a, q) == Some(0)).map(|aura| {
        let lines: Vec<String> = eye.mods.iter().filter(|m| m.aura == aura).map(|m| m.line.clone()).collect();
        card(format!("we-aura:{aura}"), &format!("{aura} on Watcher's Eye"), format!("{} Watcher's Eye mods, in the finder", if lines.is_empty() { "Its".into() } else { lines.len().to_string() }))
            .section(if lines.is_empty() { Section::line(EYE_HOW) } else { Section::text(lines).label(format!("What Watcher's Eye can roll for {aura}")) })
            .action(Action::open("Open in the finder", FINDER, format!("aura:{aura}")))
    }).collect();
    if out.is_empty() && ["Watcher's Eye finder", "Watchers Eye"].iter().any(|n| rank(n, q) == Some(0)) {
        out.push(card("we-finder".into(), "Watcher's Eye finder", "Every mod for the auras you run, priced in one search".into()).section(Section::line(EYE_HOW)).action(Action::tool("Open the finder", FINDER)));
    }
    // Together they're six letters: "life" alone isn't enough.
    let typed: Vec<String> = eye_words(q).into_iter().filter(|w| w.len() >= 3 && !w.bytes().all(|b| b.is_ascii_digit())).collect();
    if typed.iter().map(String::len).sum::<usize>() >= 6 {
        out.extend(eye.mods.iter().filter(|m| crate::text::all_start(&m.words, &typed)).take(MOST).map(|m| {
            card(format!("we-mod:{}", m.id), &m.line, format!("Watcher's Eye · {}", m.aura))
                .section(Section::line(&m.line).label(format!("Watcher's Eye mod, while affected by {}", m.aura))).action(Action::open("Pick it in the finder", FINDER, format!("mod:{}", m.id)))
        }));
    }
    out
}
const EYE_HOW: &str = "Tick the auras you run (your PoB build's start ticked), pick the Watcher's Eye mods you want, and price a jewel with them: one trade search, in the price check, or on the trade site.";

/// PoE 2: "legacy of topaz", "mageblood lookup".
pub fn mageblood(_: &World, typed: &str, ask: &Ask) -> Vec<Card> {
    const LEGACIES: [&str; 14] = ["Amethyst", "Basalt", "Bismuth", "Diamond", "Gold", "Granite", "Jade", "Quicksilver", "Ruby", "Sapphire", "Silver", "Stibnite", "Sulphur", "Topaz"];
    let q = typed.trim();
    // "gold" or "ruby" alone is an item.
    let low = q.to_lowercase();
    if letters_of(q) < 4 || !(low.contains("legac") || low.contains("mage")) { return vec![] }
    if !any(&["Mageblood lookup", "Mage's Legacy", "Legacy search"], q) && !LEGACIES.iter().any(|l| rank(&format!("Legacy of {l}"), q).is_some()) { return vec![] }
    vec![Card::new("mageblood-lookup", "Mageblood lookup", "Mageblood lookup", "Trade search by Mage's Legacies and extra copies", "fas fa-gem").tip(Tip::of("Mageblood"))
        .section(Section::line("Tick the legacies you want and how many extra copies, like 3 and 1 extra. Copies are of your ticks, or of any legacy. Only one copy of a legacy gives its bonus, but every copy raises the effect of all of them."))
        .section(Section::rows(vec![jewel("Mageblood", &ask.cx)])).action(Action::new("Open the lookup", Does::CheckItem { name: "Mageblood".into(), namespace: "UNIQUE".into() }))]
}
