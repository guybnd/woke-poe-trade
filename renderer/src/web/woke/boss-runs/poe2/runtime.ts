// What Boss runs needs in PoE 2, as one chunk the widget loads with import():
// the boss table built from poe2wiki's uniques, the arenas by area id, and
// prices from poe.ninja's PoE 2 rows (PoE 2 has no saved price snapshots).
import { onSharedDataChange } from '@/web/woke/app/live-data'
import { loadPoe2Uniques } from '@/assets/data/poe2/wiki'
import type { Boss } from '../bosses'
import type { Prices } from '../calc'
import { buildPoe2Bosses, poe2ArenaIndex, poe2BossesHere } from './bosses'
import { withoutRunicBases } from '@/web/woke/shared/price-row'

export interface Poe2BossRuns {
  bosses: Boss[]
  // Boss ids by Client.txt area id.
  arenas: Map<string, string[]>
  // The boss ids for the arena card: by area id and the area level, since
  // some arenas are campaign or league areas at lower levels.
  here: (areaId: string, areaLevel: number | null) => string[]
}

let loading: Promise<Poe2BossRuns> | null = null
onSharedDataChange(() => { loading = null })
export function loadPoe2BossRuns (): Promise<Poe2BossRuns> {
  if (!loading) {
    loading = loadPoe2Uniques()
      .then(u => ({ bosses: buildPoe2Bosses(u), arenas: poe2ArenaIndex(), here: poe2BossesHere }))
      .catch(e => { loading = null; throw e })
  }
  return loading
}

// What poe2Prices reads (usePoeninja's lookups).
export interface Poe2PriceSource {
  findPriceByQuery: (q: { ns: string, name: string, variant: undefined }) => { chaos: number } | null
  findPricesByName: (ns: string, name: string) => Array<{ chaos: number, variant?: string }>
}

// poe.ninja's PoE 2 price by name: an exchange row (ITEM, no variant), else a
// unique's cheapest row (UNIQUE rows are by base; the plain base's is the
// cheapest, as Ctrl+Space and Net worth count it). No trend, so nothing reads
// as thin and the spread is the one price.
export function poe2Prices (src: Poe2PriceSource): Prices {
  const seen = new Map<string, number | null>()
  const price = (name: string): number | null => {
    if (name === 'Chaos Orb') return 1
    let chaos = seen.get(name)
    if (chaos === undefined) {
      chaos = src.findPriceByQuery({ ns: 'ITEM', name, variant: undefined })?.chaos ?? null
      if (chaos == null) {
        for (const r of withoutRunicBases(src.findPricesByName('UNIQUE', name))) {
          if (r.chaos > 0 && (chaos == null || r.chaos < chaos)) chaos = r.chaos
        }
        chaos ??= src.findPriceByQuery({ ns: 'UNIQUE', name, variant: undefined })?.chaos ?? null
      }
      seen.set(name, chaos)
    }
    return chaos
  }
  return {
    price,
    thin: () => null,
    variants: (name) => {
      const p = price(name)
      return p == null ? null : { min: p, median: p, max: p, count: 1 }
    },
    allThin: () => false,
    trade: () => null
  }
}
