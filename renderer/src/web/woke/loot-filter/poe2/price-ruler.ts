// The PoE 2 rulers by price (Guy's pick B, 2026-12-01): each NeverSink step as
// wide as its items' poe.ninja prices on a log line, like PoE 1's price track,
// with the price on each join. A group with fewer than two priced steps
// (waystones by tier, uniques by base) keeps one even stretch per step.
import type { Section2, Step2 } from './sections'
import { stepItems } from './store'
import { inDivines } from '../../ui/small-unit'

export type PriceOf = (name: string) => number | null

// A step's typical price: the median of its items' prices (chaos), or null.
export function stepPrice (sec: Section2, step: Step2, price: PriceOf): number | null {
  const ps = stepItems(sec, step).map(price).filter((p): p is number => p != null && p > 0).sort((a, b) => a - b)
  if (!ps.length) return null
  const m = ps.length >> 1
  return ps.length % 2 ? ps[m] : Math.sqrt(ps[m - 1] * ps[m])
}

export interface PriceLayout {
  // One stretch per step, worst first, 0 to 100.
  spans: Array<{ a: number, b: number }>
  // The joins between priced neighbours: where, and the price there (chaos).
  joins: Array<{ x: number, chaos: number }>
  // Where an item of step `step` sits for its price (a needle): always inside
  // that step's own stretch.
  xOf: (chaos: number, step: number) => number
}

// Part of each stretch that stays even, so steps with the same price still show.
const EVEN = 0.2
// Prices closer than this from cheapest to priciest: even stretches say it better.
const MIN_SPREAD = 2

// `prices`: each step's price, worst step first (null: unpriced).
export function priceLayout (prices: ReadonlyArray<number | null>): PriceLayout | null {
  const n = prices.length
  const known = prices.map((p, i) => p != null && p > 0 ? i : -1).filter(i => i >= 0)
  if (n < 2 || known.length < 2) return null
  // Fill the gaps: an unpriced step sits between its priced neighbours, or a
  // doubling past the end. Then never pricier to the left (NeverSink's order wins).
  const filled: number[] = new Array(n)
  for (let i = 0; i < n; i++) {
    const p = prices[i]
    if (p != null && p > 0) { filled[i] = p; continue }
    const lo = [...known].reverse().find(k => k < i)
    const hi = known.find(k => k > i)
    if (lo != null && hi != null) {
      const t = (i - lo) / (hi - lo)
      filled[i] = prices[lo]! * (prices[hi]! / prices[lo]!) ** t
    } else if (hi != null) filled[i] = prices[hi]! / 2 ** (hi - i)
    else filled[i] = prices[lo!]! * 2 ** (i - lo!)
  }
  for (let i = 1; i < n; i++) filled[i] = Math.max(filled[i], filled[i - 1])
  if (filled[n - 1] / filled[0] < MIN_SPREAD) return null
  // On a log line each step is centred on its price; edges sit halfway between
  // neighbours, and the end steps reach as far out as their inner half.
  const L = filled.map(Math.log)
  const edges = L.slice(0, -1).map((v, j) => (v + L[j + 1]) / 2)
  const left = L[0] - (edges[0] - L[0])
  const right = L[n - 1] + (L[n - 1] - edges[n - 2])
  const pos = (v: number) => (v - left) / (right - left) * 100
  const at = (j: number) => (1 - EVEN) * pos(edges[j]) + EVEN * ((j + 1) / n) * 100
  const spans = filled.map((_, i) => ({ a: i === 0 ? 0 : at(i - 1), b: i === n - 1 ? 100 : at(i) }))
  // Joins name real prices only: both steps priced, from their own prices.
  const joins = edges.map((_, j) => ({ j, x: at(j) }))
    .filter(({ j }) => prices[j] != null && prices[j]! > 0 && prices[j + 1] != null && prices[j + 1]! > 0)
    .map(({ j, x }) => ({ x, chaos: Math.sqrt(prices[j]! * prices[j + 1]!) }))
  const xOf = (chaos: number, step: number) => {
    const i = Math.min(n - 1, Math.max(0, step))
    const s = spans[i]
    const from = i === 0 ? left : edges[i - 1]
    const to = i === n - 1 ? right : edges[i]
    const t = chaos > 0 && to > from ? (Math.log(chaos) - from) / (to - from) : 0.5
    // A little in from the edges, so the needle reads as inside its step.
    const k = Math.min(0.9, Math.max(0.1, t))
    return s.a + (s.b - s.a) * k
  }
  return { spans, joins, xOf }
}

// A price as a join reads it: divines from a divine up, else the small unit
// (exalts in PoE 2 unless you picked chaos).
export function priceText (chaos: number, divine: number | null | undefined, toSmall: (c: number) => number, small: string): string {
  if (divine && (chaos >= divine || inDivines(divine))) return `${round(chaos / divine)} div`
  return `${round(toSmall(chaos))} ${small}`
}

function round (v: number): string {
  if (v >= 10) return String(Math.round(v))
  if (v >= 0.1) return String(Math.round(v * 10) / 10)
  return String(Number(v.toPrecision(1)))
}
