// A Rare jewels mod's trade stat: the explicit id for its first line. Kept
// apart from query.ts, which the tests load without the app's data.
import { STAT_BY_MATCH_STR_V2 } from '@/assets/data'
import { statMatchTexts } from '../../related-family/unique-info'

export function rareStatId (text: string): string | null {
  const line = text.split('\n')[0]
  for (const match of statMatchTexts(line)) {
    const found = STAT_BY_MATCH_STR_V2(match)
    if (!found) continue
    const stats = 'stats' in found ? found.stats : [found]
    for (const stat of stats) {
      if (!stat.matchers.some(m => m.string === match || m.advanced === match)) continue
      const id = stat.trade.ids.explicit?.[0]
      if (id) return id
    }
  }
  return null
}
