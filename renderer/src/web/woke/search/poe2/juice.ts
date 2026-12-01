// The juice advisor's provider (registry.ts): Map mods' waystone and tablet
// data (map-mods/poe2/state.ts), loaded on the first ask; juice-plan.ts answers.
import { loadWaystoneData, waystoneData } from '../../map-mods/poe2/state'
import { juiceLookup } from './juice-plan'
import type { WaystoneData } from '../../map-mods/poe2/waystone-rules'
import type { Lookup } from '../lookups/types'
import type { Poe2SearchProvider } from './registry'

let cached: { d: WaystoneData | null, lookup: Lookup } | null = null
export const provider: Poe2SearchProvider = {
  id: 'juice',
  order: 52,
  lookup: () => {
    const d = waystoneData.value
    if (cached?.d !== d) cached = { d, lookup: juiceLookup(d) }
    const inner = cached.lookup
    // Asked as you type: a failed read is tried again (state.ts keeps one at a time).
    return (query, ctx) => {
      if (!d && /^(?:juic|tablet)/i.test(query.trim())) loadWaystoneData().catch(() => {})
      return inner(query, ctx)
    }
  }
}
