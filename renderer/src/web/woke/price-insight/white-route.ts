// woke (Guy's pick C1, 2026-12-21): the rarity chip's Normal step on a magic or
// rare item prices its base as a white: the Base step (base-preset.ts: exact
// base, item level, influence; mods off except those that come with the base)
// with the rarity on Normal. Stepping on from Normal puts the item's own ticks
// back, unless they were changed meanwhile. Only where the Base button shows
// (identified gear): a jewel or cluster jewel's chip only sets the rarity, since
// the Base step would drop its enchant. So does a white item's.
import { toRaw } from 'vue'
import { ItemRarity, type ParsedItem } from '@/parser'
import type { FilterOrGroup, ItemFilters, StatFilter } from '@/web/price-check/filters/interfaces'
import { RARITY_STEPS, rarityStep } from '@/web/price-check/filters/rarity-chip'
import { isValuableBasetype } from '@/web/price-check/trends/getDetailsId'
import { ModifierType } from '@/parser/modifiers'
import { rawClone } from '@/web/woke/raw-clone'
import { applyBasePreset, restoreBasePreset, baseSignature, rows, type BaseSnapshot } from './base-preset'

const held = new WeakMap<object, { snap: BaseSnapshot | null, sig: string, fractured: ItemFilters['fractured'], fracRows: Array<{ f: StatFilter, disabled: boolean }> }>()

// A white item has no fractured mod (Guy, 21 Dec): the Base step keeps it ticked,
// so a white search turns it and the "fractured item" filter off.
function dropFractured (filters: ItemFilters, stats: FilterOrGroup[]) {
  const fracRows = rows(stats).filter(f => f.fracLead || (f.sources.length > 0 && f.sources.every(s => s.modifier.info.type === ModifierType.Fractured)))
  const before = fracRows.map(f => ({ f, disabled: f.disabled }))
  for (const f of fracRows) f.disabled = true
  const fractured = filters.fractured && rawClone(filters.fractured)
  delete filters.fractured
  return { fractured, fracRows: before }
}

/** True while a magic or rare item's chip holds it as a white base search. */
export function isWhiteRoute (filters: ItemFilters): boolean {
  return held.has(toRaw(filters))
}

export function stepRarityChip (item: ParsedItem, filters: ItemFilters, stats: FilterOrGroup[]) {
  if (!filters.rarity) return
  const from = rarityStep(filters.rarity)
  const at = RARITY_STEPS.findIndex(step => step.value === from)
  const to = RARITY_STEPS[(at + 1) % RARITY_STEPS.length].value
  const key = toRaw(filters)

  if (to === 'normal' && item.rarity !== ItemRarity.Normal) {
    // Gear the Base button prices gets the Base step; a jewel only loses its fractured mod.
    const base = !item.isUnidentified && isValuableBasetype(item)
    // Held from an earlier lap (the Base button or poe.ninja chip moved the rarity
    // off Normal since): keep the item's own ticks, never a stripped copy.
    const prev = held.get(key)
    const snap = prev ? prev.snap : base ? applyBasePreset(item, filters, stats) : null
    if (prev && base) applyBasePreset(item, filters, stats)
    const frac = dropFractured(filters, stats)
    filters.rarity!.value = 'normal'
    filters.rarity!.disabled = false
    held.set(key, {
      snap,
      sig: baseSignature(filters, stats),
      fractured: prev ? prev.fractured : frac.fractured,
      fracRows: prev ? prev.fracRows : frac.fracRows
    })
    return
  }
  const h = held.get(key)
  if (h) {
    held.delete(key)
    if (from === 'normal') {
      // Ticks come back only when nothing changed on Normal; the fractured item
      // filter always does, or a Magic search would stop asking for a fractured item.
      if (baseSignature(filters, stats) === h.sig) {
        if (h.snap) restoreBasePreset(filters, h.snap)
        else for (const r of h.fracRows) r.f.disabled = r.disabled
      }
      if (h.fractured) filters.fractured = rawClone(h.fractured)
    }
  }
  // The restore puts back the rarity object itself: set the new step on what's there now.
  filters.rarity!.value = to
  filters.rarity!.disabled = false
}
