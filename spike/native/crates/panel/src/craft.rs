//! The title bar's hammer: Craft on the checked item, as the Craft key's own
//! copy of it would open (today's craft/copy-text.ts `craftsCopy`).
use super::frame::bar_button;
use super::{Panel, PanelEvent};
use gpui::{AnyElement, ClickEvent, Context, prelude::*};
use woke_ui::widgets::tip;

const NO_MOD_LIST: [&str; 18] = ["Maps", "Waystones", "Tablet", "Tablets", "Expedition Logbook", "Expedition Logbooks", "Blueprints", "Contracts", "Misc Map Items", "Map Fragments", "Divination Cards", "Skill Gems", "Support Gems",
    "Stackable Currency", "Relics", "Trial Coins", "Inscribed Ultimatum", "Inscribed Ultimatums"];
/// PoE 1's mod list has these; anything else opens only as a unique.
const POE1: [&str; 26] = ["Jewels", "Abyss Jewels", "Helmets", "Gloves", "Boots", "Shields", "Body Armours", "Rings", "Amulets", "Belts", "Quivers", "One Hand Swords", "Thrusting One Hand Swords", "One Hand Axes",
    "One Hand Maces", "Sceptres", "Daggers", "Rune Daggers", "Claws", "Wands", "Two Hand Swords", "Two Hand Axes", "Two Hand Maces", "Staves", "Warstaves", "Bows"];
/// Jewels with no list of their own.
const POE1_NO_LIST: [&str; 6] = ["Large Cluster Jewel", "Medium Cluster Jewel", "Small Cluster Jewel", "Timeless Jewel", "Mycelium Core", "Assembled Eye Jewel"];

/// Whether a copy is one Craft takes: gear and jewels, not maps, gems or
/// currency, and not an unidentified one, whose mods can't be read yet.
pub fn crafts_copy(text: &str, poe2: bool) -> bool {
    let lines = || text.lines().map(|l| l.trim_end_matches('\r'));
    let Some(rarity) = lines().find_map(|l| l.strip_prefix("Rarity: ").filter(|r| ["Normal", "Magic", "Rare", "Unique"].contains(r))) else { return false };
    let Some(class) = lines().find_map(|l| l.strip_prefix("Item Class: ")) else { return false };
    let no_list = NO_MOD_LIST.contains(&class) || class == "Pieces" || ["Heist ", "Uncut "].iter().any(|p| class.strip_prefix(p).is_some_and(|r| !r.is_empty()));
    let tier = |l: &str| l.strip_prefix(" (Tier ").and_then(|t| t.strip_suffix(')')).is_some_and(|t| !t.is_empty() && t.bytes().all(|b| b.is_ascii_digit()));
    if no_list || lines().any(|l| l.strip_prefix("Unidentified").is_some_and(|rest| rest.is_empty() || tier(rest))) { return false }
    // A base's name, on its own line or inside a magic one's.
    let bare = || lines().any(|l| { let l = format!(" {l} "); POE1_NO_LIST.iter().any(|n| l.contains(&format!(" {n} "))) });
    poe2 || rarity == "Unique" || POE1.contains(&class) && !bare()
}

impl Panel {
    /// The tool is there, and it takes this item.
    pub(crate) fn can_craft(&self) -> bool { self.frame.craft.is_some() && crafts_copy(&self.item.raw_text, self.data.is_poe2()) }
    /// `Frame::craft` is what it says; none without the tool.
    pub(crate) fn craft_button(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let help = self.frame.craft.clone().filter(|_| crafts_copy(&self.item.raw_text, self.data.is_poe2()))?;
        Some(bar_button("craft", '\u{f6e3}', false).tooltip(tip(help)).on_click(cx.listener(|this, e: &ClickEvent, _, cx| cx.emit(PanelEvent::Craft { text: this.item.raw_text.clone(), at: e.position(), tag: None }))).into_any_element())
    }
}

#[cfg(test)]
mod tests {
    use super::crafts_copy;

    #[test]
    fn what_craft_takes() {
        let item = |class: &str, rarity: &str, name: &str| format!("Item Class: {class}\r\nRarity: {rarity}\r\n{name}\r\n--------\r\nItem Level: 84\r\n");
        for (class, rarity, name, one, two) in [
            ("Body Armours", "Rare", "Doom Shell\r\nVaal Regalia", true, true),
            ("Jewels", "Magic", "Feverish Large Cluster Jewel of Potency", false, true),
            ("Jewels", "Rare", "Doom Eye\r\nCobalt Jewel", true, true),
            ("Jewels", "Unique", "Glorious Vanity\r\nTimeless Jewel", true, true),
            ("Life Flasks", "Magic", "Divine Life Flask", false, true),
            ("Maps", "Rare", "Doom Map", false, false),
            ("Waystones", "Rare", "Waystone (Tier 15)", false, false),
            ("Heist Gear", "Rare", "Doom", false, false),
            ("Stackable Currency", "Currency", "Chaos Orb", false, false),
            ("Rings", "Rare", "Gold Ring\r\n--------\r\nUnidentified", false, false),
            ("Crossbows", "Rare", "Bow\r\n--------\r\nUnidentified (Tier 3)", false, false),
        ] {
            assert_eq!((crafts_copy(&item(class, rarity, name), false), crafts_copy(&item(class, rarity, name), true)), (one, two), "{class} {name}");
        }
        assert!(!crafts_copy("VIRTUAL_ITEM", true));
    }
}
