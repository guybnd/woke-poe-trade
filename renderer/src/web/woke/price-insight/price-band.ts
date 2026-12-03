// The low-to-high band under the price check's price and its "few listings"
// flag (WOKEPOET-906, Guy's pick 6 B): a band bar, then "2.6 · 4.1  ! 12 listings".
// Pure and tiny.
import type { Insight } from './insight'

/** The p-th percentile (0..1) of values sorted cheapest first, interpolated between neighbours. */
export function percentile (sorted: readonly number[], p: number): number {
  if (!sorted.length) return NaN
  if (sorted.length === 1) return sorted[0]
  const at = Math.min(Math.max(p, 0), 1) * (sorted.length - 1)
  const lo = Math.floor(at)
  const hi = Math.ceil(at)
  return sorted[lo] + (sorted[hi] - sorted[lo]) * (at - lo)
}

/** Fewest used listings a band needs: two asks are a pair, not a spread. */
export const BAND_MIN = 3

/** The low-to-high band of the listings the verdict used: p10 to p90. Null under BAND_MIN listings. */
export function priceBand (ins: Pick<Insight, 'kept'>): { low: number, high: number } | null {
  if (ins.kept.length < BAND_MIN) return null
  const sorted = ins.kept.map(k => k.chaos).sort((a, b) => a - b)
  return { low: percentile(sorted, 0.1), high: percentile(sorted, 0.9) }
}

/** Under this many used listings the price check flags its price with the thin "!" on its band (pick 6 B). */
export const THIN_LISTINGS = 20

/** The few-listings flag under the price: none on "Not worth listing" (nearly every cheap item has few listings). */
export function fewFlag (ins: Pick<Insight, 'kept' | 'range'>, lowValue: boolean | undefined): number | null {
  return lowValue ? null : fewListings(ins)
}

/** Whether ListingFunnel draws its band box (the bar, or the few-listings flag alone), for the room it needs. */
export function drawsBandBox (ins: Pick<Insight, 'kept' | 'range'>, lowValue: boolean | undefined): boolean {
  return !lowValue && (priceBand(ins) != null || fewListings(ins) != null)
}

/** The used-listing count to flag, or null when there are enough (or none: no price to flag). */
export function fewListings (ins: Pick<Insight, 'kept' | 'range'>): number | null {
  const n = ins.kept.length
  return ins.range && n > 0 && n < THIN_LISTINGS ? n : null
}
