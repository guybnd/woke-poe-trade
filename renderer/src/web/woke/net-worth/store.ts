// Net worth state for the window: the last read from main, valued with
// poe.ninja prices, plus history and the "since last refresh" list. Loaded
// with the window or after a read, never at startup.
import { computed, shallowRef, watch } from 'vue'
import { usePoeninja } from '@/web/background/Prices'
import { hostRequest } from '../shared/host'
import { toast } from '../ui/layer'
import { identifyUnid, ninjaPriceOf } from './prices'
import { historyRev, loadPriceHistory } from './history'
import { lastWokePrices } from '../market/hook'
import {
  addGain, baselineOf, diffStash, emptyHistory, emptyPrefs, gainOf, historyName, kindBaseline, kindPrefs, lastDivine, recordRead, sinceDayOf, sinceYesterday, stashItem, tabSetOf, unidPrefs, valueStash, withTabShift
} from './valuation'
import { stashGains, stashGainsStrict, gainsKey } from '../shared/stash-gains'
import { classify, resolveSpends } from '../shared/spend'
import type { SpendMark } from '../shared/spend'
import { addPoint, keepDiff, sellMinChaos, topChanges, valueByTab, worthSelling } from './ledger'
import { glanceKey, glanceRates, isGlance, ledgerKey, sinceLabel } from './glance'
import { keptSales, listedGlance, listedTotal, listedWorth } from './pending-glance'
import { lineOutDoc, loadLineOut, outIdsOf } from './line-out-store'
import type { Glance, GlanceSell } from './glance'
import type { LedgerPoint, TabValue } from './ledger'
import type { Baseline, NetWorthHistory, PricePrefs, StashDiff, StashGain, StashTabLike, Valuation } from './valuation'
import type { ReaderStatus } from './widget'
import { markReadSeen, recordRunRead } from './run-store'
import { kitPrice } from './run-kit'
import { emptyMarks, feedMarks, marksFrom, marksUntil, playRates, timeIn, trimMarks } from './play-time'
import type { PlayMarks, PlayRates } from './play-time'
import { countedMs, countsHub, countsOff } from '../shared/rate-time'
import { divineDays } from './divine-days'
import { rateTime } from '../shared/rate-time-now'
import type { RateTime } from '../shared/rate-time'
import { inflationByRead, inflationShared, readGain, todayOf } from './inflation'
import { inflationNow } from './inflation-now'
import { netWorthDocs } from '../shared/net-worth-docs'

// The live run's dock number (WidgetNetWorth watches it once this loads).
export { runGlance } from './run-store'

interface CachedStash { league: string, account: string, skipped?: number, tabs: Array<StashTabLike & { id: string, colour: string | null, readAt: number | null }> }

// The window's own record, apart from the history other modules read:
// a point per refresh for the chart, recent changes, and per-tab values.
export interface Ledger {
  points: LedgerPoint[]
  diffs: StashDiff[]
  // Each tab's value at the last read and the one before (D5).
  tabChaos: { prev: Record<string, number>, last: Record<string, number> }
}
const emptyLedger = (): Ledger => ({ points: [], diffs: [], tabChaos: { prev: {}, last: {} } })

// Your prices and ignored items (Set my price, Ignore item), per league.
const prefsKey = (league: string) => `${league}-prices`

const status = shallowRef<ReaderStatus | null>(null)
const stash = shallowRef<CachedStash | null>(null)
const history = shallowRef<NetWorthHistory>(emptyHistory())
// Each day's rate, for valuing a sale at the rate of its own day.
watch(history, h => { divineDays.value = { league: loadedFor, days: h.days } })
const ledgerRef = shallowRef<Ledger>(emptyLedger())
const prefs = shallowRef<PricePrefs>(emptyPrefs())
// The last counted read's items and prices: a thin item's price jump is held
// against it (valuation.ts holdJump).
const baseline = shallowRef<Baseline | null>(null)
const guardNow = () => ({ before: kindBaseline(baseline.value, stash.value?.tabs.flatMap(t => t.items) ?? []), now: Date.now() })
// Every refresh's net change (gains.ts), for the purchase switch.
const gainsRef = shallowRef<StashGain[]>([])
// Refreshes' gains the gains file couldn't take (locked): saved with the next.
let missedGains: { league: string, gains: StashGain[] } | null = null
// The league those prefs are for: none while another league loads.
let prefsFor: string | null = null
const league = shallowRef<string | null>(null)
let loadedFor: string | null = null
let busy: Promise<void> = Promise.resolve()

