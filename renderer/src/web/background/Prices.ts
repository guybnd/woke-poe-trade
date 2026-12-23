// The league's prices from poe.ninja: loading them, keeping them fresh, and the
// lookups and currency every price in the app goes through.
import { readonly, shallowRef, watch } from 'vue'
import { createGlobalState } from '@/util/vue'
import { Host } from '@/web/background/IPC'
import { useLeagues } from './Leagues'
import { isPoe2Data } from '@/assets/data'
import { emitWokePricesLoaded, setWokeStandIns } from '@/web/woke/market/hook'
import { splitJsonBlob, type PriceDatabase } from './price-blob'
import { firstVariantRow, hasRow, rowOf, variantRows, type PriceQuery, type PriceRow } from './price-lookup'
import { exaltChaos, exaltRateRaw, priceUnit, setDivineRate, setExaltRate } from '@/web/woke/ui/small-unit'
import { denseInfoToDetailsId } from './ninja-id'
import { isRunicBase } from '@/web/woke/shared/price-row'
import { worthADivine } from '@/web/woke/ui/format'
export { chaosOfValue, unitText } from '@/web/woke/ui/small-unit'

const MINUTE = 60_000
// How often it looks whether prices are due.
const LOOK_EVERY = 4 * MINUTE
const GOOD_FOR = 31 * MINUTE
// Nothing asked for a price in this long: no download until something does.
const WANTED_FOR = 20 * MINUTE
// After a failure, price checks don't each download 1.7 MB again.
const WAIT_AFTER_FAILURE = MINUTE
const STUCK_AFTER = 2 * MINUTE

// A divine's worth before its price has loaded: more than nearly anything, so
// prices stay in chaos.
const UNKNOWN_DIVINE = 9999

export interface CurrencyValue {
  min: number
  max: number
  // 'ex' only in PoE 2, under a divine (small-unit.ts).
  currency: 'chaos' | 'div' | 'ex'
}

