// Chronicles of Atzoatl: which rooms a temple is bought for.
import { stat } from '@/assets/data'
import { IncursionRoom } from '@/parser/ParsedItem'
import type { StatFilter } from '../interfaces'

/** Left out, folded away, listed, or ticked from the start. */
type Worth = 'no' | 'folded' | 'listed' | 'ticked'

/** Rooms that open the obstructed ones. */
const EXPLOSIVES = [
  stat('Has Room: Explosives Room (Tier 1)'),
  stat('Has Room: Demolition Lab (Tier 2)'),
  stat('Has Room: Shrine of Unmaking (Tier 3)')
]

/** Rooms worth nothing at any tier. */
const PLAIN = [
  ...EXPLOSIVES,
  stat('Has Room: Antechamber'),
  stat('Has Room: Banquet Hall'),
  stat('Has Room: Cellar'),
  stat('Has Room: Chasm'),
  stat('Has Room: Cloister'),
  stat('Has Room: Halls'),
  stat('Has Room: Passageways'),
  stat('Has Room: Pits'),
  stat('Has Room: Tombs'),
  stat('Has Room: Tunnels'),
  stat('Has Room: Shrine of Empowerment (Tier 1)'),
  stat('Has Room: Sanctum of Unity (Tier 2)'),
  stat('Has Room: Temple Nexus (Tier 3)')
]

type Upgrades = [tier1: string, tier2: string, tier3: string]

