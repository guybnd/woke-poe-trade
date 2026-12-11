// When each PoE 2 league opened (ms, UTC). PoE 2 has no start date anywhere
// we read (loot-filter/poe2/league-start2.ts says where we looked), so they're
// a table here. Conquerors of Wraeclast is 1.0's league: 11 December 2026,
// 11 am Pacific (GGG's launch FAQ, pathofexile2.com/news/93). Kept apart from
// the loot filter so the price download (poe2/ninja.ts) can read it.
import { POE2_FIRST_LEAGUE, POE2_FIRST_LEAGUE_AT } from '@/web/price-check/trade/poe2-trade'

export const POE2_LEAGUE_STARTS: Record<string, number> = {
  [POE2_FIRST_LEAGUE]: POE2_FIRST_LEAGUE_AT
}

// An "HC " league starts with its softcore one.
export function poe2LeagueStart (league: string | null | undefined, table = POE2_LEAGUE_STARTS): number | null {
  if (!league) return null
  return table[league.replace(/^HC /, '')] ?? null
}
