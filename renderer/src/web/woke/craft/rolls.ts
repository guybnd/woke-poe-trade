// A mod line's numbers with their tier ranges, as an advanced copy shows them
// ("106(85-109)% increased Physical Damage"), for the card's roll bars (Guy,
// 17 Dec): read each one, show the line without them, and set one in place.

export interface LineRoll { now: number, lo: number, hi: number, step: number }

const NUM_RANGE = /(-?\d+(?:\.\d+)?)\((-?[\d.]+)-(-?[\d.]+)\)/g

/** Each number on the line that has a range, in order. A range of one value is left out. */
export function rollsOf (line: string): LineRoll[] {
  return [...line.matchAll(NUM_RANGE)].map(x => {
    const a = Number(x[2])
    const b = Number(x[3])
    const dp = Math.max((x[2].split('.')[1] ?? '').length, (x[3].split('.')[1] ?? '').length)
    return { now: Number(x[1]), lo: Math.min(a, b), hi: Math.max(a, b), step: 10 ** -dp }
  }).filter(v => v.hi > v.lo)
}

/** The line as the game shows it without Alt: the ranges taken off. */
export const noRange = (line: string) => line.replace(/(\d)\(-?[\d.]+--?[\d.]+\)/g, '$1')

/** The line with its ranges spaced out for a tooltip: "106 (85–109)%". */
export const spacedRange = (line: string) => line.replace(/(\d)\((-?[\d.]+)-(-?[\d.]+)\)/g, '$1 ($2–$3)')

/**
 * The line with its `k`-th ranged number (counting only ranges that span more
 * than one value, as rollsOf does) set to `value`, kept inside its range.
 */
export function setRoll (line: string, k: number, value: number): string {
  let n = -1
  return line.replace(NUM_RANGE, (all, _now: string, a: string, b: string) => {
    if (Number(a) === Number(b)) return all
    n++
    if (n !== k) return all
    const lo = Math.min(Number(a), Number(b))
    const hi = Math.max(Number(a), Number(b))
    const dp = Math.max((a.split('.')[1] ?? '').length, (b.split('.')[1] ?? '').length)
    const v = Math.max(lo, Math.min(hi, value))
    return `${dp ? v.toFixed(dp) : Math.round(v)}(${a}-${b})`
  })
}

/** One step up or down the range from where the roll is now. */
export function stepRoll (r: LineRoll, up: boolean): number {
  const v = Math.max(r.lo, Math.min(r.hi, r.now + (up ? r.step : -r.step)))
  return Number((Math.round(v / r.step) * r.step).toFixed(6))
}

/**
 * A drag on a roll bar that ends off the bar makes the browser fire a click on
 * whatever holds both ends: the mod row, or the item under the held currency.
 * That click must not open the mod or use the currency.
 */
const drag = { on: false, ended: 0 }
export function rollDragStart () {
  drag.on = true
  window.addEventListener('pointerup', () => { drag.on = false; drag.ended = Date.now() }, { once: true, capture: true })
}
/** True while a roll bar is being dragged, and for the click that ends it. */
export const rollDragBusy = () => drag.on || Date.now() - drag.ended < 250