export const usePoeninja = createGlobalState(() => {
  const leagues = useLeagues()

  let prices: PriceDatabase = []
  // Chaos to a divine.
  const xchgRate = shallowRef<number>()
  // When prices last loaded, so the verdict can say how old they are.
  const updatedAt = shallowRef<number | null>(null)
  const isLoading = shallowRef(false)

  let loadedAt = 0
  let failedAt = 0
  let wantedAt = 0
  let download: { controller: AbortController, startedAt: number } | undefined

  function stopDownload () {
    download?.controller.abort()
    download = undefined
  }

  function isDue () {
    const now = Date.now()
    if (now - loadedAt < GOOD_FOR || now - wantedAt > WANTED_FOR || now - failedAt < WAIT_AFTER_FAILURE) return false
    // Asking for prices joins a running download. Only a league change or a
    // stuck one starts over.
    return !download || now - download.startedAt >= STUCK_AFTER
  }

  async function load (force = false) {
    const league = leagues.selected.value
    if (!league?.isPopular || league.realm !== 'pc-ggg') {
      // A download for the previous league must not keep the spinner up.
      stopDownload()
      isLoading.value = false
      return
    }
    if (!force && !isDue()) return

    stopDownload()
    const mine = { controller: new AbortController(), startedAt: Date.now() }
    download = mine
    isLoading.value = true
    try {
      const text = await fetchOverviews(league.id, mine.controller.signal)
      // Replaced by a newer download, or the league changed to one without prices.
      if (download !== mine || leagues.selected.value?.id !== league.id) return
      takeIn(text, league.id)
    } catch (e) {
      if (download !== mine) return
      // The last good prices stay, and the timer tries again.
      failedAt = Date.now()
      console.warn('[Prices] poe.ninja:', e)
    } finally {
      if (download === mine) {
        download = undefined
        isLoading.value = false
      }
    }
  }

  function takeIn (text: string, leagueId: string) {
    prices = readOverviews(text)
    // PoE 2's day-one stand-ins with nothing new from poe.ninja (poe2/ninja.ts
    // POE2_NOT_LIVE): used, but poe.ninja is asked again soon.
    const isStandIn = text.startsWith('{"live":false,')
    // PoE 2's stand-in blocks ("est":1), for League mechanics and the Market window.
    setWokeStandIns(isPoe2Data() ? prices : [], leagueId)
    // The Market's history, each game's in its own folder (main gameDataDir).
    if (!isStandIn) emitWokePricesLoaded(leagueId, prices.filter(block => !block.lookupOnly))

    // Any real divine price counts (Market reads it the same way). Without one
    // the last rate stays, and prices still count as loaded, so nothing reads
    // as stale or unpriced because of it.
    const divine = chaosOf('Divine Orb')
    if (divine >= 1) {
      xchgRate.value = divine
      setDivineRate(divine)
    }
    // PoE 2 shows prices under a divine in exalts (small-unit.ts).
    const exalt = isPoe2Data() ? chaosOf('Exalted Orb') : 0
    if (exalt > 0) setExaltRate(exalt)

    updatedAt.value = Date.now()
    loadedAt = isStandIn ? 0 : updatedAt.value
    failedAt = isStandIn ? updatedAt.value : 0
  }

  const chaosOf = (name: string) => rowOf(prices, { ns: 'ITEM', name, variant: undefined })?.row.chaos ?? 0

  function queuePricesFetch () {
    wantedAt = Date.now()
    load()
  }

  function findPriceByQuery (query: PriceQuery) {
    const found = rowOf(prices, query)
    if (!found) return null
    // Prices can arrive before the league list does: selectedId is unset until then.
    const league = ninjaLeague(leagues.selected.value?.id ?? leagues.selectedId.value ?? '')
    const page = `${isPoe2Data() ? 'poe2' : 'poe1'}/economy/${league}/${found.slug}/${denseInfoToDetailsId(found.row)}`
    // `slug`: poe.ninja's category (types.ts typeForSlug).
    return { ...found.row, slug: found.slug, url: `https://poe.ninja/${page}` }
  }

  // An item known only by name, as the loot filter's lists know it: its plain
  // row (currency, cards, fragments, most PoE 1 uniques, all of PoE 2's
  // exchange), else its first variant, but not a PoE 2 unique's Runemastered or
  // Runeforged copy while it has a row on its own base.
  function findRowByName (ns: string, name: string): PriceRow | null {
    if (!hasRow(prices, ns, name)) return null
    const plain = findPriceByQuery({ ns, name, variant: undefined })
    if (plain) return plain
    const variants = variantRows(prices, ns, name)
    return variants.find(row => !isRunicBase(row.variant)) ?? variants[0] ?? null
  }

  /** A chaos price, or a range of them, in the currency to show it in. */
  function autoCurrency (value: number | [number, number]): CurrencyValue {
    const [min, max] = Array.isArray(value) ? value : [value, value]
    const divine = xchgRate.value || UNKNOWN_DIVINE
    const inDivines: CurrencyValue = { min: min / divine, max: max / divine, currency: 'div' }

    // The player reads every price in divines (small-unit.ts).
    if (priceUnit.value === 'div' && xchgRate.value) return inDivines
    // One "worth a divine" rule for every price (format.ts).
    if (worthADivine(max, divine)) {
      // Close enough to one divine reads as one.
      return !Array.isArray(value) && value < divine * 1.06 ? { min: 1, max: 1, currency: 'div' } : inDivines
    }
    const exalt = exaltChaos.value
    return exalt ? { min: min / exalt, max: max / exalt, currency: 'ex' } : { min, max, currency: 'chaos' }
  }

  setInterval(load, LOOK_EVERY)

  watch(leagues.selectedId, () => {
    // Nothing of the old league carries over: not its prices or rates, nor a
    // load still running, nor the times that would hold back the new league's.
    download?.controller.abort()
    prices = []
    xchgRate.value = undefined
    setDivineRate(undefined)
    setExaltRate(undefined)
    updatedAt.value = null
    loadedAt = 0
    failedAt = 0
    load(true)
  })

  return {
    xchgRate: readonly(xchgRate),
    // PoE 2's Exalted Orb in chaos (small-unit.ts); unset in PoE 1.
    exaltRate: readonly(exaltChaos),
    // The rate whatever unit the player shows prices in: for conversions.
    exaltRateRaw: readonly(exaltRateRaw),
    updatedAt: readonly(updatedAt),
    isLoading: readonly(isLoading),
    initialLoading: () => isLoading.value && !prices.length,
    queuePricesFetch,
    findPriceByQuery,
    // An item known only by name, by its first variant or all of them.
    findPriceByName: (ns: string, name: string) => firstVariantRow(prices, ns, name),
    findPricesByName: (ns: string, name: string) => variantRows(prices, ns, name),
    findRowByName,
    autoCurrency
  }
})

