// What Boss runs needs in PoE 2, as one chunk the widget loads with import():
// the boss table built from poe2wiki's uniques, the arenas by area id, and
// prices from poe.ninja's PoE 2 rows (PoE 2 has no saved price snapshots).
import { loadPoe2Uniques } from '@/assets/data/poe2/wiki'
import type { Boss } from '../bosses'
import type { Prices } from '../calc'
import { buildPoe2Bosses, poe2ArenaIndex } from './bosses'

export interface Poe2BossRuns {
  bosses: Boss[]
  // Boss ids by Client.txt area id.
  arenas: Map<string, string[]>
}

let loading: Promise<Poe2BossRuns> | null = null
export function loadPoe2BossRuns (): Promise<Poe2BossRuns> {
  if (!loading) {
    loading = loadPoe2Uniques()
      .then(u => ({ bosses: buildPoe2Bosses(u), arenas: poe2ArenaIndex() }))
      .catch(e => { loading = null; throw e })
  }
  return loading
}

// The namespaces a PoE 2 drop or fragment is priced in (market/types.ts
// namespaceForType): exchange rows are ITEM, uniques UNIQUE.
const NAMESPACES = ['ITEM', 'UNIQUE']

// poe.ninja's PoE 2 price by name. Rows have no variant and no trend
// (poe2-ninja.ts), so nothing reads as thin and the spread is the one row.
export function poe2Prices (find: (q: { ns: string, name: string, variant: undefined }) => { chaos: number } | null): Prices {
  const seen = new Map<string, number | null>()
  const price = (name: string): number | null => {
    if (name === 'Chaos Orb') return 1
    let chaos = seen.get(name)
    if (chaos === undefined) {
      chaos = null
      for (const ns of NAMESPACES) {
        const hit = find({ ns, name, variant: undefined })
        if (hit) { chaos = hit.chaos; break }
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
