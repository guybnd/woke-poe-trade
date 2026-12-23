import type { ItemFilters } from './interfaces'

function decimalPlaces (value: number, dp: number | boolean): number {
  if (typeof dp === 'number') {
    return dp
  } else if (!dp || Math.abs(value) >= 10) {
    return 0
  } else {
    return (Math.abs(value) < 2.3) ? 2 : 1
  }
}

export function roundRoll (value: number, dp: boolean) {
  const rounding = Math.pow(10, decimalPlaces(value, dp))
  // woke: 1.15 * 100 is 114.999..., which truncates to 1.14 and puts the
  // default min above the item's own value. A small nudge away from zero
  // keeps the float error out (as percentRoll's epsilon does).
  const scaled = value * rounding
  return Math.trunc(scaled + Math.sign(scaled) * 1e-9) / rounding
}

export function percentRoll (
  value: number,
  p: number,
  method: Math['floor'] | Math['ceil'],
  dp: number | boolean = false
): number {
  const res = value + Math.abs(value) * p / 100
  const rounding = Math.pow(10, decimalPlaces(value, dp))
  return method((res + Number.EPSILON) * rounding) / rounding
}

export function percentRollDelta (
  value: number,
  delta: number,
  p: number,
  method: Math['floor'] | Math['ceil'],
  dp = false
): number {
  const res = value + delta * p / 100
  const rounding = Math.pow(10, decimalPlaces(value, dp))
  return method((res + Number.EPSILON) * rounding) / rounding
}

// PoE 2's Mageblood lookup and an item picker each search like a row
// (poe2/mageblood.ts, pickers/pickers.ts): what turns every row off turns these
// off too. A picker with nothing picked searches nothing: not counted.
export function lookupsOf (filters: ItemFilters): Array<{ disabled: boolean }> {
  return [filters.mageblood, filters.picker?.picks.length ? filters.picker : undefined].filter(l => l != null)
}
