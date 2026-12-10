// League start mode in PoE 2 (PoE 1's ../league-start.ts, Guy's pick A,
// 2026-12-01): in a new league's first 3 days every currency, fragment and
// rune shows. Strictness isn't capped in PoE 2 (Guy's pick 1C, 2026-12-02):
// PoE 1 caps it because its steps follow poe.ninja's thin first-day prices,
// and NeverSink 2's steps don't use poe.ninja at all. It turns itself off at 3 days, or sooner once poe.ninja's currency prices have
// settled, or when you turn it off for the league.
//
// PoE 2 has no start date anywhere we read: its trade site's league list has
// none, and GGG's leagues API answers PoE 1's leagues only. So the start dates
// are a table here, one line per league (an "HC " league starts with its
// softcore one). A league not in the table never starts the mode.
//
// NeverSink's PoE 2 filter is the live one: it holds no prices, so "every
// currency shows" means its hidden currency steps (junk by last league's
// prices) are shown. Your own hidden steps stay hidden.
import { computed, ref, onUnmounted, watch } from 'vue'
import type { ComputedRef } from 'vue'
import { START_CAP, START_DAYS, START_SETTLED_MIN, START_SETTLED_MOVE } from '../league-start'
import type { LeagueStart } from '../league-start'
import type { FilterDoc } from '../parse'
import type { Vis2 } from './edits'
import { POE2_FIRST_LEAGUE, POE2_FIRST_LEAGUE_AT } from '@/web/price-check/trade/poe2-trade'
import type { PriceDays } from '@/web/background/poe2/price-days'

export { START_CAP, START_DAYS }
export type { LeagueStart }

// When each PoE 2 league opened (ms, UTC). Conquerors of Wraeclast is 1.0's
// league: 11 December 2026, 11 am Pacific (GGG's launch FAQ, pathofexile2.com/news/93).
export const POE2_LEAGUE_STARTS: Record<string, number> = {
  [POE2_FIRST_LEAGUE]: POE2_FIRST_LEAGUE_AT
}

export function poe2LeagueStart (league: string | null | undefined, table = POE2_LEAGUE_STARTS): number | null {
  if (!league) return null
  return table[league.replace(/^HC /, '')] ?? null
}

// poe.ninja's PoE 2 rows of these categories, in our own daily record (rowKey
// is `type|name|variant`).
const SETTLE_TYPES = ['Currency|', 'Fragments|']

// Settled: the middle move of every currency and fragment line priced on the
// last two recorded days is under 15%, over at least 30 lines. One recorded
// day (day one, or the app's first) is never settled.
export function daysSettled (d: PriceDays | null | undefined): boolean {
  if (!d || d.days.length < 2) return false
  const moves: number[] = []
  for (const [key, row] of Object.entries(d.prices)) {
    if (!SETTLE_TYPES.some(t => key.startsWith(t))) continue
    const now = row[row.length - 1]
    const was = row[row.length - 2]
    if (now == null || was == null || !(now > 0) || !(was > 0)) continue
    moves.push(Math.abs(now / was - 1))
  }
  if (moves.length < START_SETTLED_MIN) return false
  moves.sort((a, b) => a - b)
  return moves[Math.floor(moves.length / 2)] < START_SETTLED_MOVE
}

export interface LeagueStart2Input {
  league: string | null
  startedAt: number | null
  settled: boolean
  offIn?: string | null
  now?: number
}

export function leagueStartMode2 (x: LeagueStart2Input): LeagueStart | null {
  const now = x.now ?? Date.now()
  if (!x.league || x.startedAt == null) return null
  if (/^(Standard|Hardcore)$/.test(x.league)) return null
  if (x.offIn === x.league || x.settled) return null
  const until = x.startedAt + START_DAYS * 86400e3
  if (now < x.startedAt || now >= until) return null
  return { cap: START_CAP, until }
}

// NeverSink's groups that league start shows in full: currency of every kind
// (but gold), fragments, and runes and soul cores (PoE 2's Augments).
export function startShowsType (type: string): boolean {
  return /^(currency|fragments|sockets->general)(->|$)/.test(type)
}

const MINIMISE_TIERS = /^exhide$/

// Your visibility changes plus the steps league start shows: every hidden
// step of those groups at this strictness, unless you set it yourself.
export function startVis (source: FilterDoc, vis: Record<string, Vis2>, start: LeagueStart | null): Record<string, Vis2> {
  if (!start) return vis
  const out = { ...vis }
  for (const b of source.blocks) {
    if (!b.type || !b.tier || b.disabled || b.visibility !== 'Hide' || !startShowsType(b.type)) continue
    // NeverSink's catch-all under each group ("exhide", font 18 on no
    // background) is its minimise look, not a step: shown, it only put tiny
    // labels on screen. Every item it lists has a step of its own above.
    if (MINIMISE_TIERS.test(b.tier)) continue
    const key = `${b.type}|${b.tier}`
    if (!(key in vis)) out[key] = 'Show'
  }
  return out
}

// The mode as the PoE 2 widget uses it: the selected PoE 2 league, its start
// from the table, settled from our own price record (latched for the run).
export function useLeagueStart2 (league: () => string | null, offIn: () => string | null, days: (league: string) => PriceDays | null, pricesAt: () => number | null): ComputedRef<LeagueStart | null> {
  const clock = ref(Date.now())
  const timer = setInterval(() => { clock.value = Date.now() }, 10 * 60 * 1000)
  onUnmounted(() => { clearInterval(timer) })
  const settledIn = ref<string | null>(null)
  // A new price download is when the record grows a day.
  watch(() => [league(), pricesAt()] as const, ([l]) => {
    if (l && settledIn.value !== l && daysSettled(days(l))) settledIn.value = l
  }, { immediate: true })
  // The same object while nothing changes, so a clock tick rebuilds nothing.
  let last: LeagueStart | null = null
  return computed(() => {
    const l = league()
    const next = leagueStartMode2({ league: l, startedAt: poe2LeagueStart(l), settled: !!l && settledIn.value === l, offIn: offIn(), now: clock.value })
    if (next && last && next.cap === last.cap && next.until === last.until) return last
    last = next
    return next
  })
}
