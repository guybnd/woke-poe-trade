// PoE 2 stash sync's history (Net worth's chart, Per hour and Since last
// sync): one point per sync, its value as the overlay priced it then. The
// overlay sends the point (main can't price); main keeps it next to the
// stash file, as <league>.history.json. Pure but for the file calls.

export interface Poe2HistoryPoint {
  // The sync's end (the stash file's readAt): one point per sync.
  at: number
  chaos: number
  // The divine rate then (chaos per divine), so the chart keeps that day's divines.
  divine?: number
  // Value by kind (Currency, Runes...), in chaos, for the chart's By kind.
  byKind: Record<string, number>
  // Count by item, kept on the newest points only (Since last sync).
  counts?: Record<string, number>
}

export interface Poe2History {
  version: 1
  league: string
  points: Poe2HistoryPoint[]
}

// About two months of hourly syncs.
export const MAX_POINTS = 1500
// Item counts stay on this many of the newest points.
export const COUNTS_KEPT = 2

const num = (v: unknown): v is number => typeof v === 'number' && Number.isFinite(v)

function cleanRecord (v: unknown, max = 5000): Record<string, number> | null {
  if (!v || typeof v !== 'object' || Array.isArray(v)) return null
  const out: Record<string, number> = {}
  let n = 0
  for (const [k, x] of Object.entries(v as Record<string, unknown>)) {
    if (!num(x) || k.length > 300) continue
    out[k] = x
    if (++n >= max) break
  }
  return out
}

// A point from the overlay, checked; null when it isn't one.
export function cleanPoint (v: unknown): Poe2HistoryPoint | null {
  if (!v || typeof v !== 'object') return null
  const p = v as Record<string, unknown>
  if (!num(p.at) || p.at <= 0 || !num(p.chaos) || p.chaos < 0) return null
  const byKind = cleanRecord(p.byKind, 64) ?? {}
  const counts = cleanRecord(p.counts)
  const divine = num(p.divine) && p.divine > 0 ? { divine: p.divine } : {}
  return { at: p.at, chaos: p.chaos, ...divine, byKind, ...(counts ? { counts } : {}) }
}

export const emptyHistory = (league: string): Poe2History => ({ version: 1, league, points: [] })

export function readHistory (raw: unknown, league: string): Poe2History {
  const h = raw as Partial<Poe2History> | null
  if (!h || h.version !== 1 || !Array.isArray(h.points)) return emptyHistory(league)
  const points = h.points.map(cleanPoint).filter((p): p is Poe2HistoryPoint => p != null).sort((a, b) => a.at - b.at)
  return { version: 1, league, points }
}

// Adds (or replaces, same sync) a point, oldest first; older points lose
// their item counts, and the oldest go past MAX_POINTS.
export function addPoint (h: Poe2History, p: Poe2HistoryPoint): Poe2History {
  const points = h.points.filter(x => x.at !== p.at)
  points.push(p)
  points.sort((a, b) => a.at - b.at)
  const kept = points.slice(-MAX_POINTS)
  const cut = kept.length - COUNTS_KEPT
  return {
    ...h,
    points: kept.map((x, i) => {
      if (i >= cut || !x.counts) return x
      const { counts: _, ...rest } = x
      return rest
    })
  }
}
