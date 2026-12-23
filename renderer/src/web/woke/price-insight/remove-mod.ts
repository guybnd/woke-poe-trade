// Right-click "Remove from item" (Guy, 2026-12-17): search as if a mod weren't
// on the item, so its slot is open. The mod's row is struck through and off,
// its side's heading counts one fewer (Prefixes 2/3), and the side's open-affix
// row ("1 Empty Prefix") is ticked, one higher for each mod removed. "Put back
// on the item" undoes it. Loaded with the row menu, not at startup.

import { toRaw } from 'vue'
import type { ParsedItem } from '@/parser'
import type { FilterOrGroup, StatFilter } from '@/web/price-check/filters/interfaces'
import { isEmptyRow, removedModCount, sideOf, soleAffixMod } from '@/web/price-check/filters/affix-sides'
import { ModifierType } from '@/parser/modifiers'
import { isPoe2Data } from '@/assets/data'
import { affixSlots, emptyAffixRow } from '@/web/price-check/filters/create-stat-filters'

export type AffixSide = 'prefix' | 'suffix'

const isFilter = (s: FilterOrGroup): s is StatFilter => !('group' in s && s.group)

/** The side a row's mod takes a slot on, if it can be removed: a row of one prefix or suffix mod
 * (a total of several frees no one slot), on a rare with sides that can still change. */
export function removableSide (f: StatFilter, item: ParsedItem): AffixSide | null {
  if (isEmptyRow(f) || item.isCorrupted || item.isMirrored || !affixSlots(item)) return null
  const mod = soleAffixMod(f)
  if (!mod) return null
  // PoE 1's crafted mod already counts as an open slot ("Empty or Crafted"): removing it would count it twice.
  if (mod.info.type === ModifierType.Crafted && !isPoe2Data()) return null
  const side = sideOf(f)
  return side === 'prefix' || side === 'suffix' ? side : null
}

/** Every row that reads only the row's mod: a hybrid's rows go off and back together. */
function rowsOfMod (f: StatFilter, stats: FilterOrGroup[]): StatFilter[] {
  const mod = soleAffixMod(f)
  if (!mod) return [f]
  const rows = stats.filter(isFilter).filter(s => soleAffixMod(s) === mod)
  return rows.includes(f) ? rows : [f, ...rows]
}

// The open-affix rows this added, and what each one searched before a mod was removed.
const made = new WeakSet<StatFilter>()
const before = new WeakMap<StatFilter, { count: number, open: number }>()

function emptyRowOf (stats: FilterOrGroup[], side: AffixSide) {
  return stats.find((s): s is StatFilter => isEmptyRow(s) && sideOf(s) === side)
}

/** Sets the side's open-affix row to the slots the removed mods leave, on top of what it searched. */
function sync (stats: FilterOrGroup[], item: ParsedItem, side: AffixSide) {
  const removed = removedModCount(stats, side)
  let row = emptyRowOf(stats, side)
  if (!row) {
    if (!removed) return
    const open = affixSlots(item)?.[side].open ?? 0
    row = emptyAffixRow(side, open)
    made.add(row)
    before.set(row, { count: 0, open })
    let at = -1
    stats.forEach((s, k) => { if (isFilter(s) && sideOf(s) === side) at = k })
    stats.splice(at + 1, 0, row)
    row = emptyRowOf(stats, side)!
  }
  const raw = toRaw(row)
  if (!before.has(raw)) before.set(raw, { count: row.disabled ? 0 : Number(row.roll!.min) || 1, open: row.roll!.default.max })
  const was = before.get(raw)!
  const count = was.count + removed
  row.roll!.default.max = was.open + removed
  if (count > 0) {
    row.disabled = false
    row.roll!.value = count
    row.roll!.min = count
    return
  }
  before.delete(raw)
  if (made.has(raw)) {
    stats.splice(stats.findIndex(s => toRaw(s) === raw), 1)
  } else {
    row.disabled = true
    row.roll!.value = 1
    row.roll!.min = 1
  }
}

// Whether each row was off before its mod was removed, to put back.
const wasOff = new WeakMap<StatFilter, boolean>()

export function removeMod (f: StatFilter, stats: FilterOrGroup[], item: ParsedItem) {
  const side = removableSide(f, item)
  if (!side || f.removedMod) return
  for (const row of rowsOfMod(f, stats)) {
    row.removedMod = true
    wasOff.set(toRaw(row), row.disabled)
    row.disabled = true
  }
  sync(stats, item, side)
}

export function restoreMod (f: StatFilter, stats: FilterOrGroup[], item: ParsedItem) {
  if (!f.removedMod) return
  for (const row of rowsOfMod(f, stats)) {
    if (!row.removedMod) continue
    row.removedMod = undefined
    row.disabled = wasOff.get(toRaw(row)) ?? false
  }
  const side = sideOf(f)
  if (side === 'prefix' || side === 'suffix') sync(stats, item, side)
}

/** The row menu's line. */
export function removeMenu (f: StatFilter, stats: FilterOrGroup[], item: ParsedItem) {
  if (f.removedMod) return [{ label: 'Put back on the item', action: () => restoreMod(f, stats, item) }]
  const side = removableSide(f, item)
  if (!side) return []
  return [{ label: 'Remove from item', note: `empty ${side}`, icon: 'fas fa-eraser', title: `Search as if this mod weren't there: an empty ${side}`, action: () => removeMod(f, stats, item) }]
}
