// PoE 1's sizes for the Market map: the price download has none, so while the
// Map tab is open it reads poe.ninja's exchange overviews (chaos traded a day)
// for the traded map, and its unique pages (listings × price) for the uniques
// map. PoE 2's prices carry both already (background/poe2/ninja.ts), so
// nothing is asked there.
import { Host } from '@/web/background/IPC'
import { ninjaAnswered, ninjaPausedFor, ninjaTooMany, overviewUrl, resetNinjaPause } from '../shared/ninja-overview'
import { exchangeVolumes, listedValues } from './market-map'

// The stackable kinds poe.ninja reads off the in-game exchange. 3.30 replaced
// Scarabs with Threads: the Scarab page is empty in a 3.30 league, so it is
// asked only for the permanent leagues, which keep theirs.
export const EXCHANGE_TYPES = ['Currency', 'Fragment', 'Thread', 'Astrolabe', 'Essence', 'Fossil', 'Resonator', 'Oil', 'DeliriumOrb', 'Omen', 'DivinationCard', 'Tattoo', 'Runegraft', 'AllflameEmber', 'Artifact']
// poe.ninja's PoE 1 unique pages (relics are other uniques' copies: left out).
export const UNIQUE_TYPES = ['UniqueWeapon', 'UniqueArmour', 'UniqueAccessory', 'UniqueFlask', 'UniqueJewel', 'UniqueMap', 'UniqueTincture']

// A full read is good for 20 minutes; one with gaps is tried again sooner.
export const FULL_MAX_AGE_MS = 20 * 60 * 1000
export const PARTIAL_MAX_AGE_MS = 2 * 60 * 1000

export type Volumes = Map<string, { byName: Map<string, number> }>

export interface VolumeRead {
  volumes: Volumes
  // Categories that didn't load and are asked again (an error, or skipped after a 429).
  failed: string[]
  // Categories that failed twice: not asked again until a Retry click.
  dropped: string[]
  // Failures so far per category (429s don't count).
  fails: Map<string, number>
  // poe.ninja asked us to slow down: nothing more is asked before `retryAt`.
  limited: boolean
  // When the last full read was (a retry of the gaps keeps it).
  ts: number
  // When asking again is worth it.
  retryAt: number
}

// A category that failed this many times (not 429s) isn't asked again.
export const MAX_FAILS = 2

type Get = (url: string) => Promise<Response>
export interface Source {
  types: string[]
  // The categories for one league, when they differ by league.
  typesFor?: (league: string) => string[]
  url: (league: string, type: string) => string
  // A method, so readers of their own reply shape fit.
  read (reply: object): Map<string, number> | null
}

const PERMANENT_LEAGUES = new Set(['Standard', 'Hardcore'])
export const TRADED: Source = {
  types: EXCHANGE_TYPES,
  typesFor: league => PERMANENT_LEAGUES.has(league) ? [...EXCHANGE_TYPES, 'Scarab'] : EXCHANGE_TYPES,
  url: (league, type) => overviewUrl('exchange', league, type),
  read: exchangeVolumes
}
export const LISTED: Source = {
  types: UNIQUE_TYPES,
  url: (league, type) => overviewUrl('stash', league, type),
  read: listedValues
}

const cache = new Map<Source, { league: string, read: Promise<VolumeRead> }>()

// The sizes for a league: the cached read while it is fresh. Once a partial
// read's wait is over only its failed categories are asked again, merged into
// it; a complete one is read again after 20 minutes. `force` (a Retry click)
// reads everything again, but never inside a 429's wait.
export function loadVolumes (league: string, opts: { now?: number, get?: Get, force?: boolean, source?: Source } = {}): Promise<VolumeRead> {
  const source = opts.source ?? TRADED
  const now = opts.now ?? Date.now()
  const get = opts.get ?? (url => Host.proxy(url))
  const had = cache.get(source)
  if (had && had.league === league) {
    return had.read.then(r => {
      if (cache.get(source) !== had) return cache.get(source)?.read ?? r
      if (now < r.retryAt && (r.limited || !opts.force)) return r
      const gaps = !opts.force && now - r.ts < FULL_MAX_AGE_MS && r.failed.length ? r : undefined
      return store(source, league, readVolumes(league, now, get, source, gaps))
    })
  }
  return store(source, league, readVolumes(league, now, get, source))
}

