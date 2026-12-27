//! A Chronicle of Atzoatl's rooms (TypeScript's atzoatl-rules.ts): which ones
//! are rows, and which of those start ticked.

use crate::filters::types::StatFilter;
use woke_core::parser::item::{INCURSION_ROOM_OBSTRUCTED, INCURSION_ROOM_OPEN};

/// The best rooms: ticked. The game now calls Throne of Atziri "Cradle of Creation".
const TICKED: &[&str] = &[
    "Apex of Atzoatl",
    "Throne of Atziri (Tier 3)",
    "Locus of Corruption (Tier 3)",
    "Doryani's Institute (Tier 3)",
    "Apex of Ascension (Tier 3)",
    "Wealth of the Vaal (Tier 3)",
    "Atlas of Worlds (Tier 3)",
];
const PLAIN: &[&str] = &[
    "Treasury (Tier 2)",
    "Office of Cartography (Tier 2)",
    "Hall of Heroes (Tier 2)",
    "Hall of Legends (Tier 3)",
    "Museum of Artefacts (Tier 3)",
    "Hall of War (Tier 3)",
    "Factory (Tier 3)",
    "Sadist's Den (Tier 3)",
    "Court of Sealed Death (Tier 3)",
    "Glittering Halls (Tier 3)",
    "House of the Others (Tier 3)",
];
/// Kept out of the way.
const GREEDY: &[&str] = &[
    "Vault (Tier 1)",
    "Surveyor's Study (Tier 1)",
    "Hall of Mettle (Tier 1)",
    "Warehouses (Tier 2)",
    "Barracks (Tier 2)",
    "Engineering Department (Tier 2)",
    "Torture Cages (Tier 2)",
    "Hall of Locks (Tier 2)",
    "Jewellery Forge (Tier 2)",
    "Breach Containment Chamber (Tier 2)",
    "Storm of Corruption (Tier 3)",
    "Chamber of Iron (Tier 3)",
    "Hall of Champions (Tier 3)",
    "Toxic Grove (Tier 3)",
    "Hybridisation Chamber (Tier 3)",
    "Defense Research Lab (Tier 3)",
    "Crucible of Flame (Tier 3)",
    "Conduit of Lightning (Tier 3)",
    "Sanctum of Immortality (Tier 3)",
];
/// Worth nothing: no row.
const DROPPED: &[&str] = &[
    "Banquet Hall",
    "Antechamber",
    "Passageways",
    "Cloister",
    "Tunnels",
    "Cellar",
    "Chasm",
    "Halls",
    "Tombs",
    "Pits",
    "Shrine of Empowerment (Tier 1)",
    "Sanctum of Unity (Tier 2)",
    "Temple Nexus (Tier 3)",
    "Corruption Chamber (Tier 1)",
    "Catalyst of Corruption (Tier 2)",
    "Gemcutter's Workshop (Tier 1)",
    "Department of Thaumaturgy (Tier 2)",
    "Sacrificial Chamber (Tier 1)",
    "Hall of Offerings (Tier 2)",
    "Storage Room (Tier 1)",
    "Guardhouse (Tier 1)",
    "Workshop (Tier 1)",
    "Torment Cells (Tier 1)",
    "Strongbox Chamber (Tier 1)",
    "Jeweller's Workshop (Tier 1)",
    "Splinter Research Lab (Tier 1)",
    "Tempest Generator (Tier 1)",
    "Hurricane Engine (Tier 2)",
    "Armourer's Workshop (Tier 1)",
    "Armoury (Tier 2)",
    "Sparring Room (Tier 1)",
    "Arena of Valour (Tier 2)",
    "Poison Garden (Tier 1)",
    "Cultivar Chamber (Tier 2)",
    "Hatchery (Tier 1)",
    "Automaton Lab (Tier 2)",
    "Trap Workshop (Tier 1)",
    "Temple Defense Workshop (Tier 2)",
    "Flame Workshop (Tier 1)",
    "Omnitect Forge (Tier 2)",
    "Lightning Workshop (Tier 1)",
    "Omnitect Reactor Plant (Tier 2)",
    "Pools of Restoration (Tier 1)",
    "Sanctum of Vitality (Tier 2)",
];
/// No row either, but an open one reaches the obstructed rooms.
const EXPLOSIVES: &[&str] = &[
    "Explosives Room (Tier 1)",
    "Demolition Lab (Tier 2)",
    "Shrine of Unmaking (Tier 3)",
];

pub fn apply_rules(rows: &mut Vec<StatFilter>) {
    let is = |row: &StatFilter, rooms: &[&str]| {
        row.stat_ref.strip_prefix("Has Room: ").is_some_and(|room| rooms.contains(&room))
    };
    let explosives = rows.iter().any(|r| r.option == Some(INCURSION_ROOM_OPEN) && is(r, EXPLOSIVES));
    rows.retain_mut(|row| {
        row.disabled = !is(row, TICKED);
        if is(row, DROPPED) || is(row, EXPLOSIVES) {
            return false;
        }
        let greedy = is(row, GREEDY);
        if row.option == Some(INCURSION_ROOM_OBSTRUCTED) && (greedy || is(row, TICKED) || is(row, PLAIN)) {
            // Obstructed and open rooms alike, if there is a way in.
            row.option = None;
            if !explosives {
                return false;
            }
        }
        if greedy {
            row.hidden = Some("filters.hide_greedy");
        }
        true
    });
}
