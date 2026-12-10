// Ctrl+Space in PoE 2: Boss runs' boss cards (boss-cards.ts). A provider for
// search/poe2/registry.ts; the table loads the first time the palette searches
// in PoE 2.
import { shallowRef } from 'vue'
import { onSharedDataChange } from '@/web/woke/app/live-data'
import { usePoeninja } from '@/web/background/Prices'
import type { Lookup } from '../../search/lookups/types'
import type { Poe2SearchProvider } from '../../search/poe2/registry'
import type { Boss } from '../bosses'
import { poe2BossLookup } from './boss-cards'
import { loadPoe2BossRuns, poe2Prices } from './runtime'

const table = shallowRef<Boss[] | null>(null)
let started = false
let generation = 0
onSharedDataChange(() => { generation++; started = false; table.value = null })
function lookup (): Lookup {
  if (!table.value) {
    if (!started) {
      started = true
      const mine = generation
      loadPoe2BossRuns().then(t => { if (mine === generation) table.value = t.bosses }, (e) => {
        if (mine === generation) started = false
        console.warn('[search] PoE 2 bosses did not load', e)
      })
    }
    return () => []
  }
  const ninja = usePoeninja()
  // Read here, so the cards follow new prices.
  const price = ninja.updatedAt.value != null ? poe2Prices(ninja).price : () => null
  return poe2BossLookup(table.value, price)
}

export const provider: Poe2SearchProvider = { id: 'boss-runs', order: 92, lookup }
