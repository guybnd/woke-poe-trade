// The Craft tool's item setup (Guy, 16 Dec): pick a type, a base and an item
// level, change the rarity, go back to white, or start with no hovered item.
// A base becomes an item the usual way: a made-up advanced copy of it, white,
// read like any other (its defences pick PoE 1's mod list). Pure, both games.
import type { BaseType } from '@/assets/data/interfaces'
import type { CraftGame, CraftModFile, ModPool } from './pool'
import { template } from './pool'
import type { ItemMod, Rarity, CraftItem } from './item'
import { limitsFor } from './engine'

export interface CraftBase {
  name: string
  // The data's category ("Body Armour") and the copy's "Item Class:" ("Body Armours").
  category: string
  itemClass: string
  icon: string
  // Its defences at their best ("Armour: 782"), for the made-up copy.
  props: string[]
  // "Armour", "Evasion / Energy Shield": the chips under a type with several.
  subtype: string
}

// The copy's item class for a category, where it isn't the category plus "s".
const CLASS_OF: Record<CraftGame, Record<string, string>> = {
  poe1: {
    'One-Handed Axe': 'One Hand Axes',
    'One-Handed Mace': 'One Hand Maces',
    'One-Handed Sword': 'One Hand Swords',
    'Two-Handed Axe': 'Two Hand Axes',
    'Two-Handed Mace': 'Two Hand Maces',
    'Two-Handed Sword': 'Two Hand Swords',
    'Staff': 'Staves',
    'Warstaff': 'Warstaves',
    'Boots': 'Boots',
    'Gloves': 'Gloves'
  },
  poe2: {
    Staff: 'Staves', Warstaff: 'Quarterstaves', Focus: 'Foci', TrapTool: 'Traps', Boots: 'Boots', Gloves: 'Gloves'
  }
}
export const itemClassOf = (game: CraftGame, category: string) => CLASS_OF[game][category] ?? `${category}s`

const DEFENCES: Array<[keyof NonNullable<BaseType['armour']>, string, string]> = [
  ['ar', 'Armour', 'Armour'], ['ev', 'Evasion', 'Evasion Rating'], ['es', 'Energy Shield', 'Energy Shield'], ['ward', 'Ward', 'Ward']
]

/** Every base the Craft tool has a mod list for, from the item data. */
export function craftBases (game: CraftGame, items: Iterable<BaseType>, file: CraftModFile): CraftBase[] {
  const kinds = Object.keys(file.classes)
  const listed = new Map<string, boolean>()
  const has = (cls: string) => {
    let ok = listed.get(cls)
    if (ok == null) { const k = cls.replace(/ /g, '_'); ok = kinds.some(x => x === k || x.startsWith(`${k}_`)); listed.set(cls, ok) }
    return ok
  }
  const out: CraftBase[] = []
  const seen = new Set<string>()
  for (const b of items) {
    const category = b.craftable?.category
    if (b.namespace !== 'ITEM' || !category || b.craftable?.uniqueOnly || seen.has(b.refName)) continue
    const itemClass = itemClassOf(game, category)
    if (!has(itemClass)) continue
    seen.add(b.refName)
    const own = DEFENCES.filter(([k]) => b.armour?.[k])
    out.push({
      name: b.refName,
      category,
      itemClass,
      icon: b.icon,
      props: own.map(([k, , line]) => `${line}: ${b.armour![k]![1]}`),
      subtype: own.map(([, label]) => label).join(' / ')
    })
  }
  return out.sort((a, b) => a.category.localeCompare(b.category) || a.name.localeCompare(b.name))
}

/** The types, each with its subtypes (empty when its bases have just one). */
export function craftTypes (bases: CraftBase[]): Array<{ category: string, subtypes: string[], count: number }> {
  const by = new Map<string, CraftBase[]>()
  for (const b of bases) by.set(b.category, [...(by.get(b.category) ?? []), b])
  return [...by].map(([category, list]) => {
    const subs = [...new Set(list.map(b => b.subtype))]
    return { category, subtypes: subs.length > 1 ? subs.sort((a, b) => a.split(' / ').length - b.split(' / ').length || a.localeCompare(b)) : [], count: list.length }
  })
}

/** A white item of this base as the game's advanced copy would show it. */
export function baseCopy (base: CraftBase, itemLevel: number): string {
  return [
    `Item Class: ${base.itemClass}`,
    'Rarity: Normal',
    base.name,
    '--------',
    ...(base.props.length ? [...base.props, '--------'] : []),
    `Item Level: ${itemLevel}`,
    '--------',
    ''
  ].join('\n')
}

/** The item's mods that a new base's list has too (by side and wording), and
 *  the ones it can't roll. A mod the data doesn't know (an essence's, a
 *  desecrated one) stays. */
export function carryMods (mods: ItemMod[], pool: ModPool): { keep: ItemMod[], gone: ItemMod[] } {
  const keep: ItemMod[] = []
  const gone: ItemMod[] = []
  for (const m of mods) {
    if (!m.mod || m.unique) { keep.push(m); continue }
    const want = template(m.mod.text)
    const same = (x: { gen: string, text: string }) => x.gen === m.gen && template(x.text) === want
    const all = [...pool.mods, ...pool.desecrated, ...pool.unlocked]
    // An essence's own mod: kept where an essence gives it on this base too.
    const next = all.find(x => same(x) && x.tier === m.mod!.tier) ?? all.find(same) ??
      (pool.essences.some(same) ? m.mod : undefined)
    if (next) keep.push({ ...m, mod: next }); else gone.push(m)
  }
  return { keep, gone }
}

/** The item at another rarity: the mods past its room come off, last first. */
export function withRarity<T extends CraftItem> (item: T, rarity: Rarity): { item: T, gone: ItemMod[] } {
  const room = limitsFor(item, rarity)
  const used = { prefix: 0, suffix: 0 }
  const kept: ItemMod[] = []
  const gone: ItemMod[] = []
  for (const m of item.mods) {
    if (m.unique || used[m.gen] < room[m.gen]) { used[m.gen]++; kept.push(m) } else gone.push(m)
  }
  // A rare made here has no name of its own yet: it shows its base.
  return { item: { ...item, rarity, name: rarity === 'rare' && item.rarity === 'rare' ? item.name : item.base, mods: kept }, gone }
}
