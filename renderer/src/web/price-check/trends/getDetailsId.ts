// Which poe.ninja row prices an item: the name the row goes by and, where
// poe.ninja lists a thing more than once, its variant ("20/20c", "84, Shaper",
// "Heavy Belt, 6L").
import { ItemCategory, ItemRarity, type ParsedItem } from '@/parser'
import { ARMOUR, JEWELLERY, WEAPON } from '@/parser/meta'
import { isPoe2Data, type BaseType } from '@/assets/data'
import { SPECIAL_SUPPORT_GEM, gemNinjaName, imbuedSupport } from '@/web/woke/shared/gem-ninja-name'
import { GRAND_SPECTRUM, MAGEBLOOD, flasksVariant, forbiddenQuery, grandSpectrumKind, shrineBeltQuery } from '@/web/woke/shared/unique-mod-variant'
import { ASSUMED_LEVEL, wombgiftLevel } from '@/web/woke/shared/price-row'
import { floorToBracket } from '../filters/create-item-filters'

interface NinjaRow {
  ns: BaseType['namespace']
  name: string
  variant: string | undefined
}

/** A piece of gear that is worth something for its base, level and influences. */
export function isValuableBasetype ({ rarity, category }: ParsedItem): boolean {
  if (rarity !== ItemRarity.Normal && rarity !== ItemRarity.Magic && rarity !== ItemRarity.Rare) return false
  return category != null &&
    (category === ItemCategory.Quiver || JEWELLERY.has(category) || ARMOUR.has(category) || WEAPON.has(category))
}

/** The row of this exact item, or null where poe.ninja prices only its base (rares) or a map tier. */
export function exactDetailsId (item: ParsedItem): NinjaRow | null {
  if (isValuableBasetype(item) || item.category === ItemCategory.Map) return null
  return getDetailsId(item) ?? null
}

export function getDetailsId (item: ParsedItem): NinjaRow | undefined {
  const { info, category, rarity } = item

  if (category === ItemCategory.Gem || category === ItemCategory.Map) {
    // PoE 2's rows have no variant: a lineage support gem is priced by name
    // ("Ahn's Citadel"), and a waystone has none yet and keeps its own name
    // ("Waystone (Tier 15)", the tier already in it).
    if (isPoe2Data()) return rowOf(item)
    return category === ItemCategory.Gem ? gemRow(item) : mapRow(item)
  }
  // A captured beast goes by its name alone, a unique one too (Black Mórrigan,
  // the Firsts): those have no unique base for uniqueRow to go by.
  if (info.namespace === 'CAPTURED_BEAST') return rowOf(item)
  if (rarity === ItemRarity.Unique) return uniqueRow(item)
  if (isValuableBasetype(item)) return baseRow(item)
  // The ScryingOrb list (PoE 1) is one row per map area, named by the area
  // alone ("Desert Spring"). Every name is an area's and none is an item's
  // (Covens), so an area with no row finds none.
  if (info.refName === 'Scrying Orb' && item.mapArea && !isPoe2Data()) {
    return { ns: 'ITEM', name: item.mapArea.refName, variant: undefined }
  }
  if (info.refName === 'Filled Coffin') return coffinRow(item)
  if (category === ItemCategory.ClusterJewel && rarity === ItemRarity.Normal) return clusterRow(item)
  // PoE 1 Wombgifts go by item level ("Ancient Wombgift", "40"); one checked by
  // name has none and is a map drop's.
  return rowOf(item, isPoe2Data() ? [] : [wombgiftLevel(info.refName, item.itemLevel ?? ASSUMED_LEVEL)])
}

// The levels poe.ninja lists these at: an item goes with the highest it reaches.
const COFFIN_LEVELS = [1, 70, 80, 84]
const CLUSTER_LEVELS = [1, 50, 68, 75, 84]

function rowOf ({ info }: ParsedItem, variant: Array<string | null | undefined> = [], name = info.refName): NinjaRow {
  return { ns: info.namespace, name, variant: variant.filter(part => part != null).join(', ') || undefined }
}

const refsOf = (item: ParsedItem) => item.statsByType.map(calc => calc.stat.ref)

const rollOf = (stat: ParsedItem['statsByType'][number] | undefined) => stat?.sources[0]?.contributes?.value

// "Map (Tier 16)" / "T0, Gen-24". poe.ninja puts T0 in every map's variant.
function mapRow (item: ParsedItem): NinjaRow {
  if (item.rarity === ItemRarity.Unique) return rowOf(item, ['T0'])
  const { mapTier } = item
  return rowOf(item,
    ['T0', mapTier ? 'Gen-24' : 'Atlas'],
    mapTier != null ? `${item.info.refName} (Tier ${mapTier})` : item.info.refName)
}

