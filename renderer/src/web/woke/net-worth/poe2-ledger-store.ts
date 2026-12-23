// PoE 2 Net worth (pick A): the synced tabs valued as PoE 1's window, the
// per-sync history main keeps (one point per sync, priced here when the
// overlay sees that sync), and Client.txt's play time for Per hour.
import { computed, shallowRef, watch } from 'vue'
import type { Ref } from 'vue'
import { Host } from '@/web/background/IPC'
import { usePoeninja } from '@/web/background/Prices'
import { hostRequest } from '../shared/host'
import { countsHub, countsOff } from '../shared/rate-time'
import { divineChaos, exaltRateRaw } from '../ui/small-unit'
import { rateTime } from '../shared/rate-time-now'
import { inflationShared } from './inflation'
import { countedShare, emptyMarks, feedMarks, marksFrom, marksUntil, playRates, trimMarks } from './play-time'
import type { PlayMarks, PlayRates, ReadPoint } from './play-time'
import { asSale, scopeOf } from './poe2-stash'
import type { Poe2StashItem } from './poe2-stash'
import { poe2Stash } from './poe2-stash-store'
import { ninjaWithGraph } from './sales-store'
import { gainToday, movePointsOf, pointOf, poe2Ledger, readPointsOf, seriesOf, sinceLastSync, splitFrom } from './poe2-ledger'
import type { Poe2HistoryPoint, Poe2Ledger } from './poe2-ledger'
import type { NetWorthWidget } from './widget'

const history = shallowRef<{ league: string, points: Poe2HistoryPoint[] } | null>(null)
let historyFor: string | null = null

const okPoints = (r: unknown): Poe2HistoryPoint[] | null =>
  r && typeof r === 'object' && Array.isArray((r as { points?: unknown }).points) ? (r as { points: Poe2HistoryPoint[] }).points : null

export async function loadPoe2History (league: string | null) {
  if (!league || !Host.isElectron) { history.value = null; historyFor = null; return }
  if (historyFor !== league) history.value = null
  historyFor = league
  const pts = okPoints(await hostRequest('poe2-stash-history', { league }, 15_000).catch(() => null))
  if (historyFor === league && pts) history.value = { league, points: pts }
}

async function addPoint (league: string, point: Poe2HistoryPoint) {
  const pts = okPoints(await hostRequest('poe2-stash-history', { league, point }, 15_000).catch(() => null))
  if (historyFor === league && pts) history.value = { league, points: pts }
}

// The marks of play (map, hideout, off) from Client.txt, as PoE 1 reads them
// (store.ts): from where the windows begin once, then only the new lines,
// at most every 2 minutes while the window is open. An earlier start (the
// history just loaded) reads again from there at once.
const marks = shallowRef<PlayMarks>(emptyMarks())
const marksFromLog = shallowRef(false)
let marksReadAt = 0
let readFrom: number | null = null
let marksPath: string | null = null
async function readMarks (now: number, readTimes: number[]) {
  if (!Host.isElectron) return
  const from = marksFrom(now, readTimes)
  let fresh = readFrom == null || marks.value.lastAt == null || from < readFrom
  if (!fresh && now - marksReadAt < 120_000) return
  marksReadAt = now
  let res: { path: string | null, lines: string[] }
  try {
    res = await hostRequest('game-log-range', { from: fresh ? from : Math.max(marks.value.lastAt!, from), to: now, sessions: true }, 30_000)
    // The app moved to another Client.txt: start over on it.
    if (!fresh && res.path && res.path !== marksPath) {
      fresh = true
      res = await hostRequest('game-log-range', { from, to: now, sessions: true }, 30_000)
    }
  } catch {
    marksReadAt = 0
    return
  }
  if (!res.path) { if (fresh) marksFromLog.value = false; return }
  marks.value = trimMarks(feedMarks(fresh ? emptyMarks(from) : marks.value, res.lines), from)
  readFrom = fresh ? from : Math.max(readFrom ?? from, from)
  marksPath = res.path
  marksFromLog.value = true
}

// Sale-shaped copies for the tooltip and poe.ninja lookups, made once per item.
const sales = new WeakMap<Poe2StashItem, ReturnType<typeof asSale>>()
export const saleOfItem = (i: Poe2StashItem) => { let s = sales.get(i); if (!s) { s = asSale(i); sales.set(i, s) } return s }