const ninja = usePoeninja()

// The app's saved daily prices for what's in the stash (history.ts): a
// poe.ninja spike is checked against them. Loaded once a day, or when the
// stash holds new names; the valuation reads historyRev to value again.
function loadHistory (): Promise<void> {
  const league = lastWokePrices()?.leagueId
  if (!league || !stash.value) return Promise.resolve()
  const names = stash.value.tabs.flatMap(t => t.items.map(i => identifyUnid(i) ?? historyName(i)))
  return loadPriceHistory(league, names)
}
watch([stash, () => ninja.updatedAt.value], () => { loadHistory().catch(() => {}) })

export const valuation = computed<Valuation | null>(() => {
  // Read so a new price download (or saved history) values again.
  if (historyRev.value < 0) return null
  if (ninja.updatedAt.value == null || !stash.value) return null
  return valueStash(stash.value.tabs, ninjaPriceOf(), prefs.value, guardNow())
})

export const divine = computed(() => ninja.xchgRate.value ?? null)

export const summary = computed(() => {
  const v = valuation.value
  if (!v) return null
  const now = Date.now()
  const t = todayAt(history.value, ledgerRef.value.points, v.chaos, now, inflationNow())
  return {
    chaos: v.chaos,
    // Loot only unless the Loot / + Inflation switch counts price moves.
    sinceYesterdayDiv: t.div,
    // Loot and inflation apart, for the hover (null: the ledger doesn't reach back).
    todaySplit: t.split,
    // The day that compares with (glance.ts sinceLabel: "since Tue" after a break).
    sinceDay: sinceDayOf(history.value, now),
    perHourChaos: ratesAt(now).today.perHour,
    tabs: stash.value?.tabs.length ?? 0
  }
})

// "Today" at a read: loot, or loot and price moves (inflation.ts).
function todayAt (h: NetWorthHistory, points: readonly LedgerPoint[], chaos: number, at: number, withInflation: boolean) {
  const day = sinceDayOf(h, at)
  return todayOf(sinceYesterday(h, chaos, divine.value, at), points, day ? h.days[day]?.at ?? null : null, at, divine.value, withInflation)
}

// Where you were (map, hideout, closed) from Client.txt, read up to the last
// stash read: rates only look at time between reads.
const marks = shallowRef<PlayMarks>(emptyMarks())
// false while Client.txt hasn't been read or couldn't be.
const marksFromLog = shallowRef(false)
let readFrom: number | null = null
let marksPath: string | null = null

// Reads Client.txt zone lines new since the last time (all of them the first time).
async function readMarks (now: number) {
  // Back to where the first read in the windows began (play-time.ts marksFrom).
  const from = marksFrom(now, ledgerRef.value.points.map(p => p.at))
  let fresh = readFrom == null || marks.value.lastAt == null || from < readFrom
  let res: { path: string | null, lines: string[] }
  try {
    res = await hostRequest('game-log-range', { from: fresh ? from : Math.max(marks.value.lastAt!, from), to: now, sessions: true }, 30_000)
    // The app moved to another Client.txt: start over on it.
    if (!fresh && res.path && res.path !== marksPath) {
      fresh = true
      res = await hostRequest('game-log-range', { from, to: now, sessions: true }, 30_000)
    }
  } catch {
    return
  }
  if (!res.path) { if (fresh) marksFromLog.value = false; return }
  const base = fresh ? emptyMarks(from) : marks.value
  marks.value = trimMarks(feedMarks(base, res.lines), from)
  // Trimmed to `from`: a later, earlier `from` (another league) reads again.
  readFrom = fresh ? from : Math.max(readFrom ?? from, from)
  marksPath = res.path
  marksFromLog.value = true
}

