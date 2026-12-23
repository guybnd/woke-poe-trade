// "Add a mod" before anything is typed (Guy's pick, 21 Dec): the stats your
// active PoB build has first, marked, for whatever item is checked; with no
// build, ones like those already picked and the ones that sell on this gear.
// Typing keeps your build's stats first too (searchAddIndex `build`). Only
// mods this item can roll are offered. Loaded when the box is first opened.
import { ItemCategory, ItemRarity, parseClipboard, type ParsedItem } from '@/parser'
import { WEAPON } from '@/parser/meta'
import { ModifierType } from '@/parser/modifiers'
import { isPoe2Data } from '@/assets/data'
import { loadCraftModFile, ModPool, type CraftModFile } from '../craft/pool'
import { poe1KindOf } from '../craft/item'
import { useActiveBuild } from '../pob-builds/active'
import { isGearSlot, loadoutOf } from '../pob-builds/build-model'
import { pobItemText } from '../pob-builds/item-text'
import { slotsFor } from '../pob-builds/swap-check'
import type { LoadoutPick, PobDetails, PobItem } from '../pob-builds/widget'
import { wantedListFor } from '@/web/price-check/filters/wanted-mods'
import { entriesByText, statKey, type AddEntry, type AddHit } from './add-mod-search'

export const SUGGEST_LIMIT = 8

/** What this item can roll, as statKeys; null for one with no mod list (a map, a flask, a unique). */
export async function rollableStats (item: ParsedItem): Promise<ReadonlySet<string> | null> {
  if (item.rarity === ItemRarity.Unique) return null
  const game = isPoe2Data() ? 'poe2' : 'poe1'
  const file = await loadCraftModFile(game)
  const kindOf = game === 'poe2' ? (await import('../craft/poe2/kind')).poe2KindOf : poe1KindOf
  const kind = kindOf(item, file)
  return kind ? rollsOf(game, kind, file) : null
}
export function rollsOf (game: 'poe1' | 'poe2', kind: string, file: CraftModFile): ReadonlySet<string> {
  const pool = new ModPool(game, kind, file)
  return new Set([...pool.mods, ...pool.desecrated].flatMap(m => m.text.split('\n').map(statKey)))
}

/** The build's gear and jewels in use, each with the slot it's in ("Jewel" for the tree's). */
export function buildItems (d: PobDetails, level: number | null, act: number | null, pick?: LoadoutPick): Array<{ slot: string, item: PobItem }> {
  const l = loadoutOf(d, level, act, pick)
  const gear = (l.itemSet?.item.slots ?? []).filter(s => isGearSlot(s.slot) || /Abyssal/i.test(s.slot))
  return [
    ...gear.map(s => ({ slot: /Abyssal/i.test(s.slot) ? 'Jewel' : s.slot, item: s.item })),
    ...(l.tree?.jewels ?? []).map(item => ({ slot: 'Jewel', item }))
  ]
}

const isJewel = (c: ItemCategory | undefined) => c === ItemCategory.Jewel || c === ItemCategory.AbyssJewel

/** The build's stats, most wanted first: the ones on its gear in this item's
 *  slot, then those on the most pieces. Uniques are left out: their mods come
 *  with the item, they aren't stats the build looks for. */
export function buildStats (items: ReadonlyArray<{ slot: string, item: PobItem }>, category: ItemCategory | undefined): string[] {
  const own = new Set(slotsFor(category))
  if (category && WEAPON.has(category)) own.add('Weapon 2')
  if (isJewel(category)) own.add('Jewel')
  const weight = new Map<string, number>()
  for (const { slot, item } of items) {
    if (item.rarity !== 'RARE' && item.rarity !== 'MAGIC') continue
    const parsed = parseClipboard(pobItemText(item))
    if (parsed.isErr()) continue
    const refs = new Set(parsed.value.statsByType
      .filter(s => s.type !== ModifierType.Implicit && s.type !== ModifierType.Enchant && s.type !== ModifierType.Pseudo)
      .map(s => s.stat.ref))
    for (const r of refs) weight.set(r, (weight.get(r) ?? 0) + (own.has(slot) ? 10 : 1))
  }
  return [...weight].sort((a, b) => b[1] - a[1]).map(([r]) => r)
}

// Jewels have no list in wanted-mods.json: the mods that sell on them.
export const JEWEL_WANTED: Record<'poe1' | 'poe2', string[]> = {
  poe1: [
    '#% increased maximum Life', '#% increased maximum Energy Shield', '#% to Global Critical Strike Multiplier', '#% increased Attack Speed',
    '#% to Damage over Time Multiplier', '# to maximum Life', '#% to Critical Strike Multiplier with Elemental Skills', '#% increased Cast Speed',
    'Minions have #% increased maximum Life', '#% to all Elemental Resistances', '# to maximum Energy Shield', 'Adds # to # Lightning Damage to Attacks'
  ],
  poe2: [
    '#% increased Critical Damage Bonus', '#% increased Attack Speed', '#% increased Cast Speed',
    '#% increased maximum Energy Shield', 'Minions have #% increased maximum Life', 'Minions deal #% increased Damage',
    '#% increased Magnitude of Ailments you inflict', '#% increased Spell Damage', '#% increased Area of Effect', '#% increased Elemental Damage'
  ]
}

