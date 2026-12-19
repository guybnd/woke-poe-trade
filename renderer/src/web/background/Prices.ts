import { shallowRef, watch, readonly } from 'vue'
import { createGlobalState } from '@vueuse/core'
import { Host } from '@/web/background/IPC'
import { useLeagues } from './Leagues'
import { isPoe2Data } from '@/assets/data'
import { emitWokePricesLoaded, setWokeStandIns } from '@/web/woke/market/hook'
import { splitJsonBlob, type PriceDatabase } from './price-blob'
import { exaltChaos, exaltRateRaw, priceUnit, setDivineRate, setExaltRate } from '@/web/woke/ui/small-unit'
import { denseInfoToDetailsId } from './ninja-id'
import { isRunicBase } from '@/web/woke/shared/price-row'
import { worthADivine } from '@/web/woke/ui/format'
export { chaosOfValue, unitText } from '@/web/woke/ui/small-unit'

interface NinjaDenseInfo {
  chaos: number
  graph: Array<number | null>
  name: string
  variant?: string
  // woke: PoE 2 exchange rows only, divines traded (poe2/ninja.ts).
  vol?: number
  // woke: PoE 2, a new league's first week: a stand-in poe.ninja has no row
  // for yet, the last league's day-one price or a NeverSink tier's (poe2/day1.ts).
  est?: 'day1' | 'tier'
}

const RETRY_INTERVAL_MS = 4 * 60 * 1000
const UPDATE_INTERVAL_MS = 31 * 60 * 1000
const INTEREST_SPAN_MS = 20 * 60 * 1000
// woke: after a failure, price checks don't each download 1.7 MB again.
const FAILED_RETRY_MS = 60 * 1000
const STUCK_DOWNLOAD_MS = 2 * 60 * 1000

interface DbQuery {
  ns: string
  name: string
  variant: string | undefined
}

export interface CurrencyValue {
  min: number
  max: number
  // woke: 'ex' only in PoE 2, under a divine (small-unit.ts).
  currency: 'chaos' | 'div' | 'ex'
}

