// The seed finder's trade search: seeds of one jewel, cheapest first, and
// which seed each listing is. No app imports: the tests load it alone.
import { JEWELS } from './engine'
import type { JewelId } from './engine'

// A search takes about 35 stat filters, and each seed needs one per conqueror.
const MAX_FILTERS = 30
export function seedsPerSearch (conquerors: readonly string[]): number {
  return Math.max(1, Math.floor(MAX_FILTERS / Math.max(1, conquerors.length)))
}

export interface SeedSearch {
  jewel: JewelId
  // The conquerors' trade ids ("kaom"): one, or all three when any will do.
  conquerors: readonly string[]
  seeds: readonly number[]
  maxDiv?: number | null
}

const PREFIX = 'explicit.pseudo_timeless_jewel_'

export function seedQuery (s: SeedSearch) {
  return {
    name: JEWELS[s.jewel].item,
    type: JEWELS[s.jewel].base,
    stats: [{
      type: 'count',
      value: { min: 1 },
      filters: s.seeds.flatMap(seed => s.conquerors.map(c => ({ id: PREFIX + c, value: { min: seed, max: seed }, disabled: false })))
    }],
    ...(s.maxDiv != null && s.maxDiv > 0 ? { filters: { trade_filters: { filters: { price: { max: s.maxDiv, option: 'divine' } } } } } : {})
  }
}

// The number and conqueror in a jewel's first line ("Commanded leadership
// over 15191 warriors under Kaom"), whatever the jewel.
export function readSeed (lines: readonly string[], jewel: JewelId): number | null {
  const { min, max, step } = JEWELS[jewel]
  for (const line of lines) {
    const n = Number(/\b(\d{3,6})\b/.exec(line.replace(/\[(?:[^\]|]*\|)?([^\]]*)\]/g, '$1'))?.[1])
    if (n >= min && n <= max && n % step === 0) return n
  }
  return null
}

export type SeedPrice =
  | { state: 'busy' }
  | { state: 'none' }
  // For sale, but dearer than every listing read: `over` is the dearest of those.
  | { state: 'dear', over: Listed | null }
  | ({ state: 'listed' } & Listed)
  | { state: 'error', error: string }
export interface Listed { amount: number, currency: string }

// Which price each seed gets from the listings read. `all`: there were no more.
export function pricesFrom (seeds: readonly number[], listings: ReadonlyArray<{ seed: number | null } & Listed>, all: boolean): Map<number, SeedPrice> {
  const last = listings[listings.length - 1]
  return new Map(seeds.map(seed => {
    const l = listings.find(l => l.seed === seed)
    return [seed, l ? { state: 'listed', amount: l.amount, currency: l.currency } : all ? { state: 'none' } : { state: 'dear', over: last ? { amount: last.amount, currency: last.currency } : null }]
  }))
}