// A coffin goes by its one line, with the number it rolled.
function coffinRow (item: ParsedItem): NinjaRow {
  const [line] = item.statsByType
  return rowOf(item,
    [String(floorToBracket(item.itemLevel!, COFFIN_LEVELS))],
    line.stat.ref.replace('#', String(line.sources[0].contributes?.value)))
}

// A normal cluster jewel goes by its enchant ("12% increased Fire Damage", two
// lines joined by ", " in the game's order), with its passive count and item
// level band ("8 passives, 84").
const CLUSTER_PASSIVES = /^Adds (\d+) Passive Skills? \(enchant\)$/m
const CLUSTER_GRANTS = /^Added Small Passive Skills grant: (.+) \(enchant\)$/gm

function clusterRow (item: ParsedItem): NinjaRow | undefined {
  const text = item.rawText.replaceAll('\r', '')
  const passives = CLUSTER_PASSIVES.exec(text)?.[1]
  const grants = Array.from(text.matchAll(CLUSTER_GRANTS), grant => grant[1])
  if (!item.itemLevel || !passives || !grants.length) return undefined
  return rowOf(item, [`${passives} passives`, String(floorToBracket(item.itemLevel, CLUSTER_LEVELS))], grants.join(', '))
}

// Two influences are listed in this order: "83, Shaper/Elder".
const INFLUENCE_ORDER = ['Shaper', 'Elder', 'Crusader', 'Redeemer', 'Warlord', 'Hunter']

function baseRow (item: ParsedItem): NinjaRow | undefined {
  const { influences, itemLevel } = item
  if (influences.length > 2) return undefined
  return rowOf(item, [
    itemLevel! >= 86 ? '86+' : String(itemLevel),
    INFLUENCE_ORDER.filter(name => influences.some(influence => influence === name)).join('/') || null
  ])
}

// Gems whose every level has a row of its own; any other counts as level 1
// until it reaches 20.
const LISTED_BY_LEVEL = [...SPECIAL_SUPPORT_GEM, 'Portal', 'Brand Recall', 'Blood and Sand']

// "21/20c": level, quality and whether it's corrupted.
function gemRow (item: ParsedItem): NinjaRow | undefined {
  const { info, gemLevel: level, quality } = item
  // A Vaal transfigured gem is "Vaal Ice Nova (Ice Nova of Frostbolts)"
  // (gem-ninja-name.ts; the game's copy of one is unverified).
  const name = gemNinjaName(info, item.vaalGem)

  if (item.imbuedGem) {
    // The ImbuedGem list goes by gem and support only ("Boneshatter" / "Cast On
    // Critical Strike"). The plain gem's price is far off, so with the support
    // unread there's no row. ITEM: every list but SkillGem is filed under it
    // (market/types.ts namespaceForType), which keeps these out of the gem's
    // own versions.
    const support = imbuedSupport(refsOf(item))
    return support ? { ns: 'ITEM', name, variant: support } : undefined
  }

  const corrupted = item.isCorrupted ? 'c' : ''
  // Awakened Empower, Enlighten and Enhance are listed at level 1 (with
  // quality) and at their top level, 4 and 5c (without).
  const isAwakenedSpecial = info.refName.startsWith('Awakened ') && SPECIAL_SUPPORT_GEM.includes(info.refName.slice('Awakened '.length))
  if (isAwakenedSpecial && level! >= (info.gem?.maxLevel ?? 20)) return rowOf(item, [`${level}${corrupted}`], name)

  const listedLevel = LISTED_BY_LEVEL.includes(info.refName) || level! >= 20 ? level : 1
  const hasNoQuality = !quality || SPECIAL_SUPPORT_GEM.includes(info.refName) ||
    (info.refName === 'Brand Recall' && item.isCorrupted)
  // From 16% a few Gemcutter's Prisms make it 20%, so it's priced as that.
  const listedQuality = hasNoQuality ? '' : `/${quality >= 16 && quality <= 20 ? 20 : quality}`
  return rowOf(item, [`${listedLevel}${listedQuality}${info.refName === 'Portal' ? '' : corrupted}`], name)
}

// "Shadows and Dust, Assassin's Mitts, 6L": what sets this copy apart, its
// base, its links.
function uniqueRow (item: ParsedItem): NinjaRow | undefined {
  if (!isPoe2Data()) {
    const { refName } = item.info
    const refs = refsOf(item)
    // Two lists of their own: an identified Forbidden Flame or Flesh by its
    // notable (ForbiddenJewel), Screams of the Desiccated by its shrine buffs
    // (ShrineBelt). With its buffs unread or unknown, or Foulborn (no such
    // rows), the belt has its plain row.
    const listed = forbiddenQuery(refName, refs) ?? (item.isFoulborn ? null : shrineBeltQuery(refName, refs))
    if (listed) return listed
  }
  if (!item.uniqueBase) return undefined

  const linked = item.sockets?.linked
  return rowOf(item, [uniqueKind(item), uniqueBaseName(item), linked ? `${linked}L` : null])
}