export const usePoeninja = createGlobalState(() => {
  const leagues = useLeagues()

  const xchgRate = shallowRef<number | undefined>(undefined)
  // woke: when prices last loaded, so the verdict can say how old they are.
  const updatedAt = shallowRef<number | null>(null)

  const isLoading = shallowRef(false)
  let PRICES_DB: PriceDatabase = []
  let lastUpdateTime = 0
  let lastFailureTime = 0
  let downloadController: AbortController | undefined
  let downloadStartTime = 0
  let lastInterestTime = 0

  async function load (force: boolean = false) {
    const league = leagues.selected.value
    if (!league || !league.isPopular || league.realm !== 'pc-ggg') {
      // woke: a download for the previous league must not keep the spinner up.
      downloadController?.abort()
      downloadController = undefined
      isLoading.value = false
      return
    }

    if (!force && (
      (Date.now() - lastUpdateTime) < UPDATE_INTERVAL_MS ||
      (Date.now() - lastInterestTime) > INTEREST_SPAN_MS ||
      (Date.now() - lastFailureTime) < FAILED_RETRY_MS ||
      // woke: asking for prices joins a running download. Only a league change
      // or a stuck download starts over.
      (downloadController && (Date.now() - downloadStartTime) < STUCK_DOWNLOAD_MS)
    )) return
    if (downloadController) downloadController.abort()

    const controller = new AbortController()
    downloadController = controller
    downloadStartTime = Date.now()
    try {
      isLoading.value = true
      // woke: PoE 2's prices come a category at a time (poe2/ninja.ts), loaded
      // only in PoE 2 so its code stays out of PoE 1's startup JS.
      let jsonBlob: string
      if (isPoe2Data()) {
        const { loadPoe2Overviews } = await import('./poe2/ninja')
        jsonBlob = await loadPoe2Overviews(league.id, url => Host.proxy(url, { signal: controller.signal }))
      } else {
        const response = await Host.proxy(`poe.ninja/poe1/api/economy/current/dense/overviews?league=${league.id}&language=en`, {
          signal: controller.signal
        })
        if (!response.ok) throw new Error(`HTTP ${response.status}`)
        jsonBlob = await response.text()
      }
      // Replaced by a newer download, or the league changed to one without prices.
      if (downloadController !== controller || leagues.selected.value?.id !== league.id) return

      // woke: PoE 2's day-one stand-ins with nothing new from poe.ninja
      // (poe2/ninja.ts POE2_NOT_LIVE): used, but poe.ninja is asked again soon.
      const standIns = jsonBlob.startsWith('{"live":false,')
      PRICES_DB = readOverviews(jsonBlob)
      // woke: PoE 2's stand-in blocks ("est":1) for League mechanics and the Market window.
      setWokeStandIns(isPoe2Data() ? PRICES_DB : [], league.id)
      // woke: the Market's history, each game's in its own folder (main gameDataDir).
      if (!standIns) emitWokePricesLoaded(league.id, PRICES_DB.filter(chunk => !chunk.lookupOnly))
      const divine = findPriceByQuery({ ns: 'ITEM', name: 'Divine Orb', variant: undefined })
      lastUpdateTime = Date.now()
      // woke: any real divine price counts (Market reads it the same way). A
      // missing Divine Orb row keeps the last rate but still marks prices
      // as loaded, so nothing reads as stale or unpriced because of it.
      if (divine && divine.chaos >= 1) { xchgRate.value = divine.chaos; setDivineRate(divine.chaos) }
      // woke: PoE 2 prices under a divine in exalts (small-unit.ts).
      if (isPoe2Data()) {
        const exalt = findPriceByQuery({ ns: 'ITEM', name: 'Exalted Orb', variant: undefined })
        if (exalt && exalt.chaos > 0) setExaltRate(exalt.chaos)
      }
      updatedAt.value = lastUpdateTime
      lastFailureTime = 0
      if (standIns) {
        lastUpdateTime = 0
        lastFailureTime = Date.now()
      }
    } catch (err) {
      if (downloadController !== controller) return
      // woke: the last good prices stay; the retry timer tries again.
      lastFailureTime = Date.now()
      console.warn('[Prices] poe.ninja:', err)
    } finally {
      if (downloadController === controller) {
        downloadController = undefined
        isLoading.value = false
      }
    }
  }

  function queuePricesFetch () {
    lastInterestTime = Date.now()
    load()
  }

  function selectedLeagueToUrl (): string {
    // woke: prices can arrive before the league list does; selectedId is
    // undefined until then (found by the fake-game tests).
    const league = leagues.selected.value?.id ?? leagues.selectedId.value ?? ''
    if (isPoe2Data()) return poe2NinjaLeague(league)
    switch (league) {
      case 'Standard': return 'standard'
      case 'Hardcore': return 'hardcore'
      default: {
        let ninjaId = league.replace('Hardcore ', '').toLowerCase()
        if (league.startsWith('Hardcore ')) {
          ninjaId += 'hc'
        }
        return ninjaId
      }
    }
  }

  function findPriceByQuery (query: DbQuery) {
    // NOTE: order of keys is important
    const searchString = JSON.stringify({
      name: query.name,
      variant: query.variant,
      chaos: 0
    }).replace(':0}', ':')

    for (const { ns, url, lines } of PRICES_DB) {
      if (ns !== query.ns) continue

      const startPos = lines.indexOf(searchString)
      if (startPos === -1) continue
      const endPos = lines.indexOf('}', startPos)

      const info: NinjaDenseInfo = JSON.parse(lines.slice(startPos, endPos + 1))

      return {
        ...info,
        // woke: poe.ninja's category slug (types.ts typeForSlug).
        slug: url,
        url: `https://poe.ninja/${isPoe2Data() ? 'poe2' : 'poe1'}/economy/${selectedLeagueToUrl()}/${url}/${denseInfoToDetailsId(info)}`
      }
    }
    return null
  }

  // Any variant of an item (the first listed), for when only its name is known.
  function findPriceByName (ns: string, name: string) {
    const searchString = JSON.stringify({ name, variant: '' }).replace('""}', '"')
    for (const { ns: rowNs, lines } of PRICES_DB) {
      if (rowNs !== ns) continue
      const startPos = lines.indexOf(searchString)
      if (startPos === -1) continue
      const info: NinjaDenseInfo = JSON.parse(lines.slice(startPos, lines.indexOf('}', startPos) + 1))
      return info
    }
    return null
  }

  // woke: an item known only by name, as the loot filter's lists know it:
  // its plain row (currency, cards, fragments, most PoE 1 uniques, all of
  // PoE 2's exchange), else its first variant, never a PoE 2 unique's
  // Runemastered or Runeforged copy while it has a row on its own base.
  // findPriceByName above finds only rows with a variant.
  function findRowByName (ns: string, name: string): NinjaDenseInfo | null {
    // Most names asked are in no block of `ns`: one search each says so.
    const any = `${JSON.stringify({ name }).slice(0, -1)},`
    if (!PRICES_DB.some(({ ns: rowNs, lines }) => rowNs === ns && lines.includes(any))) return null
    const plain = findPriceByQuery({ ns, name, variant: undefined })
    if (plain) return plain
    const rows = findPricesByName(ns, name)
    return rows.find(r => !isRunicBase(r.variant)) ?? rows[0] ?? null
  }

  function autoCurrency (value: number | [number, number]): CurrencyValue {
    // woke: the player reads every price in divines (small-unit.ts).
    if (priceUnit.value === 'div' && xchgRate.value) {
      return Array.isArray(value)
        ? { min: chaosToStable(value[0]), max: chaosToStable(value[1]), currency: 'div' }
        : { min: chaosToStable(value), max: chaosToStable(value), currency: 'div' }
    }
    // woke: one "worth a divine" rule for every price (format.ts worthADivine).
    const rate = xchgRate.value || 9999
    if (Array.isArray(value)) {
      if (worthADivine(value[1], rate)) {
        return { min: chaosToStable(value[0]), max: chaosToStable(value[1]), currency: 'div' }
      }
      return smallUnit(value[0], value[1])
    }
    if (worthADivine(value, rate)) {
      if (value < rate * 1.06) {
        return { min: 1, max: 1, currency: 'div' }
      } else {
        return { min: chaosToStable(value), max: chaosToStable(value), currency: 'div' }
      }
    }
    return smallUnit(value, value)
  }

  // woke: under a divine, chaos; in PoE 2 exalts (small-unit.ts).
  function smallUnit (min: number, max: number): CurrencyValue {
    const exalt = exaltChaos.value
    return exalt ? { min: min / exalt, max: max / exalt, currency: 'ex' } : { min, max, currency: 'chaos' }
  }

  function chaosToStable (count: number) {
    return count / (xchgRate.value || 9999)
  }

  setInterval(() => {
    load()
  }, RETRY_INTERVAL_MS)

  watch(leagues.selectedId, () => {
    // woke: a load still running is for the old league.
    downloadController?.abort()
    xchgRate.value = undefined
    setDivineRate(undefined)
    setExaltRate(undefined)
    updatedAt.value = null
    PRICES_DB = []
    // woke: the old league's update time mustn't delay the new league's retry.
    lastUpdateTime = 0
    lastFailureTime = 0
    load(true)
  })

  // woke: every variant of an item, for when only its name is known.
  function findPricesByName (ns: string, name: string): NinjaDenseInfo[] {
    const searchString = JSON.stringify({ name, variant: '' }).replace('""}', '"')
    const out: NinjaDenseInfo[] = []
    for (const { ns: rowNs, lines } of PRICES_DB) {
      if (rowNs !== ns) continue
      let at = lines.indexOf(searchString)
      while (at !== -1) {
        const end = lines.indexOf('}', at)
        out.push(JSON.parse(lines.slice(at, end + 1)))
        at = lines.indexOf(searchString, end)
      }
    }
    return out
  }

  return {
    xchgRate: readonly(xchgRate),
    // woke: PoE 2's Exalted Orb in chaos (small-unit.ts); unset in PoE 1.
    exaltRate: readonly(exaltChaos),
    // The rate whatever unit the player shows prices in: for conversions.
    exaltRateRaw: readonly(exaltRateRaw),
    updatedAt: readonly(updatedAt),
    isLoading: readonly(isLoading),
    findPriceByQuery,
    findPriceByName,
    findPricesByName,
    findRowByName,
    autoCurrency,
    queuePricesFetch,
    initialLoading: () => isLoading.value && !PRICES_DB.length
  }
})

