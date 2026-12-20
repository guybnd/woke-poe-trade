// A Rare jewels mod's trade stat: the id for its first line (or the whole
// text, for one stat wrapped over two lines), and whether the
// site stores it the other way round ("reduced" on an "increased" stat), as
// the price check's tradeInvert. A desecrated mod is searched by its
// desecrated id and an instilled one by its crafted id (PoE 2's trade site
// keeps them apart from the explicit rolls); a stat with no such id falls back
// to explicit. Kept apart from query.ts, which the tests load without the
// app's data.
import { STAT_BY_MATCH_STR_V2 } from '@/assets/data'
import { statMatchTexts } from '../../related-family/unique-info'
import type { RareSource } from './pool'

const ID_KIND = { roll: 'explicit', desecrated: 'desecrated', instilled: 'crafted' } as const

export function rareStat (text: string, source: RareSource = 'roll'): { id: string, flip: boolean } | null {
  // A stat the game wraps over two lines ("Increases and Reductions to\nCold
  // and Lightning Damage in Radius are ...") matches whole; a hybrid mod by its
  // first line.
  const lines = text.includes('\n') ? [text, text.split('\n')[0]] : [text]
  for (const match of lines.flatMap(l => statMatchTexts(l))) {
    const found = STAT_BY_MATCH_STR_V2(match)
    if (!found) continue
    const stats = 'stats' in found ? found.stats : [found]
    for (const stat of stats) {
      const matcher = stat.matchers.find(m => m.string === match || m.advanced === match)
      if (!matcher) continue
      const ids = stat.trade.ids as Partial<Record<string, string[]>>
      const id = ids[ID_KIND[source]]?.[0] ?? ids.explicit?.[0]
      if (id) return { id, flip: Boolean(matcher.negate) !== Boolean(stat.trade.inverted) }
    }
  }
  return null
}

export function rareStatId (text: string, source: RareSource = 'roll'): string | null {
  return rareStat(text, source)?.id ?? null
}
