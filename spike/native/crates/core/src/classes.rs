//! PoE 1's classes and their ascendancies: the one list of them. A league that adds or renames one changes it here.

/// In the order of the letters in the game's tables of who gets a gem.
pub const CLASSES: [&str; 7] = ["Duelist", "Marauder", "Ranger", "Scion", "Shadow", "Templar", "Witch"];
/// The ascendancies of each of `CLASSES`, as they are listed for the player.
pub const ASCENDANCIES: [&[&str]; 7] = [
    &["Slayer", "Gladiator", "Champion"], &["Juggernaut", "Berserker", "Chieftain"], &["Deadeye", "Warden", "Pathfinder"], &["Ascendant", "Reliquarian"],
    &["Assassin", "Trickster", "Saboteur"], &["Inquisitor", "Hierophant", "Guardian"], &["Necromancer", "Elementalist", "Occultist"],
];

/// The class of an ascendancy: its place in `CLASSES`.
pub fn of_ascendancy(name: &str) -> Option<usize> {
    // The tree still calls the Warden "Raider" (it replaced Raider in 3.25).
    let name = if name == "Raider" { "Warden" } else { name };
    ASCENDANCIES.iter().position(|a| a.contains(&name))
}
/// Of a name in the log or a build, which may be a class or an ascendancy.
pub fn of(name: &str) -> Option<usize> { CLASSES.iter().position(|c| *c == name).or_else(|| of_ascendancy(name)) }

/// "Witch, Templar" or "Every class but Scion", from the table's letters: "1" for a class that gets it.
pub fn named(mask: &str) -> String {
    let of = |on: bool| CLASSES.iter().enumerate().filter(|(i, _)| (mask.as_bytes().get(*i) == Some(&b'1')) == on).map(|(_, n)| *n).collect::<Vec<_>>();
    let names = of(true);
    match names.len() { 7 => "Every class".into(), 5.. => format!("Every class but {}", of(false).join(" and ")), _ => names.join(", ") }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_class_by_any_of_its_names() {
        let class = |n| of(n).map(|c| CLASSES[c]);
        assert_eq!(["Witch", "Occultist", "Raider", "Warden", "Reliquarian", "Mercenary", ""].map(class), [Some("Witch"), Some("Witch"), Some("Ranger"), Some("Ranger"), Some("Scion"), None, None]);
        assert_eq!((of_ascendancy("Witch"), of_ascendancy("Slayer")), (None, Some(0)));
    }
    #[test]
    fn who_gets_a_gem() {
        assert_eq!(["1111111", "1110111", "0000011", "0100000", ""].map(named), ["Every class", "Every class but Scion", "Templar, Witch", "Marauder", ""]);
    }
}