/** Rooms by what each of their tiers is worth. */
const UPGRADES: Array<{ worth: [Worth, Worth, Worth], rooms: Upgrades[] }> = [{
  worth: ['no', 'no', 'ticked'],
  rooms: [
    // corrupts an item twice
    [stat('Has Room: Corruption Chamber (Tier 1)'), stat('Has Room: Catalyst of Corruption (Tier 2)'), stat('Has Room: Locus of Corruption (Tier 3)')],
    // corrupts a gem twice
    [stat('Has Room: Gemcutter\'s Workshop (Tier 1)'), stat('Has Room: Department of Thaumaturgy (Tier 2)'), stat('Has Room: Doryani\'s Institute (Tier 3)')],
    // takes a unique item for another
    [stat('Has Room: Sacrificial Chamber (Tier 1)'), stat('Has Room: Hall of Offerings (Tier 2)'), stat('Has Room: Apex of Ascension (Tier 3)')]
  ]
}, {
  worth: ['folded', 'listed', 'ticked'],
  rooms: [
    // chests of currency
    [stat('Has Room: Vault (Tier 1)'), stat('Has Room: Treasury (Tier 2)'), stat('Has Room: Wealth of the Vaal (Tier 3)')],
    // corrupted maps
    [stat('Has Room: Surveyor\'s Study (Tier 1)'), stat('Has Room: Office of Cartography (Tier 2)'), stat('Has Room: Atlas of Worlds (Tier 3)')]
  ]
}, {
  worth: ['folded', 'listed', 'listed'],
  rooms: [
    // a Timeless Monolith
    [stat('Has Room: Hall of Mettle (Tier 1)'), stat('Has Room: Hall of Heroes (Tier 2)'), stat('Has Room: Hall of Legends (Tier 3)')]
  ]
}, {
  worth: ['no', 'folded', 'listed'],
  rooms: [
    // chests of items
    [stat('Has Room: Storage Room (Tier 1)'), stat('Has Room: Warehouses (Tier 2)'), stat('Has Room: Museum of Artefacts (Tier 3)')],
    // pack size
    [stat('Has Room: Guardhouse (Tier 1)'), stat('Has Room: Barracks (Tier 2)'), stat('Has Room: Hall of War (Tier 3)')],
    // quantity of items in the temple
    [stat('Has Room: Workshop (Tier 1)'), stat('Has Room: Engineering Department (Tier 2)'), stat('Has Room: Factory (Tier 3)')],
    // tormented spirits
    [stat('Has Room: Torment Cells (Tier 1)'), stat('Has Room: Torture Cages (Tier 2)'), stat('Has Room: Sadist\'s Den (Tier 3)')],
    // strongboxes
    [stat('Has Room: Strongbox Chamber (Tier 1)'), stat('Has Room: Hall of Locks (Tier 2)'), stat('Has Room: Court of Sealed Death (Tier 3)')],
    // rarity of items
    [stat('Has Room: Jeweller\'s Workshop (Tier 1)'), stat('Has Room: Jewellery Forge (Tier 2)'), stat('Has Room: Glittering Halls (Tier 3)')],
    // Unstable Breaches. The game now calls the first one Anomaly Research Lab.
    [stat('Has Room: Splinter Research Lab (Tier 1)'), stat('Has Room: Breach Containment Chamber (Tier 2)'), stat('Has Room: House of the Others (Tier 3)')]
  ]
}, {
  worth: ['no', 'no', 'folded'],
  rooms: [
    [stat('Has Room: Tempest Generator (Tier 1)'), stat('Has Room: Hurricane Engine (Tier 2)'), stat('Has Room: Storm of Corruption (Tier 3)')],
    [stat('Has Room: Armourer\'s Workshop (Tier 1)'), stat('Has Room: Armoury (Tier 2)'), stat('Has Room: Chamber of Iron (Tier 3)')],
    [stat('Has Room: Sparring Room (Tier 1)'), stat('Has Room: Arena of Valour (Tier 2)'), stat('Has Room: Hall of Champions (Tier 3)')],
    [stat('Has Room: Poison Garden (Tier 1)'), stat('Has Room: Cultivar Chamber (Tier 2)'), stat('Has Room: Toxic Grove (Tier 3)')],
    [stat('Has Room: Hatchery (Tier 1)'), stat('Has Room: Automaton Lab (Tier 2)'), stat('Has Room: Hybridisation Chamber (Tier 3)')],
    [stat('Has Room: Trap Workshop (Tier 1)'), stat('Has Room: Temple Defense Workshop (Tier 2)'), stat('Has Room: Defense Research Lab (Tier 3)')],
    // The game now calls the second ones Royal Forge and Grand Reactor.
    [stat('Has Room: Flame Workshop (Tier 1)'), stat('Has Room: Omnitect Forge (Tier 2)'), stat('Has Room: Crucible of Flame (Tier 3)')],
    [stat('Has Room: Lightning Workshop (Tier 1)'), stat('Has Room: Omnitect Reactor Plant (Tier 2)'), stat('Has Room: Conduit of Lightning (Tier 3)')],
    [stat('Has Room: Pools of Restoration (Tier 1)'), stat('Has Room: Sanctum of Vitality (Tier 2)'), stat('Has Room: Sanctum of Immortality (Tier 3)')]
  ]
}]

const WORTH = new Map<string, Worth>([
  ...PLAIN.map(room => [room, 'no'] as const),
  [stat('Has Room: Apex of Atzoatl'), 'ticked'],
  // The game now calls it Cradle of Creation (Tier 3); our data keeps the old ref.
  [stat('Has Room: Throne of Atziri (Tier 3)'), 'ticked'],
  ...UPGRADES.flatMap(({ worth, rooms }) => rooms.flatMap(tiers => tiers.map((room, i) => [room, worth[i]] as const)))
])

export function applyRules (rows: StatFilter[]) {
  const is = (row: StatFilter, state: IncursionRoom) => row.option!.value === state
  const canOpen = rows.some(row => EXPLOSIVES.includes(row.statRef) && is(row, IncursionRoom.Open))

  const kept = rows.filter(row => {
    const worth = WORTH.get(row.statRef)
    return !worth || (worth !== 'no' && (canOpen || !is(row, IncursionRoom.Obstructed)))
  })
  for (const row of kept) {
    const worth = WORTH.get(row.statRef)
    row.disabled = worth !== 'ticked'
    if (worth === 'folded') row.hidden = 'filters.hide_greedy'
    // An obstructed room is searched open or not: the explosives get you in.
    if (worth && is(row, IncursionRoom.Obstructed)) row.option = undefined
  }
  rows.splice(0, rows.length, ...kept)
}
