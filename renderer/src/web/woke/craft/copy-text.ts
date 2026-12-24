// The copy Craft opens when it isn't the Craft key's: the price check's item,
// or a search entry made into one (a base Normal at item level 82, a unique
// at typical rolls). No app imports: tests load it on its own.
import { ITEM_BY_REF, isPoe2Data, type BaseType } from '@/assets/data'

// A base from search starts at item level 82: every top tier can roll there.
export const BASE_ITEM_LEVEL = 82

// Gear and jewels, any rarity Craft takes; not maps, waystones, tablets or
// anything else with no mod list.
const RARITY = /^Rarity: (?:Normal|Magic|Rare|Unique)\r?$/m
const NO_MOD_LIST = /^Item Class: (?:Maps|Waystones|Tablets?|Expedition Logbooks|Heist .+|Blueprints|Contracts|Misc Map Items|Map Fragments|Divination Cards|Skill Gems|Support Gems|Uncut .+|Stackable Currency|Relics|Trial Coins|Inscribed Ultimatums?|Pieces)\r?$/m
// PoE 1's mod list (craft-mods.json) is weapons, armour, jewellery, belts,
// quivers, jewels and abyss jewels: a cluster jewel, flask, chart or the like
// opens nowhere but a unique.
const POE1_MOD_LIST = /^Item Class: (?:Jewels|Abyss Jewels|Helmets|Gloves|Boots|Shields|Body Armours|Rings|Amulets|Belts|Quivers|(?:Thrusting )?One Hand Swords|One Hand Axes|One Hand Maces|Sceptres|Daggers|Rune Daggers|Claws|Wands|Two Hand Swords|Two Hand Axes|Two Hand Maces|Staves|Warstaves|Bows)\r?$/m

/** Whether a copy is one Craft takes. Unidentified: no modifiers to read yet. */
export function craftsCopy (text: string): boolean {
  if (!RARITY.test(text) || !/^Item Class: /m.test(text) || NO_MOD_LIST.test(text) || /^Unidentified(?: \(Tier \d+\))?\r?$/m.test(text)) return false
  return isPoe2Data() || /^Rarity: Unique\r?$/m.test(text) || (POE1_MOD_LIST.test(text) && !POE1_NO_LIST_JEWEL.test(text))
}
// PoE 1 jewels with no list of their own (cluster jewels wait for their enchant
// setup; Timeless jewels and Mycelium Core roll none): their copy names the base,
// on its own line or inside a magic one's name ("Feverish Large Cluster Jewel of Potency").
const POE1_NO_LIST_JEWEL = /^(?:.+ )?(?:(?:Large|Medium|Small) Cluster Jewel|Timeless Jewel|Mycelium Core|Assembled Eye Jewel)(?: .+)?\r?$/m

/** "+(10-20) to Strength" as a rolled copy line at the middle of its range:
 *  "+15(10-20) to Strength". Craft's Divine Orb reads the range. */
export function typicalRoll (line: string): string {
  return line.replace(/\((-?\d+(?:\.\d+)?)-(-?\d+(?:\.\d+)?)\)/g, (_, a: string, b: string) => {
    const lo = Number(a)
    const hi = Number(b)
    const dec = a.includes('.') || b.includes('.')
    const mid = dec ? Math.round((lo + hi) / 2 * 10) / 10 : Math.round((lo + hi) / 2)
    return `${mid}(${a}-${b})`
  })
}

/** A Normal base's copy at an item level. */
export function baseText (name: string, itemClass: string, itemLevel = BASE_ITEM_LEVEL): string {
  return [`Item Class: ${itemClass}`, 'Rarity: Normal', name, '--------', `Item Level: ${itemLevel}`].join('\n')
}

