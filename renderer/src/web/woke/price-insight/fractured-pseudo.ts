// Right-click "Change to pseudo" (Guy's pick, 2026-12-16). Loaded with the
// row menu, not at startup.

import { ModifierType } from '@/parser/modifiers'
import type { ParsedItem } from '@/parser'
import { toRaw } from 'vue'
import type { FilterOrGroup, StatFilter } from '@/web/price-check/filters/interfaces'
import { FilterTag } from '@/web/price-check/filters/interfaces'
import { filterPseudo } from '@/web/price-check/filters/pseudo'

const isFilter = (s: FilterOrGroup): s is StatFilter => !('group' in s && s.group)
/** Guy's pick (2026-12-16): a fractured mod that makes no total of its own
 *  (the item's only res) can be changed into its pseudo total from the
 *  right-click menu: the total it would make alone, unless the list already
 *  has that total. The per-element total folds into the wider one, as it does
 *  for any item (fire res alone reads as total Elemental Resistance). */
export function fracturedPseudo (f: StatFilter, stats: FilterOrGroup[], item: ParsedItem, percent: number): StatFilter | undefined {
  if (f.not || f.tag === FilterTag.Pseudo || f.sources.length !== 1) return undefined
  const source = f.sources[0]
  if (source.modifier.info.type !== ModifierType.Fractured) return undefined
  const ctx = {
    item,
    searchInRange: percent,
    filters: [] as StatFilter[],
    groups: [],
    statsByType: [{ stat: source.stat.stat, type: ModifierType.Fractured, sources: f.sources }]
  }
  filterPseudo(ctx)
  const made = ctx.filters.filter(p => p.tag === FilterTag.Pseudo && p.roll)
  const total = made.find(p => !p.hidden) ?? made[0]
  if (!total) return undefined
  const listed = stats.filter(isFilter).some(s => s.statRef === total.statRef)
  if (listed) return undefined
  total.hidden = undefined
  total.disabled = f.disabled
  return total
}

// The fractured row each pseudo total from "Change to pseudo" replaced.
const asPseudo = new WeakMap<StatFilter, StatFilter>()

/** The row menu's line: "Change to pseudo" on a lone fractured mod, "Back to
 *  the fractured mod" on the total it became. */
export function pseudoMenu (f: StatFilter, stats: FilterOrGroup[], item: ParsedItem, percent: number) {
  if (asPseudo.has(toRaw(f))) return [{ label: 'Back to the fractured mod', action: () => backToFractured(f, stats) }]
  if (!f.swapPick && fracturedPseudo(toRaw(f), stats, item, percent)) return [{ label: 'Change to pseudo', action: () => changeToPseudo(f, stats, item, percent) }]
  return []
}

/** Swaps the row for its pseudo total in the list. */
export function changeToPseudo (f: StatFilter, stats: FilterOrGroup[], item: ParsedItem, percent: number) {
  const raw = toRaw(f)
  const total = fracturedPseudo(raw, stats, item, percent)
  const i = stats.findIndex(s => toRaw(s) === raw)
  if (!total || i < 0) return
  stats.splice(i, 1, total)
  asPseudo.set(total, raw)
}

/** Puts the fractured row back in its total's place, with the total's tick. */
export function backToFractured (f: StatFilter, stats: FilterOrGroup[]) {
  const raw = toRaw(f)
  const row = asPseudo.get(raw)
  const i = stats.findIndex(s => toRaw(s) === raw)
  if (!row || i < 0) return
  row.disabled = f.disabled
  stats.splice(i, 1, row)
  asPseudo.delete(raw)
}
