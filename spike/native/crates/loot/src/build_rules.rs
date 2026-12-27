//! Rules for your build's gems, links, uniques and bases (build-rules.ts).

use crate::doc::{Block, Cond, Visibility};
use crate::{Ctx, Str, act, cond, l, tables_gen as t};
use serde::{Deserialize, Serialize};

pub const TYPE: Str = l!("woke->build");

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Switches {
    pub gems: bool,
    pub links: bool,
    pub uniques: bool,
    pub bases: bool,
    pub hide_weapons: bool,
}
impl Switches {
    /// As the settings have them; one that isn't there is as for a new player.
    pub fn read(v: &serde_json::Value) -> Switches {
        let d = Switches::default();
        let on = |k: &str, or: bool| v[k].as_bool().unwrap_or(or);
        Switches { gems: on("gems", d.gems), links: on("links", d.links), uniques: on("uniques", d.uniques), bases: on("bases", d.bases), hide_weapons: on("hideWeapons", d.hide_weapons) }
    }
}
impl Default for Switches {
    fn default() -> Switches {
        Switches { gems: true, links: true, uniques: true, bases: false, hide_weapons: false }
    }
}

/// What the rules read of a build.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct BuildInput {
    pub build_name: Str,
    pub gems: Vec<Str>,
    /// `r`, `g`, `b` or `w`.
    pub link_colours: Vec<Str>,
    pub unique_bases: Vec<Str>,
    pub rare_bases: Vec<Str>,
    pub weapon_classes: Vec<Str>,
}

pub fn weapon_classes(cx: &Ctx) -> &'static [Str] {
    if cx.poe2() { t::WEAPON_CLASSES2 } else { t::WEAPON_CLASSES }
}

pub fn blocks(cx: &Ctx, b: &BuildInput, on: &Switches) -> Vec<Block> {
    let poe2 = cx.poe2();
    let mut out = Vec::new();
    let name = b.build_name.replace(['\r', '\n'], " ");
    let mut put = |tier: &str, label: &str, visibility, conds: Vec<Cond>, actions| {
        let comment = Str::from(format!("$type->{TYPE} $tier->{tier} woke: {label} (build: {name})"));
        out.push(Block { section: l!("Your build"), ..Block::made(visibility, comment, TYPE, Str::from(tier), conds, actions) });
    };
    let levelling = cond!("AreaLevel", "<", if poe2 { 65i64 } else { 68 });
    if on.gems && !poe2 && !b.gems.is_empty() {
        put(
            "gems",
            "gems in your build",
            Visibility::Show,
            vec![levelling.clone(), cond!("Class", "==", "Skill Gems", "Support Gems"), cond!("BaseType", "==", ..&b.gems)],
            vec![
                act!("SetFontSize", "40"),
                act!("SetTextColor", "27", "162", "155", "255"),
                act!("SetBorderColor", "27", "162", "155", "255"),
                act!("SetBackgroundColor", "12", "30", "30", "240"),
                act!("PlayEffect", "Cyan", "Temp"),
                act!("MinimapIcon", "1", "Cyan", "Triangle"),
            ],
        );
    }
    if on.uniques && !b.unique_bases.is_empty() {
        put(
            "uniques",
            "bases of the uniques in your build",
            Visibility::Show,
            vec![cond!("Rarity", "", "Unique"), cond!("BaseType", "==", ..&b.unique_bases)],
            vec![
                act!("SetFontSize", "45"),
                act!("SetTextColor", "175", "96", "37", "255"),
                act!("SetBorderColor", "175", "96", "37", "255"),
                act!("SetBackgroundColor", "53", "13", "13", "255"),
                act!("PlayAlertSound", "3", "300"),
                act!("PlayEffect", "Brown"),
                act!("MinimapIcon", "0", "Brown", "Star"),
            ],
        );
    }
    let coloured: Vec<&Str> = b.link_colours.iter().filter(|c| *c != "w").collect();
    if on.links && !poe2 && coloured.len() >= 2 {
        let (big, small) = (coloured.len().min(4), coloured.len().min(3));
        for size in [Some(big), (small != big).then_some(small)].into_iter().flatten() {
            let group = coloured[..size].iter().map(|c| c.to_uppercase()).collect::<String>();
            let wide = size >= 4;
            for (rarity, text) in [("Normal", act!("SetTextColor", "200", "200", "200", "255")), ("Magic", act!("SetTextColor", "136", "136", "255", "255")), ("Rare", act!("SetTextColor", "255", "255", "119", "255"))] {
                put(
                    &format!("links{size}"),
                    &format!("{size}-link in your colours"),
                    Visibility::Show,
                    vec![levelling.clone(), cond!("Rarity", "", rarity), cond!("LinkedSockets", ">=", size as i64), cond!("SocketGroup", "", group.as_str())],
                    vec![
                        act!("SetFontSize", if wide { "42" } else { "38" }),
                        text,
                        act!("SetBorderColor", "212", "166", "74", "255"),
                        act!("SetBackgroundColor", "40", "30", "10", "240"),
                        act!("MinimapIcon", if wide { "1" } else { "2" }, "Yellow", "Diamond"),
                    ],
                );
            }
        }
    }
    if on.bases && !b.rare_bases.is_empty() {
        put(
            "bases",
            "rare bases your build wears",
            Visibility::Show,
            vec![cond!("Rarity", "", "Rare"), cond!("BaseType", "==", ..&b.rare_bases)],
            vec![
                act!("SetFontSize", "40"),
                act!("SetTextColor", "255", "255", "119", "255"),
                act!("SetBorderColor", "255", "255", "119", "255"),
                act!("SetBackgroundColor", "30", "30", "10", "240"),
                act!("MinimapIcon", "2", "Yellow", "Hexagon"),
            ],
        );
    }
    if on.hide_weapons && !b.weapon_classes.is_empty() {
        let others: Vec<&Str> = weapon_classes(cx).iter().filter(|c| !b.weapon_classes.contains(c)).collect();
        if !others.is_empty() {
            put(
                "otherweapons",
                "white and blue weapons your build does not use",
                Visibility::Hide,
                vec![levelling, cond!("Rarity", "", "Normal", "Magic"), cond!("Class", "==", ..others)],
                vec![act!("DisableDropSound", "True")],
            );
        }
    }
    out
}
