// PoE 1's sizes for the Market map: the price download has none, so while the
// Map tab is open it reads poe.ninja's exchange overviews (chaos traded a day)
// for the traded map, and its unique pages (listings × price) for the uniques
// map. PoE 2's prices carry both already (background/poe2/ninja.ts), so
// nothing is asked there.
import { Host } from '@/web/background/IPC'
import { exchangeVolumes, listedValues } from './market-map'

// The stackable kinds poe.ninja reads off the in-game exchange.
export const EXCHANGE_TYPES = ['Currency', 'Fragment', 'Scarab', 'Essence', 'Fossil', 'Resonator', 'Oil', 'DeliriumOrb', 'Omen', 'DivinationCard', 'Tattoo', 'Runegraft', 'AllflameEmber', 'Artifact']
// poe.ninja's PoE 1 unique pages (relics are other uniques' copies: left out).
export const UNIQUE_TYPES = ['UniqueWeapon', 'UniqueArmour', 'UniqueAccessory', 'UniqueFlask', 'UniqueJewel', 'UniqueMap', 'UniqueTincture']

// A full read is good for 20 minutes; one with gaps is tried again sooner.
export const FULL_MAX_AGE_MS = 20 * 60 * 1000
export const PARTIAL_MAX_AGE_MS = 2 * 60 * 1000
// After poe.ninja says "too many requests": wait, doubling each time it says so
// again. One wait for both maps: it is the same site.
export const BACKOFF_START_MS = 60 * 1000
export const BACKOFF_MAX_MS = 20 * 60 * 1000

export type Volumes = Map<string, { byName: Map<string, number> }>

export interface VolumeRead {
  volumes: Volumes
  // Categories that didn't load (an error, or skipped after a 429).
  failed: string[]
  // poe.ninja asked us to slow down: nothing more is asked before `retryAt`.
  limited: boolean
  ts: number
  // When asking again is worth it.
  retryAt: number
}

type Get = (url: string) => Promise<Response>
interface Source {
  types: string[]
  url: (q: string, type: string) => string
  // A method, so readers of their own reply shape fit.
  read (reply: object): Map<string, number> | null
}

export const TRADED: Source = {
  types: EXCHANGE_TYPES,
  url: (q, type) => `poe.ninja/poe1/api/economy/exchange/current/overview?league=${q}&type=${type}`,
  read: exchangeVolumes
}
export const LISTED: Source = {
  types: UNIQUE_TYPES,
  url: (q, type) => `poe.ninja/poe1/api/economy/stash/current/item/overview?league=${q}&type=${type}`,
  read: listedValues
}

const cache = new Map<Source, { league: string, read: Promise<VolumeRead> }>()
let backoff = 0
let backoffUntil = 0

// The sizes for a league: the cached read while it is fresh, else a new one.
// `force` (a Retry click) skips a fresh-enough read, but never a 429's wait.
export function loadVolumes (league: string, opts: { now?: number, get?: Get, force?: boolean, source?: Source } = {}): Promise<VolumeRead> {
  const source = opts.source ?? TRADED
  const now = opts.now ?? Date.now()
  const get = opts.get ?? (url => Host.proxy(url))
  const had = cache.get(source)
  if (had && had.league === league) {
    return had.read.then(r => {
      if (cache.get(source) !== had) return cache.get(source)?.read ?? r
      const wait = r.limited || !opts.force
      return wait && now < r.retryAt ? r : fresh(source, league, now, get)
    })
  }
  return fresh(source, league, now, get)
}

function fresh (source: Source, league: string, now: number, get: Get): Promise<VolumeRead> {
  const read = readVolumes(league, now, get, source)
  cache.set(source, { league, read })
  return read
}

// One category at a time; a 429 stops the rest, which count as failed. Inside
// the other map's 429 wait nothing is asked at all.
export async function readVolumes (league: string, now: number, get: Get, source: Source = TRADED): Promise<VolumeRead> {
  const q = encodeURIComponent(league)
  const volumes: Volumes = new Map()
  const failed: string[] = []
  let limited = now < backoffUntil
  for (const type of source.types) {
    if (limited) { failed.push(type); continue }
    try {
      const res = await get(source.url(q, type))
      if (res.status === 429) {
        limited = true
        failed.push(type)
        backoff = Math.min(BACKOFF_MAX_MS, backoff ? backoff * 2 : BACKOFF_START_MS)
        backoffUntil = now + backoff
        continue
      }
      if (!res.ok) { failed.push(type); continue }
      const byName = source.read(await res.json())
      if (byName == null) failed.push(type)
      else if (byName.size) volumes.set(type, { byName })
    } catch {
      failed.push(type)
    }
  }
  if (!limited) backoff = 0
  const retryAt = limited ? backoffUntil : now + (failed.length ? PARTIAL_MAX_AGE_MS : FULL_MAX_AGE_MS)
  return { volumes, failed, limited, ts: now, retryAt }
}

// Tests: forget the reads and the backoff.
export function resetVolumeCache (): void {
  cache.clear()
  backoff = 0
  backoffUntil = 0
}
