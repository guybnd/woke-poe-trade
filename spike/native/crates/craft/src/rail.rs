//! The rail of currencies: which ones the item takes, their grades, and which omens
//! go together.
use crate::actions::{Action, Does, Group, Omen, Op};
use crate::item::{CraftItem, Mark, Rarity};
use crate::text::re;

/// The orbs this item takes, one for each currency (its grades sit under it).
pub fn rail_for<'a>(i: &CraftItem, actions: &'a [Action]) -> Vec<&'a Action> {
    actions.iter().filter(|a| {
        if a.id.contains(':') && a.op != Op::Desecrate { return false }
        // Harvest has something for all but a white item with no influence.
        if a.harvest.is_some() { return !i.locked() && !i.mirrored && (matches!(i.rarity, Rarity::Magic | Rarity::Rare) || (i.rarity == Rarity::Normal && !i.influences.is_empty())) }
        if !a.takes.contains(&i.rarity) { return false }
        let fits = a.classes.is_some_and(|c| c.takes(&i.class));
        match a.op {
            // The bone that fits: Gnawed up to item level 64, Preserved above. Jewels have the one.
            Op::Desecrate => fits && (a.name.starts_with(if i.level <= 64 { "Gnawed" } else { "Preserved" }) || &*a.id == "bone:preserved-cranium"),
            Op::Architect => i.corrupted,
            Op::Cultivate | Op::Sacrifice | Op::Siphon => i.corrupted && (a.classes.is_none() || fits),
            Op::Infuse => !i.locked() && fits,
            Op::Catalyst => !i.locked() && i.takes_catalyst(a),
            // Only with a resistance on it to turn.
            Op::Flux => !i.locked() && i.mods.iter().any(|m| m.lines.iter().any(|l| l.contains("Resistance"))),
            Op::Bench => !i.locked() && !i.mirrored && !i.class.ends_with("Jewels"),
            Op::Volatile => !i.locked() && !i.class.ends_with("Jewels"),
            // The metal, hide or gold for this gear (Crimson ones up to item level 35), its Bloodvials.
            Op::Forgemark => !i.finished() && fits && a.max_level.is_none_or(|m| i.level <= m),
            _ => true,
        }
    }).collect()
}
/// A currency's grades: Normal, Greater, Perfect; a bone's Gnawed, Preserved, Ancient, Altered.
pub fn grades<'a>(a: &Action, actions: &'a [Action]) -> Vec<&'a Action> {
    actions.iter().filter(|x| if a.op == Op::Desecrate { x.op == Op::Desecrate && x.classes == a.classes } else { x.id.split(':').next() == Some(&a.id) }).collect()
}
/// The icon a currency sits under: the fluxes share one, so do the Forgemarks and Bloodvials, and any other has its family's.
pub fn place(a: &Action) -> &str { match a.op { _ if a.harvest.is_some() => a.family(), Op::Flux => "flux", Op::Forgemark => "forge", _ => a.family() } }
/// An icon of the rail, and all that is under it for this item. `first`: what it starts at.
pub struct Place<'a> { pub id: &'a str, pub first: &'a Action, pub all: Vec<&'a Action> }
pub fn places<'a>(i: &CraftItem, actions: &'a [Action]) -> Vec<Place<'a>> {
    let mut out: Vec<Place> = vec![];
    for a in rail_for(i, actions) {
        let all = grades(a, actions);
        match out.iter_mut().find(|p| p.id == place(a)) { Some(p) => p.all.extend(all), None => out.push(Place { id: place(a), first: a, all }) }
    }
    out
}
/// What tells those under one icon apart: their grade, a flux's element, a vial's name.
pub fn told(a: &Action) -> &str { match a.op { _ if a.group == Group::Craft => "", Op::Flux => a.element.unwrap_or(""), Op::Forgemark if a.mark != Some(Mark::Forge) => a.vial.unwrap_or("Upgrade"), _ => grade_mark(a) } }
/// Whether that is a grade, for the icon's corner: the picture says the others.
pub fn graded(a: &Action) -> bool { a.group != Group::Craft && !matches!(a.op, Op::Flux | Op::Catalyst) && (a.op != Op::Forgemark || a.mark == Some(Mark::Forge)) }
/// A grade as the game counts them, in the orb's corner: I, II, III; a bone's first letter (O: otherworldly, as Ancient has the A).
pub fn grade_mark(a: &Action) -> &str {
    if a.op == Op::Catalyst { a.element.unwrap_or("") } else if a.otherworldly { "O" } else if a.op == Op::Desecrate { a.name.get(..1).unwrap_or("") } else if a.id.ends_with(":greater") { "II" } else if a.id.ends_with(":perfect") { "III" } else { "I" }
}
/// A currency's name where room is short: "Chaos", "essence", "Greed".
pub fn short_name(a: &Action) -> String {
    if &*a.id == "emotion" { return re!(r"^(?:Ancient )?(?:Diluted |Concentrated |Potent )?Liquid ").replace(&a.name, "").into_owned() }
    match a.op {
        Op::Essence => if a.name.ends_with(" Alloy") { "alloy" } else { "essence" }.into(),
        Op::Desecrate => a.name.to_string(),
        _ => { let n = a.name.strip_prefix("Orb of ").unwrap_or(&a.name); n.strip_suffix(" Orb").unwrap_or(n).into() }
    }
}
/// The omens on after a click on one. Those that pull the same way don't stack: Sinistral and
/// Dextral, two counts, two lords. An Omen of Putrefaction fills both sides, so no side's or lord's goes with it.
pub fn toggled(on: &[String], name: &str, omens: &[Omen]) -> Vec<String> {
    let find = |n: &str| omens.iter().find(|o| o.name == n);
    let rest = on.iter().filter(|n| *n != name).cloned();
    let Some(omen) = find(name).filter(|_| !on.iter().any(|n| n == name)) else { return rest.collect() };
    let alone = |a: &Omen, b: &Omen| a.does == Some(Does::Putrefy) && (b.side.is_some() || b.lord.is_some());
    rest.filter(|n| find(n).is_none_or(|o| !(alone(o, omen) || alone(omen, o) || (o.does.is_some() && omen.does.is_some()) || (o.side.is_some() && omen.side.is_some()) || (o.count.is_some() && omen.count.is_some()) || (o.most.is_some() && omen.most.is_some()) || (o.lord.is_some() && omen.lord.is_some())))).chain([name.to_owned()]).collect()
}
