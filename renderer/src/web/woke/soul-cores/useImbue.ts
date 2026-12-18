// Soul Core data for the price check chip and the Soul cores tool: the
// support lists (public/data/soul-cores.json, fetched; built from the game's files), poe.ninja's
// imbued gem prices (one request, asked for only when a gem needs it, at most
// hourly) and the four cores' prices from the app's price download.
import { computed, shallowRef } from 'vue'
import { Host } from '@/web/background/IPC'
import { usePoeninja } from '@/web/background/Prices'
import { dataFileUrl } from '@/web/woke/app/live-data'
import { CORES, readImbuedLines, type CoreId, type ImbuedPrices, type SoulCoreData } from './imbue'

export const soulCoreData = shallowRef<SoulCoreData | null>(null)
let dataJob: Promise<void> | null = null
export function loadSoulCoreData (): Promise<void> {
  // A data file, not a JS chunk (it kept All JS under budget); a failed load tries again next time.
  dataJob ??= fetch(dataFileUrl('soul-cores.json'))
    .then(async res => { if (!res.ok) throw new Error(`soul-cores.json: ${res.status}`); soulCoreData.value = await res.json() as SoulCoreData })
    .catch((err) => { dataJob = null; throw err })
  return dataJob
}

interface Loaded { league: string, ts: number, prices: ImbuedPrices }
export const imbuedPrices = shallowRef<Loaded | null>(null)
export const imbuedError = shallowRef<string | null>(null)

// poe.ninja updates hourly.
const FRESH_MS = 60 * 60 * 1000
let loading: { league: string, token: object, done: Promise<void> } | null = null
let failed: { league: string, at: number } | null = null

export function loadImbuedPrices (league: string | null | undefined): Promise<void> {
  if (!league) return Promise.resolve()
  const have = imbuedPrices.value
  if (have && have.league === league && Date.now() - have.ts < FRESH_MS) return Promise.resolve()
  // A failed try waits a few minutes before the next, for that league.
  if (failed?.league === league && Date.now() - failed.at < 5 * 60 * 1000) return Promise.resolve()
  if (loading?.league === league) return loading.done
  const token = {}
  const done = (async () => {
    try {
      const res = await Host.proxy(`poe.ninja/poe1/api/economy/stash/current/item/overview?league=${encodeURIComponent(league)}&type=ImbuedGem`)
      if (!res.ok) throw new Error(`poe.ninja answered ${res.status}`)
      const body = await res.json() as { lines?: unknown }
      if (loading?.token !== token) return
      imbuedPrices.value = { league, ts: Date.now(), prices: readImbuedLines(Array.isArray(body.lines) ? body.lines : []) }
      imbuedError.value = null
    } catch (err) {
      if (loading?.token !== token) return
      failed = { league, at: Date.now() }
      imbuedError.value = err instanceof Error ? err.message : String(err)
    } finally {
      if (loading?.token === token) loading = null
    }
  })()
  loading = { league, token, done }
  return done
}

export function pricesFor (league: string | null | undefined): ImbuedPrices | null {
  const p = imbuedPrices.value
  return p && league && p.league === league ? p.prices : null
}

/** The four cores' prices in chaos, from the app's poe.ninja download. */
export function useCorePrices () {
  const ninja = usePoeninja()
  return computed<Partial<Record<CoreId, number | null>>>(() => {
    if (ninja.updatedAt.value == null) return {}
    return Object.fromEntries(CORES.map(c => [c.id, ninja.findPriceByQuery({ ns: 'ITEM', name: c.name, variant: undefined })?.chaos ?? null]))
  })
}
