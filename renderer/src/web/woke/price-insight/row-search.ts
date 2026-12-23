// What a price check stat row searches: left out ("Not"), or only the fractured
// copy of its mod. Pure (no DOM), so it can be tested.

import { toRaw } from 'vue'
import { ItemRarity, type ParsedItem } from '@/parser'
import { ModifierType } from '@/parser/modifiers'
import type { StatFilter } from '@/web/price-check/filters/interfaces'
import { FilterTag } from '@/web/price-check/filters/interfaces'

// What a row was before it was left out, put back when it's searched again.
const beforeExclude = new WeakMap<StatFilter, { min: number | '' | undefined, max: number | '' | undefined, disabled: boolean }>()

export function exclude (f: StatFilter) {
  beforeExclude.set(toRaw(f), { min: f.roll?.min, max: f.roll?.max, disabled: f.disabled })
  // Without a range: "items without the mod", not "without a good roll of it".
  if (f.roll) { f.roll.min = ''; f.roll.max = '' }
  f.not = true
  f.disabled = false
}

export function include (f: StatFilter) {
  const was = beforeExclude.get(toRaw(f))
  f.not = undefined
  if (was) {
    if (f.roll) { f.roll.min = was.min; f.roll.max = was.max }
    f.disabled = was.disabled
    beforeExclude.delete(toRaw(f))
  }
}

// The "fractured" chip on a fractured mod's row: the row searches the
// fractured copy of its mod. What it searched before, put back.
const beforeFractured = new WeakMap<StatFilter, string[]>()

/** The trade ids of the fractured copy of the row's one mod, when the row can
 *  switch to them: an explicit row (a mechanic's explicit tag too) of one mod,
 *  not excluded, on an item that can be fractured. */
export function fracturedOnlyIds (f: StatFilter, item: ParsedItem): string[] | undefined {
  const explicit = f.tag === FilterTag.Explicit || String(f.tag).startsWith('explicit-')
  if (!explicit || f.not || f.sources.length !== 1 || item.rarity === ItemRarity.Unique) return undefined
  return f.sources[0].stat.stat.trade.ids[ModifierType.Fractured]
}

export function isFracturedOnly (f: StatFilter, item: ParsedItem): boolean {
  const ids = fracturedOnlyIds(f, item)
  return ids != null && f.tradeId.join() === ids.join()
}

export function setFracturedOnly (f: StatFilter, item: ParsedItem, on: boolean) {
  const ids = fracturedOnlyIds(f, item)
  if (!ids || on === isFracturedOnly(f, item)) return
  const raw = toRaw(f)
  if (on) {
    beforeFractured.set(raw, f.tradeId)
    f.tradeId = ids
    f.disabled = false
  } else {
    f.tradeId = beforeFractured.get(raw) ?? f.sources[0].stat.stat.trade.ids[ModifierType.Explicit] ?? f.tradeId
    beforeFractured.delete(raw)
  }
}
