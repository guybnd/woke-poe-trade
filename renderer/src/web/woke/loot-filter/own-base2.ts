// Our own filter skeleton for PoE 2 (own-base.ts has PoE 1's and the why):
// what is left once the Loot tab's rows and your rules have had their say.
// Same tiers as PoE 1's where PoE 2 has the same thing, so the editor, the
// Alt+F card and the Loot tab read it the same way; only PoE 2's item classes
// and conditions (WaystoneTier, no links, no blight) differ. PoE 2 refuses a
// whole filter that names a class it doesn't know: every class here is one
// of data/poe2/filter-names.json's (own-base2.test.ts checks).
import { tuning } from './tuning'
import { OWN_REST_TYPE } from './own-base'
import { parseFilter } from './parse'
import type { FilterBlock } from './parse'

// The game's gear classes (lists2.ts GEAR_CLASS and its 1.0 shield split).
export const GEAR_CLASSES_2 = [
  'Body Armours', 'Boots', 'Gloves', 'Helmets', 'Bucklers', 'Foci', 'Quivers', 'Rings', 'Amulets', 'Belts',
  'Bows', 'Crossbows', 'Wands', 'Staves', 'Quarterstaves', 'Sceptres', 'Spears', 'Talismans', 'One Hand Maces',
  'Two Hand Maces', 'Flails', 'Daggers', 'Claws', 'One Hand Swords', 'Two Hand Swords', 'One Hand Axes', 'Two Hand Axes',
  'Traps', 'Tower Shields', 'Targes', 'Crest Shields'
]
const FLASK_CLASSES = ['Life Flasks', 'Mana Flasks']
const CURRENCY_LIKE = ['Stackable Currency', 'Omen', 'Map Fragments', 'Misc Map Items', 'Breachstones', 'Pinnacle Keys', 'Vault Keys', 'Expedition Logbooks', 'Tablet', 'Augment', 'Wombgifts', 'Delve Stackable Socketable Currency', 'Shards', 'Trial Coins', 'Inscribed Ultimatum']
const OTHER_CLASSES = ['Charms', 'Jewels', 'Relics', 'Small Relics', 'Medium Relics', 'Large Relics', 'Sanctified Relics', 'Quest Items', 'Pieces', 'Atlas Upgrade Items', 'Incursion Items', 'Instance Local Items']
const GEM_CLASSES = ['Uncut Skill Gems', 'Uncut Spirit Gems', 'Uncut Support Gems', 'Skill Gems', 'Support Gems']
// Waystone tiers in bands, as the map floor's PoE 1 bands (map-floor.ts).
const WAYSTONE_BANDS = [
  { from: 11, size: 45, text: [255, 255, 255], border: [255, 255, 255], bg: [40, 40, 40], sound: '5', icon: '1 White Square' },
  { from: 6, size: 40, text: [235, 235, 235], border: [200, 200, 200], bg: [25, 25, 25], sound: '4', icon: '2 White Square' },
  { from: 1, size: 35, text: [200, 200, 200], border: [150, 150, 150], bg: [0, 0, 0], sound: null, icon: null }
]

export const ALL_CLASSES_2 = [...GEAR_CLASSES_2, ...FLASK_CLASSES, ...CURRENCY_LIKE, ...OTHER_CLASSES, ...GEM_CLASSES, 'Waystones', 'Abyss Jewels']

const quoted = (names: string[]) => names.map(n => `"${n}"`).join(' ')
const rgb = (c: readonly number[]) => c.join(' ')

function levelIn (strictness: string | null): number {
  const n = Number(/^(\d)/.exec(strictness ?? '')?.[1])
  return Number.isFinite(n) && n >= 0 && n <= 6 ? n : 2
}

// Waystones by tier band; the Loot tab's rows for them go above.
function waystoneBlocks (from = 1): string[] {
  // The Loot tab's Waystones page: "Show waystones from tier", past 16 none.
  const floor = from > 1
    ? [`Hide # $type->${OWN_REST_TYPE} $tier->mapsbelow`, '\tClass == "Waystones"', `\tWaystoneTier < ${Math.min(17, from)}`, '\tSetFontSize 18', '']
    : []
  return [...floor, ...WAYSTONE_BANDS.flatMap((band, i) => [
    `Show # $type->${OWN_REST_TYPE} $tier->maps${band.from}`,
    '\tClass == "Waystones"',
    `\tWaystoneTier >= ${band.from}`,
    ...(i > 0 ? [`\tWaystoneTier < ${WAYSTONE_BANDS[i - 1].from}`] : []),
    `\tSetFontSize ${band.size}`,
    `\tSetTextColor ${rgb(band.text)} 255`,
    `\tSetBorderColor ${rgb(band.border)} 255`,
    `\tSetBackgroundColor ${rgb(band.bg)} 255`,
    ...(band.sound ? [`\tPlayAlertSound ${band.sound} 300`] : []),
    ...(band.icon ? [`\tMinimapIcon ${band.icon}`] : []),
    ''
  ])]
}

