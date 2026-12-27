//! "omens", "annul", "sinistral": what omens do, by the craft they change.
use super::*;
use crate::answers::gear::is_web;
use crate::text::{count, letters_of, rank};
use woke_base::text::capital;
use woke_search_rows::Tip;

/// `item`: what it changes. `words`: what else finds it. `test`: what the effect says.
struct Craft { id: &'static str, label: &'static str, item: bool, words: &'static [&'static str], test: &'static [&'static str] }
const fn c(id: &'static str, label: &'static str, item: bool, words: &'static [&'static str], test: &'static [&'static str]) -> Craft { Craft { id, label, item, words, test } }
/// As a crafter reaches for them; the last has what's left.
const CRAFTS: [Craft; 15] = [
    c("exalt", "Exalted Orb", true, &["exalt"], &["Exalted Orb"]),
    c("regal", "Regal Orb", true, &["regal"], &["Regal Orb"]),
    c("alch", "Orb of Alchemy", true, &["alchemy", "alch"], &["Orb of Alchemy"]),
    c("annul", "Orb of Annulment", true, &["annulment", "annul"], &["Orb of Annulment"]),
    c("chaos", "Chaos Orb", true, &["chaos orb"], &["Chaos Orb"]),
    c("divine", "Divine Orb", true, &["divine"], &["Divine Orb"]),
    c("chance", "Orb of Chance", true, &["chance"], &["Orb of Chance"]),
    c("vaal", "Vaal Orb", true, &["vaal"], &["Vaal Orb"]),
    c("essence", "Essences", false, &["essence"], &["Essence"]),
    c("desecrate", "Desecration", false, &["desecrat"], &["Desecrat"]),
    c("logbook", "Expedition logbooks", false, &["logbook", "expedition", "saga"], &["Logbook"]),
    c("survival", "Staying alive", false, &["low life"], &["Low Life", "Experience loss"]),
    c("gold", "Gambling and selling", false, &["gamble", "vendor"], &["Gold", "Gamble"]),
    c("encounter", "Encounters", false, &["shrine", "strongbox", "possessed"], &["Shrine", "Strongbox", "Rogue Exile", "Possessed"]),
    c("other", "Other", false, &[], &[]),
];
/// Newer than the item texts we have.
fn newer(name: &str) -> Option<&'static str> {
    Some(match name {
        "Omen of Corruption" => "your next Vaal Orb will always result in change",
        "Omen of Dextral Alchemy" => "your next Orb of Alchemy will result in the maximum number of suffix modifiers",
        "Omen of Sinistral Alchemy" => "your next Orb of Alchemy will result in the maximum number of prefix modifiers",
        "Omen of Dextral Coronation" => "your next Regal Orb will add only suffix modifiers",
        "Omen of Sinistral Coronation" => "your next Regal Orb will add only prefix modifiers",
        "Omen of Homogenising Coronation" => "your next Regal Orb will add a Modifier of the same type as an existing Modifier on the Item",
        "Omen of Homogenising Exaltation" => "your next Exalted Orb will add a Modifier of the same type as an existing Modifier on the Item",
        "Omen of Greater Annulment" => "your next Orb of Annulment will remove two modifiers",
        _ => return None,
    })
}
struct Omen { name: String, icon: String, text: Option<String>, craft: usize }
impl Omen {
    /// "Omen of Whittling" is "Whittling".
    fn short(&self) -> &str { self.name.strip_prefix("Omen of ").unwrap_or(&self.name) }
    fn does(&self) -> String {
        self.text.as_ref().map_or("No effect text in the data yet.".into(), |t| capital(&re!("(?i)^the next ").replace(&re!("(?i)^your next ").replace(t, "next "), "next ")))
    }
}
struct Omens(Vec<Omen>);
impl Omens {
    fn read(w: &World) -> Omens {
        let texts = Texts::of(w);
        let mut out: Vec<Omen> = vec![];
        for i in w.data.items("\"craftable\":{\"category\":\"Omen\"", &[]) {
            if i.craftable.as_ref().is_none_or(|c| c.category.as_str() != "Omen") || out.iter().any(|o| o.name == i.name) { continue }
            let text = texts.stack(&i.name).map(|s| s.text()).filter(|t| !t.is_empty()).map(|t| re!(r"(?i)^While this item is active in your inventory\s+").replace(t, "").into_owned()).or_else(|| newer(&i.name).map(String::from));
            let craft = text.as_ref().and_then(|t| CRAFTS.iter().position(|c| c.test.iter().any(|x| t.contains(x)))).unwrap_or(CRAFTS.len() - 1);
            out.push(Omen { name: i.name, icon: i.icon, text, craft });
        }
        Omens(out)
    }
    /// A craft's, dearest first.
    fn of(&self, craft: usize, cx: &Cx) -> Vec<&Omen> {
        let mut list: Vec<&Omen> = self.0.iter().filter(|o| o.craft == craft).collect();
        list.sort_by(|a, b| dearest(cx, &a.name, &b.name));
        list
    }
}