// Profit per hour of play over the last 1, 2, 3 hours and today, at `now`.
// A read that just landed counts even before the caller's clock ticks past it.
// What time counts comes from the Per hour setting (shared/rate-time.ts).
export function ratesAt (now: number, time: RateTime = rateTime(), withInflation = inflationNow()): PlayRates {
  // A purchase adds at most 0 (spend.ts). Price moves only with + Inflation.
  const led = ledgerRef.value.points
  const at = Math.max(now, led[led.length - 1]?.at ?? 0)
  const m = marksUntil(marks.value, at)
  // Price moves count for the share of a read's stretch whose time counts.
  // Before the log's first mark is unknown: the known part stands for the
  // whole stretch, so an overnight move isn't counted in full.
  const share = (from: number, to: number) => {
    const a = m.length ? Math.max(from, m[0].at) : from
    return !marksFromLog.value || !m.length || to <= a ? 1 : countedMs(timeIn(m, a, to), time) / (to - a)
  }
  const moves = withInflation ? inflationShared(inflationByRead(led), led, share) : null
  const points = led.map(p => ({ at: p.at, netChaos: readGain(p, moves) }))
  return playRates(points, m, at, marksFromLog.value, countsHub(time), marks.value.maps, countsOff(time))
}

export const lastDiff = computed(() => history.value.lastDiff)
export const ledger = computed(() => ledgerRef.value)
export const historyNow = computed(() => history.value)
export const stashNow = computed(() => stash.value)
export const leagueNow = computed(() => league.value)
// The dock icon's number, after each counted read (glance.ts).
export const glance = shallowRef<Glance | null>(null)

// Each tab's value now (live prices), in tab order.
export const tabValues = computed<TabValue[]>(() => {
  if (historyRev.value < 0) return []
  if (ninja.updatedAt.value == null || !stash.value) return []
  return valueByTab(stash.value.tabs, ninjaPriceOf(), prefs.value, guardNow())
})
export const gainsNow = computed(() => gainsRef.value)
export const pricesReady = computed(() => ninja.updatedAt.value != null)

async function loadLeague (id: string) {
  if (loadedFor === id) return
  loadedFor = id
  prefsFor = null
  // Listings you left out stay out of the chart's Faustus band.
  loadLineOut(id).catch(() => {})
  // Strict reads (undefined: the file is there but couldn't be read, locked
  // by antivirus or a sync tool); null only when there's no file yet.
  const [saved, cache, led, own, gains, base, lastGlance] = await Promise.all([
    (hostRequest('doc-get-strict', { collection: netWorthDocs(), key: id }) as Promise<NetWorthHistory | null>).catch(() => undefined),
    (hostRequest('stash-cache', { league: id }) as Promise<CachedStash | null>).catch(() => null),
    (hostRequest('doc-get-strict', { collection: netWorthDocs(), key: ledgerKey(id) }) as Promise<Ledger | null>).catch(() => undefined),
    (hostRequest('doc-get-strict', { collection: netWorthDocs(), key: prefsKey(id) }) as Promise<PricePrefs | null>).catch(() => undefined),
    stashGains(id),
    (hostRequest('doc-get', { collection: netWorthDocs(), key: `${id}-baseline` }) as Promise<Baseline | null>).catch(() => null),
    hostRequest('doc-get', { collection: netWorthDocs(), key: glanceKey(id) }).catch(() => null)
  ])
  if (loadedFor !== id) return
  baseline.value = base
  // The last read's dock number, so new prices keep its Worth selling list
  // current before the next read.
  if (glance.value?.league !== id) glance.value = isGlance(lastGlance) && lastGlance.league === id ? lastGlance : null
  gainsRef.value = gains
  history.value = { ...emptyHistory(), ...(saved ?? {}) }
  ledgerRef.value = { ...emptyLedger(), ...(led ?? {}) }
  prefs.value = cleanPrefs(own ?? null)
  // A failed read never gets saved over.
  prefsFor = own === undefined ? null : id
  stash.value = cache
  // History or chart not read: nothing is saved over them, and the next
  // read loads them again.
  if (saved === undefined || led === undefined) {
    loadedFor = null
    console.warn("[net-worth] couldn't read the saved history; reads aren't counted until it can")
  }
  moveOldPrefs(id)
  await readMarks(Date.now())
}

