// The copy Craft opens when it isn't the Craft key's: the price check's item,
// or a search entry made into one (a base Normal at item level 82, a unique
// at typical rolls). No app imports: tests load it on its own.
import { ITEM_BY_REF, isPoe2Data, type BaseType } from '@/assets/data'

// A base from search starts at item level 82: every top tier can roll there.
export const BASE_ITEM_LEVEL = 82

// Gear and jewels, any rarity Craft takes; not maps, waystones, tablets or
// anything else with no mod list.
const RARITY = /^Rarity: (?:Normal|Magic|Rare|Unique)\r?$/m
const NO_MOD_LIST = /^Item Class: (?:Maps|Waystones|Tablets|Expedition Logbooks|Heist .+|Blueprints|Contracts|Misc Map Items|Map Fragments|Divination Cards|Skill Gems|Support Gems|Stackable Currency|Relics|Trial Coins|Inscribed Ultimatum|Pieces)\r?$/m

/** Whether a copy is one Craft takes. */
export function craftsCopy (text: string): boolean {
  return RARITY.test(text) && /^Item Class: /m.test(text) && !NO_MOD_LIST.test(text)
}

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
  return info.namespace === 'ITEM' && !!info.craftable && !/Map|Flask|Charm|Tincture|Heist|Contract|Blueprint|Graft|Idol|Waystone|Tablet/.test(info.craftable.category)
}

/** The copy Craft opens for a search entry: a Normal base at item level 82,
 *  or a unique with its mods at typical rolls. null when there's none. */
export async function entryText (info: BaseType): Promise<string | null> {
  if (info.namespace === 'UNIQUE') {
    const base = info.unique ? ITEM_BY_REF('ITEM', info.unique.base)?.[0] : undefined
    const cls = base ? await classOf(base) : null
    if (!base || !cls) return null
    if (isPoe2Data()) {
      const { loadPoe2Uniques } = await import('@/assets/data/poe2/wiki')
      const u = (await loadPoe2Uniques().catch(() => null))?.get(info.refName)
      return uniqueText(info.refName, base.refName, cls, u?.implicit ?? [], u?.explicit ?? [])
    }
    const { loadUniqueMods } = await import('../ui/tooltip/item-tip')
    const mods = await loadUniqueMods(info.refName).catch(() => null)
    return uniqueText(info.refName, base.refName, cls, mods?.implicits ?? [], mods?.explicits ?? [])
  }
  const cls = await classOf(info)
  return cls ? baseText(info.refName, cls) : null
}
