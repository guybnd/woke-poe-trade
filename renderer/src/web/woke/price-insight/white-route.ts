// woke (Guy's pick C1, 2026-12-21): the rarity chip's Normal step on a magic or
// rare item prices its base as a white: the Base step (base-preset.ts: exact
// base, item level, influence; mods off except those that come with the base)
// with the rarity on Normal. Stepping on from Normal puts the item's own ticks
// back, unless they were changed meanwhile. Only where the Base button shows
// (identified gear): a jewel or cluster jewel's chip only sets the rarity, since
// the Base step would drop its enchant. So does a white item's.
import { toRaw } from 'vue'
import { ItemRarity, type ParsedItem } from '@/parser'
import type { FilterOrGroup, ItemFilters } from '@/web/price-check/filters/interfaces'
import { RARITY_STEPS, rarityStep } from '@/web/price-check/filters/rarity-chip'
import { isValuableBasetype } from '@/web/price-check/trends/getDetailsId'
import { applyBasePreset, restoreBasePreset, baseSignature, type BaseSnapshot } from './base-preset'

const held = new WeakMap<object, { snap: BaseSnapshot, sig: string }>()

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

  if (to === 'normal' && item.rarity !== ItemRarity.Normal && !item.isUnidentified && isValuableBasetype(item)) {
    // Held from an earlier lap (the Base button or poe.ninja chip moved the rarity
    // off Normal since): keep the item's own ticks, never a stripped copy.
    const snap = held.get(key)?.snap ?? applyBasePreset(item, filters, stats)
    if (held.has(key)) applyBasePreset(item, filters, stats)
    filters.rarity!.value = 'normal'
    filters.rarity!.disabled = false
    held.set(key, { snap, sig: baseSignature(filters, stats) })
    return
  }
  const h = held.get(key)
  if (h) {
    held.delete(key)
    if (from === 'normal' && baseSignature(filters, stats) === h.sig) restoreBasePreset(filters, h.snap)
  }
  // The restore puts back the rarity object itself: set the new step on what's there now.
  filters.rarity!.value = to
  filters.rarity!.disabled = false
}