// After a read: value it, count it once, and diff it against the read before.
async function countRead (id: string, readAt: number) {
  if (history.value.countedReadAt != null && history.value.countedReadAt >= readAt) return
  stash.value = await (hostRequest('stash-cache', { league: id }) as Promise<CachedStash | null>).catch(() => stash.value)
  moveOldPrefs(id)
  // Counted with the saved prices a spike is checked against.
  await loadHistory()
  const v = valuation.value
  if (!v || loadedFor !== id) return
  // A tab never read counts as empty: until every tab has been read once, a
  // later read would book its contents as new. Nothing is counted till then.
  if (!stash.value?.tabs.length || stash.value.tabs.some(t => t.readAt == null)) return
  const baseKey = `${id}-baseline`
  const tabsKey = `${id}-baseline-tabs`
  // The tabs read: a different choice (tab picker) isn't a gain or a loss.
  const tabs = tabSetOf(stash.value.tabs)
  const [before, beforeTabs] = await Promise.all([
    (hostRequest('doc-get-strict', { collection: netWorthDocs(), key: baseKey }) as Promise<Baseline | null>).catch(() => undefined),
    (hostRequest('doc-get-strict', { collection: netWorthDocs(), key: tabsKey }) as Promise<string | null>).catch(() => undefined)
  ])
  // The last read couldn't be read (locked): this one counts at the next
  // read, against it, instead of replacing it.
  if (before === undefined || beforeTabs === undefined) return
  const since = history.value.countedReadAt
  let next = recordRead(history.value, v, divine.value, readAt)
  let diff: StashDiff | null = null
  let gain: StashGain | null = null
  if (before && beforeTabs === tabs) {
    diff = diffStash(before, v, readAt)
    next = { ...next, lastDiff: diff }
    // Every refresh's net change, for session profit elsewhere (gains.ts),
    // with the guess whether it's a purchase (spend.ts).
    const old = await stashGainsStrict(id).catch(() => null)
    // Before poe.ninja's rate loads, the last saved one decides what's a purchase.
    gain = gainOf(diff, since, divine.value, classify(diff, divine.value ?? lastDivine(history.value)))
    // Gains not read (locked): not saved over. This refresh's gain waits
    // in memory and joins the next save.
    const waiting = missedGains?.league === id ? missedGains.gains.slice(-100) : []
    if (old) {
      const gains = [...waiting, gain].reduce(addGain, old)
      gainsRef.value = gains
      const ok = await hostRequest('doc-put', { collection: netWorthDocs(), key: gainsKey(id), value: gains }).then(() => true, () => false)
      missedGains = ok ? null : { league: id, gains: [...waiting, gain] }
    } else {
      missedGains = { league: id, gains: [...waiting, gain] }
    }
  } else if (beforeTabs != null && beforeTabs !== tabs) {
    // Other tabs now: today's rate starts again from this read, so the
    // tabs added or dropped don't read as profit or loss per hour.
    next = { ...next, today: { day: next.today.day, points: next.today.points.slice(-1) } }
    // Nor as today's: against the read before (the old tabs).
    next = withTabShift(next, history.value.today.points[history.value.today.points.length - 1]?.chaos ?? null, v.chaos, divine.value, readAt)
  }
  history.value = next
  // The chart's point, the change view, and per-tab values.
  const led = ledgerRef.value
  const tabNow = Object.fromEntries(tabValues.value.map(t => [t.id, t.chaos]))
  const nextLedger: Ledger = {
    points: withSpends(addPoint(led.points, { at: readAt, chaos: v.chaos, divine: divine.value, byCategory: { ...v.byCategory }, netChaos: diff?.netChaos ?? null, top: topChanges(diff), ...listedNow(id) }), gainsRef.value),
    diffs: diff ? keepDiff(led.diffs, diff) : led.diffs,
    tabChaos: { prev: led.tabChaos.last, last: tabNow }
  }
  // Zone lines up to this read first, so the window never shows the new
  // point with old zones.
  await readMarks(Date.now())
  ledgerRef.value = nextLedger
  const today = todayAt(next, nextLedger.points, v.chaos, readAt, inflationNow()).div
  const g = glanceAt(id, readAt, v.chaos, diff?.netChaos ?? null, today != null && divine.value ? today * divine.value : null, sinceDayOf(next, readAt))
  await hostRequest('doc-put', { collection: netWorthDocs(), key: glanceKey(id), value: g }).catch(() => {})
  await hostRequest('doc-put', { collection: netWorthDocs(), key: id, value: next }).catch(() => {})
  await hostRequest('doc-put', { collection: netWorthDocs(), key: ledgerKey(id), value: nextLedger }).catch(() => {})
  const nextBase = baselineOf(v)
  if (loadedFor === id) baseline.value = nextBase
  await hostRequest('doc-put', { collection: netWorthDocs(), key: baseKey, value: nextBase }).catch(() => {})
  await hostRequest('doc-put', { collection: netWorthDocs(), key: tabsKey, value: tabs }).catch(() => {})
  // A strategy run going: this read's changes join its tally (run-store.ts).
  // Its kit lines priced live take this read's prices.
  await recordRunRead(id, diff, nextLedger.points, divine.value, kitPrice(v.lines))
}