// Vaal uniques (the parity table's unique specials, 2026-12-12): PoE 1's
// special uniques (6-links, replicas, synthesised...) don't drop in PoE 2,
// but a unique with a Vaal unique mod is worth a look whatever its base, and
// a Vaal unique shows at least as a normal unique. Above the Loot tab's
// unique rows (compose.ts), so a cheap base can't hide one.
export function vaalUniqueBlocks (): FilterBlock[] {
  const blocks = parseFilter([
    `Show # $type->${OWN_REST_TYPE} $tier->vaalmodunique`,
    '\tHasVaalUniqueMod True',
    '\tRarity Unique',
    '\tSetFontSize 45',
    '\tSetTextColor 0 0 0 255',
    '\tSetBorderColor 0 240 190 255',
    '\tSetBackgroundColor 188 96 37 255',
    '\tPlayAlertSound 3 300',
    '\tPlayEffect Purple',
    '\tMinimapIcon 0 Purple Star',
    '',
    `Show # $type->${OWN_REST_TYPE} $tier->vaaluniques`,
    '\tIsVaalUnique True',
    '\tRarity Unique',
    '\tSetFontSize 42',
    '\tSetTextColor 188 96 37 255',
    '\tSetBorderColor 188 96 37 255',
    '\tSetBackgroundColor 53 13 13 255',
    '\tPlayAlertSound 3 300',
    '\tPlayEffect Brown',
    '\tMinimapIcon 1 Brown Star',
    ''
  ].join('\n')).blocks
  for (const b of blocks) { b.dirty = true; b.added = true }
  return blocks
}

