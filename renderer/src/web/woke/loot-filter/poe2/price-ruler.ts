// The PoE 2 rulers by price (Guy's pick B, 2026-12-01): each NeverSink step as
// wide as its items' poe.ninja prices on a log line, like PoE 1's price track,
// with the price on each join. A group with fewer than two priced steps
// (waystones by tier, uniques by base) keeps one even stretch per step.
import type { Section2, Step2 } from './sections'
import { stepItems } from './store'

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
  // Where a price sits on this ruler, for a needle.
  xOf: (chaos: number) => number
}

// Part of each stretch that stays even, so steps with the same price still show.
const EVEN = 0.2

// `prices`: each step's price, worst step first (null: unpriced).
export function priceLayout (prices: ReadonlyArray<number | null>): PriceLayout | null {
  const n = prices.length
  const known = prices.map((p, i) => p != null && p > 0 ? i : -1).filter(i => i >= 0)
  if (n < 2 || known.length < 2) return null
  // Fill the gaps: an unpriced step sits between its priced neighbours, or a
  // doubling past the end. Then never dearer to the left (NeverSink's order wins).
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
  const lo = filled[0] / 2
  const hi = Math.max(filled[n - 1] * 2, lo * 4)
  const logX = (v: number) => v <= lo ? 0 : v >= hi ? 100 : Math.log(v / lo) / Math.log(hi / lo) * 100
  // A join sits at the geometric middle of its two steps' prices.
  const joinChaos = filled.slice(0, -1).map((p, i) => Math.sqrt(p * filled[i + 1]))
  const at = (j: number) => (1 - EVEN) * logX(joinChaos[j]) + EVEN * ((j + 1) / n) * 100
  const spans = filled.map((_, i) => ({ a: i === 0 ? 0 : at(i - 1), b: i === n - 1 ? 100 : at(i) }))
  const joins = joinChaos.map((chaos, j) => ({ x: at(j), chaos }))
    .filter((_, j) => prices[j] != null && prices[j]! > 0 && prices[j + 1] != null && prices[j + 1]! > 0)
  // A needle uses the same blend: log spot, pulled toward its step's even spot.
  const xOf = (chaos: number) => {
    let step = filled.findIndex((_, i) => i === n - 1 || chaos < joinChaos[i])
    if (step < 0) step = n - 1
    const s = spans[step]
    const left = step === 0 ? lo : joinChaos[step - 1]
    const right = step === n - 1 ? hi : joinChaos[step]
    const t = right > left ? Math.min(1, Math.max(0, Math.log(Math.max(chaos, left) / left) / Math.log(right / left))) : 0.5
    return s.a + (s.b - s.a) * t
  }
  return { spans, joins, xOf }
}

// A price as a join reads it: divines from a divine up, else the small unit
// (exalts in PoE 2 unless you picked chaos).
export function priceText (chaos: number, divine: number | null | undefined, toSmall: (c: number) => number, small: string): string {
  if (divine && chaos >= divine) return `${round(chaos / divine)} div`
  return `${round(toSmall(chaos))} ${small}`
}

function round (v: number): string {
  if (v >= 100) return String(Math.round(v))
  if (v >= 10) return String(Math.round(v))
  return String(Math.round(v * 10) / 10)
}