pub fn look_up(w: &World, typed: &str, ask: &Ask) -> Vec<Card> {
    let cx = &ask.cx;
    let q = typed.trim().to_lowercase();
    let n = letters_of(&q);
    if n < 3 { return vec![] }
    let all = w.kept(Omens::read);
    if "omen guide".starts_with(&q) || q == "omens" { return vec![guide(&all, cx)] }
    if n < 4 { return vec![] }
    let asked = re!(r"^omens? for\s+").replace(&q, "");
    // By its own name: its craft, so those like it stand beside it.
    let name = re!(r"^omen( of)?\s*").replace(&q, "");
    let name = re!(r"^the\s+").replace(&name, "");
    let named = |o: &Omen| letters_of(&name) >= 4 && rank(re!("(?i)^the ").replace(o.short(), "").as_ref(), &name) == Some(0);
    let last = CRAFTS.len() - 1;
    CRAFTS.iter().enumerate().filter(|(i, c)| all.0.iter().any(|o| o.craft == *i) && (*i != last && (c.words.iter().any(|w| w.starts_with(&*asked)) || rank(c.label, &asked) == Some(0)) || all.0.iter().any(|o| o.craft == *i && named(o))))
        .take(3).map(|(i, c)| card(c, &all.of(i, cx), cx)).collect()
}
fn card(craft: &Craft, list: &[&Omen], cx: &Cx) -> Card {
    let names = list.iter().take(3).map(|o| o.short()).collect::<Vec<_>>().join(", ");
    let icon = list.iter().map(|o| &*o.icon).find(|i| is_web(i)).unwrap_or("fas fa-eye");
    let mut c = Card::new(format!("poe2:omens:{}", craft.id), "Omen guide", format!("Omens for {}", craft.label), format!("{} · {names}{}", count(list.len(), "omen"), if list.len() > 3 { "…" } else { "" }), icon)
        .section(Section::rows(list.iter().map(|o| bulk(&o.name, cx)).collect())).section(Section::text(list.iter().map(|o| format!("{}: {}", o.short(), o.does())).collect()).label("What each does"));
    if craft.item { c = c.tip(Tip::of(craft.label)).section(Section::rows(vec![bulk(craft.label, cx)]).label("Changes")) }
    c.section(Section::line("Right click an omen to make it active; the next craft of its kind uses it up.")).action(Action::stash("Find omens in stash", "Omen"))
}
fn guide(all: &Omens, cx: &Cx) -> Card {
    let groups = CRAFTS.iter().enumerate().map(|(i, c)| (c, all.of(i, cx))).filter(|g| !g.1.is_empty());
    Card::new("poe2:omens:guide", "Omen guide", "Omen guide", format!("{} omens by the craft they change", all.0.len()), "fas fa-eye")
        .section(Section::line("Type a craft (exalted, annul, desecrate) for its omens and what each does."))
        .sections(groups.map(|(c, list)| Section::rows(list.iter().map(|o| bulk(&o.name, cx)).collect()).label(format!("{} omens", c.label))))
        .action(Action::stash("Find omens in stash", "Omen"))
}
