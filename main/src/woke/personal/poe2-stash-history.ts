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
  // The exalt's then, for price moves read in exalts.
  exalt?: number
  // Value by kind (Currency, Runes...), in chaos, for the chart's By kind.
  byKind: Record<string, number>
  // Count by item, kept on the newest points only (Since last sync).
  counts?: Record<string, number>
  // Beside the counts: each item's price then (chaos), the ones at your own
  // price, and the ones you left out.
  units?: Record<string, number>
  own?: string[]
  out?: string[]
  // The left-out categories, or null while the stash wasn't read once yet.
  scope?: string | null
  // Since the sync before: what came in less what went out, and what was held
  // through it at its prices then and now; null: the two can't be compared.
  // Points from before these were kept lack them.
  gain?: number | null
  held?: { was: number, now: number } | null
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
// Item lines a point keeps: one cut off would read as gained by the next sync.
export const MAX_LINES = 20_000

const num = (v: unknown): v is number => typeof v === 'number' && Number.isFinite(v)

function cleanRecord (v: unknown, max = MAX_LINES): Record<string, number> | null {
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

function cleanKeys (v: unknown): string[] | null {
  return Array.isArray(v) ? v.filter((k): k is string => typeof k === 'string' && k.length <= 300).slice(0, MAX_LINES) : null
}

// A point from the overlay, checked; null when it isn't one.
export function cleanPoint (v: unknown): Poe2HistoryPoint | null {
  if (!v || typeof v !== 'object') return null
  const p = v as Record<string, unknown>
  if (!num(p.at) || p.at <= 0 || !num(p.chaos) || p.chaos < 0) return null
  const byKind = cleanRecord(p.byKind, 64) ?? {}
  const counts = cleanRecord(p.counts)
  const divine = num(p.divine) && p.divine > 0 ? { divine: p.divine } : {}
  const exalt = num(p.exalt) && p.exalt > 0 ? { exalt: p.exalt } : {}
  const held = p.held as { was?: unknown, now?: unknown } | null | undefined
  const units = cleanRecord(p.units)
  const own = cleanKeys(p.own)
  const out = cleanKeys(p.out)
  return {
    at: p.at,
    chaos: p.chaos,
    ...divine,
    ...exalt,
    byKind,
    ...(counts ? { counts } : {}),
    ...(units ? { units } : {}),
    ...(own ? { own } : {}),
    ...(out ? { out } : {}),
    ...(p.scope === null || (typeof p.scope === 'string' && p.scope.length <= 300) ? { scope: p.scope } : {}),
    ...(p.gain === null || num(p.gain) ? { gain: p.gain } : {}),
    ...(held === null ? { held } : num(held?.was) && num(held?.now) ? { held: { was: held.was, now: held.now } } : {})
  }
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
      const { counts: _, units: _u, own: _o, out: _l, ...rest } = x
      return rest
    })
  }
}
