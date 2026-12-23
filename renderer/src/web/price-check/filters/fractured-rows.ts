// A fractured item is bought for its fractured mod: how that mod leads the
// rows, counts in the totals and starts ticked alone.
import { ItemCategory } from '@/parser'
import { ModifierType, type StatCalculated, type StatSource } from '@/parser/modifiers'
import type { FiltersCreationContext } from './create-stat-filters'
import { FilterTag, type StatFilter } from './interfaces'
import { filterPseudo } from './pseudo'
import { calculatedStatToFilter } from './stat-row'

const allFractured = (sources: StatSource[]) =>
  sources.length > 0 && sources.every(s => s.modifier.info.type === ModifierType.Fractured)
export const isFracturedCalc = (calc: StatCalculated) => allFractured(calc.sources)

// The trade site's pseudo totals add up every mod, the fractured one too, and
// so does the number a player reads: a +47% fractured fire res with 41% from
// the rest reads 88% total, not 41% (bug report, 2026-12-06). Each total made
// from the other mods swaps to its twin made from all of them, keeping the
// first one's ticked state. Hidden comes from the twin: two attribute totals
// level without the fractured mod may not be with it.
export function countFracInTotals (ctx: FiltersCreationContext, totals: StatFilter[], allStats: StatCalculated[]) {
  const full: FiltersCreationContext = { ...ctx, filters: [], groups: [], statsByType: allStats }
  filterPseudo(full)
  for (const f of totals) {
    if (f.tag !== FilterTag.Pseudo || !f.roll) continue
    const twin = full.filters.find(g => g.statRef === f.statRef && g.roll)
    if (!twin || twin.roll!.value === f.roll.value) continue
    const at = ctx.filters.indexOf(f)
    if (at < 0) continue
    ctx.filters[at] = { ...twin, disabled: f.disabled }
  }
}

// Guy's pick (2026-11-14): on a fractured item the fractured mod leads.
// Its rows (one per stat line, a local one too) move to the top under the
// properties, ticked, searching the fractured copy; PoE mode's "Fractured only"
// switches a row back to any copy.
export function promoteFractured (ctx: FiltersCreationContext) {
  const { item } = ctx
  if (!item.isFractured) return
  // A local fractured mod was kept aside for the property totals' in-total rows:
  // it leads as a row of its own instead.
  const local = (ctx.inTotal ?? []).filter(isFracturedCalc)
  if (local.length) {
    ctx.inTotal = ctx.inTotal!.filter(c => !local.includes(c))
    ctx.filters.push(...local.map(c => calculatedStatToFilter(c, ctx.searchInRange, item)))
  }
  const rows = ctx.filters.filter(f =>
    f.tag !== FilterTag.Property && f.tag !== FilterTag.Pseudo && !f.not && allFractured(f.sources))
  if (!rows.length) return
  for (const f of rows) {
    const ids = f.sources[0].stat.stat.trade.ids[ModifierType.Fractured]
    if (ids?.length) f.tradeId = ids
    f.hidden = undefined
    f.inTotal = undefined
    f.fracLead = true
    f.disabled = false
  }
  const rest = ctx.filters.filter(f => !rows.includes(f))
  const props = rest.filter(f => f.tag === FilterTag.Property)
  ctx.filters = [...props, ...rows, ...rest.filter(f => f.tag !== FilterTag.Property)]
}

// It's bought for its fractured mod on that base (Guy, 2026-11-19), so its
// search starts as just those: the base (create-item-filters) and the leading
// fractured rows. Every other mod, total and property starts unticked. A
// cluster jewel's base is its enchant and passive count, so those stay as set.
export function untickBesideFractured (ctx: FiltersCreationContext) {
  const { item } = ctx
  if (!item.isFractured) return
  const cluster = item.category === ItemCategory.ClusterJewel
  for (const f of ctx.filters) {
    if (f.fracLead) continue
    if (cluster && (f.tag === FilterTag.Enchant || f.statRef === 'Adds # Passive Skills')) continue
    f.disabled = true
  }
  for (const g of ctx.groups) {
    g.meta.disabled = true
    for (const f of g.stats) f.disabled = true
  }
}
