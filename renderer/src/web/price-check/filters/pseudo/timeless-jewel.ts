import { calculatedStatToFilter, FiltersCreationContext } from '../create-stat-filters'
import { sumStatsByModType } from '@/parser/modifiers'
import { FilterTag, FilterGroup } from '../interfaces'
import { tryFindAndResolveByRef, metaCountOneFilter } from './utils'
import { StatBetter, STATS_ITERATOR } from '@/assets/data'
import type { Stat } from '@/assets/data'
import type { ModifierType, StatCalculated } from '@/parser/modifiers'
import type { ItemCategory } from '@/parser'

// A family entry can name a ref the stat data no longer has: Glorious
// Vanity's "Mazcotl" was renamed Ahuana, and the data keeps the old name in
// the family while the Ahuana line isn't in it. A missing ref stands for the
// lines that share the family but aren't named in it (matched by the family,
// not by text, so it works in every language) instead of failing the check.
function resolveFamilyStats (ref: string, family: readonly string[], modType: ModifierType, category: ItemCategory | undefined): Stat[] {
  const byRef = tryFindAndResolveByRef(ref, modType, category)
  if (byRef) return [byRef]
  const key = JSON.stringify(family)
  const found: Stat[] = []
  for (const stat of STATS_ITERATOR(ref)) {
    if (!(modType in stat.trade.ids)) continue
    if (stat.modFamily == null || JSON.stringify(stat.modFamily) !== key) continue
    if (!family.includes(stat.ref)) found.push(stat)
  }
  return found
}

// A timeless jewel's line names one of its conquerors, which decides the
// keystone. Beside it go the jewel's other conquerors with the same seed, off,
// to widen the search with.
export function filterTimelessJewelKeystones (ctx: FiltersCreationContext) {
  const own = ctx.statsByType.find(({ stat }) => stat.modFamily != null && stat.better === StatBetter.NotComparable)
  if (!own) return
  const [{ modifier, stat: { roll } }] = own.sources
  const family = own.stat.modFamily!
  const row = (calc: StatCalculated) => calculatedStatToFilter(calc, ctx.searchInRange, ctx.item)

  // The same line, had it named another conqueror.
  const asOther = (stat: Stat) => {
    const [calc] = sumStatsByModType([{ info: modifier.info, stats: [{ stat, translation: stat.matchers[0], roll }] }])
    return Object.assign(row(calc), { tag: FilterTag.Pseudo, disabled: true })
  }

  const stats: FilterGroup['stats'] = []
  const seen = new Set([own.stat.ref])
  // In the family's order, its own line first when the family leaves it out.
  for (const ref of family.includes(own.stat.ref) ? family : [own.stat.ref, ...family]) {
    if (ref === own.stat.ref) {
      stats.push(row(own))
      continue
    }
    for (const stat of resolveFamilyStats(ref, family, own.type, ctx.item.category)) {
      if (seen.has(stat.ref)) continue
      seen.add(stat.ref)
      stats.push(asOther(stat))
    }
  }

  ctx.statsByType = ctx.statsByType.filter(calc => calc !== own)
  ctx.groups.push({ group: 'one', expanded: true, meta: metaCountOneFilter({ disabled: false }), stats })
}
