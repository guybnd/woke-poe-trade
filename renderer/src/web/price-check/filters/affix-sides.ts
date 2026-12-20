// woke: a rare's mods under Prefixes and Suffixes (Guy's pick 2026-12-16).
// A row's side is the side of the item mods it reads: a total of prefixes
// only is a prefix row, of both sides a "both" row. Rows with no prefix or
// suffix behind them (properties, implicits, enchants, added mods) keep their
// place; the side rows gather where the first of them was.
import { ModifierType } from '@/parser/modifiers'
import type { ParsedModifier } from '@/parser/advanced-mod-desc'
import { FilterTag, ItemHasEmptyModifier, type FilterOrGroup, type StatFilter } from './interfaces'

export type Side = 'prefix' | 'suffix' | 'both'

export const SIDE_LABEL: Record<Side, string> = {
  prefix: 'Prefixes',
  suffix: 'Suffixes',
  both: 'Prefix and suffix'
}

const RANDOM = new Set<ModifierType>([ModifierType.Explicit, ModifierType.Fractured, ModifierType.Veiled, ModifierType.Crafted])

/** The open-affix search row ("1 Empty Suffix"). */
export function isEmptyRow (s: FilterOrGroup): s is StatFilter {
  return !s.group && s.tradeId[0] === 'item.has_empty_modifier'
}

export function sideOf (s: StatFilter): Side | null {
  if (s.tradeId[0] === 'item.has_empty_modifier') {
    return s.option?.value === ItemHasEmptyModifier.Prefix
      ? 'prefix'
      : s.option?.value === ItemHasEmptyModifier.Suffix ? 'suffix' : null
  }
  // A property (Armour: #, Attacks per Second) and other item-level rows aren't
  // a mod, though explicit mods add to them: they keep their place.
  if (s.tag === FilterTag.Property || s.tradeId[0]?.startsWith('item.')) return null
  let prefix = false
  let suffix = false
  for (const src of s.sources) {
    const info = src.modifier.info
    if (!RANDOM.has(info.type)) continue
    if (info.generation === 'prefix') prefix = true
    else if (info.generation === 'suffix') suffix = true
  }
  return prefix && suffix ? 'both' : prefix ? 'prefix' : suffix ? 'suffix' : null
}

/** The item mods behind a row, if they're all one prefix or suffix mod (a hybrid's rows each read it). */
export function soleAffixMod (s: StatFilter): ParsedModifier | null {
  if (!s.sources.length) return null
  const side = sideOf(s)
  if (side !== 'prefix' && side !== 'suffix') return null
  const mod = s.sources[0].modifier
  return s.sources.every(src => src.modifier === mod) ? mod : null
}

/** How many mods "Remove from item" took off a side: a hybrid's rows count once. */
export function removedModCount (stats: FilterOrGroup[], side: 'prefix' | 'suffix'): number {
  const mods = new Set<ParsedModifier>()
  for (const s of stats) {
    if (s.group || !s.removedMod || sideOf(s) !== side) continue
    const mod = soleAffixMod(s)
    if (mod) mods.add(mod)
  }
  return mods.size
}

const RANK: Record<Side, number> = { prefix: 0, suffix: 1, both: 2 }

/** The side rows together, prefixes, suffixes, then both; each side's open-affix row last. */
export function groupBySide<T extends { filter: FilterOrGroup }> (rows: T[], on: boolean): T[] {
  if (!on) return rows
  const sides = rows.map(r => r.filter.group ? null : sideOf(r.filter))
  const at = sides.findIndex(Boolean)
  if (at < 0) return rows
  const grouped = rows
    .map((row, k) => ({ row, side: sides[k], k }))
    .filter((r): r is { row: T, side: Side, k: number } => r.side != null)
    .sort((a, b) => RANK[a.side] - RANK[b.side] ||
      Number(isEmptyRow(a.row.filter)) - Number(isEmptyRow(b.row.filter)) || a.k - b.k)
    .map(r => r.row)
  const rest = rows.filter((_, k) => sides[k] == null)
  return [...rest.slice(0, at), ...grouped, ...rest.slice(at)]
}