// The chart's Faustus band (pick A): what the unsold listings are worth now,
// as the dock card's total counts them (a sold one drops out).
function listedNow (id: string): { listed?: number } {
  const g = listedGlance.value
  if (!g || g.league !== id) return {}
  const kept = keptSales.value
  const listed = listedTotal(g, listedWorth.value, kept?.league === id ? kept.sales : [], divine.value, outIdsOf(lineOutDoc.value, id, 'listed'))
  return listed > 0 ? { listed } : {}
}

// The dock icon's number at a read (Ctrl+Space reads the saved one).

function glanceAt (id: string, at: number, chaos: number, netChaos: number | null, todayChaos: number | null, fromDay?: string | null): Glance {
  const rates = ratesAt(at)
  // Kept only after a break (yesterday is the plain "today").
  const todayFrom = fromDay && sinceLabel(fromDay, at).label !== 'today' ? { todayFrom: fromDay } : {}
  const g: Glance = { league: id, at, chaos, netChaos, divine: divine.value, perHourChaos: rates.today.perHour, rates: glanceRates(rates), todayChaos, selling: sellingNow(id), ...todayFrom }
  glance.value = g
  return g
}

// What Ctrl+Space lists as worth selling: the window's own list, a few rows.
// With no valuation (prices not loaded yet), the last saved list stays.
function sellingNow (id: string): GlanceSell[] | undefined {
  const v = valuation.value
  const kept = glance.value?.league === id ? glance.value.selling : undefined
  if (!v) return kept
  const byKey = new Map(v.lines.map(l => [l.key, l]))
  return worthSelling(v.lines, sellMinChaos(divine.value)).slice(0, 8).map(x => {
    const l = byKey.get(x.key)
    const tip = l?.tipName && l.tipName !== x.name ? { tip: l.tipName } : {}
    return { name: x.name, count: x.count, chaos: x.chaos, d1: x.d1, d7: x.d7, lostChaos: x.lostChaos, ...tip }
  })
}

