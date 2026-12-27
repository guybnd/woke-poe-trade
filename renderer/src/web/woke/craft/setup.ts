// The Craft tool's item setup: pick a type, a base and an item level, change
// the rarity, go back to white, or start with no hovered item. A base becomes
// an item the usual way: a made-up advanced copy of it, white, read like any
// other (its defences pick PoE 1's mod list). Pure, both games.
import type { BaseType } from '@/assets/data/interfaces'
import type { CraftGame, CraftModFile, ModPool } from './pool'
import { sidesOf, template } from './pool'
import { blockedBy, type BlockedType } from './metamods'
import type { ItemMod, Rarity, CraftItem } from './item'
import { limitsFor } from './engine'
import { POE1_JEWEL_KIND, changed } from './item'

export interface CraftBase {
  name: string
  // The data's category ("Body Armour") and the copy's "Item Class:" ("Body Armours").
  category: string
  itemClass: string
  icon: string
  // Its defences at their best ("Armour: 782"), for the made-up copy.
  props: string[]
  // Its defences, for the toggles ("ar", "es"), and short at their best ("AR 188 · EV 171").
  defences: Defence[]
  stats: string
  // The level it drops at (0: not known), its weapon numbers, its implicit lines
  // ("+(20-30)% to Fire Resistance"), and a number to rank it by among its type
  // (physical DPS, or its defences added up).
  level: number
  // min/max/dps: physical; ele: the rest of its base damage (Molten Hammer's fire).
  weapon?: { min: number, max: number, aps: number, crit: number, dps: number, ele: Array<{ type: string, min: number, max: number }>, edps: number }
  implicits: string[]
  rank: number
}

/** What the data says of a base beyond the item list: level, weapon, implicits. */
export type WeaponNumbers = [min: number, max: number, attackMs: number, critHundredths: number, ele?: Record<string, [number, number]>]
export interface BaseStats { level?: number, weapon?: WeaponNumbers, implicits?: string[] }
export type StatsOf = (name: string) => BaseStats | undefined
const own = <T>(o: Record<string, T> | undefined, k: string) => o && Object.hasOwn(o, k) ? o[k] : undefined
/** PoE 1: tips/bases.json (ph, at, cr, l) and tips/base-extras.json (im). */
export function poe1StatsOf (bases: Record<string, { ph?: [number, number], at?: number, cr?: number, l?: number }>, extras: Record<string, { im?: string[] }>): StatsOf {
  return name => {
    const b = own(bases, name)
    const e = own(extras, name)
    if (!b && !e) return undefined
    return { level: b?.l, weapon: b?.at ? [b.ph?.[0] ?? 0, b.ph?.[1] ?? 0, b.at, b.cr ?? 0] : undefined, implicits: e?.im }
  }
}
/** PoE 2: base-drops.json (drops, implicits, weapons). */
export function poe2StatsOf (f: { drops?: Record<string, number>, implicits?: Record<string, string[]>, weapons?: Record<string, WeaponNumbers> }): StatsOf {
  return name => ({ level: own(f.drops, name), weapon: own(f.weapons, name), implicits: own(f.implicits, name) })
}
export type Defence = 'ar' | 'ev' | 'es' | 'ward'
export const DEFENCE_NAMES: Record<Defence, string> = { ar: 'Armour', ev: 'Evasion', es: 'Energy Shield', ward: 'Ward' }
const SHORT: Record<Defence, string> = { ar: 'AR', ev: 'EV', es: 'ES', ward: 'Ward' }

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

// Each defence and its line in a copy.
const DEFENCES: Array<[Defence, string]> = [['ar', 'Armour'], ['ev', 'Evasion Rating'], ['es', 'Energy Shield'], ['ward', 'Ward']]

