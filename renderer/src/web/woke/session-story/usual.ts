// Your usual time for a map, for Map history's pace. Kept out of map-log.ts so
// it loads with the Sessions window, not at startup.
import { usualMapMs } from './map-log'
import { isSkippedArea } from '../shared/skip-areas'
import type { MapRecord } from './map-log'

const HOUR_MS = 3_600_000

// The mean time of the same map's runs in the hour before this one, else of
// your last maps (null with too few). `recent`: saved maps, newest first.
// Quick looks in (under 30 s) don't count.
export function usualFor (rec: MapRecord, recent: readonly MapRecord[]): number | null {
  // Vaults saved before they were skipped don't count either.
  const others = recent.filter(m => m.key !== rec.key && m.mapMs > 30_000 && m.enteredAt < rec.enteredAt && !isSkippedArea(m.name))
  const same = others.filter(m => m.name === rec.name && rec.enteredAt - m.enteredAt <= HOUR_MS)
  return same.length ? same.reduce((s, m) => s + m.mapMs, 0) / same.length : usualMapMs(others)
}
