// Soul Core data for the price check chip and the Soul cores tool: the
// support lists (public/data/soul-cores.json, fetched; built from the game's files), poe.ninja's
// imbued gem prices (one request, asked for only when a gem needs it, at most
// hourly) and the four cores' prices from the app's price download.
import { computed, shallowRef } from 'vue'
import { usePoeninja } from '@/web/background/Prices'
import { liveJson } from '@/web/woke/app/live-json'
import { ninjaOverview } from '../shared/ninja-overview'
import { CORES, readImbuedLines, type CoreId, type SoulCoreData } from './imbue'

export const soulCoreData = shallowRef<SoulCoreData | null>(null)
// A data file, not a JS chunk (it kept All JS under budget); a failed load tries again next time.
const file = liveJson<SoulCoreData>('soul-cores.json', undefined, { bundled: true, use: d => { soulCoreData.value = d } })
export async function loadSoulCoreData (): Promise<void> {
  await file.load()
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