export function ownBaseText2 (strictness: string | null, cap: number | null = null, waystonesFrom = 1): string {
  const level = cap == null ? levelIn(strictness) : Math.min(cap, levelIn(strictness))
  const t = tuning()
  const flasksOff = level >= t.flasksOffFrom
  const jewelsOff = level >= t.rareJewelsOffFrom
  const soft = level === 0 && t.softShowsAll
  const hideOr = (tier: string) => soft ? `Show # $type->${OWN_REST_TYPE} $tier->${tier}` : `Hide # $type->${OWN_REST_TYPE} $tier->${tier}`
  return [
    '#===============================================================================================================',
    '# woke-poe-trade: own loot filter for Path of Exile 2',
    `#TYPE: ${strictness ?? '2-SEMI-STRICT'}`,
    '#===============================================================================================================',
    '',
    hideOr('plaingear'),
    '\tAreaLevel >= 65',
    '\tRarity <= Magic',
    `\tClass == ${quoted(GEAR_CLASSES_2)}`,
    soft ? '\tSetFontSize 26' : '\tSetFontSize 18',
    '',
    `Show # $type->${OWN_REST_TYPE} $tier->qualityflasks`,
    '\tRarity <= Magic',
    '\tQuality >= 18',
    `\tClass == ${quoted([...FLASK_CLASSES, 'Charms'])}`,
    '\tSetFontSize 32',
    '',
    hideOr('plainflasks'),
    '\tAreaLevel >= 65',
    flasksOff ? '\tRarity <= Magic' : '\tRarity Normal',
    '\tQuality < 20',
    `\tClass == ${quoted([...FLASK_CLASSES, 'Charms'])}`,
    soft ? '\tSetFontSize 26' : '\tSetFontSize 18',
    '',
    // As PoE 1's: identified magic flasks and charms can carry the mods worth
    // keeping, so they show small; unidentified magic ones hide in maps.
    `Show # $type->${OWN_REST_TYPE} $tier->idflasks`,
    '\tAreaLevel >= 65',
    '\tRarity Magic',
    '\tIdentified True',
    `\tClass == ${quoted([...FLASK_CLASSES, 'Charms'])}`,
    '\tSetFontSize 30',
    '\tSetTextColor 136 136 255 255',
    '\tSetBorderColor 0 0 0 0',
    '\tSetBackgroundColor 0 0 0 180',
    '',
    hideOr('magicflasks'),
    '\tAreaLevel >= 65',
    '\tRarity Magic',
    '\tIdentified False',
    '\tQuality < 20',
    `\tClass == ${quoted([...FLASK_CLASSES, 'Charms'])}`,
    soft ? '\tSetFontSize 26' : '\tSetFontSize 18',
    '',
    // Below waystones (and on Soft) plain gear and flasks show in the game's
    // own colours. Without these they fell to the unknown look (magenta),
    // as a Pathfinder Coat in Act 2 did (Guy 2026-12-12).
    // Quest items (Kabala Clan Relic, Book of Specialisation...) and the
    // Sanctum keys always show, in the reference filter's quest look.
    `Show # $type->${OWN_REST_TYPE} $tier->questitems`,
    '\tClass == "Instance Local Items" "Quest Items"',
    '\tSetFontSize 42',
    '\tSetTextColor 74 230 58 255',
    '\tPlayAlertSound 3 300',
    '\tPlayEffect Green',
    '\tMinimapIcon 0 Green Pentagon',
    '',
    `Show # $type->${OWN_REST_TYPE} $tier->questlike`,
    '\tBaseType == "Bronze Key" "Gold Key" "Silver Key"',
    '\tSetFontSize 42',
    '\tSetTextColor 74 230 58 255',
    '\tPlayAlertSound 3 300',
    '\tPlayEffect Green',
    '\tMinimapIcon 0 Green Pentagon',
    '',
    `Show # $type->${OWN_REST_TYPE} $tier->campaigngear`,
    '\tRarity <= Magic',
    `\tClass == ${quoted(GEAR_CLASSES_2)}`,
    '\tSetFontSize 30',
    '',
    `Show # $type->${OWN_REST_TYPE} $tier->campaignflasks`,
    '\tRarity <= Magic',
    `\tClass == ${quoted(FLASK_CLASSES)}`,
    '\tSetFontSize 30',
    '',
    hideOr('plainjewels'),
    '\tAreaLevel >= 65',
    '\tRarity <= Magic',
    '\tClass == "Jewels"',
    soft ? '\tSetFontSize 26' : '\tSetFontSize 18',
    '',
    `${jewelsOff ? 'Hide' : 'Show'} # $type->${OWN_REST_TYPE} $tier->rarejewels`,
    '\tRarity Rare',
    '\tClass == "Jewels"',
    '\tSetFontSize 40',
    '\tSetTextColor 220 220 0 255',
    '\tSetBorderColor 220 220 0 255',
    '\tSetBackgroundColor 120 120 0 225',
    '',
    `Show # $type->${OWN_REST_TYPE} $tier->uniques`,
    '\tRarity Unique',
    '\tSetFontSize 40',
    '\tSetTextColor 175 96 37 255',
    '\tSetBorderColor 175 96 37 255',
    '\tSetBackgroundColor 53 13 13 255',
    '\tMinimapIcon 2 Brown Star',
    '',
    ...waystoneBlocks(waystonesFrom),
    `Show # $type->${OWN_REST_TYPE} $tier->rares`,
    '\tRarity Rare',
    `\tClass == ${quoted(GEAR_CLASSES_2)}`,
    '\tSetFontSize 35',
    '\tSetTextColor 255 255 119 255',
    '\tSetBorderColor 0 0 0 0',
    '\tSetBackgroundColor 0 0 0 200',
    '',
    `Show # $type->${OWN_REST_TYPE} $tier->gold`,
    '\tBaseType == "Gold"',
    '\tSetFontSize 32',
    '\tSetTextColor 255 211 90 255',
    '\tSetBorderColor 0 0 0 0',
    '\tSetBackgroundColor 0 0 0 180',
    '',
    `Show # $type->${OWN_REST_TYPE} $tier->currency`,
    `\tClass == ${quoted(CURRENCY_LIKE)}`,
    '\tSetFontSize 38',
    '\tSetTextColor 190 178 135 255',
    '\tSetBorderColor 190 178 135 255',
    '\tSetBackgroundColor 0 0 0 240',
    '',
    `Show # $type->${OWN_REST_TYPE} $tier->gems`,
    `\tClass == ${quoted(GEM_CLASSES)}`,
    '\tSetFontSize 34',
    '\tSetTextColor 27 162 155 255',
    '\tSetBorderColor 27 162 155 255',
    '\tSetBackgroundColor 0 0 0 220',
    '',
    `Show # $type->${OWN_REST_TYPE} $tier->other`,
    `\tClass == ${quoted(OTHER_CLASSES)}`,
    '\tSetFontSize 32',
    '\tSetTextColor 200 200 200 255',
    '\tSetBorderColor 120 120 120 255',
    '\tSetBackgroundColor 0 0 0 200',
    '',
    `Show # $type->${OWN_REST_TYPE} $tier->unknown`,
    '\tSetFontSize 36',
    '\tSetTextColor 255 0 255 255',
    '\tSetBorderColor 255 0 255 255',
    '\tSetBackgroundColor 100 0 100 255',
    ''
  ].join('\n')
}
