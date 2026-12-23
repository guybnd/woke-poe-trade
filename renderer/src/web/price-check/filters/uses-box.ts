// woke: a PoE 2 tablet's uses left as a box beside iLvl (Guy's pick, 21 Dec), so
// a 1-use tablet never prices a 10-use one. The game writes the uses under the
// tablet's implicit ("Adds an Otherworldly Breach to a Map\n10 uses remaining"),
// one stat whose number is the uses: the box drives that row, which isn't listed.
import { isPoe2Data } from '@/assets/data'
import type { FilterOrGroup, StatFilter } from './interfaces'
import { isSocketBoxRow } from './socket-box'

const USES = /\n# uses? remaining$/

export function isUsesRow (s: FilterOrGroup): s is StatFilter {
  return !s.group && USES.test(s.statRef) && s.roll != null && isPoe2Data()
}

export function usesRow (stats: readonly FilterOrGroup[] | undefined): StatFilter | undefined {
  return stats?.find(isUsesRow)
}

/** On from the start, at the tablet's own uses. */
export function tickUses (stats: readonly FilterOrGroup[]) {
  const row = usesRow(stats)
  if (!row) return
  row.disabled = false
  row.roll!.min = row.roll!.value
}

/** A row a header box stands for: not in the list of mods. */
export const isHeaderBoxRow = (s: FilterOrGroup) => isSocketBoxRow(s) || isUsesRow(s)