// Both games' prices as one text, which price-blob.ts splits.
async function fetchOverviews (league: string, signal: AbortSignal): Promise<string> {
  if (isPoe2Data()) {
    // PoE 2's come a category at a time. Loaded only in PoE 2, so the code
    // stays out of PoE 1's startup JS.
    const { loadPoe2Overviews } = await import('./poe2/ninja')
    return await loadPoe2Overviews(league, url => Host.proxy(url, { signal }))
  }
  const response = await Host.proxy(`poe.ninja/poe1/api/economy/current/dense/overviews?league=${league}&language=en`, { signal })
  if (!response.ok) throw new Error(`HTTP ${response.status}`)
  return await response.text()
}

function ninjaLeague (league: string): string {
  if (isPoe2Data()) return poe2NinjaLeague(league)
  // "Hardcore Mirage" is "miragehc".
  const id = league.replace('Hardcore ', '').toLowerCase()
  return league.startsWith('Hardcore ') ? `${id}hc` : id
}

// poe.ninja's PoE 2 league in its links: lowercase, no spaces or marks,
// hardcore as a trailing "hc" ("Forbidden Rites" -> forbiddenrites,
// "HC Forbidden Rites" -> forbiddenriteshc, "Hardcore" -> hardcore).
export function poe2NinjaLeague (league: string): string {
  const hc = /^(HC|Hardcore) ./.test(league)
  const id = league.replace(/^(HC|Hardcore) /, '').toLowerCase().replace(/[^a-z0-9]/g, '')
  return hc ? `${id}hc` : id
}

// a cut-off body, an error page or a feed with no prices must not replace
// good prices. JSON.parse is only the check; lookups keep searching the text.
function readOverviews (jsonBlob: string): PriceDatabase {
  JSON.parse(jsonBlob)
  const database = splitJsonBlob(jsonBlob)
  if (!database.some(({ lines }) => lines.includes('{"name":'))) {
    throw new Error('No prices in the reply')
  }
  return database
}

// Thin spaces, so the parts of a number don't run together at small sizes.
const HAIR = '\u200A'
const spacedPoint = (n: number) => String(n).replace('.', `${HAIR}.${HAIR}`)

/** A price as it's shown: whole from 10 up, one decimal under it, `fraction` as "1 / 5" under 1. */
export function displayRounding (value: number, fraction = false): string {
  const size = Math.abs(value)
  if (value === 0) return '0'
  if (fraction && size < 1) {
    const under = displayRounding(1 / value)
    return under === '1' ? '1' : `1${HAIR}/${HAIR}${under}`
  }
  // Under 0.1 the first digit that isn't zero, so a cheap price in divines
  // never reads "0" (formatAmount's rule).
  if (size < 0.1) return spacedPoint(+value.toPrecision(1))
  return size < 10 ? spacedPoint(+value.toFixed(1)) : String(Math.round(value))
}
