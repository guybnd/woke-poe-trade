// League start mode (Guy's pick A on the NeverSink gap page, 2026-12-01,
// WOKEPOET-860): in a new league's first 3 days poe.ninja's prices are thin
// and jump around, so the Loot tab shows every currency and fragment (at
// least Small) and Strictness goes no stricter than Semi-strict. It turns
// itself off at 3 days, or sooner once poe.ninja's currency prices have
// settled, or when you turn it off for the league. PoE 1 only: PoE 2's loot
// filter is its own tool (loot-filter/poe2).
import type { PriceItem } from '../market/types'

export const START_DAYS = 3
// Semi-strict (strictness.ts LEVEL_NAMES).
export const START_CAP = 2
// Settled: the typical currency price moved less than this since yesterday,
// over at least START_SETTLED_MIN lines poe.ninja had a price for yesterday.
export const START_SETTLED_MOVE = 0.15
export const START_SETTLED_MIN = 30

export interface LeagueStart {
  // The strictest level allowed while it's on.
  cap: number
  // When it ends at the latest (ms).
  until: number
}

// Has poe.ninja's currency settled? The middle day-on-day move of every
// currency and fragment line with a price yesterday. Day one has no
// yesterday, so it never counts as settled.
export function pricesSettled (items: readonly PriceItem[]): boolean {
  const moves: number[] = []
  for (const i of items) {
    if ((i.type !== 'Currency' && i.type !== 'Fragment') || i.day1 || !(i.chaos > 0) || !(i.d1 != null && i.d1 > 0)) continue
    moves.push(Math.abs(i.chaos / i.d1 - 1))
  }
  if (moves.length < START_SETTLED_MIN) return false
  moves.sort((a, b) => a - b)
  return moves[Math.floor(moves.length / 2)] < START_SETTLED_MOVE
}

export interface LeagueStartInput {
  game: 'poe1' | 'poe2'
  league: string | null
  // GGG's start date for the league (leagues list), or null.
  startedAt: number | null
  // The live poe.ninja lines for that league (none yet: not settled).
  items: readonly PriceItem[]
  // The league you turned it off in, if any.
  offIn?: string | null
  // The league poe.ninja's prices already settled in (kept, so it stays off).
  settledIn?: string | null
  now?: number
}

// The mode in force now, or null.
export function leagueStartMode (x: LeagueStartInput): LeagueStart | null {
  const now = x.now ?? Date.now()
  if (x.game !== 'poe1' || !x.league || x.startedAt == null) return null
  // Standard and other permanent leagues have no start worth treating.
  if (/^(Standard|Hardcore)$/.test(x.league)) return null
  if (x.offIn === x.league || x.settledIn === x.league) return null
  const until = x.startedAt + START_DAYS * 86400e3
  if (now < x.startedAt || now >= until) return null
  if (pricesSettled(x.items)) return null
  return { cap: START_CAP, until }
}

// Days left, rounded up (the chip's "2d").
export function startDaysLeft (s: LeagueStart, now = Date.now()): number {
  return Math.max(1, Math.ceil((s.until - now) / 86400e3))
}
