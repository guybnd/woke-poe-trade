//! The implicits a Vaal Orb can give a PoE 1 item (corrupted-implicits.json, from
//! the game files), with the chance of each.
use crate::Str;
use crate::item::game_class;
use serde::Deserialize;
use std::collections::HashMap;

#[derive(Deserialize)]
pub struct ImplicitFile { texts: Vec<Str>, /** Text, level, weight. */ classes: HashMap<String, Vec<(usize, i32, f64)>> }
/// One, and its share of what the Vaal Orb can give at that item level.
#[derive(Clone, Debug, PartialEq)]
pub struct ImplicitRoll { pub text: Str, pub chance: f64 }

impl ImplicitFile {
    /// Those this class can get at this item level, likeliest first.
    pub fn of(&self, class: &str, level: i32) -> Vec<ImplicitRoll> {
        let class = match class { "Abyss Jewels" => "AbyssJewel", "Warstaves" => "Warstaff", c => game_class(c) };
        let mut sum: Vec<(usize, f64)> = vec![];
        for &(t, at, weight) in self.classes.get(class).into_iter().flatten() {
            if at > level { continue }
            match sum.iter_mut().find(|s| self.texts[s.0] == self.texts[t]) { Some(s) => s.1 += weight, None => sum.push((t, weight)) }
        }
        let total = sum.iter().fold(0., |n, s| n + s.1);
        let mut out: Vec<_> = sum.into_iter().map(|(t, w)| ImplicitRoll { text: self.texts[t].clone(), chance: w / total }).collect();
        out.sort_by(|a, b| b.chance.total_cmp(&a.chance).then_with(|| woke_base::names::by_name(&a.text, &b.text)));
        out
    }
}
