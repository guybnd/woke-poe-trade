//! The trade site's name for each item category.

use woke_core::parser::item::VisceraSlot;
use woke_core::parser::meta::ItemCategory::{self, *};

pub fn trade_id(category: &ItemCategory) -> Option<&'static str> {
    Some(match category {
        Map => "map",
        AbyssJewel => "jewel.abyss",
        Amulet => "accessory.amulet",
        Belt => "accessory.belt",
        BodyArmour => "armour.chest",
        Boots => "armour.boots",
        Bow => "weapon.bow",
        Claw => "weapon.claw",
        Dagger => "weapon.dagger",
        FishingRod => "weapon.rod",
        Flask => "flask",
        Gloves => "armour.gloves",
        Helmet => "armour.helmet",
        Jewel => "jewel",
        OneHandedAxe => "weapon.oneaxe",
        OneHandedMace => "weapon.onemace",
        OneHandedSword => "weapon.onesword",
        Quiver => "armour.quiver",
        Ring => "accessory.ring",
        RuneDagger => "weapon.runedagger",
        Sceptre => "weapon.sceptre",
        Shield => "armour.shield",
        Staff => "weapon.staff",
        TwoHandedAxe => "weapon.twoaxe",
        TwoHandedMace => "weapon.twomace",
        TwoHandedSword => "weapon.twosword",
        Wand => "weapon.wand",
        Warstaff => "weapon.warstaff",
        ClusterJewel => "jewel.cluster",
        HeistBlueprint => "heistmission.blueprint",
        HeistContract => "heistmission.contract",
        HeistTool => "heistequipment.heisttool",
        HeistBrooch => "heistequipment.heistreward",
        HeistGear => "heistequipment.heistweapon",
        HeistCloak => "heistequipment.heistutility",
        Trinket => "accessory.trinket",
        SanctumRelic => "sanctum.relic",
        Tincture => "tincture",
        Charm => "azmeri.charm",
        Idol => "idol",
        Graft => "graft",
        Chart => "chart",
        Viscera => "viscera",
        Crossbow => "weapon.crossbow",
        Spear => "weapon.spear",
        Flail => "weapon.flail",
        Talisman => "weapon.talisman",
        Trap => "weapon.trap",
        Focus => "armour.focus",
        Buckler => "armour.buckler",
        _ => return None,
    })
}

/// The site splits Viscera by the Wickerman slot the item text names.
pub fn viscera_id(slot: VisceraSlot) -> &'static str {
    match slot {
        VisceraSlot::Head => "viscera.head",
        VisceraSlot::Torso => "viscera.body",
        VisceraSlot::UpperLimb => "viscera.arm",
        VisceraSlot::LowerLimb => "viscera.leg",
    }
}
