// Your sales for the Net worth window and Ctrl+Space: the file main keeps
// (trade-history.ts), read when the window opens and again when main says
// new sales came in. Prices in chaos come from poe.ninja's rates now.
import { computed, shallowRef } from 'vue'
import { MainProcess } from '@/web/background/IPC'
import { usePoeninja } from '@/web/background/Prices'
import { hostRequest } from '../shared/host'
import { itemChaos } from '../shared/price-row'
import { keptSales } from './pending-glance'
import { ninjaPriceOf } from './prices'
import { overCardCap } from './valuation'
import { DIVINE_ON, NINJA_CURRENCY, divineOnFrom, saleChaos, versusMarket } from './sales'
import { divineDays } from './divine-days'
import type { Rates, Sale, SalesReply } from './sales'
import { isPoe2Data } from '@/assets/data'

const reply = shallowRef<SalesReply | null>(null)
const reading = shallowRef(false)
// The last ask main couldn't answer (the stash reader off).
const failed = shallowRef<SalesReply['error']>(null)
let loadedFor: string | null = null

// PoE 2's trade site prices in its own tags too (greater-exalted-orb,
// artificers...): their item names and short units, from the PoE 2 trade
// reader, loaded in PoE 2 only (on the first loadSales). Without them a sale
// in such an orb had no rate and counted 0.
const poe2Tags = shallowRef<{ names: Record<string, string>, unit: (name: string) => string } | null>(null)
let poe2TagsLoading: Promise<void> | null = null
export function loadPoe2SaleTags (): Promise<void> {
  if (poe2Tags.value || !isPoe2Data()) return Promise.resolve()
  poe2TagsLoading ??= import('../trade/poe2/trade-lines')
    .then(m => { poe2Tags.value = { names: m.POE2_CURRENCY_TAGS, unit: m.poe2Unit } })
    .catch(() => { poe2TagsLoading = null })
  return poe2TagsLoading
}

// A sale's price unit as the player reads it: PoE 1's trade tag as is; in
// PoE 2 "ex", "div", "c" or the orb's name ("Greater Exalted Orb").
export function saleUnit (currency: string): string {
  const tags = poe2Tags.value
  return tags ? tags.unit(tags.names[currency] ?? currency) : currency
}

// The currency tags a sale can be priced in, by item name: PoE 1's, plus
// PoE 2's own once loaded. Net worth's rates and Ctrl+Space's use the same.
export function saleCurrencyNames (): Record<string, string> {
  return poe2Tags.value ? { ...NINJA_CURRENCY, ...poe2Tags.value.names } : NINJA_CURRENCY
}

const ninja = usePoeninja()

export const salesReply = computed(() => reply.value)
export const sales = computed<Sale[]>(() => reply.value?.sales ?? [])
export const salesReading = computed(() => reading.value)
export const salesFailed = computed(() => failed.value)

export const rates = computed<Rates>(() => {
  // Read so a new price download values again.
  if (ninja.updatedAt.value == null) return { chaos: 1 }
  // A sale in divines counts at the rate of its own day where Net worth
  // saved one, else today's. Only that league's days: Net worth can be on
  // another league than Sales.
  const saved = divineDays.value
  const r: Rates = { chaos: 1, ...(saved.league != null && saved.league === loadedFor ? { [DIVINE_ON]: divineOnFrom(saved.days) } : {}) }
  const div = ninja.xchgRate.value
  if (div) r.divine = div
  // PoE 2's own tags as well (Chaos and Divine have theirs above).
  for (const [id, name] of Object.entries(saleCurrencyNames())) {
    if (id === 'chaos' || id === 'divine') continue
    const chaos = itemChaos(ninja, name)
    if (chaos != null && chaos > 0) r[id] = chaos
  }
  return r
})

// What poe.ninja asks for one of the sale's item now, chaos; null: no price.
const priceOf = computed(() => ninja.updatedAt.value != null ? ninjaPriceOf() : null)
export function ninjaEach (s: Sale): number | null {
  const of = priceOf.value
  if (!of) return null
  const p = of({ name: s.name, typeLine: s.typeLine, baseType: s.baseType, frame: s.frameType, stack: 1, icon: s.icon, ilvl: s.ilvl, gemLevel: s.gemLevel, quality: s.quality, mapTier: s.mapTier, corrupted: s.corrupted, links: s.links })
  return p && p.chaos > 0 && !overCardCap(p) ? p.chaos : null
}
// The same, with poe.ninja's day line (PoE 2 Net worth's 24h column and Price moves).
export function ninjaWithGraph (s: Sale): { chaos: number, graph?: Array<number | null> } | null {
  const of = priceOf.value
  if (!of) return null
  const p = of({ name: s.name, typeLine: s.typeLine, baseType: s.baseType, frame: s.frameType, stack: 1, icon: s.icon, ilvl: s.ilvl, gemLevel: s.gemLevel, quality: s.quality, mapTier: s.mapTier, corrupted: s.corrupted, links: s.links })
  return p && p.chaos > 0 && !overCardCap(p) ? { chaos: p.chaos, ...(p.graph ? { graph: p.graph } : {}) } : null
}
// The same, with poe.ninja's thin-market flag (pending.ts confidence).
export function ninjaPriced (s: Sale): { chaos: number, thin?: boolean } | null {
  const of = priceOf.value
  if (!of) return null
  const p = of({ name: s.name, typeLine: s.typeLine, baseType: s.baseType, frame: s.frameType, stack: 1, icon: s.icon, ilvl: s.ilvl, gemLevel: s.gemLevel, quality: s.quality, mapTier: s.mapTier, corrupted: s.corrupted, links: s.links })
  return p && p.chaos > 0 && !overCardCap(p) ? { chaos: p.chaos, ...(p.thin ? { thin: true } : {}) } : null
}
export function marketOf (s: Sale): number | null {
  // Against poe.ninja now, so both sides at today's rates.
  return versusMarket(saleChaos({ price: s.price }, rates.value), ninjaEach(s), s.stack)
}

const ok = (r: unknown): r is SalesReply => !!r && typeof r === 'object' && Array.isArray((r as SalesReply).sales)

// 'none' reads the file only; 'manual' asks pathofexile.com (main paces it).
export async function loadSales (league: string | null, read: 'none' | 'manual' = 'none') {
  loadPoe2SaleTags().catch(() => {})
  if (!league) { reply.value = null; loadedFor = null; return }
  if (read === 'none' && loadedFor === league && reply.value) return
  // Another league's sales are never this one's, even if this read fails.
  if (loadedFor !== league) { reply.value = null; failed.value = null }
  loadedFor = league
  if (read === 'manual') reading.value = true
  try {
    const r = await hostRequest('trade-history', { league, read }, 60_000).catch(() => null)
    if (loadedFor !== league) return
    // Another league's reply (a read for it was under way) isn't this one's.
    if (ok(r) && r.league === league) {
      reply.value = r
      keptSales.value = { league, sales: r.sales }
      failed.value = null
    } else if (!r && read === 'manual') {
      failed.value = { kind: 'failed', message: "Couldn't read your sales. Is the stash reader on (Settings › Modules)?" }
    }
  } finally {
    if (read === 'manual') reading.value = false
  }
}

// Main's quiet read (entering your hideout) found new sales.
MainProcess.onEvent('MAIN->CLIENT::woke-event', ({ topic, data }) => {
  if (topic !== 'trade-history' || !ok(data)) return
  if (data.league === loadedFor) { reply.value = data; keptSales.value = { league: data.league, sales: data.sales } }
})
