// The stats of one game in one language: found by their reference text, by a
// line on an item, or by words in their line.
import type { ShippedStat, Stat, StatGroup, StatMatcher, StatOrGroup } from './interfaces'
import { GameLines, lineOf } from './game-lines'

export interface StatLookups {
  STAT_BY_REF_V2: (ref: string) => StatOrGroup | undefined
  /** By a matcher's text; the group it's in, when several stats share the text. */
  STAT_BY_MATCH_STR_V2: (text: string) => StatOrGroup | undefined
  /** By a matcher's text; nothing when several stats share it. */
  STAT_BY_MATCH_STR: (text: string) => { matcher: StatMatcher, stat: Stat } | undefined
  STATS_ITERATOR: (includes: string, andIncludes?: string[]) => Generator<Stat>
}

const statsIn = (found: StatOrGroup): Stat[] => 'stats' in found ? found.stats : [found]

// A stat with this app's values (ShippedStat).
function currentStat ({ now, ...stat }: ShippedStat): Stat {
  if (!now) return stat
  const { inverted, ...rest } = now
  return { ...stat, ...rest, trade: inverted ? { ...stat.trade, inverted } : stat.trade }
}

function readLine (line: string): StatOrGroup {
  const read = JSON.parse(line) as ShippedStat | StatGroup
  return 'stats' in read ? { ...read, stats: read.stats.map(currentStat) } : currentStat(read)
}

export function statLookups (ndjson: string, refs: Uint32Array, matchers: Uint32Array): StatLookups {
  const lines = new GameLines(ndjson, readLine)
  const find = (table: Uint32Array, text: string) => {
    const start = lineOf(table, text)
    return start === undefined ? undefined : lines.at(start)
  }
  const matcherOf = (stat: Stat, text: string) => stat.matchers.find(m => m.string === text || m.advanced === text)

  const byMatcher = (text: string) => {
    const found = find(matchers, text)
    // Another text can have the same hash.
    return found && statsIn(found).some(stat => matcherOf(stat, text)) ? found : undefined
  }

  return {
    STAT_BY_REF_V2: ref => find(refs, ref),
    STAT_BY_MATCH_STR_V2: byMatcher,
    STAT_BY_MATCH_STR (text) {
      const found = byMatcher(text)
      const fits = found ? statsIn(found).filter(stat => matcherOf(stat, text)) : []
      return fits.length === 1 ? { stat: fits[0], matcher: matcherOf(fits[0], text)! } : undefined
    },
    * STATS_ITERATOR (includes, andIncludes) {
      for (const found of lines.containing(includes, andIncludes)) yield * statsIn(found)
    }
  }
}
