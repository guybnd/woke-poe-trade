// When each PoE 2 league opened (ms, UTC). PoE 2 has no start date anywhere
// we read (its trade site's league list has none, GGG's leagues API answers
// PoE 1's leagues only), so they're a table here. Conquerors of Wraeclast is
// 1.0's league: 11 December 2026, 11 am Pacific (GGG's launch FAQ,
// pathofexile2.com/news/93). Kept apart from the loot filter so the price
// download (poe2/ninja.ts) can read it.
import { POE2_FIRST_LEAGUE, POE2_FIRST_LEAGUE_AT } from '@/web/price-check/trade/poe2-trade'
import type { LeagueDates } from '@/web/woke/shared/poe1-leagues'

export const POE2_LEAGUE_STARTS: Record<string, number> = {
  [POE2_FIRST_LEAGUE]: POE2_FIRST_LEAGUE_AT
}

// The PoE 2 leagues poe.ninja keeps an economy for, oldest first: its
// index-state's oldEconomyLeagues (2026-12-12) and the one running now. For
// "same day, last league" on the price chart (price-insight/last-league.ts).
// Runes of Aldur (0.5.0) and the Forbidden Rites event (0.5.5) both opened at
// 1 pm Pacific (20:00 UTC), on 29 May and 4 September 2026; poe.ninja's first
// day for each matches. Add each new league here.
export const POE2_LEAGUES: readonly LeagueDates[] = [
  { name: 'Runes of Aldur', start: Date.UTC(2026, 4, 29, 20) },
  { name: 'Forbidden Rites', start: Date.UTC(2026, 8, 4, 20) },
  { name: POE2_FIRST_LEAGUE, start: POE2_FIRST_LEAGUE_AT }
]

// An "HC " league starts with its softcore one.
export function poe2LeagueStart (league: string | null | undefined, table = POE2_LEAGUE_STARTS): number | null {
  if (!league) return null
  return table[league.replace(/^HC /, '')] ?? null
}
