// A Rare jewels mod's trade stat: the explicit id for its first line, and
// whether the site stores it the other way round ("reduced" on an
// "increased" stat), as the price check's tradeInvert. Kept
// apart from query.ts, which the tests load without the app's data.
import { STAT_BY_MATCH_STR_V2 } from '@/assets/data'
import { statMatchTexts } from '../../related-family/unique-info'

export function rareStat (text: string): { id: string, flip: boolean } | null {
  const line = text.split('\n')[0]
  for (const match of statMatchTexts(line)) {
    const found = STAT_BY_MATCH_STR_V2(match)
    if (!found) continue
    const stats = 'stats' in found ? found.stats : [found]
    for (const stat of stats) {
      const matcher = stat.matchers.find(m => m.string === match || m.advanced === match)
      if (!matcher) continue
      const id = stat.trade.ids.explicit?.[0]
      if (id) return { id, flip: Boolean(matcher.negate) !== Boolean(stat.trade.inverted) }
    }
  }
  return null
}

export function rareStatId (text: string): string | null {
  return rareStat(text)?.id ?? null
}
