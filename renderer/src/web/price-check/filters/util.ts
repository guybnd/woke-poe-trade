import type { ItemFilters } from './interfaces'

type Rounding = Math['floor'] | Math['ceil']

/** 10 for one decimal, 100 for two. A decimal number shows fewer the bigger it is. */
function precision (value: number, decimals: number | boolean): number {
  if (typeof decimals === 'number') return 10 ** decimals
  const size = Math.abs(value)
  return !decimals || size >= 10 ? 1 : size >= 2.3 ? 10 : 100
}

/** The number without its extra decimals, towards zero. */
export function roundRoll (value: number, dp: boolean) {
  const by = precision(value, dp)
  // 1.15 * 100 is 114.999..., which truncates to 1.14 and puts the default min
  // above the item's own value. A small nudge away from zero keeps the float
  // error out (as withDecimalsOf's epsilon does).
  const scaled = value * by
  return Math.trunc(scaled + Math.sign(scaled) * 1e-9) / by
}

/** Rounded to as many decimals as `like` shows. */
function withDecimalsOf (like: number, result: number, round: Rounding, dp: number | boolean) {
  const by = precision(like, dp)
  return round((result + Number.EPSILON) * by) / by
}

/** The value moved by a percentage of itself. */
export function percentRoll (value: number, percent: number, round: Rounding, dp: number | boolean = false): number {
  return withDecimalsOf(value, value + Math.abs(value) * percent / 100, round, dp)
}

/** The value moved by a percentage of `range` (what the mod's tier can roll). */
export function percentRollDelta (value: number, range: number, percent: number, round: Rounding, dp = false): number {
  return withDecimalsOf(value, value + range * percent / 100, round, dp)
}

// PoE 2's Mageblood lookup and an item picker each search like a row
// (poe2/mageblood.ts, pickers/pickers.ts): what turns every row off turns these
// off too. A picker with nothing picked searches nothing: not counted.
export function lookupsOf (filters: ItemFilters): Array<{ disabled: boolean }> {
  return [filters.mageblood, filters.picker?.picks.length ? filters.picker : undefined].filter(l => l != null)
}