/** A unique's copy, its mods at typical rolls. */
export function uniqueText (name: string, base: string, itemClass: string, implicits: readonly string[], explicits: readonly string[]): string {
  const section = (header: string, lines: readonly string[]) => lines.length ? ['--------', ...lines.flatMap(l => [header, ...typicalRoll(l).split('\n')])] : []
  return [
    `Item Class: ${itemClass}`,
    'Rarity: Unique',
    name,
    base,
    '--------',
    `Item Level: ${BASE_ITEM_LEVEL}`,
    ...section('{ Implicit Modifier }', implicits),
    ...section('{ Unique Modifier }', explicits)
  ].join('\n')
}

/** The game's item class for a base ("Crossbows", "Body Armours"). */
async function classOf (base: BaseType): Promise<string | null> {
  if (isPoe2Data()) {
    const { gearClassOf } = await import('../loot-filter/gear-classes2')
    return gearClassOf(base.craftable?.category, base.refName, (base as BaseType & { tags?: string[] }).tags)
  }
  const { classOfBase } = await import('../loot-filter/item-search')
  return classOfBase(base) ?? null
}

/** Whether search can open Craft on this entry: gear or a jewel base, or a unique on one. */
export function craftsEntry (info: BaseType | undefined): boolean {
  if (!info) return false
  if (info.namespace === 'UNIQUE') return !!info.unique && !!ITEM_BY_REF('ITEM', info.unique.base)?.[0]?.craftable
  if (info.namespace !== 'ITEM' || !info.craftable) return false
  if (isPoe2Data()) return POE2_BASES.test(info.craftable.category)
  return POE1_BASES.test(info.craftable.category) && !POE1_NO_LIST_JEWEL.test(info.refName)
}
// The base categories each game's mod list has.
const POE1_BASES = /^(?:Jewel|Abyss Jewel|Helmet|Gloves|Boots|Shield|Body Armour|Ring|Amulet|Belt|Quiver|One-Handed (?:Sword|Axe|Mace)|Two-Handed (?:Sword|Axe|Mace)|Sceptre|Dagger|Rune Dagger|Claw|Wand|Staff|Warstaff|Bow)$/
const POE2_BASES = /^(?:Helmet|Gloves|Boots|Shield|Buckler|Focus|Body Armour|Ring|Amulet|Belt|Quiver|One Hand (?:Sword|Axe|Mace)|Two Hand (?:Sword|Axe|Mace)|Sceptre|Dagger|Claw|Wand|Staff|Warstaff|Bow|Crossbow|Spear|Flail|Talisman|TrapTool|Jewel|Flask|Charm)$/

/** The copy Craft opens for a search entry: a Normal base at item level 82,
 *  or a unique with its mods at typical rolls. null when there's none. */
export async function entryText (info: BaseType): Promise<string | null> {
  if (info.namespace === 'UNIQUE') {
    const base = info.unique ? ITEM_BY_REF('ITEM', info.unique.base)?.[0] : undefined
    const cls = base ? await classOf(base) : null
    if (!base || !cls) return null
    if (isPoe2Data()) {
      const { loadPoe2Uniques } = await import('@/assets/data/poe2/wiki')
      const { copiedLines } = await import('../ui/tooltip/poe2/hidden-lines')
      const u = (await loadPoe2Uniques().catch(() => null))?.get(info.refName)
      return uniqueText(info.refName, base.refName, cls, copiedLines(u?.implicit), copiedLines(u?.explicit))
    }
    const { loadUniqueMods } = await import('../ui/tooltip/item-tip')
    const mods = await loadUniqueMods(info.refName).catch(() => null)
    return uniqueText(info.refName, base.refName, cls, mods?.implicits ?? [], mods?.explicits ?? [])
  }
  const cls = await classOf(info)
  if (!cls) return null
  // With its damage or defences and its implicit; bare when those can't be loaded.
  const full = await import('./base-copy').then(m => m.fullBaseCopy(info, BASE_ITEM_LEVEL)).catch(() => null)
  return full ?? baseText(info.refName, cls)
}
