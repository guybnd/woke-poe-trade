//! Text that names an item, as trade whispers and the trade site write it, in
//! English: which item it is (`item::Named`). As today's item-text-ref.ts.
use super::item::{Is, Named, bases, is};

/// Whether it's the whole name of something.
fn known(name: &str) -> bool { [Is::Unique, Is::Gem, Is::Card, Is::Item].into_iter().any(|w| is(w, name)) }
/// "level 21 20% Empower Support", or without the quality: its name, and its version as poe.ninja writes it.
fn gem(text: &str) -> Option<(&str, String)> {
    let number = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    let (word, rest) = text.split_once(' ')?;
    let (level, rest) = rest.split_once(' ')?;
    if !word.eq_ignore_ascii_case("level") || !number(level) { return None }
    if let Some((quality, name)) = rest.split_once("% ") && number(quality) { return Some((name, format!("{level}/{quality}"))) }
    Some((rest, level.into()))
}

/// The item a line names, however much of its name is in it. None while the game's data isn't read.
pub fn from_text(text: &str) -> Option<Named> {
    let clean = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if clean.is_empty() { return None }
    if let Some((name, version)) = gem(&clean).filter(|g| is(Is::Gem, g.0)) { return Some(Named::new(name.to_owned()).kind(Some("SkillGem")).variant(Some(version))) }
    if known(&clean) { return Some(Named::new(clean)) }
    // Whispers put a comma after the name: "Windscream, Reinforced Greaves".
    let plain = clean.replace(", ", " ");
    // A unique's name, then its own base: the longest name that fits. A few have a comma of their own: "Jack, the Axe".
    for text in [&clean, &plain] {
        for (at, _) in text.rmatch_indices(' ') {
            let (name, base) = (text[..at].trim_end_matches(','), &text[at + 1..]);
            if bases(name).iter().any(|b| b == base) { return Some(Named::new(name.to_owned())) }
        }
    }
    // A rare or a magic item, where only the base can be known. A magic one can have a suffix after it: "Engraved Knife of Shocking".
    std::iter::once(plain.len()).chain(plain.rmatch_indices(" of ").map(|m| m.0)).find_map(|end| {
        let rest = &plain[..end];
        std::iter::once(rest).chain(rest.match_indices(' ').map(|m| &rest[m.0 + 1..])).find(|base| is(Is::Item, base)).map(|base| Named::new(base.to_owned()))
    })
}
/// A title that is exactly one item's name. "Sapphire Ring, Ruby Ring" isn't.
pub fn from_name(text: &str) -> Option<Named> {
    let clean = text.split_whitespace().collect::<Vec<_>>().join(" ");
    known(&clean).then(|| Named::new(clean))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parts::item::{Items, set};
    use crate::parts::popup::{Entry, Popups};
    use gpui::{AnyView, App, Entity, Pixels, Point, Window};
    struct Few;
    impl Items for Few {
        fn is(&self, what: Is, name: &str) -> bool {
            match what {
                Is::Unique => ["Windscream", "Dying Sun", "Foulborn Windscream", "Sapphire Ring of Two", "Jack, the Axe"].contains(&name),
                Is::Gem => ["Empower Support", "Level Up"].contains(&name),
                Is::Card => name == "The Doctor",
                Is::Item => ["Reinforced Greaves", "Ruby Flask", "Titan Greaves", "Greaves", "Ruby Ring", "Divine Orb"].contains(&name),
            }
        }
        fn bases(&self, unique: &str) -> Vec<String> { match unique { "Windscream" | "Foulborn Windscream" => vec!["Reinforced Greaves".into()], "Dying Sun" => vec!["Other".into(), "Ruby Flask".into()], "Jack, the Axe" => vec!["Vaal Hatchet".into()], _ => vec![] } }
        fn picture(&self, _: &Named) -> Option<String> { None }
        fn tip(&self, _: &Named, _: &mut Window, _: &mut App) -> AnyView { unreachable!() }
        fn menu(&self, _: &Named, _: Vec<Entry>, _: Point<Pixels>, _: &Entity<Popups>, _: &mut Window, _: &mut App) {}
    }
    #[test]
    fn whispers_name_their_item() {
        assert_eq!(from_text("Divine Orb"), None);
        set(Some(std::rc::Rc::new(Few)));
        let name = |t: &str| from_text(t).map(|n| n.name.to_string());
        for (text, is) in [("Divine Orb", "Divine Orb"), (" The  Doctor ", "The Doctor"), ("Windscream, Reinforced Greaves", "Windscream"), ("Windscream Reinforced Greaves", "Windscream"), ("Foulborn Windscream Reinforced Greaves", "Foulborn Windscream"), ("Dying Sun Ruby Flask", "Dying Sun"), ("Jack, the Axe Vaal Hatchet", "Jack, the Axe"), ("Jack, the Axe, Vaal Hatchet", "Jack, the Axe"), ("Doom Fang Titan Greaves", "Titan Greaves"), ("Doom Fang, Titan Greaves", "Titan Greaves"), ("Level Up", "Level Up")] { assert_eq!(name(text).as_deref(), Some(is), "{text}") }
        // A magic item's base stands between its prefix and its suffix, or first.
        for text in ["Seething Ruby Flask of Staunching", "Ruby Flask of Staunching", "Seething Ruby Flask", "Ruby Flask of the Order of Two"] { assert_eq!(name(text).as_deref(), Some("Ruby Flask"), "{text}") }
        // Its name on another base is no such unique.
        assert_eq!(name("Windscream Titan Greaves").as_deref(), Some("Titan Greaves"));
        for text in ["", " ", "nothing at all", "level 21 20% Nothing", "Mjölnir über Ring"] { assert_eq!(name(text), None, "{text}") }
        assert_eq!(from_text("level 21 20% Empower Support"), Some(Named::new("Empower Support").kind(Some("SkillGem")).variant(Some("21/20"))));
        assert_eq!(from_text("Level 3 Empower Support"), Some(Named::new("Empower Support").kind(Some("SkillGem")).variant(Some("3"))));
        assert_eq!(from_name("Ruby  Ring"), Some(Named::new("Ruby Ring")));
        assert_eq!((from_name("Big Ruby Ring"), from_name("level 3 Empower Support")), (None, None));
        set(None);
    }
}
