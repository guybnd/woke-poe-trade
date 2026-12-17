import { percentRoll } from '../price-check/filters/util'

// What a click or drag on the roll bar does. Pure, so it can be tested without a DOM.

export type SliderEnd = 'min' | 'max'
export type SliderRange = Array<number | '' | undefined>

export function sliderEnd (button: number): SliderEnd | null {
  if (button === 0) return 'min'
  if (button === 2) return 'max'
  return null
}

/** The roll at `k` (0..1) along the bar, rounded so the edited end stays inclusive. */
export function sliderValueAt (
  k: number,
  bounds: { min: number, max: number },
  end: SliderEnd,
  dp: boolean
): number {
  const value = (bounds.max - bounds.min) * k + bounds.min
  const rounded = (end === 'min')
    ? percentRoll(value, -0, Math.floor, dp)
    : percentRoll(value, +0, Math.ceil, dp)
  // Rounding a fractional bound (12.5 shown as a whole number) can step past it.
  return Math.min(Math.max(rounded, bounds.min), bounds.max)
}

/** Sets one end. An opposite end the new value crosses is cleared, so the range stays valid. */
export function editRange (range: SliderRange, end: SliderEnd, value: number): SliderRange {
  const [min, max] = range
  if (end === 'min') {
    return [value, (typeof max === 'number' && max < value) ? undefined : max]
  }
  return [(typeof min === 'number' && min > value) ? undefined : min, value]
}

/** Where each end's handle sits, 0..1; an end not set sits at its end of the bar. */
export function handleAt (range: SliderRange, bounds: { min: number, max: number }): { min: number, max: number } {
  const [min, max] = range
  const span = (bounds.max - bounds.min) || 1
  const at = (v: number) => Math.min(Math.max((v - bounds.min) / span, 0), 1)
  return { min: typeof min === 'number' ? at(min) : 0, max: typeof max === 'number' ? at(max) : 1 }
}

/**
 * The end a left click at `k` moves (Guy's pick B, 2026-12-17). With both ends set,
 * the nearer handle; otherwise the min, as before. A handle grabbed directly and
 * the right button (always the max) don't come here.
 */
export function leftClickEnd (k: number, range: SliderRange, bounds: { min: number, max: number }): SliderEnd {
  const [min, max] = range
  if (typeof min !== 'number' || typeof max !== 'number') return 'min'
  const h = handleAt(range, bounds)
  // Stacked handles (min = max): the side clicked says which end, so neither is lost.
  if (h.min === h.max) return k > h.max ? 'max' : 'min'
  return Math.abs(k - h.max) < Math.abs(k - h.min) ? 'max' : 'min'
}
