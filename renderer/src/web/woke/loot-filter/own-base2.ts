// Our own filter skeleton for PoE 2 (own-base.ts has PoE 1's and the why):
// what is left once the Loot tab's rows and your rules have had their say.
// Same tiers as PoE 1's where PoE 2 has the same thing, so the editor, the
// Alt+F card and the Loot tab read it the same way; only PoE 2's item classes
// and conditions (WaystoneTier, no links, no blight) differ. PoE 2 refuses a
// whole filter that names a class it doesn't know: every class here is one
// of data/poe2/filter-names.json's (test/woke/poe2/loot-filter-port.test.ts
// checks).
import { tuning } from './tuning'
import { OWN_REST_TYPE } from './own-base'
import { parseFilter } from './parse'
import { OVERSOCKET, OVERSOCKET_2, OVERSOCKET_3 } from './oversocket2'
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
// Coin: Prospero's Coin (1.0's assassin coins).
const OTHER_CLASSES = ['Charms', 'Jewels', 'Relics', 'Small Relics', 'Medium Relics', 'Large Relics', 'Sanctified Relics', 'Quest Items', 'Pieces', 'Atlas Upgrade Items', 'Incursion Items', 'Instance Local Items', 'Coin']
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

// The area level a waystone of each tier opens: 64 + tier (T1 65 .. T16 80),
// as the rest of the app (death recap, our own PoE 2 filter's hide).
export const WAYSTONE_AREA = [0, ...Array.from({ length: 16 }, (_, i) => 65 + i)]
// From Uber strict, normal and magic waystones this many tiers under the map
// you're in hide (0: none hide), as our own PoE 2 filter's WAYSTONE_GAP.
const WAYSTONE_GAP = [0, 0, 0, 0, 0, 5, 4]
const SPECIAL_WAY = { text: [255, 120, 165], bg: [60, 18, 34], icon: 'Pink Square' }

