// The Drop counter in PoE 2, live: PoE 2's item data, poe.ninja's PoE 2
// prices and the area table. Loaded only in PoE 2, as its own chunk.
import { onSharedDataChange } from '@/web/woke/app/live-data'
import { usePoeninja } from '@/web/background/Prices'
import { loadPoe2Areas } from '@/assets/data/poe2/areas'
import type { Poe2Areas } from '@/assets/data/poe2/areas'
import { readIndex } from '../../search/poe2/items'
import type { Poe2Entry } from '../../search/poe2/cards'
import { isPoe2Map, lineType, searchDrops } from './drops-logic'
import type { Poe2DropResult } from './drops-logic'

export interface Poe2Drops {
  // The first read of the area table, in or failed.
  ready: Promise<unknown>
  search: (query: string, limit?: number) => Poe2DropResult[]
  typeOf: (name: string) => string
  isMap: (areaId: string) => boolean
  // An act or interlude zone: the icon stays off while levelling.
  isCampaign: (areaId: string) => boolean
}

export function loadPoe2Drops (): Poe2Drops {
  const ninja = usePoeninja()
  ninja.queuePricesFetch()
  let areas: Poe2Areas | null = null
  const readAreas = () => {
    const read = loadPoe2Areas()
    latest = read
    return read.then(a => { if (latest === read) areas = a }).catch(() => {})
  }
  let latest: Promise<Poe2Areas> | null = null
  const ready = readAreas()
  onSharedDataChange(readAreas)
  // poe.ninja files gems' rows (uncut, lineage supports) as items, so a name
  // not found in its own namespace is looked up there too. Looks read the whole
  // price blob: one per name until the prices change.
  const seen = new Map<string, boolean>()
  let seenAt: number | null | undefined
  const has = (ns: string, name: string) =>
    ninja.findPricesByName(ns, name).some(r => r.chaos > 0) ||
    (ninja.findPriceByQuery({ ns, name, variant: undefined })?.chaos ?? 0) > 0
  const priced = (entry: Poe2Entry) => {
    if (entry.name === 'Chaos Orb') return true
    const ns = entry.item.namespace
    const key = `${ns}|${entry.name}`
    let v = seen.get(key)
    if (v === undefined) {
      v = has(ns, entry.name) || (ns !== 'ITEM' && has('ITEM', entry.name))
      seen.set(key, v)
    }
    return v
  }
  return {
    ready,
    search (query, limit) {
      // Read here, so the list follows prices that come in after the typing.
      const at = ninja.updatedAt.value
      if (at !== seenAt) { seen.clear(); seenAt = at }
      const index = readIndex()
      return index ? searchDrops(index, query, priced, limit) : []
    },
    typeOf (name) {
      return lineType(readIndex()?.byName.get(name))
    },
    isCampaign: (areaId) => areas?.isCampaign(areaId) ?? /^(G\d+_|P\d+_)/.test(areaId),
    isMap: (areaId) => isPoe2Map(areas, areaId)
  }
}
