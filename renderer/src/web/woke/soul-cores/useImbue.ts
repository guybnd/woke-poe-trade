// Soul Core data for the price check chip and the Soul cores tool: the
// support lists (public/data/soul-cores.json, fetched; built from the game's files), poe.ninja's
// imbued gem prices (one request, asked for only when a gem needs it, at most
// hourly) and the four cores' prices from the app's price download.
import { computed, shallowRef } from 'vue'
import { usePoeninja } from '@/web/background/Prices'
import { dataFileUrl } from '@/web/woke/app/live-data'
import { ninjaOverview } from '../shared/ninja-overview'
import { CORES, readImbuedLines, type CoreId, type SoulCoreData } from './imbue'

export const soulCoreData = shallowRef<SoulCoreData | null>(null)
let dataJob: Promise<void> | null = null
export function loadSoulCoreData (): Promise<void> {
  // A data file, not a JS chunk (it kept All JS under budget); a failed load tries again next time.
  dataJob ??= fetch(dataFileUrl('soul-cores.json'))
    .then(async res => { if (!res.ok) throw new Error(`soul-cores.json: ${res.status}`); soulCoreData.value = await res.json() as SoulCoreData })
    .catch((err) => { dataJob = null; throw err })
  return dataJob
}

const imbued = ninjaOverview({ type: 'ImbuedGem', parse: readImbuedLines })
export const imbuedPrices = imbued.data
export const imbuedError = imbued.error
export const loadImbuedPrices = imbued.load
export const pricesFor = imbued.pricesFor

/** The four cores' prices in chaos, from the app's poe.ninja download. */
export function useCorePrices () {
  const ninja = usePoeninja()
  return computed<Partial<Record<CoreId, number | null>>>(() => {
    if (ninja.updatedAt.value == null) return {}
    return Object.fromEntries(CORES.map(c => [c.id, ninja.findPriceByQuery({ ns: 'ITEM', name: c.name, variant: undefined })?.chaos ?? null]))
  })
}