function uniqueBaseName ({ category, uniqueBase }: ParsedItem): string | null {
  switch (category) {
    case ItemCategory.Flask: return null
    case ItemCategory.SanctumRelic: return 'Relic'
    case ItemCategory.Tincture: return 'Tincture'
    default: return uniqueBase!.refName
  }
}

// Uniques poe.ninja lists by the mods they came with: the first kind whose
// lines are all on the item.
const KINDS_BY_MODS: Record<string, Array<[kind: string, ...refs: string[]]>> = {
  "Atziri's Splendour": [
    ['Armour/Evasion/ES', '#% increased Armour, Evasion and Energy Shield'],
    ['Evasion/ES', '#% increased Evasion and Energy Shield', '+# to maximum Energy Shield'],
    ['Evasion/ES/Life', '#% increased Evasion and Energy Shield', '+# to maximum Life'],
    ['Armour/ES', '#% increased Armour and Energy Shield', '+# to maximum Energy Shield'],
    ['Armour/ES/Life', '#% increased Armour and Energy Shield', '+# to maximum Life'],
    ['Armour/Evasion', '#% increased Armour and Evasion', '+# to maximum Life'],
    ['ES', '#% increased Energy Shield', '+# to maximum Energy Shield'],
    ['Evasion', '#% increased Evasion Rating', '+# to maximum Life'],
    ['Armour', '#% increased Armour', '+# to maximum Life']
  ],
  "Volkuur's Guidance": [
    ['Cold', 'Adds # to # Cold Damage to Spells and Attacks'],
    ['Fire', 'Adds # to # Fire Damage to Spells and Attacks'],
    ['Lightning', 'Adds # to # Lightning Damage to Spells and Attacks']
  ],
  "Doryani's Invitation": [
    ['Physical', '#% increased Global Physical Damage'],
    ['Fire', '#% increased Fire Damage'],
    ['Cold', '#% increased Cold Damage'],
    ['Lightning', '#% increased Lightning Damage']
  ],
  'Impresence': [
    ['Cold', 'Adds # to # Cold Damage'],
    ['Chaos', 'Adds # to # Chaos Damage'],
    ['Fire', 'Adds # to # Fire Damage'],
    ['Lightning', 'Adds # to # Lightning Damage'],
    ['Physical', 'Adds # to # Physical Damage']
  ],
  'The First Crest': [
    ['Experience', 'Aureus Coins are converted to Experience upon defeating the Herald of the Scourge'],
    ['Relics', 'Aureus Coins are converted to Relics upon defeating the Herald of the Scourge'],
    ['Tainted Currency', 'Aureus Coins are converted to Tainted Currency upon defeating the Herald of the Scourge']
  ]
}

const ABYSSAL = ['Bubonic Trail', 'Lightpoacher', 'Shroud of the Lightless', 'Tombfist']

// Null for a unique with one kind, and for one whose telling mod wasn't read:
// that one is priced by its base.
function uniqueKind (item: ParsedItem): string | null {
  const unique = item.info.refName
  const refs = refsOf(item)
  const byMods = KINDS_BY_MODS[unique]
  if (byMods) return byMods.find(([, ...needed]) => needed.every(ref => refs.includes(ref)))?.[0] ?? null

  const rolled = (ref: string) => rollOf(item.statsByType.find(calc => calc.stat.ref === ref))
  if (ABYSSAL.includes(unique)) {
    const sockets = rollOf(item.statsByType.find(calc => calc.type === 'explicit' && calc.stat.ref === 'Has # Abyssal Sockets'))
    return sockets === 1 ? '1 Jewel' : sockets === 2 ? '2 Jewels' : null
  }
  if (unique === 'Voices') {
    const passives = rolled('Adds # Small Passive Skills which grant nothing')
    return passives === 3 || passives === 5 || passives === 7 ? `${passives} passives` : null
  }
  if (isPoe2Data()) return null
  // PoE 1 lists these two only by kind ("5 Flasks", "Endurance"), so one whose
  // mod is unread finds no row at all: never the cheapest kind's price. PoE 2's
  // Mageblood has one plain row.
  if (unique === MAGEBLOOD) {
    const flasks = rolled('Leftmost # Magic Utility Flask constantly applies its Flask Effect to you')
    return flasks != null ? flasksVariant(flasks) : null
  }
  if (unique === GRAND_SPECTRUM) return grandSpectrumKind(refs)
  return null
}
