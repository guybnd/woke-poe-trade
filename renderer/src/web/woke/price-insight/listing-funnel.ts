// The listing funnel under the price check's verdict (WOKEPOET-902, Guy's
// mock pick 2 A): how many of the fetched listings the verdict used and why
// the rest were left out (the band is price-band.ts). It only counts what
// buildInsight (insight.ts) and the local filters already decided: no new
// filter lives here. Pure, no Vue or IO.
import { DROP_LABEL } from './insight'
import type { DropReason, Insight } from './insight'

/** Why a listing isn't in the verdict: buildInsight's reasons, plus the price check's own filters. */
export type FunnelKey = 'bait' | 'wall' | 'dump' | 'stale' | 'mine' | 'currency' | 'narrowed'

export interface FunnelReason {
  key: FunnelKey
  count: number
  /** Short word for the line: "8 stale". */
  word: string
  /** The full reason, for the hover. */
  label: string
  /** The asks left out, in chaos, cheapest first (none for listings that couldn't be converted). */
  asks: number[]
}

export interface Funnel {
  /** Listings the verdict counts. */
  used: number
  /** Listings fetched: used + every one left out. */
  seen: number
  /** Of the used ones, instant buyouts (anyone can buy them now); the rest are whisper listings. */
  instant: number
  /** Most left out first. */
  reasons: FunnelReason[]
}

// Bait and under-the-buyouts bait are one thing to a player: price-fixer bait.
const KEY_OF: Record<DropReason, FunnelKey> = {
  fixer: 'bait',
  underbuy: 'bait',
  wall: 'wall',
  dump: 'dump',
  stale: 'stale',
  mine: 'mine',
  currency: 'currency'
}

const WORD: Record<FunnelKey, string> = {
  bait: 'price-fixers',
  wall: 'walled',
  dump: 'dumped',
  stale: 'stale',
  mine: 'yours',
  currency: 'odd currency',
  narrowed: 'filtered'
}

const LABEL: Record<FunnelKey, string> = {
  bait: 'far under the rest, likely bait from a price fixer',
  wall: DROP_LABEL.wall,
  dump: DROP_LABEL.dump,
  stale: DROP_LABEL.stale,
  mine: DROP_LABEL.mine,
  currency: DROP_LABEL.currency,
  narrowed: 'hidden by the price check\'s own filters (tighter ranges, mods your build skips, Keep only)'
}

/**
 * The funnel for one verdict. `narrowed`: fetched listings the price check's
 * own filters hid before the verdict saw them (TradeListing's fits()).
 */
export function listingFunnel (ins: Pick<Insight, 'kept' | 'dropped' | 'prices'>, narrowed = 0): Funnel {
  const by = new Map<FunnelKey, number[]>()
  const counts = new Map<FunnelKey, number>()
  for (const [id, reason] of ins.dropped) {
    const key = KEY_OF[reason]
    counts.set(key, (counts.get(key) ?? 0) + 1)
    const chaos = ins.prices.get(id)
    if (!by.has(key)) by.set(key, [])
    if (chaos != null) by.get(key)!.push(chaos)
  }
  if (narrowed > 0) { counts.set('narrowed', narrowed); by.set('narrowed', []) }
  const reasons: FunnelReason[] = Array.from(counts, ([key, count]) => ({
    key,
    count,
    word: count === 1 && key === 'bait' ? 'price-fixer' : WORD[key],
    label: LABEL[key],
    asks: (by.get(key) ?? []).sort((a, b) => a - b)
  })).sort((a, b) => b.count - a.count)
  const left = reasons.reduce((n, r) => n + r.count, 0)
  return { used: ins.kept.length, seen: ins.kept.length + left, instant: ins.kept.filter(k => k.instant).length, reasons }
}

/** How many reasons the line names before "+N more". */
export const FUNNEL_LINE_REASONS = 2

/** The line, in two parts (mock 2 A): "Used 14 of 40" and "18 price-fixers, 8 stale", the hover target. */
export function funnelParts (f: Funnel): { used: string, left: string | null } {
  const used = f.seen === f.used ? `Used all ${f.used}` : `Used ${f.used} of ${f.seen}`
  if (!f.reasons.length) return { used, left: null }
  const named = f.reasons.slice(0, FUNNEL_LINE_REASONS).map(r => `${r.count} ${r.word}`)
  const more = f.reasons.length - FUNNEL_LINE_REASONS
  return { used, left: `${named.join(', ')}${more > 0 ? ` +${more} more` : ''}` }
}

/** The price check row's short count (WOKEPOET-933): "20 used", or "14 of 40 used" when some were left out. */
export function funnelShort (f: Funnel): string {
  return f.seen === f.used ? `${f.used} used` : `${f.used} of ${f.seen} used`
}

/** "Used 14 of 40 · 18 price-fixers, 8 stale left out". */
export function funnelText (f: Funnel): string {
  const p = funnelParts(f)
  return p.left ? `${p.used} · ${p.left} left out` : p.used
}

/** "4 instant buyouts, 3 whisper listings" for the listings used; null when none is an instant buyout. */
export function instantSplit (f: Pick<Funnel, 'used' | 'instant'>): string | null {
  if (!f.instant) return null
  const whisper = f.used - f.instant
  const a = `${f.instant} instant ${f.instant === 1 ? 'buyout' : 'buyouts'}`
  return whisper > 0 ? `${a}, ${whisper} whisper ${whisper === 1 ? 'listing' : 'listings'}` : a
}

/** The hover: every reason with its count and the asks it left out. `price` formats chaos. */
export function funnelTitle (f: Funnel, price: (chaos: number) => string, maxAsks = 8): string {
  const split = instantSplit(f)
  const used = split ? `Used: ${split}\n` : ''
  if (!f.reasons.length) return `${used}Every fetched listing was used`
  return used + f.reasons.map(r => {
    const asks = r.asks.length
      ? `\n    ${r.asks.slice(0, maxAsks).map(price).join(', ')}${r.asks.length > maxAsks ? `, +${r.asks.length - maxAsks} more` : ''}`
      : ''
    return `${r.count} × ${r.label}${asks}`
  }).join('\n')
}

export { percentile, priceBand, BAND_MIN } from './price-band'