// Waystones (Guy 2026-12-12, after the jewels: check the other PoE 2 pages
// against PoE 1). PoE 1's maps have special kinds that always show and a
// floor for plain ones; PoE 2's had only the floor and three tier bands, the
// same at every Strictness. Now, top down:
// - special waystones, shown whatever the floor (PoE 1's special maps): a
//   corrupted one with 7 or more mods, and an enchanted (corruption) one;
// - the Waystones page's floor ("Show waystones from tier");
// - from Uber strict, plain waystones well under the map you're in hide;
// - an upgrade (a tier above the map you're in) shows a band louder;
// - then the tier bands.
function waystoneBlocks (from = 1, level = 2): string[] {
  const look = (size: number, text: readonly number[], border: readonly number[], bg: readonly number[], sound: string | null, icon: string | null) => [
    `\tSetFontSize ${size}`,
    `\tSetTextColor ${rgb(text)} 255`,
    `\tSetBorderColor ${rgb(border)} 255`,
    `\tSetBackgroundColor ${rgb(bg)} 255`,
    ...(sound ? [`\tPlayAlertSound ${sound} 300`] : []),
    ...(icon ? [`\tMinimapIcon ${icon}`] : []),
    ''
  ]
  const special = [
    `Show # $type->${OWN_REST_TYPE} $tier->mapscorrupt7`,
    '\tClass == "Waystones"',
    '\tCorrupted True',
    '\tHasExplicitMod >= 7 "a" "e" "i" "o" "u" "y"',
    ...look(45, [255, 255, 255], SPECIAL_WAY.text, SPECIAL_WAY.text.map(v => Math.round(v * 0.55)), '5', `0 ${SPECIAL_WAY.icon}`),
    `Show # $type->${OWN_REST_TYPE} $tier->mapsenchanted`,
    '\tClass == "Waystones"',
    '\tAnyEnchantment True',
    ...look(42, SPECIAL_WAY.text, SPECIAL_WAY.text, SPECIAL_WAY.bg, '4', `1 ${SPECIAL_WAY.icon}`)
  ]
  // The Loot tab's Waystones page: "Show waystones from tier", past 16 none.
  const floor = from > 1
    ? [`Hide # $type->${OWN_REST_TYPE} $tier->mapsbelow`, '\tClass == "Waystones"', `\tWaystoneTier < ${Math.min(17, from)}`, '\tSetFontSize 18', '']
    : []
  const gap = WAYSTONE_GAP[level] ?? 0
  const under = gap > 0
    ? [...Array(16).keys()].map(i => 16 - i).filter(t => t - gap >= 1).flatMap(t => [
        `Hide # $type->${OWN_REST_TYPE} $tier->mapsunder`,
        '\tClass == "Waystones"',
        '\tRarity Normal Magic',
        `\tWaystoneTier <= ${t - gap}`,
        `\tAreaLevel >= ${WAYSTONE_AREA[t]}`,
        '\tSetFontSize 18',
        ''
      ])
    : []
  const bandOf = (t: number) => WAYSTONE_BANDS.findIndex(b => t >= b.from)
  const upgrade = [...Array(16).keys()].map(i => 16 - i).filter(t => t >= from).flatMap(t => {
    const b = WAYSTONE_BANDS[Math.max(0, bandOf(t) - 1)]
    return [
      `Show # $type->${OWN_REST_TYPE} $tier->mapsup${t}`,
      '\tClass == "Waystones"',
      `\tWaystoneTier == ${t}`,
      `\tAreaLevel < ${WAYSTONE_AREA[t]}`,
      // Louder than its own band even at the top: a beam and a bigger icon.
      ...look(Math.min(45, b.size + 2), b.text, [255, 255, 255], b.bg, b.sound ?? '4', '0 White Square').slice(0, -1),
      '\tPlayEffect White Temp',
      ''
    ]
  })
  return [...special, ...floor, ...under, ...upgrade, ...WAYSTONE_BANDS.flatMap((band, i) => [
    `Show # $type->${OWN_REST_TYPE} $tier->maps${band.from}`,
    '\tClass == "Waystones"',
    `\tWaystoneTier >= ${band.from}`,
    ...(i > 0 ? [`\tWaystoneTier < ${WAYSTONE_BANDS[i - 1].from}`] : []),
    ...look(band.size, band.text, band.border, band.bg, band.sound, band.icon)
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
    '',
    // Unique tablets (Clear Skies...) at every Strictness (Guy 2026-12-18:
    // they're rare enough never to be spam). The Tablet row names the base
    // only, so without this a unique one went by the plain tablet's price
    // and hid from Very strict.
    `Show # $type->${OWN_REST_TYPE} $tier->uniquetablets`,
    '\tClass == "Tablet"',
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

// Over-socketed gear (oversocket2.ts) at any rarity: above the Loot tab's
// gear rows (compose.ts), so a rare's weights can't hide one. `weights`:
// the classes and item levels Rare weights score instead (their Extra
// socket row, pinned by default); this rule keeps the rest.
export { OVERSOCKET_2, OVERSOCKET_3 }
export function oversocketBlocks2 (weights?: { classes: readonly string[], from: number }): FilterBlock[] {
  const skip = weights?.classes ?? []
  const look = ['\tSetFontSize 42', '\tSetTextColor 240 0 0 255', '\tSetBorderColor 240 0 0 255', '\tSetBackgroundColor 70 0 20 255', '\tPlayAlertSound 3 300', '\tPlayEffect Orange', '\tMinimapIcon 0 Orange Pentagon', '']
  const blocks = parseFilter([
    // The weights' classes keep this rule only where the weights don't
    // score: under their item level, and identified rares (PoE 2 scores no
    // mods, weights.ts SCOPES).
    ...OVERSOCKET.flatMap(([n, all]) => [
      { n, cls: all.filter(x => !skip.includes(x)), only: [] as string[] },
      ...(weights ? [{ n, cls: all.filter(x => skip.includes(x)), only: [`\tItemLevel < ${weights.from}`] }, { n, cls: all.filter(x => skip.includes(x)), only: ['\tIdentified True', '\tRarity Rare'] }] : [])
    ]).filter(x => x.cls.length).flatMap(({ n, cls, only }) => [
      `Show # $type->${OWN_REST_TYPE} $tier->oversocket${n}`,
      '\tCorrupted False',
      `\tSockets >= ${n}`,
      ...(only.some(l => l.includes('Rarity')) ? [] : ['\tRarity Normal Magic Rare']),
      ...only,
      `\tClass == ${quoted(cls)}`,
      ...look
    ])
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
    ...waystoneBlocks(waystonesFrom, level),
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