function store (source: Source, league: string, read: Promise<VolumeRead>): Promise<VolumeRead> {
  cache.set(source, { league, read })
  return read
}

// One category at a time; a 429 stops the rest, which count as failed. Inside
// a 429's wait (shared with every poe.ninja reader) nothing is asked at all. A
// 404 means poe.ninja has no such category for the league: left out, not
// failed. With `prev`, only its failed categories are asked, and the answers
// merged into it.
export async function readVolumes (league: string, now: number, get: Get, source: Source = TRADED, prev?: VolumeRead): Promise<VolumeRead> {
  const volumes: Volumes = new Map(prev?.volumes)
  const fails = new Map(prev?.fails)
  const failed: string[] = []
  const dropped: string[] = [...(prev?.dropped ?? [])]
  const fail = (type: string) => {
    const n = (fails.get(type) ?? 0) + 1
    fails.set(type, n)
    if (n >= MAX_FAILS) dropped.push(type)
    else failed.push(type)
  }
  // The time now: a read asks its categories one after another, which can take minutes.
  const started = Date.now()
  const at = () => now + Date.now() - started
  let limited = false
  for (const type of prev ? prev.failed : (source.typesFor?.(league) ?? source.types)) {
    limited ||= ninjaPausedFor(at()) > 0
    if (limited) { failed.push(type); continue }
    try {
      const res = await get(source.url(league, type))
      if (res.status === 429) {
        limited = true
        failed.push(type)
        ninjaTooMany(at())
        continue
      }
      if (res.status === 404) { fails.delete(type); continue }
      if (!res.ok) { fail(type); continue }
      const byName = source.read(await res.json())
      if (byName == null) { fail(type); continue }
      fails.delete(type)
      if (byName.size) volumes.set(type, { byName })
    } catch {
      fail(type)
    }
  }
  if (!limited) ninjaAnswered(at())
  const ts = prev?.ts ?? now
  const retryAt = limited ? at() + ninjaPausedFor(at()) : failed.length ? now + PARTIAL_MAX_AGE_MS : ts + FULL_MAX_AGE_MS
  return { volumes, failed, dropped, fails, limited, ts, retryAt }
}

// Tests: forget the reads and the pause.
export function resetVolumeCache (): void {
  cache.clear()
  resetNinjaPause()
}

// The Map tab's reading: one read at a time, and while a read has gaps one
// timer that asks again once its wait is over. Nothing is asked, and no timer
// runs, unless `active()` (the window open, shown and the overlay in front);
// after `stop()` (the tab gone) a read still on its way is dropped.
export interface VolumeReader {
  refresh (force?: boolean): Promise<void>
  stop (): void
}

export function createVolumeReader (opts: {
  active: () => boolean
  league: () => string | null | undefined
  source: () => Source
  onRead: (read: VolumeRead) => void
  load?: typeof loadVolumes
  now?: () => number
}): VolumeReader {
  const load = opts.load ?? loadVolumes
  const now = opts.now ?? Date.now
  let seq = 0
  let stopped = false
  let timer: ReturnType<typeof setTimeout> | null = null
  const clear = () => {
    if (timer) clearTimeout(timer)
    timer = null
  }
  async function refresh (force = false) {
    const mine = ++seq
    clear()
    const league = opts.league()
    if (stopped || !league || !opts.active()) return
    const got = await load(league, { force, source: opts.source() })
    if (stopped || mine !== seq) return
    opts.onRead(got)
    if (got.failed.length && opts.active()) {
      timer = setTimeout(() => { refresh().catch(() => {}) }, Math.max(5000, got.retryAt - now()))
    }
  }
  return {
    refresh,
    stop () {
      stopped = true
      seq++
      clear()
    }
  }
}
