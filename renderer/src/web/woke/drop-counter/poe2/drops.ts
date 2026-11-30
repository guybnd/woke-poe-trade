// The Drop counter in PoE 2, live: PoE 2's item data, poe.ninja's PoE 2
// prices and the area table. Loaded only in PoE 2, as its own chunk.
import { usePoeninja } from '@/web/background/Prices'
import { loadPoe2Areas } from '@/assets/data/poe2/areas'
import type { Poe2Areas } from '@/assets/data/poe2/areas'
import { readIndex } from '../../search/poe2/items'
import type { Poe2Entry } from '../../search/poe2/cards'
import { isPoe2Map, lineType, searchDrops } from './drops-logic'
import type { Poe2DropResult } from './drops-logic'

export interface Poe2Drops {
  search: (query: string, limit?: number) => Poe2DropResult[]
  typeOf: (name: string) => string
  isMap: (areaId: string) => boolean
}

export function loadPoe2Drops (): Poe2Drops {
  const ninja = usePoeninja()
  ninja.queuePricesFetch()
  let areas: Poe2Areas | null = null
  loadPoe2Areas().then(a => { areas = a }).catch(() => {})
  const priced = (entry: Poe2Entry) => entry.name === 'Chaos Orb' ||
    ninja.findPricesByName(entry.item.namespace, entry.name).some(r => r.chaos > 0) ||
    !!ninja.findPriceByQuery({ ns: entry.item.namespace, name: entry.name, variant: undefined })
  return {
    search (query, limit) {
      const index = readIndex()
      return index ? searchDrops(index, query, priced, limit) : []
    },
    typeOf (name) {
      return lineType(readIndex()?.byName.get(name))
    },
    isMap: (areaId) => isPoe2Map(areas, areaId)
  }
}
