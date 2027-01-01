//! "regex movement speed 25": what to type in the game's search box for a stat,
//! at a number or over.
use super::*;
use crate::text::plain;
use woke_search_rows::Row;

/// `after`: the line's text past the number, as short as stays unique; PoE 2's when it says it another way.
struct Stat { label: &'static str, words: &'static str, after: &'static str, poe2: Option<&'static str>, percent: bool }
const fn s(label: &'static str, words: &'static str, after: &'static str, percent: bool) -> Stat { Stat { label, words, after, poe2: None, percent } }
const LEVEL: &str = "Item Level";
const SKILLS: &str = "Skill Levels";
const STATS: [Stat; 16] = [
    s("Movement Speed", "movement speed|ms|move speed|movespeed", " increased mov", true),
    s("Maximum Life", "life|max life|maximum life", " to maximum life", false),
    s("Maximum Mana", "mana|max mana", " to maximum mana", false),
    s("Energy Shield", "es|energy shield", " to maximum energy", false),
    s("Fire Resistance", "fire res|fire resistance", " to fire res", true),
    s("Cold Resistance", "cold res|cold resistance", " to cold res", true),
    s("Lightning Resistance", "lightning res|light res|lightning resistance", " to lightning res", true),
    s("Chaos Resistance", "chaos res|chaos resistance", " to chaos res", true),
    s("All Elemental Resistances", "all res|ele res|all resistances", " to all ele", true),
    s("Item Rarity", "rarity|item rarity|iir", " increased rarity", true),
    s("Attack Speed", "attack speed", " increased attack speed", true),
    s("Cast Speed", "cast speed", " increased cast speed", true),
    Stat { poe2: Some(" increased critical hit chance"), ..s("Critical Chance", "crit|crit chance", " increased global crit", true) },
    s("Spirit", "spirit", " to spirit", false),
    s(LEVEL, "ilvl|item level", "", false),
    s(SKILLS, "skill levels|+skills|level of all|skill level", "level of all", false),
];

/// A pattern for whole numbers of `n` and over, to 999.
fn at_least(n: u32) -> String {
    let to9 = |s: String| s.replace("[9-9]", "9");
    match n {
        0 => r"\d+".into(),
        1..=9 => format!(r"([{n}-9]|\d\d+)"),
        10..=99 => {
            let (a, b) = (n / 10, n % 10);
            let mut parts = if b == 0 { vec![format!(r"[{a}-9]\d")] } else { vec![format!("{a}[{b}-9]")] };
            if b != 0 && a < 9 { parts.push(format!(r"[{}-9]\d", a + 1)) }
            format!(r"({}|\d{{3}})", to9(parts.join("|")))
        }
        100..=998 => {
            let (a, b, c) = (n / 100, n / 10 % 10, n % 10);
            let mut parts = vec![format!("{a}{b}[{c}-9]")];
            if b < 9 { parts.push(format!(r"{a}[{}-9]\d", b + 1)) }
            if a < 9 { parts.push(format!(r"[{}-9]\d\d", a + 1)) }
            format!("({})", to9(parts.join("|")))
        }
        _ => "999".into(),
    }
}

pub fn look_up(_: &World, typed: &str, ask: &Ask) -> Vec<Card> {
    /// The most the game's box takes.
    const LONGEST: usize = 50;
    let q = plain(typed);
    let Some(said) = re!(r"^(?:regex|stash search|search string) (.+)$").captures(&q).and_then(|m| m.get(1)).map(|m| m.as_str()) else { return vec![] };
    let number = re!(r"(?:^| )([0-9]{1,3})%?\+?(?: |$)").captures(said);
    let rest = number.as_ref().map_or(said.to_string(), |n| said.replacen(&n[0], " ", 1));
    let rest = re!(r" ?(\+|or more|and up|min|at least)$").replace(rest.trim(), "").trim().to_string();
    let Some(stat) = STATS.iter().find(|s| (ask.cx.poe2 || s.label != "Spirit") && s.words.split('|').any(|w| w == rest)) else { return vec![] };
    let after = stat.poe2.filter(|_| ask.cx.poe2).unwrap_or(stat.after);
    let mut least: Option<u32> = number.and_then(|n| n[1].parse().ok());
    if stat.label == LEVEL { least = least.or(Some(82)) }
    let text = match least {
        _ if stat.label == SKILLS => after.to_string(),
        Some(n) if stat.label == LEVEL => format!("m level: {}", at_least(n)),
        Some(n) => format!("{}{}{after}", at_least(n), if stat.percent { "%" } else { "" }),
        None => after.trim().to_string(),
    };
    let text = format!("\"{text}\"");
    let long = text.chars().count();
    vec![Card::new(format!("regex:{text}"), "Answer", format!("Regex: {}{}", stat.label.to_lowercase(), least.map_or(String::new(), |n| format!(" {n}+"))), "Enter copies", "fas fa-magnifying-glass")
        .section(Section::rows(vec![Row::new(&text).value(format!("{long} characters"))]))
        .section(Section::line(if long > LONGEST { format!("Longer than the game's {LONGEST}-character limit.") } else { "Paste it into the stash or a vendor's search box (Ctrl+F).".into() }))
        .action(Action::copy("Copy", text))]
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_number_at_or_over_is_found() {
        for n in [0, 1, 9, 10, 11, 19, 20, 45, 90, 99, 100, 101, 109, 110, 150, 199, 200, 250, 989, 990, 999u32] {
            let r = regex::Regex::new(&format!("^(?:{})$", super::at_least(n))).unwrap();
            for x in 0..=999u32 { assert_eq!(r.is_match(&x.to_string()), x >= n, "{x} for {n}: {r}") }
        }
    }
}
