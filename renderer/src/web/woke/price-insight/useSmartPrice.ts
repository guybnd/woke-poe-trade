import { computed, Ref, shallowRef, watch } from 'vue'
import { ItemRarity, ParsedItem } from '@/parser'
import { usePoeninja } from '@/web/background/Prices'
import { getDetailsId } from '@/web/price-check/trends/getDetailsId'
import { graphGaps, graphHistory } from '../market/parse'
import { typeForSlug } from '../market/types'
import { dailyHistory, savedPriceSeries } from '../market/db'
import type { Insight } from './insight'
import { buildBlend, headlinePrice } from './sources'
import { priceLog, previousCheck, entriesFor } from './price-log'
import { ninjaWeek, leagueSeries, mineSeries, lastDays, savedSeries, rangeForLeagueAge, HistoryPoint, HistoryRange } from './history'
import { poepricesState, poepricesChaos, loadPoeprices, checkedFair } from './check-state'
import { useLeagues } from '@/web/background/Leagues'
import { isPoe2Data } from '@/assets/data'
import type { SameDayLine } from './last-league'

const HOUR_MS = 60 * 60 * 1000
const DAY_MS = 24 * HOUR_MS

/** Everything the improved verdict shows beyond the listings themselves. */
export function useSmartPrice (
  item: Ref<ParsedItem>,
  insight: Ref<Insight>,
  divine: Ref<number | undefined>,
  logKey: Ref<string | null>,
  league: Ref<string>,
  ninjaFits: Ref<boolean>,
  /** The price check window is on screen (no fetch while it's hidden). */
  shown: Ref<boolean> = shallowRef(true)
) {
  const ninja = usePoeninja()

  const ninjaInfo = computed(() => {
    // A rare's value is in its mods, so a base type price would mislead.
    if (item.value.rarity === ItemRarity.Rare) return null
    // The divine rate arrives with each poe.ninja load, so it also re-runs this lookup.
    if (divine.value == null) return null
    try {
      const id = getDetailsId(item.value)
      if (!id) return null
      const found = ninja.findPriceByQuery(id)
      if (!found) return null
      // Divine Orb trades every day, so its graph shows how many days the
      // league has prices for; earlier days aren't gaps.
      const divineGraph = ninja.findPriceByQuery({ ns: 'ITEM', name: 'Divine Orb', variant: undefined })?.graph
      const days = Math.max(graphHistory(divineGraph), graphHistory(found.graph))
      return { ...found, gaps: graphGaps(found.graph, days) }
    } catch {
      return null
    }
  })

  watch(item, (it) => { loadPoeprices(it) }, { immediate: true })
  // No rate can mean another league than the one poeprices was asked about.
  const poeprices = computed(() => divine.value == null ? null : poepricesChaos(poepricesState.value, item.value, divine.value))

  // Re-read when the log changes or a minute passes (the "before this
  // session" cut-off moves with time).
  const now = shallowRef(Date.now())
  const timer = setInterval(() => { now.value = Date.now() }, 60_000)

  const mine = computed(() => {
    if (!logKey.value) return null
    // eslint-disable-next-line @typescript-eslint/no-unused-expressions
    priceLog.value
    const prev = previousCheck(logKey.value, now.value)
    return prev ? { chaos: prev.fair, ts: prev.ts } : null
  })

  const blend = computed(() => buildBlend({
    insight: insight.value,
    ninja: ninjaInfo.value ? { chaos: ninjaInfo.value.chaos, gaps: ninjaInfo.value.gaps, fits: ninjaFits.value } : null,
    poeprices: poeprices.value,
    mine: mine.value,
    now: now.value
  }))

  const headline = computed(() => headlinePrice(blend.value, insight.value))

  watch(headline, (h) => {
    checkedFair.value = h ? { item: item.value, chaos: h.chaos } : null
  }, { immediate: true })

  // ---- history ----
  // Only poe.ninja items have a 7-day graph; for the rest "My checks" is the history.
  const week = computed<HistoryPoint[]>(() => {
    const n = ninjaInfo.value
    return n ? ninjaWeek(n.chaos, n.graph, now.value) : []
  })

  const mineHistory = computed<HistoryPoint[]>(() => {
    if (!logKey.value) return []
    // eslint-disable-next-line @typescript-eslint/no-unused-expressions
    priceLog.value
    return mineSeries(entriesFor(logKey.value))
  })

  const leagueRows = shallowRef<HistoryPoint[] | null>(null)
  const leagueLoading = shallowRef(false)
  let leagueFor: unknown = null
  async function loadLeague () {
    const n = ninjaInfo.value
    if (!n || leagueFor === n) return
    leagueFor = n
    leagueRows.value = null
    // A new item: whatever the last one was still loading is no longer shown.
    leagueLoading.value = false
    let slug = ''
    try { slug = new URL(n.url).pathname.split('/')[4] ?? '' } catch {}
    const type = typeForSlug(slug)
    const today = { chaos: n.chaos, ts: Date.now() }
    if (!type) { leagueRows.value = leagueSeries([], today); return }
    loadLastLeague(n, type)
    leagueLoading.value = true
    let saved = false
    try {
      const rows = await dailyHistory(league.value, { type, name: n.name, variant: n.variant ?? '' })
      const series = leagueSeries(rows, today)
      // Enough for a line: a saved day besides today (the Market module
      // saves today's price as soon as it's on, so one row isn't history).
      saved = series.length >= 2
      if (leagueFor === n) leagueRows.value = series
    } catch {
      if (leagueFor === n) leagueRows.value = leagueSeries([], today)
    } finally {
      if (leagueFor === n && saved) leagueLoading.value = false
    }
    if (leagueFor !== n) return
    if (saved) return
    // Nothing saved by the Market module: poe.ninja's own daily prices
    // (WOKEPOET-922), asked only while the window is on screen.
    ninjaAsk = { n, type, today }
    askNinja()
  }

  // ---- poe.ninja's daily prices when the Market saved none ----
  let ninjaAsk: { n: { url: string }, type: string, today: HistoryPoint } | null = null
  function askNinja () {
    const ask = ninjaAsk
    // Another item since: its own loadLeague owns the loading state.
    if (!ask || leagueFor !== ask.n) return
    if (!shown.value || document.visibilityState === 'hidden') { leagueLoading.value = false; return }
    ninjaAsk = null
    leagueLoading.value = true
    import('./ninja-daily')
      .then(m => m.ninjaLeaguePrices({ game: isPoe2Data() ? 'poe2' : 'poe1', league: league.value, type: ask.type, url: ask.n.url }))
      .then(points => {
        if (leagueFor === ask.n && points.length) leagueRows.value = leagueSeries(points.map(p => ({ date: new Date(p.ts).toISOString().slice(0, 10), ts: p.ts, chaos: p.chaos })), ask.today)
      })
      .catch(() => {})
      .finally(() => { if (leagueFor === ask.n) leagueLoading.value = false })
  }
  // Opened while hidden (or the window came back): ask once it's on screen.
  watch(shown, (on) => { if (on && ninjaAsk) askNinja() })

  // Same day, last league (WOKEPOET-912): its code loaded here on demand.
  const lastLeague = shallowRef<SameDayLine | null>(null)
  // GGG's start date for the league this check searches (not the picked one's).
  const leagueStart = computed(() => useLeagues().list.value.find(l => l.id === league.value)?.startAt ?? null)
  let lastAsk: { n: { url: string }, type: string } | null = null
  function loadLastLeague (n: { url: string }, type: string) {
    lastLeague.value = null
    lastAsk = { n, type }
    const asked = leagueFor
    // PoE 2: exchange items only, drawn at this league's chaos per divine (the chart's unit).
    const game = isPoe2Data() ? 'poe2' : 'poe1'
    import('./last-league')
      .then(m => m.sameDayLastLeague({ game, league: league.value, startedAt: leagueStart.value, type, url: n.url, chaosPerDivine: divine.value }))
      .then(line => { if (leagueFor === asked) lastLeague.value = line })
      .catch(() => {})
  }
  // The league list can answer after the chart opened: ask again with its date.
  watch(leagueStart, (start, was) => {
    if (start != null && was == null && lastAsk && !lastLeague.value) loadLastLeague(lastAsk.n, lastAsk.type)
  })

  // ---- the last 24 hours, from the prices this app saved (Market module snapshots) ----
  // poe.ninja has one price a day, so 24h only exists when the app was running.
  // Keyed by the item (and league), not the poe.ninja object: a price refresh
  // keeps the line; a new item, or one with no poe.ninja row, clears it at once.
  const dayRows = shallowRef<HistoryPoint[]>([])
  const dayKey = computed(() => ninjaInfo.value ? `${league.value}\u0000${ninjaInfo.value.name}\u0000${ninjaInfo.value.variant ?? ''}` : '')
  let dayFor = ''
  watch(dayKey, (k) => { if (k !== dayFor) { dayFor = ''; dayRows.value = [] } })
  async function loadDay () {
    const n = ninjaInfo.value
    const want = dayKey.value
    if (!n || !want || dayFor === want) return
    dayFor = want
    dayRows.value = []
    let slug = ''
    try { slug = new URL(n.url).pathname.split('/')[4] ?? '' } catch {}
    const type = typeForSlug(slug)
    if (!type) return
    const key = `${n.name}\u0000${n.variant ?? ''}`
    // On the league's first day the saved prices start at its launch: ask from there.
    const start = leagueStart.value
    const age = start != null ? Date.now() - start : Infinity
    const span = Math.max(HOUR_MS, Math.min(DAY_MS, age - HOUR_MS / 2))
    try {
      const got = await savedPriceSeries(league.value, type, span, [n.name], 13, 8000)
      if (dayFor === want) dayRows.value = savedSeries(got.times, got.rows[key])
    } catch {
      if (dayFor === want) dayFor = ''
    }
  }
  const threeDays = computed(() => lastDays(week.value, 3, now.value))

  // The view the chart opens on: by the league's age (24h on day 1 ... League after day 7).
  const openOn = computed<HistoryRange>(() => rangeForLeagueAge(leagueStart.value, now.value))

  function series (range: HistoryRange): HistoryPoint[] {
    if (range === 'day') return dayRows.value
    if (range === '3d') return threeDays.value
    if (range === 'week') return week.value
    if (range === 'mine') return mineHistory.value
    return leagueRows.value ?? []
  }

  const ranges = computed<HistoryRange[]>(() => {
    const out: HistoryRange[] = []
    if (dayRows.value.length >= 2) out.push('day')
    if (threeDays.value.length >= 2 && threeDays.value.length < week.value.length) out.push('3d')
    if (week.value.length >= 2) out.push('week')
    if (ninjaInfo.value) out.push('league')
    if (mineHistory.value.length >= 2) out.push('mine')
    return out
  })

  return {
    ninjaInfo,
    poeprices,
    blend,
    headline,
    week,
    ranges,
    series,
    loadLeague,
    loadDay,
    dayKey,
    openOn,
    leagueLoading,
    lastLeague,
    stop: () => clearInterval(timer)
  }
}
