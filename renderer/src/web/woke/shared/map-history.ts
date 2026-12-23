// Session story's map history: one record per map run, saved one file per
// day (woke-docs/map-history). Session story writes it; Net worth's Runs and
// Ctrl+Space read it. Kept out of either tool so neither imports the other.
import { hostRequest } from './host'
import { localDay } from './numbers'
import { gameCollection } from '../game'

// Each game keeps its own nights and maps (PoE 1: the names they always had).
export const nightsCollection = () => gameCollection('session-story')

// Maps kept in one day's file (a lot more than a day of play).
export const MAX_MAPS = 1000

export interface MapRecord {
  // `${areaId}:${seed}`: one map instance.
  key: string
  name: string
  areaLevel: number
  enteredAt: number
  // When you last came out of it.
  leftAt: number
  mapMs: number
  deaths: number
  // Mechanics seen in the map: an NPC spoke ("Einhar", "Delirium"…), or you
  // stepped into a Mirage or a Starfall Crater.
  npcs: string[]
  char: string | null
  className: string | null
  // Character level when entering, and levels gained inside.
  charLevel: number | null
  levelsGained: number
  league?: string
}

// Newest first, one copy per map instance: going back into a map saved
// already (after a long break) adds to it. A visit that lies inside the time
// saved for it is one saved before (the log read again after a restart), and
// adds nothing: visits are saved in order, so a new one ends later.
export function keepMap (history: MapRecord[], rec: MapRecord): MapRecord[] {
  const old = history.find(m => m.key === rec.key)
  if (old && rec.enteredAt > old.enteredAt && rec.leftAt <= old.leftAt) return history
  const merged = !old || old.enteredAt === rec.enteredAt
    ? rec
    : {
        ...old,
        leftAt: Math.max(old.leftAt, rec.leftAt),
        mapMs: old.mapMs + rec.mapMs,
        deaths: old.deaths + rec.deaths,
        npcs: [...new Set([...old.npcs, ...rec.npcs])],
        levelsGained: old.levelsGained + rec.levelsGained
      }
  return [merged, ...history.filter(m => m.key !== rec.key)]
    .sort((a, b) => b.enteredAt - a.enteredAt)
    .slice(0, MAX_MAPS)
}

export function isMapRecord (v: unknown): v is MapRecord {
  const m = v as MapRecord
  return !!m && typeof m.key === 'string' && typeof m.enteredAt === 'number' && typeof m.mapMs === 'number' && Array.isArray(m.npcs)
}

// One small file per day of maps (map-history/2026-11-20.json): saving a map
// rewrites only its day. Memory holds only the last RECENT maps, also kept in
// their own small file, for the chip's average, Ctrl+Space and where the log
// replay starts.
export const mapsCollection = () => gameCollection('map-history')
export function dayKey (ms: number): string { return localDay(ms) }
// The day keys of the last `n` calendar days, newest first. Stepped by the
// calendar, not by 24 hours: a 25-hour day (clocks back) gave the same day
// twice, and a 23-hour one skipped a day.
export function lastDays (now: number, n: number): string[] {
  const d = new Date(now)
  const out: string[] = []
  for (let i = 0; i < n; i++) {
    out.push(dayKey(d.getTime()))
    d.setDate(d.getDate() - 1)
  }
  return out
}
// The last few maps, in Session story's own collection (nightsCollection).
export const RECENT_MAPS_KEY = 'recent-maps'

export async function readMapDay (key: string, strict = false, collection = mapsCollection()): Promise<MapRecord[]> {
  const saved = await (hostRequest(strict ? 'doc-get-strict' : 'doc-get', { collection, key }) as Promise<unknown>)
  return Array.isArray(saved) ? saved.filter(isMapRecord) : []
}

// Every saved day, for the history tab (read when it opens, never kept).
export async function readAllMaps (): Promise<MapRecord[]> {
  const days = await (hostRequest('doc-list', { collection: mapsCollection() }) as Promise<unknown[]>)
  return days.flatMap(d => Array.isArray(d) ? d.filter(isMapRecord) : []).sort((a, b) => b.enteredAt - a.enteredAt)
}