// woke: poe.ninja's PoE 2 league in its links: lowercase, no spaces or marks,
// hardcore as a trailing "hc" ("Forbidden Rites" -> forbiddenrites,
// "HC Forbidden Rites" -> forbiddenriteshc, "Hardcore" -> hardcore).
export function poe2NinjaLeague (league: string): string {
  const hc = /^(HC|Hardcore) ./.test(league)
  const id = league.replace(/^(HC|Hardcore) /, '').toLowerCase().replace(/[^a-z0-9]/g, '')
  return hc ? `${id}hc` : id
}

// woke: a cut-off body, an error page or a feed with no prices must not replace
// good prices. JSON.parse is only the check; lookups keep searching the text.
function readOverviews (jsonBlob: string): PriceDatabase {
  JSON.parse(jsonBlob)
  const database = splitJsonBlob(jsonBlob)
  if (!database.some(({ lines }) => lines.includes('{"name":'))) {
    throw new Error('No prices in the reply')
  }
  return database
}

export function displayRounding (value: number, fraction: boolean = false): string {
  if (fraction && Math.abs(value) < 1) {
    if (value === 0) return '0'
    const r = `1\u200A/\u200A${displayRounding(1 / value)}`
    return r === '1\u200A/\u200A1' ? '1' : r
  }
  // woke: under 0.1 the first digit that isn't zero, so a cheap price in
  // divines never reads "0" (formatAmount's rule).
  if (value !== 0 && Math.abs(value) < 0.1) {
    return (+value.toPrecision(1)).toString().replace('.', '\u200A.\u200A')
  }
  if (Math.abs(value) < 10) {
    return Number(value.toFixed(1)).toString().replace('.', '\u200A.\u200A')
  }
  return Math.round(value).toString()
}
