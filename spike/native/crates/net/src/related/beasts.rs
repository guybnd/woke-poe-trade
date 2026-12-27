//! The Blood Altar's recipes for a captured beast.

use super::re;
use serde::Deserialize;
use std::collections::HashMap;

#[derive(Clone, Debug, Default, Deserialize)]
pub struct Recipe {
    /// The game's heading and result: "Create a Unique" / "Ring".
    pub g: String,
    pub r: String,
    /// Conditions and the mod it adds, one line each.
    #[serde(default)]
    pub n: Vec<String>,
    /// The beasts it needs.
    pub b: Vec<String>,
    /// Slots any red beast fills.
    pub red: Option<u32>,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct Bestiary {
    pub recipes: Vec<Recipe>,
    /// A spirit boss's uniques, by the boss's first name.
    #[serde(default)]
    pub dens: HashMap<String, Vec<String>>,
}

fn first(s: &str, f: impl Fn(char) -> String) -> String {
    let mut chars = s.chars();
    chars.next().map_or(String::new(), |c| f(c) + chars.as_str())
}
fn lc(s: &str) -> String {
    first(s, |c| c.to_lowercase().collect())
}

impl Recipe {
    /// "Unique Ring", "Portal to Farrul's Den".
    pub fn title(&self) -> String {
        let (g, r) = (self.g.as_str(), self.r.as_str());
        match g {
            "Create a Unique" => format!("Unique {r}"),
            "Create a Rare" => format!("Rare {r}"),
            "Open a Portal" => format!("Portal {r}"),
            "Create Currency Items" => first(r.strip_prefix("A stack of ").unwrap_or(r), |c| c.to_uppercase().collect()),
            "Create an Imprint" => format!("Imprint {}", lc(r)),
            "Corrupt a Map" => format!("Corrupt a map {}", lc(r)),
            "Convert this Unique Item" => format!("Turn a unique {}", lc(r)),
            "Craft an Aspect Skill onto an Item" => r.into(),
            "Add a Mod to a Life or Mana Flask" => format!("Life or mana flask: {}", lc(r)),
            "Add a Mod to a Utility Flask" => format!("Utility flask: {}", lc(r)),
            // The game's own spelling.
            _ if g.starts_with("Fracture ") => {
                let g = if g.contains("Modifers") { g.replacen("Modifers", "mods", 1) } else { g.replacen("Modifer", "mod", 1) };
                format!("{g} {}", lc(r))
            }
            _ if ["Apply", "Modify an Item", "Sacrifice"].iter().any(|s| g.starts_with(s)) => format!("{g} {}", lc(r)),
            _ => r.into(),
        }
    }
    /// The recipe as the game words it, for the title's hover.
    pub fn words(&self) -> String {
        [format!("{}: {}", self.g, self.r)].into_iter().chain(self.n.iter().cloned()).collect::<Vec<_>>().join("\n")
    }
    /// The named beasts beside `me`.
    pub fn others<'a>(&'a self, me: &'a str) -> impl Iterator<Item = &'a str> {
        self.b.iter().map(String::as_str).filter(move |b| *b != me)
    }
    /// All the named beasts; None when one has no price.
    pub fn cost(&self, price: impl Fn(&str) -> Option<f64>) -> Option<f64> {
        self.b.iter().map(|b| price(b)).sum()
    }
}

impl Bestiary {
    pub fn with(&self, beast: &str) -> impl Iterator<Item = &Recipe> {
        self.recipes.iter().filter(move |r| r.b.iter().any(|b| b == beast))
    }
}

/// "Craicic Sand Spitter, the Cave Dweller" without its by-name.
pub fn short_beast(name: &str) -> &str {
    name.split(',').next().unwrap_or(name)
}

/// The copy's chance in percent to survive its sacrifice.
pub fn keep_chance(text: &str) -> Option<u32> {
    let line = re!(r"^(\d+)(?:\(\d+-\d+\))?% chance not to be consumed when sacrificed at the Blood Altar$");
    text.lines().find_map(|l| line.captures(l.trim())?[1].parse().ok())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn recipe(g: &str, r: &str) -> Recipe {
        Recipe { g: g.into(), r: r.into(), b: vec!["A, the First".into(), "B".into()], ..Recipe::default() }
    }

    #[test]
    fn titles_and_costs() {
        assert_eq!(recipe("Create Currency Items", "A stack of 4 Jeweller's Orbs").title(), "4 Jeweller's Orbs");
        assert_eq!(recipe("Create Currency Items", "orb of Fusing").title(), "Orb of Fusing");
        assert_eq!(recipe("Fracture a Modifer", "On a Rare Item").title(), "Fracture a mod on a Rare Item");
        assert_eq!(recipe("Open a Portal", "to Farrul's Den").title(), "Portal to Farrul's Den");
        let r = recipe("Create a Unique", "Ring");
        assert_eq!(r.cost(|b| (b == "B").then_some(2.0)), None);
        assert_eq!(r.cost(|_| Some(2.0)), Some(4.0));
        assert_eq!(r.others("B").map(short_beast).collect::<Vec<_>>(), ["A"]);
        assert_eq!(keep_chance("x\n20(10-20)% chance not to be consumed when sacrificed at the Blood Altar\r\n"), Some(20));
    }
}