export function usePoe2Ledger (config: NetWorthWidget, league: Ref<string | null>, shown: Ref<boolean>) {
  const ninja = usePoeninja()
  const items = computed(() => poe2Stash.value?.items ?? [])
  const prefs = computed(() => ({
    mine: league.value ? config.poe2Prices?.[league.value] : undefined,
    ignored: league.value ? config.poe2Ignored?.[league.value] : undefined
  }))
  const ledger = computed<Poe2Ledger>(() => {
    // Read again once poe.ninja's prices are in.
    if (ninja.updatedAt.value === undefined) { /* tracked only */ }
    return poe2Ledger(items.value, i => ninjaWithGraph(saleOfItem(i)), prefs.value)
  })
  const rate = computed(() => ninja.xchgRate.value || null)

  watch([shown, league], ([yes, id]) => { if (yes) loadPoe2History(id).catch(() => {}) }, { immediate: true })

  // One point per sync, once its items are in and poe.ninja priced them.
  const pending = new Set<string>()
  watch([() => poe2Stash.value, history, () => ninja.updatedAt.value], () => {
    const r = poe2Stash.value
    const h = history.value
    if (!r || r.running || r.readAt == null || !r.items.length || ninja.updatedAt.value == null) return
    // The saved history couldn't be read (locked): asked again with each sync.
    if (!h && historyFor === r.league) loadPoe2History(r.league).catch(() => {})
    if (!h || h.league !== r.league || h.points.some(p => p.at === r.readAt)) return
    const key = `${r.league}|${r.readAt}`
    if (pending.has(key)) return
    pending.add(key)
    const point = pointOf(r.readAt, ledger.value, rate.value, scopeOf(r), exaltRateRaw.value)
    const before = h.points.filter(p => p.at < point.at).at(-1)
    if (before) {
      const split = splitFrom(before, point)
      point.gain = split?.gain ?? null
      point.held = split?.held ?? null
    }
    addPoint(r.league, point).finally(() => { pending.delete(key) })
  }, { immediate: true })

  const points = computed(() => history.value && history.value.league === league.value ? history.value.points : [])
  const series = computed(() => seriesOf(points.value, rate.value))
  const since = computed(() => sinceLastSync(points.value, ledger.value, poe2Stash.value?.readAt ?? null))

  // Chaos gained since the start of the day given (gainToday).
  const gainSince = (startOfDay: number) => {
    const r = poe2Stash.value
    return gainToday(points.value, pointOf(Date.now(), ledger.value, null, r ? scopeOf(r) : undefined), startOfDay)
  }

  // Per hour (pick A: PoE 1's box), over the syncs; Client.txt says what time counts.
  const clock = shallowRef(Date.now())
  const timer = setInterval(() => { clock.value = Date.now() }, 60_000)
  watch([shown, points, clock], ([yes]) => { if (yes) readMarks(Date.now(), points.value.map(p => p.at)).catch(() => {}) }, { immediate: true })
  const ratesOf = (gains: readonly ReadPoint[]): PlayRates => {
    const time = rateTime()
    const at = Math.max(clock.value, gains[gains.length - 1]?.at ?? 0)
    return playRates(gains, marksUntil(marks.value, at), at, marksFromLog.value, countsHub(time), marks.value.maps, countsOff(time))
  }
  const rates = computed<PlayRates>(() => ratesOf(readPointsOf(points.value)))
  // The same windows for price moves (each window's chaos), in the unit given.
  // A move counts for the share of its stretch whose time counts, as PoE 1's.
  function movesIn (unit: 'div' | 'ex' | 'chaos'): PlayRates {
    const raw = movePointsOf(points.value, unit, (unit === 'div' ? rate.value ?? divineChaos.value : exaltRateRaw.value) ?? null)
    const known = new Map(raw.flatMap(p => p.netChaos == null ? [] : [[p.at, p.netChaos] as const]))
    const at = Math.max(clock.value, raw[raw.length - 1]?.at ?? 0)
    const shared = inflationShared(known, raw, countedShare(marksUntil(marks.value, at), marksFromLog.value, rateTime()))
    return ratesOf(raw.map(p => ({ at: p.at, netChaos: shared.get(p.at) ?? null })))
  }

  function setPrice (key: string, chaos: number | null) {
    const id = league.value
    if (!id) return
    const all = { ...config.poe2Prices }
    const mine = Object.fromEntries(Object.entries(all[id] ?? {}).filter(([k]) => k !== key))
    if (chaos != null) mine[key] = chaos
    all[id] = mine
    config.poe2Prices = all
  }
  function setIgnored (key: string, on: boolean) {
    const id = league.value
    if (!id) return
    const all = { ...config.poe2Ignored }
    const now = (all[id] ?? []).filter(k => k !== key)
    all[id] = on ? [...now, key] : now
    config.poe2Ignored = all
  }

  return { ledger, points, series, since, gainSince, rates, movesIn, marksFromLog, setPrice, setIgnored, stop: () => clearInterval(timer) }
}