// New prices, a new stash, or your own price or leave out on an item: the
// saved list follows now instead of at the next read.
watch([valuation, divine], () => {
  const last = glance.value
  if (!last || last.league !== loadedFor || !valuation.value) return
  const selling = sellingNow(last.league)
  if (JSON.stringify(selling) === JSON.stringify(last.selling)) return
  const saved = { ...last, selling }
  glance.value = saved
  hostRequest('doc-put', { collection: netWorthDocs(), key: glanceKey(last.league), value: saved }).catch(() => {})
})

// The Per hour choice changed (shared/rate-time.ts): the saved dock number
// and Ctrl+Space's answer follow now instead of at the next read.
watch([rateTime, inflationNow], ([, inf], [, wasInf]) => {
  const last = glance.value
  if (!last || last.league !== loadedFor) return
  // The Loot / + Inflation switch moves the saved today too, worked out at that read.
  const t = inf !== wasInf ? todayAt(history.value, ledgerRef.value.points, last.chaos, last.at, inf).div : null
  const todayChaos = t != null && divine.value ? t * divine.value : last.todayChaos ?? null
  const saved = glanceAt(last.league, last.at, last.chaos, last.netChaos, todayChaos, last.todayFrom)
  hostRequest('doc-put', { collection: netWorthDocs(), key: glanceKey(last.league), value: saved }).catch(() => {})
})

// The points' purchase fields from the gains, worked out in time order
// (spend.ts): a flip moves the refreshes after it too.
function withSpends (points: LedgerPoint[], gains: StashGain[]): LedgerPoint[] {
  const share = resolveSpends(gains)
  return points.map(p => {
    const r = share.get(p.at)
    // Older than the oldest gain kept: left as it was.
    if (!r) return p
    const c = Math.round(r.counted * 10) / 10
    const counted = p.netChaos != null && c !== p.netChaos ? c : undefined
    const spent = r.spent ? Math.round(r.spent * 10) / 10 : undefined
    if (p.counted === counted && p.spent === spent) return p
    const next = { ...p }
    delete next.counted
    delete next.spent
    if (counted != null) next.counted = counted
    if (spent != null) next.spent = spent
    return next
  })
}

// Your call on a refresh (null: back to the guess), and with 'spend' how much
// you spent (chaos; left out: the whole drop, or its currency part). Saves the
// gain and the chart point, so profit per hour, the session and the session
// story follow.
export function setSpendMark (at: number, mark: SpendMark | null, amountChaos?: number) {
  const id = loadedFor
  if (!id) return
  queue(async () => {
    if (loadedFor !== id) return
    const gains = await stashGainsStrict(id).catch(() => null)
    if (!gains) { toast("Couldn't read your saved refreshes. Try again"); return }
    const i = gains.findIndex(g => g.at === at)
    if (i < 0) return
    const g: StashGain = { ...gains[i], mark: mark ?? undefined }
    if (!mark) delete g.mark
    if (mark === 'spend' && amountChaos != null && Number.isFinite(amountChaos) && amountChaos >= 0) g.markChaos = amountChaos
    else delete g.markChaos
    const nextGains = gains.map((x, j) => j === i ? g : x)
    try {
      await hostRequest('doc-put', { collection: netWorthDocs(), key: gainsKey(id), value: nextGains })
    } catch {
      toast("Couldn't save that. Try again")
      return
    }
    gainsRef.value = nextGains
    const led = ledgerRef.value
    const nextLedger = { ...led, points: withSpends(led.points, nextGains) }
    ledgerRef.value = nextLedger
    await hostRequest('doc-put', { collection: netWorthDocs(), key: ledgerKey(id), value: nextLedger }).catch(() => {})
    // The saved dock number follows, when this was the last read.
    const last = glance.value
    if (last && last.league === id) {
      const saved = glanceAt(id, last.at, last.chaos, last.netChaos, last.todayChaos ?? null, last.todayFrom)
      await hostRequest('doc-put', { collection: netWorthDocs(), key: glanceKey(id), value: saved }).catch(() => {})
    }
  })
}