/** The mods that sell on this kind of gear. */
export function popularStats (item: ParsedItem): readonly string[] {
  return isJewel(item.category) ? JEWEL_WANTED[isPoe2Data() ? 'poe2' : 'poe1'] : wantedListFor(item)?.wanted ?? []
}

/** The active build's stats for this item; read in a computed, it follows the build. */
export function activeBuildStats (item: ParsedItem): string[] {
  const b = useActiveBuild()
  const d = b.details.value
  return d ? buildStats(buildItems(d, b.level.value, b.act.value, b.loadout.value), item.category) : []
}

// Words that say nothing of what a stat is about.
const PLAIN = new Set(['to', 'of', 'with', 'and', 'the', 'your', 'you', 'have', 'has', 'all', 'adds', 'increased', 'reduced', 'more', 'less', 'chance', 'maximum', 'damage', 'total', 'level', 'gain', 'as', 'for', 'on', 'per', 'second', 'rating', 'a', 'an', 'deal', 'from'])
const aboutOf = (text: string) => text.toLowerCase().split(/[^a-z]+/).filter(w => w.length > 2 && !PLAIN.has(w)).map(w => w.replace(/s$/, ''))

// A damage type says less than what it's on: Fire Resistance is like Cold
// Resistance before it's like fire damage.
const TYPES = new Set(['fire', 'cold', 'lightning', 'chaos', 'physical', 'elemental'])

/** How much a stat is about what the ones picked are: by the telling words they share. */
export function likeness (ref: string, picked: readonly string[]): number {
  const about = new Set(picked.flatMap(aboutOf))
  return aboutOf(ref).reduce((n, w) => n + (!about.has(w) ? 0 : TYPES.has(w) ? 1 : 3), 0)
}

// A total in the list counts these already: with it there, they aren't offered.
const res = (t: string) => `#% to ${t} resistance`
const ELE = [res('fire'), res('cold'), res('lightning'), '#% to all elemental resistances', '#% to fire and cold resistances', '#% to fire and lightning resistances', '#% to cold and lightning resistances']
const COUNTED: Record<string, string[]> = {
  '# total maximum life': ['# to maximum life'],
  '# total maximum mana': ['# to maximum mana'],
  '# total maximum energy shield': ['# to maximum energy shield'],
  '#% total elemental resistance': ELE,
  '#% total resistance': [...ELE, res('chaos')],
  '#% total to chaos resistance': [res('chaos')],
  '# total to strength': ['# to strength'],
  '# total to dexterity': ['# to dexterity'],
  '# total to intelligence': ['# to intelligence'],
  '# total to all attributes': ['# to all attributes']
}

export type SuggestFrom = 'build' | 'like' | 'popular'
export interface Suggestion extends AddHit { from: SuggestFrom }

/**
 * The list for an empty box. `rolls`: what the item can roll; `have`: the
 * stats already on the item's list or added; `picked`: those of them ticked.
 */
export function suggestAdds (index: readonly AddEntry[], o: {
  rolls: ReadonlySet<string>
  build: readonly string[]
  popular: readonly string[]
  have: readonly string[]
  picked: readonly string[]
}, limit = SUGGEST_LIMIT): Suggestion[] {
  const byKey = entriesByText(index)
  const taken = new Set(o.have.map(statKey).flatMap(k => [k, ...COUNTED[k] ?? []]))
  const out: Suggestion[] = []
  const add = (text: string, from: SuggestFrom) => {
    const key = statKey(text)
    if (out.length >= limit || taken.has(key) || !o.rolls.has(key)) return
    const entry = byKey.get(key)
    if (!entry || taken.has(statKey(entry.ref))) return
    taken.add(key)
    taken.add(statKey(entry.ref))
    out.push({ entry, kind: 'explicit', from, ...from === 'build' ? { build: true } : {} })
  }
  for (const s of o.build) add(s, 'build')
  if (!out.length) {
    const like = [...new Set([...o.popular, ...o.rolls].map(statKey))]
      .map(s => ({ s, n: likeness(s, o.picked) }))
      .filter(x => x.n > 0)
      .sort((a, b) => b.n - a.n)
    // Half the list at most: the popular ones follow.
    let left = limit / 2
    for (const { s } of like) {
      if (!left) break
      const before = out.length
      add(s, 'like')
      if (out.length > before) left--
    }
  }
  for (const s of o.popular) add(s, 'popular')
  return out
}
