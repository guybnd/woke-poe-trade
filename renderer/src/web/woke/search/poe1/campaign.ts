// PoE 1's campaign in Ctrl+Space: where to get a gem, zones, Pantheon gods.
import { computed, shallowRef } from 'vue'
import { gameItems } from '../game-items'
import { gemLookup, transfiguredBase } from '../lookups/gems'
import type { GemTable } from '../lookups/gems'
import { pantheonLookup } from '../lookups/pantheon'
import type { PantheonData } from '../lookups/pantheon'
import { loadPantheonTable } from '../lookups/table-files'
import { rewardCounts, zoneFacts, zoneLookup } from '../lookups/zones'
import type { Zone } from '../lookups/zones'
import type { SearchProvider } from '../provider'

// Campaign gem sources, from the PoB tool's data.
const gemTable = shallowRef<GemTable | null>(null)
const gemNames = shallowRef<string[]>([])
function loadGems (isOpen: () => boolean) {
  if (gemTable.value) return
  import('../../pob-builds/gem-sources.json').then(m => {
    const table = m.default as unknown as GemTable
    const gems = gameItems().filter(i => i.namespace === 'GEM')
    // The item list isn't loaded yet: try again shortly while it's open.
    if (!gems.length) {
      if (isOpen()) setTimeout(() => { loadGems(isOpen) }, 2000)
      return
    }
    // Only gems in the game: the table also holds removed and test gems.
    gemNames.value = gems.filter(i => table[i.refName] || (i.gem?.transfigured && transfiguredBase(i.refName, table))).map(i => i.refName)
    gemTable.value = table
  }).catch(() => {})
}
export const gems: SearchProvider = { id: 'gems', lookup: () => gemLookup(gemTable.value, gemNames.value), open: loadGems }

// Zones, from the Campaign tool's levelling route.
const zoneList = shallowRef<Zone[] | null>(null)
const gemRewards = computed(() => rewardCounts(gemTable.value))
export const zones: SearchProvider = {
  id: 'zones',
  lookup: () => zoneLookup(zoneList.value, gemRewards.value),
  open: () => {
    if (zoneList.value) return
    import('../../campaign/route-data').then(m => { zoneList.value = zoneFacts(m.routeSources, m.routeData) }).catch(() => {})
  }
}

const gods = shallowRef<PantheonData | null>(null)
export const pantheon: SearchProvider = {
  id: 'pantheon',
  lookup: () => pantheonLookup(gods.value, zoneList.value ?? []),
  open: () => {
    if (!gods.value) loadPantheonTable().then(d => { gods.value = d }).catch(() => {})
  }
}