/** Every base the Craft tool has a mod list for, from the item data. */
export function craftBases (game: CraftGame, items: Iterable<BaseType>, file: CraftModFile, statsOf: StatsOf = () => undefined): CraftBase[] {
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
    // PoE 2's Runeforged and Runemastered bases only come as uniques: not a base to craft on.
    if (game === 'poe2' && /^Rune(?:forged|mastered) /.test(b.refName)) continue
    const itemClass = itemClassOf(game, category)
    // Jewels have a list per base (PoE 2's is named after it, "Time-Lost_Ruby"):
    // Timeless and the like have none.
    if (/Jewel$/.test(category)) {
      if (!kinds.includes(game === 'poe1' ? POE1_JEWEL_KIND[b.refName] : b.refName.replace(/ /g, '_'))) continue
    } else if (!has(itemClass)) continue
    seen.add(b.refName)
    const defs = DEFENCES.filter(([k]) => b.armour?.[k])
    const st = statsOf(b.refName)
    const w = st?.weapon
    const aps = w && w[2] > 0 ? Math.round(100000 / w[2]) / 100 : 0
    const dps = (lo: number, hi: number) => Math.round((lo + hi) / 2 * aps * 10) / 10
    const ele = Object.entries(w?.[4] ?? {}).map(([type, [lo, hi]]) => ({ type, min: lo, max: hi }))
    const weapon = w && aps ? { min: w[0], max: w[1], aps, crit: w[3] / 100, dps: dps(w[0], w[1]), ele, edps: Math.round(ele.reduce((n, e) => n + dps(e.min, e.max), 0) * 10) / 10 } : undefined
    const crit = game === 'poe2' ? 'Critical Hit Chance' : 'Critical Strike Chance'
    out.push({
      name: b.refName,
      category,
      itemClass,
      icon: b.icon,
      props: [
        ...defs.map(([k, line]) => `${line}: ${b.armour![k]![1]}`),
        ...(weapon ? [`Physical Damage: ${weapon.min}-${weapon.max}`, ...ele.map(e => `${e.type[0].toUpperCase()}${e.type.slice(1)} Damage: ${e.min}-${e.max} (${e.type})`), `${crit}: ${weapon.crit.toFixed(2)}%`, `Attacks per Second: ${weapon.aps.toFixed(2)}`] : [])
      ],
      defences: defs.map(([k]) => k),
      stats: defs.map(([k]) => `${SHORT[k]} ${b.armour![k]![1]}`).join(' · '),
      level: st?.level ?? 0,
      ...(weapon ? { weapon } : {}),
      implicits: st?.implicits ?? [],
      rank: weapon ? weapon.dps : defs.reduce((n, [k]) => n + b.armour![k]![1], 0)
    })
  }
  return out.sort((a, b) => a.category.localeCompare(b.category) || a.name.localeCompare(b.name))
}

// The types grouped as the menus show them, by the data's category in either game.
const GROUPS: Array<[string, string[]]> = [
  ['Armour', ['Body Armour', 'Helmet', 'Gloves', 'Boots', 'Shield', 'Buckler', 'Focus', 'Quiver']],
  ['One hand', ['Claw', 'Dagger', 'Rune Dagger', 'One-Handed Axe', 'One Hand Axe', 'One-Handed Mace', 'One Hand Mace', 'One-Handed Sword', 'One Hand Sword', 'Flail', 'Spear', 'Sceptre', 'Wand']],
  ['Two hand', ['Bow', 'Crossbow', 'Staff', 'Warstaff', 'Two-Handed Axe', 'Two Hand Axe', 'Two-Handed Mace', 'Two Hand Mace', 'Two-Handed Sword', 'Two Hand Sword', 'Talisman', 'TrapTool']],
  ['Jewellery', ['Amulet', 'Ring', 'Belt']],
  ['Jewels', ['Jewel', 'Abyss Jewel']]
]
// The data's category where the game calls it something else.
const LABELS: Record<CraftGame, Record<string, string>> = { poe1: {}, poe2: { TrapTool: 'Trap', Warstaff: 'Quarterstaff' } }
export const typeLabel = (game: CraftGame, category: string) => LABELS[game][category] ?? category

export interface CraftType { category: string, label: string, count: number, icon: string }
/** The types in their groups (anything not listed goes under Other), each with a base to show. */
export function craftTypes (game: CraftGame, bases: CraftBase[]): Array<{ group: string, types: CraftType[] }> {
  const by = new Map<string, CraftBase[]>()
  for (const b of bases) by.set(b.category, [...(by.get(b.category) ?? []), b])
  const type = (c: string): CraftType => ({ category: c, label: typeLabel(game, c), count: by.get(c)!.length, icon: by.get(c)!.find(b => b.icon && !b.icon.includes('NOT_FOUND'))?.name ?? by.get(c)![0].name })
  const listed = new Set(GROUPS.flatMap(([, cs]) => cs))
  const out = GROUPS.map(([group, cs]) => ({ group, types: cs.filter(c => by.has(c)).map(type) }))
  out.push({ group: 'Other', types: [...by.keys()].filter(c => !listed.has(c)).sort().map(type) })
  return out.filter(g => g.types.length)
}

