// A Rare jewels mod's trade stat: the id for its first line (or the whole
// text, for one stat wrapped over two lines), and whether the
// site stores it the other way round ("reduced" on an "increased" stat), as
// the price check's tradeInvert. A desecrated mod is searched by its
// desecrated id and an instilled one by its crafted id (PoE 2's trade site
// keeps them apart from the explicit rolls); a stat with no such id falls back
// to explicit. Kept apart from query.ts, which the tests load without the
// app's data.
// One wording can be several trade stats ("increased Armour" is local on
// armour pieces, global on a jewel): only the one a jewel has is searched.
import { STAT_BY_MATCH_STR_V2 } from '@/assets/data'
import type { StatOrGroup } from '@/assets/data'
import { ItemCategory } from '@/parser/meta'
import { testItemCategory } from '@/parser/stat-translations'
import { statMatchTexts } from '../../related-family/unique-info'
import type { RareSource } from './pool'

const ID_KIND = { roll: 'explicit', desecrated: 'desecrated', instilled: 'crafted' } as const

// PoE 1 names the stat by item category, as the price check reads it.
function jewelStats (found: StatOrGroup) {
  if (!('stats' in found)) return [found]
  if (found.resolve.strat !== 'select') return found.stats
  const { test } = found.resolve
  const own = test.findIndex(t => t !== null && testItemCategory(ItemCategory.Jewel, t))
  return [found.stats[own !== -1 ? own : test.indexOf(null)]].filter(s => s != null)
}

// The wording with only the rolled ranges as "#": "for 4 seconds" is part of
// some stats' own text.
const fixedNumbers = (line: string) => line.replace(/[+-]?\(-?[\d.]+-[\d.]+\)/g, '#')

/** `jewelIds`: PoE 2's trade stat numbers a jewel can carry (explicit-pools.ts),
 *  whose stats list the local and the global id together. */
export function rareStat (text: string, source: RareSource = 'roll', jewelIds?: ReadonlySet<number> | null): { id: string, flip: boolean } | null {
  // A stat the game wraps over two lines ("Increases and Reductions to\nCold
  // and Lightning Damage in Radius are ...") matches whole; a hybrid mod by its
  // first line.
  const lines = text.includes('\n') ? [text, text.split('\n')[0]] : [text]
  for (const match of lines.flatMap(l => [...statMatchTexts(l), fixedNumbers(l)])) {
    const found = STAT_BY_MATCH_STR_V2(match)
    if (!found) continue
    const hits = jewelStats(found).flatMap(stat => {
      const matcher = stat.matchers.find(m => m.string === match || m.advanced === match)
      if (!matcher) return []
      const ids = stat.trade.ids as Partial<Record<string, string[]>>
      const flip = Boolean(matcher.negate) !== Boolean(stat.trade.inverted)
      return (ids[ID_KIND[source]] ?? ids.explicit ?? []).map(id => ({
        id,
        flip,
        onJewels: jewelIds?.has(Number(id.split('_')[1])) ?? false,
        // A prefix or suffix can be fractured; a unique's own mod of the same wording can't.
        rolls: ids.fractured?.some(f => f.split('_')[1] === id.split('_')[1]) ?? false
      }))
    })
    const best = hits.find(h => h.onJewels) ?? hits.find(h => h.rolls) ?? hits[0]
    if (best) return { id: best.id, flip: best.flip }
  }
  return null
}

export function rareStatId (text: string, source: RareSource = 'roll', jewelIds?: ReadonlySet<number> | null): string | null {
  return rareStat(text, source, jewelIds)?.id ?? null
}
