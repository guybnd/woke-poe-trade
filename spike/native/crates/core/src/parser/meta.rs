//! Item categories and the sets the rules use (TypeScript's meta.ts).

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::borrow::Cow;
use std::sync::Arc;

macro_rules! categories {
    ($($name:ident = $text:literal,)*) => {
        #[derive(Debug, Clone, PartialEq, Eq, Hash)]
        pub enum ItemCategory {
            $($name,)*
            /// A class of the data this app has no name for (PoE 2's tablets,
            /// "One Hand Mace" before it reads as One-Handed Mace, ...).
            Other(Arc<str>),
        }
        impl ItemCategory {
            pub fn as_str(&self) -> &str {
                match self { $(Self::$name => $text,)* Self::Other(text) => text }
            }
        }
        impl From<&str> for ItemCategory {
            fn from(text: &str) -> Self {
                match text { $($text => Self::$name,)* _ => Self::Other(text.into()) }
            }
        }
    };
}

categories! {
    Map = "Map",
    CapturedBeast = "Captured Beast",
    MetamorphSample = "Metamorph Sample",
    Helmet = "Helmet",
    BodyArmour = "Body Armour",
    Gloves = "Gloves",
    Boots = "Boots",
    Shield = "Shield",
    Amulet = "Amulet",
    Belt = "Belt",
    Ring = "Ring",
    Flask = "Flask",
    AbyssJewel = "Abyss Jewel",
    Jewel = "Jewel",
    Quiver = "Quiver",
    Claw = "Claw",
    Bow = "Bow",
    Sceptre = "Sceptre",
    Wand = "Wand",
    FishingRod = "Fishing Rod",
    Staff = "Staff",
    Warstaff = "Warstaff",
    Dagger = "Dagger",
    RuneDagger = "Rune Dagger",
    OneHandedAxe = "One-Handed Axe",
    TwoHandedAxe = "Two-Handed Axe",
    OneHandedMace = "One-Handed Mace",
    TwoHandedMace = "Two-Handed Mace",
    OneHandedSword = "One-Handed Sword",
    TwoHandedSword = "Two-Handed Sword",
    ClusterJewel = "Cluster Jewel",
    HeistBlueprint = "Heist Blueprint",
    HeistContract = "Heist Contract",
    HeistTool = "Heist Tool",
    HeistBrooch = "Heist Brooch",
    HeistGear = "Heist Gear",
    HeistCloak = "Heist Cloak",
    Trinket = "Trinket",
    Invitation = "Invitation",
    ExpeditionLogbook = "Expedition Logbook",
    Gem = "Gem",
    Currency = "Currency",
    DivinationCard = "Divination Card",
    Voidstone = "Voidstone",
    Sentinel = "Sentinel",
    MemoryLine = "Memory Line",
    SanctumRelic = "Sanctum Relic",
    Tincture = "Tincture",
    Charm = "Charm",
    Idol = "Idol",
    Graft = "Graft",
    Chart = "Chart",
    Viscera = "Viscera",
    MercenaryWarrant = "Mercenary Warrant",
    // PoE 2's own classes, named as its data names them.
    Crossbow = "Crossbow",
    Spear = "Spear",
    Flail = "Flail",
    Talisman = "Talisman",
    Focus = "Focus",
    Buckler = "Buckler",
    Trap = "TrapTool",
}

impl Serialize for ItemCategory {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for ItemCategory {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        Ok(ItemCategory::from(&*Cow::<str>::deserialize(d)?))
    }
}

use ItemCategory::*;

impl ItemCategory {
    pub fn is_one_handed_melee(&self) -> bool {
        matches!(
            self,
            OneHandedAxe | OneHandedMace | OneHandedSword | Claw | Dagger | RuneDagger | Sceptre | Spear | Flail
        )
    }
    pub fn is_one_handed(&self) -> bool {
        *self == Wand || self.is_one_handed_melee()
    }
    pub fn is_two_handed_melee(&self) -> bool {
        matches!(self, TwoHandedAxe | TwoHandedMace | TwoHandedSword | Staff | Warstaff | Talisman)
    }
    pub fn is_weapon(&self) -> bool {
        matches!(self, FishingRod | Bow | Crossbow | Trap) || self.is_one_handed() || self.is_two_handed_melee()
    }
    pub fn is_armour(&self) -> bool {
        matches!(self, BodyArmour | Boots | Gloves | Helmet | Shield | Focus | Buckler)
    }
    pub fn is_jewellery(&self) -> bool {
        matches!(self, Amulet | Belt | Ring)
    }
    pub fn is_heist_equipment(&self) -> bool {
        matches!(self, HeistTool | HeistBrooch | HeistGear | HeistCloak)
    }
    pub fn is_magic_only_or_unique(&self) -> bool {
        matches!(self, Flask | Tincture | Voidstone | SanctumRelic | Charm)
    }
    pub fn is_consumable_craftable(&self) -> bool {
        matches!(
            self,
            Map | HeistBlueprint | HeistContract | Invitation | MemoryLine | ExpeditionLogbook | Chart
        )
    }
    /// Whether a stat group's test ("WEAPON", "Jewel", ...) takes this category.
    pub fn passes(&self, expected: &str) -> bool {
        match expected {
            "WEAPON" => self.is_weapon(),
            "ARMOUR" => self.is_armour(),
            "HEIST_EQUIPMENT" => self.is_heist_equipment(),
            _ => expected == self.as_str(),
        }
    }
}

/// Raise Spectre corpses, each also "Perfect" and "Imperfect". The item data has no class for them.
const CORPSES: [&str; 34] = [
    "Adherent of Zarokh", "Astral Lich", "Blasphemer", "Blood Demon", "Conjuror of Rot", "Dancing Sword", "Dark Marionette", "Dark Reaper",
    "Druidic Alchemist", "Eldritch Eye", "Fiery Cannibal", "Forest Tiger", "Forest Warrior", "Frozen Cannibal", "Guardian Turtle",
    "Half-remembered Goliath", "Hulking Miscreation", "Hydra", "Judgemental Spirit", "Meatsack", "Naval Officer", "Needle Horror", "Pain Artist",
    "Primal Demiurge", "Primal Thunderbird", "Runic Skeleton", "Sanguimancer Demon", "Sawblade Horror", "Serpent Warrior", "Shadow Construct",
    "Slashing Horror", "Spider Matriarch", "Spirit of Fortune", "Warlord",
];

/// A corpse item's name ("Perfect Hydra", "Imperfect Warlord", "Meatsack").
pub fn is_corpse(name: &str) -> bool {
    CORPSES.contains(&name.strip_prefix("Perfect ").or(name.strip_prefix("Imperfect ")).unwrap_or(name))
}