/** A base under the defence toggles: none on shows all; else exactly those defences. */
export const fitsToggles = (b: CraftBase, on: ReadonlySet<Defence>) => !on.size || (b.defences.length === on.size && b.defences.every(d => on.has(d)))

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
    // Its implicits at their top roll: "+(20-30)%" -> "+30(20-30)%", as an advanced copy writes them.
    ...(base.implicits.length ? ['{ Implicit Modifier }', ...base.implicits.map(l => l.replace(/\((-?[\d.]+)-(-?[\d.]+)\)/g, '$2($1-$2)')), '--------'] : []),
    ''
  ].join('\n')
}

/** The item's mods that a new base's list has too (by side and wording), and
 *  the ones it can't roll. A mod the data doesn't know (an essence's, a
 *  desecrated one) stays. `cannotRoll`: the types the new base's implicit keeps off it. */
export function carryMods (mods: ItemMod[], pool: ModPool, cannotRoll: readonly BlockedType[] = []): { keep: ItemMod[], gone: ItemMod[] } {
  const keep: ItemMod[] = []
  const gone: ItemMod[] = []
  for (const m of mods) {
    if (!m.mod || m.unique) { keep.push(m); continue }
    if (blockedBy(m.mod, cannotRoll)) { gone.push(m); continue }
    const want = template(m.mod.text)
    const same = (x: { gen: string, text: string }) => x.gen === m.gen && template(x.text) === want
    const all = [...pool.mods, ...pool.desecrated, ...pool.unlocked].filter(x => !blockedBy(x, cannotRoll))
    // An essence's own mod: kept where an essence gives it on this base too.
    const next = all.find(x => same(x) && x.tier === m.mod!.tier) ?? all.find(same) ??
      (pool.essences.some(e => sidesOf(e).some(gen => same({ gen, text: e.text }))) ? m.mod : undefined)
    if (next) keep.push({ ...m, mod: next, ...(next === m.mod ? {} : { tier: next.tier }) }); else gone.push(m)
  }
  return { keep, gone }
}

/** The item at another rarity, by hand: what it has no room for comes off, last
 *  first. A white one has no mods at all. A fractured one is the first to stay on
 *  a Magic one (what Scouring leaves in PoE 1); a bone's mods and the marks are a
 *  Rare's only. */
export function withRarity<T extends CraftItem> (was: T, rarity: Rarity): { item: T, gone: ItemMod[] } {
  // An Upgrading Forgemark lies on a mod that can stay without it.
  const item: T = rarity === 'rare' ? was : { ...was, mods: was.mods.map(m => m.mark?.kind === 'upgrade' ? { ...m, mark: undefined } : m) }
  const room = limitsFor(item, rarity)
  const used = { prefix: 0, suffix: 0 }
  const kept = new Set<ItemMod>()
  const can = (m: ItemMod) => rarity === 'rare' || !(m.desecrated || m.unrevealed || m.mark)
  for (const m of [...item.mods.filter(m => m.fractured), ...item.mods.filter(m => !m.fractured)]) {
    if (rarity !== 'normal' && (m.unique || (can(m) && used[m.gen] < room[m.gen]))) { used[m.gen]++; kept.add(m) }
  }
  const gone = item.mods.filter(m => !kept.has(m))
  // A rare made here has no name of its own yet: it shows its base.
  const next: T = { ...changed(item, item.mods.filter(m => kept.has(m))), rarity, name: rarity === 'rare' && item.rarity === 'rare' ? item.name : item.base }
  // The room one of them gave went with it.
  if (next.extraSlots?.prefix === item.extraSlots?.prefix && next.extraSlots?.suffix === item.extraSlots?.suffix) return { item: next, gone }
  const more = withRarity(next, rarity)
  return { item: more.item, gone: [...gone, ...more.gone] }
}