function cleanPrefs (p: PricePrefs | null): PricePrefs {
  const prices: Record<string, number> = {}
  for (const [k, c] of Object.entries(p?.prices ?? {})) if (typeof c === 'number' && Number.isFinite(c) && c >= 0) prices[k] = c
  return { prices, ignored: Array.isArray(p?.ignored) ? p.ignored.filter(k => typeof k === 'string') : [], ...(p?.unidKeys ? { unidKeys: true as const } : {}), ...(Array.isArray(p?.kindsLeft) ? { kindsLeft: p.kindsLeft.filter(k => typeof k === 'string') } : {}) }
}

// Prices and ignores typed on an unidentified unique's old key move to its
// own (valuation.ts unidPrefs), once, when the stash and your prices are in,
// and those for a unique priced by a mod to the kinds you hold (kindPrefs).
function moveOldPrefs (id: string) {
  const tabs = stash.value?.tabs
  if (prefsFor !== id || loadedFor !== id || !tabs?.length) return
  const items = tabs.flatMap(t => t.items)
  const own = prefs.value.unidKeys ? prefs.value : unidPrefs(prefs.value, items, identifyUnid)
  const next = kindPrefs(own, items.map(i => stashItem(i, identifyUnid)))
  if (next !== prefs.value) savePrefs(next)
}

export const pricePrefs = computed(() => prefs.value)

// A failed read is tried again (before the next save or read).
async function retryPrefs (id: string) {
  if (prefsFor === id || loadedFor !== id) return
  const own = await (hostRequest('doc-get-strict', { collection: netWorthDocs(), key: prefsKey(id) }) as Promise<PricePrefs | null>).catch(() => undefined)
  if (own === undefined || loadedFor !== id) return
  prefs.value = cleanPrefs(own)
  prefsFor = id
  moveOldPrefs(id)
}

// false: not loaded (yet), nothing changed.
function savePrefs (next: PricePrefs): boolean {
  const id = prefsFor
  if (!id || id !== loadedFor) {
    if (loadedFor) { const l = loadedFor; queue(() => retryPrefs(l)) }
    return false
  }
  const before = prefs.value
  prefs.value = next
  queue(async () => {
    try {
      await hostRequest('doc-put', { collection: netWorthDocs(), key: prefsKey(id), value: next })
    } catch {
      // Not saved: put it back, unless something else changed it since.
      if (prefs.value === next && prefsFor === id) prefs.value = before
      toast("Couldn't save that. Try again")
    }
  })
  return true
}

// Your price for one (chaos), or null for poe.ninja's again.
export function setMyPrice (key: string, chaos: number | null): boolean {
  const prices = Object.fromEntries(Object.entries(prefs.value.prices).filter(([k]) => k !== key))
  if (chaos != null && Number.isFinite(chaos) && chaos >= 0) prices[key] = chaos
  return savePrefs({ ...prefs.value, prices })
}

export function setIgnored (key: string, on: boolean): boolean {
  const rest = prefs.value.ignored.filter(k => k !== key)
  return savePrefs({ ...prefs.value, ignored: on ? [...rest, key] : rest })
}

function queue (fn: () => Promise<void>) {
  busy = busy.then(fn).catch((e) => { console.warn('[net-worth]', e) })
  return busy
}

// Called by the widget with every status from main.
export function onStatus (s: ReaderStatus) {
  status.value = s
  const id = league.value
  // A status for another league (switched mid-read) isn't this league's read.
  if (!id || s.league !== id || s.running || s.lastReadAt == null) return
  const readAt = s.lastReadAt
  queue(async () => {
    await loadLeague(id)
    await retryPrefs(id)
    if (!pricesReady.value) ninja.queuePricesFetch()
    try { await countRead(id, readAt) } finally { markReadSeen(readAt) }
  })
}

export function setLeague (id: string | null) {
  league.value = id
  if (id) queue(async () => { await loadLeague(id) })
}

// Prices arriving after a read count that read.
watch(pricesReady, (ready) => {
  if (ready && status.value) onStatus(status.value)
})

export function wantPrices () {
  ninja.queuePricesFetch()
}
