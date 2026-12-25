//! Lines only the guide and the timer read: what a boss, Izaro or a quest says.
use woke_base::text::trim_end;

/// The name before the ": " of a spoken line, and what it says. `#`, `$`, `&`, `%`
/// and `@` mark players' chat.
fn spoken_after(rest: &str) -> Option<(&str, &str)> {
    let end = rest.find([':', ']'])?;
    let (who, said) = (&rest[..end], rest[end..].strip_prefix(": ")?);
    (!who.is_empty() && !who.starts_with(['#', '$', '&', '%', '@'])).then_some((who, said))
}
pub fn speaker(line: &str) -> Option<&str> { line.match_indices("] ").find_map(|(i, _)| spoken_after(&line[i + 2..])).map(|s| s.0) }

/// After "[INFO Client 1234] ", for a tag of capitals (or that one).
fn after_client<'a>(line: &'a str, tag: Option<&str>) -> Option<&'a str> {
    line.match_indices('[').find_map(|(i, _)| {
        let (t, rest) = line[i + 1..].split_once(" Client ")?;
        let named = tag.map_or_else(|| !t.is_empty() && t.bytes().all(|b| b.is_ascii_uppercase()), |want| t == want);
        let n = rest.bytes().take_while(u8::is_ascii_digit).count();
        rest[n..].strip_prefix("] ").filter(|_| named && n > 0)
    })
}

/// Izaro says one line when a trial is finished: one per trial, the same each
/// time. In a campaign zone he says nothing else.
pub const TRIAL_DONE: [&str; 6] = [
    "Belief is the strongest metal of them all.",
    "There is a fine line between consideration and hesitation. The former is wisdom, the latter is fear.",
    "Shine boldly so that all might find you when the night falls.",
    "Allow your wisdom to be tempered by the flames of the past.",
    "An emperor must bear two blades. Hope in the left hand. Surety in the right.",
    "An emperor must know precisely where he stands.",
];
pub fn trial_finished(line: &str) -> bool { line.split_once("] Izaro: ").is_some_and(|(_, t)| TRIAL_DONE.contains(&trim_end(t))) }

/// "You have received 2 Passive Skill Points.", PoE 2. One reads "a Passive Skill Point".
pub fn quest_points(line: &str) -> Option<i64> {
    let t = trim_end(after_client(line, None)?.strip_prefix(": You have received ")?);
    let n = t.strip_suffix(" Passive Skill Points.").or_else(|| t.strip_suffix(" Passive Skill Point."))?;
    if n == "a" { Some(1) } else { n.parse().ok().filter(|_| n.bytes().all(|b| b.is_ascii_digit())) }
}

/// Lines logged once a campaign boss is dead: the area it is said in, who says
/// it, the line, and the route's kill it finishes. From about 20 real runs of
/// each act, kept only where the line came once a kill, after the fight. A
/// missing line only makes the step wait; a wrong one would skip it.
pub const BOSS_DONE: [(&str, &str, &str, &str); 25] = [
    ("1_3_18_2", "Dominus", "This world is an illusion, exile.", "Dominus"),
    ("1_4_5_2", "Daresso", "A King of Swords is nothing if he cannot defend his crown.", "Daresso"),
    // Piety has a line for each class: those seen so far.
    ("1_4_6_2", "Piety", "Well done, assassin. Another satisfied customer.", "Piety"),
    ("1_4_6_2", "Piety", "I may have misjudged that God of yours...", "Piety"),
    ("1_4_6_2", "Piety", "You've just earned yourself some bigger prey, huntress.", "Piety"),
    ("1_4_6_2", "Piety", "My beautiful champion. I knew I could rely on you.", "Piety"),
    ("1_4_6_3", "Maligaro, the Inquisitor", "You have murdered... an artist...", "Maligaro"),
    ("1_4_6_3", "Maligaro, the Inquisitor", "You are the greatest form... I never sculpted...", "Maligaro"),
    ("1_4_6_3", "Maligaro, the Inquisitor", "I could have made you... into a wonder...", "Maligaro"),
    ("1_4_6_3", "Malachai", "Why... are you so in love with Death?", "Malachai"),
    // From act 5 on Sin names each god as its soul goes free.
    ("1_5_5", "Sin", "Innocence!", "Avarius"),
    ("1_5_5", "Bannon", "What in damnation have you done?!", "Avarius"),
    ("1_5_8", "Sin", "The flame of hope may flicker but it cannot be extinguished!", "Kitava"),
    ("2_6_5", "Sin", "Tukohama!", "Tukohama"),
    ("2_6_8", "Sin", "Abberath!", "Abberath"),
    ("2_6_11", "Sin", "Ryslatha!", "Ryslatha"),
    ("2_6_15", "Sin", "Tsoagoth!", "Tsoagoth"),
    // Ralakesh goes free when Greust dies.
    ("2_7_7", "Sin", "Ralakesh!", "Greust"),
    ("2_7_9", "Sin", "Gruthkul!", "Gruthkul"),
    ("2_7_12_2", "Sin", "Arakaali!", "Arakaali"),
    ("2_8_4", "Sin", "Yugul!", "Yugul"),
    ("2_8_13", "Sin", "Solaris! Lunaris!", "Lunaris"),
    ("2_9_4", "Sin", "Daughter!", "Shakari"),
    ("2_9_8", "Sin", "My love...", "Garukhan"),
    ("2_10_6", "Sin", "May a new dawn arise!", "Kitava"),
];
pub fn boss_killed(line: &str, area: &str) -> Option<&'static str> {
    let (who, said) = spoken_after(after_client(line, Some("INFO"))?)?;
    let said = trim_end(said);
    BOSS_DONE.iter().find(|b| !said.is_empty() && b.0 == area && b.1 == who && b.2 == said).map(|b| b.3)
}
